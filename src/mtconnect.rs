#![allow(dead_code)]

use std::{collections::HashMap, fmt::Write};

use parse_display::{Display, FromStr};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use thiserror::Error;

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename = "MTConnectDevices")]
pub struct MtConnectDevices {
    #[serde(rename = "Header")]
    pub header: DevicesHeader,
    #[serde(rename = "Devices")]
    pub devices: Devices,
}

impl MtConnectDevices {
    pub fn summary(&self) -> String {
        let device_count = self.devices.devices.len();
        let mut total_components = 0usize;
        let mut total_data_items = 0usize;
        let names: Vec<&str> = self.devices.devices.iter().map(|device| device.name.as_str()).collect();

        for device in &self.devices.devices {
            total_components += device.component_count();
            total_data_items += device.data_item_count();
        }

        format!(
            "MTConnect Devices\nDevices: {device_count}\nNames: {names}\nComponents: {total_components}\nDataItems: {total_data_items}",
            names = names.join(", ")
        )
    }

    pub fn device_names(&self) -> Vec<String> {
        self.devices.devices.iter().map(|device| device.name.clone()).collect()
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DevicesHeader {
    #[serde(rename = "@creationTime")]
    pub creation_time: Timestamp,
    #[serde(rename = "@sender")]
    pub sender: String,
    #[serde(rename = "@instanceId")]
    pub instance_id: u64,
    #[serde(rename = "@version")]
    pub version: String,
    #[serde(rename = "@assetBufferSize")]
    pub asset_buffer_size: Option<u64>,
    #[serde(rename = "@assetCount")]
    pub asset_count: Option<u64>,
    #[serde(rename = "@bufferSize")]
    pub buffer_size: Option<u64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Devices {
    #[serde(rename = "Device")]
    pub devices: Vec<Device>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Device {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@name")]
    pub name: String,
    #[serde(rename = "@uuid")]
    pub uuid: Option<String>,
    #[serde(rename = "@sampleInterval")]
    pub sample_interval: Option<u64>,
    #[serde(rename = "Description")]
    pub description: Option<DeviceDescription>,
    #[serde(rename = "DataItems")]
    pub data_items: Option<DataItems>,
    #[serde(rename = "Components")]
    pub components: Option<Components>,
}

impl Device {
    fn component_count(&self) -> usize {
        self.components.as_ref().map(Components::component_count).unwrap_or(0)
    }

    fn data_item_count(&self) -> usize {
        let mut count = self.data_items.as_ref().map(DataItems::len).unwrap_or(0);
        if let Some(components) = &self.components {
            count += components.data_item_count();
        }
        count
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DeviceDescription {
    #[serde(rename = "@manufacturer")]
    pub manufacturer: Option<String>,
    #[serde(rename = "@model")]
    pub model: Option<String>,
    #[serde(rename = "@serialNumber")]
    pub serial_number: Option<String>,
    #[serde(rename = "@softwareVersion")]
    pub software_version: Option<String>,
    #[serde(rename = "@netshareHostname")]
    pub netshare_hostname: Option<String>,
    #[serde(rename = "@machineType")]
    pub machine_type: Option<String>,
    #[serde(rename = "@definitionFileVersion")]
    pub definition_file_version: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DataItems {
    #[serde(rename = "DataItem")]
    pub items: Vec<DataItem>,
}

impl DataItems {
    fn len(&self) -> usize {
        self.items.len()
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DataItem {
    #[serde(rename = "@id")]
    pub id: DataItemId,
    #[serde(rename = "@category")]
    pub category: DataItemCategory,
    #[serde(rename = "@type")]
    pub item_type: DataItemType,
    #[serde(rename = "@name")]
    pub name: Option<String>,
    #[serde(rename = "@subType")]
    pub sub_type: Option<DataItemSubType>,
    #[serde(rename = "@units")]
    pub units: Option<Unit>,
    #[serde(rename = "@nativeUnits")]
    pub native_units: Option<Unit>,
    #[serde(rename = "@sampleRate")]
    pub sample_rate: Option<f64>,
    #[serde(rename = "@representation")]
    pub representation: Option<String>,
    #[serde(rename = "Source")]
    pub source: Option<Source>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Source {
    #[serde(rename = "$text")]
    pub text: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Components {
    #[serde(rename = "$value")]
    pub components: Vec<ComponentElement>,
}

impl Components {
    fn component_count(&self) -> usize {
        let mut count = self.components.len();
        for component in &self.components {
            if let Some(children) = &component.component().components {
                count += children.component_count();
            }
        }
        count
    }

    fn data_item_count(&self) -> usize {
        let mut count = 0usize;
        for component in &self.components {
            count += component
                .component()
                .data_items
                .as_ref()
                .map(DataItems::len)
                .unwrap_or(0);
            if let Some(children) = &component.component().components {
                count += children.data_item_count();
            }
        }
        count
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub enum ComponentElement {
    #[serde(rename = "Activecodes")]
    ActiveCodes(Component),
    #[serde(rename = "Activeport")]
    ActivePort(Component),
    #[serde(rename = "Auxiliaryequipment")]
    AuxiliaryEquipment(Component),
    #[serde(rename = "Axes")]
    Axes(Component),
    #[serde(rename = "Axis")]
    Axis(Component),
    #[serde(rename = "Axis_coupling")]
    AxisCoupling(Component),
    #[serde(rename = "Capability")]
    Capability(Component),
    #[serde(rename = "Compensation")]
    Compensation(Component),
    #[serde(rename = "Contourcontrol")]
    ContourControl(Component),
    #[serde(rename = "Controller")]
    Controller(Component),
    #[serde(rename = "Controloptionsfeatures")]
    ControlOptionsFeatures(Component),
    #[serde(rename = "Coolant")]
    Coolant(Component),
    #[serde(rename = "Gcodeoffset")]
    GcodeOffset(Component),
    #[serde(rename = "General")]
    General(Component),
    #[serde(rename = "Lengthandwear")]
    LengthAndWear(Component),
    #[serde(rename = "Macrovariablestart")]
    MacroVariableStart(Component),
    #[serde(rename = "Maxfeedacceleration")]
    MaxFeedAcceleration(Component),
    #[serde(rename = "Maxfeedvelocity")]
    MaxFeedVelocity(Component),
    #[serde(rename = "Miscellaneous")]
    Miscellaneous(Component),
    #[serde(rename = "Mrzp")]
    Mrzp(Component),
    #[serde(rename = "Numberofstationstools")]
    NumberOfStationsTools(Component),
    #[serde(rename = "Program")]
    Program(Component),
    #[serde(rename = "Rotarymodel")]
    RotaryModel(Component),
    #[serde(rename = "Secondarysafetyposition")]
    SecondarySafetyPosition(Component),
    #[serde(rename = "Settings")]
    Settings(Component),
    #[serde(rename = "Setting")]
    Setting(Component),
    #[serde(rename = "Spindlecenterline")]
    SpindleCenterline(Component),
    #[serde(rename = "Spindles")]
    Spindles(Component),
    #[serde(rename = "Tailstock")]
    Tailstock(Component),
    #[serde(rename = "Toolchangeposition")]
    ToolChangePosition(Component),
    #[serde(rename = "Toolchanger")]
    ToolChanger(Component),
    #[serde(rename = "Toolchangertype")]
    ToolChangeType(Component),
    #[serde(rename = "Toolinformation")]
    ToolInformation(Component),
    #[serde(rename = "Tooloffsetlathe")]
    ToolOffsetLathe(Component),
    #[serde(rename = "Tooloffsetmill")]
    ToolOffsetMill(Component),
    #[serde(rename = "Userposition")]
    UserPosition(Component),
    #[serde(rename = "Workoffset")]
    WorkOffset(Component),
}

impl ComponentElement {
    fn component(&self) -> &Component {
        match self {
            ComponentElement::ActiveCodes(component)
            | ComponentElement::ActivePort(component)
            | ComponentElement::AuxiliaryEquipment(component)
            | ComponentElement::Axes(component)
            | ComponentElement::Axis(component)
            | ComponentElement::AxisCoupling(component)
            | ComponentElement::Capability(component)
            | ComponentElement::Compensation(component)
            | ComponentElement::ContourControl(component)
            | ComponentElement::Controller(component)
            | ComponentElement::ControlOptionsFeatures(component)
            | ComponentElement::Coolant(component)
            | ComponentElement::GcodeOffset(component)
            | ComponentElement::General(component)
            | ComponentElement::LengthAndWear(component)
            | ComponentElement::MacroVariableStart(component)
            | ComponentElement::MaxFeedAcceleration(component)
            | ComponentElement::MaxFeedVelocity(component)
            | ComponentElement::Miscellaneous(component)
            | ComponentElement::Mrzp(component)
            | ComponentElement::NumberOfStationsTools(component)
            | ComponentElement::Program(component)
            | ComponentElement::RotaryModel(component)
            | ComponentElement::SecondarySafetyPosition(component)
            | ComponentElement::Settings(component)
            | ComponentElement::Setting(component)
            | ComponentElement::SpindleCenterline(component)
            | ComponentElement::Spindles(component)
            | ComponentElement::Tailstock(component)
            | ComponentElement::ToolChangePosition(component)
            | ComponentElement::ToolChanger(component)
            | ComponentElement::ToolChangeType(component)
            | ComponentElement::ToolInformation(component)
            | ComponentElement::ToolOffsetLathe(component)
            | ComponentElement::ToolOffsetMill(component)
            | ComponentElement::UserPosition(component)
            | ComponentElement::WorkOffset(component) => component,
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Component {
    #[serde(rename = "@id")]
    pub id: Option<String>,
    #[serde(rename = "@name")]
    pub name: Option<String>,
    #[serde(rename = "@uuid")]
    pub uuid: Option<String>,
    #[serde(rename = "@sampleInterval")]
    pub sample_interval: Option<u64>,
    #[serde(rename = "Description")]
    pub description: Option<DeviceDescription>,
    #[serde(rename = "DataItems")]
    pub data_items: Option<DataItems>,
    #[serde(rename = "Components")]
    pub components: Option<Components>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename = "MTConnectStreams")]
pub struct MtConnectStreams {
    #[serde(rename = "Header")]
    pub header: StreamsHeader,
    #[serde(rename = "Streams")]
    pub streams: Streams,
}

impl MtConnectStreams {
    pub fn summary(&self) -> String {
        let device_streams = self.streams.device_streams.len();
        let mut component_streams = 0usize;
        let mut sample_items = 0usize;
        let mut event_items = 0usize;
        let mut condition_items = 0usize;

        for device_stream in &self.streams.device_streams {
            component_streams += device_stream.component_streams.len();
            for component in &device_stream.component_streams {
                if let Some(samples) = &component.samples {
                    sample_items += samples.items.len();
                }
                if let Some(events) = &component.events {
                    event_items += events.items.len();
                }
                if let Some(condition) = &component.condition {
                    condition_items += condition.items.len();
                }
            }
        }

        format!(
            "MTConnect Streams\nDeviceStreams: {device_streams}\nComponentStreams: {component_streams}\nSamples: {sample_items}\nEvents: {event_items}\nConditions: {condition_items}"
        )
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct StreamsHeader {
    #[serde(rename = "@creationTime")]
    pub creation_time: Timestamp,
    #[serde(rename = "@sender")]
    pub sender: String,
    #[serde(rename = "@instanceId")]
    pub instance_id: u64,
    #[serde(rename = "@version")]
    pub version: String,
    #[serde(rename = "@bufferSize")]
    pub buffer_size: u64,
    #[serde(rename = "@firstSequence")]
    pub first_sequence: Sequence,
    #[serde(rename = "@lastSequence")]
    pub last_sequence: Sequence,
    #[serde(rename = "@nextSequence")]
    pub next_sequence: Sequence,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename = "MTConnectError")]
pub struct MtConnectErrorDocument {
    #[serde(rename = "Header")]
    pub header: ErrorHeader,
    #[serde(rename = "Errors")]
    pub errors: Option<Errors>,
    #[serde(rename = "Error")]
    pub error: Option<MtConnectError>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ErrorHeader {
    #[serde(rename = "@creationTime")]
    pub creation_time: Option<Timestamp>,
    #[serde(rename = "@sender")]
    pub sender: Option<String>,
    #[serde(rename = "@instanceId")]
    pub instance_id: Option<u64>,
    #[serde(rename = "@version")]
    pub version: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Errors {
    #[serde(rename = "Error", default)]
    pub errors: Vec<MtConnectError>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MtConnectError {
    #[serde(rename = "@errorCode")]
    pub error_code: Option<String>,
    #[serde(rename = "$text")]
    pub text: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Streams {
    #[serde(rename = "DeviceStream")]
    pub device_streams: Vec<DeviceStream>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DeviceStream {
    #[serde(rename = "@name")]
    pub name: String,
    #[serde(rename = "@uuid")]
    pub uuid: Option<String>,
    #[serde(rename = "ComponentStream")]
    pub component_streams: Vec<ComponentStream>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ComponentStream {
    #[serde(rename = "@component")]
    pub component: String,
    #[serde(rename = "@componentId")]
    pub component_id: String,
    #[serde(rename = "@name")]
    pub name: Option<String>,
    #[serde(rename = "Samples")]
    pub samples: Option<DataSection>,
    #[serde(rename = "Events")]
    pub events: Option<DataSection>,
    #[serde(rename = "Condition")]
    pub condition: Option<Condition>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DataSection {
    #[serde(rename = "$value")]
    pub items: Vec<StreamData>,
}

#[derive(Debug, Deserialize, Serialize)]
pub enum StreamData {
    #[serde(rename = "AccumulatedTime")]
    AccumulatedTime(StreamValue),
    #[serde(rename = "ActiveAxes")]
    ActiveAxes(StreamValue),
    #[serde(rename = "Availability")]
    Availability(StreamValue),
    #[serde(rename = "AxisCoupling")]
    AxisCoupling(StreamValue),
    #[serde(rename = "AxisFeedrate")]
    AxisFeedrate(StreamValue),
    #[serde(rename = "ControllerMode")]
    ControllerMode(StreamValue),
    #[serde(rename = "EmergencyStop")]
    EmergencyStop(StreamValue),
    #[serde(rename = "Execution")]
    Execution(StreamValue),
    #[serde(rename = "Load")]
    Load(StreamValue),
    #[serde(rename = "Material")]
    Material(StreamValue),
    #[serde(rename = "Message")]
    Message(Message),
    #[serde(rename = "PathFeedrate")]
    PathFeedrate(StreamValue),
    #[serde(rename = "PathFeedrateOverride")]
    PathFeedrateOverride(StreamValue),
    #[serde(rename = "PathPosition")]
    PathPosition(StreamValue),
    #[serde(rename = "Position")]
    Position(StreamValue),
    #[serde(rename = "Program")]
    Program(StreamValue),
    #[serde(rename = "SpindleSpeed")]
    SpindleSpeed(StreamValue),
    #[serde(rename = "WorkOffset")]
    WorkOffset(StreamValue),
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Message {
    #[serde(flatten)]
    pub meta: StreamValue,
    #[serde(rename = "Haas")]
    pub haas: Option<Haas>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Haas {
    #[serde(rename = "Alarms")]
    pub alarms: Option<Alarms>,
    #[serde(rename = "EventLogEntries")]
    pub event_log_entries: Option<EventLogEntries>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Alarms {
    #[serde(default, rename = "Alarm")]
    pub alarms: Vec<Alarm>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Alarm {
    #[serde(rename = "@alarmNumber")]
    pub alarm_number: u32,
    #[serde(rename = "@timestamp")]
    pub timestamp: Timestamp,
    #[serde(rename = "$text")]
    pub text: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct EventLogEntries {
    #[serde(rename = "EventLogEntry")]
    pub entries: Vec<HaasEventLogEntry>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct HaasEventLogEntry {
    #[serde(rename = "@id")]
    pub id: Option<u32>,
    #[serde(rename = "@timestamp")]
    pub timestamp: Timestamp,
    #[serde(rename = "$text")]
    pub text: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Condition {
    #[serde(rename = "$value")]
    pub items: Vec<ConditionValue>,
}

#[derive(Debug, Deserialize, Serialize)]
pub enum ConditionValue {
    #[serde(rename = "Fault")]
    Fault(ConditionData),
    #[serde(rename = "Warning")]
    Warning(ConditionData),
    #[serde(rename = "Normal")]
    Normal(ConditionData),
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ConditionData {
    #[serde(rename = "@dataItemId")]
    pub data_item_id: DataItemId,
    #[serde(rename = "@timestamp")]
    pub timestamp: Timestamp,
    #[serde(rename = "@sequence")]
    pub sequence: Sequence,
    #[serde(rename = "@type")]
    pub condition_type: Option<ConditionType>,
    #[serde(rename = "@name")]
    pub name: Option<String>,
    #[serde(default, rename = "$text", deserialize_with = "deserialize_data_value")]
    pub value: Option<DataValue>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct StreamValue {
    #[serde(rename = "@dataItemId")]
    pub data_item_id: DataItemId,
    #[serde(rename = "@timestamp")]
    pub timestamp: Timestamp,
    #[serde(rename = "@sequence")]
    pub sequence: Sequence,
    #[serde(rename = "@name")]
    pub name: Option<String>,
    #[serde(rename = "@subType")]
    pub sub_type: Option<DataItemSubType>,
    #[serde(default, rename = "$text", deserialize_with = "deserialize_data_value")]
    pub value: Option<DataValue>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum DataValue {
    Bool(bool),
    Number(f64),
    Text(String),
}

impl DataValue {
    fn parse(raw: &str) -> Self {
        if raw.eq_ignore_ascii_case("true") {
            return Self::Bool(true);
        }
        if raw.eq_ignore_ascii_case("false") {
            return Self::Bool(false);
        }
        if let Ok(number) = raw.parse::<f64>() {
            return Self::Number(number);
        }
        Self::Text(raw.to_string())
    }
}

fn deserialize_data_value<'de, D>(deserializer: D) -> Result<Option<DataValue>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = Option::<String>::deserialize(deserializer)?;
    Ok(raw.and_then(|value| {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(DataValue::parse(trimmed))
        }
    }))
}

#[derive(Display, FromStr, PartialEq, Eq, Debug, Serialize, Deserialize, Clone, Copy)]
#[display(style = "SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DataItemCategory {
    Event,
    Sample,
    Condition,
}

#[derive(Display, FromStr, PartialEq, Eq, Debug, Serialize, Deserialize, Clone, Copy)]
#[display(style = "SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DataItemType {
    AccumulatedTime,
    ActiveAxes,
    Availability,
    AxisCoupling,
    AxisFeedrate,
    ControllerMode,
    EmergencyStop,
    Execution,
    Load,
    Material,
    Message,
    PathFeedrate,
    PathFeedrateOverride,
    PathPosition,
    Position,
    Program,
    SpindleSpeed,
    System,
    WorkOffset,
}

#[derive(Display, FromStr, PartialEq, Eq, Debug, Serialize, Deserialize, Clone, Copy)]
#[display(style = "SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DataItemSubType {
    Actual,
    Override,
}

#[derive(Display, FromStr, PartialEq, Eq, Debug, Serialize, Deserialize, Clone, Copy)]
#[display(style = "SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Unit {
    Degree,
    Millimeter,
    #[serde(rename = "MILLIMETER/MINUTE")]
    #[display("MILLIMETER/MINUTE")]
    MillimeterPerMinute,
    #[serde(rename = "MILLIMETER/SECOND", alias = "MILLIMETER_PER_SECOND")]
    #[display("MILLIMETER/SECOND")]
    MillimeterPerSecond,
    #[serde(rename = "MILLIMETER/SECOND^2")]
    #[display("MILLIMETER/SECOND^2")]
    MillimeterPerSecondSquared,
    #[serde(rename = "KILOWATT")]
    #[display("KILOWATT")]
    Kilowatt,
    Percent,
    #[serde(rename = "REVOLUTION/MINUTE")]
    #[display("REVOLUTION/MINUTE")]
    RevolutionPerMinute,
    Second,
    #[serde(rename = "OTHER")]
    #[display("OTHER")]
    Other,
}

#[derive(Display, FromStr, PartialEq, Eq, Debug, Serialize, Deserialize, Clone, Copy)]
#[display(style = "SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConditionType {
    System,
}

#[derive(Debug, Clone, JsonSchema, PartialEq, Eq, Serialize)]
pub struct DataItemId(pub String);

impl std::fmt::Display for DataItemId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for DataItemId {
    type Err = MtConnectValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(MtConnectValidationError::EmptyDataItemId);
        }
        Ok(Self(trimmed.to_string()))
    }
}

impl<'de> Deserialize<'de> for DataItemId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        raw.parse().map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, Copy, JsonSchema, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS), ts(type = "number"))]
pub struct Sequence(pub u64);

impl std::fmt::Display for Sequence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl<'de> Deserialize<'de> for Sequence {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        let value = raw.trim().parse::<u64>().map_err(serde::de::Error::custom)?;
        Ok(Self(value))
    }
}

#[derive(Debug, Clone, JsonSchema, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS), ts(type = "string"))]
pub struct Timestamp(pub String);

impl std::fmt::Display for Timestamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for Timestamp {
    type Err = MtConnectValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(MtConnectValidationError::EmptyTimestamp);
        }
        Ok(Self(trimmed.to_string()))
    }
}

impl<'de> Deserialize<'de> for Timestamp {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        raw.parse().map_err(serde::de::Error::custom)
    }
}

pub type UnitsMap = HashMap<String, Unit>;

pub fn collect_units(devices: &MtConnectDevices) -> UnitsMap {
    let mut units = HashMap::new();
    for device in &devices.devices.devices {
        add_units_from_data_items(&mut units, device.data_items.as_ref());
        if let Some(components) = &device.components {
            add_units_from_components(&mut units, components);
        }
    }
    units
}

fn add_units_from_components(units: &mut UnitsMap, components: &Components) {
    for component in &components.components {
        let component = component.component();
        add_units_from_data_items(units, component.data_items.as_ref());
        if let Some(children) = &component.components {
            add_units_from_components(units, children);
        }
    }
}

fn add_units_from_data_items(units: &mut UnitsMap, data_items: Option<&DataItems>) {
    let Some(data_items) = data_items else {
        return;
    };

    for item in &data_items.items {
        let unit = item.units.or(item.native_units);
        if let Some(unit) = unit {
            units.insert(item.id.0.clone(), unit);
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(tag = "document", content = "data")]
pub enum ParsedDocument {
    Devices(MtConnectDevices),
    Streams(MtConnectStreams),
    Errors(MtConnectErrorDocument),
}

impl ParsedDocument {
    pub fn summary(&self) -> String {
        match self {
            ParsedDocument::Devices(devices) => devices.summary(),
            ParsedDocument::Streams(streams) => streams.summary(),
            ParsedDocument::Errors(errors) => errors.summary(),
        }
    }

    pub fn human(&self, units: Option<&UnitsMap>) -> String {
        match self {
            ParsedDocument::Devices(devices) => render_devices_human(devices),
            ParsedDocument::Streams(streams) => render_streams_human(streams, units),
            ParsedDocument::Errors(errors) => render_errors_human(errors),
        }
    }

    pub fn ndjson(&self, units: Option<&UnitsMap>) -> Result<String, serde_json::Error> {
        let mut out = String::new();
        match self {
            ParsedDocument::Devices(devices) => {
                for record in device_records(devices) {
                    push_json_line(&mut out, &record)?;
                }
            }
            ParsedDocument::Streams(streams) => {
                for record in observation_records(streams, units) {
                    push_json_line(&mut out, &record)?;
                }
            }
            ParsedDocument::Errors(errors) => {
                for record in error_records(errors) {
                    push_json_line(&mut out, &record)?;
                }
            }
        }
        Ok(out)
    }
}

pub fn parse_devices(xml: &str) -> Result<MtConnectDevices, quick_xml::DeError> {
    quick_xml::de::from_str(xml)
}

pub fn parse_streams(xml: &str) -> Result<MtConnectStreams, quick_xml::DeError> {
    quick_xml::de::from_str(xml)
}

pub fn parse_errors(xml: &str) -> Result<MtConnectErrorDocument, quick_xml::DeError> {
    quick_xml::de::from_str(xml)
}

pub fn parse_any(xml: &str) -> Result<ParsedDocument, ParseAnyError> {
    match parse_streams(xml) {
        Ok(streams) => Ok(ParsedDocument::Streams(streams)),
        Err(streams_err) => match parse_devices(xml) {
            Ok(devices) => Ok(ParsedDocument::Devices(devices)),
            Err(devices_err) => match parse_errors(xml) {
                Ok(errors) => Ok(ParsedDocument::Errors(errors)),
                Err(errors_err) => Err(ParseAnyError {
                    streams: Box::new(streams_err),
                    devices: Box::new(devices_err),
                    errors: Box::new(errors_err),
                }),
            },
        },
    }
}

#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum MtConnectValidationError {
    #[error("data item id cannot be empty")]
    EmptyDataItemId,
    #[error("timestamp cannot be empty")]
    EmptyTimestamp,
}

#[derive(Debug, Error)]
#[error(
    "failed to parse as MTConnect streams ({streams}), MTConnect devices ({devices}), or MTConnect errors ({errors})"
)]
pub struct ParseAnyError {
    streams: Box<quick_xml::DeError>,
    devices: Box<quick_xml::DeError>,
    errors: Box<quick_xml::DeError>,
}

impl MtConnectErrorDocument {
    pub fn all_errors(&self) -> Vec<&MtConnectError> {
        let mut errors = Vec::new();
        if let Some(error) = &self.error {
            errors.push(error);
        }
        if let Some(container) = &self.errors {
            errors.extend(container.errors.iter());
        }
        errors
    }

    pub fn summary(&self) -> String {
        let count = self.all_errors().len();
        format!("MTConnect Errors\nErrors: {count}")
    }
}

#[derive(Debug, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct StatusReport {
    pub creation_time: Timestamp,
    pub sender: String,
    #[cfg_attr(feature = "ts-rs-export", ts(type = "number"))]
    pub instance_id: u64,
    pub version: String,
    #[cfg_attr(feature = "ts-rs-export", ts(type = "number"))]
    pub buffer_size: u64,
    pub first_sequence: Sequence,
    pub last_sequence: Sequence,
    pub next_sequence: Sequence,
    pub devices: Vec<DeviceStatus>,
}

impl StatusReport {
    pub fn human(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "Haas Status");
        let _ = writeln!(
            out,
            "Created: {}  Sender: {}  Version: {}  Seq: {}-{} next {}",
            self.creation_time, self.sender, self.version, self.first_sequence, self.last_sequence, self.next_sequence
        );

        for device in &self.devices {
            let _ = writeln!(out);
            if let Some(uuid) = &device.uuid {
                let _ = writeln!(out, "Device: {} ({uuid})", device.name);
            } else {
                let _ = writeln!(out, "Device: {}", device.name);
            }
            render_status_fields(&mut out, "Summary", &device.summary);
            render_status_fields(&mut out, "Cycle", &device.cycle);
            render_status_fields(&mut out, "Production", &device.production);
            render_status_fields(&mut out, "Overrides", &device.overrides);
            render_status_fields(&mut out, "Spindle", &device.spindle);

            if !device.alarms.is_empty() {
                let _ = writeln!(out, "  Alarms");
                for alarm in &device.alarms {
                    let _ = writeln!(
                        out,
                        "    {}  Alarm {}  {}",
                        alarm.timestamp, alarm.alarm_number, alarm.text
                    );
                }
            }
        }

        out
    }
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct DeviceStatus {
    pub name: String,
    pub uuid: Option<String>,
    pub summary: Vec<StatusField>,
    pub cycle: Vec<StatusField>,
    pub production: Vec<StatusField>,
    pub overrides: Vec<StatusField>,
    pub spindle: Vec<StatusField>,
    pub alarms: Vec<AlarmStatus>,
}

#[derive(Debug, JsonSchema, Serialize, Clone)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct StatusField {
    pub label: String,
    pub data_item_id: String,
    pub value: String,
    pub timestamp: Timestamp,
    pub sequence: Sequence,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct AlarmStatus {
    pub alarm_number: u32,
    pub timestamp: Timestamp,
    pub text: String,
}

#[derive(Debug, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct EventLogReport {
    pub creation_time: Timestamp,
    pub sender: String,
    #[cfg_attr(feature = "ts-rs-export", ts(type = "number"))]
    pub instance_id: u64,
    pub version: String,
    #[cfg_attr(feature = "ts-rs-export", ts(type = "number"))]
    pub buffer_size: u64,
    pub first_sequence: Sequence,
    pub last_sequence: Sequence,
    pub next_sequence: Sequence,
    pub devices: Vec<DeviceEventLog>,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct DeviceEventLog {
    pub name: String,
    pub uuid: Option<String>,
    pub observed_at: Option<Timestamp>,
    pub sequence: Option<Sequence>,
    pub events: Vec<EventLogEntry>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct EventLogEntry {
    pub index: u32,
    pub event_id: Option<u32>,
    pub timestamp: Timestamp,
    pub message: String,
}

#[derive(Debug, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct ToolInventoryReport {
    pub creation_time: Timestamp,
    pub sender: String,
    #[cfg_attr(feature = "ts-rs-export", ts(type = "number"))]
    pub instance_id: u64,
    pub version: String,
    #[cfg_attr(feature = "ts-rs-export", ts(type = "number"))]
    pub buffer_size: u64,
    pub first_sequence: Sequence,
    pub last_sequence: Sequence,
    pub next_sequence: Sequence,
    pub devices: Vec<DeviceToolInventory>,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct DeviceToolInventory {
    pub name: String,
    pub uuid: Option<String>,
    pub table_kind: ToolTableKind,
    pub station_count: Option<u32>,
    pub raw_slot_count: u32,
    pub occupied_station_count: u32,
    pub active_tool_count: u32,
    pub unassigned_tool_count: u32,
    pub tools: Vec<ToolEntry>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub enum ToolTableKind {
    Mill,
    Lathe,
    Unknown,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct ToolEntry {
    pub tool_id: String,
    pub pocket: Option<i32>,
    pub state: ToolState,
    pub tool_type: Option<String>,
    pub details: Vec<ToolDetailField>,
    pub timestamp: Timestamp,
    pub sequence: Sequence,
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub struct ToolDetailField {
    pub label: String,
    pub data_item_id: String,
    pub value: String,
    pub timestamp: Timestamp,
    pub sequence: Sequence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts-rs-export", derive(ts_rs::TS))]
pub enum ToolState {
    InPocket,
    Active,
    Unassigned,
    Unknown,
}

pub fn status_report(streams: &MtConnectStreams, units: Option<&UnitsMap>) -> StatusReport {
    let devices = streams
        .streams
        .device_streams
        .iter()
        .map(|device| device_status(device, units))
        .collect();
    StatusReport {
        creation_time: streams.header.creation_time.clone(),
        sender: streams.header.sender.clone(),
        instance_id: streams.header.instance_id,
        version: streams.header.version.clone(),
        buffer_size: streams.header.buffer_size,
        first_sequence: streams.header.first_sequence,
        last_sequence: streams.header.last_sequence,
        next_sequence: streams.header.next_sequence,
        devices,
    }
}

pub fn tool_inventory_report(streams: &MtConnectStreams, units: Option<&UnitsMap>) -> ToolInventoryReport {
    let devices = streams
        .streams
        .device_streams
        .iter()
        .map(|device| device_tool_inventory(device, units))
        .collect();
    ToolInventoryReport {
        creation_time: streams.header.creation_time.clone(),
        sender: streams.header.sender.clone(),
        instance_id: streams.header.instance_id,
        version: streams.header.version.clone(),
        buffer_size: streams.header.buffer_size,
        first_sequence: streams.header.first_sequence,
        last_sequence: streams.header.last_sequence,
        next_sequence: streams.header.next_sequence,
        devices,
    }
}

pub fn event_log_report(streams: &MtConnectStreams) -> EventLogReport {
    let devices = streams.streams.device_streams.iter().map(device_event_log).collect();
    EventLogReport {
        creation_time: streams.header.creation_time.clone(),
        sender: streams.header.sender.clone(),
        instance_id: streams.header.instance_id,
        version: streams.header.version.clone(),
        buffer_size: streams.header.buffer_size,
        first_sequence: streams.header.first_sequence,
        last_sequence: streams.header.last_sequence,
        next_sequence: streams.header.next_sequence,
        devices,
    }
}

pub(crate) fn device_event_log(device: &DeviceStream) -> DeviceEventLog {
    let Some(event_log_message) = message_by_id(device, "elog") else {
        return DeviceEventLog {
            name: device.name.clone(),
            uuid: device.uuid.clone(),
            observed_at: None,
            sequence: None,
            events: Vec::new(),
            notes: vec!["No MTConnect event log data item was reported for this device.".to_string()],
        };
    };
    let event_log = &event_log_message.meta;

    let mut notes = Vec::new();
    let mut events = nested_event_log_entries(event_log_message);
    if events.is_empty() {
        let raw = stream_value_text(Some(event_log));
        let lines = event_log_lines(raw.as_deref());
        events = fallback_event_log_entries(lines, event_log.timestamp.clone());
        if !events.is_empty() {
            notes.push(
                "MTConnect event log rows did not include per-entry timestamps; using the snapshot timestamp for each row."
                    .to_string(),
            );
        }
    }

    if events.is_empty() {
        notes.push("The machine reported an empty event log.".to_string());
    }

    DeviceEventLog {
        name: device.name.clone(),
        uuid: device.uuid.clone(),
        observed_at: Some(event_log.timestamp.clone()),
        sequence: Some(event_log.sequence),
        events,
        notes,
    }
}

pub(crate) fn device_tool_inventory(device: &DeviceStream, units: Option<&UnitsMap>) -> DeviceToolInventory {
    let Some(definition) = ToolTableDefinition::from_device(device) else {
        return DeviceToolInventory {
            name: device.name.clone(),
            uuid: device.uuid.clone(),
            table_kind: ToolTableKind::Unknown,
            station_count: station_count(device),
            raw_slot_count: 0,
            occupied_station_count: 0,
            active_tool_count: 0,
            unassigned_tool_count: 0,
            tools: Vec::new(),
            notes: vec!["No MTConnect tool table data items were reported for this device.".to_string()],
        };
    };

    let tool_ids = csv_values(stream_value_text(stream_value_by_id(device, definition.tool_id)));
    let pocket_values = csv_values(stream_value_text(stream_value_by_id(device, definition.pocket)));
    let tool_types = csv_values(stream_value_text(stream_value_by_id(device, definition.tool_type)));
    let raw_slot_count = tool_ids.len().max(pocket_values.len()).max(tool_types.len()) as u32;
    let station_count = station_count(device);
    let pocket_stream = stream_value_by_id(device, definition.pocket)
        .or_else(|| stream_value_by_id(device, definition.tool_id))
        .or_else(|| stream_value_by_id(device, definition.tool_type));

    let mut notes = Vec::new();
    if raw_slot_count == 0 {
        notes.push("The machine reported tool table data item names, but no tool table values.".to_string());
    }

    let pocket_numbers: Vec<Option<i32>> = pocket_values.iter().map(|value| parse_i32(value)).collect();
    let sanitized_types: Vec<Option<String>> = tool_types.iter().map(|value| sanitize_tool_type(value)).collect();
    if definition.kind == ToolTableKind::Lathe
        && raw_slot_count > 0
        && pocket_numbers.iter().all(|pocket| matches!(pocket, Some(0)))
        && sanitized_types.iter().all(Option::is_none)
    {
        notes.push(
            "The lathe reports a station count, but its pocket and tool type arrays are all zero; loaded turret tools are not distinguishable from this MTConnect feed.".to_string(),
        );
        return DeviceToolInventory {
            name: device.name.clone(),
            uuid: device.uuid.clone(),
            table_kind: definition.kind,
            station_count,
            raw_slot_count,
            occupied_station_count: 0,
            active_tool_count: 0,
            unassigned_tool_count: 0,
            tools: Vec::new(),
            notes,
        };
    }

    let mut entries = Vec::new();
    let mut unassigned_tool_count = 0u32;
    for index in 0..raw_slot_count as usize {
        let tool_id = tool_ids.get(index).map(String::as_str).unwrap_or_default().trim();
        if tool_id.is_empty() {
            continue;
        }

        let pocket = pocket_numbers.get(index).copied().flatten();
        let state = tool_state(pocket);
        let tool_type = sanitized_types.get(index).cloned().flatten();

        if state == ToolState::Unassigned {
            unassigned_tool_count += 1;
            continue;
        }

        let Some(timestamped) = pocket_stream else {
            notes.push("Tool table values did not include MTConnect timestamps.".to_string());
            break;
        };

        entries.push(ToolEntry {
            tool_id: tool_id.to_string(),
            pocket,
            state,
            tool_type,
            details: tool_detail_fields(device, definition.details, index, units),
            timestamp: timestamped.timestamp.clone(),
            sequence: timestamped.sequence,
        });
    }

    entries.sort_by(|left, right| tool_sort_key(left).cmp(&tool_sort_key(right)));
    let occupied_station_count = entries
        .iter()
        .filter(|entry| entry.state == ToolState::InPocket)
        .count() as u32;
    let active_tool_count = entries.iter().filter(|entry| entry.state == ToolState::Active).count() as u32;

    DeviceToolInventory {
        name: device.name.clone(),
        uuid: device.uuid.clone(),
        table_kind: definition.kind,
        station_count,
        raw_slot_count,
        occupied_station_count,
        active_tool_count,
        unassigned_tool_count,
        tools: entries,
        notes,
    }
}

#[derive(Clone, Copy)]
struct ToolTableDefinition {
    kind: ToolTableKind,
    tool_id: &'static str,
    pocket: &'static str,
    tool_type: &'static str,
    details: &'static [ToolDetailDefinition],
}

impl ToolTableDefinition {
    fn from_device(device: &DeviceStream) -> Option<Self> {
        if has_stream_value(device, "toolidlathe")
            || has_stream_value(device, "pocketlathe")
            || has_stream_value(device, "tooltypelathe")
        {
            return Some(Self {
                kind: ToolTableKind::Lathe,
                tool_id: "toolidlathe",
                pocket: "pocketlathe",
                tool_type: "tooltypelathe",
                details: LATHE_TOOL_DETAIL_DEFINITIONS,
            });
        }
        if has_stream_value(device, "toolid")
            || has_stream_value(device, "pocket")
            || has_stream_value(device, "tooltype")
        {
            return Some(Self {
                kind: ToolTableKind::Mill,
                tool_id: "toolid",
                pocket: "pocket",
                tool_type: "tooltype",
                details: MILL_TOOL_DETAIL_DEFINITIONS,
            });
        }
        None
    }
}

#[derive(Clone, Copy)]
struct ToolDetailDefinition {
    data_item_id: &'static str,
    label: &'static str,
}

const MILL_TOOL_DETAIL_DEFINITIONS: &[ToolDetailDefinition] = &[
    ToolDetailDefinition {
        data_item_id: "toolid",
        label: "Tool asset ID",
    },
    ToolDetailDefinition {
        data_item_id: "pocket",
        label: "Pocket",
    },
    ToolDetailDefinition {
        data_item_id: "tooltype",
        label: "Tool type",
    },
    ToolDetailDefinition {
        data_item_id: "toolmaterial",
        label: "Tool material",
    },
    ToolDetailDefinition {
        data_item_id: "lengthgeo",
        label: "Length geometry",
    },
    ToolDetailDefinition {
        data_item_id: "lengthwear",
        label: "Length wear",
    },
    ToolDetailDefinition {
        data_item_id: "diamgeo",
        label: "Diameter geometry",
    },
    ToolDetailDefinition {
        data_item_id: "diamwear",
        label: "Diameter wear",
    },
    ToolDetailDefinition {
        data_item_id: "actualdiam",
        label: "Actual diameter",
    },
    ToolDetailDefinition {
        data_item_id: "approxlength",
        label: "Approximate length",
    },
    ToolDetailDefinition {
        data_item_id: "approxdiam",
        label: "Approximate diameter",
    },
    ToolDetailDefinition {
        data_item_id: "toolclearance",
        label: "Tool clearance",
    },
];

const LATHE_TOOL_DETAIL_DEFINITIONS: &[ToolDetailDefinition] = &[
    ToolDetailDefinition {
        data_item_id: "toolidlathe",
        label: "Tool asset ID",
    },
    ToolDetailDefinition {
        data_item_id: "pocketlathe",
        label: "Pocket",
    },
    ToolDetailDefinition {
        data_item_id: "tooltypelathe",
        label: "Tool type",
    },
    ToolDetailDefinition {
        data_item_id: "toolmateriallathe",
        label: "Tool material",
    },
    ToolDetailDefinition {
        data_item_id: "xwear",
        label: "X geometry wear",
    },
    ToolDetailDefinition {
        data_item_id: "ywear",
        label: "Y geometry wear",
    },
    ToolDetailDefinition {
        data_item_id: "zwear",
        label: "Z geometry wear",
    },
    ToolDetailDefinition {
        data_item_id: "diamgeolathe",
        label: "Diameter geometry",
    },
    ToolDetailDefinition {
        data_item_id: "diamwearlathe",
        label: "Diameter wear",
    },
];

fn station_count(device: &DeviceStream) -> Option<u32> {
    stream_value_by_id(device, "pockets").and_then(stream_value_u32)
}

fn has_stream_value(device: &DeviceStream, data_item_id: &str) -> bool {
    stream_value_by_id(device, data_item_id).is_some()
}

pub(crate) fn message_by_id<'a>(device: &'a DeviceStream, data_item_id: &str) -> Option<&'a Message> {
    for component in &device.component_streams {
        if let Some(events) = &component.events {
            for item in &events.items {
                if let StreamData::Message(message) = item
                    && message.meta.data_item_id.0 == data_item_id
                {
                    return Some(message);
                }
            }
        }
    }
    None
}

fn stream_value_by_id<'a>(device: &'a DeviceStream, data_item_id: &str) -> Option<&'a StreamValue> {
    for component in &device.component_streams {
        if let Some(events) = &component.events {
            for item in &events.items {
                if let StreamData::Message(message) = item
                    && message.meta.data_item_id.0 == data_item_id
                {
                    return Some(&message.meta);
                }
            }
        }
        if let Some(samples) = &component.samples {
            for item in &samples.items {
                if let Some((_, value, _)) = stream_data_parts(item)
                    && value.data_item_id.0 == data_item_id
                {
                    return Some(value);
                }
            }
        }
    }
    None
}

fn stream_value_text(value: Option<&StreamValue>) -> Option<String> {
    let value = value?.value.as_ref()?;
    match value {
        DataValue::Bool(value) => Some(value.to_string()),
        DataValue::Number(value) => Some(trimmed_number(*value)),
        DataValue::Text(value) => Some(value.clone()),
    }
}

fn stream_value_u32(value: &StreamValue) -> Option<u32> {
    match value.value.as_ref()? {
        DataValue::Number(value) if *value >= 0.0 && value.fract() == 0.0 => Some(*value as u32),
        DataValue::Text(value) => value.trim().parse().ok(),
        _ => None,
    }
}

fn csv_values(raw: Option<String>) -> Vec<String> {
    raw.map(|value| value.split(',').map(|part| part.trim().to_string()).collect::<Vec<_>>())
        .unwrap_or_default()
}

fn tool_detail_fields(
    device: &DeviceStream,
    definitions: &[ToolDetailDefinition],
    slot_index: usize,
    units: Option<&UnitsMap>,
) -> Vec<ToolDetailField> {
    definitions
        .iter()
        .filter_map(|definition| {
            let value = stream_value_by_id(device, definition.data_item_id)?;
            let raw_value = csv_values(stream_value_text(Some(value)));
            let raw_value = raw_value.get(slot_index)?.trim();
            if raw_value.is_empty() {
                return None;
            }

            Some(ToolDetailField {
                label: definition.label.to_string(),
                data_item_id: definition.data_item_id.to_string(),
                value: render_tool_detail_value(raw_value, value, units),
                timestamp: value.timestamp.clone(),
                sequence: value.sequence,
            })
        })
        .collect()
}

fn render_tool_detail_value(raw_value: &str, stream_value: &StreamValue, units: Option<&UnitsMap>) -> String {
    if let Ok(number) = raw_value.parse::<f64>() {
        let mut rendered = format_number(number);
        if let Some(unit) = lookup_unit(units, &stream_value.data_item_id) {
            let label = unit_label(unit);
            if !label.is_empty() {
                rendered = format!("{rendered} {label}");
            }
        }
        return rendered;
    }

    raw_value.to_string()
}

fn event_log_lines(raw: Option<&str>) -> Vec<String> {
    raw.map(|value| {
        value
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .filter(|line| !line.eq_ignore_ascii_case("EVENT LOG IS EMPTY"))
            .map(ToString::to_string)
            .collect()
    })
    .unwrap_or_default()
}

fn nested_event_log_entries(message: &Message) -> Vec<EventLogEntry> {
    message
        .haas
        .as_ref()
        .and_then(|haas| haas.event_log_entries.as_ref())
        .map(|entries| {
            entries
                .entries
                .iter()
                .filter_map(|entry| {
                    let text = entry.text.as_deref()?.trim();
                    if text.is_empty() {
                        return None;
                    }
                    Some((entry.id, entry.timestamp.clone(), text.to_string()))
                })
                .enumerate()
                .map(|(index, (event_id, timestamp, message))| EventLogEntry {
                    index: (index + 1) as u32,
                    event_id,
                    timestamp,
                    message,
                })
                .collect()
        })
        .unwrap_or_default()
}

fn fallback_event_log_entries(lines: Vec<String>, timestamp: Timestamp) -> Vec<EventLogEntry> {
    lines
        .into_iter()
        .enumerate()
        .map(|(index, message)| EventLogEntry {
            index: (index + 1) as u32,
            event_id: None,
            timestamp: timestamp.clone(),
            message,
        })
        .collect()
}

fn parse_i32(value: &str) -> Option<i32> {
    value.trim().parse().ok()
}

fn sanitize_tool_type(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() || value == "0" || value == "NO_TOOL_TYPE" {
        None
    } else {
        Some(value.to_string())
    }
}

fn tool_state(pocket: Option<i32>) -> ToolState {
    match pocket {
        Some(-101) => ToolState::Unassigned,
        Some(0) => ToolState::Active,
        Some(value) if value > 0 => ToolState::InPocket,
        Some(_) => ToolState::Unknown,
        None => ToolState::Unknown,
    }
}

fn tool_sort_key(entry: &ToolEntry) -> (i32, u32, &str) {
    let pocket = entry.pocket.unwrap_or(i32::MAX);
    let tool_number = entry.tool_id.parse().unwrap_or(u32::MAX);
    (pocket, tool_number, entry.tool_id.as_str())
}

fn trimmed_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}

fn render_status_fields(out: &mut String, title: &str, fields: &[StatusField]) {
    if fields.is_empty() {
        return;
    }
    let _ = writeln!(out, "  {title}");
    let max_label = fields.iter().map(|field| field.label.len()).max().unwrap_or(0);
    for field in fields {
        let _ = writeln!(
            out,
            "    {label:width$} {value}",
            label = field.label,
            value = field.value,
            width = max_label
        );
    }
}

pub(crate) fn device_status(device: &DeviceStream, units: Option<&UnitsMap>) -> DeviceStatus {
    let mut status = DeviceStatus {
        name: device.name.clone(),
        uuid: device.uuid.clone(),
        summary: Vec::new(),
        cycle: Vec::new(),
        production: Vec::new(),
        overrides: Vec::new(),
        spindle: Vec::new(),
        alarms: Vec::new(),
    };

    for component in &device.component_streams {
        if let Some(samples) = &component.samples {
            for item in &samples.items {
                if let Some((bucket, field)) = status_field_from_stream_data(item, units) {
                    status.push(bucket, field);
                }
            }
        }

        if let Some(events) = &component.events {
            for item in &events.items {
                if let Some((bucket, field)) = status_field_from_stream_data(item, units) {
                    status.push(bucket, field);
                }
                if let StreamData::Message(message) = item {
                    status.alarms.extend(alarm_statuses(message));
                }
            }
        }
    }

    status
}

impl DeviceStatus {
    fn push(&mut self, bucket: StatusBucket, field: StatusField) {
        let fields = match bucket {
            StatusBucket::Summary => &mut self.summary,
            StatusBucket::Cycle => &mut self.cycle,
            StatusBucket::Production => &mut self.production,
            StatusBucket::Overrides => &mut self.overrides,
            StatusBucket::Spindle => &mut self.spindle,
        };
        if let Some(existing) = fields
            .iter_mut()
            .find(|existing| existing.data_item_id == field.data_item_id)
        {
            *existing = field;
        } else {
            fields.push(field);
        }
    }
}

fn status_field_from_stream_data(data: &StreamData, units: Option<&UnitsMap>) -> Option<(StatusBucket, StatusField)> {
    match data {
        StreamData::Message(message) => {
            status_field_from_stream_value("Message", &message.meta, ValueStyle::Raw, units)
        }
        _ => {
            let (label, value, style) = stream_data_parts(data)?;
            status_field_from_stream_value(label, value, style, units)
        }
    }
}

fn status_field_from_stream_value(
    base_label: &str,
    value: &StreamValue,
    style: ValueStyle,
    units: Option<&UnitsMap>,
) -> Option<(StatusBucket, StatusField)> {
    let id = value.data_item_id.0.as_str();
    let bucket = status_bucket(id, value.name.as_deref(), base_label)?;
    let label = status_label(id, value.name.as_deref(), base_label);
    let mut rendered = format_data_value(value.value.as_ref(), style);
    if id == "aalarms" && rendered == "Unavailable" {
        rendered = "None".to_string();
    } else {
        append_unit_label(&mut rendered, units, value);
    }
    Some((
        bucket,
        StatusField {
            label,
            data_item_id: id.to_string(),
            value: rendered,
            timestamp: value.timestamp.clone(),
            sequence: value.sequence,
        },
    ))
}

fn alarm_statuses(message: &Message) -> Vec<AlarmStatus> {
    message
        .haas
        .as_ref()
        .and_then(|haas| haas.alarms.as_ref())
        .map(|alarms| {
            alarms
                .alarms
                .iter()
                .map(|alarm| AlarmStatus {
                    alarm_number: alarm.alarm_number,
                    timestamp: alarm.timestamp.clone(),
                    text: alarm
                        .text
                        .as_deref()
                        .filter(|text| !text.trim().is_empty())
                        .unwrap_or("Unavailable")
                        .to_string(),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn status_bucket(id: &str, _name: Option<&str>, base_label: &str) -> Option<StatusBucket> {
    match id {
        "avail" | "mode" | "rstat" | "estop" | "ncprog" => Some(StatusBucket::Summary),
        "lcycle" | "tcycle" | "cyremtim" | "pcycle" => Some(StatusBucket::Cycle),
        "m30c1" | "m30c2" | "machineruntime" | "lpremain" => Some(StatusBucket::Production),
        "fdovrd" | "ssovrd" | "rovrd" => Some(StatusBucket::Overrides),
        "sspeed" => Some(StatusBucket::Spindle),
        "aalarms" => Some(StatusBucket::Summary),
        _ if base_label == "Active axes" => Some(StatusBucket::Summary),
        _ => None,
    }
}

fn status_label(id: &str, name: Option<&str>, base_label: &str) -> String {
    match id {
        "avail" => "Availability".to_string(),
        "mode" => "Mode".to_string(),
        "rstat" => "Execution".to_string(),
        "estop" => "Emergency stop".to_string(),
        "ncprog" => "Program".to_string(),
        "aalarms" => "Active alarms".to_string(),
        "lcycle" => "Last cycle".to_string(),
        "tcycle" => "This cycle".to_string(),
        "cyremtim" => "Cycle remaining".to_string(),
        "pcycle" => "Previous cycle".to_string(),
        "m30c1" => "M30 counter 1".to_string(),
        "m30c2" => "M30 counter 2".to_string(),
        "machineruntime" => "Machine runtime".to_string(),
        "lpremain" => "Loops remaining".to_string(),
        "fdovrd" => "Feedrate override".to_string(),
        "ssovrd" => "Spindle override".to_string(),
        "rovrd" => "Rapid override".to_string(),
        "sspeed" => "Spindle speed".to_string(),
        _ => name
            .filter(|value| !value.trim().is_empty())
            .map(title_case)
            .unwrap_or_else(|| base_label.to_string()),
    }
}

#[derive(Debug, Clone, Copy)]
enum StatusBucket {
    Summary,
    Cycle,
    Production,
    Overrides,
    Spindle,
}

#[derive(Debug, Serialize)]
struct DeviceRecord {
    document: &'static str,
    device_name: String,
    uuid: Option<String>,
    manufacturer: Option<String>,
    model: Option<String>,
    serial_number: Option<String>,
    software_version: Option<String>,
    machine_type: Option<String>,
}

#[derive(Debug, Serialize)]
struct ObservationRecord {
    document: &'static str,
    device_name: String,
    device_uuid: Option<String>,
    component: String,
    component_id: String,
    component_name: Option<String>,
    section: &'static str,
    kind: String,
    data_item_id: String,
    name: Option<String>,
    sub_type: Option<String>,
    timestamp: String,
    sequence: u64,
    value: String,
    unit: Option<&'static str>,
    alarm_number: Option<u32>,
}

#[derive(Debug, Serialize)]
struct ErrorRecord {
    document: &'static str,
    error_code: Option<String>,
    text: Option<String>,
}

fn push_json_line<T: Serialize>(out: &mut String, value: &T) -> Result<(), serde_json::Error> {
    out.push_str(&serde_json::to_string(value)?);
    out.push('\n');
    Ok(())
}

fn device_records(devices: &MtConnectDevices) -> Vec<DeviceRecord> {
    devices
        .devices
        .devices
        .iter()
        .map(|device| {
            let description = device.description.as_ref();
            DeviceRecord {
                document: "devices",
                device_name: device.name.clone(),
                uuid: device.uuid.clone(),
                manufacturer: description.and_then(|description| description.manufacturer.clone()),
                model: description.and_then(|description| description.model.clone()),
                serial_number: description.and_then(|description| description.serial_number.clone()),
                software_version: description.and_then(|description| description.software_version.clone()),
                machine_type: description.and_then(|description| description.machine_type.clone()),
            }
        })
        .collect()
}

fn observation_records(streams: &MtConnectStreams, units: Option<&UnitsMap>) -> Vec<ObservationRecord> {
    let mut records = Vec::new();
    for device in &streams.streams.device_streams {
        for component in &device.component_streams {
            let context = RecordContext {
                device,
                component,
                units,
            };
            if let Some(samples) = &component.samples {
                for item in &samples.items {
                    records.extend(stream_data_records(&context, "sample", item));
                }
            }
            if let Some(events) = &component.events {
                for item in &events.items {
                    records.extend(stream_data_records(&context, "event", item));
                }
            }
            if let Some(condition) = &component.condition {
                for item in &condition.items {
                    records.push(condition_record(device, component, item));
                }
            }
        }
    }
    records
}

struct RecordContext<'a> {
    device: &'a DeviceStream,
    component: &'a ComponentStream,
    units: Option<&'a UnitsMap>,
}

fn stream_data_records(
    context: &RecordContext<'_>,
    section: &'static str,
    data: &StreamData,
) -> Vec<ObservationRecord> {
    match data {
        StreamData::Message(message) => {
            let mut records = vec![stream_value_record(
                context,
                section,
                "Message",
                &message.meta,
                ValueStyle::Raw,
                None,
            )];
            for alarm in alarm_statuses(message) {
                records.push(ObservationRecord {
                    document: "streams",
                    device_name: context.device.name.clone(),
                    device_uuid: context.device.uuid.clone(),
                    component: context.component.component.clone(),
                    component_id: context.component.component_id.clone(),
                    component_name: context.component.name.clone(),
                    section,
                    kind: "Alarm".to_string(),
                    data_item_id: message.meta.data_item_id.0.clone(),
                    name: message.meta.name.clone(),
                    sub_type: None,
                    timestamp: alarm.timestamp.0,
                    sequence: message.meta.sequence.0,
                    value: alarm.text,
                    unit: None,
                    alarm_number: Some(alarm.alarm_number),
                });
            }
            records
        }
        _ => {
            let Some((kind, value, style)) = stream_data_parts(data) else {
                return Vec::new();
            };
            vec![stream_value_record(context, section, kind, value, style, None)]
        }
    }
}

fn stream_value_record(
    context: &RecordContext<'_>,
    section: &'static str,
    kind: &str,
    value: &StreamValue,
    style: ValueStyle,
    alarm_number: Option<u32>,
) -> ObservationRecord {
    let unit = lookup_unit(context.units, &value.data_item_id).and_then(|unit| {
        let label = unit_label(unit);
        if label.is_empty() { None } else { Some(label) }
    });
    ObservationRecord {
        document: "streams",
        device_name: context.device.name.clone(),
        device_uuid: context.device.uuid.clone(),
        component: context.component.component.clone(),
        component_id: context.component.component_id.clone(),
        component_name: context.component.name.clone(),
        section,
        kind: kind.to_string(),
        data_item_id: value.data_item_id.0.clone(),
        name: value.name.clone(),
        sub_type: value.sub_type.map(|sub_type| sub_type.to_string()),
        timestamp: value.timestamp.0.clone(),
        sequence: value.sequence.0,
        value: format_data_value(value.value.as_ref(), style),
        unit,
        alarm_number,
    }
}

fn condition_record(
    device: &DeviceStream,
    component: &ComponentStream,
    condition: &ConditionValue,
) -> ObservationRecord {
    let (kind, data) = match condition {
        ConditionValue::Fault(data) => ("Fault", data),
        ConditionValue::Warning(data) => ("Warning", data),
        ConditionValue::Normal(data) => ("Normal", data),
    };
    ObservationRecord {
        document: "streams",
        device_name: device.name.clone(),
        device_uuid: device.uuid.clone(),
        component: component.component.clone(),
        component_id: component.component_id.clone(),
        component_name: component.name.clone(),
        section: "condition",
        kind: kind.to_string(),
        data_item_id: data.data_item_id.0.clone(),
        name: data.name.clone(),
        sub_type: None,
        timestamp: data.timestamp.0.clone(),
        sequence: data.sequence.0,
        value: format_data_value(data.value.as_ref(), ValueStyle::Raw),
        unit: None,
        alarm_number: None,
    }
}

fn error_records(errors: &MtConnectErrorDocument) -> Vec<ErrorRecord> {
    errors
        .all_errors()
        .into_iter()
        .map(|error| ErrorRecord {
            document: "errors",
            error_code: error.error_code.clone(),
            text: error.text.clone(),
        })
        .collect()
}

fn render_devices_human(devices: &MtConnectDevices) -> String {
    let mut out = String::new();
    let header = &devices.header;
    let _ = writeln!(out, "MTConnect Devices");
    let _ = writeln!(
        out,
        "Created: {}  Sender: {}  Version: {}  Instance: {}",
        header.creation_time, header.sender, header.version, header.instance_id
    );
    let _ = writeln!(out, "Devices: {}", devices.devices.devices.len());

    for device in &devices.devices.devices {
        let _ = writeln!(out);
        if let Some(uuid) = &device.uuid {
            let _ = writeln!(out, "Device: {} ({uuid})", device.name);
        } else {
            let _ = writeln!(out, "Device: {}", device.name);
        }

        if let Some(description) = &device.description {
            if let Some(manufacturer) = &description.manufacturer {
                let _ = writeln!(out, "  Manufacturer: {manufacturer}");
            }
            if let Some(model) = &description.model {
                let _ = writeln!(out, "  Model: {model}");
            }
            if let Some(serial) = &description.serial_number {
                let _ = writeln!(out, "  Serial: {serial}");
            }
            if let Some(version) = &description.software_version {
                let _ = writeln!(out, "  Software: {version}");
            }
            if let Some(machine_type) = &description.machine_type {
                let _ = writeln!(out, "  Type: {machine_type}");
            }
        }
    }

    out
}

fn render_errors_human(errors: &MtConnectErrorDocument) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "MTConnect Errors");
    if let Some(created) = &errors.header.creation_time {
        let _ = writeln!(out, "Created: {created}");
    }

    for error in errors.all_errors() {
        let code = error.error_code.as_deref().unwrap_or("UNKNOWN");
        let text = error
            .text
            .as_deref()
            .filter(|text| !text.trim().is_empty())
            .unwrap_or("No error detail");
        let _ = writeln!(out, "- {code}: {text}");
    }

    out
}

fn render_streams_human(streams: &MtConnectStreams, units: Option<&UnitsMap>) -> String {
    let mut out = String::new();
    let header = &streams.header;
    let _ = writeln!(out, "MTConnect Streams");
    let _ = writeln!(
        out,
        "Created: {}  Instance: {}  Seq: {}-{} next {}",
        header.creation_time, header.instance_id, header.first_sequence, header.last_sequence, header.next_sequence
    );

    for device in &streams.streams.device_streams {
        let _ = writeln!(out);
        if let Some(uuid) = &device.uuid {
            let _ = writeln!(out, "Device: {} ({uuid})", device.name);
        } else {
            let _ = writeln!(out, "Device: {}", device.name);
        }

        let status = build_status_line(device);
        if !status.is_empty() {
            let _ = writeln!(out, "Status: {}", status.join("  "));
        }

        for component in &device.component_streams {
            let _ = writeln!(out);
            if let Some(name) = &component.name {
                let _ = writeln!(out, "  Component: {} ({name})", component.component);
            } else {
                let _ = writeln!(out, "  Component: {}", component.component);
            }

            if let Some(samples) = &component.samples {
                let lines = sample_lines(samples, units);
                render_key_values(&mut out, "Samples", 4, &lines);
            }

            if let Some(events) = &component.events {
                let lines = event_lines(events, units);
                render_event_lines(&mut out, "Events", 4, &lines);
            }

            if let Some(condition) = &component.condition {
                let lines = condition_lines(condition);
                render_condition_lines(&mut out, "Conditions", 4, &lines);
            }
        }
    }

    out
}

fn build_status_line(device: &DeviceStream) -> Vec<String> {
    let mut availability = None;
    let mut execution = None;
    let mut controller_mode = None;
    let mut emergency_stop = None;
    let mut active_axes = None;

    for component in &device.component_streams {
        if let Some(samples) = &component.samples {
            for item in &samples.items {
                if active_axes.is_none() && status_kind(item) == StatusKind::ActiveAxes {
                    active_axes = stream_data_parts(item)
                        .map(|(_, value, _)| format_data_value(value.value.as_ref(), ValueStyle::Raw));
                }
            }
        }

        if let Some(events) = &component.events {
            for item in &events.items {
                if let Some((_label, value, style)) = stream_data_parts(item) {
                    match status_kind(item) {
                        StatusKind::Availability => {
                            if availability.is_none() {
                                availability = Some(format_data_value(value.value.as_ref(), style));
                            }
                        }
                        StatusKind::Execution => {
                            if execution.is_none() {
                                execution = Some(format_data_value(value.value.as_ref(), style));
                            }
                        }
                        StatusKind::ControllerMode => {
                            if controller_mode.is_none() {
                                controller_mode = Some(format_data_value(value.value.as_ref(), style));
                            }
                        }
                        StatusKind::EmergencyStop => {
                            if emergency_stop.is_none() {
                                emergency_stop = Some(format_data_value(value.value.as_ref(), style));
                            }
                        }
                        StatusKind::ActiveAxes => {
                            if active_axes.is_none() {
                                active_axes = Some(format_data_value(value.value.as_ref(), ValueStyle::Raw));
                            }
                        }
                        StatusKind::None => {}
                    }
                }
            }
        }
    }

    let mut status = Vec::new();
    if let Some(value) = availability {
        status.push(format!("Availability: {value}"));
    }
    if let Some(value) = execution {
        status.push(format!("Execution: {value}"));
    }
    if let Some(value) = controller_mode {
        status.push(format!("Mode: {value}"));
    }
    if let Some(value) = emergency_stop {
        status.push(format!("E-Stop: {value}"));
    }
    if let Some(value) = active_axes {
        status.push(format!("Axes: {value}"));
    }
    status
}

fn sample_lines(samples: &DataSection, units: Option<&UnitsMap>) -> Vec<KeyValueLine> {
    samples
        .items
        .iter()
        .filter_map(|item| stream_data_to_key_value(item, units))
        .collect()
}

fn event_lines(events: &DataSection, units: Option<&UnitsMap>) -> Vec<EventLine> {
    let mut lines = Vec::new();
    for item in &events.items {
        lines.extend(stream_data_to_event_lines(item, units));
    }
    lines
}

fn condition_lines(condition: &Condition) -> Vec<ConditionLine> {
    let mut lines = Vec::new();
    for item in &condition.items {
        match item {
            ConditionValue::Fault(data) => {
                lines.push(build_condition_line("Fault", data));
            }
            ConditionValue::Warning(data) => {
                lines.push(build_condition_line("Warning", data));
            }
            ConditionValue::Normal(data) => {
                lines.push(build_condition_line("Normal", data));
            }
        }
    }
    lines
}

fn build_condition_line(severity: &'static str, data: &ConditionData) -> ConditionLine {
    let mut detail = String::new();
    if let Some(condition_type) = data.condition_type {
        detail.push_str(&title_case(&condition_type.to_string()));
    }

    if let Some(name) = data.name.as_deref().filter(|value| !value.trim().is_empty()) {
        if !detail.is_empty() {
            detail.push(' ');
        }
        detail.push_str(name);
    } else if !data.data_item_id.0.is_empty() {
        if !detail.is_empty() {
            detail.push(' ');
        }
        detail.push_str(&data.data_item_id.0);
    }

    let value = format_data_value(data.value.as_ref(), ValueStyle::Raw);
    if detail.is_empty() {
        detail = value;
    } else {
        detail.push_str(": ");
        detail.push_str(&value);
    }

    ConditionLine {
        time: format_time(&data.timestamp),
        severity,
        detail,
    }
}

fn render_key_values(out: &mut String, title: &str, indent: usize, lines: &[KeyValueLine]) {
    if lines.is_empty() {
        return;
    }
    let indent = " ".repeat(indent);
    let _ = writeln!(out, "{indent}{title}");
    let max_label = lines.iter().map(|line| line.label.len()).max().unwrap_or(0);
    for line in lines {
        let _ = writeln!(
            out,
            "{indent}  {label:width$} {value}",
            label = line.label,
            value = line.value,
            width = max_label
        );
    }
}

fn render_event_lines(out: &mut String, title: &str, indent: usize, lines: &[EventLine]) {
    if lines.is_empty() {
        return;
    }
    let indent = " ".repeat(indent);
    let _ = writeln!(out, "{indent}{title}");
    let max_label = lines.iter().map(|line| line.label.len()).max().unwrap_or(0);
    for line in lines {
        let _ = writeln!(
            out,
            "{indent}  {time:>8}  {label:width$} {value}",
            time = line.time,
            label = line.label,
            value = line.value,
            width = max_label
        );
    }
}

fn render_condition_lines(out: &mut String, title: &str, indent: usize, lines: &[ConditionLine]) {
    if lines.is_empty() {
        return;
    }
    let indent = " ".repeat(indent);
    let _ = writeln!(out, "{indent}{title}");
    let max_severity = lines.iter().map(|line| line.severity.len()).max().unwrap_or(0);
    for line in lines {
        let _ = writeln!(
            out,
            "{indent}  {time:>8}  {severity:width$} {detail}",
            time = line.time,
            severity = line.severity,
            detail = line.detail,
            width = max_severity
        );
    }
}

fn stream_data_to_key_value(data: &StreamData, units: Option<&UnitsMap>) -> Option<KeyValueLine> {
    let (label, value, style) = stream_data_parts(data)?;
    let label = format_label(label, value.name.as_deref(), &value.data_item_id, value.sub_type);
    let mut rendered = format_data_value(value.value.as_ref(), style);
    append_unit_label(&mut rendered, units, value);
    Some(KeyValueLine { label, value: rendered })
}

fn stream_data_to_event_lines(data: &StreamData, units: Option<&UnitsMap>) -> Vec<EventLine> {
    match data {
        StreamData::Message(message) => {
            let mut lines = Vec::new();
            let label = format_label(
                "Message",
                message.meta.name.as_deref(),
                &message.meta.data_item_id,
                None,
            );
            let value = format_data_value(message.meta.value.as_ref(), ValueStyle::Raw);
            lines.push(EventLine {
                time: format_time(&message.meta.timestamp),
                label,
                value,
            });
            if let Some(alarms) = message.haas.as_ref().and_then(|haas| haas.alarms.as_ref()) {
                for alarm in &alarms.alarms {
                    let alarm_label = format!("Alarm {}", alarm.alarm_number);
                    let alarm_value = alarm
                        .text
                        .as_deref()
                        .filter(|text| !text.trim().is_empty())
                        .unwrap_or("Unavailable")
                        .to_string();
                    lines.push(EventLine {
                        time: format_time(&alarm.timestamp),
                        label: alarm_label,
                        value: alarm_value,
                    });
                }
            }
            lines
        }
        _ => {
            let Some((label, value, style)) = stream_data_parts(data) else {
                return Vec::new();
            };
            let label = format_label(label, value.name.as_deref(), &value.data_item_id, value.sub_type);
            let mut rendered = format_data_value(value.value.as_ref(), style);
            append_unit_label(&mut rendered, units, value);
            vec![EventLine {
                time: format_time(&value.timestamp),
                label,
                value: rendered,
            }]
        }
    }
}

fn lookup_unit(units: Option<&UnitsMap>, id: &DataItemId) -> Option<Unit> {
    units.and_then(|map| map.get(&id.0).copied())
}

fn append_unit_label(rendered: &mut String, units: Option<&UnitsMap>, value: &StreamValue) {
    if !matches!(value.value.as_ref(), Some(DataValue::Number(_))) {
        return;
    }
    let Some(unit) = lookup_unit(units, &value.data_item_id) else {
        return;
    };
    let unit_label = unit_label(unit);
    if !unit_label.is_empty() {
        *rendered = format!("{rendered} {unit_label}");
    }
}

fn unit_label(unit: Unit) -> &'static str {
    match unit {
        Unit::Degree => "deg",
        Unit::Millimeter => "mm",
        Unit::MillimeterPerMinute => "mm/min",
        Unit::MillimeterPerSecond => "mm/s",
        Unit::MillimeterPerSecondSquared => "mm/s^2",
        Unit::Kilowatt => "kW",
        Unit::Percent => "%",
        Unit::RevolutionPerMinute => "rpm",
        Unit::Second => "s",
        Unit::Other => "",
    }
}

fn format_label(base: &str, name: Option<&str>, id: &DataItemId, sub_type: Option<DataItemSubType>) -> String {
    let mut label = base.to_string();
    if let Some(name) = name.filter(|value| !value.trim().is_empty()) {
        label.push_str(" (");
        label.push_str(name);
        label.push(')');
    } else if !id.0.is_empty() {
        label.push_str(" (");
        label.push_str(&id.0);
        label.push(')');
    }
    if let Some(sub_type) = sub_type {
        label.push_str(" (");
        label.push_str(match sub_type {
            DataItemSubType::Actual => "actual",
            DataItemSubType::Override => "override",
        });
        label.push(')');
    }
    label
}

fn format_data_value(value: Option<&DataValue>, style: ValueStyle) -> String {
    let Some(value) = value else {
        return "Unavailable".to_string();
    };
    match value {
        DataValue::Bool(flag) => match style {
            ValueStyle::Raw => flag.to_string(),
            ValueStyle::TitleCase => {
                if *flag {
                    "True".to_string()
                } else {
                    "False".to_string()
                }
            }
        },
        DataValue::Number(number) => format_number(*number),
        DataValue::Text(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return "Unavailable".to_string();
            }
            if trimmed.eq_ignore_ascii_case("unavailable") {
                return "Unavailable".to_string();
            }
            match style {
                ValueStyle::Raw => trimmed.to_string(),
                ValueStyle::TitleCase => title_case(trimmed),
            }
        }
    }
}

fn format_number(number: f64) -> String {
    if number.is_nan() {
        return "NaN".to_string();
    }
    if number.is_infinite() {
        if number.is_sign_positive() {
            return "Infinity".to_string();
        }
        return "-Infinity".to_string();
    }
    let mut rendered = format!("{number:.3}");
    while rendered.contains('.') && rendered.ends_with('0') {
        rendered.pop();
    }
    if rendered.ends_with('.') {
        rendered.pop();
    }
    rendered
}

fn format_time(timestamp: &Timestamp) -> String {
    let raw = timestamp.0.as_str();
    let Some((_, time)) = raw.split_once('T') else {
        return raw.to_string();
    };
    let time = time.trim_end_matches('Z');
    let time = time.split('.').next().unwrap_or(time);
    time.to_string()
}

fn title_case(raw: &str) -> String {
    let mut rendered = String::new();
    for (idx, part) in raw.split(['_', '-', ' ']).filter(|part| !part.is_empty()).enumerate() {
        if idx > 0 {
            rendered.push(' ');
        }
        if part.len() <= 3 && part.chars().all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit()) {
            rendered.push_str(part);
            continue;
        }
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            rendered.push(first.to_ascii_uppercase());
            for ch in chars {
                rendered.push(ch.to_ascii_lowercase());
            }
        }
    }
    if rendered.is_empty() { raw.to_string() } else { rendered }
}

fn stream_data_parts(data: &StreamData) -> Option<(&'static str, &StreamValue, ValueStyle)> {
    match data {
        StreamData::AccumulatedTime(value) => Some(("Accumulated time", value, ValueStyle::Raw)),
        StreamData::ActiveAxes(value) => Some(("Active axes", value, ValueStyle::Raw)),
        StreamData::Availability(value) => Some(("Availability", value, ValueStyle::TitleCase)),
        StreamData::AxisCoupling(value) => Some(("Axis coupling", value, ValueStyle::TitleCase)),
        StreamData::AxisFeedrate(value) => Some(("Axis feedrate", value, ValueStyle::Raw)),
        StreamData::ControllerMode(value) => Some(("Controller mode", value, ValueStyle::TitleCase)),
        StreamData::EmergencyStop(value) => Some(("Emergency stop", value, ValueStyle::TitleCase)),
        StreamData::Execution(value) => Some(("Execution", value, ValueStyle::TitleCase)),
        StreamData::Load(value) => Some(("Load", value, ValueStyle::Raw)),
        StreamData::Material(value) => Some(("Material", value, ValueStyle::Raw)),
        StreamData::PathFeedrate(value) => Some(("Path feedrate", value, ValueStyle::Raw)),
        StreamData::PathFeedrateOverride(value) => Some(("Feedrate override", value, ValueStyle::Raw)),
        StreamData::PathPosition(value) => Some(("Path position", value, ValueStyle::Raw)),
        StreamData::Position(value) => Some(("Position", value, ValueStyle::Raw)),
        StreamData::Program(value) => Some(("Program", value, ValueStyle::Raw)),
        StreamData::SpindleSpeed(value) => Some(("Spindle speed", value, ValueStyle::Raw)),
        StreamData::WorkOffset(value) => Some(("Work offset", value, ValueStyle::Raw)),
        StreamData::Message(_) => None,
    }
}

fn status_kind(data: &StreamData) -> StatusKind {
    match data {
        StreamData::Availability(_) => StatusKind::Availability,
        StreamData::Execution(_) => StatusKind::Execution,
        StreamData::ControllerMode(_) => StatusKind::ControllerMode,
        StreamData::EmergencyStop(_) => StatusKind::EmergencyStop,
        StreamData::ActiveAxes(_) => StatusKind::ActiveAxes,
        _ => StatusKind::None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StatusKind {
    Availability,
    Execution,
    ControllerMode,
    EmergencyStop,
    ActiveAxes,
    None,
}

#[derive(Debug)]
struct KeyValueLine {
    label: String,
    value: String,
}

#[derive(Debug)]
struct EventLine {
    time: String,
    label: String,
    value: String,
}

#[derive(Debug)]
struct ConditionLine {
    time: String,
    severity: &'static str,
    detail: String,
}

#[derive(Debug, Clone, Copy)]
enum ValueStyle {
    Raw,
    TitleCase,
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    const DEVICES_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<MTConnectDevices>
  <Header creationTime="2026-01-30T21:02:28.115Z" sender="NGC" instanceId="1769797550" version="1.2.0.1.2" bufferSize="333" assetBufferSize="0" assetCount="0"/>
  <Devices>
    <Device id="dev1" name="SMINIMILL" uuid="000" sampleInterval="1000">
      <Description manufacturer="Haas" model="SMINIMILL"/>
      <DataItems>
        <DataItem id="avail" category="EVENT" type="AVAILABILITY" name="Availability"/>
        <DataItem id="axisfeed" category="SAMPLE" type="AXIS_FEEDRATE" name="AxisFeedrate" units="MILLIMETER/MINUTE"/>
        <DataItem id="pathfeed" category="SAMPLE" type="PATH_FEEDRATE" name="PathFeedrate" units="MILLIMETER/SECOND"/>
      </DataItems>
      <Components>
        <Controller id="cont1" name="MachineController">
          <DataItems>
            <DataItem id="rstat" category="EVENT" type="EXECUTION" name="RunStatus"/>
          </DataItems>
        </Controller>
        <Tooloffsetlathe id="toollathe" name="ToolOffsetLathe"/>
      </Components>
    </Device>
  </Devices>
</MTConnectDevices>
"#;

    const STREAMS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<MTConnectStreams>
  <Header creationTime="2026-01-30T21:02:32.256Z" sender="NGC" instanceId="1769797550" version="1.2.0.1.2" bufferSize="333" firstSequence="1" lastSequence="2" nextSequence="3"/>
<Streams>
    <DeviceStream name="SMINIMILL" uuid="000">
      <ComponentStream component="Controller" componentId="cont1" name="MachineController">
        <Samples>
          <AxisFeedrate dataItemId="axisfeed" timestamp="2026-01-30T18:29:55.870Z" sequence="0" name="AxisFeedrate">120.0</AxisFeedrate>
        </Samples>
        <Events>
          <Execution dataItemId="rstat" timestamp="2026-01-30T18:29:57.870Z" sequence="1" name="RunStatus">STOPPED</Execution>
          <Message dataItemId="elog" timestamp="2026-01-30T18:25:51.827Z" sequence="2" name="EventLog">EVENT LOG IS EMPTY</Message>
        </Events>
        <Condition>
          <Fault dataItemId="mcond" timestamp="2026-01-30T18:44:42.941Z" sequence="3" type="SYSTEM" name="MachineCondition"/>
        </Condition>
      </ComponentStream>
    </DeviceStream>
  </Streams>
</MTConnectStreams>
"#;

    const EVENT_LOG_STREAMS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<MTConnectStreams>
  <Header creationTime="2026-01-30T21:02:32.256Z" sender="NGC" instanceId="1769797550" version="1.2.0.1.2" bufferSize="333" firstSequence="1" lastSequence="42" nextSequence="43"/>
  <Streams>
    <DeviceStream name="VF-3SSYT" uuid="000">
      <ComponentStream component="Controller" componentId="cont1" name="MachineController">
        <Events>
          <Message dataItemId="elog" timestamp="2026-01-30T18:25:51.827Z" sequence="42" name="EventLog">
            <Haas>
              <EventLogEntries>
                <EventLogEntry id="1" timestamp="2026-01-30T18:20:01.000Z">Program Started</EventLogEntry>
                <EventLogEntry id="3" timestamp="2026-01-30T18:22:03.000Z">Feedhold</EventLogEntry>
                <EventLogEntry id="2" timestamp="2026-01-30T18:25:51.827Z">Program Stopped</EventLogEntry>
              </EventLogEntries>
            </Haas>
          </Message>
        </Events>
      </ComponentStream>
    </DeviceStream>
  </Streams>
</MTConnectStreams>
"#;

    const MILL_TOOL_STREAMS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<MTConnectStreams>
  <Header creationTime="2026-01-30T21:02:32.256Z" sender="NGC" instanceId="1769797550" version="1.2.0.1.2" bufferSize="333" firstSequence="1" lastSequence="2" nextSequence="3"/>
  <Streams>
    <DeviceStream name="VF-3SSYT" uuid="000">
      <ComponentStream component="Numberofstationstools" componentId="numberofstationstools" name="Numberofstationstools">
        <Events>
          <Message dataItemId="pockets" timestamp="2026-01-30T18:29:55.870Z" sequence="10" name="STATION">3</Message>
        </Events>
      </ComponentStream>
      <ComponentStream component="Lengthandwear" componentId="lengthandwearmill" name="LengthAndWearMill">
        <Events>
          <Message dataItemId="toolid" timestamp="2026-01-30T18:29:55.870Z" sequence="11" name="TOOL_ASSET_ID">1,2,3,4</Message>
          <Message dataItemId="pocket" timestamp="2026-01-30T18:29:55.870Z" sequence="12" name="Pocket">2,-101,0,1</Message>
          <Message dataItemId="tooltype" timestamp="2026-01-30T18:29:55.870Z" sequence="13" name="ToolType">PROBE,NO_TOOL_TYPE,DRILL,END_MILL</Message>
        </Events>
      </ComponentStream>
    </DeviceStream>
  </Streams>
</MTConnectStreams>
"#;

    const LATHE_ZERO_TOOL_STREAMS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<MTConnectStreams>
  <Header creationTime="2026-01-30T21:02:32.256Z" sender="NGC" instanceId="1769797550" version="1.2.0.1.2" bufferSize="333" firstSequence="1" lastSequence="2" nextSequence="3"/>
  <Streams>
    <DeviceStream name="DS-25Y" uuid="000">
      <ComponentStream component="Numberofstationstools" componentId="numberofstationstools" name="Numberofstationstools">
        <Events>
          <Message dataItemId="pockets" timestamp="2026-01-30T18:29:55.870Z" sequence="10" name="STATION">12</Message>
        </Events>
      </ComponentStream>
      <ComponentStream component="Lengthandwear" componentId="lengthandwearlathe" name="LengthAndWearLathe">
        <Events>
          <Message dataItemId="toolidlathe" timestamp="2026-01-30T18:29:55.870Z" sequence="11" name="TOOL_ASSET_ID">1,2,3</Message>
          <Message dataItemId="pocketlathe" timestamp="2026-01-30T18:29:55.870Z" sequence="12" name="Pocket">0,0,0</Message>
          <Message dataItemId="tooltypelathe" timestamp="2026-01-30T18:29:55.870Z" sequence="13" name="ToolType">0,0,0</Message>
        </Events>
      </ComponentStream>
    </DeviceStream>
  </Streams>
</MTConnectStreams>
"#;

    const ERROR_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<MTConnectError>
  <Header creationTime="2026-01-30T21:02:32.256Z" sender="NGC" instanceId="1769797550" version="1.2.0.1.2"/>
  <Errors>
    <Error errorCode="INVALID_XPATH">Bad path</Error>
  </Errors>
</MTConnectError>
"#;

    #[test]
    fn parses_devices_xml() {
        let devices = parse_devices(DEVICES_XML).expect("devices xml should parse");
        assert_eq!(devices.devices.devices.len(), 1);
        assert_eq!(devices.devices.devices[0].name, "SMINIMILL");
        assert_eq!(devices.devices.devices[0].data_item_count(), 4);
        let device_items = devices.devices.devices[0]
            .data_items
            .as_ref()
            .expect("device data items should exist");
        let axis_feed = device_items
            .items
            .iter()
            .find(|item| item.id.0 == "axisfeed")
            .expect("axisfeed item should exist");
        assert_eq!(axis_feed.units, Some(Unit::MillimeterPerMinute));
        let path_feed = device_items
            .items
            .iter()
            .find(|item| item.id.0 == "pathfeed")
            .expect("pathfeed item should exist");
        assert_eq!(path_feed.units, Some(Unit::MillimeterPerSecond));
    }

    #[test]
    fn parses_streams_xml() {
        let streams = parse_streams(STREAMS_XML).expect("streams xml should parse");
        assert_eq!(streams.streams.device_streams.len(), 1);
        let component = &streams.streams.device_streams[0].component_streams[0];
        let events = component.events.as_ref().expect("events should exist");
        assert!(matches!(events.items[0], StreamData::Execution(_)));
        match &events.items[1] {
            StreamData::Message(message) => {
                assert!(matches!(message.meta.value, Some(DataValue::Text(_))));
            }
            _ => panic!("expected message"),
        }
        let condition = component.condition.as_ref().expect("condition should exist");
        assert!(matches!(condition.items[0], ConditionValue::Fault(_)));
    }

    #[test]
    fn parses_error_xml() {
        let parsed = parse_any(ERROR_XML).expect("error xml should parse");
        let ParsedDocument::Errors(errors) = parsed else {
            panic!("expected error document");
        };
        let errors = errors.all_errors();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].error_code.as_deref(), Some("INVALID_XPATH"));
        assert_eq!(errors[0].text.as_deref(), Some("Bad path"));
    }

    #[test]
    fn rejects_empty_data_item_id() {
        #[derive(Deserialize)]
        struct Item {
            #[serde(rename = "@id")]
            id: DataItemId,
        }

        let result: Result<Item, _> = quick_xml::de::from_str(r#"<Item id=""/>"#);
        assert!(result.is_err());
    }

    #[test]
    fn rejects_empty_timestamp() {
        #[derive(Deserialize)]
        struct Header {
            #[serde(rename = "@creationTime")]
            creation_time: Timestamp,
        }

        let result: Result<Header, _> = quick_xml::de::from_str(r#"<Header creationTime=""/>"#);
        assert!(result.is_err());
    }

    #[test]
    fn renders_human_streams_with_units() {
        let devices = parse_devices(DEVICES_XML).expect("devices xml should parse");
        let units = collect_units(&devices);
        let streams = parse_streams(STREAMS_XML).expect("streams xml should parse");
        let doc = ParsedDocument::Streams(streams);
        let human = doc.human(Some(&units));
        assert!(human.contains("Axis feedrate"));
        assert!(human.contains("mm/min"));
        assert!(human.contains("Execution"));
        assert!(human.contains("Stopped"));
    }

    #[test]
    fn builds_status_report() {
        let devices = parse_devices(DEVICES_XML).expect("devices xml should parse");
        let units = collect_units(&devices);
        let streams = parse_streams(STREAMS_XML).expect("streams xml should parse");
        let report = status_report(&streams, Some(&units));
        assert_eq!(report.devices.len(), 1);
        assert_eq!(report.devices[0].name, "SMINIMILL");
        assert!(report.devices[0].summary.iter().any(|field| field.label == "Execution"));
        assert!(report.human().contains("Haas Status"));
    }

    #[test]
    fn builds_empty_event_log_report() {
        let streams = parse_streams(STREAMS_XML).expect("streams xml should parse");
        let report = event_log_report(&streams);
        let event_log = &report.devices[0];

        assert_eq!(event_log.name, "SMINIMILL");
        assert_eq!(
            event_log.observed_at.as_ref().map(|timestamp| timestamp.0.as_str()),
            Some("2026-01-30T18:25:51.827Z")
        );
        assert_eq!(event_log.sequence, Some(Sequence(2)));
        assert!(event_log.events.is_empty());
        assert!(
            event_log
                .notes
                .iter()
                .any(|note| note.contains("reported an empty event log"))
        );
    }

    #[test]
    fn builds_recent_event_log_report() {
        let streams = parse_streams(EVENT_LOG_STREAMS_XML).expect("event log streams xml should parse");
        let report = event_log_report(&streams);
        let event_log = &report.devices[0];

        assert_eq!(event_log.events.len(), 3);
        assert_eq!(event_log.events[0].index, 1);
        assert_eq!(event_log.events[0].event_id, Some(1));
        assert_eq!(event_log.events[0].message, "Program Started");
        assert_eq!(event_log.events[0].timestamp.0, "2026-01-30T18:20:01.000Z");
        assert_eq!(event_log.events[1].event_id, Some(3));
        assert_eq!(event_log.events[1].message, "Feedhold");
        assert_eq!(event_log.events[1].timestamp.0, "2026-01-30T18:22:03.000Z");
        assert_eq!(event_log.events[2].event_id, Some(2));
        assert_eq!(event_log.events[2].message, "Program Stopped");
        assert_eq!(event_log.events[2].timestamp.0, "2026-01-30T18:25:51.827Z");
        assert!(event_log.notes.is_empty());
    }

    #[test]
    fn builds_mill_tool_inventory() {
        let streams = parse_streams(MILL_TOOL_STREAMS_XML).expect("tool streams xml should parse");
        let report = tool_inventory_report(&streams, None);
        let inventory = &report.devices[0];

        assert_eq!(inventory.table_kind, ToolTableKind::Mill);
        assert_eq!(inventory.station_count, Some(3));
        assert_eq!(inventory.raw_slot_count, 4);
        assert_eq!(inventory.occupied_station_count, 2);
        assert_eq!(inventory.active_tool_count, 1);
        assert_eq!(inventory.unassigned_tool_count, 1);
        assert_eq!(inventory.tools.len(), 3);
        assert_eq!(inventory.tools[0].tool_id, "3");
        assert_eq!(inventory.tools[0].state, ToolState::Active);
        assert!(
            inventory.tools[0]
                .details
                .iter()
                .any(|field| field.data_item_id == "tooltype" && field.value == "DRILL")
        );
        assert_eq!(inventory.tools[1].tool_id, "4");
        assert_eq!(inventory.tools[1].pocket, Some(1));
        assert_eq!(inventory.tools[1].tool_type.as_deref(), Some("END_MILL"));
        assert!(
            inventory.tools[1]
                .details
                .iter()
                .any(|field| field.data_item_id == "pocket" && field.value == "1")
        );
        assert_eq!(inventory.tools[2].tool_id, "1");
        assert_eq!(inventory.tools[2].pocket, Some(2));
    }

    #[test]
    fn avoids_fake_lathe_inventory_when_tool_table_is_all_zeroes() {
        let streams = parse_streams(LATHE_ZERO_TOOL_STREAMS_XML).expect("lathe streams xml should parse");
        let report = tool_inventory_report(&streams, None);
        let inventory = &report.devices[0];

        assert_eq!(inventory.table_kind, ToolTableKind::Lathe);
        assert_eq!(inventory.station_count, Some(12));
        assert_eq!(inventory.raw_slot_count, 3);
        assert!(inventory.tools.is_empty());
        assert!(
            inventory
                .notes
                .iter()
                .any(|note| note.contains("loaded turret tools are not distinguishable"))
        );
    }

    #[test]
    fn renders_streams_as_ndjson() {
        let devices = parse_devices(DEVICES_XML).expect("devices xml should parse");
        let units = collect_units(&devices);
        let streams = parse_streams(STREAMS_XML).expect("streams xml should parse");
        let ndjson = ParsedDocument::Streams(streams)
            .ndjson(Some(&units))
            .expect("streams should render as ndjson");
        let lines: Vec<&str> = ndjson.lines().collect();
        assert!(lines.iter().any(|line| line.contains(r#""data_item_id":"rstat""#)));
        assert!(lines.iter().any(|line| line.contains(r#""unit":"mm/min""#)));
    }
}
