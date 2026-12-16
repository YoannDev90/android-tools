---
title: uitool privacy policy
description: "How uitool accesses, uses and stores Android UI data and screenshots."
sidebar:
  hidden: true
---

**Effective date:** 16 December 2026

`uitool` is a command-line Android UI driver distributed as part of the
`android-tools` project. This policy explains how it handles data when you run
it.

## Data uitool accesses

- UI hierarchy data from `uiautomator dump`: visible text, content
  descriptions, resource IDs, bounds, and clickable state
- screenshots from `adb exec-out screencap`
- the pixel color at a requested screen coordinate
- the device serial used to select the target device
- text you pass to `uitool input`, which is sent to the device

UI text and screenshots can contain messages, account names, contact details,
or other personal information. `uitool` does not filter that content.

## Processing and transmission

`uitool` processes data locally on your computer. It does not include
telemetry, analytics, advertising, or crash reporting, and it does not send
data to YoannDev90 or any third party. It communicates only with the local
`adb` server, which talks to your device.

## Storage and retention

`uitool` does not create a database, cloud copy, or hidden history. When you
use `shot`, `dump --xml`, `dump --json`, or redirect output, files are created
at the path you choose (or the command's default output path) and remain under
your control; `uitool` does not delete or upload them.

## Your choices

You choose the device, command, output format, and output path. You can stop
the tool at any time, delete any file you created, and revoke adb access or
disconnect the device. Review UI dumps and screenshots before sharing them.

## Third parties

`uitool` does not share data with third parties. Your device manufacturer,
Android platform, `adb`, and any tool you pipe output to may have their own
privacy practices; this policy does not cover them.

## Changes and contact

Changes to this policy will be published on this page. Questions can be raised
at <https://github.com/YoannDev90/android-tools/issues>.
