---
name: apkctl
description: App lifecycle over adb — install APKs, grant permissions, clear data, restart, kill, uninstall, open deep links — on one device or every connected one.
---

# apkctl

App lifecycle over adb — install APKs, grant permissions, clear data, restart, kill, uninstall, open deep links — on one device or every connected one.

## When to use

- Reach for `apkctl` when its dedicated purpose matches the task (see description above).
- Prefer it over hand-rolled adb/shell commands for the features it wraps.

## Common commands

```bash
apkctl install app-debug.apk              # host-side adb install
apkctl install-multiple base.apk split.config.arm64_v8a.apk
apkctl install app-release.apk -r -g      # reinstall + grant runtime permissions
apkctl grant com.example.app android.permission.CAMERA
apkctl revoke com.example.app android.permission.CAMERA
apkctl wait-boot --timeout 120           # framework boot complete
apkctl kill com.example.app               # force-stop (not running = OK)
apkctl clear-data com.example.app         # pm clear: data + cache
apkctl clear-cache com.example.app        # pm clear --cache-only (API 33+)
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
| `install-multiple <apk>...` | host `adb install-multiple` | split APKs |
| `grant <pkg> <perm>` | `pm grant <pkg> <perm>` | runtime permission |
| `revoke <pkg> <perm>` | `pm revoke <pkg> <perm>` | runtime permission |
| `wait-boot` | `getprop sys.boot_completed` | poll until 1 or timeout |
| `clear-data <pkg>` | `pm clear <pkg>` | wipes data **and** cache |
| `clear-cache <pkg>` | `pm clear --cache-only <pkg>` | per-app cache; API 33+, `run-as` fallback |
| `kill <pkg>` | `am force-stop <pkg>` | not running is a success |
| `restart <pkg>` | `force-stop` + `am start -n <launcher>` | launcher resolved at run time |
| `uninstall <pkg>` | `pm uninstall <pkg>` | permanent, no `-k`/`--user` |
| `settings <pkg>` | `am start -a APPLICATION_DETAILS_SETTINGS -d package:<pkg>` | App info page |
| `open <uri>` | `am start -a VIEW -d '<uri>'` | URI single-quoted for the device shell |

Output is one line per device; with several devices each line is
prefixed `[serial]`. A device that fails gets its error line on stderr
and the run still continues on the others — the exit code is 1 if **any**
device failed, 0 only when all succeeded.

`--json` prints one report object (`action`, `target`, `ok`, `results`),
with `detail` on success and `error` on failure. Exit codes do not change.

### Notes

- Package names, permission names and URIs are **validated, never interpolated**: `;`,
  spaces, quotes and a leading `-` are rejected before anything reaches
  the device shell (adb joins `adb shell` argv with spaces, unescaped).
- `restart` resolves the launcher activity at run time
  (`cmd package resolve-activity`) — it is whatever the installed build
  declares, not a hardcoded `.MainActivity`.
- `kill` on an app that is not running succeeds: `am force-stop` is
  idempotent, which is what makes it usable as a test fixture teardown.
- `clear-cache` uses `pm clear --cache-only <pkg>` (API 33+). If it fails
  or stalls (seen on some HyperOS/MIUI builds), it falls back to
  `run-as <pkg> rm -rf cache code_cache` for debuggable apps. On older
  releases with a non-debuggable app there is no per-app shell command;
  the error points at `apkctl settings <pkg>`. `--global` runs
  `pm trim-caches 128G` and is device-wide.
- Every device command has a 10s deadline: a stalled `adb shell`
  becomes an error on that device, never a CLI that never returns.
- `settings` opens the App info page — the manual route to the cache
  button, and what accessibility automation drives on-device.

## Notes

- Run `apkctl --help` for the full option list.
- Device-touching commands need `adb` on PATH and an authorized device unless noted.
