#!/bin/bash
set -euo pipefail

echo Deleting old builds
cargo clean

echo Building...
if [[ $(uname -s) == Darwin ]]; then
  # Universal (arm64 + x86_64) binary; ANGLE dylibs are combined the same way below.
  rustup target add aarch64-apple-darwin x86_64-apple-darwin
  cargo build --release --target aarch64-apple-darwin
  cargo build --release --target x86_64-apple-darwin
else
  cargo build --release
fi

echo Creating folders
rm -rf Geometry-Rays
mkdir Geometry-Rays

echo Copying executable
if [[ $(uname -s) == Darwin ]]; then
  lipo -create -output ./Geometry-Rays/geometry-rays-fyre \
    ./target/aarch64-apple-darwin/release/geometry-rays-fyre \
    ./target/x86_64-apple-darwin/release/geometry-rays-fyre
else
  cp ./target/release/geometry-rays-fyre ./Geometry-Rays
fi

echo Copying required folders
cp -r ./Resources ./Geometry-Rays

if [[ $(uname -s) == Darwin ]]; then
  echo Creating universal ANGLE libraries
  for lib in libEGL.dylib libGLESv2.dylib; do
    lipo -create -output "./Geometry-Rays/$lib" \
      "./angle/macos-aarch64/$lib" "./angle/macos-x86_64/$lib"
  done
  cp ./angle/macos-aarch64/LICENSE ./Geometry-Rays/
fi
