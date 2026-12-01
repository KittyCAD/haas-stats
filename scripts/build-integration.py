"""Make the Marketplace ZIP from the locked App Kit release."""

import argparse
import json
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
INTEGRATION = ROOT / "custom_components" / "haas_stats"
SOURCE_TYPES = {".py", ".json", ".yaml", ".js", ".css", ".png", ".svg"}


def kit_producer() -> Path:
    metadata = json.loads(
        subprocess.check_output(
            ["cargo", "metadata", "--locked", "--format-version", "1"], cwd=ROOT
        )
    )
    (helper,) = [p for p in metadata["packages"] if p["name"] == "ha-app-kit-ha"]
    (ui,) = [p for p in metadata["packages"] if p["name"] == "ha-app-ui"]
    if helper["source"] != ui["source"]:
        raise SystemExit("Both App Kit crates must use the same locked source")
    return Path(helper["manifest_path"]).parent / "bundle.py"


def source_files() -> list[Path]:
    files = subprocess.check_output(
        [
            "git",
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--",
            str(INTEGRATION.relative_to(ROOT)),
        ],
        cwd=ROOT,
        text=True,
    )
    paths = sorted({ROOT / name for name in files.split("\0") if name})
    for path in paths:
        if not path.is_file() or path.is_symlink() or path.suffix not in SOURCE_TYPES:
            raise SystemExit(f"Unexpected integration file: {path.relative_to(ROOT)}")
    return paths


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "dist")
    parser.add_argument("--install-test-helper", action="store_true")
    args = parser.parse_args()
    producer = kit_producer()
    args.output.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory(dir=args.output) as temp:
        staging = Path(temp)
        integration = staging / INTEGRATION.name
        for path in source_files():
            destination = integration / path.relative_to(INTEGRATION)
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, destination)
        subprocess.run(
            [sys.executable, str(producer), "--integration", str(integration)],
            check=True,
            cwd=ROOT,
            stdout=subprocess.DEVNULL,
        )
        shutil.copyfile(ROOT / "LICENSE", integration / "LICENSE")
        shutil.copyfile(
            producer.parents[2] / "LICENSE", integration / "HA-APP-KIT-LICENSE"
        )

        archive = staging / "haas_stats.zip"
        with zipfile.ZipFile(archive, "w") as bundle:
            for path in sorted(integration.rglob("*")):
                if path.is_file():
                    info = zipfile.ZipInfo(
                        path.relative_to(integration).as_posix(),
                        date_time=(2020, 1, 1, 0, 0, 0),
                    )
                    info.external_attr = 0o100644 << 16
                    info.compress_type = zipfile.ZIP_DEFLATED
                    bundle.writestr(info, path.read_bytes())
        archive.replace(args.output / archive.name)
        if args.install_test_helper:
            shutil.copytree(
                integration / "_app_kit", INTEGRATION / "_app_kit", dirs_exist_ok=True
            )


if __name__ == "__main__":
    main()
