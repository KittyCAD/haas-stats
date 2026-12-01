use std::{
    collections::{HashSet, VecDeque},
    net::IpAddr,
    sync::Arc,
    time::Duration,
};

use anyhow::{Context as _, Result, anyhow, bail, ensure};
use chrono::{DateTime, SecondsFormat, Utc};
use subtle::ConstantTimeEq;
use tokio::{
    sync::RwLock,
    task::JoinSet,
    time::{self, Instant},
};
use uuid::Uuid;

use crate::{
    config::{MachineEnrollment, ServiceConfig},
    haas::{HaasClient, HaasClientConfig, RetryPolicy},
    models::{TelemetryEvent, TelemetryEventKind, TelemetryEventsResponse, TelemetryMachine, TelemetryResponse},
    mtconnect::{self, AlarmStatus, DeviceEventLog, DeviceStatus, DeviceToolInventory, Sequence, Timestamp, UnitsMap},
};

const EVENT_RETENTION: usize = 2_048;
const PROBE_RETRY: Duration = Duration::from_secs(60);

pub struct Telemetry {
    state: Arc<RwLock<TelemetryState>>,
    token: Option<String>,
    loopback_listener: bool,
    // The workers hold only state, so dropping the server context cancels its polling.
    _workers: JoinSet<()>,
}

impl Telemetry {
    pub fn start(config: &ServiceConfig) -> Result<Self> {
        ensure!(
            config.telemetry.poll_interval_secs > 0,
            "telemetry poll_interval_secs must be positive"
        );
        let token = config
            .telemetry
            .token_file
            .as_deref()
            .map(|path| {
                let token = std::fs::read_to_string(path).context("read telemetry bearer token file")?;
                let token = token.trim();
                ensure!(
                    !token.is_empty() && token.bytes().all(|byte| byte.is_ascii_graphic()),
                    "telemetry bearer token must contain only visible ASCII without whitespace"
                );
                Ok::<_, anyhow::Error>(token.to_string())
            })
            .transpose()?;

        let mut ids = HashSet::new();
        let mut machines = Vec::new();
        let mut pollers = Vec::new();
        for enrollment in &config.telemetry.machines {
            ensure!(
                !enrollment.id.trim().is_empty(),
                "telemetry machine ID must not be empty"
            );
            ensure!(
                ids.insert(enrollment.id.as_str()),
                "duplicate telemetry machine ID '{}'",
                enrollment.id
            );
            ensure!(
                !enrollment.name.trim().is_empty(),
                "telemetry machine '{}' must have a display name",
                enrollment.id
            );
            pollers.push(MachinePoller::new(config, enrollment)?);
            machines.push(ObservedMachine::new(enrollment));
        }

        let state = Arc::new(RwLock::new(TelemetryState {
            machines,
            events: EventBuffer::new(),
        }));
        let interval = Duration::from_secs(config.telemetry.poll_interval_secs);
        let mut workers = JoinSet::new();
        for (index, poller) in pollers.into_iter().enumerate() {
            workers.spawn(poll_machine(state.clone(), index, poller, interval));
        }
        Ok(Self {
            state,
            token,
            loopback_listener: config.server.bind_address.ip().is_loopback(),
            _workers: workers,
        })
    }

    pub fn allows(&self, remote: IpAddr, authorization: Option<&str>) -> bool {
        let Some(expected) = &self.token else {
            return self.loopback_listener && remote.is_loopback();
        };
        let Some((scheme, provided)) = authorization.and_then(|value| value.split_once(' ')) else {
            return false;
        };
        scheme.eq_ignore_ascii_case("Bearer") && bool::from(expected.as_bytes().ct_eq(provided.as_bytes()))
    }

    pub async fn snapshot(&self) -> TelemetryResponse {
        let state = self.state.read().await;
        TelemetryResponse {
            version: env!("CARGO_PKG_VERSION").to_string(),
            machines: state.machines.iter().map(|machine| machine.snapshot.clone()).collect(),
        }
    }

    pub async fn events(&self, after: Option<&str>, limit: usize) -> Result<TelemetryEventsResponse> {
        let state = self.state.read().await;
        state.events.page(after, limit)
    }
}

struct TelemetryState {
    machines: Vec<ObservedMachine>,
    events: EventBuffer,
}

async fn poll_machine(state: Arc<RwLock<TelemetryState>>, index: usize, mut poller: MachinePoller, interval: Duration) {
    let mut last_poll_failed = false;
    loop {
        let sample = poller.poll().await;
        let mut state = state.write().await;
        let machine = &mut state.machines[index];
        match sample {
            Ok(sample) => {
                last_poll_failed = false;
                let received = utc_timestamp(sample.received_at);
                let observations = machine.record(sample, &received);
                let machine_id = machine.snapshot.id.clone();
                for observation in observations {
                    state.events.push(&machine_id, &received, observation);
                }
            }
            Err(error) => {
                if !last_poll_failed {
                    eprintln!("Telemetry machine '{}' unavailable: {error:#}", machine.snapshot.id);
                }
                last_poll_failed = true;
                machine.snapshot.available = false;
                machine.snapshot.alarm_status_known = false;
            }
        }
        drop(state);
        time::sleep(interval).await;
    }
}

struct MachinePoller {
    client: HaasClient,
    device: Option<String>,
    agent_instance: Option<u64>,
    probe: Option<ProbeDetails>,
    next_probe: Instant,
}

impl MachinePoller {
    fn new(config: &ServiceConfig, enrollment: &MachineEnrollment) -> Result<Self> {
        let port = enrollment.port.unwrap_or(config.haas.port);
        ensure!(port != 0, "telemetry machine '{}' has an invalid port", enrollment.id);
        let device = enrollment.device.clone().or_else(|| config.haas.device.clone());
        if let Some(name) = &device {
            validate_device_name(name)?;
        }
        let client = HaasClient::new(HaasClientConfig::new(
            enrollment.address,
            port,
            Duration::from_millis(config.haas.timeout_ms),
            RetryPolicy::new(config.haas.retries, Duration::from_millis(config.haas.retry_delay_ms)),
        ))?;
        Ok(Self {
            client,
            device,
            agent_instance: None,
            probe: None,
            next_probe: Instant::now(),
        })
    }

    async fn poll(&mut self) -> Result<MachineSample> {
        if self.device.is_none() {
            let devices = self.client.discover_devices().await?;
            let [name] = devices.as_slice() else {
                bail!("configure the device name when the controller does not report exactly one device");
            };
            validate_device_name(name)?;
            self.device = Some(name.clone());
        }
        let name = self.device.as_deref().context("missing controller device name")?;
        let streams = self.client.fetch_current(name).await?;
        let received_at = Utc::now();
        let device = streams
            .streams
            .device_streams
            .iter()
            .find(|device| device.name == name)
            .context("configured device is absent from the controller stream")?;
        let instance = streams.header.instance_id;
        if self.agent_instance != Some(instance) {
            self.agent_instance = Some(instance);
            self.probe = None;
            self.next_probe = Instant::now();
        }
        if self.probe.is_none() && Instant::now() >= self.next_probe {
            self.probe = self.client.fetch_probe(name).await.ok().and_then(|probe| {
                let device = probe.devices.devices.iter().find(|device| device.name == name)?;
                let description = device.description.as_ref();
                Some(ProbeDetails {
                    units: mtconnect::collect_units(&probe),
                    model: description.and_then(|description| description.model.clone()),
                    serial: description.and_then(|description| description.serial_number.clone()),
                })
            });
            self.next_probe = Instant::now() + PROBE_RETRY;
        }
        let probe = self.probe.as_ref();
        let units = probe.map(|probe| &probe.units);
        let alarm_message = mtconnect::message_by_id(device, "aalarms");
        let reported_alarms = alarm_message.filter(|message| {
            message.haas.as_ref().is_some_and(|haas| haas.alarms.is_some())
                || matches!(message.meta.value.as_ref(), Some(mtconnect::DataValue::Text(text))
                    if text.eq_ignore_ascii_case("NO ACTIVE ALARMS"))
        });
        let status = mtconnect::device_status(device, units);

        Ok(MachineSample {
            received_at,
            instance,
            model: probe.and_then(|probe| probe.model.clone()),
            serial: probe.and_then(|probe| probe.serial.clone()),
            alarm_sample_at: reported_alarms.map(|message| message.meta.timestamp.clone()),
            status,
            tools: mtconnect::device_tool_inventory(device, units),
            events: mtconnect::device_event_log(device),
        })
    }
}

struct ProbeDetails {
    units: UnitsMap,
    model: Option<String>,
    serial: Option<String>,
}

struct MachineSample {
    received_at: DateTime<Utc>,
    instance: u64,
    model: Option<String>,
    serial: Option<String>,
    alarm_sample_at: Option<Timestamp>,
    status: DeviceStatus,
    tools: DeviceToolInventory,
    events: DeviceEventLog,
}

fn validate_device_name(name: &str) -> Result<()> {
    ensure!(
        !matches!(name.trim(), "" | "." | ".."),
        "controller device name must be a nonempty path segment"
    );
    Ok(())
}

struct ObservedMachine {
    snapshot: TelemetryMachine,
    known_alarms: Option<Vec<AlarmStatus>>,
    last_instance: Option<u64>,
    execution_sequence: Option<Sequence>,
}

impl ObservedMachine {
    fn new(enrollment: &MachineEnrollment) -> Self {
        Self {
            snapshot: TelemetryMachine {
                id: enrollment.id.clone(),
                name: enrollment.name.clone(),
                model: None,
                serial_number: None,
                available: false,
                last_seen: None,
                alarm_status_known: false,
                status: None,
                tools: None,
                events: None,
            },
            known_alarms: None,
            last_instance: None,
            execution_sequence: None,
        }
    }

    fn record(&mut self, mut sample: MachineSample, received: &str) -> Vec<Observation> {
        let mut changes = Vec::new();
        if let Some(timestamp) = &sample.alarm_sample_at {
            let mut seen = HashSet::new();
            sample.status.alarms.retain(|alarm| seen.insert(alarm.alarm_number));
            if let Some(previous) = &self.known_alarms {
                for alarm in &sample.status.alarms {
                    if !previous.iter().any(|old| old.alarm_number == alarm.alarm_number) {
                        changes.push(Observation::alarm(
                            TelemetryEventKind::AlarmRaised,
                            alarm,
                            &alarm.timestamp,
                        ));
                    }
                }
                for alarm in previous {
                    if !seen.contains(&alarm.alarm_number) {
                        changes.push(Observation::alarm(TelemetryEventKind::AlarmCleared, alarm, timestamp));
                    }
                }
            }
            self.known_alarms = Some(sample.status.alarms.clone());
        } else if let Some(alarms) = &self.known_alarms {
            sample.status.alarms.clone_from(alarms);
        }

        if self.last_instance != Some(sample.instance) {
            self.execution_sequence = None;
            self.last_instance = Some(sample.instance);
        }
        if let Some(execution) = sample.status.summary.iter().find(|field| field.data_item_id == "rstat") {
            if self
                .execution_sequence
                .is_some_and(|previous| previous.0 < execution.sequence.0)
                && execution.value.eq_ignore_ascii_case("Program completed")
            {
                changes.push(Observation {
                    kind: TelemetryEventKind::CycleCompleted,
                    observed_at: clock_time(&execution.timestamp),
                    alarm_number: None,
                    message: None,
                });
            }
            if self
                .execution_sequence
                .is_none_or(|previous| execution.sequence.0 > previous.0)
            {
                self.execution_sequence = Some(execution.sequence);
            }
        }

        self.snapshot.model = sample.model.or_else(|| self.snapshot.model.take());
        self.snapshot.serial_number = sample.serial.or_else(|| self.snapshot.serial_number.take());
        self.snapshot.available = true;
        self.snapshot.last_seen = Some(received.to_string());
        self.snapshot.alarm_status_known = sample.alarm_sample_at.is_some();
        self.snapshot.status = Some(sample.status);
        self.snapshot.tools = Some(sample.tools);
        self.snapshot.events = Some(sample.events);
        changes
    }
}

struct Observation {
    kind: TelemetryEventKind,
    observed_at: Option<String>,
    alarm_number: Option<u32>,
    message: Option<String>,
}

impl Observation {
    fn alarm(kind: TelemetryEventKind, alarm: &AlarmStatus, timestamp: &Timestamp) -> Self {
        Self {
            kind,
            observed_at: clock_time(timestamp),
            alarm_number: Some(alarm.alarm_number),
            message: Some(alarm.text.clone()),
        }
    }
}

fn clock_time(timestamp: &Timestamp) -> Option<String> {
    DateTime::parse_from_rfc3339(&timestamp.0)
        .ok()
        .map(|date| utc_timestamp(date.to_utc()))
}

fn utc_timestamp(date: DateTime<Utc>) -> String {
    date.to_rfc3339_opts(SecondsFormat::Millis, true)
}

struct EventBuffer {
    epoch: Uuid,
    latest_sequence: u64,
    events: VecDeque<TelemetryEvent>,
}

impl EventBuffer {
    fn new() -> Self {
        Self {
            epoch: Uuid::new_v4(),
            latest_sequence: 0,
            events: VecDeque::new(),
        }
    }

    fn cursor(&self, sequence: u64) -> String {
        format!("{}.{sequence}", self.epoch)
    }

    fn push(&mut self, machine_id: &str, received: &str, observation: Observation) {
        self.latest_sequence += 1;
        if self.events.len() == EVENT_RETENTION {
            self.events.pop_front();
        }
        self.events.push_back(TelemetryEvent {
            id: self.cursor(self.latest_sequence),
            machine_id: machine_id.to_string(),
            kind: observation.kind,
            recorded_at: received.to_string(),
            observed_at: observation.observed_at,
            alarm_number: observation.alarm_number,
            message: observation.message,
        });
    }

    fn page(&self, after: Option<&str>, limit: usize) -> Result<TelemetryEventsResponse> {
        let before_oldest = self.latest_sequence - self.events.len() as u64;
        let Some(after) = after else {
            let skip = self.events.len().saturating_sub(limit);
            return Ok(TelemetryEventsResponse {
                events: self.events.iter().skip(skip).cloned().collect(),
                next_cursor: self.cursor(self.latest_sequence),
                gap: false,
                has_more: false,
            });
        };
        let (epoch, sequence) = after
            .split_once('.')
            .and_then(|(epoch, sequence)| Some((Uuid::parse_str(epoch).ok()?, sequence.parse::<u64>().ok()?)))
            .ok_or_else(|| anyhow!("invalid telemetry event cursor"))?;
        let gap = epoch != self.epoch || sequence < before_oldest;
        ensure!(
            gap || sequence <= self.latest_sequence,
            "invalid telemetry event cursor"
        );
        let start = if gap { before_oldest } else { sequence };
        let events = self
            .events
            .iter()
            .skip((start - before_oldest) as usize)
            .take(limit)
            .cloned()
            .collect::<Vec<_>>();
        let last = start + events.len() as u64;
        Ok(TelemetryEventsResponse {
            events,
            next_cursor: self.cursor(last),
            gap,
            has_more: last < self.latest_sequence,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retained_cursor_pages_and_reports_gaps_after_eviction_or_restart() {
        let mut history = EventBuffer::new();
        let start = history.page(None, 1).expect("initial page");
        let observed = "2026-01-30T21:02:33.000Z";
        for _ in 0..EVENT_RETENTION + 1 {
            history.push(
                "fixture",
                observed,
                Observation {
                    kind: TelemetryEventKind::CycleCompleted,
                    observed_at: None,
                    alarm_number: None,
                    message: None,
                },
            );
        }
        let recovered = history.page(Some(&start.next_cursor), 2).expect("recover old cursor");
        assert!(recovered.gap);
        assert!(recovered.has_more);
        assert_eq!(recovered.events[0].id, history.cursor(2));
        let continued = history.page(Some(&recovered.next_cursor), 2).expect("next page");
        assert!(!continued.gap);
        assert_eq!(continued.events[0].id, history.cursor(4));
        let latest = history.page(None, 1).expect("latest page");
        assert_eq!(latest.next_cursor, history.cursor(EVENT_RETENTION as u64 + 1));
        assert_eq!(latest.events[0].id, latest.next_cursor);

        let restarted = EventBuffer::new();
        let reset = restarted
            .page(Some(&latest.next_cursor), 1)
            .expect("recover across restart");
        assert!(reset.gap);
        assert!(reset.events.is_empty());
        assert_eq!(reset.next_cursor, restarted.cursor(0));
    }
}
