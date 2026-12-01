# apkscan

Static APK audit — inspect the manifest, permissions, components and size
without a device, `adb`, or the Android SDK.

```bash
apkscan app-release.apk
apkscan app-release.apk --json
apkscan app-release.apk --top 20
apkscan app.apk --fail-on-debuggable
apkscan app.apk --fail-on-dangerous
apkscan app.apk --require-permission android.permission.INTERNET
```

## What it reads

An APK is a ZIP file. `apkscan` reads its central directory, inflates
`AndroidManifest.xml` (stored or deflate), and parses the compiled AXML
string pool, element and typed-attribute chunks. It also records every
entry's uncompressed size.

The report contains:

- package name, version code and name;
- minimum and target SDK, application label, debuggable flag;
- requested permissions, with dangerous runtime permissions marked;
- activities, activity-aliases, services, receivers and providers, including
  `exported` and `permission` attributes;
- `uses-feature` entries;
- APK size and the largest ZIP entries.

## Output

Human output is a compact summary; `--json` emits the same data for CI or a
dashboard:

```json
{
  "file": "app.apk",
  "size_bytes": 1234567,
  "package": "com.example.app",
  "version_code": 42,
  "version_name": "1.2.3",
  "min_sdk": "24",
  "target_sdk": "34",
  "debuggable": false,
  "permissions": ["android.permission.INTERNET"],
  "dangerous_permissions": [],
  "components": [],
  "uses_features": [],
  "entries": [{"name": "classes.dex", "bytes": 900000}],
  "failures": []
}
```

## CI gates

| Flag | Fails when |
|------|------------|
| `--fail-on-debuggable` | `android:debuggable="true"` |
| `--fail-on-dangerous` | a dangerous runtime permission is requested |
| `--require-permission NAME` | `NAME` is absent (repeatable) |

Exit codes: `0` audit passed, `1` a gate failed, `2` the APK could not be
read or parsed. Gate failures are also listed in the JSON `failures` array.

## Install

```bash
cargo install --path src/apkscan   # from the repository root
```

## Limits

- ZIP64 APKs are rejected rather than partially read.
- The manifest is read from the AXML chunks; resources such as a label
  stored as `@0x7f...` are reported by reference, not resolved through
  `resources.arsc`.
- Split APKs are audited one file at a time; pass each APK separately.

## License

MIT — see [LICENSE](LICENSE).
