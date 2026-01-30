mod mtconnect;

use std::{
    error::Error,
    fs,
    io::{Read, Write},
    net::{IpAddr, SocketAddr, TcpStream},
    path::PathBuf,
    thread,
    time::Duration,
};

use clap::{Parser, Subcommand};
const DEFAULT_TIMEOUT_MS: u64 = 750;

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
    let timeout = Duration::from_millis(args.timeout_ms);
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

        let body = http_get(args.ip, args.port, "/", timeout)?;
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

    let (path, device_name) = resolve_path(&args, command, timeout)?;

    let units = if output_format == OutputFormat::Human && command != Command::Probe {
        match fetch_units(args.ip, args.port, device_name.as_deref(), timeout) {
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
        let body = http_get(args.ip, args.port, &path, timeout)?;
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

fn normalize_path(raw: &str) -> String {
    if raw.starts_with('/') {
        raw.to_string()
    } else {
        format!("/{raw}")
    }
}

fn http_get(ip: IpAddr, port: u16, path: &str, timeout: Duration) -> Result<Vec<u8>, Box<dyn Error>> {
    let addr = SocketAddr::new(ip, port);
    let mut stream = TcpStream::connect_timeout(&addr, timeout)?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;

    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: {ip}\r\nUser-Agent: haas-stats\r\nAccept: */*\r\nConnection: close\r\n\r\n",
    );
    stream.write_all(request.as_bytes())?;
    stream.flush()?;

    let mut buf = Vec::new();
    stream.read_to_end(&mut buf)?;
    let (_, body) = split_headers_body(&buf)?;
    Ok(body)
}

fn split_headers_body(buf: &[u8]) -> Result<(String, Vec<u8>), Box<dyn Error>> {
    if let Some(pos) = find_subsequence(buf, b"\r\n\r\n") {
        let header = &buf[..pos];
        let body = buf[(pos + 4)..].to_vec();
        let header = String::from_utf8_lossy(header).to_string();
        return Ok((header, body));
    }
    if let Some(pos) = find_subsequence(buf, b"\n\n") {
        let header = &buf[..pos];
        let body = buf[(pos + 2)..].to_vec();
        let header = String::from_utf8_lossy(header).to_string();
        return Ok((header, body));
    }
    Err("HTTP response missing header separator".into())
}

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|window| window == needle)
}

fn discover_devices(ip: IpAddr, port: u16, timeout: Duration) -> Result<Vec<String>, Box<dyn Error>> {
    let body = http_get(ip, port, "/", timeout)?;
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

fn resolve_path(args: &Cli, command: Command, timeout: Duration) -> Result<(String, Option<String>), Box<dyn Error>> {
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
            let devices = discover_devices(args.ip, args.port, timeout)?;
            match devices.len() {
                0 => {
                    return Err(
                        format!("No devices discovered at http://{}:{}/; try --path", args.ip, args.port).into(),
                    );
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

fn fetch_units(
    ip: IpAddr,
    port: u16,
    device_name: Option<&str>,
    timeout: Duration,
) -> Result<mtconnect::UnitsMap, Box<dyn Error>> {
    let Some(device_name) = device_name else {
        return Err("missing device name for probe lookup".into());
    };
    let path = format!("/{device_name}/probe");
    let body = http_get(ip, port, &path, timeout)?;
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
