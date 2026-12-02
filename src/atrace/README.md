# atrace

Command: `trace`. Install from crates.io with `cargo install atrace`.

Capture an Android `atrace` trace from the connected device and save it on
the host.

```bash
trace                                  # 5 s, default categories, trace.txt
trace --duration 10 --out startup.txt
trace --category sched,gfx --buffer-kb 32768
trace --list                           # known categories
trace --dry-run                        # show the adb commands, no device
```

## What it does

1. Runs `atrace --async_start -b <buffer> <categories>` on the device.
2. Waits `--duration` seconds.
3. Runs `atrace --async_stop -z -b <buffer> -o /data/local/tmp/...`.
4. Reads the file with `adb exec-out cat` and writes `--out` on the host.
5. Removes the remote file.

The output is the `atrace` text format; open it in Perfetto, Catapult, or
`traceview`.

## Options

| Option | Default | Meaning |
|--------|---------|---------|
| `--duration` | `5` | Seconds to record |
| `--buffer-kb` | `16384` | atrace ring buffer in KiB (minimum 256) |
| `--category` | `sched,freq,idle,gfx,view,wm,am,input` | atrace categories; repeatable or comma-separated |
| `--out` | `trace.txt` | Host output file |
| `-s, --serial` | auto | adb serial |
| `--list` | | Print known categories and exit |
| `--dry-run` | | Print commands and exit without a device |

## Requirements

`adb` on PATH and an authorized device/emulator. `atrace` is part of the
platform tools on the device.

## License

MIT — see [LICENSE](LICENSE).
