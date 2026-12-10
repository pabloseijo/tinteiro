#!/bin/bash
# Installs the latest Tinteiro release on macOS (Apple Silicon):
#   curl -fsSL https://raw.githubusercontent.com/pabloseijo/tinteiro/main/install.sh | bash
# curl does not quarantine what it downloads, so the unsigned app opens without a Gatekeeper prompt.
set -euo pipefail

repo="pabloseijo/tinteiro"
[ "$(uname -s)" = Darwin ] || { echo "This installer is for macOS." >&2; exit 1; }
[ "$(uname -m)" = arm64 ] || { echo "Tinteiro for macOS needs Apple Silicon." >&2; exit 1; }

latest=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$repo/releases/latest")
tag=${latest##*/}
dmg="Tinteiro_${tag#v}_aarch64.dmg"
work=$(mktemp -d)
mount="$work/mount"
trap 'hdiutil detach -quiet "$mount" 2>/dev/null || true; rm -rf "$work"' EXIT

echo "Downloading Tinteiro $tag…"
curl -fSL --progress-bar -o "$work/$dmg" "https://github.com/$repo/releases/download/$tag/$dmg"
curl -fsSL -o "$work/SHA256SUMS.txt" "https://github.com/$repo/releases/download/$tag/SHA256SUMS.txt"
(cd "$work" && grep " $dmg\$" SHA256SUMS.txt | shasum -a 256 -c -) >/dev/null ||
  { echo "Checksum mismatch: the download is not the published file." >&2; exit 1; }

target=/Applications
[ -w "$target" ] || target="$HOME/Applications"
mkdir -p "$target" "$mount"
hdiutil attach -nobrowse -quiet -mountpoint "$mount" "$work/$dmg"
osascript -e 'quit app "Tinteiro"' 2>/dev/null || true
rm -rf "$target/Tinteiro.app"
ditto "$mount/Tinteiro.app" "$target/Tinteiro.app"
# Releases up to 0.10.4 shipped without a valid bundle signature; sign those ad hoc.
codesign --verify --deep --strict "$target/Tinteiro.app" 2>/dev/null ||
  codesign --force --deep --sign - "$target/Tinteiro.app"

echo "Installed in $target/Tinteiro.app"
open "$target/Tinteiro.app"
