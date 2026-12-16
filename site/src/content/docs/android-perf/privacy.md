---
title: android-perf privacy policy
description: "How android-perf samples and stores Android app performance data."
sidebar:
  hidden: true
---

**Effective date:** 16 December 2026

`android-perf` is a command-line app-performance profiler distributed as part
of the `android-tools` project. This policy explains how it handles data when
you run it.

## Data android-perf accesses

- app package and component names
- CPU, memory, battery, frame, and launch-time measurements from `dumpsys` and
  `am start`
- the device serial used to select and label the device

These measurements are diagnostic data associated with a device and the apps
you choose to profile. `android-perf` does not read app content.

## Processing and transmission

`android-perf` processes data locally on your computer. It does not include
telemetry, analytics, advertising, or crash reporting, and it does not send
reports to YoannDev90 or any third party. It communicates only with the local
`adb` server, which talks to your device.

## Storage and retention

`android-perf` does not create a database, cloud copy, or hidden history. It
writes CSV or JSON only when you request it or redirect output; those files are
created at the path you choose and remain under your control. It does not
delete or upload your output.

## Your choices

You choose the device, package, sampling options, output format, and output
path. You can stop the tool at any time, delete any file you created, and
revoke adb access or disconnect the device. Review reports before sharing them.

## Third parties

`android-perf` does not share data with third parties. Your device
manufacturer, Android platform, `adb`, and any tool you pipe output to may have
their own privacy practices; this policy does not cover them.

## Changes and contact

Changes to this policy will be published on this page. Questions can be raised
at <https://github.com/YoannDev90/android-tools/issues>.
