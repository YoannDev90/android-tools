# uiflow

Command: `uitest`. Install from crates.io with `cargo install uiflow`.

Record a manual UI run on the device and replay it later — taps, swipes,
long presses and multi-touch included.

```bash
uitest record --duration 20 --output login.json
#   interact with the app for 20 seconds
uitest replay login.json
uitest replay login.json --scale 2.0     # half speed
uitest replay login.json --dry-run       # summary only, no device
```

`record` listens to the touchscreen with `getevent -t`; it does not need
root and does not inject anything. `replay` sends the same evdev events
back with `sendevent`, preserving the delay between them.

## Requirements

- `adb` (Android SDK platform-tools) in `PATH`
- A connected device/emulator with USB debugging authorized
- The same touchscreen driver for record and replay. Moving a flow to
  another model may need `--device /dev/input/eventN`; if the events do
  not match, replay can look wrong even when the flow is valid.

## Install

```bash
cargo install --path src/uiflow   # from the repository root
```

## Flow format

```json
{
  "version": 1,
  "serial": "emulator-5554",
  "device": "/dev/input/event3",
  "duration_ms": 2340,
  "events": [
    {"at_ms": 0, "type": 3, "code": 57, "value": 1},
    {"at_ms": 12, "type": 3, "code": 53, "value": 540}
  ]
}
```

`type`, `code` and `value` are the raw evdev values printed by
`getevent`; times are relative to the first event. The file is plain
JSON, so a flow can be checked into a test repository and reviewed.

## Notes

- Auto-detection scores `getevent -pl` blocks: multi-touch X/Y wins over
  single-touch X/Y + `BTN_TOUCH`; pass `--device` if a device has several
  touch nodes.
- `--scale` only changes the waits, not the event values.
- `--dry-run` still parses and validates the flow, but never selects a
  device, so it works on a machine with no phone attached.
