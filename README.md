# android-tools

![logstream replaying a captured logcat session](docs/assets/logstream-demo.gif)

*`logstream` replaying a captured session: live search, level filters, crash detection.*

> **Homepage:** https://yoanndev90.github.io/android-tools/

adb-based tools for Android development, written in Rust.

## Quick install

```bash
# Linux / macOS — pick the tools in a selector, installs to ~/.local/bin:
curl -LsSf https://raw.githubusercontent.com/YoannDev90/android-tools/main/install/install.sh | bash
```

```powershell
# Windows — same selector, installs to %LOCALAPPDATA%\android-tools\bin:
irm https://raw.githubusercontent.com/YoannDev90/android-tools/main/install/install.ps1 | iex
```

The same scripts are the updater for what they installed: append
`| bash -s -- update`, and see [Install](#install) for `list`,
`uninstall`, `--all` / `--bin-dir` and every other channel.

<!-- BEGIN:tools-table -->
| Tool | Downloads | Tool | Downloads |
|------|-----------|------|-----------|
| [`android-perf`](src/android-perf/) | ![android-perf](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FYoannDev90%2Fandroid-tools%2Fmain%2Fstats.json&query=$.tools.android-perf.total&label=android-perf&style=for-the-badge) | [`apkctl`](src/apkctl/) | ![apkctl](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FYoannDev90%2Fandroid-tools%2Fmain%2Fstats.json&query=$.tools.apkctl.total&label=apkctl&style=for-the-badge) |
| [`apkscan`](src/apkscan/) | ![apkscan](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FYoannDev90%2Fandroid-tools%2Fmain%2Fstats.json&query=$.tools.apkscan.total&label=apkscan&style=for-the-badge) | [`assetgen`](src/assetgen/) | ![assetgen](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FYoannDev90%2Fandroid-tools%2Fmain%2Fstats.json&query=$.tools.assetgen.total&label=assetgen&style=for-the-badge) |
| [`atrace`](src/atrace/) | ![atrace](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FYoannDev90%2Fandroid-tools%2Fmain%2Fstats.json&query=$.tools.atrace.total&label=atrace&style=for-the-badge) | [`devstate`](src/devstate/) | ![devstate](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FYoannDev90%2Fandroid-tools%2Fmain%2Fstats.json&query=$.tools.devstate.total&label=devstate&style=for-the-badge) |
| [`dp2px`](src/dp2px/) | ![dp2px](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FYoannDev90%2Fandroid-tools%2Fmain%2Fstats.json&query=$.tools.dp2px.total&label=dp2px&style=for-the-badge) | [`iconkit`](src/iconkit/) | ![iconkit](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FYoannDev90%2Fandroid-tools%2Fmain%2Fstats.json&query=$.tools.iconkit.total&label=iconkit&style=for-the-badge) |
| [`layoutlint`](src/layoutlint/) | ![layoutlint](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FYoannDev90%2Fandroid-tools%2Fmain%2Fstats.json&query=$.tools.layoutlint.total&label=layoutlint&style=for-the-badge) | [`logstream`](src/logstream/) | ![logstream](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FYoannDev90%2Fandroid-tools%2Fmain%2Fstats.json&query=$.tools.logstream.total&label=logstream&style=for-the-badge) |
| [`netprof`](src/netprof/) | ![netprof](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FYoannDev90%2Fandroid-tools%2Fmain%2Fstats.json&query=$.tools.netprof.total&label=netprof&style=for-the-badge) | [`resclean`](src/resclean/) | ![resclean](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FYoannDev90%2Fandroid-tools%2Fmain%2Fstats.json&query=$.tools.resclean.total&label=resclean&style=for-the-badge) |
| [`scenediff`](src/scenediff/) | ![scenediff](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FYoannDev90%2Fandroid-tools%2Fmain%2Fstats.json&query=$.tools.scenediff.total&label=scenediff&style=for-the-badge) | [`svg2vd`](src/svg2vd/) | ![svg2vd](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FYoannDev90%2Fandroid-tools%2Fmain%2Fstats.json&query=$.tools.svg2vd.total&label=svg2vd&style=for-the-badge) |
| [`uiflow`](src/uiflow/) | ![uiflow](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FYoannDev90%2Fandroid-tools%2Fmain%2Fstats.json&query=$.tools.uiflow.total&label=uiflow&style=for-the-badge) | [`uitool`](src/uitool/) | ![uitool](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FYoannDev90%2Fandroid-tools%2Fmain%2Fstats.json&query=$.tools.uitool.total&label=uitool&style=for-the-badge) |
<!-- END:tools-table -->

## Requirements

- **Rust**: stable (verified with rustc 1.99)
- **adb**: Android SDK platform-tools in PATH
- **Device**: Connected Android device or emulator with USB debugging authorized

## GitHub Action

The repository root is also a composite action. It downloads the requested
tool from a release and runs it, without installing Rust:

```yaml
- uses: actions/checkout@v7
- uses: YoannDev90/android-tools@v1
  with:
    tool: apkscan
    args: app-release.apk --fail-on-debuggable --fail-on-dangerous
```

```yaml
- uses: YoannDev90/android-tools@v1
  with:
    tool: resclean
    args: . --baseline resclean.txt
```

Inputs:

| Input | Required | Meaning |
| --- | --- | --- |
| `tool` | yes | Crate or binary name: `apkscan`, `resclean`, `scenediff`, `logstream`, `layoutlint`, `uitool`, `perf`, `trace`, `uitest`, and the other CLIs |
| `args` | no | Arguments passed to the tool. Shell-evaluated; quote paths with spaces and never interpolate untrusted PR input |
| `version` | no | Release tag such as `v1.0.1`; defaults to `latest` |
| `directory` | no | Directory to run the tool in; defaults to `.` |

Use the moving `@v1` tag, or pin a commit SHA for stricter supply-chain
control. The `version` input selects the CLI release binary (for example
`v1.0.1`) and defaults to `latest`. The action supports Linux x86_64/aarch64,
macOS x86_64/aarch64, and Windows x86_64. `adbkit` is a library and is not
available through the action.

## MCP server

`android-tools-mcp` exposes `apkscan`, `resclean`, `scenediff`, `layoutlint`,
`devstate` and a bounded logcat capture as read-only MCP tools:

```bash
cargo install android-tools-mcp apkscan resclean scenediff layoutlint devstate
```

```json
{
  "mcpServers": {
    "android-tools": { "command": "android-tools-mcp" }
  }
}
```

It is not a generic adb wrapper: there is no raw `adb shell`, no installs and
no log-buffer clearing. It is installed from crates.io, not by the one-line
installer. See [`src/mcp/README.md`](src/mcp/README.md) for the tool list,
filters and configuration.

## Install

See the per-OS guides:

- [Linux](docs/install-linux.md)
- [macOS](docs/install-macos.md)
- [Windows](docs/install-windows.md)

Replace `apkctl` with any tool from the table above. See
[`RELEASING.md`](RELEASING.md) for the full release and packaging chain.

## Build

```bash
cargo build --release
cargo test --workspace --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```


## Reference

- [Exit codes and JSON output](docs/reference.md)

## License

MIT — see [LICENSE](LICENSE). Each crate folder carries its own copy.
