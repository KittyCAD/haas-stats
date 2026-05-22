use std::{fs, path::Path};

use anyhow::{Context, Result};

use crate::{cli::Cli, mtconnect};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Json,
    Xml,
    Human,
    Ndjson,
}

impl OutputFormat {
    pub fn from_cli(args: &Cli) -> Self {
        if args.xml {
            OutputFormat::Xml
        } else if args.ndjson {
            OutputFormat::Ndjson
        } else if args.human || args.follow {
            OutputFormat::Human
        } else {
            OutputFormat::Json
        }
    }

    pub fn from_cli_or(args: &Cli, default: Self) -> Self {
        if args.xml || args.ndjson || args.human || args.json {
            Self::from_cli(args)
        } else {
            default
        }
    }
}

pub fn render(body: Vec<u8>, output_format: OutputFormat, units: Option<&mtconnect::UnitsMap>) -> Result<String> {
    match output_format {
        OutputFormat::Xml => String::from_utf8(body).context("MTConnect response was not valid UTF-8"),
        OutputFormat::Json => {
            let parsed = parse_mtconnect(body)?;
            serde_json::to_string_pretty(&parsed).context("failed to serialize MTConnect response as JSON")
        }
        OutputFormat::Ndjson => {
            let parsed = parse_mtconnect(body)?;
            parsed
                .ndjson(units)
                .context("failed to serialize MTConnect response as NDJSON")
        }
        OutputFormat::Human => {
            let parsed = parse_mtconnect(body)?;
            Ok(parsed.human(units))
        }
    }
}

fn parse_mtconnect(body: Vec<u8>) -> Result<mtconnect::ParsedDocument> {
    let xml = String::from_utf8(body).context("MTConnect response was not valid UTF-8")?;
    mtconnect::parse_any(&xml).context("failed to parse MTConnect response")
}

pub fn write(output: &str, out: Option<&Path>) -> Result<()> {
    if let Some(out) = out {
        fs::write(out, output).with_context(|| format!("failed to write output to {}", out.display()))?;
        println!("Wrote {} bytes to {}", output.len(), out.display());
    } else if output.ends_with('\n') {
        print!("{output}");
    } else {
        println!("{output}");
    }
    Ok(())
}
