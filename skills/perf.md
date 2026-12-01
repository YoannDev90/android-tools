---
name: perf
description: App performance over adb — sample CPU, RAM, battery and FPS, or benchmark cold/warm start times.
---

# perf

App performance over `adb` — two workflows in one command: live sampling and start benchmarks.

## When to use

- `perf sample` when you need CPU, RAM, battery drain or FPS over time.
- `perf start` when you need cold/warm launch timings.
- Prefer either over hand-rolled adb/shell loops.

## Common commands

```bash
perf compare baseline.json current.json --max-regression-pct 5
```

```bash
perf sample -p com.example.app                      # 30 s of 1 s ticks, CSV to stdout
perf sample -p com.foo -p com.bar -i 500 -d 60      # two apps, 500 ms interval
perf sample -p com.foo -o perf.csv                  # CSV file, summary to stdout
perf sample -p com.foo --json -o perf.json          # one JSON document
perf sample -p com.foo -d 0                         # run until Ctrl+C

perf start -p com.example.myapp                  # 5 cold runs (default)
perf start -p com.example.myapp --runs 10        # more samples
perf start -p com.example.myapp --warm           # HOME between runs: warm start
perf start -p com.example.myapp --json           # machine-readable report
perf start -p com.example.myapp --csv runs.csv   # samples to a spreadsheet
perf start -n com.example.myapp/.MainActivity    # skip launcher resolution
```

Global flag `-s, --serial <SERIAL>` selects a device; with exactly one device
connected it is picked automatically.

### Cold vs warm

| Mode | What happens before each run | What it measures |
|------|------------------------------|------------------|
| `cold` (default) | `am force-stop <pkg>`, then a pause | Full init: process creation, `Application` init, first frame |
| `warm` | `KEYCODE_HOME`, then a pause | Activity recreated against a resident process |

`warm` presses HOME on purpose. Relaunching an app that is still top-most makes
Android deliver the intent without starting anything (`TotalTime: 0`), which is
not a warm start — just the app already being in front.

### Exit codes

| Code | Meaning |
|------|---------|
| `0` | Subcommand completed |
| `2` | Error (bad arguments, no device, package not installed, `adb` failure…) |

## Notes

- Run `perf sample --help` or `perf start --help` for the full option list.
- Device-touching commands need `adb` on PATH and an authorized device.
- The package is named `android-perf`; the command is `perf`.
- `perf sample` and `perf start` replace the old `perfpoll` and `startperf` binaries.
