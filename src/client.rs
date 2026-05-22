use std::{net::IpAddr, time::Duration};

use anyhow::{Context, Result};

use crate::{
    cli::{Cli, ScanArgs},
    haas::{HaasClient, HaasClientConfig, RetryPolicy},
};

#[derive(Debug, Clone, Copy)]
pub(crate) struct ClientSettings {
    port: u16,
    timeout: Duration,
    retries: u32,
    retry_delay: Duration,
}

impl ClientSettings {
    pub(crate) fn from_args(args: &Cli) -> Self {
        Self {
            port: args.port,
            timeout: Duration::from_millis(args.timeout_ms.get()),
            retries: args.retries,
            retry_delay: Duration::from_millis(args.retry_delay_ms),
        }
    }

    pub(crate) fn for_scan(args: &Cli, scan_args: &ScanArgs) -> Self {
        Self {
            port: args.port,
            timeout: Duration::from_millis(scan_args.scan_timeout_ms.get()),
            retries: scan_args.scan_retries,
            retry_delay: Duration::from_millis(args.retry_delay_ms),
        }
    }

    pub(crate) fn with_port(self, port: u16) -> Self {
        Self { port, ..self }
    }

    pub(crate) fn port(self) -> u16 {
        self.port
    }

    pub(crate) fn client(self, ip: IpAddr) -> Result<HaasClient> {
        let config = HaasClientConfig::new(
            ip,
            self.port,
            self.timeout,
            RetryPolicy::new(self.retries, self.retry_delay),
        );
        HaasClient::new(config).context("failed to configure Haas HTTP client")
    }
}
