"""Report coverage and version without disclosing production telemetry."""

from homeassistant.config_entries import ConfigEntryState
from homeassistant.core import HomeAssistant
from homeassistant.util.json import JsonObjectType

from ._app_kit.version import LOADED_VERSION
from .const import CONF_ADDON_SLUG
from .coordinator import HaasConfigEntry


async def async_get_config_entry_diagnostics(
    hass: HomeAssistant, entry: HaasConfigEntry
) -> JsonObjectType:
    """Report just enough to diagnose collection and pairing."""
    report: JsonObjectType = {
        "integration_version": LOADED_VERSION,
        "connection": "app" if entry.data.get(CONF_ADDON_SLUG) else "standalone",
        "loaded": entry.state is ConfigEntryState.LOADED,
    }
    if entry.state is ConfigEntryState.LOADED:
        coordinator = entry.runtime_data
        machines = coordinator.data.machines.values()
        report.update(
            collector_available=coordinator.last_update_success,
            collector_version=coordinator.data.version,
            event_feed_available=coordinator.last_update_success
            and coordinator.events_available,
            enrolled_machines=len(machines),
            reachable_machines=sum(machine.available for machine in machines)
            if coordinator.last_update_success
            else None,
        )
    return report
