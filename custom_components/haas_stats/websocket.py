"""Serve machine details through HA's authenticated WebSocket."""

import probatio as vol
from homeassistant.auth.permissions.const import POLICY_READ
from homeassistant.components import websocket_api
from homeassistant.config_entries import ConfigEntryState
from homeassistant.core import HomeAssistant, callback
from homeassistant.helpers import config_validation as cv
from homeassistant.helpers import entity_registry as er
from homeassistant.util.json import JsonObjectType

from .const import DOMAIN


@websocket_api.websocket_command(
    {
        vol.Required("type"): "haas_stats/machine_details",
        vol.Required("entity_id"): cv.entity_id,
    }
)
@callback
def websocket_machine_details(
    hass: HomeAssistant,
    connection: websocket_api.ActiveConnection,
    message: JsonObjectType,
) -> None:
    """Return tools and recent events for a readable native machine entity."""
    entity = er.async_get(hass).async_get(message["entity_id"])
    if (
        entity is None
        or entity.platform != DOMAIN
        or entity.disabled
        or not connection.user.is_active
        or hass.states.get(entity.entity_id) is None
        or not connection.user.permissions.check_entity(entity.entity_id, POLICY_READ)
    ):
        connection.send_error(message["id"], "not_found", "Machine entity unavailable")
        return
    entry_id = entity.config_entry_id
    entry = hass.config_entries.async_get_entry(entry_id) if entry_id else None
    if (
        entry is None
        or entry.domain != DOMAIN
        or entry.state != ConfigEntryState.LOADED
    ):
        connection.send_error(message["id"], "not_loaded", "Haas Stats is unavailable")
        return
    machine_id = entity.unique_id.removeprefix(f"{entry_id}:").rsplit(":", maxsplit=1)[
        0
    ]
    coordinator = entry.runtime_data
    if (machine := coordinator.data.machines.get(machine_id)) is None:
        connection.send_error(
            message["id"], "not_found", "Machine enrollment unavailable"
        )
        return

    available = coordinator.last_update_success and machine.available
    connection.send_result(
        message["id"],
        {
            "name": machine.name,
            "available": available,
            "last_seen": machine.last_seen.isoformat() if machine.last_seen else None,
            "tools": machine.tools if available else None,
            "events": machine.events if available else None,
        },
    )
