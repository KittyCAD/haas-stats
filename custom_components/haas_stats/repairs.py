"""Use HA App Kit's native backup and matching-release Repair."""

from homeassistant.components.repairs import RepairsFlow
from homeassistant.config_entries import ConfigEntry
from homeassistant.core import HomeAssistant
from homeassistant.helpers.aiohttp_client import async_get_clientsession
from homeassistant.util.json import JsonObjectType

from ._app_kit.repairs import VersionRepairSpec, create_version_fix_flow
from ._app_kit.version import LOADED_VERSION
from ._app_kit.versions import ReleaseVersion
from .client import HaasClient
from .const import CONF_ADDON_SLUG, CONF_BACKEND_URL, CONF_TOKEN, DOMAIN


def entry_client(hass: HomeAssistant, entry: ConfigEntry) -> HaasClient:
    """Build the configured reader without replacing HA's shared session."""
    return HaasClient(
        async_get_clientsession(hass),
        entry.data[CONF_BACKEND_URL],
        entry.data[CONF_TOKEN],
    )


async def _async_probe_version(
    hass: HomeAssistant, entry: ConfigEntry
) -> ReleaseVersion:
    snapshot = await entry_client(hass, entry).async_snapshot()
    return ReleaseVersion.parse(snapshot.version)


def _app_slug(entry: ConfigEntry) -> str | None:
    slug = entry.data.get(CONF_ADDON_SLUG)
    return slug if isinstance(slug, str) else None


VERSION_REPAIR = VersionRepairSpec(
    DOMAIN,
    "Haas Stats",
    "1146288659",
    ReleaseVersion.parse(LOADED_VERSION),
    _async_probe_version,
    _app_slug,
)


async def async_create_fix_flow(
    hass: HomeAssistant, issue_id: str, data: JsonObjectType | None
) -> RepairsFlow:
    """Resolve version mismatch against the owning collector entry."""
    return create_version_fix_flow(hass, issue_id, VERSION_REPAIR)
