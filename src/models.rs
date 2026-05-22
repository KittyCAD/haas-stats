use std::net::Ipv4Addr;

use schemars::JsonSchema;
use serde::Serialize;

use crate::{machine::MachineDevice, mtconnect::StatusReport, scan::CachedMachine};

#[derive(Debug, Clone, JsonSchema, PartialEq, Serialize)]
pub struct Pong {
    pub message: String,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
pub struct MachinesResponse {
    pub machines: Vec<CachedMachine>,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
pub struct MachineDevicesResponse {
    pub ip: Ipv4Addr,
    pub port: u16,
    pub endpoint: String,
    pub devices: Vec<MachineDevice>,
}

#[derive(Debug, JsonSchema, Serialize)]
pub struct MachineStatusResponse {
    pub ip: Ipv4Addr,
    pub port: u16,
    pub endpoint: String,
    pub device: Option<String>,
    pub status: StatusReport,
}
