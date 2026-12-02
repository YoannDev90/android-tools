#!/usr/bin/env bash
set -euo pipefail

die() {
  echo "::error::$*" >&2
  exit 1
}

tool="${INPUT_TOOL:-}"
version="${INPUT_VERSION:-latest}"
repo="${ACTION_REPO:-YoannDev90/android-tools}"

[[ -n "$tool" ]] || die "input 'tool' is required"

# Accept either the crate name or the installed binary name.
case "$tool" in
  android-perf | perf)
    crate="android-perf"
    binary="perf"
    ;;
  atrace | trace)
    crate="atrace"
    binary="trace"
    ;;
  uiflow | uitest)
    crate="uiflow"
    binary="uitest"
    ;;
  adbkit)
    die "adbkit is a library, not a CLI; use 'cargo add adbkit' instead"
    ;;
  apkctl | apkscan | assetgen | devstate | dp2px | iconkit | layoutlint | logstream | netprof | resclean | scenediff | svg2vd | uitool)
    crate="$tool"
    binary="$tool"
    ;;
  *)
    die "unknown tool '$tool'; expected one of: apkctl, apkscan, assetgen, atrace, devstate, dp2px, iconkit, layoutlint, logstream, netprof, perf, resclean, scenediff, svg2vd, uiflow, uitool"
    ;;
esac

if [[ "$version" != "latest" ]]; then
  [[ "$version" =~ ^v?[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "version must be 'latest' or a tag like v1.0.1"
  version="v${version#v}"
fi

case "${RUNNER_OS:-$(uname -s)}" in
  Linux)
    target_os="unknown-linux-musl"
    archive="tar.xz"
    ;;
  macOS | Darwin)
    target_os="apple-darwin"
    archive="tar.xz"
    ;;
  Windows | MINGW* | MSYS* | CYGWIN*)
    target_os="pc-windows-msvc"
    archive="zip"
    ;;
  *)
    die "unsupported runner OS: ${RUNNER_OS:-$(uname -s)}"
    ;;
esac

case "${RUNNER_ARCH:-$(uname -m)}" in
  X64 | x86_64 | amd64)
    target_arch="x86_64"
    ;;
  ARM64 | aarch64 | arm64)
    target_arch="aarch64"
    ;;
  *)
    die "unsupported runner architecture: ${RUNNER_ARCH:-$(uname -m)}"
    ;;
esac

if [[ "$target_os" == "pc-windows-msvc" && "$target_arch" != "x86_64" ]]; then
  die "Windows arm64 binaries are not published"
fi

asset="${crate}-${target_arch}-${target_os}.${archive}"
if [[ "$version" == "latest" ]]; then
  base_url="https://github.com/${repo}/releases/latest/download"
else
  base_url="https://github.com/${repo}/releases/download/${version}"
fi

tmp="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/android-tools-action"
rm -rf "$tmp"
mkdir -p "$tmp/extract"
trap 'rm -rf "$tmp"' EXIT

echo "Downloading ${asset} from ${base_url}"
curl -fsSL "${base_url}/${asset}" -o "${tmp}/${asset}"
curl -fsSL "${base_url}/${asset}.sha256" -o "${tmp}/${asset}.sha256"

if command -v sha256sum >/dev/null 2>&1; then
  (cd "$tmp" && sha256sum -c "${asset}.sha256")
elif command -v shasum >/dev/null 2>&1; then
  (cd "$tmp" && shasum -a 256 -c "${asset}.sha256")
else
  echo "::warning::No sha256sum or shasum found; skipping checksum verification"
fi

case "$archive" in
  zip)
    if command -v unzip >/dev/null 2>&1; then
      unzip -q "${tmp}/${asset}" -d "${tmp}/extract"
    else
      powershell -NoProfile -Command "Expand-Archive -LiteralPath '$(cygpath -w "${tmp}/${asset}")' -DestinationPath '$(cygpath -w "${tmp}/extract")' -Force"
    fi
    binary_name="${binary}.exe"
    ;;
  tar.xz)
    tar -xJf "${tmp}/${asset}" -C "${tmp}/extract"
    binary_name="$binary"
    ;;
esac

binary_path=$(find "${tmp}/extract" -type f -name "$binary_name" | head -n 1)
[[ -n "$binary_path" ]] || die "could not find ${binary_name} in ${asset}"

bin_dir="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/android-tools-bin"
mkdir -p "$bin_dir"
cp "$binary_path" "${bin_dir}/${binary_name}"
chmod +x "${bin_dir}/${binary_name}"

if [[ -n "${GITHUB_PATH:-}" ]]; then
  echo "$bin_dir" >> "$GITHUB_PATH"
fi
if [[ -n "${GITHUB_OUTPUT:-}" ]]; then
  {
    echo "binary=$binary"
    echo "path=${bin_dir}/${binary_name}"
  } >> "$GITHUB_OUTPUT"
fi

"${bin_dir}/${binary_name}" --version || true
echo "Installed ${tool} (${version}) at ${bin_dir}/${binary_name}"
