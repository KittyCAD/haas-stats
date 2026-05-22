mod cli;
mod haas;
mod mtconnect;
mod output;

use std::{error::Error, io::Write, time::Duration};

use clap::Parser;

use crate::{
    cli::{Cli, Command},
    haas::{HaasClient, HaasClientConfig, RetryPolicy},
    output::OutputFormat,
};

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
    let haas = build_haas_client(&args)?;
    let command = args.command.unwrap_or(Command::Current);
    let output_format = OutputFormat::from_cli(&args);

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

        let body = haas.get("/").await?;
        let xml = String::from_utf8(body)?;
        let devices = mtconnect::parse_devices(&xml)?;

        match output_format {
            OutputFormat::Human => {
                let output = mtconnect::ParsedDocument::Devices(devices).human(None);
                output::write(&output, args.out.as_ref())?;
            }
            OutputFormat::Json => {
                let names = devices.device_names();
                let json = serde_json::to_string_pretty(&names)?;
                output::write(&json, args.out.as_ref())?;
            }
            OutputFormat::Xml => unreachable!("xml rejected earlier"),
        }
        return Ok(());
    }

    let (path, device_name) = resolve_path(&args, command, &haas).await?;

    let units = if output_format == OutputFormat::Human && command != Command::Probe {
        match haas.fetch_units(device_name.as_deref()).await {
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
        let body = haas.get(&path).await?;
        let output = output::render(body, output_format, units.as_ref())?;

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

        output::write(&output, args.out.as_ref())?;
        break;
    }

    Ok(())
}

fn build_haas_client(args: &Cli) -> Result<HaasClient, Box<dyn Error>> {
    if args.timeout_ms == 0 {
        return Err("--timeout-ms must be greater than 0".into());
    }

    let config = HaasClientConfig {
        ip: args.ip,
        port: args.port,
        timeout: Duration::from_millis(args.timeout_ms),
        retry: RetryPolicy::new(args.retries, Duration::from_millis(args.retry_delay_ms)),
    };

    Ok(HaasClient::new(config)?)
}

fn normalize_path(raw: &str) -> String {
    if raw.starts_with('/') {
        raw.to_string()
    } else {
        format!("/{raw}")
    }
}

async fn resolve_path(
    args: &Cli,
    command: Command,
    haas: &HaasClient,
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
            let devices = haas.discover_devices().await?;
            match devices.len() {
                0 => {
                    return Err(format!("No devices discovered at {}/; try --path", haas.endpoint()).into());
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
