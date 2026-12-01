"""Exercise native Home Assistant pairing and machine data."""

from dataclasses import dataclass, field

import pytest
from aiohttp import web
from homeassistant.components import frontend
from homeassistant.components.conversation import async_converse
from homeassistant.components.homeassistant.exposed_entities import async_expose_entity
from homeassistant.config_entries import SOURCE_HASSIO, SOURCE_USER
from homeassistant.core import Context, HomeAssistant
from homeassistant.data_entry_flow import FlowResultType
from homeassistant.helpers import device_registry as dr
from homeassistant.helpers import issue_registry as ir
from homeassistant.helpers.service_info.hassio import HassioServiceInfo
from homeassistant.helpers.typing import ConfigType
from homeassistant.setup import async_setup_component
from homeassistant.util.json import JsonObjectType
from pytest_aiohttp.plugin import AiohttpServer
from pytest_homeassistant.common import MockConfigEntry, MockUser
from pytest_homeassistant.typing import WebSocketGenerator

from custom_components.haas_stats.const import CONF_BACKEND_URL, CONF_TOKEN, DOMAIN
from custom_components.haas_stats.coordinator import HaasConfigEntry
from custom_components.haas_stats.diagnostics import (
    async_get_config_entry_diagnostics,
)
from custom_components.haas_stats.repairs import VERSION_REPAIR

pytestmark = pytest.mark.usefixtures("enable_custom_integrations")

_LOADED_VERSION = str(VERSION_REPAIR.loaded_version)
_TOKEN = "synthetic-collector-reader"
_NAME = "Fixture Mill"
_MACHINE_ID = "fixture-mill"
_TIME = "2026-11-30T14:00:11Z"
_ALARM = "Synthetic air pressure alarm"
_MODE = "Active"
_ADDRESS_ENTITY = "sensor.fixture_mill_execution"
_ESTIMATE_ENTITY = "sensor.fixture_mill_cycle_remaining"
_ALARM_ENTITY = "binary_sensor.fixture_mill_alarm_active"
_ONLINE_ENTITY = "binary_sensor.fixture_mill_online"
_EVENT_ENTITY = "event.fixture_mill_machine_events"


@pytest.fixture(autouse=True)
async def core_and_frontend(
    hass: HomeAssistant, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Initialize Core and its asset registry without the frontend wheel."""
    assert await async_setup_component(hass, "homeassistant", {})

    async def setup(hass: HomeAssistant, config: ConfigType) -> bool:
        hass.data[frontend.DATA_EXTRA_MODULE_URL] = frontend.UrlManager(
            lambda change, url: None, []
        )
        return True

    monkeypatch.setattr(frontend, "async_setup", setup)


def _status_field(item: str, value: str) -> JsonObjectType:
    return {"data_item_id": item, "value": value}


def _event(event_type: str, index: int) -> JsonObjectType:
    return {
        "id": f"cursor-{index}",
        "machine_id": _MACHINE_ID,
        "type": event_type,
        "recorded_at": _TIME,
        "observed_at": None,
        "alarm_number": 120 if event_type.startswith("alarm_") else None,
        "message": _ALARM if event_type.startswith("alarm_") else None,
    }


@dataclass
class Collector:
    """Serve fictional wire responses through the real HTTP client."""

    url: str = ""
    online: bool = True
    alarm_known: bool = True
    alarm: bool = True
    token: str = _TOKEN
    version: str = _LOADED_VERSION
    events: list[JsonObjectType] = field(
        default_factory=lambda: [_event("alarm_raised", 1)]
    )

    async def snapshot(self, request: web.Request) -> web.Response:
        if request.headers.get("Authorization") != f"Bearer {self.token}":
            raise web.HTTPUnauthorized
        return web.json_response(
            {
                "version": self.version,
                "machines": [
                    {
                        "id": _MACHINE_ID,
                        "name": _NAME,
                        "model": "VF-fixture",
                        "serial_number": "exclude-fixture-serial",
                        "available": self.online,
                        "last_seen": _TIME,
                        "alarm_status_known": self.alarm_known,
                        "status": {
                            "summary": [
                                _status_field("rstat", _MODE),
                                _status_field("ncprog", "exclude-fixture-program"),
                            ],
                            "cycle": [
                                _status_field("lcycle", "00:05:18"),
                                _status_field("cyremtim", "75 s"),
                            ],
                            "production": [_status_field("m30c1", "8")],
                            "overrides": [_status_field("fdovrd", "100 %")],
                            "spindle": [_status_field("sspeed", "1700 rpm")],
                            "alarms": [
                                {
                                    "alarm_number": 120,
                                    "text": _ALARM,
                                    "timestamp": _TIME,
                                }
                            ]
                            if self.alarm
                            else [],
                        },
                        "tools": {"table_kind": "mill", "tools": [{"tool_id": "T12"}]},
                        "events": {"events": []},
                    }
                ],
            }
        )

    async def event_page(self, request: web.Request) -> web.Response:
        if request.headers.get("Authorization") != f"Bearer {self.token}":
            raise web.HTTPUnauthorized
        after = request.query.get("after")
        cursor = int(after.removeprefix("cursor-")) if after else 0
        return web.json_response(
            {
                "events": self.events[cursor:],
                "next_cursor": f"cursor-{len(self.events)}",
                "has_more": False,
                "gap": False,
            }
        )


@pytest.fixture
async def collector(aiohttp_server: AiohttpServer, socket_enabled: None) -> Collector:
    collector = Collector()
    app = web.Application()
    app.router.add_get("/v1/telemetry", collector.snapshot)
    app.router.add_get("/v1/telemetry/events", collector.event_page)
    server = await aiohttp_server(app)
    collector.url = str(server.make_url("/")).rstrip("/")
    return collector


@pytest.fixture
async def entry(hass: HomeAssistant, collector: Collector) -> HaasConfigEntry:
    entry = MockConfigEntry(
        domain=DOMAIN,
        data={CONF_BACKEND_URL: collector.url, CONF_TOKEN: _TOKEN},
    )
    entry.add_to_hass(hass)
    assert await hass.config_entries.async_setup(entry.entry_id)
    await hass.async_block_till_done()
    return entry


async def test_native_machine_alarm_and_event_lifecycle(
    hass: HomeAssistant, collector: Collector, entry: HaasConfigEntry
) -> None:
    assert hass.states.get(_ALARM_ENTITY).state == "on"
    assert hass.states.get(_ALARM_ENTITY).attributes["alarms"][0]["alarm_number"] == 120
    assert hass.states.get("sensor.fixture_mill_last_cycle").state == "318.0"
    assert hass.states.get("sensor.fixture_mill_spindle_speed").state == "1700.0"
    assert hass.states.get("sensor.fixture_mill_m30_counter_1").state == "8"
    assert hass.states.get(_EVENT_ENTITY).state == "unknown"

    collector.online = False
    collector.alarm_known = False
    await entry.runtime_data.async_refresh()
    assert hass.states.get(_ONLINE_ENTITY).state == "off"
    assert hass.states.get(_ALARM_ENTITY).state == "unavailable"
    assert hass.states.get(_ADDRESS_ENTITY).state == "unavailable"
    assert hass.states.get(_EVENT_ENTITY).state == "unknown"

    collector.online = True
    collector.alarm_known = True
    collector.alarm = False
    collector.events.append(_event("alarm_cleared", 2))
    await entry.runtime_data.async_refresh()
    assert hass.states.get(_ALARM_ENTITY).state == "off"
    event = hass.states.get(_EVENT_ENTITY)
    assert event.attributes["event_type"] == "alarm_cleared"
    await entry.runtime_data.async_refresh()
    assert hass.states.get(_EVENT_ENTITY).state == event.state

    assert (
        dr.async_get(hass)
        .async_get_device_by_identifier(
            (DOMAIN, f"{entry.entry_id}:{_MACHINE_ID}"), entry.entry_id
        )
        .name
        == _NAME
    )


async def test_standalone_setup_validates_connection_before_storing(
    hass: HomeAssistant, collector: Collector
) -> None:
    result = await hass.config_entries.flow.async_init(
        DOMAIN, context={"source": SOURCE_USER}
    )
    assert result["type"] is FlowResultType.MENU
    result = await hass.config_entries.flow.async_configure(
        result["flow_id"], {"next_step_id": "standalone"}
    )
    assert result["step_id"] == "standalone"
    result = await hass.config_entries.flow.async_configure(
        result["flow_id"], {CONF_BACKEND_URL: collector.url, CONF_TOKEN: "bad-token"}
    )
    assert result["errors"] == {"base": "invalid_auth"}
    result = await hass.config_entries.flow.async_configure(
        result["flow_id"], {CONF_BACKEND_URL: collector.url, CONF_TOKEN: _TOKEN}
    )
    assert result["type"] is FlowResultType.CREATE_ENTRY
    await hass.async_block_till_done()
    assert hass.states.get(_ONLINE_ENTITY).state == "on"


async def test_supervisor_pairing_requires_confirmation(
    hass: HomeAssistant, collector: Collector
) -> None:
    result = await hass.config_entries.flow.async_init(
        DOMAIN,
        context={"source": SOURCE_HASSIO},
        data=HassioServiceInfo(
            config={CONF_BACKEND_URL: collector.url, CONF_TOKEN: _TOKEN},
            name="Haas Stats",
            slug="fixture_haas_stats",
            uuid="3941ef515a2246fdab083a2b3a3ba4b5",
        ),
    )
    assert result["step_id"] == "hassio_confirm"
    assert hass.states.get(_ONLINE_ENTITY) is None
    result = await hass.config_entries.flow.async_configure(result["flow_id"], {})
    assert result["type"] is FlowResultType.CREATE_ENTRY
    await hass.async_block_till_done()
    assert hass.states.get(_ONLINE_ENTITY).state == "on"


async def test_native_repair_tracks_fresh_version_evidence(
    hass: HomeAssistant, entry: HaasConfigEntry, collector: Collector
) -> None:
    issues = ir.async_get(hass)
    issue_id = f"{entry.entry_id}_version_mismatch"
    assert issues.async_get_issue(DOMAIN, issue_id) is None
    collector.version = "0.2.0"
    await entry.runtime_data.async_refresh()
    issue = issues.async_get_issue(DOMAIN, issue_id)
    assert issue is not None
    assert issue.is_fixable
    collector.version = _LOADED_VERSION
    await entry.runtime_data.async_refresh()
    assert issues.async_get_issue(DOMAIN, issue_id) is None


async def test_authenticated_card_redacts_stale_tool_data(
    hass: HomeAssistant,
    entry: HaasConfigEntry,
    collector: Collector,
    hass_ws_client: WebSocketGenerator,
) -> None:
    websocket = await hass_ws_client(hass)
    await websocket.send_json(
        {"id": 1, "type": "haas_stats/machine_details", "entity_id": _ADDRESS_ENTITY}
    )
    reply = await websocket.receive_json()
    assert reply["success"]
    assert reply["result"]["tools"]["tools"] == [{"tool_id": "T12"}]
    collector.online = False
    await entry.runtime_data.async_refresh()
    await websocket.send_json(
        {"id": 2, "type": "haas_stats/machine_details", "entity_id": _ADDRESS_ENTITY}
    )
    stale = await websocket.receive_json()
    assert stale["result"]["available"] is False
    assert stale["result"]["last_seen"]
    assert stale["result"]["tools"] is None

    report = await async_get_config_entry_diagnostics(hass, entry)
    assert report["enrolled_machines"] == 1
    assert report["reachable_machines"] == 0
    report_text = str(report)
    for secret in (_TOKEN, _NAME, collector.url, "exclude-fixture-serial", _ALARM):
        assert secret not in report_text


async def test_local_assist_obeys_exposure_and_reports_unavailable(
    hass: HomeAssistant,
    entry: HaasConfigEntry,
    collector: Collector,
    hass_read_only_user: MockUser,
) -> None:
    async def ask() -> str:
        result = await async_converse(
            hass,
            "How long is left on Fixture Mill",
            None,
            Context(user_id=hass_read_only_user.id),
            "en",
        )
        return result.response.speech["plain"]["speech"]

    async_expose_entity(hass, "conversation", _ESTIMATE_ENTITY, False)
    assert "No matching Haas machine" in await ask()
    async_expose_entity(hass, "conversation", _ESTIMATE_ENTITY, True)
    assert "1 minute and 15 seconds" in await ask()
    collector.online = False
    await entry.runtime_data.async_refresh()
    assert "Last seen" in await ask()
