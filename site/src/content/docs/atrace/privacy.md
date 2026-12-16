---
title: atrace privacy policy
description: "How atrace captures and stores Android system traces."
sidebar:
  hidden: true
---

**Effective date:** 16 December 2026

`atrace` is a command-line Android system-trace capture tool distributed as
part of the `android-tools` project. This policy explains how it handles data
when you run it.

## Data atrace accesses

- an `atrace` trace from the connected device, including process names, thread
  names, timing events, and the categories you enable
- the device serial used to select the target device
- the host output path you choose

Trace files can contain app and process identifiers and may reveal how a
device is used. `atrace` does not read app content.

## Processing and transmission

`atrace` processes the trace locally on your computer. It does not include
telemetry, analytics, advertising, or crash reporting, and it does not send
traces to YoannDev90 or any third party. It communicates only with the local
`adb` server, which talks to your device.

## Storage and retention

`atrace` writes the trace to the host output path you choose and removes its
temporary file from the device after capture. It does not create a database,
cloud copy, or hidden history, and it does not delete or upload the host file.

## Your choices

You choose the device, trace duration, categories, buffer size, and output
path. You can stop the tool at any time, delete the trace file, and revoke adb
access or disconnect the device. Review traces before sharing them.

## Third parties

`atrace` does not share data with third parties. Your device manufacturer,
Android platform, `adb`, and any tool you pipe output to may have their own
privacy practices; this policy does not cover them.

## Changes and contact

Changes to this policy will be published on this page. Questions can be raised
at <https://github.com/YoannDev90/android-tools/issues>.
