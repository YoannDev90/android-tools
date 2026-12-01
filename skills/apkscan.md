---
name: apkscan
description: Audit an APK offline — manifest, permissions, components and size — without adb or the Android SDK.
---

# apkscan

Static APK audit on the host.

## Common commands

```bash
apkscan app.apk
apkscan app.apk --json
apkscan app.apk --fail-on-debuggable --fail-on-dangerous
apkscan app.apk --require-permission android.permission.INTERNET
```

## When to use

- Check a release APK for `debuggable`, dangerous permissions and exported components.
- Size review: find the largest entries in an APK.
- CI gate before publishing.

## Notes

- No device or adb needed; only the APK file.
- `--json` is stable enough for scripts; gate failures appear in `failures`.
- Labels stored as resource references are reported as `@0x...`, not resolved.
- ZIP64 APKs are rejected; split APKs must be passed one by one.
