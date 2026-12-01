---
name: devstate
description: Snapshot a connected Android device — build, battery, memory, storage, screen, foreground app and thermal state.
---

# devstate

One read-only dashboard for a connected device. Use it before a test or benchmark when you need to know what you are actually running on.

## Common commands

```bash
devstate                                  # human-readable snapshot
devstate --json                           # one machine-readable object
devstate -s emulator-5554                 # explicit device
devstate --all --json                     # array for every device
```

## When to use

- Before `perf start`/`perf sample`, to record the device and battery state.
- In CI or a bug report, to attach one `--json` document instead of a pile of adb commands.
- To check whether a device is awake, nearly full, thermal-throttled, rooted or debuggable.

## Notes

- Read-only: no settings or app state are changed.
- Unknown values are `null`, not made-up zeros.
- `--json` is one object unless `--all` is used, which returns an array.
