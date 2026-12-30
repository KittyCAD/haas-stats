# Haas Stats

Read-only monitoring for Haas NGC machines. Run the collector on its own for
JSON, or connect it to Home Assistant for machine history, alarm notifications,
a tool table, and Assist.

## Home Assistant

1. Add this repository to the **App Store** and **Marketplace**.
2. Install the **Haas Stats** app. In its **Configuration** tab, give each
   machine a permanent ID, a name, and its IP address. Save and start the app.
3. Install the **Haas Stats** integration from Marketplace. In **Devices &
   services**, confirm the discovered collector.

The collector needs to reach the control on TCP `8082`. From the collector's
network, `curl -fsS http://<machine-ip>:8082/` should return MTConnect XML.
See the [app docs](haas-stats/DOCS.md) for setup, dashboard, notifications, and
voice examples.

## Run it on its own

Copy [collector.example.toml](collector.example.toml) to `collector.toml` and
enter your machine addresses. Keep the IDs when the addresses change.

```sh
nix develop
cargo run --locked -- --config collector.toml
```

```sh
curl -fsS http://127.0.0.1:8080/v1/telemetry
curl -fsS 'http://127.0.0.1:8080/v1/telemetry/events?limit=25'
```

Each event page returns a `next_cursor`. Pass it back as `after` to continue
reading. If `gap` is true, refresh the snapshot and resume from the returned
page. Recent events are kept in memory. Home Assistant's Recorder keeps the
history shown in the dashboard.

For a collector on another host, configure `telemetry.token_file` and use
Bearer authentication over a trusted connection. The API is described by
[OpenAPI](openapi/api.json). The standalone image is
`ghcr.io/kittycad/haas-stats-collector:0.3.0`.

## Enroll machines from the CLI

Install with `nix profile install github:KittyCAD/haas-stats`. Start with a
private copy of [collector.example.toml](collector.example.toml).

```sh
haas-stats --config collector.toml machines list
haas-stats --config collector.toml machines add --id mill-02 --name "Mill 02" --address 192.0.2.11 --dry-run
```

Remove `--dry-run` to append the machine. Restart the collector, or deploy the
updated file through its normal configuration management. Neither command
contacts a controller. For Supervisor installations edit the app options instead.

The `probe`, `current`, `sample`, `doctor`, and `scan` CLI commands can also
talk to a machine directly.

Unofficial project. [Haas MTConnect setup](https://www.haascnc.com/service/troubleshooting-and-how-to/how-to/machine-data-collection---ngc.html).
