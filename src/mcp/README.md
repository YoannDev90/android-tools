# android-tools-mcp

An MCP server that gives AI agents the opinionated checks from
`android-tools` as structured tools. It is not a generic adb wrapper: there
is no raw `adb shell` escape hatch, and every device tool is read-only.

```bash
# From crates.io, with the CLIs the server drives.
cargo install android-tools-mcp apkscan resclean scenediff layoutlint devstate

# From this repository instead:
cargo build --release -p android-tools-mcp -p apkscan -p resclean -p scenediff -p layoutlint -p devstate
```

The server is published on crates.io, not as a standalone OS package or
installer: on its own it has no checks to run.

## Configure

```json
{
  "mcpServers": {
    "android-tools": {
      "command": "android-tools-mcp"
    }
  }
}
```

The server looks for its sibling binaries in this order:

1. `ANDROID_TOOLS_BIN_DIR`, when set;
2. the directory of the `android-tools-mcp` executable;
3. `PATH`.

If the CLIs live outside the server's directory, set the variable:

```json
{
  "mcpServers": {
    "android-tools": {
      "command": "android-tools-mcp",
      "env": { "ANDROID_TOOLS_BIN_DIR": "/path/to/android-tools/target/release" }
    }
  }
}
```

## Tools

| Tool | Backed by | Device? | What it returns |
|------|-----------|---------|-----------------|
| `apk_scan` | `apkscan` | No | Manifest, permissions, components, size |
| `resource_scan` | `resclean` | No | Dead `res/` resources |
| `screen_diff` | `scenediff` | Optional | Pixel diff, percentage, bounding box |
| `layout_lint` | `layoutlint` | Optional | Touch targets, overlap and label findings |
| `device_state` | `devstate` | Yes | Build, battery, memory, storage, screen, foreground app |
| `logcat_capture` | `adb logcat` | Yes | A bounded, filtered slice of threadtime logs |

Every tool that runs a CLI returns:

```json
{
  "tool": "apkscan",
  "exit_code": 0,
  "data": { "...": "the CLI's --json report" }
}
```

`exit_code: 1` means the underlying check found something (dead resources,
a diff above the threshold, lint findings). It is still a complete report,
not an error. The server also returns stderr when the CLI wrote any.

## Examples

```json
{ "path": "app/build/outputs/apk/release/app-release.apk" }
```

```json
{ "path": "app", "keep": ["layout/activity_.*"] }
```

```json
{ "device": true, "delay_ms": 1000, "threshold": 0.5 }
```

```json
{ "xml": "build/ui.xml", "density": 420, "min_touch": 48 }
```

```json
{ "package": "com.example.app", "duration_ms": 2000, "level": "w", "max_lines": 200 }
```

`logcat_capture` clamps `duration_ms` to 100..30000 and `max_lines` to
1..5000. It never clears the log buffer. `package` is resolved to a pid with
`pidof`; omit it to capture every process.

## Requirements

- Offline tools (`apk_scan`, `resource_scan`, and file-based `screen_diff`
  / `layout_lint`) need no device and no Android SDK.
- Device tools need `adb` in `PATH` and an authorized device or emulator.
- The server is read-only: no installs, no shell commands, no files written
  by the MCP layer.
