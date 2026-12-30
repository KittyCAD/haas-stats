//! Manage an explicit collector file, never the discovery cache or a controller.
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::Path,
};

use anyhow::{Context, Result, ensure};
use uuid::Uuid;

use crate::{
    cli::{Cli, Machines},
    config::{MachineEnrollment, ServiceConfig},
};

pub fn run(args: &Cli, command: &Machines) -> Result<()> {
    let path = args.config.as_deref().context("machines requires --config <file>")?;
    ensure!(
        args.out.is_none() && !args.xml && !args.human && !args.ndjson && !args.follow,
        "machines writes JSON to stdout"
    );
    let path = path.canonicalize().context("open existing collector configuration")?;
    let file = File::open(&path)?;
    if matches!(command, Machines::Add { .. }) {
        file.try_lock().context("another process is editing this config")?;
    }
    let raw = fs::read_to_string(&path)?;
    let config: ServiceConfig = toml::from_str(&raw).map_err(|_| anyhow::anyhow!("invalid collector TOML"))?;
    let machines = &config.telemetry.machines;
    match command {
        Machines::List => println!("{}", serde_json::to_string_pretty(machines)?),
        Machines::Add {
            id,
            name,
            address,
            dry_run,
        } => {
            ensure!(
                !id.is_empty() && id.bytes().all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c)),
                "use letters, numbers, underscores and dashes for a permanent ID"
            );
            ensure!(!name.trim().is_empty(), "a display name is required");
            ensure!(args.port != Some(0), "port must be positive");
            if let Some(device) = &args.device {
                ensure!(!matches!(device.trim(), "" | "." | ".."), "invalid device");
            }
            let machine = MachineEnrollment {
                id: id.clone(),
                name: name.trim().to_owned(),
                address: *address,
                port: args.port,
                device: args.device.clone(),
            };
            let endpoint = |m: &MachineEnrollment| {
                (
                    m.address,
                    m.port.unwrap_or(config.haas.port),
                    m.device.clone().or_else(|| config.haas.device.clone()),
                )
            };
            ensure!(machines.iter().all(|m| m.id != *id), "machine ID is already enrolled");
            ensure!(
                machines.iter().all(|m| endpoint(m) != endpoint(&machine)),
                "controller is already enrolled"
            );
            // Append a TOML table to retain comments, unknown settings and formatting.
            let updated = format!("{}\n[[telemetry.machines]]\n{}", raw, toml::to_string(&machine)?);
            let verified: ServiceConfig = toml::from_str(&updated)
                .map_err(|_| anyhow::anyhow!("use [[telemetry.machines]] tables instead of an inline array"))?;
            ensure!(
                verified.telemetry.machines.len() == machines.len() + 1,
                "invalid enrollment"
            );
            if !*dry_run {
                replace(&path, &file, &raw, &updated)?;
            }
            println!("{}", serde_json::to_string_pretty(&verified.telemetry.machines)?);
        }
    }
    Ok(())
}

fn replace(path: &Path, original: &File, expected: &str, contents: &str) -> Result<()> {
    let tmp = path.with_file_name(format!(".collector-{}.tmp", Uuid::new_v4()));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut output = options.open(&tmp)?;
    let result = (|| {
        output.write_all(contents.as_bytes())?;
        output.set_permissions(original.metadata()?.permissions())?;
        output.sync_all()?;
        ensure!(fs::read_to_string(path)? == expected, "configuration changed; retry");
        fs::rename(&tmp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}
