"""Home Assistant companion for the Haas Stats collector."""

from pathlib import Path
from urllib.parse import urlencode

from homeassistant.components import frontend, websocket_api
from homeassistant.components.http import StaticPathConfig
from homeassistant.const import Platform
from homeassistant.core import HomeAssistant, callback
from homeassistant.exceptions import ConfigEntryAuthFailed, ConfigEntryNotReady
from homeassistant.helpers import intent
from homeassistant.helpers.typing import ConfigType

from ._app_kit.repairs import VersionRepairs, async_check_startup_version
from ._app_kit.version import LOADED_VERSION
from ._app_kit.versions import ReleaseVersion
from .assist import HaasQueryHandler, async_register_sentences
from .const import DOMAIN
from .coordinator import HaasConfigEntry, HaasCoordinator
from .entity import async_refresh_device_details
from .errors import AuthError
from .repairs import VERSION_REPAIR, entry_client
from .websocket import websocket_machine_details

PLATFORMS = (Platform.SENSOR, Platform.BINARY_SENSOR, Platform.EVENT)


async def async_setup(hass: HomeAssistant, config: ConfigType) -> bool:
    """Register the Lovelace resource and authenticated machine details."""
    resource = f"/{DOMAIN}/haas-tools-card.js"
    await hass.http.async_register_static_paths(
        [
            StaticPathConfig(
                resource,
                str(Path(__file__).parent / "frontend" / "haas-tools-card.js"),
                True,
            )
        ]
    )
    frontend.add_extra_js_url(hass, resource + "?" + urlencode({"v": LOADED_VERSION}))
    websocket_api.async_register_command(hass, websocket_machine_details)
    intent.async_register(hass, HaasQueryHandler())
    return True


async def async_setup_entry(hass: HomeAssistant, entry: HaasConfigEntry) -> bool:
    """Connect the collector and keep its stable native entities updated."""
    try:
        client = entry_client(hass, entry)
    except AuthError:
        raise ConfigEntryAuthFailed("Collector credential is invalid") from None
    coordinator = HaasCoordinator(hass, entry, client)
    try:
        await coordinator.async_config_entry_first_refresh()
    except ConfigEntryNotReady:
        await async_check_startup_version(hass, entry, VERSION_REPAIR)
        raise

    entry.runtime_data = coordinator
    await hass.config_entries.async_forward_entry_setups(entry, PLATFORMS)
    await async_register_sentences(hass, entry)
    repairs = VersionRepairs(hass, entry, VERSION_REPAIR)
    repairs.async_start()

    @callback
    def report_refresh() -> None:
        if coordinator.last_update_success:
            async_refresh_device_details(hass, entry)
            try:
                version = ReleaseVersion.parse(coordinator.data.version)
            except ValueError:
                return
            repairs.async_report(version)

    entry.async_on_unload(coordinator.async_add_listener(report_refresh))
    return True


async def async_unload_entry(hass: HomeAssistant, entry: HaasConfigEntry) -> bool:
    """Unload platform entities while retaining HA's shared transport."""
    return await hass.config_entries.async_unload_platforms(entry, PLATFORMS)
