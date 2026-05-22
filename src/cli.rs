use std::{
    net::IpAddr,
    num::{NonZeroU64, NonZeroUsize},
    path::PathBuf,
};

use clap::{Args, Parser, Subcommand};

pub const DEFAULT_RETRIES: u32 = 3;
pub const DEFAULT_RETRY_DELAY_MS: u64 = 250;

#[derive(Parser, Debug)]
#[command(name = "haas-stats", version, about = "Haas MTConnect utility")]
pub struct Cli {
    #[arg(long, global = true, env = "HAAS_IP", default_value = "192.168.1.246")]
    pub ip: IpAddr,
    #[arg(long, global = true, env = "HAAS_PORT", default_value_t = 8082)]
    pub port: u16,
    #[arg(long, global = true, env = "HAAS_DEVICE")]
    pub device: Option<String>,
    #[arg(long, global = true)]
    pub path: Option<String>,
    #[arg(long, global = true)]
    pub out: Option<PathBuf>,
    #[arg(long, global = true, default_value = "2000")]
    pub timeout_ms: NonZeroU64,
    #[arg(long, global = true, default_value_t = DEFAULT_RETRIES)]
    pub retries: u32,
    #[arg(long, global = true, default_value_t = DEFAULT_RETRY_DELAY_MS)]
    pub retry_delay_ms: u64,
    #[arg(long, global = true, conflicts_with_all = ["xml", "human", "ndjson"])]
    pub json: bool,
    #[arg(long, global = true, conflicts_with_all = ["json", "human", "ndjson"])]
    pub xml: bool,
    #[arg(long, global = true, conflicts_with_all = ["json", "xml", "ndjson"])]
    pub human: bool,
    #[arg(long, global = true, conflicts_with_all = ["json", "xml", "human"])]
    pub ndjson: bool,
    #[arg(long, global = true, conflicts_with_all = ["json", "xml"])]
    pub follow: bool,
    #[arg(long, global = true, default_value = "1000")]
    pub interval_ms: NonZeroU64,
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand, Debug, Clone, PartialEq, Eq)]
#[command(rename_all = "kebab-case")]
pub enum Command {
    ListDevices,
    Scan(ScanArgs),
    Doctor,
    Status,
    Probe,
    Current(StreamQueryArgs),
    Sample(SampleArgs),
}

#[derive(Args, Debug, Clone, Default, PartialEq, Eq)]
pub struct StreamQueryArgs {
    #[arg(long = "mt-path", conflicts_with = "data_item")]
    pub mt_path: Option<String>,
    #[arg(long)]
    pub data_item: Option<String>,
}

#[derive(Args, Debug, Clone, Default, PartialEq, Eq)]
pub struct SampleArgs {
    #[command(flatten)]
    pub query: StreamQueryArgs,
    #[arg(long)]
    pub from: Option<u64>,
    #[arg(long)]
    pub count: Option<NonZeroU64>,
}

#[derive(Args, Debug, Clone, PartialEq, Eq)]
pub struct ScanArgs {
    #[arg(long)]
    pub network: Option<String>,
    #[arg(long, default_value = "500")]
    pub scan_timeout_ms: NonZeroU64,
    #[arg(long, default_value_t = 0)]
    pub scan_retries: u32,
    #[arg(long, default_value = "64")]
    pub concurrency: NonZeroUsize,
    #[arg(long, default_value = "1024")]
    pub max_hosts: NonZeroUsize,
}

impl Command {
    pub fn default_command() -> Self {
        Self::Current(StreamQueryArgs::default())
    }

    pub fn mtconnect_endpoint(&self) -> Option<&'static str> {
        match self {
            Command::ListDevices => None,
            Command::Scan(_) => None,
            Command::Doctor => None,
            Command::Status => Some("current"),
            Command::Probe => Some("probe"),
            Command::Current(_) => Some("current"),
            Command::Sample(_) => Some("sample"),
        }
    }

    pub fn is_probe(&self) -> bool {
        matches!(self, Command::Probe)
    }

    pub fn is_sample(&self) -> bool {
        matches!(self, Command::Sample(_))
    }
}
