#[cfg(feature = "ts-rs-export")]
#[test]
fn ts_export() -> Result<(), Box<dyn std::error::Error>> {
    use ts_rs::TS;

    const OUT_DIR: &str = "app/src/api/generated";

    crate::machine::MachineDevice::export_all_to(OUT_DIR)?;
    crate::scan::CachedMachine::export_all_to(OUT_DIR)?;
    crate::scan::MachineCache::export_all_to(OUT_DIR)?;
    crate::mtconnect::AlarmStatus::export_all_to(OUT_DIR)?;
    crate::mtconnect::DeviceEventLog::export_all_to(OUT_DIR)?;
    crate::mtconnect::DeviceToolInventory::export_all_to(OUT_DIR)?;
    crate::mtconnect::DeviceStatus::export_all_to(OUT_DIR)?;
    crate::mtconnect::EventLogEntry::export_all_to(OUT_DIR)?;
    crate::mtconnect::EventLogReport::export_all_to(OUT_DIR)?;
    crate::mtconnect::StatusField::export_all_to(OUT_DIR)?;
    crate::mtconnect::StatusReport::export_all_to(OUT_DIR)?;
    crate::mtconnect::ToolDetailField::export_all_to(OUT_DIR)?;
    crate::mtconnect::ToolEntry::export_all_to(OUT_DIR)?;
    crate::mtconnect::ToolInventoryReport::export_all_to(OUT_DIR)?;
    crate::mtconnect::ToolState::export_all_to(OUT_DIR)?;
    crate::mtconnect::ToolTableKind::export_all_to(OUT_DIR)?;
    crate::models::DiscoveryScanResponse::export_all_to(OUT_DIR)?;
    crate::models::MachineDevicesResponse::export_all_to(OUT_DIR)?;
    crate::models::MachineEventsResponse::export_all_to(OUT_DIR)?;
    crate::models::MachineStatusResponse::export_all_to(OUT_DIR)?;
    crate::models::MachineToolsResponse::export_all_to(OUT_DIR)?;
    crate::models::MachinesResponse::export_all_to(OUT_DIR)?;
    crate::models::Pong::export_all_to(OUT_DIR)?;

    Ok(())
}
