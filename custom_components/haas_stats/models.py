"""Parse the collector's fleet and event snapshots."""

import math
import re
from dataclasses import dataclass
from datetime import datetime
from typing import Literal

from homeassistant.util import dt as dt_util
from homeassistant.util.json import JsonObjectType

from .errors import ProtocolError

type EventType = Literal["alarm_raised", "alarm_cleared", "cycle_completed"]
EVENT_TYPES: tuple[EventType, ...] = (
    "alarm_raised",
    "alarm_cleared",
    "cycle_completed",
)
_STATUS_GROUPS = ("summary", "cycle", "production", "overrides", "spindle")
_VERSION = re.compile(r"\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.+-]+)?")
_CLOCK = re.compile(r"(\d+):([0-5]\d):([0-5]\d(?:\.\d+)?)")


def _object(value: object) -> JsonObjectType:
    if not isinstance(value, dict):
        raise ProtocolError
    return value


def _array(value: object) -> list[object]:
    if not isinstance(value, list):
        raise ProtocolError
    return value


def _text(value: object) -> str:
    if not isinstance(value, str) or not value.strip():
        raise ProtocolError
    return value


def _flag(value: object) -> bool:
    if not isinstance(value, bool):
        raise ProtocolError
    return value


def timestamp(value: object) -> datetime | None:
    """Parse UTC-capable timestamps for native timestamp entities."""
    if not isinstance(value, str):
        return None
    parsed = dt_util.parse_datetime(value)
    return parsed if parsed is not None and parsed.tzinfo is not None else None


@dataclass(frozen=True, slots=True)
class Alarm:
    """An active alarm with a controller timestamp."""

    number: int
    text: str
    observed_at: datetime | None

    @classmethod
    def parse(cls, value: object) -> Alarm:
        fields = _object(value)
        number = fields.get("alarm_number")
        if type(number) is not int or number < 0:
            raise ProtocolError
        return cls(
            number, _text(fields.get("text")), timestamp(fields.get("timestamp"))
        )

    def attributes(self) -> JsonObjectType:
        """Fields for the dashboard and native alarm details."""
        return {
            "alarm_number": self.number,
            "text": self.text,
            "timestamp": self.observed_at.isoformat() if self.observed_at else None,
        }


@dataclass(frozen=True, slots=True)
class Machine:
    """A stable enrollment and its last successful observation."""

    id: str
    name: str
    model: str | None
    serial_number: str | None
    available: bool
    last_seen: datetime | None
    alarm_status_known: bool
    alarms: tuple[Alarm, ...]
    fields: dict[str, str]
    tools: JsonObjectType | None
    events: JsonObjectType | None

    @classmethod
    def parse(cls, value: object) -> Machine:
        """Read machine values by MTConnect data item identifier."""
        machine = _object(value)
        model = machine.get("model")
        serial = machine.get("serial_number")
        fields: dict[str, str] = {}
        alarms: tuple[Alarm, ...] = ()
        if (status := machine.get("status")) is not None:
            status = _object(status)
            alarms = tuple(Alarm.parse(alarm) for alarm in _array(status.get("alarms")))
            for section in _STATUS_GROUPS:
                for item in _array(status.get(section)):
                    field = _object(item)
                    fields[_text(field.get("data_item_id"))] = _text(field.get("value"))
        return cls(
            id=_text(machine.get("id")),
            name=_text(machine.get("name")),
            model=model.strip() or None if isinstance(model, str) else None,
            serial_number=serial.strip() or None if isinstance(serial, str) else None,
            available=_flag(machine.get("available")),
            last_seen=timestamp(machine.get("last_seen")),
            alarm_status_known=_flag(machine.get("alarm_status_known")),
            alarms=alarms,
            fields=fields,
            tools=_object(tools)
            if (tools := machine.get("tools")) is not None
            else None,
            events=(
                _object(events)
                if (events := machine.get("events")) is not None
                else None
            ),
        )

    def text(self, key: str) -> str | None:
        """Discard MTConnect's sentinel for an unreported value."""
        value = self.fields.get(key)
        return value if value and value.casefold() != "unavailable" else None

    def number(self, key: str, unit: str | None) -> float | None:
        """Read a finite value with its recognized unit label, when supplied."""
        value = self.text(key)
        if value is None:
            return None
        if unit:
            value = value.removesuffix(f" {unit}")
        if unit == "s" and (clock := _CLOCK.fullmatch(value)):
            hours, minutes, seconds = clock.groups()
            return int(hours) * 3600 + int(minutes) * 60 + float(seconds)
        try:
            number = float(value)
        except ValueError:
            return None
        return number if math.isfinite(number) else None


@dataclass(frozen=True, slots=True)
class Snapshot:
    """The collector version and current fleet inventory."""

    version: str
    machines: dict[str, Machine]

    @classmethod
    def parse(cls, value: object) -> Snapshot:
        fields = _object(value)
        version = _text(fields.get("version"))
        if not _VERSION.fullmatch(version):
            raise ProtocolError
        machines = {}
        for raw in _array(fields.get("machines")):
            machine = Machine.parse(raw)
            if machine.id in machines:
                raise ProtocolError
            machines[machine.id] = machine
        return cls(version, machines)


@dataclass(frozen=True, slots=True)
class MachineEvent:
    """One collector event in ingestion order."""

    id: str
    machine_id: str
    kind: EventType
    recorded_at: datetime
    observed_at: datetime | None
    alarm_number: int | None
    message: str | None

    @classmethod
    def parse(cls, value: object) -> MachineEvent:
        fields = _object(value)
        kind = fields.get("type")
        if kind not in EVENT_TYPES or not (
            recorded := timestamp(fields.get("recorded_at"))
        ):
            raise ProtocolError
        number = fields.get("alarm_number")
        if number is not None and (type(number) is not int or number < 0):
            raise ProtocolError
        message = fields.get("message")
        return cls(
            id=_text(fields.get("id")),
            machine_id=_text(fields.get("machine_id")),
            kind=kind,
            recorded_at=recorded,
            observed_at=timestamp(fields.get("observed_at")),
            alarm_number=number,
            message=_text(message) if message is not None else None,
        )

    def attributes(self) -> JsonObjectType:
        """Include source and receipt times for troubleshooting."""
        return {
            "alarm_number": self.alarm_number,
            "message": self.message,
            "recorded_at": self.recorded_at.isoformat(),
            "observed_at": self.observed_at.isoformat() if self.observed_at else None,
        }


@dataclass(frozen=True, slots=True)
class EventPage:
    """One bounded page of the collector's retained event feed."""

    events: tuple[MachineEvent, ...]
    next_cursor: str
    gap: bool

    @classmethod
    def parse(cls, value: object) -> EventPage:
        fields = _object(value)
        return cls(
            events=tuple(
                MachineEvent.parse(event) for event in _array(fields.get("events"))
            ),
            next_cursor=_text(fields.get("next_cursor")),
            gap=_flag(fields.get("gap")),
        )
