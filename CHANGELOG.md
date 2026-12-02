# Changelog

All notable changes to this workspace. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions are the
crate versions in `Cargo.toml`.

## [Unreleased]

## [1.0.1] - 2026-12-02

### Changed

- Renamed the `trace` crate/tool to `atrace` and `uitest` to `uiflow`
  because the original names belong to other crates.io accounts. The
  binaries remain `trace` and `uitest`.

### Fixed

- Download stats now match GitHub release assets by full tool prefix, so
  hyphenated tools such as `android-perf` are counted correctly.


## [1.0.0] - 2026-12-01

### Added

- `trace`: capture an atrace trace from the device with validated
  categories, duration/buffer controls, `--dry-run` and `--list`.
- `netprof`: sample `/proc/net/dev` and report rx/tx throughput with
  per-sample JSON, averages and peaks.
- `resclean` and `layoutlint`: `--write-baseline` / `--baseline` accept
  known findings so CI only fails on new ones.
- `apkscan`: offline APK audit (AXML manifest, permissions, components,
  size) with JSON output and CI gates for debuggable/dangerous permissions.
- `perf compare`: regression gate over `perf start`/`perf sample` JSON,
  with a configurable percentage threshold and JSON output.
- `uitest`: record raw touchscreen events with `getevent -t`, save a JSON
  flow, and replay it with `sendevent`; `--dry-run` and `--scale` included.
- `devstate`: one-shot read-only device snapshot (build, battery, memory,
  storage, screen, foreground app, thermal state) with `--json` and `--all`.
- `apkctl install`, `install-multiple`, `grant`, `revoke`, and `wait-boot`; install
  supports reinstall, downgrade, grant-all, test-only, and per-user flags.
- `apkctl --json`: one report for the whole run, with per-device `detail`
  or `error` fields.
- `uitool dump --json` and `uitool find --json`: hierarchy nodes as
  machine-readable objects; `find` still exits 1 with an empty report when
  nothing matches.
- `logstream --file <path|->` and `--fail-on-crash`: replay saved
  `logcat -v threadtime` logs or stdin, and fail CI on
  `AndroidRuntime FATAL EXCEPTION`.
- `uitool dump --xml <path>`: save the raw hierarchy for
  `layoutlint --xml`.
- `docs/reference.md`: exit-code contracts and JSON shapes.
- Contract tests for `apkctl`/`uitool` argument parsing, exit codes, and
  the documented JSON outputs.
- Issue/PR templates, `SECURITY.md`, and CI linting for workflows and
  installer scripts.

### Changed

- `perfpoll` and `startperf` are now `perf sample` and `perf start` in one
  binary. The crate is `android-perf` because `perf` is already taken on
  crates.io; the installed command is `perf`. Errors exit `2` for both
  subcommands.
- `apkctl clear-cache` uses `pm clear --cache-only` (API 33+), with a
  `run-as` fallback for debuggable apps; `--global` runs
  `pm trim-caches 128G`.
- `logstream` JSON `level` is the lowercase name
  (`verbose` … `fatal`), matching the documented contract.
- CI checks that `install/` is regenerated before merging.

### Fixed

- `svg2vd` no longer claims dashed strokes are preserved; dash patterns
  are reported and drawn solid.
- Stale `apkctl` skill notes still described the old
  `pm trim-caches 0 <pkg>` cache command.

## [0.1.0] - 2026-12-01

- Initial workspace: `adbkit` and the adb-based CLI tools.
