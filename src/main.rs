mod cli;
mod haas;
mod mtconnect;
mod output;

use std::{io::Write, time::Duration};

use anyhow::{Context, Result, bail};
use clap::Parser;

use crate::{
    cli::{Cli, Command},
    haas::{HaasClient, HaasClientConfig, RetryPolicy},
    output::OutputFormat,
};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    if let Err(err) = run().await {
        eprintln!("{err:#}");
        std::process::exit(1);
    }
}

async fn run() -> Result<()> {
    let cli = Cli::parse();
    run_command(cli).await
}

async fn run_command(args: Cli) -> Result<()> {
    let haas = build_haas_client(&args)?;
    let command = args.command.unwrap_or(Command::Current);
    let output_format = OutputFormat::from_cli(&args);

    if command == Command::ListDevices {
        if output_format == OutputFormat::Xml {
            bail!("--xml is not supported for list-devices");
        }
        if args.path.is_some() {
            bail!("--path is not supported for list-devices");
        }
        if args.device.is_some() {
            bail!("--device is not supported for list-devices");
        }
        if args.follow {
            bail!("--follow is not supported for list-devices");
        }

        let body = haas.get("/").await.context("failed to fetch MTConnect device list")?;
        let xml = String::from_utf8(body).context("MTConnect device list was not valid UTF-8")?;
        let devices = mtconnect::parse_devices(&xml).context("failed to parse MTConnect device list")?;

        match output_format {
            OutputFormat::Human => {
                let output = mtconnect::ParsedDocument::Devices(devices).human(None);
                output::write(&output, args.out.as_deref())?;
            }
            OutputFormat::Json => {
                let names = devices.device_names();
                let json = serde_json::to_string_pretty(&names).context("failed to serialize device list as JSON")?;
                output::write(&json, args.out.as_deref())?;
            }
            OutputFormat::Xml => bail!("--xml is not supported for list-devices"),
        }
        return Ok(());
    }

    let resolved = resolve_path(&args, command, &haas).await?;

    let units = if output_format == OutputFormat::Human && command != Command::Probe {
        match resolved.device_name.as_deref() {
            Some(device_name) => match haas.fetch_units(device_name).await {
                Ok(units) => Some(units),
                Err(err) => {
                    eprintln!("Warning: failed to load units from probe: {err:#}");
                    None
                }
            },
            None => None,
        }
    } else {
        None
    };

    if args.follow && output_format != OutputFormat::Human {
        bail!("--follow requires human-readable output");
    }

    if args.follow && args.out.is_some() {
        bail!("--follow cannot be used with --out");
    }

    let mut first = true;
    loop {
        let body = haas
            .get(&resolved.path)
            .await
            .with_context(|| format!("failed to fetch MTConnect path {}", resolved.path))?;
        let output = output::render(body, output_format, units.as_ref())?;

        if args.follow {
            if !first {
                println!();
            }
            first = false;
            println!("{output}");
            std::io::stdout().flush().context("failed to flush stdout")?;
            tokio::time::sleep(Duration::from_millis(args.interval_ms.get())).await;
            continue;
        }

        output::write(&output, args.out.as_deref())?;
        break;
    }

    Ok(())
}

fn build_haas_client(args: &Cli) -> Result<HaasClient> {
    let config = HaasClientConfig {
        ip: args.ip,
        port: args.port,
        timeout: Duration::from_millis(args.timeout_ms.get()),
        retry: RetryPolicy::new(args.retries, Duration::from_millis(args.retry_delay_ms)),
    };

    HaasClient::new(config).context("failed to configure Haas HTTP client")
}

fn normalize_path(raw: &str) -> String {
    if raw.starts_with('/') {
        raw.to_string()
    } else {
        format!("/{raw}")
    }
}

struct ResolvedPath {
    path: String,
    device_name: Option<String>,
}

async fn resolve_path(args: &Cli, command: Command, haas: &HaasClient) -> Result<ResolvedPath> {
    if let Some(raw) = &args.path {
        return Ok(ResolvedPath {
            path: normalize_path(raw),
            device_name: None,
        });
    }

    let Some(endpoint) = command.mtconnect_endpoint() else {
        bail!("list-devices does not have an MTConnect endpoint");
    };
    let device = match &args.device {
        Some(device) => device.clone(),
        None => {
            let devices = haas
                .discover_devices()
                .await
                .with_context(|| format!("failed to discover devices at {}/", haas.endpoint()))?;
            match devices.as_slice() {
                [] => bail!("No devices discovered at {}/; try --path", haas.endpoint()),
                [device] => device.clone(),
                _ => bail!("Multiple devices discovered ({devices:?}); pick one with --device"),
            }
        }
    };

    Ok(ResolvedPath {
        path: format!("/{device}/{endpoint}"),
        device_name: Some(device),
    })
}
