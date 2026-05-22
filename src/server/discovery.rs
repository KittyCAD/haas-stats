use std::{sync::Arc, time::Duration};

use anyhow::Result;
use tokio::sync::{Mutex, RwLock};

use crate::{
    client::ClientSettings,
    config::ServiceConfig,
    scan::{self, CachedMachine, DiscoveryReport, MachineCache},
};

pub struct MachineRegistry {
    cache: RwLock<MachineCache>,
    refresh_lock: Mutex<()>,
}

impl MachineRegistry {
    pub fn from_disk_cache() -> Self {
        let cache = match MachineCache::load() {
            Ok(cache) => cache,
            Err(err) => {
                eprintln!("Warning: failed to load Haas machine cache: {err:#}");
                MachineCache::default()
            }
        };
        Self {
            cache: RwLock::new(cache),
            refresh_lock: Mutex::new(()),
        }
    }

    pub async fn snapshot(&self) -> MachineCache {
        self.cache.read().await.clone()
    }

    pub fn start_auto_discovery(self: Arc<Self>, config: ServiceConfig) {
        if !config.discovery.enabled {
            return;
        }

        tokio::spawn(async move {
            loop {
                match self.refresh_now(&config).await {
                    Ok(report) => {
                        eprintln!(
                            "Haas discovery refreshed: network={} scanned={} found={}",
                            report.network,
                            report.scanned,
                            report.found.len()
                        );
                    }
                    Err(err) => eprintln!("Warning: Haas discovery refresh failed: {err:#}"),
                }

                if config.discovery.refresh_interval_secs == 0 {
                    break;
                }
                tokio::time::sleep(Duration::from_secs(config.discovery.refresh_interval_secs)).await;
            }
        });
    }

    pub async fn refresh_now(&self, config: &ServiceConfig) -> Result<DiscoveryReport> {
        let _guard = self.refresh_lock.lock().await;
        let settings = ClientSettings::new(
            config.haas.port,
            Duration::from_millis(config.discovery.scan_timeout_ms),
            config.discovery.scan_retries,
            Duration::from_millis(config.haas.retry_delay_ms),
        );
        let report = scan::discover_network(
            &config.discovery.network,
            settings,
            config.discovery.concurrency,
            config.discovery.max_hosts,
        )
        .await?;

        let mut cache = self.cache.write().await;
        cache.merge(report.found.iter().map(CachedMachine::from_scan_machine));
        cache.save()?;

        Ok(report)
    }
}
