use std::{net::IpAddr, sync::Arc, time::Duration};

use anyhow::{Context as _, Result};

use crate::{
    config::ServiceConfig,
    haas::{HaasClient, HaasClientConfig, RetryPolicy},
    server::{discovery::MachineRegistry, telemetry::Telemetry},
};

pub struct Context {
    pub config: ServiceConfig,
    pub schema: serde_json::Value,
    pub machines: Arc<MachineRegistry>,
    pub telemetry: Telemetry,
}

impl Context {
    pub fn new(config: ServiceConfig, schema: serde_json::Value) -> Result<Self> {
        let telemetry = Telemetry::start(&config)?;
        Ok(Self {
            config,
            schema,
            machines: Arc::new(MachineRegistry::from_disk_cache()),
            telemetry,
        })
    }

    pub fn start_auto_discovery(self: &Arc<Self>) {
        if self.config.server.legacy_api {
            self.machines.clone().start_auto_discovery(self.config.clone());
        }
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
