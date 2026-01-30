#![allow(dead_code)]

use parse_display::{Display, FromStr};
use serde::{Deserialize, Deserializer, Serialize};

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
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err("data item id cannot be empty".to_string());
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
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err("timestamp cannot be empty".to_string());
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
}

pub fn parse_devices(xml: &str) -> Result<MtConnectDevices, quick_xml::DeError> {
    quick_xml::de::from_str(xml)
}

pub fn parse_streams(xml: &str) -> Result<MtConnectStreams, quick_xml::DeError> {
    quick_xml::de::from_str(xml)
}

pub fn parse_any(xml: &str) -> Result<ParsedDocument, String> {
    match parse_streams(xml) {
        Ok(streams) => Ok(ParsedDocument::Streams(streams)),
        Err(streams_err) => match parse_devices(xml) {
            Ok(devices) => Ok(ParsedDocument::Devices(devices)),
            Err(devices_err) => Err(format!(
                "Failed to parse MTConnect streams: {streams_err}; devices parse error: {devices_err}"
            )),
        },
    }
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
}
