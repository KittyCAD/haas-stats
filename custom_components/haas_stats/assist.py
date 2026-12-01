"""Answer set phrases through the local Assist intent pipeline."""

from enum import StrEnum
from typing import Any

import probatio as vol
from homeassistant.auth.models import User
from homeassistant.auth.permissions.const import POLICY_READ
from homeassistant.components.homeassistant.exposed_entities import async_should_expose
from homeassistant.config_entries import ConfigEntry
from homeassistant.core import Context, HomeAssistant, callback
from homeassistant.helpers import device_registry as dr
from homeassistant.helpers import entity_registry as er
from homeassistant.helpers import intent
from homeassistant.helpers.script import ScriptRunResult
from homeassistant.helpers.trigger import TriggerActionType
from homeassistant.util import dt as dt_util

from .const import DOMAIN
from .coordinator import HaasCoordinator
from .entity import machine_key
from .models import Machine

INTENT_QUERY = "HaasStatsQuery"


class Query(StrEnum):
    """The read-only queries understood by the integration."""

    ATTENTION = "attention"
    REMAINING = "remaining"
    ALARM = "alarm"


_SENTENCES = {
    Query.ATTENTION: ("which [CNC] machines need attention",),
    Query.REMAINING: (
        "how long is left on [the] {machine}",
        "how much time is left on [the] {machine}",
    ),
    Query.ALARM: (
        "what was the last alarm on [the] {machine}",
        "what is the alarm on [the] {machine}",
    ),
}
_GATES = {
    Query.ATTENTION: (("binary_sensor", "alarm_active"), ("binary_sensor", "online")),
    Query.ALARM: (("binary_sensor", "alarm_active"),),
    Query.REMAINING: (("sensor", "cycle_remaining"),),
}


@callback
def _gates(
    hass: HomeAssistant,
    entry: ConfigEntry,
    machine: Machine,
    query: Query,
    assistant: str,
    user: User | None,
) -> dict[str, er.RegistryEntry]:
    registry = er.async_get(hass)
    identifier = machine_key(entry.entry_id, machine.id)
    gates = {}
    for domain, key in _GATES[query]:
        entity_id = registry.async_get_entity_id(domain, DOMAIN, f"{identifier}:{key}")
        if (
            entity_id
            and (entity := registry.async_get(entity_id)) is not None
            and not entity.disabled
            and hass.states.get(entity_id) is not None
            and async_should_expose(hass, assistant, entity_id)
            and (user is None or user.permissions.check_entity(entity_id, POLICY_READ))
        ):
            gates[key] = entity
    return gates


@callback
def has_exposed_machine(hass: HomeAssistant, assistant: str) -> bool:
    """Offer an Assist tool only for explicitly exposed native machine entities."""
    return any(
        _gates(hass, entry, machine, query, assistant, None)
        for entry in hass.config_entries.async_loaded_entries(DOMAIN)
        for machine in entry.runtime_data.data.machines.values()
        for query in Query
    )


@callback
def _names(
    hass: HomeAssistant, machine: Machine, gates: dict[str, er.RegistryEntry]
) -> set[str]:
    names = {machine.name.casefold()}
    devices = dr.async_get(hass)
    for entity in gates.values():
        names.update(
            alias.casefold() for alias in entity.aliases if isinstance(alias, str)
        )
        if entity.device_id and (device := devices.async_get(entity.device_id)):
            if name := device.name_by_user:
                names.add(name.casefold())
    return names


def _offline(machine: Machine) -> str:
    if machine.last_seen is None:
        return f"{machine.name} is unavailable. There is no recorded contact yet."
    seen = dt_util.as_local(machine.last_seen).strftime("%b %d at %H:%M")
    return f"{machine.name} is unavailable. Last seen {seen}."


def _alarm(coordinator: HaasCoordinator, machine: Machine) -> str:
    if machine.alarms and machine.alarm_status_known:
        current = max(
            machine.alarms,
            key=lambda alarm: alarm.observed_at.timestamp() if alarm.observed_at else 0,
        )
        return (
            f"{machine.name} reports active alarm {current.number}, "
            f"{current.text[:180]}."
        )
    previous = coordinator.last_alarms.get(machine.id)
    if previous is None:
        return f"No recent alarm is available for {machine.name}."
    number = str(previous.alarm_number) if previous.alarm_number is not None else ""
    message = (previous.message or "").strip()[:180]
    details = " ".join(filter(None, (number, message)))
    return f"The last recorded alarm on {machine.name} was {details}."


class HaasQueryHandler(intent.IntentHandler):
    """Serve the same read-only answers to local speech and Assist tools."""

    intent_type = INTENT_QUERY
    description = (
        "Read exposed Haas machine telemetry. Use attention for active alarms and "
        "unavailable machines, remaining for a named machine's cycle estimate, "
        "or alarm for a named machine's most recent known alarm."
    )
    slot_schema = {
        vol.Required("query"): vol.In(tuple(Query)),
        vol.Optional("machine"): vol.All(str, vol.Length(min=1, max=200)),
    }

    async def async_handle(self, intent_obj: intent.Intent) -> intent.IntentResponse:
        slots = self.async_validate_slots(intent_obj.slots)
        query = Query(slots["query"]["value"])
        name = slots.get("machine", {}).get("value", "").strip().casefold()
        hass = intent_obj.hass
        response = intent_obj.create_response()
        assistant = intent_obj.assistant or "conversation"
        user_id = intent_obj.context.user_id
        user = await hass.auth.async_get_user(user_id) if user_id else None
        if (user_id and (user is None or not user.is_active)) or (
            user_id is None and assistant != "conversation"
        ):
            response.async_set_speech(
                "No Haas machines are available to this assistant."
            )
            return response
        matches = [
            (entry.runtime_data, machine, gates)
            for entry in hass.config_entries.async_loaded_entries(DOMAIN)
            for machine in entry.runtime_data.data.machines.values()
            if (gates := _gates(hass, entry, machine, query, assistant, user))
            and (not name or name in _names(hass, machine, gates))
        ]
        if not matches:
            speech = "No matching Haas machine is exposed to this assistant."
        elif query is Query.ATTENTION:
            findings = []
            for coordinator, machine, gates in matches:
                if not coordinator.last_update_success or not machine.available:
                    if "online" in gates:
                        findings.append(_offline(machine))
                elif (
                    "alarm_active" in gates
                    and machine.alarm_status_known
                    and machine.alarms
                ):
                    findings.append(
                        f"{machine.name} has {len(machine.alarms)} active alarms."
                    )
                elif "alarm_active" in gates and not machine.alarm_status_known:
                    findings.append(f"Alarm status is unknown for {machine.name}.")
            speech = " ".join(findings[:5]) or "No active issues in the exposed data."
            if len(findings) > 5:
                speech += f" {len(findings) - 5} more machines need attention."
        elif len(matches) != 1:
            speech = "More than one exposed Haas machine matches. Say its full name."
        else:
            coordinator, machine, _ = matches[0]
            if not coordinator.last_update_success or not machine.available:
                speech = _offline(machine)
            elif query is Query.ALARM:
                speech = _alarm(coordinator, machine)
            elif (seconds := machine.number("cyremtim", "s")) is None or seconds < 0:
                speech = f"{machine.name} has not reported a cycle estimate."
            else:
                minutes, remaining_seconds = divmod(round(seconds), 60)
                minute_unit = "minute" if minutes == 1 else "minutes"
                second_unit = "second" if remaining_seconds == 1 else "seconds"
                eta = (
                    f"{minutes} {minute_unit} and {remaining_seconds} {second_unit}"
                    if minutes
                    else f"{remaining_seconds} {second_unit}"
                )
                speech = f"{machine.name} estimates {eta} remaining."
        response.response_type = intent.IntentResponseType.QUERY_ANSWER
        response.async_set_speech(speech)
        return response


def _action(hass: HomeAssistant, query: Query) -> TriggerActionType:
    async def handle(
        run_variables: dict[str, Any], context: Context | None = None
    ) -> ScriptRunResult:
        trigger = run_variables["trigger"]
        source = trigger["user_input"]
        slots = {"query": {"value": query.value}}
        if name := trigger["slots"].get("machine"):
            slots["machine"] = {"value": name}
        response = await intent.async_handle(
            hass,
            "conversation",
            INTENT_QUERY,
            slots=slots,
            text_input=source["text"],
            context=Context(**source["context"]),
            language=source["language"],
            assistant="conversation",
            device_id=trigger["device_id"],
            satellite_id=trigger["satellite_id"],
            conversation_agent_id=source["agent_id"],
        )
        return ScriptRunResult(
            conversation_response=response.speech["plain"]["speech"],
            service_response=None,
            variables={},
        )

    return handle


async def async_register_sentences(hass: HomeAssistant, entry: ConfigEntry) -> None:
    """Own sentence triggers with the config entry's lifetime."""
    from homeassistant.components.conversation.trigger import (
        TRIGGER_SCHEMA,
        async_attach_trigger,
    )

    for index, (query, phrases) in enumerate(_SENTENCES.items()):
        remove = await async_attach_trigger(
            hass,
            TRIGGER_SCHEMA({"platform": "conversation", "command": list(phrases)}),
            _action(hass, query),
            {
                "domain": DOMAIN,
                "name": "Haas machine questions",
                "variables": {},
                "trigger_data": {
                    "id": f"{entry.entry_id}_{index}",
                    "idx": str(index),
                    "alias": None,
                },
            },
        )
        entry.async_on_unload(remove)
