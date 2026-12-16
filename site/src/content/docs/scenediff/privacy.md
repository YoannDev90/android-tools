---
title: scenediff privacy policy
description: "How scenediff accesses, compares and stores screenshots."
sidebar:
  hidden: true
---

**Effective date:** 16 December 2026

`scenediff` is a command-line screenshot comparison tool distributed as part
of the `android-tools` project. This policy explains how it handles data when
you run it.

## Data scenediff accesses

- screenshots supplied as image files, or captured from a connected device
  with `adb exec-out screencap`
- the pixels, dimensions, and regions of those images
- the device serial used to select the target device for live captures

Screenshots can contain messages, account names, contact details, or other
personal information. `scenediff` does not filter that content.

## Processing and transmission

`scenediff` processes images locally on your computer. It does not include
telemetry, analytics, advertising, or crash reporting, and it does not send
images or reports to YoannDev90 or any third party. It communicates only with
the local `adb` server when capturing from a device.

## Storage and retention

`scenediff` does not create a database, cloud copy, or hidden history. It
writes a diff overlay only when you pass `-o`; the file is created at the path
you choose and remains under your control. Reports go to standard output
unless you redirect them. `scenediff` does not delete or upload your images.

## Your choices

You choose the input images or device, comparison region, threshold, output
format, and overlay path. You can stop the tool at any time, delete any file
you created, and revoke adb access or disconnect the device. Review screenshots
and diff overlays before sharing them.

## Third parties

`scenediff` does not share data with third parties. Your device manufacturer,
Android platform, `adb`, and any tool you pipe output to may have their own
privacy practices; this policy does not cover them.

## Changes and contact

Changes to this policy will be published on this page. Questions can be raised
at <https://github.com/YoannDev90/android-tools/issues>.
