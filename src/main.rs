use std::{fmt::Write as FmtWrite, io::Write, net::IpAddr, time::Duration};

use anyhow::{Context, Result, bail};
use clap::Parser;
use haas_stats::{
    cli::{Cli, Command, SampleArgs, ServerArgs, StreamQueryArgs},
    client::ClientSettings,
    config::ServiceConfig,
    haas::{HaasClient, QueryParam},
    machine::MachineDevice,
    mtconnect, output,
    output::OutputFormat,
    scan::{CachedMachine, MachineCache, load_machine_cache, run_scan},
    server,
};
use serde::Serialize;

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
    let command = args.command.clone().unwrap_or_else(Command::default_command);
    let output_format = match command {
        Command::Scan(_) | Command::Doctor | Command::Status => OutputFormat::from_cli_or(&args, OutputFormat::Human),
        _ => OutputFormat::from_cli(&args),
    };

    if let Command::Openapi = &command {
        return run_openapi(&args).await;
    }

    if let Command::Serve(server_args) = &command {
        return run_server(&args, server_args).await;
    }

    if let Command::Scan(scan_args) = &command {
        return run_scan(&args, scan_args, output_format).await;
    }

    if args.ip.is_none() {
        return run_cached_command(&args, &command, output_format).await;
    }

    let haas = ClientSettings::from_args(&args).client(required_ip(&args)?)?;
    match &command {
        Command::ListDevices => run_list_devices(&args, &haas, output_format).await,
        Command::Scan(_) => bail!("scan command reached single-machine dispatch unexpectedly"),
        Command::Serve(_) => bail!("serve command reached single-machine dispatch unexpectedly"),
        Command::Openapi => bail!("openapi command reached single-machine dispatch unexpectedly"),
        Command::Doctor => run_doctor(&args, &haas, output_format).await,
        Command::Status => run_status(&args, &haas, output_format).await,
        Command::Probe | Command::Current(_) | Command::Sample(_) => {
            run_mtconnect_request(&args, &haas, &command, output_format).await
        }
    }
}

async fn run_cached_command(args: &Cli, command: &Command, output_format: OutputFormat) -> Result<()> {
    let cache = load_machine_cache()?;
    if cache.machines.is_empty() {
        bail!("no cached Haas machines; run `haas-stats scan --network <cidr>` or pass --ip");
    }

    match command {
        Command::ListDevices => run_cached_list_devices(args, &cache, output_format),
        Command::Doctor => run_cached_doctor(args, &cache, output_format).await,
        Command::Status => run_cached_status(args, &cache, output_format).await,
        Command::Probe | Command::Current(_) | Command::Sample(_) => {
            run_cached_mtconnect_request(args, &cache, command, output_format).await
        }
        Command::Scan(_) => bail!("scan command reached cached dispatch unexpectedly"),
        Command::Serve(_) => bail!("serve command reached cached dispatch unexpectedly"),
        Command::Openapi => bail!("openapi command reached cached dispatch unexpectedly"),
    }
}

async fn run_openapi(args: &Cli) -> Result<()> {
    let mut api = server::create_api_description()?;
    let schema = server::get_openapi(&mut api)?;
    let output = serde_json::to_string_pretty(&schema).context("failed to serialize OpenAPI schema")?;
    output::write(&output, args.out.as_deref())
}

async fn run_server(cli: &Cli, args: &ServerArgs) -> Result<()> {
    let config = ServiceConfig::load(args.config.as_deref())?
        .with_bind_address(args.bind_address)
        .with_cli_overrides(cli);
    server::server(config, args.spec_file.as_deref()).await
}

fn run_cached_list_devices(args: &Cli, cache: &MachineCache, output_format: OutputFormat) -> Result<()> {
    if output_format == OutputFormat::Xml {
        bail!("--xml is not supported for cached list-devices");
    }
    let reports = cache
        .machines
        .iter()
        .map(|machine| KnownReport {
            ip: machine.ip.to_string(),
            port: machine.port,
            endpoint: machine.endpoint(),
            device: None,
            data: machine.devices.clone(),
        })
        .collect::<Vec<_>>();
    let mut human = String::new();
    for machine in &cache.machines {
        let _ = writeln!(human, "{}", machine.endpoint());
        for device in &machine.devices {
            let _ = writeln!(human, "  {}", device.display_line());
        }
        let _ = writeln!(human);
    }
    write_known_reports(&reports, human, output_format, args.out.as_deref())
}

async fn run_cached_doctor(args: &Cli, cache: &MachineCache, output_format: OutputFormat) -> Result<()> {
    if output_format == OutputFormat::Xml {
        bail!("--xml is not supported for cached doctor");
    }
    let mut reports = Vec::new();
    let mut human = String::new();
    for machine in &cache.machines {
        let haas = ClientSettings::from_args(args)
            .with_port(machine.port)
            .client(IpAddr::V4(machine.ip))?;
        let report = doctor_report(args, &haas).await;
        let _ = writeln!(human, "{}", machine.endpoint());
        human.push_str(&report.human());
        if !human.ends_with('\n') {
            human.push('\n');
        }
        human.push('\n');
        reports.push(KnownReport {
            ip: machine.ip.to_string(),
            port: machine.port,
            endpoint: machine.endpoint(),
            device: report.selected_device.clone(),
            data: report,
        });
    }
    write_known_reports(&reports, human, output_format, args.out.as_deref())
}

async fn run_cached_status(args: &Cli, cache: &MachineCache, output_format: OutputFormat) -> Result<()> {
    if output_format == OutputFormat::Xml {
        bail!("--xml is not supported for cached status");
    }
    let mut reports = Vec::new();
    let mut human = String::new();
    for machine in &cache.machines {
        let (report, device) = fetch_cached_status(args, machine).await?;
        let _ = writeln!(human, "{}", machine.endpoint());
        human.push_str(&report.human());
        if !human.ends_with('\n') {
            human.push('\n');
        }
        human.push('\n');
        reports.push(KnownReport {
            ip: machine.ip.to_string(),
            port: machine.port,
            endpoint: machine.endpoint(),
            device,
            data: report,
        });
    }
    write_known_reports(&reports, human, output_format, args.out.as_deref())
}

async fn fetch_cached_status(args: &Cli, machine: &CachedMachine) -> Result<(mtconnect::StatusReport, Option<String>)> {
    let device = cached_device_name(args, machine);
    let path = match &device {
        Some(device) => format!("/{device}/current"),
        None => "/current".to_string(),
    };
    let haas = ClientSettings::from_args(args)
        .with_port(machine.port)
        .client(IpAddr::V4(machine.ip))?;
    let units = match device.as_deref() {
        Some(device_name) => haas.fetch_units(device_name).await.ok(),
        None => None,
    };
    let body = haas
        .get(&path)
        .await
        .with_context(|| format!("failed to fetch MTConnect path {} from {}", path, machine.endpoint()))?;
    let xml = String::from_utf8(body).context("MTConnect cached status response was not valid UTF-8")?;
    let streams = mtconnect::parse_streams(&xml).context("failed to parse cached MTConnect status response")?;
    Ok((mtconnect::status_report(&streams, units.as_ref()), device))
}

async fn run_cached_mtconnect_request(
    args: &Cli,
    cache: &MachineCache,
    command: &Command,
    output_format: OutputFormat,
) -> Result<()> {
    if output_format == OutputFormat::Xml {
        if cache.machines.len() != 1 {
            bail!("--xml with cached machines requires exactly one cached machine or explicit --ip");
        }
        let machine = &cache.machines[0];
        let (body, _) = fetch_cached_mtconnect(args, machine, command).await?;
        let xml = String::from_utf8(body).context("MTConnect cached response was not valid UTF-8")?;
        return output::write(&xml, args.out.as_deref());
    }

    let mut reports = Vec::new();
    let mut human = String::new();
    for machine in &cache.machines {
        let (body, device) = fetch_cached_mtconnect(args, machine, command).await?;
        let xml = String::from_utf8(body).context("MTConnect cached response was not valid UTF-8")?;
        let parsed = mtconnect::parse_any(&xml).context("failed to parse cached MTConnect response")?;
        let units = if output_format == OutputFormat::Human && !command.is_probe() {
            match device.as_deref() {
                Some(device_name) => {
                    let haas = ClientSettings::from_args(args)
                        .with_port(machine.port)
                        .client(IpAddr::V4(machine.ip))?;
                    haas.fetch_units(device_name).await.ok()
                }
                None => None,
            }
        } else {
            None
        };
        let _ = writeln!(human, "{}", machine.endpoint());
        human.push_str(&parsed.human(units.as_ref()));
        if !human.ends_with('\n') {
            human.push('\n');
        }
        human.push('\n');
        reports.push(KnownReport {
            ip: machine.ip.to_string(),
            port: machine.port,
            endpoint: machine.endpoint(),
            device,
            data: parsed,
        });
    }

    write_known_reports(&reports, human, output_format, args.out.as_deref())
}

async fn fetch_cached_mtconnect(
    args: &Cli,
    machine: &CachedMachine,
    command: &Command,
) -> Result<(Vec<u8>, Option<String>)> {
    let haas = ClientSettings::from_args(args)
        .with_port(machine.port)
        .client(IpAddr::V4(machine.ip))?;
    let device = cached_device_name(args, machine);
    let path = if let Some(raw) = &args.path {
        normalize_path(raw)
    } else {
        let Some(endpoint) = command.mtconnect_endpoint() else {
            bail!("command does not have an MTConnect endpoint");
        };
        match &device {
            Some(device) => format!("/{device}/{endpoint}"),
            None => format!("/{endpoint}"),
        }
    };
    let query = query_params(command);
    if args.path.is_some() && !query.is_empty() {
        bail!("--path cannot be combined with MTConnect query flags; include the query in --path");
    }
    let body = haas
        .get_with_query(&path, &query)
        .await
        .with_context(|| format!("failed to fetch MTConnect path {} from {}", path, machine.endpoint()))?;
    Ok((body, device))
}

fn cached_device_name(args: &Cli, machine: &CachedMachine) -> Option<String> {
    args.device.clone().or_else(|| match machine.devices.as_slice() {
        [device] => Some(device.name.clone()),
        _ => None,
    })
}

fn write_known_reports<T: Serialize>(
    reports: &[KnownReport<T>],
    human: String,
    output_format: OutputFormat,
    out: Option<&std::path::Path>,
) -> Result<()> {
    let output = match output_format {
        OutputFormat::Human => human,
        OutputFormat::Json => {
            serde_json::to_string_pretty(reports).context("failed to serialize cached reports as JSON")?
        }
        OutputFormat::Ndjson => {
            let mut out = String::new();
            for report in reports {
                out.push_str(&serde_json::to_string(report).context("failed to serialize cached report as NDJSON")?);
                out.push('\n');
            }
            out
        }
        OutputFormat::Xml => bail!("--xml is not supported for cached multi-machine output"),
    };
    output::write(&output, out)
}

#[derive(Debug, Serialize)]
struct KnownReport<T> {
    ip: String,
    port: u16,
    endpoint: String,
    device: Option<String>,
    data: T,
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
        if args.follow
            && command.is_sample()
            && let Some(next_sequence) = next_sequence_from_body(&body)?
        {
            set_query_param(&mut query, "from", next_sequence.to_string());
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

fn required_ip(args: &Cli) -> Result<IpAddr> {
    let Some(ip) = args.ip else {
        bail!("pass --ip, set HAAS_IP, or run scan first to use cached machines");
    };
    Ok(ip)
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
    devices: Vec<MachineDevice>,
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
                let _ = writeln!(out, "  {}", device.display_line());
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

async fn doctor_report(args: &Cli, haas: &HaasClient) -> DoctorReport {
    let mut report = DoctorReport {
        endpoint: haas.endpoint(),
        mtconnect_port: args.haas_port(),
        selected_device: args.device.clone(),
        devices: Vec::new(),
        checks: Vec::new(),
        warnings: Vec::new(),
    };
    if args.haas_port() != 8082 {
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
                    report.devices = devices.devices.devices.into_iter().map(MachineDevice::from).collect();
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

#[cfg(test)]
mod tests {
    use std::num::NonZeroU64;

    use super::*;

    #[test]
    fn normalizes_relative_paths() {
        assert_eq!(normalize_path("VF-3SSYT/current"), "/VF-3SSYT/current");
        assert_eq!(normalize_path("/VF-3SSYT/current"), "/VF-3SSYT/current");
    }

    #[test]
    fn builds_data_item_xpath_for_common_ids() {
        assert_eq!(data_item_xpath("rstat"), "//DataItem[@id=\"rstat\"]");
        assert_eq!(data_item_xpath("foo'bar"), "//DataItem[@id=\"foo'bar\"]");
        assert_eq!(data_item_xpath("foo\"bar"), "//DataItem[@id='foo\"bar']");
    }

    #[test]
    fn builds_current_query_params_from_data_item() {
        let params = query_params(&Command::Current(StreamQueryArgs {
            mt_path: None,
            data_item: Some("rstat".to_string()),
        }));

        assert_eq!(params.len(), 1);
        assert_eq!(params[0].name(), "path");
        assert_eq!(params[0].value(), "//DataItem[@id=\"rstat\"]");
    }

    #[test]
    fn builds_sample_query_params_with_sequence_and_count() {
        let params = query_params(&Command::Sample(SampleArgs {
            query: StreamQueryArgs {
                mt_path: Some("//DataItem[@type='EXECUTION']".to_string()),
                data_item: None,
            },
            from: Some(30993),
            count: NonZeroU64::new(100),
        }));

        let actual = params
            .iter()
            .map(|param| (param.name(), param.value()))
            .collect::<Vec<_>>();
        assert_eq!(
            actual,
            vec![
                ("path", "//DataItem[@type='EXECUTION']"),
                ("from", "30993"),
                ("count", "100")
            ]
        );
    }
}
