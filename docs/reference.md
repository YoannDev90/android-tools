# Reference

## Exit codes

The workspace has two contracts. Neither is a stable API yet, but scripts
can rely on them today.

### Structured tools

`assetgen`, `iconkit`, `layoutlint`, `perf`, `resclean`, `scenediff`.

| Code | Meaning |
|------|---------|
| `0` | Success — no finding, gate passed, or the run completed |
| `1` | The tool's gate: findings (`layoutlint`, `resclean`) or above threshold (`scenediff`) |
| `2` | Error — bad input, no device, unreadable file, adb failure; also `iconkit` when at least one requested icon was missing |

`--warn-only` on `layoutlint` and `resclean` changes a finding exit `1`
to `0`; it never changes `2`.

### Anyhow tools

`apkctl`, `dp2px`, `logstream`, `svg2vd`, `uitool`.

These return `1` for any failure. There is no separate `2`, so an
expected “no match” (`uitool find`, `uitool wait`) and a runtime error
share exit `1`:

| Code | Meaning |
|------|---------|
| `0` | Success |
| `1` | Any failure, including no match and runtime errors; `logstream --fail-on-crash` also exits 1 when a fatal crash was seen |

`adbkit` is a library and has no binary exit code.

## JSON output

`--json` (or `--json`/`--jsonl` where noted) writes machine-readable output
to stdout. Human summaries and warnings stay on stderr, so a pipe stays
clean. The shapes below are examples; additional fields may be added, so
readers should ignore unknown keys.

### `logstream --json`

One JSON object per line (JSONL), one record per line of logcat. Continuation
lines of a stack trace are folded into the `msg` string with `\n`.

```json
{
  "ts": "2026-03-10T14:22:33.456",
  "ts_ms": 1773152553456,
  "time": "14:22:33.456",
  "pid": 1234,
  "tid": 5678,
  "level": "error",
  "tag": "AndroidRuntime",
  "msg": "FATAL EXCEPTION: main\n\tat com.example.Main.onCreate(Main.kt:42)"
}
```

`ts` is the logcat civil time with millisecond precision (no timezone
suffix), `ts_ms` is the parsed epoch in milliseconds, `time` is the raw
`HH:MM:SS.mmm`, `level` is one of `verbose debug info warn error fatal`,
and `tag`/`msg` are the parsed fields.

### `perf sample --json`

One document at the end of a `perf sample` run.

```json
{
  "serial": "emulator-5554",
  "interval_ms": 1000,
  "duration_s": 30,
  "elapsed_s": 30.1,
  "samples": [
    {
      "t_ms": 0,
      "app": "com.example.app",
      "cpu_pct": null,
      "pss_kb": 174251,
      "battery_pct": 97,
      "mah_cum": 0.1,
      "mah_delta": null,
      "frames": 6,
      "janky": 0,
      "fps": 6.1
    }
  ],
  "summary": [
    {
      "app": "com.example.app",
      "samples": 4,
      "skipped": 0,
      "avg_cpu_pct": 1.7,
      "max_pss_kb": 175180,
      "mah_drained": 0.0,
      "frames": 84,
      "janky": 1,
      "avg_fps": 4.5,
      "jank_pct": 1.2
    }
  ]
}
```

`null` means “not available for that tick”, never a fabricated zero.
`interval_ms` is the effective interval after the 50 ms clamp.

### `perf start --json`

```json
{
  "mode": "cold",
  "package": "com.example.app",
  "component": "com.example.app/.MainActivity",
  "requested_runs": 3,
  "skipped": 1,
  "stats": {
    "n": 2,
    "min": 842,
    "median": 871.0,
    "mean": 871.0,
    "max": 900,
    "stddev": 41.0
  },
  "runs": [
    {
      "run": 1,
      "total_ms": 842,
      "wait_ms": 852,
      "this_ms": null,
      "launch_state": "COLD",
      "brought_to_front": false
    }
  ]
}
```

`skipped` counts runs excluded from the stats; `runs` holds only measured
runs. `wait_ms`, `this_ms`, and `launch_state` are `null` when the release
did not report them.

### `scenediff --json`

```json
{
  "a": "before.png",
  "b": "after.png",
  "width": 1080,
  "height": 2400,
  "compared": 2592000,
  "differing": 25920,
  "percent": 1.0,
  "bbox": [20, 30, 29, 39],
  "out": "diff.png",
  "threshold": 0.5,
  "failed": true
}
```

`bbox` is `[x1, y1, x2, y2]`, inclusive, in compared-image pixels, or
`null` when the images are identical. `percent` is over the compared area.

### `layoutlint --json`

```json
{
  "nodes": 3,
  "density": 440,
  "min_touch": 48,
  "findings": [
    {
      "severity": "warning",
      "rule": "touch-size",
      "message": "target \"Send\" is 36.4x33.5 dp (min 48)",
      "bounds": [800, 1800, 900, 1892]
    }
  ],
  "errors": 0,
  "warnings": 1,
  "failed": true
}
```

`severity` is `error` or `warning`; `rule` is one of `touch-size`,
`overlap`, `unlabeled`, `duplicate-label`; `bounds` is
`[x1, y1, x2, y2]` or `null`. `failed` follows the exit contract and is
`false` under `--warn-only`.

### `resclean --json`

```json
{
  "dead": { "string": ["unused"], "drawable": ["orphan"] },
  "defined": 12,
  "referenced": 10,
  "total": 2,
  "failed": true
}
```

`dead` maps resource kind to sorted resource names. `failed` follows the
exit contract and is `false` under `--warn-only`.


### `apkctl --json`

One document for the whole run, regardless of the number of devices.
`detail` appears on success; `error` appears on failure. Both are omitted
when absent.

```json
{
  "action": "kill",
  "target": "com.example.app",
  "ok": false,
  "results": [
    {"serial": "emulator-5554", "ok": true, "detail": "stopped"},
    {"serial": "R58M12345", "ok": false, "error": "device offline"}
  ]
}
```

`action` is one of `clear-data`, `clear-cache`, `kill`, `restart`,
`uninstall`, `settings`, `open`. `target` is the package or URI, or `*`
for `clear-cache --global`. `ok` is true only when every device succeeded;
the process exit code follows the same rule.

### `uitool --json`

`uitool dump --json` returns the hierarchy as a node array:

```json
{
  "serial": "emulator-5554",
  "count": 1,
  "nodes": [
    {
      "text": "Save",
      "desc": "",
      "id": "com.example:id/save",
      "label": "Save",
      "clickable": true,
      "self_clickable": true,
      "bounds": [800, 1800, 900, 1892],
      "cx": 850,
      "cy": 1846
    }
  ]
}
```

`uitool find --json` uses the same node objects under `matches`, plus the
query:

```json
{
  "serial": "emulator-5554",
  "query": "Save",
  "clickable": true,
  "count": 0,
  "matches": []
}
```

`clickable` is true when the node itself or an ancestor is clickable;
`self_clickable` is the node's own attribute. `bounds`, `cx`, and `cy` are
`null` when Android did not report a position. `find` prints the empty
report before exiting `1`, so scripts can tell “no match” from a device
error (which has no JSON on stdout).
