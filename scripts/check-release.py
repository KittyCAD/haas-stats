"""Check that the manifest, collector, and release artifact agree."""

import json
import sys
import tomllib
from pathlib import Path

from yaml import safe_load

ROOT = Path(__file__).resolve().parents[1]


def main() -> None:
    cargo = tomllib.loads((ROOT / "Cargo.toml").read_text())
    python = tomllib.loads((ROOT / "pyproject.toml").read_text())
    app = safe_load((ROOT / "haas-stats" / "config.yaml").read_text())
    integration = json.loads(
        (ROOT / "custom_components" / "haas_stats" / "manifest.json").read_text()
    )
    marketplace = json.loads((ROOT / "hacs.json").read_text())
    version = cargo["package"]["version"]
    if {app["version"], integration["version"], python["project"]["version"]} != {
        version
    }:
        raise SystemExit("The collector, HA app, and companion versions must match.")
    if marketplace.get("filename") != f"{integration['domain']}.zip":
        raise SystemExit("Unexpected Marketplace asset name.")
    if sys.argv[1:] and sys.argv[1:] != [f"v{version}"]:
        raise SystemExit(f"Expected release v{version}.")


if __name__ == "__main__":
    main()
