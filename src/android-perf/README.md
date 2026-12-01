# perf

App performance over `adb` — two workflows in one binary:

- **`perf sample`** — sample CPU, RAM, battery drain and frame rate on a
  fixed interval, streamed to CSV or one JSON document with summaries.
- **`perf start`** — benchmark cold/warm app start times and report
  min/median/mean/max/stddev.

Both use a single `-s, --serial` flag, validate package/component names before
touching the device, and emit either human-readable text or machine-readable
JSON. **`perf compare`** turns two JSON reports into a regression gate.

## Requirements

- `adb` (Android SDK platform-tools) on `PATH`
- A connected device/emulator with USB debugging authorized
- The target package installed

## Install

```bash
cargo install --path src/android-perf   # from the repository root
# or, once published:
cargo install android-perf
```

The package is named `android-perf`; the installed command is `perf`.

## `perf sample`

```bash
perf sample -p com.example.app                      # 30 s of 1 s ticks, CSV to stdout
perf sample -p com.foo -p com.bar -i 500 -d 60      # two apps, 500 ms interval
perf sample -p com.foo -o perf.csv                  # CSV file, summary to stdout
perf sample -p com.foo --json -o perf.json          # one JSON document
perf sample -p com.foo -d 0                         # run until Ctrl+C
```

| Flag | Default | Meaning |
|------|---------|---------|
| `-p, --package` | — | package to sample, repeatable |
| `-i, --interval-ms` | `1000` | sampling interval |
| `-d, --duration-s` | `30` | run length; `0` = until interrupted |
| `-o, --out` | stdout | CSV/JSON destination |
| `--json` | off | one JSON document instead of streamed CSV |

One row per app per tick: CPU share, PSS, battery level, per-app mAh,
rendered/janky frames and FPS. Rows stream to CSV as they are taken, so an
interrupted run still keeps its data. An empty cell means *not available for
that tick* — never a fake zero.

```text
t_ms,app,cpu_pct,pss_kb,battery_pct,mah_cum,mah_delta,frames,janky,fps
0,com.miui.home,,174251,97,0.1,,,,
1025,com.miui.home,2.3,175180,97,0.1,0,6,0,6.1
2025,com.miui.home,1.5,175112,97,0.1,0,4,0,3.9
```

`--json` writes `serial`, `interval_ms`, `duration_s`, `elapsed_s`, every
`sample`, and a `summary` per app. Human summaries go to stdout when `--out`
was given, otherwise to stderr so the CSV stream stays clean.

Method notes: CPU is the app's share of `/proc/stat` jiffies across all pids;
RAM is the sum of `TOTAL` rows of `dumpsys meminfo`; battery combines the
global level with per-app cumulative mAh from `dumpsys batterystats`; FPS is
the `gfxinfo` frame delta over actual elapsed time. A tick where the app is
not running is skipped and counted, not reported as zeroes.

## `perf start`

```bash
perf start -p com.example.myapp                  # 5 cold runs (default)
perf start -p com.example.myapp --runs 10        # more samples
perf start -p com.example.myapp --warm           # HOME between runs: warm start
perf start -p com.example.myapp --mode warm      # same, explicit
perf start -p com.example.myapp --json           # machine-readable report
perf start -p com.example.myapp --csv runs.csv   # samples to a spreadsheet
perf start -n com.example.myapp/.MainActivity    # skip launcher resolution
perf start -p com.example.myapp --settle 1000    # slower cadence
```

| Mode | What happens before each run | What it measures |
|------|------------------------------|------------------|
| `cold` (default) | `am force-stop <pkg>`, then a pause | Full init: process creation, `Application` init, first frame |
| `warm` | `KEYCODE_HOME`, then a pause | Activity recreated against a resident process |

`warm` presses HOME on purpose. Relaunching an app that is still top-most makes
Android deliver the intent without starting anything (`TotalTime: 0`), which is
not a warm start.

```text
Cold start — com.example.myapp/.MainActivity

 run    total ms     wait ms     this ms    launch
------------------------------------------------------
   1         842         852           -      COLD
   2         900           -         880      WARM
------------------------------------------------------
total   n=2  min 842  median 871.0  mean 871.0  max 900  ms  (stddev 41.0)
```

- **total** — `TotalTime`, the number to compare: time to the first drawn frame.
- **wait** — `WaitTime`, until the launch is fully complete.
- **this** — `ThisTime`, top activity only (not reported by every release).
- **launch** — the state Android reported (`COLD`/`WARM`/`HOT`), a cross-check
  on the mode you asked for.

`--json` prints `mode`, `package`, `component`, `requested_runs`, `skipped`,
`stats`, and `runs[]`. `--csv` writes one row per measured run with a header.

### Skipped runs

`am start -W` prefixes a `Warning:` line when it did not do a fresh start:

- *brought to the front* — the task was resumed. Skipped in **cold** mode only:
  the force-stop had no effect, so it would measure a resume. In **warm** mode
  this is the expected answer after HOME and counts.
- *top-most instance* — the activity was already on top and Android launched
  nothing (`TotalTime: 0`). Skipped in **every** mode.

Skipped runs are listed separately and excluded from `n` and the stats.

## `perf compare`

```bash
perf start -p com.example.myapp --json > baseline.json
perf start -p com.example.myapp --json > current.json
perf compare baseline.json current.json                    # mean, 5% gate
perf compare baseline.json current.json --metric median --max-regression-pct 10
perf compare base.json cur.json --json                     # machine-readable report
```

`perf start --json` reports are compared on one start metric (`--metric
min|median|mean|max`, default `mean`, in ms). `perf sample --json` reports are
compared per app on `avg_cpu_pct`, `max_pss_kb`, `mah_drained`, `avg_fps` and
`jank_pct`; app names must match. A higher `avg_fps` is an improvement, every
other metric is lower-is-better. The command exits `1` when any metric regresses
past `--max-regression-pct` (default `5`).

```text
start                            mean           1000.000 -> 1100.000   +10.0%  REGRESSED
regression over 5% threshold
```

## Exit codes

| Code | Meaning |
|------|---------|
| `0` | Subcommand completed (or no regression) |
| `1` | `perf compare` found a regression |
| `2` | Error (bad arguments, no device, package not installed, `adb` failure…) |

## Development

```bash
cargo test          # unit/CLI tests, no device needed
cargo clippy
cargo build --release
```

Source layout: `main.rs` (global CLI), `compare.rs`, `sample/` (`mod.rs` loop, `parse.rs`,
`output.rs`), `start/` (`mod.rs`, `parse.rs`, `run.rs`, `stats.rs`,
`output.rs`). The measurement/sampling loops need a live device; parser,
statistics, CSV/JSON and CLI contract tests run without one.

`perf sample` and `perf start` replace the former `perfpoll` and `startperf`
binaries.

## License

MIT — see [LICENSE](LICENSE).
