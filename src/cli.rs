use std::{
    net::{IpAddr, SocketAddr},
    num::{NonZeroU64, NonZeroUsize},
    path::PathBuf,
};

use clap::{Args, Parser, Subcommand};

pub const DEFAULT_RETRIES: u32 = 3;
pub const DEFAULT_RETRY_DELAY_MS: u64 = 250;
pub const DEFAULT_HAAS_PORT: u16 = 8082;
pub const DEFAULT_TIMEOUT_MS: u64 = 2_000;
pub const DEFAULT_SCAN_TIMEOUT_MS: u64 = DEFAULT_TIMEOUT_MS;
pub const DEFAULT_SCAN_RETRIES: u32 = DEFAULT_RETRIES;

#[derive(Parser, Debug)]
#[command(name = "haas-stats", version, about = "Haas MTConnect utility")]
pub struct Cli {
    #[arg(short, long, value_hint = clap::ValueHint::FilePath)]
    pub config: Option<PathBuf>,
    #[arg(long, env = "HAAS_STATS_BIND_ADDRESS")]
    pub bind_address: Option<SocketAddr>,
    #[arg(long, value_hint = clap::ValueHint::FilePath)]
    pub spec_file: Option<PathBuf>,
    #[arg(long)]
    pub dump_openapi_only: bool,
    #[arg(long, global = true, env = "HAAS_IP")]
    pub ip: Option<IpAddr>,
    #[arg(long, global = true, env = "HAAS_PORT")]
    pub port: Option<u16>,
    #[arg(long, global = true, env = "HAAS_DEVICE")]
    pub device: Option<String>,
    #[arg(long, global = true)]
    pub path: Option<String>,
    #[arg(long, global = true)]
    pub out: Option<PathBuf>,
    #[arg(long, global = true)]
    pub timeout_ms: Option<NonZeroU64>,
    #[arg(long, global = true)]
    pub retries: Option<u32>,
    #[arg(long, global = true)]
    pub retry_delay_ms: Option<u64>,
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
    /// Inspect or extend the enrollment in an existing --config TOML file.
    #[command(subcommand)]
    Machines(Machines),
    ListDevices,
    Scan(ScanArgs),
    Doctor,
    Status,
    Probe,
    Current(StreamQueryArgs),
    Sample(SampleArgs),
}

#[derive(Subcommand, Debug, Clone, PartialEq, Eq)]
pub enum Machines {
    /// Print enrolled machines, without probing the network.
    List,
    /// Add a controller. Restart the collector to use the updated configuration.
    Add {
        #[arg(long)]
        id: String,
        #[arg(long)]
        name: String,
        #[arg(long)]
        address: IpAddr,
        /// Validate and show the result without modifying the file.
        #[arg(long)]
        dry_run: bool,
    },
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
    #[arg(long, default_value = "2000")]
    pub scan_timeout_ms: NonZeroU64,
    #[arg(long, default_value_t = DEFAULT_SCAN_RETRIES)]
    pub scan_retries: u32,
    #[arg(long, default_value = "64")]
    pub concurrency: NonZeroUsize,
    #[arg(long, default_value = "1024")]
    pub max_hosts: NonZeroUsize,
}

impl Command {
    pub fn mtconnect_endpoint(&self) -> Option<&'static str> {
        match self {
            Command::ListDevices | Command::Machines(_) => None,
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

impl Cli {
    pub fn haas_port(&self) -> u16 {
        self.port.unwrap_or(DEFAULT_HAAS_PORT)
    }

    pub fn timeout_ms(&self) -> u64 {
        self.timeout_ms.map(NonZeroU64::get).unwrap_or(DEFAULT_TIMEOUT_MS)
    }

    pub fn retries(&self) -> u32 {
        self.retries.unwrap_or(DEFAULT_RETRIES)
    }

    pub fn retry_delay_ms(&self) -> u64 {
        self.retry_delay_ms.unwrap_or(DEFAULT_RETRY_DELAY_MS)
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
    fn scan_defaults_match_interactive_client_patience() {
        let cli = Cli::try_parse_from(["haas-stats", "scan"]).expect("scan command should parse");

        let Some(Command::Scan(scan)) = cli.command else {
            panic!("expected scan command");
        };
        assert_eq!(scan.scan_timeout_ms.get(), DEFAULT_SCAN_TIMEOUT_MS);
        assert_eq!(scan.scan_retries, DEFAULT_SCAN_RETRIES);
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

    #[test]
    fn parses_server_options_without_subcommand() {
        let cli = Cli::try_parse_from([
            "haas-stats",
            "--bind-address",
            "127.0.0.1:9000",
            "--spec-file",
            "openapi/api.json",
        ])
        .expect("server options should parse");

        assert_eq!(
            cli.bind_address.map(|addr| addr.to_string()).as_deref(),
            Some("127.0.0.1:9000")
        );
        assert_eq!(cli.spec_file.as_deref(), Some(std::path::Path::new("openapi/api.json")));
        assert!(cli.command.is_none());
    }

    #[test]
    fn parses_dump_openapi_only_flag() {
        let cli = Cli::try_parse_from(["haas-stats", "--dump-openapi-only", "--spec-file", "openapi/api.json"])
            .expect("OpenAPI dump flags should parse");

        assert!(cli.dump_openapi_only);
        assert_eq!(cli.spec_file.as_deref(), Some(std::path::Path::new("openapi/api.json")));
        assert!(cli.command.is_none());
    }
}
