# Security policy

## Supported versions

Security fixes land on `main` and in the next release. Older tags and forks
are not maintained.

## Reporting a vulnerability

Use GitHub's private vulnerability reporting: open the repository's
**Security** tab and choose **Report a vulnerability**. Do not open a public
issue for a suspected vulnerability.

Include:

- the affected tool and version/commit,
- the command or input that triggers it,
- the impact you expect (command injection, path traversal, data exposure,
  denial of service),
- a minimal reproduction, with tokens, package names, and device serials
  redacted.

You will get an acknowledgement and a status update on the private advisory.
Please give a reasonable window to ship a fix before public disclosure.

## Scope

These tools shell out to `adb` and the device shell, read Android project
files, and write generated XML/images. The most relevant classes are:

- package/URI/component injection through `adb shell` argv,
- path traversal or overwriting files outside the requested output path,
- unsafe archive or installer handling in `install/`,
- secrets or personal data leaked in logs, JSON output, or error messages.

Out of scope: vulnerabilities in `adb`, Android itself, the connected
device, or third-party registries. Report those upstream.

## Handling secrets

Never paste tokens, keystore passwords, signing keys, or full device dumps
into an issue, PR, or advisory. Redact them; a maintainer can request a
private upload if the details are essential.
