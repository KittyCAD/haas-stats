use std::net::Ipv4Addr;

use schemars::JsonSchema;
use serde::Serialize;

use crate::{machine::MachineDevice, mtconnect::StatusReport, scan::CachedMachine};

#[derive(Debug, Clone, JsonSchema, PartialEq, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS), ts(export))]
pub struct Pong {
    pub message: String,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS), ts(export))]
pub struct MachinesResponse {
    pub machines: Vec<CachedMachine>,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS), ts(export))]
pub struct MachineDevicesResponse {
    #[cfg_attr(feature = "ts-rs-export", ts(type = "string"))]
    pub ip: Ipv4Addr,
    pub port: u16,
    pub endpoint: String,
    pub devices: Vec<MachineDevice>,
}

#[derive(Debug, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS), ts(export))]
pub struct MachineStatusResponse {
    #[cfg_attr(feature = "ts-rs-export", ts(type = "string"))]
    pub ip: Ipv4Addr,
    pub port: u16,
    pub endpoint: String,
    pub device: Option<String>,
    pub status: StatusReport,
}
