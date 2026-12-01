use std::{
    net::{IpAddr, Ipv4Addr},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use haas_stats::{
    config::{MachineEnrollment, ServiceConfig},
    server::create_server,
};
use reqwest::{Client, StatusCode};
use serde::{Deserialize, de::DeserializeOwned};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    time::{sleep, timeout},
};
use uuid::Uuid;

const TOKEN: &str = "fixture-telemetry-read-token";
const PROBE: &str = r#"
<MTConnectDevices>
  <Header creationTime="2026-01-30T21:02:28Z" sender="fixture" instanceId="1" version="1.2"/>
  <Devices>
    <Device id="fixture" name="Fixture" uuid="000">
      <Description manufacturer="Haas" model="Fixture Mill" serialNumber="fixture-only"/>
      <DataItems>
        <DataItem id="rstat" category="EVENT" type="EXECUTION"/>
      </DataItems>
    </Device>
  </Devices>
</MTConnectDevices>"#;

const NO_ALARM: &str = "NO ACTIVE ALARMS";
const ACTIVE_ALARM: &str = r#"<Haas><Alarms><Alarm alarmNumber="120" timestamp="2026-01-30T21:02:29Z">Low air pressure</Alarm></Alarms></Haas>"#;
const EMPTY_ALARMS: &str = "<Haas><Alarms/></Haas>";

#[derive(Deserialize)]
struct Fleet {
    version: String,
    machines: Vec<Machine>,
}

#[derive(Deserialize)]
struct Machine {
    id: String,
    model: Option<String>,
    available: bool,
    alarm_status_known: bool,
    last_seen: Option<String>,
    status: Option<MachineStatus>,
}

#[derive(Deserialize)]
struct MachineStatus {
    alarms: Vec<Alarm>,
}

#[derive(Deserialize)]
struct Alarm {
    alarm_number: u32,
}

#[derive(Deserialize)]
struct Events {
    events: Vec<Event>,
    next_cursor: String,
    has_more: bool,
    gap: bool,
}

#[derive(Deserialize, Debug, PartialEq, Eq)]
struct Event {
    id: String,
    machine_id: String,
    #[serde(rename = "type")]
    kind: String,
    observed_at: Option<String>,
    alarm_number: Option<u32>,
}

struct TempToken(PathBuf);

impl TempToken {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("haas-test-token-{}", Uuid::new_v4()));
        std::fs::write(&path, TOKEN).expect("write fixture token");
        Self(path)
    }
}

impl Drop for TempToken {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[tokio::test]
async fn reads_shared_telemetry_and_events_through_the_public_http_api() {
    let controller = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("bind controller");
    let controller_port = controller.local_addr().expect("controller address").port();
    let stage = Arc::new(AtomicUsize::new(0));
    let probe_count = Arc::new(AtomicUsize::new(0));
    let controller_task = tokio::spawn(serve_controller(controller, stage.clone(), probe_count.clone()));
    let token = TempToken::new();

    let mut config = ServiceConfig::default();
    config.server.bind_address.set_port(0);
    config.server.legacy_api = false;
    config.haas.retries = 0;
    config.telemetry.poll_interval_secs = 1;
    config.telemetry.token_file = Some(token.0.clone());
    config.telemetry.machines.push(MachineEnrollment {
        id: "fixture-mill".to_string(),
        name: "Demo mill".to_string(),
        address: IpAddr::V4(Ipv4Addr::LOCALHOST),
        port: Some(controller_port),
        device: None,
    });
    let (server, context) = create_server(config, None).await.expect("start collector");
    let base = format!("http://{}", server.local_addr());
    let client = Client::new();
    let snapshot_url = format!("{base}/v1/telemetry");
    let events_url = format!("{base}/v1/telemetry/events");
    assert_eq!(
        client
            .get(&snapshot_url)
            .send()
            .await
            .expect("anonymous request")
            .status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        client
            .get(&events_url)
            .bearer_auth("wrong-token")
            .send()
            .await
            .expect("invalid token request")
            .status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        client
            .get(format!("{base}/v1/machines"))
            .send()
            .await
            .expect("legacy route")
            .status(),
        StatusCode::NOT_FOUND
    );

    let first = wait_for_machine(&client, &snapshot_url, |machine| {
        machine.available && machine.alarm_status_known
    })
    .await;
    assert_eq!(first.id, "fixture-mill");
    assert_eq!(first.model.as_deref(), Some("Fixture Mill"));
    assert!(first.status.expect("initial status").alarms.is_empty());
    let empty: Events = read(&client, &events_url).await;
    assert!(empty.events.is_empty());

    stage.store(1, Ordering::SeqCst);
    let alarm = wait_for_machine(&client, &snapshot_url, |machine| {
        machine.status.as_ref().is_some_and(|status| !status.alarms.is_empty())
    })
    .await;
    let last_seen = alarm.last_seen.expect("alarm poll receipt time");
    chrono::DateTime::parse_from_rfc3339(&last_seen).expect("collector time uses RFC 3339");
    let first_page: Events = read(&client, &format!("{events_url}?after={}", empty.next_cursor)).await;
    assert_eq!(first_page.events.len(), 1);
    assert_eq!(first_page.events[0].kind, "alarm_raised");
    assert_eq!(first_page.events[0].alarm_number, Some(120));
    assert_eq!(first_page.events[0].machine_id, "fixture-mill");
    assert_eq!(
        first_page.events[0].observed_at.as_deref(),
        Some("2026-01-30T21:02:29.000Z")
    );
    assert_eq!(first_page.events[0].id, first_page.next_cursor);

    stage.store(2, Ordering::SeqCst);
    let offline = wait_for_machine(&client, &snapshot_url, |machine| !machine.available).await;
    assert_eq!(offline.last_seen.as_deref(), Some(last_seen.as_str()));
    assert!(!offline.alarm_status_known);
    assert_eq!(
        offline.status.expect("stale status retained").alarms[0].alarm_number,
        120
    );

    stage.store(3, Ordering::SeqCst);
    let unknown = wait_for_machine(&client, &snapshot_url, |machine| {
        machine.available && !machine.alarm_status_known
    })
    .await;
    assert_eq!(
        unknown.status.expect("status during incomplete telemetry").alarms[0].alarm_number,
        120
    );
    let during_gap: Events = read(&client, &format!("{events_url}?after={}", first_page.next_cursor)).await;
    assert!(during_gap.events.is_empty());

    stage.store(4, Ordering::SeqCst);
    let clear = wait_for_machine(&client, &snapshot_url, |machine| {
        machine.alarm_status_known && machine.status.as_ref().is_some_and(|status| status.alarms.is_empty())
    })
    .await;
    assert!(clear.available);
    let alarms: Events = read(
        &client,
        &format!("{events_url}?after={}&limit=1", during_gap.next_cursor),
    )
    .await;
    assert_eq!(alarms.events.len(), 1);
    assert_eq!(alarms.events[0].kind, "alarm_cleared");
    assert!(alarms.has_more);
    let cycle: Events = read(&client, &format!("{events_url}?after={}&limit=1", alarms.next_cursor)).await;
    assert_eq!(cycle.events.len(), 1);
    assert_eq!(cycle.events[0].kind, "cycle_completed");
    assert!(!cycle.has_more);
    assert!(!cycle.gap);
    assert_eq!(probe_count.load(Ordering::SeqCst), 1);

    // A later successful poll with the same completion sequence leaves the cursor unchanged.
    let clear_seen = clear.last_seen;
    wait_for_machine(&client, &snapshot_url, |machine| machine.last_seen != clear_seen).await;
    let follow: Events = read(&client, &format!("{events_url}?after={}", cycle.next_cursor)).await;
    assert!(follow.events.is_empty());
    assert_eq!(follow.next_cursor, cycle.next_cursor);
    controller_task.abort();
    server.close().await.expect("close collector");
    drop(context);
}

#[tokio::test]
async fn serves_setup_and_apis_without_the_old_dashboard() {
    let mut config = ServiceConfig::default();
    config.server.bind_address.set_port(0);
    config.server.ingress_peer = Some(IpAddr::V4(Ipv4Addr::LOCALHOST));
    config.discovery.enabled = false;
    let (server, _context) = create_server(config, None).await.expect("start collector");
    let base = format!("http://{}", server.local_addr());
    let client = Client::new();

    for (path, expected) in [
        ("/", StatusCode::NOT_FOUND),
        ("/ui/machines/192.0.2.10", StatusCode::NOT_FOUND),
        ("/setup", StatusCode::OK),
        ("/setup/app-kit.css", StatusCode::OK),
        ("/v1/telemetry", StatusCode::OK),
        ("/v1/machines", StatusCode::OK),
    ] {
        let response = client.get(format!("{base}{path}")).send().await.expect("request");
        assert_eq!(response.status(), expected, "GET {path}");
    }
    server.close().await.expect("close collector");
}

async fn wait_for_machine(client: &Client, url: &str, matches: impl Fn(&Machine) -> bool) -> Machine {
    timeout(Duration::from_secs(8), async {
        loop {
            let fleet: Fleet = read(client, url).await;
            assert_eq!(fleet.version, env!("CARGO_PKG_VERSION"));
            let machine = fleet.machines.into_iter().next().expect("enrolled machine");
            if matches(&machine) {
                return machine;
            }
            sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("collector published the expected observation")
}

async fn read<T: DeserializeOwned>(client: &Client, url: &str) -> T {
    let response = client
        .get(url)
        .bearer_auth(TOKEN)
        .send()
        .await
        .expect("send collector request")
        .error_for_status()
        .expect("successful collector response");
    serde_json::from_slice(&response.bytes().await.expect("read collector response")).expect("parse collector response")
}

async fn serve_controller(listener: TcpListener, stage: Arc<AtomicUsize>, probe_count: Arc<AtomicUsize>) {
    while let Ok((mut socket, _)) = listener.accept().await {
        let mut request = Vec::new();
        let mut chunk = [0; 512];
        while request.len() < 4_096 && !request.ends_with(b"\r\n\r\n") {
            let Ok(length) = socket.read(&mut chunk).await else {
                break;
            };
            if length == 0 {
                break;
            }
            request.extend_from_slice(&chunk[..length]);
        }
        let (status, body) = if request.starts_with(b"GET / HTTP/1.1") {
            ("200 OK", PROBE.to_string())
        } else if request.starts_with(b"GET /Fixture/probe HTTP/1.1") {
            probe_count.fetch_add(1, Ordering::SeqCst);
            ("200 OK", PROBE.to_string())
        } else if request.starts_with(b"GET /Fixture/current HTTP/1.1") {
            match stage.load(Ordering::SeqCst) {
                0 => ("200 OK", stream_xml(11, "ACTIVE", NO_ALARM)),
                1 => ("200 OK", stream_xml(12, "FEED_HOLD", ACTIVE_ALARM)),
                2 => ("503 Service Unavailable", String::new()),
                3 => ("200 OK", stream_xml(12, "FEED_HOLD", "UNAVAILABLE")),
                _ => ("200 OK", stream_xml(13, "PROGRAM_COMPLETED", EMPTY_ALARMS)),
            }
        } else {
            ("404 Not Found", String::new())
        };
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = socket.write_all(response.as_bytes()).await;
    }
}

fn stream_xml(sequence: u64, execution: &str, alarm_message: &str) -> String {
    let next_sequence = sequence + 1;
    format!(
        r#"<MTConnectStreams>
  <Header creationTime="2026-01-30T21:02:33Z" sender="fixture" instanceId="1" version="1.2"
    bufferSize="200" firstSequence="1" lastSequence="{sequence}" nextSequence="{next_sequence}"/>
  <Streams>
    <DeviceStream name="Fixture" uuid="000">
      <ComponentStream component="Controller" componentId="fixture">
        <Events>
          <Execution dataItemId="rstat" timestamp="2026-01-30T21:02:30Z" sequence="{sequence}">{execution}</Execution>
          <Message dataItemId="aalarms" timestamp="2026-01-30T21:02:31Z" sequence="{sequence}">{alarm_message}</Message>
        </Events>
      </ComponentStream>
    </DeviceStream>
  </Streams>
</MTConnectStreams>"#
    )
}
