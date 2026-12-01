"""Native machine events for History, Activity, and automations."""

from homeassistant.components.event import EventEntity
from homeassistant.core import HomeAssistant, callback
from homeassistant.helpers.entity_platform import AddEntitiesCallback

from .coordinator import HaasConfigEntry
from .entity import HaasEntity, async_watch_machines
from .models import EVENT_TYPES, Machine


class MachineEvents(HaasEntity, EventEntity):
    """Fire only newly observed events after the initial connection."""

    _attr_event_types = list(EVENT_TYPES)

    def __init__(self, entry: HaasConfigEntry, machine: Machine) -> None:
        super().__init__(entry, machine, "machine_events")

    @property
    def available(self) -> bool:
        return super().available and self.coordinator.events_available

    @callback
    def _handle_coordinator_update(self) -> None:
        events = [
            event
            for event in self.coordinator.events
            if event.machine_id == self.machine_id
        ]
        if not events:
            self.async_write_ha_state()
        for event in events:
            self._trigger_event(event.kind, event.attributes())
            self.async_write_ha_state()


async def async_setup_entry(
    hass: HomeAssistant, entry: HaasConfigEntry, async_add_entities: AddEntitiesCallback
) -> None:
    async_watch_machines(
        entry, async_add_entities, lambda machine: (MachineEvents(entry, machine),)
    )
