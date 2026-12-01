"""Exercise the real collector's authenticated setup UI."""

import os
import socket
import subprocess
import time
import urllib.error
import urllib.request
from collections.abc import Iterator
from pathlib import Path

import pytest
from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]
pytestmark = pytest.mark.enable_socket


@pytest.fixture(scope="module")
def collector(tmp_path_factory: pytest.TempPathFactory) -> Iterator[str]:
    binary = Path(
        os.environ.get("HAAS_STATS_TEST_BINARY", ROOT / "target/debug/haas-stats")
    )
    directory = tmp_path_factory.mktemp("haas-setup")
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        port = listener.getsockname()[1]
    config = directory / "collector.toml"
    config.write_text(
        f"""
[server]
bind_address = "127.0.0.1:{port}"
legacy_api = false
ingress_peer = "127.0.0.1"

[discovery]
enabled = false
"""
    )
    url = f"http://127.0.0.1:{port}"
    with (directory / "collector.log").open("w+") as log:
        server = subprocess.Popen(
            [str(binary), "--config", str(config)],
            stdout=log,
            stderr=subprocess.STDOUT,
        )
        try:
            deadline = time.monotonic() + 10
            while server.poll() is None and time.monotonic() < deadline:
                try:
                    with urllib.request.urlopen(f"{url}/ping", timeout=0.5):
                        break
                except (OSError, urllib.error.URLError):
                    time.sleep(0.05)
            else:
                log.seek(0)
                pytest.fail(f"Collector did not start:\n{log.read()}")
            yield url
        finally:
            if server.poll() is None:
                server.terminate()
                try:
                    server.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    server.kill()
                    server.wait()


@pytest.mark.parametrize(
    ("width", "height", "theme"),
    [
        (320, 760, "light"),
        (390, 844, "dark"),
        (844, 390, "light"),
        (768, 1024, "dark"),
        (1440, 900, "light"),
    ],
)
def test_setup(collector: str, width: int, height: int, theme: str) -> None:
    with sync_playwright() as playwright, playwright.chromium.launch() as browser:
        page = browser.new_page(
            viewport={"width": width, "height": height},
            color_scheme="dark" if theme == "dark" else "light",
        )
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        response = page.goto(f"{collector}/setup")
        assert response is not None and response.ok
        expect(page.get_by_role("heading", name="Collector setup")).to_be_visible()
        expect(page.get_by_role("status")).to_have_text("Ready for setup")
        expect(page.get_by_text("No machines enrolled")).to_be_visible()
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")

        page.keyboard.press("Tab")
        page.keyboard.press("Tab")
        refresh = page.get_by_role("link", name="Refresh")
        expect(refresh).to_be_focused()
        bounds = refresh.bounding_box()
        assert bounds is not None and bounds["height"] >= 44
        page.keyboard.press("Enter")
        expect(page.get_by_role("status")).to_have_text("Ready for setup")
        assert errors == []

        screenshots = os.environ.get("HAAS_STATS_SCREENSHOTS_DIR")
        if screenshots:
            page.screenshot(
                path=Path(screenshots) / f"setup-{width}-{height}-{theme}.png",
                full_page=True,
            )
