---
title: devstate privacy policy
description: "How devstate reads and reports Android device state."
sidebar:
  hidden: true
---

**Effective date:** 16 December 2026

`devstate` is a command-line device-state snapshot tool distributed as part of
the `android-tools` project. This policy explains how it handles data when you
run it.

## Data devstate accesses

- device build properties, manufacturer, model, Android version, API level,
  and ABI
- battery, memory, storage, screen, thermal, and power state
- the foreground app package
- the device serial used to select and label the device

Device identifiers and the foreground app can be associated with a particular
device or person. `devstate` does not read app content.

## Processing and transmission

`devstate` processes data locally on your computer. It does not include
telemetry, analytics, advertising, or crash reporting, and it does not send
snapshots to YoannDev90 or any third party. It communicates only with the local
`adb` server, which talks to your device.

## Storage and retention

`devstate` does not create a database, cloud copy, or hidden history. Reports
go to standard output unless you redirect them. It does not delete or upload
your output.

## Your choices

You choose the device and output format. You can stop the tool at any time,
delete any file you created, and revoke adb access or disconnect the device.
Review snapshots before sharing them.

## Third parties

`devstate` does not share data with third parties. Your device manufacturer,
Android platform, `adb`, and any tool you pipe output to may have their own
privacy practices; this policy does not cover them.

## Changes and contact

Changes to this policy will be published on this page. Questions can be raised
at <https://github.com/YoannDev90/android-tools/issues>.
