# Haas Machine Stats CLI

## Machine setup

Setting 143 "Machine Data Collect" (under Settings->Miscellaneous) must be set to a non-zero value,
e.g. 8082. This is the port used to communicate with the machine. This tool will default to `8082`,
but can be overridden with the `--port` argument.

The machine's IP address can be found under Settings->Network->Wired connection.

## Run the tool

```bash
cargo run --release -- --ip 192.168.1.246 --port 8082 current
```

Note that some terminals on macOS will need `sudo` to access the local network.
