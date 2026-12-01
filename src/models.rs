use std::net::Ipv4Addr;

use schemars::JsonSchema;
use serde::Serialize;

use crate::{
    machine::MachineDevice,
    mtconnect::{DeviceEventLog, DeviceStatus, DeviceToolInventory, EventLogReport, StatusReport, ToolInventoryReport},
    scan::CachedMachine,
};

#[derive(Debug, Clone, JsonSchema, PartialEq, Serialize)]
pub struct Pong {
    pub message: String,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
pub struct MachinesResponse {
    pub machines: Vec<CachedMachine>,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
pub struct DiscoveryScanResponse {
    pub network: String,
    pub scanned: usize,
    pub found: Vec<CachedMachine>,
    pub machines: Vec<CachedMachine>,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
pub struct MachineDevicesResponse {
    pub ip: Ipv4Addr,
    pub port: u16,
    pub endpoint: String,
    pub devices: Vec<MachineDevice>,
}

impl From<&CachedMachine> for MachineDevicesResponse {
    fn from(machine: &CachedMachine) -> Self {
        Self {
            ip: machine.ip,
            port: machine.port,
            endpoint: machine.endpoint(),
            devices: machine.devices.clone(),
        }
    }
}

#[derive(Debug, JsonSchema, Serialize)]
pub struct MachineStatusResponse {
    pub ip: Ipv4Addr,
    pub port: u16,
    pub endpoint: String,
    pub device: Option<String>,
    pub status: StatusReport,
}

#[derive(Debug, JsonSchema, Serialize)]
pub struct MachineToolsResponse {
    pub ip: Ipv4Addr,
    pub port: u16,
    pub endpoint: String,
    pub device: Option<String>,
    pub tools: ToolInventoryReport,
}

#[derive(Debug, JsonSchema, Serialize)]
pub struct MachineEventsResponse {
    pub ip: Ipv4Addr,
    pub port: u16,
    pub endpoint: String,
    pub device: Option<String>,
    pub events: EventLogReport,
}

#[derive(Debug, JsonSchema, Serialize)]
pub struct TelemetryResponse {
    pub version: String,
    pub machines: Vec<TelemetryMachine>,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
pub struct TelemetryMachine {
    pub id: String,
    pub name: String,
    pub model: Option<String>,
    pub serial_number: Option<String>,
    pub available: bool,
    /// Last successful read by the collector, in UTC (RFC 3339).
    pub last_seen: Option<String>,
    /// Whether the current poll reported the alarm feed.
    pub alarm_status_known: bool,
    pub status: Option<DeviceStatus>,
    pub tools: Option<DeviceToolInventory>,
    pub events: Option<DeviceEventLog>,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
pub struct TelemetryEvent {
    /// Opaque cursor for continuing after this event.
    pub id: String,
    pub machine_id: String,
    #[serde(rename = "type")]
    pub kind: TelemetryEventKind,
    /// Time the collector received the observation, in UTC (RFC 3339).
    pub recorded_at: String,
    /// Controller timestamp when known, in UTC (RFC 3339).
    pub observed_at: Option<String>,
    pub alarm_number: Option<u32>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TelemetryEventKind {
    AlarmRaised,
    AlarmCleared,
    CycleCompleted,
}

#[derive(Debug, JsonSchema, Serialize)]
pub struct TelemetryEventsResponse {
    pub events: Vec<TelemetryEvent>,
    pub next_cursor: String,
    pub has_more: bool,
    /// The cursor predates retained history or belongs to an earlier server process.
    pub gap: bool,
}
