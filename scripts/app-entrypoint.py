"""Prepare private runtime data and start the collector in the container."""

import json
import os
import pwd
import secrets
import sys
import tempfile
from pathlib import Path

DATA = Path("/data")
TOKEN = DATA / "read-token"
CONFIG = DATA / "collector.toml"


def private_write(path: Path, content: str) -> None:
    with tempfile.NamedTemporaryFile(mode="w", dir=path.parent, delete=False) as output:
        temporary = Path(output.name)
        try:
            output.write(content)
            output.flush()
            temporary.replace(path)
        finally:
            temporary.unlink(missing_ok=True)


def from_options() -> str:
    data = json.loads((DATA / "options.json").read_text())
    interval = data.get("poll_interval_secs", 10)
    machines = data.get("machines", [])
    if type(interval) is not int or not 2 <= interval <= 300:
        raise ValueError("invalid poll interval")
    if not isinstance(machines, list):
        raise ValueError("invalid machines")
    lines = [
        "[server]",
        "bind_address = \"0.0.0.0:8080\"",
        "legacy_api = false",
        "ingress_peer = \"172.30.32.2\"",
        "[discovery]",
        "enabled = false",
        "[telemetry]",
        f"poll_interval_secs = {interval}",
        f"token_file = {json.dumps(str(TOKEN))}",
    ]
    ids = set()
    for machine in machines:
        if not isinstance(machine, dict):
            raise ValueError("invalid machine")
        lines.append("[[telemetry.machines]]")
        for key in ("id", "name", "address", "device"):
            value = machine.get(key)
            if value is None and key == "device":
                continue
            if not isinstance(value, str) or not value.strip():
                raise ValueError(f"invalid machine {key}")
            lines.append(f"{key} = {json.dumps(value, ensure_ascii=False)}")
        machine_id = machine["id"]
        if machine_id in ids:
            raise ValueError("duplicate machine ID")
        ids.add(machine_id)
        port = machine.get("port")
        if port is not None:
            if type(port) is not int or not 1 <= port <= 65535:
                raise ValueError("invalid machine port")
            lines.append(f"port = {port}")
    return "\n".join(lines) + "\n"


def main() -> None:
    args = sys.argv[1:]
    if os.environ.get("HAAS_STATS_SUPERVISOR") == "true":
        if args or os.geteuid() != 0:
            raise ValueError("invalid Supervisor startup")
        account = pwd.getpwnam("haas-stats")
        # Supervisor owns options.json. Change only the two files we own.
        if TOKEN.is_symlink() or CONFIG.is_symlink():
            raise ValueError("invalid app data")
        if not TOKEN.exists():
            private_write(TOKEN, secrets.token_urlsafe(32) + "\n")
        private_write(CONFIG, from_options())
        for path in (TOKEN, CONFIG):
            path.chmod(0o600)
            os.chown(path, account.pw_uid, account.pw_gid)
        # Permit traversal to our private files. Their contents remain owner-only.
        os.chmod(DATA, 0o711)
        args = ["--config", str(CONFIG)]
    command = ["/usr/bin/haas-stats", *args]
    if os.geteuid() == 0:
        command = ["/usr/sbin/gosu", "haas-stats", *command]
    os.execv(command[0], command)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError):
        raise SystemExit("Haas Stats could not load its app configuration.") from None
