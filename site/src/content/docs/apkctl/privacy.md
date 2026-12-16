---
title: apkctl privacy policy
description: "How apkctl sends app lifecycle commands to Android devices."
sidebar:
  hidden: true
---

**Effective date:** 16 December 2026

`apkctl` is a command-line app-lifecycle tool distributed as part of the
`android-tools` project. This policy explains how it handles data when you run
it.

## Data apkctl accesses

- APK file paths that you pass to `install`
- app package names, permission names, and deep-link URIs you provide
- command results and the device serial used to select and label each device

`apkctl` sends commands to the device, including actions that can clear app
data or uninstall an app. It does not read app content.

## Processing and transmission

`apkctl` processes commands locally on your computer. It does not include
telemetry, analytics, advertising, or crash reporting, and it does not send
data to YoannDev90 or any third party. It communicates only with the local
`adb` server, which talks to your device.

## Storage and retention

`apkctl` does not create a database, cloud copy, or hidden history. Reports go
to standard output unless you redirect them. It does not delete or upload your
APK files.

## Your choices

You choose the device, package, permission, URI, and command. `clear-data` and
`uninstall` are destructive device actions and run only when you request them.
You can stop the tool at any time, delete any file you created, and revoke adb
access or disconnect the device. Review reports before sharing them.

## Third parties

`apkctl` does not share data with third parties. Your device manufacturer,
Android platform, `adb`, and any tool you pipe output to may have their own
privacy practices; this policy does not cover them.

## Changes and contact

Changes to this policy will be published on this page. Questions can be raised
at <https://github.com/YoannDev90/android-tools/issues>.
