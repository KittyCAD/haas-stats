use std::net::Ipv4Addr;

use schemars::JsonSchema;
use serde::Serialize;

use crate::{
    machine::MachineDevice,
    mtconnect::{EventLogReport, StatusReport, ToolInventoryReport},
    scan::CachedMachine,
};

#[derive(Debug, Clone, JsonSchema, PartialEq, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct Pong {
    pub message: String,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct MachinesResponse {
    pub machines: Vec<CachedMachine>,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct DiscoveryScanResponse {
    pub network: String,
    pub scanned: usize,
    pub found: Vec<CachedMachine>,
    pub machines: Vec<CachedMachine>,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct MachineDevicesResponse {
    #[cfg_attr(feature = "ts-rs-export", ts(type = "string"))]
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
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct MachineStatusResponse {
    #[cfg_attr(feature = "ts-rs-export", ts(type = "string"))]
    pub ip: Ipv4Addr,
    pub port: u16,
    pub endpoint: String,
    pub device: Option<String>,
    pub status: StatusReport,
}

#[derive(Debug, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct MachineToolsResponse {
    #[cfg_attr(feature = "ts-rs-export", ts(type = "string"))]
    pub ip: Ipv4Addr,
    pub port: u16,
    pub endpoint: String,
    pub device: Option<String>,
    pub tools: ToolInventoryReport,
}

#[derive(Debug, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct MachineEventsResponse {
    #[cfg_attr(feature = "ts-rs-export", ts(type = "string"))]
    pub ip: Ipv4Addr,
    pub port: u16,
    pub endpoint: String,
    pub device: Option<String>,
    pub events: EventLogReport,
}
