use std::{net::IpAddr, time::Duration};

use anyhow::{Context as _, Result};

use crate::{
    config::ServiceConfig,
    haas::{HaasClient, HaasClientConfig, RetryPolicy},
};

pub struct Context {
    pub config: ServiceConfig,
    pub schema: serde_json::Value,
}

impl Context {
    pub fn new(config: ServiceConfig, schema: serde_json::Value) -> Self {
        Self { config, schema }
    }

    pub fn haas_client(&self, ip: IpAddr, port: Option<u16>) -> Result<HaasClient> {
        let config = HaasClientConfig::new(
            ip,
            port.unwrap_or(self.config.haas.port),
            Duration::from_millis(self.config.haas.timeout_ms),
            RetryPolicy::new(
                self.config.haas.retries,
                Duration::from_millis(self.config.haas.retry_delay_ms),
            ),
        );
        HaasClient::new(config).context("failed to configure Haas HTTP client")
    }
}
