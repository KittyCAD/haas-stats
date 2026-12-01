"""Native state, settings, and numeric telemetry for Haas machines."""

from dataclasses import dataclass
from datetime import datetime

from homeassistant.components.sensor import (
    SensorDeviceClass,
    SensorEntity,
    SensorEntityDescription,
    SensorStateClass,
)
from homeassistant.const import PERCENTAGE, EntityCategory, UnitOfTime
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddEntitiesCallback

from .coordinator import HaasConfigEntry
from .entity import HaasEntity, async_watch_machines
from .models import Machine


@dataclass(frozen=True, kw_only=True)
class HaasSensorDescription(SensorEntityDescription):
    """Describe the collector value and Home Assistant statistics contract."""

    data_item_id: str | None = None
    integer: bool = False


DESCRIPTIONS = (
    HaasSensorDescription(key="execution", data_item_id="rstat"),
    HaasSensorDescription(key="controller_mode", data_item_id="mode"),
    HaasSensorDescription(
        key="program", data_item_id="ncprog", entity_registry_enabled_default=False
    ),
    HaasSensorDescription(
        key="cycle_remaining",
        data_item_id="cyremtim",
        device_class=SensorDeviceClass.DURATION,
        native_unit_of_measurement=UnitOfTime.SECONDS,
    ),
    HaasSensorDescription(
        key="current_cycle",
        data_item_id="tcycle",
        device_class=SensorDeviceClass.DURATION,
        native_unit_of_measurement=UnitOfTime.SECONDS,
    ),
    HaasSensorDescription(
        key="last_cycle",
        data_item_id="lcycle",
        device_class=SensorDeviceClass.DURATION,
        native_unit_of_measurement=UnitOfTime.SECONDS,
        state_class=SensorStateClass.MEASUREMENT,
    ),
    HaasSensorDescription(
        key="machine_runtime",
        data_item_id="machineruntime",
        device_class=SensorDeviceClass.DURATION,
        native_unit_of_measurement=UnitOfTime.SECONDS,
        state_class=SensorStateClass.TOTAL_INCREASING,
    ),
    HaasSensorDescription(
        key="m30_counter_1",
        data_item_id="m30c1",
        state_class=SensorStateClass.TOTAL_INCREASING,
        integer=True,
    ),
    HaasSensorDescription(
        key="m30_counter_2",
        data_item_id="m30c2",
        state_class=SensorStateClass.TOTAL_INCREASING,
        integer=True,
        entity_registry_enabled_default=False,
    ),
    HaasSensorDescription(
        key="spindle_speed",
        data_item_id="sspeed",
        native_unit_of_measurement="rpm",
        state_class=SensorStateClass.MEASUREMENT,
    ),
    HaasSensorDescription(
        key="spindle_override",
        data_item_id="ssovrd",
        native_unit_of_measurement=PERCENTAGE,
        state_class=SensorStateClass.MEASUREMENT,
    ),
    HaasSensorDescription(
        key="feedrate_override",
        data_item_id="fdovrd",
        native_unit_of_measurement=PERCENTAGE,
        state_class=SensorStateClass.MEASUREMENT,
    ),
    HaasSensorDescription(
        key="rapid_override",
        data_item_id="rovrd",
        native_unit_of_measurement=PERCENTAGE,
        state_class=SensorStateClass.MEASUREMENT,
    ),
    HaasSensorDescription(
        key="last_seen",
        device_class=SensorDeviceClass.TIMESTAMP,
        entity_category=EntityCategory.DIAGNOSTIC,
    ),
)


class HaasSensor(HaasEntity, SensorEntity):
    """Project a collector field without treating missing values as zero."""

    entity_description: HaasSensorDescription

    def __init__(
        self,
        entry: HaasConfigEntry,
        machine: Machine,
        description: HaasSensorDescription,
    ) -> None:
        super().__init__(entry, machine, description.key)
        self.entity_description = description

    @property
    def available(self) -> bool:
        machine = self.machine
        if self.entity_description.key == "last_seen":
            return machine is not None
        return bool(super().available and machine and machine.available)

    @property
    def native_value(self) -> str | int | float | datetime | None:
        machine = self.machine
        if machine is None:
            return None
        description = self.entity_description
        key = description.data_item_id
        if key is None:
            return machine.last_seen
        if description.integer:
            value = machine.text(key)
            return (
                int(value) if value and value.isascii() and value.isdecimal() else None
            )
        if (unit := description.native_unit_of_measurement) is not None:
            return machine.number(key, unit)
        return machine.text(key)


async def async_setup_entry(
    hass: HomeAssistant, entry: HaasConfigEntry, async_add_entities: AddEntitiesCallback
) -> None:
    async_watch_machines(
        entry,
        async_add_entities,
        lambda machine: (HaasSensor(entry, machine, desc) for desc in DESCRIPTIONS),
    )
