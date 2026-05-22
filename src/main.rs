mod mtconnect;

use std::{error::Error, fmt, fs, io::Write, net::IpAddr, path::PathBuf, time::Duration};

use clap::{Parser, Subcommand};
use reqwest::{
    Client,
    header::{ACCEPT, CONNECTION, HOST, USER_AGENT},
};
const DEFAULT_TIMEOUT_MS: u64 = 2_000;
const DEFAULT_RETRIES: u32 = 3;
const DEFAULT_RETRY_DELAY_MS: u64 = 250;

#[derive(Parser, Debug)]
#[command(name = "haas-stats", version, about = "Haas MTConnect utility")]
struct Cli {
    #[arg(long, default_value = "192.168.1.246")]
    ip: IpAddr,
    #[arg(long, default_value_t = 8082)]
    port: u16,
    #[arg(long)]
    device: Option<String>,
    #[arg(long)]
    path: Option<String>,
    #[arg(long)]
    out: Option<PathBuf>,
    #[arg(long, default_value_t = DEFAULT_TIMEOUT_MS)]
    timeout_ms: u64,
    #[arg(long, default_value_t = DEFAULT_RETRIES)]
    retries: u32,
    #[arg(long, default_value_t = DEFAULT_RETRY_DELAY_MS)]
    retry_delay_ms: u64,
    #[arg(long, conflicts_with_all = ["xml", "human"])]
    json: bool,
    #[arg(long, conflicts_with_all = ["json", "human"])]
    xml: bool,
    #[arg(long, conflicts_with_all = ["json", "xml"])]
    human: bool,
    #[arg(long, conflicts_with_all = ["json", "xml"])]
    follow: bool,
    #[arg(long, default_value_t = 1000)]
    interval_ms: u64,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand, Debug, Clone, Copy, PartialEq, Eq)]
#[command(rename_all = "kebab-case")]
enum Command {
    ListDevices,
    Probe,
    Current,
    Sample,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputFormat {
    Json,
    Xml,
    Human,
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    if let Err(err) = run().await {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    run_command(cli).await
}

async fn run_command(args: Cli) -> Result<(), Box<dyn Error>> {
    let http_config = HttpConfig::from_cli(&args)?;
    let command = args.command.unwrap_or(Command::Current);
    let output_format = resolve_output_format(&args);

    if command == Command::ListDevices {
        if output_format == OutputFormat::Xml {
            return Err("--xml is not supported for list-devices".into());
        }
        if args.path.is_some() {
            return Err("--path is not supported for list-devices".into());
        }
        if args.device.is_some() {
            return Err("--device is not supported for list-devices".into());
        }
        if args.follow {
            return Err("--follow is not supported for list-devices".into());
        }

        let body = http_get(&http_config, "/").await?;
        let xml = String::from_utf8(body)?;
        let devices = mtconnect::parse_devices(&xml)?;

        match output_format {
            OutputFormat::Human => {
                let output = mtconnect::ParsedDocument::Devices(devices).human(None);
                write_output(&output, args.out.as_ref())?;
            }
            OutputFormat::Json => {
                let names = devices.device_names();
                let json = serde_json::to_string_pretty(&names)?;
                write_output(&json, args.out.as_ref())?;
            }
            OutputFormat::Xml => unreachable!("xml rejected earlier"),
        }
        return Ok(());
    }

    let (path, device_name) = resolve_path(&args, command, &http_config).await?;

    let units = if output_format == OutputFormat::Human && command != Command::Probe {
        match fetch_units(&http_config, device_name.as_deref()).await {
            Ok(units) => Some(units),
            Err(err) => {
                eprintln!("Warning: failed to load units from probe: {err}");
                None
            }
        }
    } else {
        None
    };

    if args.follow && output_format != OutputFormat::Human {
        return Err("--follow requires human-readable output".into());
    }

    if args.follow && args.out.is_some() {
        return Err("--follow cannot be used with --out".into());
    }

    let mut first = true;
    loop {
        let body = http_get(&http_config, &path).await?;
        let output = render_output(body, output_format, units.as_ref())?;

        if args.follow {
            if !first {
                println!();
            }
            first = false;
            println!("{output}");
            let _ = std::io::stdout().flush();
            tokio::time::sleep(Duration::from_millis(args.interval_ms)).await;
            continue;
        }

        write_output(&output, args.out.as_ref())?;
        break;
    }

    Ok(())
}

#[derive(Debug, Clone)]
struct HttpConfig {
    ip: IpAddr,
    port: u16,
    client: Client,
    retries: u32,
    retry_delay: Duration,
}

impl HttpConfig {
    fn from_cli(args: &Cli) -> Result<Self, Box<dyn Error>> {
        if args.timeout_ms == 0 {
            return Err("--timeout-ms must be greater than 0".into());
        }

        let timeout = Duration::from_millis(args.timeout_ms);
        // Haas NGC's embedded HTTP server is picky; keep reqwest's wire shape close to curl.
        let client = Client::builder()
            .connect_timeout(timeout)
            .timeout(timeout)
            .http1_only()
            .http1_title_case_headers()
            .pool_max_idle_per_host(0)
            .no_proxy()
            .build()?;

        Ok(Self {
            ip: args.ip,
            port: args.port,
            client,
            retries: args.retries,
            retry_delay: Duration::from_millis(args.retry_delay_ms),
        })
    }

    fn attempts(&self) -> u32 {
        self.retries.saturating_add(1)
    }

    fn retry_delay_for(&self, completed_attempts: u32) -> Duration {
        self.retry_delay.saturating_mul(completed_attempts)
    }
}

fn normalize_path(raw: &str) -> String {
    if raw.starts_with('/') {
        raw.to_string()
    } else {
        format!("/{raw}")
    }
}

#[derive(Debug)]
struct HttpGetError {
    url: String,
    attempts: u32,
    source: reqwest::Error,
}

impl HttpGetError {
    fn new(url: String, attempts: u32, source: reqwest::Error) -> Self {
        Self { url, attempts, source }
    }
}

impl fmt::Display for HttpGetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let attempt_context = if self.attempts == 1 {
            String::new()
        } else {
            format!(" after {} attempts", self.attempts)
        };

        write!(f, "GET {} failed{attempt_context}: {}", self.url, self.source)?;
        let mut source = self.source.source();
        while let Some(err) = source {
            write!(f, ": {err}")?;
            source = err.source();
        }
        Ok(())
    }
}

impl Error for HttpGetError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

async fn http_get(config: &HttpConfig, path: &str) -> Result<Vec<u8>, HttpGetError> {
    let url = format_http_url(config.ip, config.port, path);
    let host = host_header(config.ip, config.port);
    let attempts = config.attempts();
    let mut attempt = 1;

    loop {
        match http_get_once(&config.client, &url, &host).await {
            Ok(body) => return Ok(body),
            Err(err) if attempt < attempts && is_retryable_http_error(&err) => {
                tokio::time::sleep(config.retry_delay_for(attempt)).await;
                attempt += 1;
            }
            Err(err) => return Err(HttpGetError::new(url, attempt, err)),
        }
    }
}

async fn http_get_once(client: &Client, url: &str, host: &str) -> Result<Vec<u8>, reqwest::Error> {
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

async fn discover_devices(config: &HttpConfig) -> Result<Vec<String>, Box<dyn Error>> {
    let body = http_get(config, "/").await?;
    let body = String::from_utf8(body)?;
    let devices = mtconnect::parse_devices(&body)?;
    Ok(devices.device_names())
}

fn resolve_output_format(args: &Cli) -> OutputFormat {
    if args.xml {
        OutputFormat::Xml
    } else if args.human || args.follow {
        OutputFormat::Human
    } else {
        OutputFormat::Json
    }
}

async fn resolve_path(
    args: &Cli,
    command: Command,
    config: &HttpConfig,
) -> Result<(String, Option<String>), Box<dyn Error>> {
    if let Some(raw) = &args.path {
        return Ok((normalize_path(raw), None));
    }

    let endpoint = match command {
        Command::Probe => "probe",
        Command::Current => "current",
        Command::Sample => "sample",
        Command::ListDevices => unreachable!("list-devices handled earlier"),
    };
    let device = match &args.device {
        Some(device) => device.clone(),
        None => {
            let devices = discover_devices(config).await?;
            match devices.len() {
                0 => {
                    return Err(format!(
                        "No devices discovered at http://{}:{}/; try --path",
                        config.ip, config.port
                    )
                    .into());
                }
                1 => devices[0].clone(),
                _ => {
                    return Err(format!("Multiple devices discovered ({devices:?}); pick one with --device").into());
                }
            }
        }
    };

    Ok((format!("/{device}/{endpoint}"), Some(device)))
}

async fn fetch_units(config: &HttpConfig, device_name: Option<&str>) -> Result<mtconnect::UnitsMap, Box<dyn Error>> {
    let Some(device_name) = device_name else {
        return Err("missing device name for probe lookup".into());
    };
    let path = format!("/{device_name}/probe");
    let body = http_get(config, &path).await?;
    let xml = String::from_utf8(body)?;
    let devices = mtconnect::parse_devices(&xml)?;
    Ok(mtconnect::collect_units(&devices))
}

fn render_output(
    body: Vec<u8>,
    output_format: OutputFormat,
    units: Option<&mtconnect::UnitsMap>,
) -> Result<String, Box<dyn Error>> {
    match output_format {
        OutputFormat::Xml => Ok(String::from_utf8(body)?),
        OutputFormat::Json => {
            let xml = String::from_utf8(body)?;
            let parsed = mtconnect::parse_any(&xml).map_err(|err| format!("MTConnect parse error: {err}"))?;
            Ok(serde_json::to_string_pretty(&parsed)?)
        }
        OutputFormat::Human => {
            let xml = String::from_utf8(body)?;
            let parsed = mtconnect::parse_any(&xml).map_err(|err| format!("MTConnect parse error: {err}"))?;
            Ok(parsed.human(units))
        }
    }
}

fn write_output(output: &str, out: Option<&PathBuf>) -> Result<(), Box<dyn Error>> {
    if let Some(out) = out {
        fs::write(out, output)?;
        println!("Wrote {} bytes to {}", output.len(), out.display());
    } else {
        println!("{output}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, Ipv6Addr};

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
        let config = HttpConfig {
            ip: IpAddr::V4(Ipv4Addr::new(192, 168, 1, 55)),
            port: 8082,
            client: Client::new(),
            retries: 3,
            retry_delay: Duration::from_millis(250),
        };

        assert_eq!(config.attempts(), 4);
        assert_eq!(config.retry_delay_for(3), Duration::from_millis(750));
    }
}
