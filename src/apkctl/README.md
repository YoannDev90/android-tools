# apkctl

App lifecycle over adb — install APKs, grant permissions, clear data,
restart, kill, uninstall, open deep links — on one device or every
connected one.

The actions IntelliJ's [adb-idea](https://github.com/pbreault/adb-idea)
plugin puts behind a click, as a CLI: `apkctl kill com.foo` between two
tests, `apkctl --all clear-data com.foo` before a demo across the whole
device pool, `apkctl open myapp://detail/7` to poke a deep link. Most
actions are one `adb shell` command; `install` and `install-multiple`
stream APKs from this machine through host-side `adb install`.

## Requirements

- `adb` (Android SDK platform-tools) in `PATH`
- A connected device/emulator with USB debugging authorized

## Install

```bash
cargo install --path .        # from this folder
# or, from the repository root:
cargo install --path src/apkctl
```

## Usage

```bash
apkctl install app-debug.apk              # adb install
apkctl install-multiple base.apk split.config.arm64_v8a.apk
apkctl grant com.example.app android.permission.CAMERA
apkctl revoke com.example.app android.permission.CAMERA
apkctl wait-boot --timeout 120           # sys.boot_completed == 1
apkctl kill com.example.app               # force-stop (not running = OK)
apkctl clear-data com.example.app         # pm clear: data + cache
apkctl clear-cache com.example.app        # pm clear --cache-only (API 33+)
apkctl clear-cache --global               # trim every app's cache
apkctl restart com.example.app            # force-stop + relaunch, launcher resolved
apkctl uninstall com.example.app          # pm uninstall
apkctl settings com.example.app           # open App info in Settings
apkctl open 'myapp://detail/7'            # am start -a VIEW -d

apkctl --all kill com.example.app         # every connected device
apkctl -s SERIAL1 -s SERIAL2 restart com.example.app

apkctl --json --all kill com.example.app  # one report object, machine-readable
```

| Subcommand | Device command | Notes |
|------------|----------------|-------|
| `install <apk>` | host `adb install` | flags: `-r`, `-d`, `-g`, `-t`, `--user` |
| `install-multiple <apk>...` | host `adb install-multiple` | split APK sets |
| `grant <pkg> <permission>` | `pm grant <pkg> <permission>` | runtime permissions |
| `revoke <pkg> <permission>` | `pm revoke <pkg> <permission>` | runtime permissions |
| `wait-boot` | `getprop sys.boot_completed` poll | `--timeout` seconds, default 120 |
| `clear-data <pkg>` | `pm clear <pkg>` | wipes data **and** cache |
| `clear-cache <pkg>` | `pm clear --cache-only <pkg>` | per-app cache; API 33+, `run-as` fallback |
| `clear-cache --global` | `pm trim-caches 128G` | every app's cache, device-wide |
| `kill <pkg>` | `am force-stop <pkg>` | not running is a success |
| `restart <pkg>` | `force-stop` + `am start -n <launcher>` | launcher resolved at run time |
| `uninstall <pkg>` | `pm uninstall <pkg>` | permanent, no `-k`/`--user` |
| `settings <pkg>` | `am start -a APPLICATION_DETAILS_SETTINGS -d package:<pkg>` | App info page |
| `open <uri>` | `am start -a VIEW -d '<uri>'` | URI single-quoted for the device shell |

Output is one line per device; with several devices each line is
prefixed `[serial]`. A device that fails gets its error line on stderr
and the run still continues on the others — the exit code is 1 if **any**
device failed, 0 only when all succeeded.

With `--json`, stdout is a single pretty-printed report instead:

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

`target` is `*` for `clear-cache --global`. The exit code is unchanged,
so `--json` can be used in CI without parsing text. See
[the reference](../../docs/reference.md#apkctl---json) for the exact contract.

### Notes

- Package names, permission names and URIs are **validated, never interpolated**: `;`,
  spaces, quotes and a leading `-` are rejected before anything reaches
  the device shell (adb joins `adb shell` argv with spaces, unescaped).
- `install` and `install-multiple` pass each APK path as its own argv
  entry, so spaces in paths are safe. Success requires the literal
  `Success` line, not just exit code 0 (older platform-tools can exit 0
  after a failed install).
- `restart` resolves the launcher activity at run time
  (`cmd package resolve-activity`) — it is whatever the installed build
  declares, not a hardcoded `.MainActivity`.
- `kill` on an app that is not running succeeds: `am force-stop` is
  idempotent, which is what makes it usable as a test fixture teardown.
- `clear-cache` uses `pm clear --cache-only <pkg>`, the only per-package
  cache clear the shell exposes (Android 13 / API 33+). If it fails or
  stalls (seen on some HyperOS/MIUI builds), `apkctl` falls back to
  `run-as <pkg> rm -rf cache code_cache` for debuggable apps. On older
  releases with a non-debuggable app there is no shell command that
  clears only that app's cache: the error points at
  `apkctl settings <pkg>`, where the cache can be cleared by hand.
  `--global` runs `pm trim-caches 128G` and is device-wide, not per-app.
- Every device command has a 10s deadline: a stalled `adb shell`
  becomes an error on that device, never a CLI that never returns.
- `settings` opens the App info page — the manual route to the cache
  button, and what accessibility automation drives on-device.

## Development

```bash
cargo test          # pure command building — no device needed
cargo clippy
cargo build --release
```

Source layout: `main.rs` (CLI, per-device fan-out and exit code),
`cmds.rs` (pure command construction and output lines). Depends on
[`adbkit`](../adbkit/) for device listing, launcher resolution and the
`adb shell` wrappers.

## License

MIT — see [LICENSE](LICENSE).
