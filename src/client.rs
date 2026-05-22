use std::{net::IpAddr, time::Duration};

use anyhow::{Context, Result};

use crate::{
    cli::{Cli, ScanArgs},
    haas::{HaasClient, HaasClientConfig, RetryPolicy},
};

#[derive(Debug, Clone, Copy)]
pub struct ClientSettings {
    port: u16,
    timeout: Duration,
    retries: u32,
    retry_delay: Duration,
}

impl ClientSettings {
    pub fn new(port: u16, timeout: Duration, retries: u32, retry_delay: Duration) -> Self {
        Self {
            port,
            timeout,
            retries,
            retry_delay,
        }
    }

    pub fn from_args(args: &Cli) -> Self {
        Self::new(
            args.haas_port(),
            Duration::from_millis(args.timeout_ms()),
            args.retries(),
            Duration::from_millis(args.retry_delay_ms()),
        )
    }

    pub fn for_scan(args: &Cli, scan_args: &ScanArgs) -> Self {
        Self::new(
            args.haas_port(),
            Duration::from_millis(scan_args.scan_timeout_ms.get()),
            scan_args.scan_retries,
            Duration::from_millis(args.retry_delay_ms()),
        )
    }

    pub fn with_port(self, port: u16) -> Self {
        Self { port, ..self }
    }

    pub fn port(self) -> u16 {
        self.port
    }

    pub fn timeout(self) -> Duration {
        self.timeout
    }

    pub fn client(self, ip: IpAddr) -> Result<HaasClient> {
        let config = HaasClientConfig::new(
            ip,
            self.port,
            self.timeout,
            RetryPolicy::new(self.retries, self.retry_delay),
        );
        HaasClient::new(config).context("failed to configure Haas HTTP client")
    }
}
