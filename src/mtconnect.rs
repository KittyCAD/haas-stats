#![allow(dead_code)]

use std::{collections::HashMap, fmt::Write};

use parse_display::{Display, FromStr};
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
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Alarms {
    #[serde(rename = "Alarm")]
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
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
}

impl ParsedDocument {
    pub fn summary(&self) -> String {
        match self {
            ParsedDocument::Devices(devices) => devices.summary(),
            ParsedDocument::Streams(streams) => streams.summary(),
        }
    }

    pub fn human(&self, units: Option<&UnitsMap>) -> String {
        match self {
            ParsedDocument::Devices(devices) => render_devices_human(devices),
            ParsedDocument::Streams(streams) => render_streams_human(streams, units),
        }
    }
}

pub fn parse_devices(xml: &str) -> Result<MtConnectDevices, quick_xml::DeError> {
    quick_xml::de::from_str(xml)
}

pub fn parse_streams(xml: &str) -> Result<MtConnectStreams, quick_xml::DeError> {
    quick_xml::de::from_str(xml)
}

pub fn parse_any(xml: &str) -> Result<ParsedDocument, ParseAnyError> {
    match parse_streams(xml) {
        Ok(streams) => Ok(ParsedDocument::Streams(streams)),
        Err(streams_err) => match parse_devices(xml) {
            Ok(devices) => Ok(ParsedDocument::Devices(devices)),
            Err(devices_err) => Err(ParseAnyError {
                streams: streams_err,
                devices: devices_err,
            }),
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
#[error("failed to parse as MTConnect streams ({streams}) or MTConnect devices ({devices})")]
pub struct ParseAnyError {
    streams: quick_xml::DeError,
    devices: quick_xml::DeError,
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
                if let Some((_label, value, _)) = stream_data_parts(item) {
                    if status_kind(item) == StatusKind::ActiveAxes && active_axes.is_none() {
                        active_axes = Some(format_data_value(value.value.as_ref(), ValueStyle::Raw));
                    }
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
    if let Some(unit) = lookup_unit(units, &value.data_item_id) {
        if matches!(value.value.as_ref(), Some(DataValue::Number(_))) {
            let unit_label = unit_label(unit);
            if !unit_label.is_empty() {
                rendered = format!("{rendered} {unit_label}");
            }
        }
    }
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
            if let Some(unit) = lookup_unit(units, &value.data_item_id) {
                if matches!(value.value.as_ref(), Some(DataValue::Number(_))) {
                    let unit_label = unit_label(unit);
                    if !unit_label.is_empty() {
                        rendered = format!("{rendered} {unit_label}");
                    }
                }
            }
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
}
