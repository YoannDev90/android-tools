# netprof

Sample network throughput on the connected Android device.

```bash
netprof                                  # 10 s at 1 s intervals, auto interface
netprof --interface wlan0 --duration 30
netprof --interval-ms 250 --duration 5 --json
netprof --dry-run                        # show the read command
```

## What it reads

`/proc/net/dev` exposes per-interface byte counters. `netprof` reads it
once, then every `--interval-ms`, and turns consecutive counter samples
into rates.

Auto-selection prefers `wlan0`, `rmnet_data0`, `eth0`, then `radio0`, and
falls back to the first non-loopback interface.

## Output

Text:

```text
wlan0 over 10.0s (11 samples)
rx: 1.2 MiB total, 120.0 KiB/s average, 2.0 MiB/s peak
tx: 200.0 KiB total, 20.0 KiB/s average, 300.0 KiB/s peak
```

`--json`:

```json
{
  "interface": "wlan0",
  "duration_ms": 10000,
  "samples": [
    {"elapsed_ms": 0, "rx_bytes": 0, "tx_bytes": 0, "rx_bps": 0.0, "tx_bps": 0.0}
  ],
  "rx_total": 123456,
  "tx_total": 12345,
  "rx_bps": 12345.6,
  "tx_bps": 1234.5,
  "rx_peak_bps": 234567.0,
  "tx_peak_bps": 34567.0
}
```

## Scope

This is interface-level traffic, not per-application usage. A per-app
breakdown would require parsing `dumpsys netstats`; `netprof` deliberately
keeps the read cheap and predictable.

## Requirements

`adb` on PATH and an authorized device/emulator.

## License

MIT — see [LICENSE](LICENSE).
