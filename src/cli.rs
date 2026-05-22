use std::{net::IpAddr, num::NonZeroU64, path::PathBuf};

use clap::{Parser, Subcommand};

pub const DEFAULT_RETRIES: u32 = 3;
pub const DEFAULT_RETRY_DELAY_MS: u64 = 250;

#[derive(Parser, Debug)]
#[command(name = "haas-stats", version, about = "Haas MTConnect utility")]
pub struct Cli {
    #[arg(long, default_value = "192.168.1.246")]
    pub ip: IpAddr,
    #[arg(long, default_value_t = 8082)]
    pub port: u16,
    #[arg(long)]
    pub device: Option<String>,
    #[arg(long)]
    pub path: Option<String>,
    #[arg(long)]
    pub out: Option<PathBuf>,
    #[arg(long, default_value = "2000")]
    pub timeout_ms: NonZeroU64,
    #[arg(long, default_value_t = DEFAULT_RETRIES)]
    pub retries: u32,
    #[arg(long, default_value_t = DEFAULT_RETRY_DELAY_MS)]
    pub retry_delay_ms: u64,
    #[arg(long, conflicts_with_all = ["xml", "human"])]
    pub json: bool,
    #[arg(long, conflicts_with_all = ["json", "human"])]
    pub xml: bool,
    #[arg(long, conflicts_with_all = ["json", "xml"])]
    pub human: bool,
    #[arg(long, conflicts_with_all = ["json", "xml"])]
    pub follow: bool,
    #[arg(long, default_value = "1000")]
    pub interval_ms: NonZeroU64,
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand, Debug, Clone, Copy, PartialEq, Eq)]
#[command(rename_all = "kebab-case")]
pub enum Command {
    ListDevices,
    Probe,
    Current,
    Sample,
}

impl Command {
    pub fn mtconnect_endpoint(self) -> Option<&'static str> {
        match self {
            Command::ListDevices => None,
            Command::Probe => Some("probe"),
            Command::Current => Some("current"),
            Command::Sample => Some("sample"),
        }
    }
}
