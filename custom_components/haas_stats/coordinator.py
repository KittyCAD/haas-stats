"""Refresh a fleet snapshot and tail newly observed machine events."""

import logging
from datetime import timedelta

from homeassistant.config_entries import ConfigEntry
from homeassistant.core import HomeAssistant
from homeassistant.exceptions import ConfigEntryAuthFailed
from homeassistant.helpers.update_coordinator import DataUpdateCoordinator, UpdateFailed

from .client import HaasClient
from .const import DOMAIN, POLL_INTERVAL_SECONDS
from .errors import AuthError, HaasError
from .models import MachineEvent, Snapshot

_LOGGER = logging.getLogger(__name__)

type HaasConfigEntry = ConfigEntry[HaasCoordinator]


class HaasCoordinator(DataUpdateCoordinator[Snapshot]):
    """Own the event cursor and availability for one collector."""

    def __init__(
        self, hass: HomeAssistant, entry: HaasConfigEntry, client: HaasClient
    ) -> None:
        super().__init__(
            hass,
            _LOGGER,
            config_entry=entry,
            name=DOMAIN,
            update_interval=timedelta(seconds=POLL_INTERVAL_SECONDS),
        )
        self.client = client
        self.events: tuple[MachineEvent, ...] = ()
        self.last_alarms: dict[str, MachineEvent] = {}
        self.events_available = False
        self._cursor: str | None = None

    async def _async_update_data(self) -> Snapshot:
        self.events = ()
        try:
            snapshot = await self.client.async_snapshot()
        except AuthError:
            raise ConfigEntryAuthFailed("Collector rejected its credential") from None
        except HaasError:
            raise UpdateFailed("Unable to read Haas Stats") from None

        try:
            await self._async_update_events()
        except HaasError:
            self.events_available = False
        else:
            self.events_available = True
        return snapshot

    async def _async_update_events(self) -> None:
        cursor = self._cursor
        page = await self.client.async_events(cursor)
        # Initial connection and a lost cursor establish a new baseline. Events
        # that predate that baseline stay in the collector's historical view.
        if page.gap:
            self._cursor = None
            page = await self.client.async_events(None)
            cursor = None
        self._cursor = page.next_cursor
        for event in page.events:
            if event.kind == "alarm_raised":
                self.last_alarms[event.machine_id] = event
        if cursor is not None:
            self.events = page.events
