"""Check alarm notifications through the native Home Assistant automation."""

from pathlib import Path
from shutil import copyfile

from homeassistant.core import HomeAssistant, ServiceCall, callback
from homeassistant.setup import async_setup_component


async def test_alarm_notification_survives_loss_of_telemetry(
    hass: HomeAssistant,
    tmp_path: Path,
) -> None:
    hass.config.config_dir = str(tmp_path)
    alarm = "binary_sensor.fixture_alarm_active"
    blueprint = "haas_stats/alarm.yaml"
    config_path = Path(hass.config.path("blueprints", "automation", blueprint))
    config_path.parent.mkdir(parents=True)
    source = (
        Path(__file__).resolve().parents[1] / "blueprints" / "automation" / blueprint
    )
    copyfile(source, config_path)
    notifications: list[ServiceCall] = []

    @callback
    def notify(call: ServiceCall) -> None:
        notifications.append(call)

    hass.services.async_register("notify", "mobile_app_fixture", notify)
    assert await async_setup_component(
        hass,
        "automation",
        {
            "automation": [
                {
                    "alias": "Haas fixture alarm",
                    "id": "haas-fixture-alarm",
                    "use_blueprint": {
                        "path": blueprint,
                        "input": {
                            "alarm_entity": alarm,
                            "notify_action": "notify.mobile_app_fixture",
                            "dashboard_path": "/haas-shop/mill",
                            "delay_seconds": 0,
                        },
                    },
                }
            ]
        },
    )
    await hass.async_block_till_done()

    alarm_data = {"alarms": [{"alarm_number": 120, "text": "Low air pressure"}]}
    hass.states.async_set(alarm, "on", alarm_data)
    await hass.async_block_till_done()
    assert len(notifications) == 1
    assert notifications[0].data["message"] == "120 Low air pressure"
    route = notifications[0].data["data"]
    assert route["url"] == "/haas-shop/mill"
    tag = route["tag"]

    hass.states.async_set(alarm, "on", {**alarm_data, "other_attribute": True})
    await hass.async_block_till_done()
    hass.states.async_set(alarm, "unavailable")
    await hass.async_block_till_done()
    assert len(notifications) == 1

    hass.states.async_set(alarm, "off")
    await hass.async_block_till_done()
    assert len(notifications) == 2
    assert notifications[1].data["message"] == "clear_notification"
    assert notifications[1].data["data"]["tag"] == tag
