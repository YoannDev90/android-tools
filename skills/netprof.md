---
name: netprof
description: Sample per-interface Android network throughput over time, with JSON output.
---

# netprof

Read `/proc/net/dev` on the device and report rx/tx throughput.

## Common commands

```bash
netprof
netprof --interface wlan0 --duration 30
netprof --interval-ms 250 --duration 5 --json
netprof --dry-run
```

## When to use

- Measure Wi-Fi/cellular throughput while an app downloads or streams.
- Compare a baseline and a change with the JSON totals and peaks.

## Notes

- Interface-level traffic, not per-app usage.
- Auto-picks wlan0/rmnet_data0/eth0/radio0 when `--interface` is omitted.
- Requires `adb` and an authorized device; `--dry-run` needs neither.
