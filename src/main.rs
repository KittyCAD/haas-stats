mod mtconnect;

use std::{
    error::Error,
    fs,
    io::{Read, Write},
    net::{IpAddr, SocketAddr, TcpStream},
    path::PathBuf,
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
    #[arg(long)]
    json: bool,
    #[arg(long, conflicts_with = "json")]
    xml: bool,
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

    if command == Command::ListDevices {
        if args.xml {
            return Err("--xml is not supported for list-devices".into());
        }
        if args.path.is_some() {
            return Err("--path is not supported for list-devices".into());
        }
        if args.device.is_some() {
            return Err("--device is not supported for list-devices".into());
        }

        let devices = discover_devices(args.ip, args.port, timeout)?;
        let json = serde_json::to_string_pretty(&devices)?;

        if let Some(out) = &args.out {
            fs::write(out, &json)?;
            println!("Wrote {} bytes to {}", json.len(), out.display());
        } else {
            println!("{json}");
        }

        return Ok(());
    }

    let path = if let Some(raw) = args.path {
        normalize_path(&raw)
    } else {
        let endpoint = match command {
            Command::Probe => "probe",
            Command::Current => "current",
            Command::Sample => "sample",
            Command::ListDevices => unreachable!("list-devices handled earlier"),
        };
        let device = match args.device {
            Some(device) => device,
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
                        return Err(
                            format!("Multiple devices discovered ({devices:?}); pick one with --device").into(),
                        );
                    }
                }
            }
        };
        format!("/{device}/{endpoint}")
    };

    let body = http_get(args.ip, args.port, &path, timeout)?;

    if let Some(out) = &args.out {
        fs::write(out, &body)?;
        println!("Wrote {} bytes to {}", body.len(), out.display());
    }

    if !args.xml {
        let xml = String::from_utf8(body)?;
        let parsed = mtconnect::parse_any(&xml).map_err(|err| format!("MTConnect parse error: {err}"))?;
        let json = serde_json::to_string_pretty(&parsed)?;
        println!("{json}");
        return Ok(());
    }

    if args.out.is_none() {
        println!("{}", String::from_utf8_lossy(&body));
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
