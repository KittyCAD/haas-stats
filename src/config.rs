use std::{env, net::SocketAddr, path::Path};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::cli;

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct ServiceConfig {
    #[serde(default)]
    pub server: ServerConfig,
    #[serde(default)]
    pub haas: HaasConfig,
    #[serde(default)]
    pub discovery: DiscoveryConfig,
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
pub struct ServerConfig {
    #[serde(default = "default_bind_address")]
    pub bind_address: SocketAddr,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind_address: default_bind_address(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct HaasConfig {
    #[serde(default = "default_haas_port")]
    pub port: u16,
    #[serde(default)]
    pub device: Option<String>,
    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: u64,
    #[serde(default = "default_retries")]
    pub retries: u32,
    #[serde(default = "default_retry_delay_ms")]
    pub retry_delay_ms: u64,
}

impl Default for HaasConfig {
    fn default() -> Self {
        Self {
            port: default_haas_port(),
            device: None,
            timeout_ms: default_timeout_ms(),
            retries: default_retries(),
            retry_delay_ms: default_retry_delay_ms(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DiscoveryConfig {
    #[serde(default = "default_discovery_enabled")]
    pub enabled: bool,
    #[serde(default = "default_discovery_network")]
    pub network: String,
    #[serde(default = "default_discovery_refresh_interval_secs")]
    pub refresh_interval_secs: u64,
    #[serde(default = "default_discovery_scan_timeout_ms")]
    pub scan_timeout_ms: u64,
    #[serde(default)]
    pub scan_retries: u32,
    #[serde(default = "default_discovery_concurrency")]
    pub concurrency: usize,
    #[serde(default = "default_discovery_max_hosts")]
    pub max_hosts: usize,
}

impl Default for DiscoveryConfig {
    fn default() -> Self {
        Self {
            enabled: default_discovery_enabled(),
            network: default_discovery_network(),
            refresh_interval_secs: default_discovery_refresh_interval_secs(),
            scan_timeout_ms: default_discovery_scan_timeout_ms(),
            scan_retries: 0,
            concurrency: default_discovery_concurrency(),
            max_hosts: default_discovery_max_hosts(),
        }
    }
}

impl DiscoveryConfig {
    pub fn default_network() -> String {
        "192.168.1.0/24".to_string()
    }
}

fn default_bind_address() -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], 8080))
}

fn default_haas_port() -> u16 {
    8082
}

fn default_timeout_ms() -> u64 {
    cli::DEFAULT_TIMEOUT_MS
}

fn default_retries() -> u32 {
    cli::DEFAULT_RETRIES
}

fn default_retry_delay_ms() -> u64 {
    cli::DEFAULT_RETRY_DELAY_MS
}

fn default_discovery_enabled() -> bool {
    true
}

fn default_discovery_network() -> String {
    DiscoveryConfig::default_network()
}

fn default_discovery_refresh_interval_secs() -> u64 {
    300
}

fn default_discovery_scan_timeout_ms() -> u64 {
    500
}

fn default_discovery_concurrency() -> usize {
    64
}

fn default_discovery_max_hosts() -> usize {
    1024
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
