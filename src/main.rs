mod cli;
mod haas;
mod mtconnect;
mod output;

use std::{fmt::Write as FmtWrite, io::Write, time::Duration};

use anyhow::{Context, Result, bail};
use clap::Parser;
use serde::Serialize;

use crate::{
    cli::{Cli, Command, SampleArgs, StreamQueryArgs},
    haas::{HaasClient, HaasClientConfig, QueryParam, RetryPolicy},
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
    let command = args.command.clone().unwrap_or_else(Command::default_command);
    let output_format = match command {
        Command::Doctor | Command::Status => OutputFormat::from_cli_or(&args, OutputFormat::Human),
        _ => OutputFormat::from_cli(&args),
    };

    match &command {
        Command::ListDevices => run_list_devices(&args, &haas, output_format).await,
        Command::Doctor => run_doctor(&args, &haas, output_format).await,
        Command::Status => run_status(&args, &haas, output_format).await,
        Command::Probe | Command::Current(_) | Command::Sample(_) => {
            run_mtconnect_request(&args, &haas, &command, output_format).await
        }
    }
}

async fn run_list_devices(args: &Cli, haas: &HaasClient, output_format: OutputFormat) -> Result<()> {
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
        OutputFormat::Ndjson => {
            let output = mtconnect::ParsedDocument::Devices(devices)
                .ndjson(None)
                .context("failed to serialize device list as NDJSON")?;
            output::write(&output, args.out.as_deref())?;
        }
        OutputFormat::Xml => bail!("--xml is not supported for list-devices"),
    }
    Ok(())
}

async fn run_doctor(args: &Cli, haas: &HaasClient, output_format: OutputFormat) -> Result<()> {
    if output_format == OutputFormat::Xml {
        bail!("--xml is not supported for doctor");
    }
    if args.path.is_some() {
        bail!("--path is not supported for doctor");
    }
    if args.follow {
        bail!("--follow is not supported for doctor");
    }

    let report = doctor_report(args, haas).await;
    write_report(&report, report.human(), output_format, args.out.as_deref())
}

async fn run_status(args: &Cli, haas: &HaasClient, output_format: OutputFormat) -> Result<()> {
    if output_format == OutputFormat::Xml {
        bail!("--xml is not supported for status");
    }
    if args.follow {
        bail!("--follow is not supported for status; use current --follow");
    }

    let resolved = resolve_path(args, &Command::Status, haas).await?;
    let units = match resolved.device_name.as_deref() {
        Some(device_name) => match haas.fetch_units(device_name).await {
            Ok(units) => Some(units),
            Err(err) => {
                eprintln!("Warning: failed to load units from probe: {err:#}");
                None
            }
        },
        None => None,
    };
    let body = haas
        .get(&resolved.path)
        .await
        .with_context(|| format!("failed to fetch MTConnect path {}", resolved.path))?;
    let xml = String::from_utf8(body).context("MTConnect status response was not valid UTF-8")?;
    let streams = mtconnect::parse_streams(&xml).context("failed to parse MTConnect status response")?;
    let report = mtconnect::status_report(&streams, units.as_ref());
    write_report(&report, report.human(), output_format, args.out.as_deref())
}

async fn run_mtconnect_request(
    args: &Cli,
    haas: &HaasClient,
    command: &Command,
    output_format: OutputFormat,
) -> Result<()> {
    if args.follow && args.out.is_some() {
        bail!("--follow cannot be used with --out");
    }
    if args.follow && matches!(output_format, OutputFormat::Json | OutputFormat::Xml) {
        bail!("--follow requires --human or --ndjson");
    }

    let resolved = resolve_path(args, command, haas).await?;
    let mut query = query_params(command);
    if args.path.is_some() && !query.is_empty() {
        bail!("--path cannot be combined with MTConnect query flags; include the query in --path");
    }
    if args.follow && command.is_sample() && sample_from(command).is_none() {
        initialize_sample_follow_from(haas, &resolved, command, &mut query).await?;
    }

    let units = if output_format == OutputFormat::Human && !command.is_probe() {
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

    let mut first = true;
    loop {
        let body = haas
            .get_with_query(&resolved.path, &query)
            .await
            .with_context(|| format!("failed to fetch MTConnect path {}", resolved.path))?;
        if args.follow && command.is_sample() {
            if let Some(next_sequence) = next_sequence_from_body(&body)? {
                set_query_param(&mut query, "from", next_sequence.to_string());
            }
        }
        let output = output::render(body, output_format, units.as_ref())?;

        if args.follow {
            if output_format == OutputFormat::Human && !first {
                println!();
            }
            first = false;
            print!("{output}");
            if output_format == OutputFormat::Human && !output.ends_with('\n') {
                println!();
            }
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

async fn resolve_path(args: &Cli, command: &Command, haas: &HaasClient) -> Result<ResolvedPath> {
    if let Some(raw) = &args.path {
        return Ok(ResolvedPath {
            path: normalize_path(raw),
            device_name: None,
        });
    }

    let Some(endpoint) = command.mtconnect_endpoint() else {
        bail!("command does not have an MTConnect endpoint");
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

fn query_params(command: &Command) -> Vec<QueryParam> {
    match command {
        Command::Current(args) => stream_query_params(args),
        Command::Sample(args) => sample_query_params(args),
        _ => Vec::new(),
    }
}

fn sample_query_params(args: &SampleArgs) -> Vec<QueryParam> {
    let mut params = stream_query_params(&args.query);
    if let Some(from) = args.from {
        params.push(QueryParam::new("from", from.to_string()));
    }
    if let Some(count) = args.count {
        params.push(QueryParam::new("count", count.get().to_string()));
    }
    params
}

fn stream_query_params(args: &StreamQueryArgs) -> Vec<QueryParam> {
    if let Some(path) = &args.mt_path {
        return vec![QueryParam::new("path", path)];
    }
    if let Some(data_item) = &args.data_item {
        return vec![QueryParam::new("path", data_item_xpath(data_item))];
    }
    Vec::new()
}

fn data_item_xpath(data_item: &str) -> String {
    if data_item.contains('"') && !data_item.contains('\'') {
        format!("//DataItem[@id='{data_item}']")
    } else {
        format!("//DataItem[@id=\"{}\"]", data_item.replace('"', ""))
    }
}

fn sample_from(command: &Command) -> Option<u64> {
    match command {
        Command::Sample(args) => args.from,
        _ => None,
    }
}

async fn initialize_sample_follow_from(
    haas: &HaasClient,
    resolved: &ResolvedPath,
    command: &Command,
    query: &mut Vec<QueryParam>,
) -> Result<()> {
    let Some(device_name) = &resolved.device_name else {
        return Ok(());
    };
    let current_path = format!("/{device_name}/current");
    let current_query = match command {
        Command::Sample(args) => stream_query_params(&args.query),
        _ => Vec::new(),
    };
    let body = haas
        .get_with_query(&current_path, &current_query)
        .await
        .with_context(|| format!("failed to initialize sample follow from {current_path}"))?;
    if let Some(next_sequence) = next_sequence_from_body(&body)? {
        set_query_param(query, "from", next_sequence.to_string());
    }
    Ok(())
}

fn next_sequence_from_body(body: &[u8]) -> Result<Option<u64>> {
    let xml = std::str::from_utf8(body).context("MTConnect stream response was not valid UTF-8")?;
    match mtconnect::parse_streams(xml) {
        Ok(streams) => Ok(Some(streams.header.next_sequence.0)),
        Err(_) => match mtconnect::parse_any(xml).context("failed to parse MTConnect stream response")? {
            mtconnect::ParsedDocument::Errors(errors) => {
                let details = errors
                    .all_errors()
                    .into_iter()
                    .map(|error| {
                        let code = error.error_code.as_deref().unwrap_or("UNKNOWN");
                        let text = error.text.as_deref().unwrap_or("No error detail");
                        format!("{code}: {text}")
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
                bail!("MTConnect error response: {details}");
            }
            _ => Ok(None),
        },
    }
}

fn set_query_param(params: &mut Vec<QueryParam>, name: &'static str, value: String) {
    if let Some(param) = params.iter_mut().find(|param| param.name() == name) {
        param.set_value(value);
    } else {
        params.push(QueryParam::new(name, value));
    }
}

fn write_report<T: Serialize>(
    report: &T,
    human: String,
    output_format: OutputFormat,
    out: Option<&std::path::Path>,
) -> Result<()> {
    let output = match output_format {
        OutputFormat::Human => human,
        OutputFormat::Json => serde_json::to_string_pretty(report).context("failed to serialize report as JSON")?,
        OutputFormat::Ndjson => {
            let mut line = serde_json::to_string(report).context("failed to serialize report as NDJSON")?;
            line.push('\n');
            line
        }
        OutputFormat::Xml => bail!("--xml is not supported for this command"),
    };
    output::write(&output, out)
}

#[derive(Debug, Serialize)]
struct DoctorReport {
    endpoint: String,
    mtconnect_port: u16,
    selected_device: Option<String>,
    devices: Vec<DoctorDevice>,
    checks: Vec<DoctorCheck>,
    warnings: Vec<String>,
}

impl DoctorReport {
    fn human(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "Haas Doctor");
        let _ = writeln!(out, "Endpoint: {}", self.endpoint);
        if let Some(device) = &self.selected_device {
            let _ = writeln!(out, "Device: {device}");
        }
        let _ = writeln!(out);
        for check in &self.checks {
            let status = if check.ok { "ok" } else { "fail" };
            let _ = writeln!(out, "{status:>4}  {}  {}", check.name, check.detail);
        }
        if !self.devices.is_empty() {
            let _ = writeln!(out);
            let _ = writeln!(out, "Devices");
            for device in &self.devices {
                let mut detail = device.name.clone();
                if let Some(model) = &device.model {
                    detail.push_str(&format!(" model={model}"));
                }
                if let Some(serial) = &device.serial_number {
                    detail.push_str(&format!(" serial={serial}"));
                }
                if let Some(version) = &device.software_version {
                    detail.push_str(&format!(" software={version}"));
                }
                let _ = writeln!(out, "  {detail}");
            }
        }
        if !self.warnings.is_empty() {
            let _ = writeln!(out);
            let _ = writeln!(out, "Warnings");
            for warning in &self.warnings {
                let _ = writeln!(out, "  {warning}");
            }
        }
        out
    }
}

#[derive(Debug, Serialize)]
struct DoctorCheck {
    name: &'static str,
    ok: bool,
    detail: String,
}

#[derive(Debug, Serialize)]
struct DoctorDevice {
    name: String,
    uuid: Option<String>,
    model: Option<String>,
    serial_number: Option<String>,
    software_version: Option<String>,
}

async fn doctor_report(args: &Cli, haas: &HaasClient) -> DoctorReport {
    let mut report = DoctorReport {
        endpoint: haas.endpoint(),
        mtconnect_port: args.port,
        selected_device: args.device.clone(),
        devices: Vec::new(),
        checks: Vec::new(),
        warnings: Vec::new(),
    };
    if args.port != 8082 {
        report.warnings.push(
            "Haas documents MTConnect on fixed port 8082; Setting 143 is for the separate MDC Q/E command port"
                .to_string(),
        );
    }

    match haas.get("/").await {
        Ok(body) => match String::from_utf8(body) {
            Ok(xml) => match mtconnect::parse_devices(&xml) {
                Ok(devices) => {
                    let names = devices.device_names();
                    report.checks.push(DoctorCheck {
                        name: "probe",
                        ok: true,
                        detail: format!("discovered {} device(s)", names.len()),
                    });
                    report.devices = devices
                        .devices
                        .devices
                        .into_iter()
                        .map(|device| {
                            let description = device.description;
                            DoctorDevice {
                                name: device.name,
                                uuid: device.uuid,
                                model: description.as_ref().and_then(|description| description.model.clone()),
                                serial_number: description
                                    .as_ref()
                                    .and_then(|description| description.serial_number.clone()),
                                software_version: description.and_then(|description| description.software_version),
                            }
                        })
                        .collect();
                    if report.selected_device.is_none() && report.devices.len() == 1 {
                        report.selected_device = Some(report.devices[0].name.clone());
                    }
                }
                Err(err) => report.checks.push(DoctorCheck {
                    name: "probe",
                    ok: false,
                    detail: format!("failed to parse device document: {err}"),
                }),
            },
            Err(err) => report.checks.push(DoctorCheck {
                name: "probe",
                ok: false,
                detail: format!("device document was not UTF-8: {err}"),
            }),
        },
        Err(err) => report.checks.push(DoctorCheck {
            name: "probe",
            ok: false,
            detail: err.to_string(),
        }),
    }

    if let Some(device) = &report.selected_device {
        if device.contains('/') {
            report.warnings.push(
                "Haas notes that machine names containing '/' may need a control patch for MTConnect".to_string(),
            );
        }
        let current_path = format!("/{device}/current");
        match haas.get(&current_path).await {
            Ok(body) => match String::from_utf8(body) {
                Ok(xml) => match mtconnect::parse_streams(&xml) {
                    Ok(streams) => report.checks.push(DoctorCheck {
                        name: "current",
                        ok: true,
                        detail: format!(
                            "seq {}-{} next {}",
                            streams.header.first_sequence, streams.header.last_sequence, streams.header.next_sequence
                        ),
                    }),
                    Err(err) => report.checks.push(DoctorCheck {
                        name: "current",
                        ok: false,
                        detail: format!("failed to parse stream document: {err}"),
                    }),
                },
                Err(err) => report.checks.push(DoctorCheck {
                    name: "current",
                    ok: false,
                    detail: format!("stream document was not UTF-8: {err}"),
                }),
            },
            Err(err) => report.checks.push(DoctorCheck {
                name: "current",
                ok: false,
                detail: err.to_string(),
            }),
        }
    } else {
        report.checks.push(DoctorCheck {
            name: "current",
            ok: false,
            detail: "no single selected device; pass --device".to_string(),
        });
    }

    report
}
