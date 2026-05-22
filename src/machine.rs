use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::mtconnect;

#[derive(Debug, Serialize, Deserialize, Clone, JsonSchema, PartialEq, Eq)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS), ts(export))]
pub struct MachineDevice {
    pub name: String,
    pub uuid: Option<String>,
    pub model: Option<String>,
    pub serial_number: Option<String>,
    pub software_version: Option<String>,
}

impl MachineDevice {
    pub fn display_line(&self) -> String {
        let mut line = self.name.clone();
        if let Some(model) = &self.model {
            line.push_str(&format!(" model={model}"));
        }
        if let Some(serial) = &self.serial_number {
            line.push_str(&format!(" serial={serial}"));
        }
        if let Some(version) = &self.software_version {
            line.push_str(&format!(" software={version}"));
        }
        line
    }
}

impl From<mtconnect::Device> for MachineDevice {
    fn from(device: mtconnect::Device) -> Self {
        let description = device.description;
        Self {
            name: device.name,
            uuid: device.uuid,
            model: description.as_ref().and_then(|description| description.model.clone()),
            serial_number: description
                .as_ref()
                .and_then(|description| description.serial_number.clone()),
            software_version: description.and_then(|description| description.software_version),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_line_includes_available_identity_fields() {
        let device = MachineDevice {
            name: "VF-3SSYT".to_string(),
            uuid: Some("uuid".to_string()),
            model: Some("VF-3SSYT".to_string()),
            serial_number: Some("12345".to_string()),
            software_version: Some("100.24.000.1000".to_string()),
        };

        assert_eq!(
            device.display_line(),
            "VF-3SSYT model=VF-3SSYT serial=12345 software=100.24.000.1000"
        );
    }

    #[test]
    fn display_line_omits_missing_fields() {
        let device = MachineDevice {
            name: "VF-2".to_string(),
            uuid: None,
            model: None,
            serial_number: None,
            software_version: None,
        };

        assert_eq!(device.display_line(), "VF-2");
    }
}
