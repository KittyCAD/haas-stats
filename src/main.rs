mod mtconnect;

use std::{
    error::Error,
    fmt, fs,
    io::{self, Read, Write},
    net::{IpAddr, SocketAddr, TcpStream},
    path::PathBuf,
    thread,
    time::Duration,
};

use clap::{Parser, Subcommand};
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

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    run_command(cli)
}

fn run_command(args: Cli) -> Result<(), Box<dyn Error>> {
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

        let body = http_get(&http_config, "/")?;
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

    let (path, device_name) = resolve_path(&args, command, &http_config)?;

    let units = if output_format == OutputFormat::Human && command != Command::Probe {
        match fetch_units(&http_config, device_name.as_deref()) {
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
        let body = http_get(&http_config, &path)?;
        let output = render_output(body, output_format, units.as_ref())?;

        if args.follow {
            if !first {
                println!();
            }
            first = false;
            println!("{output}");
            let _ = std::io::stdout().flush();
            thread::sleep(Duration::from_millis(args.interval_ms));
            continue;
        }

        write_output(&output, args.out.as_ref())?;
        break;
    }

    Ok(())
}

#[derive(Debug, Clone, Copy)]
struct HttpConfig {
    ip: IpAddr,
    port: u16,
    timeout: Duration,
    retries: u32,
    retry_delay: Duration,
}

impl HttpConfig {
    fn from_cli(args: &Cli) -> Result<Self, Box<dyn Error>> {
        if args.timeout_ms == 0 {
            return Err("--timeout-ms must be greater than 0".into());
        }

        Ok(Self {
            ip: args.ip,
            port: args.port,
            timeout: Duration::from_millis(args.timeout_ms),
            retries: args.retries,
            retry_delay: Duration::from_millis(args.retry_delay_ms),
        })
    }

    fn attempts(self) -> u32 {
        self.retries.saturating_add(1)
    }

    fn retry_delay_for(self, completed_attempts: u32) -> Duration {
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
    kind: HttpGetErrorKind,
}

#[derive(Debug)]
enum HttpGetErrorKind {
    Io(io::Error),
    InvalidHeader(String),
    InvalidStatusLine(String),
    HttpStatus(String),
    MissingHeaderSeparator,
}

impl HttpGetError {
    fn new(url: String, kind: HttpGetErrorKind) -> Self {
        Self { url, attempts: 1, kind }
    }

    fn with_attempts(mut self, attempts: u32) -> Self {
        self.attempts = attempts;
        self
    }

    fn is_retryable(&self) -> bool {
        match &self.kind {
            HttpGetErrorKind::Io(err) => matches!(
                err.kind(),
                io::ErrorKind::TimedOut
                    | io::ErrorKind::ConnectionAborted
                    | io::ErrorKind::ConnectionRefused
                    | io::ErrorKind::ConnectionReset
                    | io::ErrorKind::Interrupted
                    | io::ErrorKind::NotConnected
                    | io::ErrorKind::UnexpectedEof
                    | io::ErrorKind::WouldBlock
                    | io::ErrorKind::WriteZero
            ),
            HttpGetErrorKind::InvalidHeader(_)
            | HttpGetErrorKind::InvalidStatusLine(_)
            | HttpGetErrorKind::HttpStatus(_)
            | HttpGetErrorKind::MissingHeaderSeparator => false,
        }
    }
}

impl fmt::Display for HttpGetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let attempt_context = if self.attempts == 1 {
            String::new()
        } else {
            format!(" after {} attempts", self.attempts)
        };

        match &self.kind {
            HttpGetErrorKind::Io(err) => write!(f, "GET {} failed{attempt_context}: {err}", self.url),
            HttpGetErrorKind::InvalidHeader(header) => {
                write!(
                    f,
                    "GET {} failed{attempt_context}: invalid HTTP header {header:?}",
                    self.url
                )
            }
            HttpGetErrorKind::InvalidStatusLine(line) => {
                write!(
                    f,
                    "GET {} failed{attempt_context}: invalid HTTP status line {line:?}",
                    self.url
                )
            }
            HttpGetErrorKind::HttpStatus(status) => {
                write!(f, "GET {} failed{attempt_context}: HTTP status {status}", self.url)
            }
            HttpGetErrorKind::MissingHeaderSeparator => {
                write!(
                    f,
                    "GET {} failed{attempt_context}: HTTP response missing header separator",
                    self.url
                )
            }
        }
    }
}

impl Error for HttpGetError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.kind {
            HttpGetErrorKind::Io(err) => Some(err),
            HttpGetErrorKind::InvalidHeader(_)
            | HttpGetErrorKind::InvalidStatusLine(_)
            | HttpGetErrorKind::HttpStatus(_)
            | HttpGetErrorKind::MissingHeaderSeparator => None,
        }
    }
}

fn http_get(config: &HttpConfig, path: &str) -> Result<Vec<u8>, HttpGetError> {
    let attempts = config.attempts();
    let mut attempt = 1;

    loop {
        match http_get_once(config, path) {
            Ok(body) => return Ok(body),
            Err(err) if attempt < attempts && err.is_retryable() => {
                thread::sleep(config.retry_delay_for(attempt));
                attempt += 1;
            }
            Err(err) => return Err(err.with_attempts(attempt)),
        }
    }
}

fn http_get_once(config: &HttpConfig, path: &str) -> Result<Vec<u8>, HttpGetError> {
    let url = format_http_url(config.ip, config.port, path);
    let addr = SocketAddr::new(config.ip, config.port);
    let mut stream = TcpStream::connect_timeout(&addr, config.timeout)
        .map_err(|err| HttpGetError::new(url.clone(), HttpGetErrorKind::Io(err)))?;
    stream
        .set_read_timeout(Some(config.timeout))
        .map_err(|err| HttpGetError::new(url.clone(), HttpGetErrorKind::Io(err)))?;
    stream
        .set_write_timeout(Some(config.timeout))
        .map_err(|err| HttpGetError::new(url.clone(), HttpGetErrorKind::Io(err)))?;

    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: haas-stats\r\nAccept: */*\r\nConnection: close\r\n\r\n",
        host = host_header(config.ip, config.port),
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|err| HttpGetError::new(url.clone(), HttpGetErrorKind::Io(err)))?;
    stream
        .flush()
        .map_err(|err| HttpGetError::new(url.clone(), HttpGetErrorKind::Io(err)))?;

    let (headers, body) = read_http_response(&mut stream, &url)?;
    ensure_success_status(&url, &headers)?;
    Ok(body)
}

fn read_http_response(stream: &mut TcpStream, url: &str) -> Result<(String, Vec<u8>), HttpGetError> {
    let mut response = Vec::new();
    let mut chunk = [0_u8; 8192];

    loop {
        let bytes_read = stream
            .read(&mut chunk)
            .map_err(|err| HttpGetError::new(url.to_string(), HttpGetErrorKind::Io(err)))?;
        if bytes_read == 0 {
            return Err(HttpGetError::new(
                url.to_string(),
                HttpGetErrorKind::MissingHeaderSeparator,
            ));
        }

        response.extend_from_slice(&chunk[..bytes_read]);
        let Some((headers, body)) = split_headers_body(&response) else {
            continue;
        };

        let Some(length) = content_length(url, &headers)? else {
            return read_body_until_close(stream, url, body).map(|body| (headers, body));
        };

        return read_body_to_length(stream, url, body, length).map(|body| (headers, body));
    }
}

fn read_body_to_length(
    stream: &mut TcpStream,
    url: &str,
    mut body: Vec<u8>,
    length: usize,
) -> Result<Vec<u8>, HttpGetError> {
    let mut chunk = [0_u8; 8192];
    while body.len() < length {
        let bytes_read = stream
            .read(&mut chunk)
            .map_err(|err| HttpGetError::new(url.to_string(), HttpGetErrorKind::Io(err)))?;
        if bytes_read == 0 {
            return Err(HttpGetError::new(
                url.to_string(),
                HttpGetErrorKind::Io(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    format!("HTTP body ended after {} of {length} bytes", body.len()),
                )),
            ));
        }

        let remaining = length - body.len();
        body.extend_from_slice(&chunk[..bytes_read.min(remaining)]);
    }
    body.truncate(length);
    Ok(body)
}

fn read_body_until_close(stream: &mut TcpStream, url: &str, mut body: Vec<u8>) -> Result<Vec<u8>, HttpGetError> {
    let mut chunk = [0_u8; 8192];
    loop {
        let bytes_read = stream
            .read(&mut chunk)
            .map_err(|err| HttpGetError::new(url.to_string(), HttpGetErrorKind::Io(err)))?;
        if bytes_read == 0 {
            return Ok(body);
        }
        body.extend_from_slice(&chunk[..bytes_read]);
    }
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

fn ensure_success_status(url: &str, headers: &str) -> Result<(), HttpGetError> {
    let Some(status_line) = headers.lines().next() else {
        return Err(HttpGetError::new(
            url.to_string(),
            HttpGetErrorKind::InvalidStatusLine(String::new()),
        ));
    };
    let mut parts = status_line.split_whitespace();
    let protocol = parts.next();
    let code = parts.next();
    if protocol.is_none_or(|protocol| !protocol.starts_with("HTTP/")) {
        return Err(HttpGetError::new(
            url.to_string(),
            HttpGetErrorKind::InvalidStatusLine(status_line.to_string()),
        ));
    }

    let Some(code) = code.and_then(|code| code.parse::<u16>().ok()) else {
        return Err(HttpGetError::new(
            url.to_string(),
            HttpGetErrorKind::InvalidStatusLine(status_line.to_string()),
        ));
    };

    if (200..300).contains(&code) {
        return Ok(());
    }

    Err(HttpGetError::new(
        url.to_string(),
        HttpGetErrorKind::HttpStatus(status_line.to_string()),
    ))
}

fn content_length(url: &str, headers: &str) -> Result<Option<usize>, HttpGetError> {
    for line in headers.lines().skip(1) {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if !name.eq_ignore_ascii_case("content-length") {
            continue;
        }

        return value
            .trim()
            .parse::<usize>()
            .map(Some)
            .map_err(|_| HttpGetError::new(url.to_string(), HttpGetErrorKind::InvalidHeader(line.to_string())));
    }

    Ok(None)
}

fn split_headers_body(buf: &[u8]) -> Option<(String, Vec<u8>)> {
    let (header_end, body_start) = find_header_end(buf)?;
    let header = String::from_utf8_lossy(&buf[..header_end]).to_string();
    let body = buf[body_start..].to_vec();
    Some((header, body))
}

fn find_header_end(buf: &[u8]) -> Option<(usize, usize)> {
    if let Some(pos) = find_subsequence(buf, b"\r\n\r\n") {
        return Some((pos, pos + 4));
    }
    if let Some(pos) = find_subsequence(buf, b"\n\n") {
        return Some((pos, pos + 2));
    }
    None
}

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|window| window == needle)
}

fn discover_devices(config: &HttpConfig) -> Result<Vec<String>, Box<dyn Error>> {
    let body = http_get(config, "/")?;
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

fn resolve_path(args: &Cli, command: Command, config: &HttpConfig) -> Result<(String, Option<String>), Box<dyn Error>> {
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
            let devices = discover_devices(config)?;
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

fn fetch_units(config: &HttpConfig, device_name: Option<&str>) -> Result<mtconnect::UnitsMap, Box<dyn Error>> {
    let Some(device_name) = device_name else {
        return Err("missing device name for probe lookup".into());
    };
    let path = format!("/{device_name}/probe");
    let body = http_get(config, &path)?;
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
    fn splits_http_headers_from_body() {
        let response = b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhelloextra";
        let (headers, body) = split_headers_body(response).expect("response should have headers");
        assert_eq!(headers, "HTTP/1.1 200 OK\r\nContent-Length: 5");
        assert_eq!(body, b"helloextra");
    }

    #[test]
    fn parses_content_length_case_insensitively() {
        let headers = "HTTP/1.1 200 OK\r\ncontent-length: 53060\r\nConnection: close";
        assert_eq!(
            content_length("http://example.test/current", headers).expect("header should parse"),
            Some(53060)
        );
    }

    #[test]
    fn rejects_unsuccessful_http_status() {
        let err = ensure_success_status("http://example.test/current", "HTTP/1.1 503 Service Unavailable")
            .expect_err("HTTP error status should fail");
        assert!(matches!(err.kind, HttpGetErrorKind::HttpStatus(_)));
    }
}
