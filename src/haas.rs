use std::{fmt, net::IpAddr, time::Duration};

use reqwest::{
    Client,
    header::{ACCEPT, CONNECTION, HOST, USER_AGENT},
};
use thiserror::Error;

use crate::mtconnect;

#[derive(Debug, Clone)]
pub struct HaasClient {
    ip: IpAddr,
    port: u16,
    http: Client,
    retry: RetryPolicy,
}

#[derive(Debug, Clone, Copy)]
pub struct HaasClientConfig {
    pub ip: IpAddr,
    pub port: u16,
    pub timeout: Duration,
    pub retry: RetryPolicy,
}

#[derive(Debug, Clone, Copy)]
pub struct RetryPolicy {
    retries: u32,
    delay: Duration,
}

impl RetryPolicy {
    pub fn new(retries: u32, delay: Duration) -> Self {
        Self { retries, delay }
    }

    fn attempts(self) -> u32 {
        self.retries.saturating_add(1)
    }

    fn delay_for(self, completed_attempts: u32) -> Duration {
        self.delay.saturating_mul(completed_attempts)
    }
}

impl HaasClient {
    pub fn new(config: HaasClientConfig) -> Result<Self> {
        // Haas NGC's embedded HTTP server is picky; keep reqwest's wire shape close to curl.
        let http = Client::builder()
            .connect_timeout(config.timeout)
            .timeout(config.timeout)
            .http1_only()
            .http1_title_case_headers()
            .pool_max_idle_per_host(0)
            .no_proxy()
            .build()
            .map_err(HaasError::BuildClient)?;

        Ok(Self {
            ip: config.ip,
            port: config.port,
            http,
            retry: config.retry,
        })
    }

    pub async fn get(&self, path: &str) -> Result<Vec<u8>> {
        let url = format_http_url(self.ip, self.port, path);
        let host = host_header(self.ip, self.port);
        let attempts = self.retry.attempts();
        let mut attempt = 1;

        loop {
            match http_get_once(&self.http, &url, &host).await {
                Ok(body) => return Ok(body),
                Err(err) if attempt < attempts && is_retryable_http_error(&err) => {
                    tokio::time::sleep(self.retry.delay_for(attempt)).await;
                    attempt = attempt.saturating_add(1);
                }
                Err(err) => return Err(RequestError::new(url, attempt, err).into()),
            }
        }
    }

    pub async fn discover_devices(&self) -> Result<Vec<String>> {
        let body = self.get("/").await?;
        let body = String::from_utf8(body)?;
        let devices = mtconnect::parse_devices(&body)?;
        Ok(devices.device_names())
    }

    pub async fn fetch_units(&self, device_name: &str) -> Result<mtconnect::UnitsMap> {
        let path = format!("/{device_name}/probe");
        let body = self.get(&path).await?;
        let xml = String::from_utf8(body)?;
        let devices = mtconnect::parse_devices(&xml)?;
        Ok(mtconnect::collect_units(&devices))
    }

    pub fn endpoint(&self) -> String {
        format!("http://{}:{}", self.ip, self.port)
    }
}

pub type Result<T> = std::result::Result<T, HaasError>;

#[derive(Debug, Error)]
pub enum HaasError {
    #[error("failed to build HTTP client")]
    BuildClient(#[source] reqwest::Error),
    #[error(transparent)]
    Request(#[from] RequestError),
    #[error("MTConnect response was not valid UTF-8")]
    Utf8(#[from] std::string::FromUtf8Error),
    #[error("failed to parse MTConnect devices")]
    ParseDevices(#[from] quick_xml::DeError),
}

#[derive(Debug, Error)]
#[error("GET {url} failed{attempts}: {source}")]
pub struct RequestError {
    url: String,
    attempts: RequestAttempts,
    source: reqwest::Error,
}

impl RequestError {
    fn new(url: String, attempts: u32, source: reqwest::Error) -> Self {
        Self {
            url,
            attempts: RequestAttempts(attempts),
            source,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct RequestAttempts(u32);

impl fmt::Display for RequestAttempts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 > 1 {
            write!(f, " after {} attempts", self.0)?;
        }
        Ok(())
    }
}

async fn http_get_once(client: &Client, url: &str, host: &str) -> std::result::Result<Vec<u8>, reqwest::Error> {
    let response = client
        .get(url)
        .header(HOST, host)
        .header(USER_AGENT, "haas-stats")
        .header(ACCEPT, "*/*")
        .header(CONNECTION, "close")
        .send()
        .await?
        .error_for_status()?;
    Ok(response.bytes().await?.to_vec())
}

fn is_retryable_http_error(err: &reqwest::Error) -> bool {
    err.status().is_none() && (err.is_timeout() || err.is_connect() || err.is_body())
}

fn host_header(ip: IpAddr, port: u16) -> String {
    match ip {
        IpAddr::V4(_) => format!("{ip}:{port}"),
        IpAddr::V6(_) => format!("[{ip}]:{port}"),
    }
}

fn format_http_url(ip: IpAddr, port: u16, path: &str) -> String {
    format!("http://{}{path}", host_header(ip, port))
}

#[cfg(test)]
mod tests {
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

    use super::*;

    #[test]
    fn host_header_includes_port() {
        assert_eq!(
            host_header(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 55)), 8082),
            "192.168.1.55:8082"
        );
        assert_eq!(host_header(IpAddr::V6(Ipv6Addr::LOCALHOST), 8082), "[::1]:8082");
    }

    #[test]
    fn formats_request_url() {
        assert_eq!(
            format_http_url(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 55)), 8082, "/VF-3SSYT/current"),
            "http://192.168.1.55:8082/VF-3SSYT/current"
        );
    }

    #[test]
    fn retry_delay_scales_with_attempt_number() {
        let retry = RetryPolicy::new(3, Duration::from_millis(250));

        assert_eq!(retry.attempts(), 4);
        assert_eq!(retry.delay_for(3), Duration::from_millis(750));
    }
}
