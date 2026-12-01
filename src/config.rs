use std::{
    env,
    net::{IpAddr, SocketAddr},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::cli;

pub const DEFAULT_DISCOVERY_NETWORK: &str = "192.168.1.0/24";

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct ServiceConfig {
    pub server: ServerConfig,
    pub haas: HaasConfig,
    pub discovery: DiscoveryConfig,
    pub telemetry: TelemetryConfig,
}

impl ServiceConfig {
    pub fn load(path: Option<&Path>) -> Result<Self> {
        let mut config = if let Some(path) = path {
            let raw = std::fs::read_to_string(path)
                .with_context(|| format!("failed to read config file {}", path.display()))?;
            toml::from_str(&raw).with_context(|| format!("failed to parse config file {}", path.display()))?
        } else {
            Self::default()
        };

        config.apply_env_overrides()?;
        Ok(config)
    }

    fn apply_env_overrides(&mut self) -> Result<()> {
        if let Ok(bind_address) = env::var("HAAS_STATS_BIND_ADDRESS") {
            self.server.bind_address = bind_address
                .parse()
                .context("HAAS_STATS_BIND_ADDRESS must be a socket address")?;
        }
        if let Some(path) = env::var_os("HAAS_STATS_TOKEN_FILE") {
            self.telemetry.token_file = Some(PathBuf::from(path));
        }
        if let Ok(enabled) = env::var("HAAS_STATS_LEGACY_API") {
            self.server.legacy_api = parse_bool_env("HAAS_STATS_LEGACY_API", &enabled)?;
        }
        if let Ok(port) = env::var("HAAS_PORT") {
            self.haas.port = port.parse().context("HAAS_PORT must be a TCP port")?;
        }
        if let Ok(device) = env::var("HAAS_DEVICE") {
            self.haas.device = Some(device);
        }
        if let Ok(timeout_ms) = env::var("HAAS_TIMEOUT_MS") {
            self.haas.timeout_ms = timeout_ms.parse().context("HAAS_TIMEOUT_MS must be milliseconds")?;
        }
        if let Ok(retries) = env::var("HAAS_RETRIES") {
            self.haas.retries = retries.parse().context("HAAS_RETRIES must be an integer")?;
        }
        if let Ok(retry_delay_ms) = env::var("HAAS_RETRY_DELAY_MS") {
            self.haas.retry_delay_ms = retry_delay_ms
                .parse()
                .context("HAAS_RETRY_DELAY_MS must be milliseconds")?;
        }
        if let Ok(enabled) = env::var("HAAS_DISCOVERY_ENABLED") {
            self.discovery.enabled = parse_bool_env("HAAS_DISCOVERY_ENABLED", &enabled)?;
        }
        if let Ok(network) = env::var("HAAS_DISCOVERY_NETWORK") {
            self.discovery.network = network;
        }
        if let Ok(refresh_interval_secs) = env::var("HAAS_DISCOVERY_REFRESH_INTERVAL_SECS") {
            self.discovery.refresh_interval_secs = refresh_interval_secs
                .parse()
                .context("HAAS_DISCOVERY_REFRESH_INTERVAL_SECS must be seconds")?;
        }
        if let Ok(scan_timeout_ms) = env::var("HAAS_DISCOVERY_SCAN_TIMEOUT_MS") {
            self.discovery.scan_timeout_ms = scan_timeout_ms
                .parse()
                .context("HAAS_DISCOVERY_SCAN_TIMEOUT_MS must be milliseconds")?;
        }
        if let Ok(scan_retries) = env::var("HAAS_DISCOVERY_SCAN_RETRIES") {
            self.discovery.scan_retries = scan_retries
                .parse()
                .context("HAAS_DISCOVERY_SCAN_RETRIES must be an integer")?;
        }
        if let Ok(concurrency) = env::var("HAAS_DISCOVERY_CONCURRENCY") {
            self.discovery.concurrency = concurrency
                .parse()
                .context("HAAS_DISCOVERY_CONCURRENCY must be an integer")?;
        }
        if let Ok(max_hosts) = env::var("HAAS_DISCOVERY_MAX_HOSTS") {
            self.discovery.max_hosts = max_hosts
                .parse()
                .context("HAAS_DISCOVERY_MAX_HOSTS must be an integer")?;
        }
        Ok(())
    }

    pub fn with_bind_address(mut self, bind_address: Option<SocketAddr>) -> Self {
        if let Some(bind_address) = bind_address {
            self.server.bind_address = bind_address;
        }
        self
    }

    pub fn with_cli_overrides(mut self, cli: &cli::Cli) -> Self {
        if let Some(port) = cli.port {
            self.haas.port = port;
        }
        if let Some(device) = &cli.device {
            self.haas.device = Some(device.clone());
        }
        if let Some(timeout_ms) = cli.timeout_ms {
            self.haas.timeout_ms = timeout_ms.get();
        }
        if let Some(retries) = cli.retries {
            self.haas.retries = retries;
        }
        if let Some(retry_delay_ms) = cli.retry_delay_ms {
            self.haas.retry_delay_ms = retry_delay_ms;
        }
        self
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ServerConfig {
    pub bind_address: SocketAddr,
    pub legacy_api: bool,
    pub ingress_peer: Option<IpAddr>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind_address: SocketAddr::from(([127, 0, 0, 1], 8080)),
            legacy_api: true,
            ingress_peer: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct TelemetryConfig {
    pub poll_interval_secs: u64,
    pub token_file: Option<PathBuf>,
    pub machines: Vec<MachineEnrollment>,
}

impl Default for TelemetryConfig {
    fn default() -> Self {
        Self {
            poll_interval_secs: 5,
            token_file: None,
            machines: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MachineEnrollment {
    pub id: String,
    pub name: String,
    pub address: IpAddr,
    pub port: Option<u16>,
    pub device: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct HaasConfig {
    pub port: u16,
    pub device: Option<String>,
    pub timeout_ms: u64,
    pub retries: u32,
    pub retry_delay_ms: u64,
}

impl Default for HaasConfig {
    fn default() -> Self {
        Self {
            port: cli::DEFAULT_HAAS_PORT,
            device: None,
            timeout_ms: cli::DEFAULT_TIMEOUT_MS,
            retries: cli::DEFAULT_RETRIES,
            retry_delay_ms: cli::DEFAULT_RETRY_DELAY_MS,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct DiscoveryConfig {
    pub enabled: bool,
    pub network: String,
    pub refresh_interval_secs: u64,
    pub scan_timeout_ms: u64,
    pub scan_retries: u32,
    pub concurrency: usize,
    pub max_hosts: usize,
}

impl Default for DiscoveryConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            network: DEFAULT_DISCOVERY_NETWORK.to_string(),
            refresh_interval_secs: 300,
            scan_timeout_ms: cli::DEFAULT_SCAN_TIMEOUT_MS,
            scan_retries: cli::DEFAULT_SCAN_RETRIES,
            concurrency: 64,
            max_hosts: 1024,
        }
    }
}

fn parse_bool_env(name: &str, raw: &str) -> Result<bool> {
    match raw {
        "1" | "true" | "TRUE" | "yes" | "YES" | "on" | "ON" => Ok(true),
        "0" | "false" | "FALSE" | "no" | "NO" | "off" | "OFF" => Ok(false),
        _ => anyhow::bail!("{name} must be a boolean"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_service_config_uses_local_server_port_and_haas_mtconnect_port() {
        let config = ServiceConfig::default();

        assert_eq!(config.server.bind_address.to_string(), "127.0.0.1:8080");
        assert_eq!(config.haas.port, 8082);
        assert_eq!(config.haas.timeout_ms, 2_000);
        assert!(config.discovery.enabled);
        assert_eq!(config.discovery.network, "192.168.1.0/24");
        assert_eq!(config.discovery.refresh_interval_secs, 300);
        assert_eq!(config.discovery.scan_timeout_ms, 2_000);
        assert_eq!(config.discovery.scan_retries, 3);
    }

    #[test]
    fn explicit_bind_address_overrides_default() {
        let bind_address = "127.0.0.1:9000".parse().expect("test socket address");

        let config = ServiceConfig::default().with_bind_address(Some(bind_address));

        assert_eq!(config.server.bind_address, bind_address);
    }

    #[test]
    fn toml_config_can_disable_or_tune_discovery() {
        let config: ServiceConfig = toml::from_str(
            r#"
            [discovery]
            enabled = false
            network = "192.168.7.0/24"
            refresh_interval_secs = 30
            scan_timeout_ms = 250
            concurrency = 16
            max_hosts = 256
            "#,
        )
        .expect("config should parse");

        assert!(!config.discovery.enabled);
        assert_eq!(config.discovery.network, "192.168.7.0/24");
        assert_eq!(config.discovery.refresh_interval_secs, 30);
        assert_eq!(config.discovery.scan_timeout_ms, 250);
        assert_eq!(config.discovery.concurrency, 16);
        assert_eq!(config.discovery.max_hosts, 256);
    }
}
