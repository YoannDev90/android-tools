---
title: layoutlint privacy policy
description: "How layoutlint accesses and stores Android UI hierarchy data."
sidebar:
  hidden: true
---

**Effective date:** 16 December 2026

`layoutlint` is a command-line UI hierarchy linter distributed as part of the
`android-tools` project. This policy explains how it handles data when you run
it.

## Data layoutlint accesses

- a `uiautomator` XML dump, either read from a file or captured from a device
- visible text, content descriptions, resource IDs, bounds, and clickable state
  from that dump
- the device serial used to select the target device
- screen density when running against a device

UI hierarchy text can contain messages, account names, contact details, or
other personal information. `layoutlint` does not filter that content.

## Processing and transmission

`layoutlint` processes data locally on your computer. It does not include
telemetry, analytics, advertising, or crash reporting, and it does not send
data to YoannDev90 or any third party. It communicates only with the local
`adb` server, which talks to your device.

## Storage and retention

`layoutlint` does not create a database, cloud copy, or hidden history. Reports
go to standard output unless you redirect them. If you use `--write-baseline`,
the baseline file is created at the path you choose and remains under your
control; `layoutlint` does not delete or upload it.

## Your choices

You choose the dump source, device, output format, and baseline path. You can
stop the tool at any time, delete any file you created, and revoke adb access
or disconnect the device. Review dumps and reports before sharing them.

## Third parties

`layoutlint` does not share data with third parties. Your device manufacturer,
Android platform, `adb`, and any tool you pipe output to may have their own
privacy practices; this policy does not cover them.

## Changes and contact

Changes to this policy will be published on this page. Questions can be raised
at <https://github.com/YoannDev90/android-tools/issues>.
