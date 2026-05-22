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
        self.haas.timeout_ms = cli.timeout_ms.get();
        self.haas.retries = cli.retries;
        self.haas.retry_delay_ms = cli.retry_delay_ms;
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

fn default_bind_address() -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], 8080))
}

fn default_haas_port() -> u16 {
    8082
}

fn default_timeout_ms() -> u64 {
    2_000
}

fn default_retries() -> u32 {
    cli::DEFAULT_RETRIES
}

fn default_retry_delay_ms() -> u64 {
    cli::DEFAULT_RETRY_DELAY_MS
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
    }

    #[test]
    fn explicit_bind_address_overrides_default() {
        let bind_address = "127.0.0.1:9000".parse().expect("test socket address");

        let config = ServiceConfig::default().with_bind_address(Some(bind_address));

        assert_eq!(config.server.bind_address, bind_address);
    }
}
