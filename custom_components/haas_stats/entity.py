"""Shared machine identity and discovery for native entities."""

from collections.abc import Callable, Iterable

from homeassistant.core import HomeAssistant, callback
from homeassistant.helpers import device_registry as dr
from homeassistant.helpers.entity_platform import AddEntitiesCallback
from homeassistant.helpers.update_coordinator import CoordinatorEntity

from .const import DOMAIN
from .coordinator import HaasConfigEntry, HaasCoordinator
from .models import Machine


def machine_key(entry_id: str, machine_id: str) -> str:
    """Keep registered devices distinct from collector network addresses."""
    return f"{entry_id}:{machine_id}"


class HaasEntity(CoordinatorEntity[HaasCoordinator]):
    """An entity whose identity comes from the collector enrollment."""

    _attr_has_entity_name = True

    def __init__(self, entry: HaasConfigEntry, machine: Machine, key: str) -> None:
        super().__init__(entry.runtime_data, context=machine.id)
        self.machine_id = machine.id
        identifier = machine_key(entry.entry_id, machine.id)
        self._attr_unique_id = f"{identifier}:{key}"
        self._attr_translation_key = key
        self._attr_device_info = dr.DeviceInfo(
            identifiers={(DOMAIN, identifier)},
            manufacturer="Haas Automation",
            model=machine.model,
            name=machine.name,
            serial_number=machine.serial_number,
        )

    @property
    def machine(self) -> Machine | None:
        return self.coordinator.data.machines.get(self.machine_id)

    @property
    def available(self) -> bool:
        return super().available and self.machine is not None


@callback
def async_watch_machines(
    entry: HaasConfigEntry,
    async_add_entities: AddEntitiesCallback,
    factory: Callable[[Machine], Iterable[HaasEntity]],
) -> None:
    """Add entities for machines appearing after initial setup."""
    coordinator = entry.runtime_data
    seen: set[str] = set()

    @callback
    def discover() -> None:
        if not coordinator.last_update_success:
            return
        entities: list[HaasEntity] = []
        for machine_id, machine in coordinator.data.machines.items():
            if machine_id not in seen:
                entities.extend(factory(machine))
                seen.add(machine_id)
        if entities:
            async_add_entities(entities)

    discover()
    entry.async_on_unload(coordinator.async_add_listener(discover))


@callback
def async_refresh_device_details(hass: HomeAssistant, entry: HaasConfigEntry) -> None:
    """Fill in device metadata reported after its initial enrollment."""
    registry = dr.async_get(hass)
    for machine in entry.runtime_data.data.machines.values():
        device = registry.async_get_device_by_identifier(
            (DOMAIN, machine_key(entry.entry_id, machine.id)), entry.entry_id
        )
        if device is None:
            continue
        model = machine.model or device.model
        serial = machine.serial_number or device.serial_number
        if model != device.model or serial != device.serial_number:
            registry.async_update_device(device.id, model=model, serial_number=serial)
