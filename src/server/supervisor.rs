use std::{env, fs, time::Duration};

use anyhow::{Context as _, Result, bail};
use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::config::ServiceConfig;

const SUPERVISOR: &str = "http://supervisor";

#[derive(Deserialize)]
struct Envelope<T> {
    result: String,
    data: T,
}

#[derive(Deserialize)]
struct AppInfo {
    hostname: String,
}

#[derive(Deserialize)]
struct DiscoveryInfo {
    uuid: String,
}

#[derive(Serialize)]
struct Announcement<'a> {
    service: &'static str,
    config: Connection<'a>,
}

#[derive(Serialize)]
struct Connection<'a> {
    backend_url: String,
    token: &'a str,
}

pub fn announce_if_configured(config: &ServiceConfig) -> Result<()> {
    if env::var("HAAS_STATS_SUPERVISOR").as_deref() != Ok("true") {
        return Ok(());
    }

    let supervisor_token = env::var("SUPERVISOR_TOKEN").context("Supervisor credential is unavailable")?;
    let token_file = config
        .telemetry
        .token_file
        .as_ref()
        .context("configure a telemetry token for Supervisor")?;
    let read_token = fs::read_to_string(token_file).context("could not read telemetry credential")?;
    let client = Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .build()
        .context("configure Supervisor HTTP client")?;
    let port = config.server.bind_address.port();

    // Supervisor can finish starting after the app. Keep the server available
    // while retrying discovery, and let the server runtime own the task.
    tokio::spawn(async move {
        loop {
            if announce(&client, &supervisor_token, read_token.trim(), port)
                .await
                .is_ok()
            {
                break;
            }
            eprintln!("Supervisor discovery unavailable; retrying in 30 seconds");
            tokio::time::sleep(Duration::from_secs(30)).await;
        }
    });
    Ok(())
}

async fn announce(client: &Client, supervisor_token: &str, read_token: &str, port: u16) -> Result<()> {
    let info: Envelope<AppInfo> = client
        .get(format!("{SUPERVISOR}/addons/self/info"))
        .bearer_auth(supervisor_token)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let hostname = info.data.hostname;
    if info.result != "ok"
        || hostname.is_empty()
        || hostname.len() > 253
        || !hostname
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.'))
    {
        bail!("invalid Supervisor hostname");
    }

    let result: Envelope<DiscoveryInfo> = client
        .post(format!("{SUPERVISOR}/discovery"))
        .bearer_auth(supervisor_token)
        .json(&Announcement {
            service: "haas_stats",
            config: Connection {
                backend_url: format!("http://{hostname}:{port}"),
                token: read_token,
            },
        })
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    if result.result != "ok" || result.data.uuid.is_empty() {
        bail!("Supervisor did not register Haas Stats");
    }
    Ok(())
}
