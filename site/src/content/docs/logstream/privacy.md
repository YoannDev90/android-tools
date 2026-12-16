---
title: logstream privacy policy
description: "How logstream accesses, uses and stores Android log data."
sidebar:
  hidden: true
---

**Effective date:** 16 December 2026

`logstream` is a command-line tool distributed as part of the `android-tools`
project. This policy explains how it handles data when you run it.

## Data logstream accesses

In live mode, `logstream` invokes `adb logcat` against the Android device or
emulator you select and reads the `main`, `system`, and `crash` log buffers.
Log entries can contain:

- app package names, process IDs, and thread IDs
- device and build information
- log messages, tags, and timestamps
- crash messages and stack traces
- text that apps choose to log, which may include account identifiers or other
  personal data

With `--file`, it reads a log file or standard input that you provide. When no
package filter is set, the stream can include logs from every process on the
device.

## Processing and transmission

`logstream` processes log data locally on your computer. It does not include
telemetry, analytics, advertising, or crash reporting, and it does not send log
data to YoannDev90 or any third party. `logstream` itself does not make network
connections; live mode communicates with the local `adb` server, which talks to
your device.

## Storage and retention

`logstream` keeps a bounded ring buffer in memory while it runs (10,000 lines by
default). It does not create a database, cloud copy, or hidden history. If you
use `--out`, redirect output, or use `--file`, the resulting file is created at
the path you choose and remains under your control; `logstream` does not delete
or upload it. TUI search and filter state is kept in memory and is not
persisted. `--clear` asks `adb` to clear the device's logcat buffer and only
runs when you pass that flag.

## Your choices

You choose the device, package, buffers, filters, output mode, and output path.
You can stop the tool at any time, delete any file you created, and revoke adb
access or disconnect the device. Because log data may contain personal
information, review logs before sharing them.

## Third parties

`logstream` does not share data with third parties. Your device manufacturer,
Android platform, `adb`, and any log shipper you pipe output to may have their
own privacy practices; this policy does not cover them.

## Changes and contact

Changes to this policy will be published on this page. Questions can be raised
at <https://github.com/YoannDev90/android-tools/issues>.
