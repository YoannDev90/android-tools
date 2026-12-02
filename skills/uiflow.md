---
name: uiflow
description: Record and replay UI touch flows on a connected Android device, including taps, swipes and multi-touch.
---

# uiflow

Command: `uitest`. Record a manual interaction as raw touchscreen events, then replay it.

## Common commands

```bash
uitest record --duration 20 --output login.json
uitest replay login.json
uitest replay login.json --scale 2.0
uitest replay login.json --device /dev/input/event5
uitest replay login.json --dry-run
```

## When to use

- Reproduce a UI path without repeating every tap.
- Capture a flaky flow for a bug report as a small JSON file.
- Replay the same gestures on a second device of the same model.

## Notes

- `record` uses `getevent -t` and auto-detects the touchscreen; `--device` overrides.
- `replay` uses `sendevent`; the device path must be writable by the adb shell.
- `--dry-run` validates the flow without selecting a device.
- Flows are tied to a touchscreen driver; another model may need `--device` and may still replay differently.
