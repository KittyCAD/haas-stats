use std::{
    collections::VecDeque,
    fmt::Write as FmtWrite,
    fs,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::PathBuf,
};

use anyhow::{Context, Result, bail};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

use crate::{
    cli::{Cli, ScanArgs},
    client::ClientSettings,
    machine::MachineDevice,
    mtconnect, output,
    output::OutputFormat,
};

pub async fn run_scan(args: &Cli, scan_args: &ScanArgs, output_format: OutputFormat) -> Result<()> {
    if output_format == OutputFormat::Xml {
        bail!("--xml is not supported for scan");
    }
    if args.path.is_some() {
        bail!("--path is not supported for scan");
    }
    if args.follow {
        bail!("--follow is not supported for scan");
    }

    let target = ScanTarget::from_args(args, scan_args)?;
    let settings = ClientSettings::for_scan(args, scan_args);
    let diagnose_failures = target.hosts.len() == 1;
    let results = scan_target(settings, &target, scan_args.concurrency.get(), diagnose_failures).await?;
    results.ensure_single_target_found(&target)?;
    let found = results.found;
    let mut cache = MachineCache::load().unwrap_or_default();
    cache.merge(found.iter().map(CachedMachine::from_scan_machine));
    if let Err(err) = cache.save() {
        eprintln!("Warning: failed to update Haas machine cache: {err:#}");
    }

    let report = ScanReport {
        network: target.label,
        port: args.haas_port(),
        scanned: target.hosts.len(),
        found,
        cache_path: MachineCache::path().ok().map(|path| path.display().to_string()),
    };
    write_scan_report(&report, report.human(), output_format, args.out.as_deref())
}

#[derive(Debug, Serialize, Clone)]
pub struct DiscoveryReport {
    pub network: String,
    pub scanned: usize,
    pub found: Vec<ScanMachine>,
}

pub async fn discover_network(
    network: &str,
    settings: ClientSettings,
    concurrency: usize,
    max_hosts: usize,
) -> Result<DiscoveryReport> {
    if concurrency == 0 {
        bail!("scan concurrency must be greater than zero");
    }
    if max_hosts == 0 {
        bail!("scan max hosts must be greater than zero");
    }

    let target = ScanTarget::from_label(network, max_hosts)?;
    let found = scan_target(settings, &target, concurrency, false).await?.found;
    Ok(DiscoveryReport {
        network: target.label,
        scanned: target.hosts.len(),
        found,
    })
}

async fn scan_target(
    settings: ClientSettings,
    target: &ScanTarget,
    concurrency: usize,
    diagnose_failures: bool,
) -> Result<ScanResults> {
    let mut queue = VecDeque::from(target.hosts.clone());
    let mut tasks = tokio::task::JoinSet::new();
    for _ in 0..concurrency {
        let Some(ip) = queue.pop_front() else {
            break;
        };
        tasks.spawn(scan_host(settings, ip, diagnose_failures));
    }

    let mut found = Vec::new();
    let mut failed = Vec::new();
    while let Some(result) = tasks.join_next().await {
        match result {
            Ok(outcome) => match outcome.result {
                Ok(machine) => found.push(machine),
                Err(error) => failed.push(ScanFailure {
                    ip: outcome.ip,
                    error: error.to_string(),
                }),
            },
            Err(error) => {
                return Err(error).context("scan task failed");
            }
        }
        if let Some(ip) = queue.pop_front() {
            tasks.spawn(scan_host(settings, ip, diagnose_failures));
        }
    }
    found.sort_by_key(|machine| machine.ip);
    failed.sort_by_key(|failure| failure.ip);
    Ok(ScanResults { found, failed })
}

async fn scan_host(settings: ClientSettings, ip: Ipv4Addr, diagnose_failure: bool) -> ScanOutcome {
    ScanOutcome {
        ip,
        result: scan_host_inner(settings, ip, diagnose_failure).await,
    }
}

async fn scan_host_inner(settings: ClientSettings, ip: Ipv4Addr, diagnose_failure: bool) -> Result<ScanMachine> {
    let haas = settings.client(IpAddr::V4(ip))?;
    let body = match haas.get("/").await {
        Ok(body) => body,
        Err(err) => {
            if diagnose_failure {
                if let Some(diagnosis) = detect_mdc_on_mtconnect_port(settings, ip).await {
                    bail!("{err}; {diagnosis}");
                }
            }
            return Err(err.into());
        }
    };
    let xml =
        String::from_utf8(body).with_context(|| format!("MTConnect device list from {ip} was not valid UTF-8"))?;
    let devices =
        mtconnect::parse_devices(&xml).with_context(|| format!("failed to parse MTConnect device list from {ip}"))?;
    Ok(ScanMachine {
        ip,
        port: settings.port(),
        endpoint: format!("http://{}:{}", ip, settings.port()),
        sender: devices.header.sender,
        version: devices.header.version,
        instance_id: devices.header.instance_id,
        devices: devices.devices.devices.into_iter().map(MachineDevice::from).collect(),
    })
}

async fn detect_mdc_on_mtconnect_port(settings: ClientSettings, ip: Ipv4Addr) -> Option<String> {
    let address = SocketAddr::new(IpAddr::V4(ip), settings.port());
    let mut stream = tokio::time::timeout(settings.timeout(), TcpStream::connect(address))
        .await
        .ok()?
        .ok()?;
    tokio::time::timeout(settings.timeout(), stream.write_all(b"?Q100\r\n?Q101\r\n?Q102\r\n"))
        .await
        .ok()?
        .ok()?;

    let mut buffer = [0u8; 1024];
    let count = tokio::time::timeout(settings.timeout(), stream.read(&mut buffer))
        .await
        .ok()?
        .ok()?;
    let response = std::str::from_utf8(&buffer[..count]).ok()?;
    let probe = MdcProbe::parse(response)?;
    Some(probe.diagnosis(settings.port()))
}

#[derive(Debug, PartialEq, Eq)]
struct MdcProbe {
    serial_number: Option<String>,
    software_version: Option<String>,
    model: Option<String>,
}

impl MdcProbe {
    fn parse(response: &str) -> Option<Self> {
        let probe = Self {
            serial_number: mdc_field(response, "SERIAL NUMBER"),
            software_version: mdc_field(response, "SOFTWARE VERSION"),
            model: mdc_field(response, "MODEL"),
        };
        if probe.serial_number.is_some() || probe.software_version.is_some() || probe.model.is_some() {
            Some(probe)
        } else {
            None
        }
    }

    fn diagnosis(&self, port: u16) -> String {
        let mut details = Vec::new();
        if let Some(model) = &self.model {
            details.push(format!("model={model}"));
        }
        if let Some(serial_number) = &self.serial_number {
            details.push(format!("serial={serial_number}"));
        }
        if let Some(software_version) = &self.software_version {
            details.push(format!("software={software_version}"));
        }
        let detail = if details.is_empty() {
            String::new()
        } else {
            format!(" ({})", details.join(" "))
        };
        format!(
            "port {port} is serving Haas MDC Q commands{detail}, not MTConnect HTTP. MTConnect uses fixed port 8082; move Setting 143 Machine Data Collect to a different port such as 5051"
        )
    }
}

fn mdc_field(response: &str, label: &str) -> Option<String> {
    for line in response.lines() {
        let line = line.trim().trim_start_matches('>').trim();
        let Some(value) = line.strip_prefix(label).and_then(|rest| rest.strip_prefix(',')) else {
            continue;
        };
        let value = value.trim();
        if !value.is_empty() {
            return Some(value.to_string());
        }
    }
    None
}

#[derive(Debug)]
struct ScanResults {
    found: Vec<ScanMachine>,
    failed: Vec<ScanFailure>,
}

impl ScanResults {
    fn ensure_single_target_found(&self, target: &ScanTarget) -> Result<()> {
        if !self.found.is_empty() || target.hosts.len() != 1 {
            return Ok(());
        }

        let ip = target.hosts[0];
        if let Some(failure) = self.failed.iter().find(|failure| failure.ip == ip) {
            bail!("no Haas machine found at {ip}: {}", failure.error);
        }
        bail!("no Haas machine found at {ip}");
    }
}

#[derive(Debug)]
struct ScanFailure {
    ip: Ipv4Addr,
    error: String,
}

#[derive(Debug)]
struct ScanOutcome {
    ip: Ipv4Addr,
    result: Result<ScanMachine>,
}

#[derive(Debug)]
struct ScanTarget {
    label: String,
    hosts: Vec<Ipv4Addr>,
}

impl ScanTarget {
    fn from_args(args: &Cli, scan_args: &ScanArgs) -> Result<Self> {
        let label = if let Some(network) = &scan_args.network {
            network.clone()
        } else if let Some(IpAddr::V4(ip)) = args.ip {
            default_ipv4_network(ip)
        } else if let Some(IpAddr::V6(_)) = args.ip {
            bail!("scan only supports IPv4 targets");
        } else {
            crate::config::DEFAULT_DISCOVERY_NETWORK.to_string()
        };
        Self::from_label(label, scan_args.max_hosts.get())
    }

    fn from_label(label: impl Into<String>, max_hosts: usize) -> Result<Self> {
        let label = label.into();
        let hosts = parse_scan_hosts(&label)?;
        if hosts.len() > max_hosts {
            bail!(
                "scan target {label} expands to {} hosts, above --max-hosts {}",
                hosts.len(),
                max_hosts
            );
        }
        Ok(Self { label, hosts })
    }
}

fn default_ipv4_network(ip: Ipv4Addr) -> String {
    let octets = ip.octets();
    format!("{}.{}.{}.0/24", octets[0], octets[1], octets[2])
}

fn parse_scan_hosts(raw: &str) -> Result<Vec<Ipv4Addr>> {
    if let Some((base, prefix)) = raw.split_once('/') {
        let base: Ipv4Addr = base
            .parse()
            .with_context(|| format!("invalid IPv4 network address {base}"))?;
        let prefix: u32 = prefix
            .parse()
            .with_context(|| format!("invalid IPv4 prefix length {prefix}"))?;
        return hosts_from_cidr(base, prefix);
    }

    if let Some((start, end)) = raw.split_once('-') {
        let start: Ipv4Addr = start
            .parse()
            .with_context(|| format!("invalid IPv4 range start {start}"))?;
        let end = parse_range_end(start, end)?;
        return hosts_from_range(start, end);
    }

    let ip: Ipv4Addr = raw.parse().with_context(|| format!("invalid IPv4 scan target {raw}"))?;
    Ok(vec![ip])
}

fn parse_range_end(start: Ipv4Addr, raw_end: &str) -> Result<Ipv4Addr> {
    if raw_end.contains('.') {
        return raw_end
            .parse()
            .with_context(|| format!("invalid IPv4 range end {raw_end}"));
    }
    let last_octet: u8 = raw_end
        .parse()
        .with_context(|| format!("invalid IPv4 range end octet {raw_end}"))?;
    let [a, b, c, _] = start.octets();
    Ok(Ipv4Addr::new(a, b, c, last_octet))
}

fn hosts_from_cidr(base: Ipv4Addr, prefix: u32) -> Result<Vec<Ipv4Addr>> {
    if prefix > 32 {
        bail!("IPv4 prefix length must be <= 32");
    }
    let host_count = 1u64 << (32 - prefix);
    let mask = if prefix == 0 { 0 } else { u32::MAX << (32 - prefix) };
    let network = u32::from(base) & mask;
    let first = if host_count > 2 { network + 1 } else { network };
    let last = if host_count > 2 {
        network + host_count as u32 - 2
    } else {
        network + host_count as u32 - 1
    };
    Ok((first..=last).map(Ipv4Addr::from).collect())
}

fn hosts_from_range(start: Ipv4Addr, end: Ipv4Addr) -> Result<Vec<Ipv4Addr>> {
    let start = u32::from(start);
    let end = u32::from(end);
    if start > end {
        bail!("IPv4 range start must be <= end");
    }
    Ok((start..=end).map(Ipv4Addr::from).collect())
}

#[derive(Debug, Serialize)]
struct ScanReport {
    network: String,
    port: u16,
    scanned: usize,
    found: Vec<ScanMachine>,
    cache_path: Option<String>,
}

impl ScanReport {
    fn human(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "Haas Scan");
        let _ = writeln!(
            out,
            "Network: {}  Port: {}  Scanned: {}  Found: {}",
            self.network,
            self.port,
            self.scanned,
            self.found.len()
        );
        if let Some(cache_path) = &self.cache_path {
            let _ = writeln!(out, "Cache: {cache_path}");
        }
        for machine in &self.found {
            let _ = writeln!(out);
            let _ = writeln!(out, "{}", machine.endpoint);
            let _ = writeln!(
                out,
                "  Sender: {}  Version: {}  Instance: {}",
                machine.sender, machine.version, machine.instance_id
            );
            for device in &machine.devices {
                let _ = writeln!(out, "  {}", device.display_line());
            }
        }
        out
    }
}

#[derive(Debug, Serialize, Clone)]
pub struct ScanMachine {
    pub ip: Ipv4Addr,
    pub port: u16,
    pub endpoint: String,
    pub sender: String,
    pub version: String,
    pub instance_id: u64,
    pub devices: Vec<MachineDevice>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, JsonSchema)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct MachineCache {
    pub machines: Vec<CachedMachine>,
}

impl MachineCache {
    pub fn load() -> Result<Self> {
        let path = Self::path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let contents = fs::read_to_string(&path).with_context(|| format!("failed to read {}", path.display()))?;
        serde_json::from_str(&contents).with_context(|| format!("failed to parse {}", path.display()))
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| format!("failed to create {}", parent.display()))?;
        }
        let contents = serde_json::to_string_pretty(self).context("failed to serialize Haas machine cache")?;
        fs::write(&path, contents).with_context(|| format!("failed to write {}", path.display()))
    }

    pub fn merge(&mut self, machines: impl IntoIterator<Item = CachedMachine>) {
        for machine in machines {
            if let Some(existing) = self
                .machines
                .iter_mut()
                .find(|existing| existing.ip == machine.ip && existing.port == machine.port)
            {
                *existing = machine;
            } else {
                self.machines.push(machine);
            }
        }
        self.machines.sort_by_key(|machine| (machine.ip, machine.port));
    }

    pub fn find(&self, ip: Ipv4Addr, port: u16) -> Option<&CachedMachine> {
        self.machines
            .iter()
            .find(|machine| machine.ip == ip && machine.port == port)
    }

    pub fn path() -> Result<PathBuf> {
        if let Some(path) = std::env::var_os("HAAS_STATS_CACHE") {
            return Ok(PathBuf::from(path));
        }
        if let Some(path) = std::env::var_os("XDG_CACHE_HOME") {
            return Ok(PathBuf::from(path).join("haas-stats").join("machines.json"));
        }
        let Some(home) = std::env::var_os("HOME") else {
            bail!("HOME is not set; set HAAS_STATS_CACHE to choose a cache path");
        };
        Ok(PathBuf::from(home)
            .join(".cache")
            .join("haas-stats")
            .join("machines.json"))
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, JsonSchema)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct CachedMachine {
    #[cfg_attr(feature = "ts-rs-export", ts(type = "string"))]
    pub ip: Ipv4Addr,
    pub port: u16,
    endpoint: String,
    sender: String,
    version: String,
    #[cfg_attr(feature = "ts-rs-export", ts(type = "number"))]
    instance_id: u64,
    pub devices: Vec<MachineDevice>,
}

impl CachedMachine {
    pub fn from_scan_machine(machine: &ScanMachine) -> Self {
        Self {
            ip: machine.ip,
            port: machine.port,
            endpoint: machine.endpoint.clone(),
            sender: machine.sender.clone(),
            version: machine.version.clone(),
            instance_id: machine.instance_id,
            devices: machine.devices.clone(),
        }
    }

    pub fn endpoint(&self) -> String {
        if self.endpoint.is_empty() {
            format!("http://{}:{}", self.ip, self.port)
        } else {
            self.endpoint.clone()
        }
    }
}

fn write_scan_report<T: Serialize>(
    report: &T,
    human: String,
    output_format: OutputFormat,
    out: Option<&std::path::Path>,
) -> Result<()> {
    let output = match output_format {
        OutputFormat::Human => human,
        OutputFormat::Json => {
            serde_json::to_string_pretty(report).context("failed to serialize scan report as JSON")?
        }
        OutputFormat::Ndjson => {
            let mut line = serde_json::to_string(report).context("failed to serialize scan report as NDJSON")?;
            line.push('\n');
            line
        }
        OutputFormat::Xml => bail!("--xml is not supported for scan"),
    };
    output::write(&output, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ipv4(ip: &str) -> Ipv4Addr {
        ip.parse().expect("test IP should parse")
    }

    fn machine(ip: &str, port: u16, device: &str) -> CachedMachine {
        CachedMachine {
            ip: ipv4(ip),
            port,
            endpoint: format!("http://{ip}:{port}"),
            sender: "Haas".to_string(),
            version: "2.0".to_string(),
            instance_id: 1,
            devices: vec![MachineDevice {
                name: device.to_string(),
                uuid: None,
                model: None,
                serial_number: None,
                software_version: None,
            }],
        }
    }

    fn scan_machine(ip: &str) -> ScanMachine {
        ScanMachine {
            ip: ipv4(ip),
            port: 8082,
            endpoint: format!("http://{ip}:8082"),
            sender: "NGC".to_string(),
            version: "1.2.0.1.2".to_string(),
            instance_id: 1,
            devices: vec![MachineDevice {
                name: "VF-3SSYT".to_string(),
                uuid: None,
                model: Some("VF-3SSYT".to_string()),
                serial_number: Some("1221371".to_string()),
                software_version: None,
            }],
        }
    }

    #[test]
    fn parses_single_ipv4_target() {
        assert_eq!(
            parse_scan_hosts("192.168.1.55").expect("single target"),
            vec![ipv4("192.168.1.55")]
        );
    }

    #[test]
    fn parses_ipv4_range_with_short_end() {
        assert_eq!(
            parse_scan_hosts("192.168.1.10-12").expect("range target"),
            vec![ipv4("192.168.1.10"), ipv4("192.168.1.11"), ipv4("192.168.1.12")]
        );
    }

    #[test]
    fn parses_ipv4_cidr_without_network_and_broadcast_for_normal_subnets() {
        assert_eq!(
            parse_scan_hosts("192.168.1.0/30").expect("cidr target"),
            vec![ipv4("192.168.1.1"), ipv4("192.168.1.2")]
        );
    }

    #[test]
    fn keeps_all_addresses_for_point_to_point_cidr() {
        assert_eq!(
            parse_scan_hosts("192.168.1.0/31").expect("cidr target"),
            vec![ipv4("192.168.1.0"), ipv4("192.168.1.1")]
        );
    }

    #[test]
    fn rejects_backward_ipv4_ranges() {
        let err = parse_scan_hosts("192.168.1.12-10").expect_err("backward range should fail");

        assert!(err.to_string().contains("start must be <= end"));
    }

    #[test]
    fn mdc_probe_parses_q_command_responses() {
        let probe = MdcProbe::parse(
            ">>SERIAL NUMBER, 1218497\r\n>>SOFTWARE VERSION, 100.25.001.1201\r\n>>MODEL, SMINIMILL\r\n>",
        )
        .expect("Q command response should identify MDC");

        assert_eq!(
            probe,
            MdcProbe {
                serial_number: Some("1218497".to_string()),
                software_version: Some("100.25.001.1201".to_string()),
                model: Some("SMINIMILL".to_string()),
            }
        );
        assert!(probe.diagnosis(8082).contains("Setting 143 Machine Data Collect"));
    }

    #[test]
    fn mdc_probe_ignores_unknown_responses() {
        assert!(MdcProbe::parse("HTTP/1.1 200 OK\r\n\r\n").is_none());
    }

    #[test]
    fn single_target_scan_reports_underlying_failure() {
        let target = ScanTarget {
            label: "192.168.1.55".to_string(),
            hosts: vec![ipv4("192.168.1.55")],
        };
        let results = ScanResults {
            found: Vec::new(),
            failed: vec![ScanFailure {
                ip: ipv4("192.168.1.55"),
                error: "GET http://192.168.1.55:8082/ failed after 4 attempts: operation timed out".to_string(),
            }],
        };

        let err = results
            .ensure_single_target_found(&target)
            .expect_err("single-host scan miss should explain the request failure");

        assert!(err.to_string().contains("no Haas machine found at 192.168.1.55"));
        assert!(err.to_string().contains("operation timed out"));
    }

    #[test]
    fn network_scan_misses_stay_non_fatal() {
        let target = ScanTarget {
            label: "192.168.1.0/30".to_string(),
            hosts: vec![ipv4("192.168.1.1"), ipv4("192.168.1.2")],
        };
        let results = ScanResults {
            found: Vec::new(),
            failed: vec![
                ScanFailure {
                    ip: ipv4("192.168.1.1"),
                    error: "connection refused".to_string(),
                },
                ScanFailure {
                    ip: ipv4("192.168.1.2"),
                    error: "operation timed out".to_string(),
                },
            ],
        };

        results
            .ensure_single_target_found(&target)
            .expect("network scans should tolerate non-Haas hosts");
    }

    #[test]
    fn single_target_scan_succeeds_when_machine_is_found() {
        let target = ScanTarget {
            label: "192.168.1.55".to_string(),
            hosts: vec![ipv4("192.168.1.55")],
        };
        let results = ScanResults {
            found: vec![scan_machine("192.168.1.55")],
            failed: Vec::new(),
        };

        results
            .ensure_single_target_found(&target)
            .expect("single-host scan should pass when the machine was found");
    }

    #[test]
    fn merge_replaces_existing_machine_and_keeps_stable_order() {
        let mut cache = MachineCache {
            machines: vec![
                machine("192.168.1.20", 8082, "OLD"),
                machine("192.168.1.10", 8082, "VF-2"),
            ],
        };

        cache.merge([
            machine("192.168.1.20", 8082, "VF-3"),
            machine("192.168.1.5", 8082, "VF-1"),
        ]);

        let devices = cache
            .machines
            .iter()
            .map(|machine| (machine.ip.to_string(), machine.devices[0].name.clone()))
            .collect::<Vec<_>>();
        assert_eq!(
            devices,
            vec![
                ("192.168.1.5".to_string(), "VF-1".to_string()),
                ("192.168.1.10".to_string(), "VF-2".to_string()),
                ("192.168.1.20".to_string(), "VF-3".to_string())
            ]
        );
    }

    #[test]
    fn cached_machine_endpoint_falls_back_when_old_cache_lacks_endpoint() {
        let mut cached = machine("192.168.1.55", 8082, "VF-3");
        cached.endpoint.clear();

        assert_eq!(cached.endpoint(), "http://192.168.1.55:8082");
    }

    #[test]
    fn machine_cache_round_trips_with_typed_ip_addresses() {
        let cache = MachineCache {
            machines: vec![machine("192.168.1.55", 8082, "VF-3SSYT")],
        };

        let json = serde_json::to_string(&cache).expect("cache should serialize");
        assert!(json.contains("\"192.168.1.55\""));
        let decoded: MachineCache = serde_json::from_str(&json).expect("cache should deserialize");

        assert_eq!(decoded.machines[0].ip, ipv4("192.168.1.55"));
        assert_eq!(decoded.machines[0].devices[0].name, "VF-3SSYT");
    }

    #[test]
    fn machine_cache_find_matches_ip_and_port() {
        let cache = MachineCache {
            machines: vec![
                machine("192.168.1.55", 8082, "VF-3SSYT"),
                machine("192.168.1.55", 5000, "VF-3SSYT-ALT"),
            ],
        };

        let machine = cache
            .find(ipv4("192.168.1.55"), 5000)
            .expect("cache should find exact ip and port");

        assert_eq!(machine.devices[0].name, "VF-3SSYT-ALT");
        assert!(cache.find(ipv4("192.168.1.55"), 80).is_none());
    }
}
