use std::{error::Error, fs, path::PathBuf};

use crate::{cli::Cli, mtconnect};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Json,
    Xml,
    Human,
}

impl OutputFormat {
    pub fn from_cli(args: &Cli) -> Self {
        if args.xml {
            OutputFormat::Xml
        } else if args.human || args.follow {
            OutputFormat::Human
        } else {
            OutputFormat::Json
        }
    }
}

pub fn render(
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

pub fn write(output: &str, out: Option<&PathBuf>) -> Result<(), Box<dyn Error>> {
    if let Some(out) = out {
        fs::write(out, output)?;
        println!("Wrote {} bytes to {}", output.len(), out.display());
    } else {
        println!("{output}");
    }
    Ok(())
}
