# Haas Stats

Install this app and the Haas Stats integration from the same release. Open
the app's **Configuration** tab and add the machines before starting it. A
permanent ID such as `mill-01` keeps the Home Assistant device and its history
stable when the control gets a new IP address.

## Check a connection

The **Open web UI** button shows how many enrolled machines responded to the
collector. Refresh after changing an address or restarting a control. The
collector needs to reach the control's MTConnect endpoint on TCP `8082`.
Check the IP on the control under **Settings → Network**. Haas Setting 143
belongs to the separate Machine Data Collection command port.

If the collector runs outside Home Assistant OS, choose the standalone setup
in **Devices & services** and enter its URL and read token. The collector can
run on the machine network while Home Assistant uses its authenticated API.

## Dashboard and alerts

Use the [dashboard example](../dashboards/haas-shop.yaml) as a starting point.
Replace its fixture entity IDs with the names created by your install.
Machines report their last contact time during a disconnect. A fresh reading
from the control confirms whether a previously observed alarm cleared.

Import an [alarm blueprint](../blueprints/automation/haas_stats/) and choose
the machines and notification target in Home Assistant. The machine's device
page shows its sensors and events. Recorder keeps the history and statistics.
An M30 count is the controller's count. How it relates to finished parts
depends on the program.

The shift handoff blueprint accepts a Text helper for an operator note. Add the
helper to the machine view so the outgoing shift can record a setup or
inspection detail for the next shift.

## Assist

Enable the Assist options for the integration and expose the relevant machine
entities from **Settings → Voice assistants**. Try asking which machines need
attention, how long a cycle has left, or what alarm a machine reported.

## Data and updates

The app keeps its read token in the app's private data directory and announces
it to Home Assistant through Supervisor discovery. The **Network** port is
unpublished by default. Use app backups to retain the token and preserve the
machine enrollment when moving the app.

Use the Home Assistant repair if the app and integration are on incompatible
versions. Home Assistant's Recorder controls history retention. A local agent
can use the collector's versioned JSON API without pairing Home Assistant.
