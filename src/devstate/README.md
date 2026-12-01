# devstate

One read-only snapshot of a connected Android device, without opening
Android Studio.

```bash
devstate
devstate --json
devstate --all --json
devstate -s emulator-5554
```

The human view is a compact dashboard:

```text
emulator-5554
  device      Google Pixel 8
  android     14 (API 34)
  abi         arm64-v8a
  build       userdebug
  battery     82% discharging 31.5°C
  memory      3.1 GiB free / 7.6 GiB
  storage     48.2 GiB free / 118.0 GiB
  screen      1080x2400 @ 440 dpi, awake
  foreground  com.example.app
  thermal     none
  flags       debuggable
```

`--json` prints one object with the same fields. Values the device does
not report are `null`, never fabricated. `--all` prints a JSON array
when combined with `--json`; without it, each device gets its own block.

## Requirements

- `adb` (Android SDK platform-tools) in `PATH`
- A connected device/emulator with USB debugging authorized

## Install

```bash
cargo install --path src/devstate   # from the repository root
# or, once published:
cargo install devstate
```

## Fields

`serial`, `manufacturer`, `model`, `android`, `api`, `abi`,
`build_type`, `battery_pct`, `battery_status`, `battery_temp_c`,
`memory_total_kb`, `memory_available_kb`, `storage_total_kb`,
`storage_available_kb`, `screen_width`, `screen_height`, `density_dpi`,
`foreground`, `screen_awake`, `thermal_status`, `debuggable`, `rooted`.

## Notes

- Read-only: it never changes device state.
- `--all` needs at least one device; `-s` accepts one or more serials.
- `rooted` means the adb shell uid is `0`, not that a `su` binary exists.
- Storage is `/data`, the partition apps usually fill first.
