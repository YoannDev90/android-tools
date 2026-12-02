---
name: atrace
description: Capture an Android atrace trace from the connected device to a host file.
---

# atrace

Command: `trace`. Start, stop and save an `atrace` capture.

## Common commands

```bash
trace
trace --duration 10 --out startup.txt
trace --category sched,gfx --buffer-kb 32768
trace --list
trace --dry-run
```

## When to use

- Reproduce a jank or startup problem and hand the trace to Perfetto.
- Capture only the categories relevant to a question (scheduler, graphics,
  window manager…).

## Notes

- Requires `adb` and an authorized device.
- `--dry-run` works without a device and prints the exact adb commands.
- The output is atrace text, not a Perfetto protobuf.
