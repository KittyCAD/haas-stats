"""Connectivity and alarm observations for native Alert cards."""

from homeassistant.components.binary_sensor import (
    BinarySensorDeviceClass,
    BinarySensorEntity,
)
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddEntitiesCallback
from homeassistant.util.json import JsonObjectType

from .coordinator import HaasConfigEntry
from .entity import HaasEntity, async_watch_machines
from .models import Machine


class MachineOnline(HaasEntity, BinarySensorEntity):
    """Distinguish a machine outage from an unavailable collector."""

    _attr_device_class = BinarySensorDeviceClass.CONNECTIVITY

    def __init__(self, entry: HaasConfigEntry, machine: Machine) -> None:
        super().__init__(entry, machine, "online")

    @property
    def is_on(self) -> bool | None:
        return machine.available if (machine := self.machine) is not None else None


class MachineAlarm(HaasEntity, BinarySensorEntity):
    """Expose only confirmed alarm state as an on/off binary sensor."""

    _attr_device_class = BinarySensorDeviceClass.PROBLEM
    _unrecorded_attributes = frozenset({"alarms"})

    def __init__(self, entry: HaasConfigEntry, machine: Machine) -> None:
        super().__init__(entry, machine, "alarm_active")

    @property
    def available(self) -> bool:
        machine = self.machine
        return bool(
            super().available
            and machine
            and machine.available
            and machine.alarm_status_known
        )

    @property
    def is_on(self) -> bool | None:
        return (
            bool(machine.alarms)
            if self.available and (machine := self.machine)
            else None
        )

    @property
    def extra_state_attributes(self) -> JsonObjectType | None:
        if not self.available or (machine := self.machine) is None:
            return None
        return {
            "alarms": [alarm.attributes() for alarm in machine.alarms[:20]],
            "alarm_count": len(machine.alarms),
        }


async def async_setup_entry(
    hass: HomeAssistant, entry: HaasConfigEntry, async_add_entities: AddEntitiesCallback
) -> None:
    async_watch_machines(
        entry,
        async_add_entities,
        lambda machine: (MachineOnline(entry, machine), MachineAlarm(entry, machine)),
    )
