#!/usr/bin/env bash
# Downloads ANGLE for macOS (arm64 and x64) from kivy/angle-builder (chromium-7151_rev2).
# Both architectures are needed so build-release.sh can make a universal binary.
set -euo pipefail
cd "$(dirname "$0")"
TAG=chromium-7151_rev2
[[ $(uname -s) == Darwin ]] || { echo "fetch-angle.sh is for macOS only (Windows: fetch-angle.ps1)"; exit 1; }

fetch() { # <archive suffix> <output dir> <sha256>
  local NAME=$1 OUT=$2 SHA=$3
  local TMP; TMP=$(mktemp -d); trap 'rm -rf "$TMP"' RETURN
  curl -fL -o "$TMP/a.tar.gz" "https://github.com/kivy/angle-builder/releases/download/$TAG/angle-$NAME.tar.gz"
  local GOT; GOT=$(shasum -a 256 "$TMP/a.tar.gz")
  [ "${GOT%% *}" = "$SHA" ] || { echo "Checksum mismatch for $NAME"; exit 1; }
  mkdir -p "angle/$OUT"
  tar -xzf "$TMP/a.tar.gz" -C "angle/$OUT" ./libEGL.dylib ./libGLESv2.dylib ./LICENSE
  echo "ANGLE installed in angle/$OUT"
}

fetch macos-arm64 macos-aarch64 2d6a26c839121752c4e4a01131ddc9a28a5bac01a1765efd893061f3a3799643
fetch macos-x64   macos-x86_64  0bf6175f4b3b5672db329f01bb64fe2aa982f5428936c3d46546963915bd80e2
