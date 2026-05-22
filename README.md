# Haas Machine Stats

## Machine setup

This tool talks to the Haas MTConnect HTTP endpoint. Haas documents MTConnect as using the fixed
TCP port `8082`, and this tool defaults to that port.

Do not confuse MTConnect with Haas Machine Data Collection (MDC) Q/E commands. Setting 143
"Machine Data Collect" is for the separate MDC TCP command port, often shown as `5051` in Haas
examples. Haas explicitly says not to set Setting 143 to `8082` because `8082` is reserved by the
control for other purposes.

The machine's IP address can be found under Settings->Network->Wired connection.

You can set local defaults with environment variables. `HAAS_IP` is optional: if it is not set and
`--ip` is not passed, commands use the machines discovered by `haas-stats scan`.

```bash
export HAAS_IP=192.168.1.55
export HAAS_DEVICE=VF-3SSYT
```

Discovered machines are cached at `$XDG_CACHE_HOME/haas-stats/machines.json`, or
`$HOME/.cache/haas-stats/machines.json` when `XDG_CACHE_HOME` is not set. Set `HAAS_STATS_CACHE`
to use a different cache file.

## Run the server

Run the local Dropshot server:

```bash
just serve
# or
haas-stats --bind-address 127.0.0.1:8080
```

The dashboard is served at `/`. Machine detail pages use `/ui/machines/<ip>` so app routes stay
separate from API routes.

Useful endpoints:

```bash
curl http://127.0.0.1:8080/ping
curl http://127.0.0.1:8080/v1/machines
curl "http://127.0.0.1:8080/v1/machines/192.168.1.55/devices"
curl "http://127.0.0.1:8080/v1/machines/192.168.1.55/status?device=VF-3SSYT"
```

Generate the OpenAPI schema:

```bash
haas-stats --dump-openapi-only --spec-file openapi/api.json
haas-stats --spec-file openapi/api.json
```

The server reads `HAAS_STATS_BIND_ADDRESS`, `HAAS_PORT`, `HAAS_DEVICE`, `HAAS_TIMEOUT_MS`,
`HAAS_RETRIES`, and `HAAS_RETRY_DELAY_MS`. You can also pass `--config config.toml` with
`[server]`, `[haas]`, and `[discovery]` sections.

By default the server auto-discovers Haas machines on `192.168.1.0/24` at startup and refreshes the
in-memory and on-disk machine cache every five minutes. Tune this with:

```toml
[discovery]
enabled = true
network = "192.168.1.0/24"
refresh_interval_secs = 300
scan_timeout_ms = 2000
scan_retries = 3
concurrency = 64
max_hosts = 1024
```

Environment overrides are also available: `HAAS_DISCOVERY_ENABLED`, `HAAS_DISCOVERY_NETWORK`,
`HAAS_DISCOVERY_REFRESH_INTERVAL_SECS`, `HAAS_DISCOVERY_SCAN_TIMEOUT_MS`,
`HAAS_DISCOVERY_SCAN_RETRIES`, `HAAS_DISCOVERY_CONCURRENCY`, and `HAAS_DISCOVERY_MAX_HOSTS`.

## Useful commands

```bash
cargo run --release -- --ip 192.168.1.55 --port 8082 current
haas-stats scan --network 192.168.1.0/24
haas-stats scan --network 192.168.1.55
haas-stats doctor
haas-stats status
haas-stats current --human
haas-stats sample --from 30993 --count 100 --ndjson
haas-stats sample --data-item rstat --count 10 --ndjson
haas-stats current --mt-path "//DataItem[@id='rstat']" --human
```

Use `--ip` for a single machine. After `scan`, omit `--ip` to run commands against all cached
machines. XML output still needs exactly one target, so pass `--ip` when multiple machines are
cached.

## References

- Haas NGC Machine Data Collection and MTConnect setup:
  https://www.haascnc.com/service/troubleshooting-and-how-to/how-to/machine-data-collection---ngc.html
- MTConnect REST protocol:
  https://model.mtconnect.org/Version2.8/Fundamentals/MTConnectProtocol/RESTProtocol/
