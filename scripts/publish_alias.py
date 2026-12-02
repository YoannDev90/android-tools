#!/usr/bin/env python3
"""Publish a crate under a free crates.io name without renaming the tool.

`trace` and `uitest` are owned by other crates.io accounts, but their binaries
and release assets are part of the v1 release layout. Copy the crate to a
temporary directory, rename only the package, and publish that copy.
"""

import re
import shutil
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def already_published(name, version):
    url = f"https://crates.io/api/v1/crates/{name}/{version}"
    try:
        with urllib.request.urlopen(url, timeout=30):
            return True
    except urllib.error.HTTPError as exc:
        if exc.code == 404:
            return False
        raise


def alias_manifest(text, old_name, new_name):
    text = re.sub(rf'^name = "{re.escape(old_name)}"$', f'name = "{new_name}"', text, count=1, flags=re.M)
    text = text.replace(
        "repository.workspace = true",
        'repository = "https://github.com/YoannDev90/android-tools"',
    )
    # The copy is outside the workspace, so adbkit must come from crates.io.
    text = text.replace('path = "../adbkit", ', "")
    text = text.replace(', path = "../adbkit"', "")
    return text


def main():
    if len(sys.argv) not in (4, 5) or (len(sys.argv) == 5 and sys.argv[4] != "--dry-run"):
        sys.exit(f"usage: {sys.argv[0]} <source-dir> <alias-name> <version> [--dry-run]")
    source, alias, version = sys.argv[1:4]
    dry_run = len(sys.argv) == 5

    if not dry_run and already_published(alias, version):
        print(f"{alias} {version} already on crates.io — skipping")
        return

    src = ROOT / "src" / source
    with tempfile.TemporaryDirectory(prefix=f"{alias}-") as tmp:
        dst = Path(tmp) / alias
        shutil.copytree(src, dst)
        manifest = dst / "Cargo.toml"
        manifest.write_text(
            alias_manifest(manifest.read_text(encoding="utf-8"), source, alias),
            encoding="utf-8",
        )
        cmd = ["cargo", "publish", "--manifest-path", str(manifest)]
        if dry_run:
            cmd.append("--dry-run")
        subprocess.run(cmd, check=True)


if __name__ == "__main__":
    main()
