---
title: uiflow privacy policy
description: "How uiflow records and stores Android touch flows."
sidebar:
  hidden: true
---

**Effective date:** 16 December 2026

`uiflow` is a command-line touch-flow recorder and replayer distributed as part
of the `android-tools` project. This policy explains how it handles data when
you run it.

## Data uiflow accesses

- touchscreen events from `getevent`, including timestamps, coordinates, and
  event values
- the input device selected for recording
- the device serial used to select the target device
- flow files that you supply when replaying a recording

Touch flows can reveal interaction patterns and may be associated with a
particular device or person. `uiflow` does not inspect app content.

## Processing and transmission

`uiflow` processes events locally on your computer. It does not include
telemetry, analytics, advertising, or crash reporting, and it does not send
flows to YoannDev90 or any third party. It communicates only with the local
`adb` server, which talks to your device.

## Storage and retention

`uiflow` writes a flow only when you use `record`; the JSON file is created at
the path you choose and remains under your control. Replay reads a flow file
that you provide. `uiflow` does not create a database, cloud copy, or hidden
history, and it does not delete or upload your files.

## Your choices

You choose the device, input device, recording duration, and output path. You
can stop the tool at any time, delete any flow file you created, and revoke adb
access or disconnect the device. Review flow files before sharing them.

## Third parties

`uiflow` does not share data with third parties. Your device manufacturer,
Android platform, `adb`, and any tool you pipe output to may have their own
privacy practices; this policy does not cover them.

## Changes and contact

Changes to this policy will be published on this page. Questions can be raised
at <https://github.com/YoannDev90/android-tools/issues>.
