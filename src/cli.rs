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
    #[arg(long, global = true, env = "HAAS_IP")]
    pub ip: Option<IpAddr>,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ip_is_optional_so_cache_can_be_used() {
        let cli = Cli::try_parse_from(["haas-stats", "status"]).expect("status command should parse");

        assert!(cli.ip.is_none());
        assert!(matches!(cli.command, Some(Command::Status)));
    }

    #[test]
    fn parses_scan_network_and_limits() {
        let cli = Cli::try_parse_from([
            "haas-stats",
            "scan",
            "--network",
            "192.168.1.0/24",
            "--scan-timeout-ms",
            "250",
            "--concurrency",
            "16",
            "--max-hosts",
            "256",
        ])
        .expect("scan command should parse");

        let Some(Command::Scan(scan)) = cli.command else {
            panic!("expected scan command");
        };
        assert_eq!(scan.network.as_deref(), Some("192.168.1.0/24"));
        assert_eq!(scan.scan_timeout_ms.get(), 250);
        assert_eq!(scan.concurrency.get(), 16);
        assert_eq!(scan.max_hosts.get(), 256);
    }

    #[test]
    fn data_item_and_mt_path_conflict() {
        let err = Cli::try_parse_from([
            "haas-stats",
            "current",
            "--mt-path",
            "//DataItem[@type='EXECUTION']",
            "--data-item",
            "rstat",
        ])
        .expect_err("mutually exclusive query flags should fail");

        assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
    }
}
