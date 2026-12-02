---
name: android-tools-mcp
description: Expose android-tools checks to AI agents over the Model Context Protocol (stdio).
---

# android-tools-mcp

MCP server that turns the CLI checks into six read-only tools.

## Tools

| Tool | Backed by | Device? |
| --- | --- | --- |
| `apk_scan` | `apkscan` | No |
| `resource_scan` | `resclean` | No |
| `screen_diff` | `scenediff` | Optional |
| `layout_lint` | `layoutlint` | Optional |
| `device_state` | `devstate` | Yes |
| `logcat_capture` | `adb logcat` | Yes |

## When to use

- An agent needs structured Android findings without parsing human output.
- The checks should stay read-only: no installs, no raw `adb shell`, no log
  buffer clearing.
- A client (Claude Desktop, an IDE, another agent) speaks MCP over stdio.

## Install

```bash
cargo install android-tools-mcp apkscan resclean scenediff layoutlint devstate
```

## Client config

```json
{
  "mcpServers": {
    "android-tools": { "command": "android-tools-mcp" }
  }
}
```

Set `ANDROID_TOOLS_BIN_DIR` when the CLIs are not next to the server and not
on `PATH`.

## Notes

- CLI-backed tools return `{tool, exit_code, data, stderr?}`; `exit_code: 1`
  is a finding, not an error.
- `logcat_capture` clamps `duration_ms` to 100..30000 and `max_lines` to
  1..5000.
- The server is on crates.io, not in the dist installers or OS packages.
