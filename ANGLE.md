# Geometry Rays on ANGLE

| OS      | Path                                   |
|---------|----------------------------------------|
| macOS   | OpenGL ES 3 -> ANGLE -> Metal          |
| Windows | OpenGL ES 3 -> ANGLE -> Direct3D 11    |
| Linux   | Not ANGLE: miniquad's own GLX/EGL path  |

ANGLE builds come from kivy/angle-builder (`chromium-7151_rev2`). Windows uses ANGLE's
Direct3D 11 backend. DirectX 12 is not available: the D3D11on12 attribute
(`EGL_PLATFORM_ANGLE_D3D11ON12_ANGLE`, 0x3488) is rejected by this build, and it doesn't
advertise the `EGL_ANGLE_platform_angle_d3d11on12` extension.

## Setup

1. Copy your `Resources/` folder into this directory (it was not in the source archive).
2. Clone with submodules (`git clone --recurse-submodules`, or `git submodule update --init`)
   so `vendor/miniquad` is present.
3. Download ANGLE (one time):
   - macOS (arm64 and x64, needed for the universal build): `./fetch-angle.sh`
   - Windows (PowerShell, x64 and arm64): `powershell -ExecutionPolicy Bypass -File .\fetch-angle.ps1`
4. `cargo run --release`

macOS release builds: `./build-release.sh` builds arm64 and x86_64 and combines them with `lipo`.

## Checking the backend

The terminal prints a `Renderer:` line at startup. It should start with `ANGLE (` and mention
Metal or Direct3D11.
There is no fallback to native OpenGL: if ANGLE fails, the game exits with an error.

## Test on each OS

Resize, F11 fullscreen, moving between monitors with different scaling (especially Retina),
text, and frame pacing.

## Shipping

Only the libraries the game loads are copied (`build.rs`): on macOS `libEGL.dylib` and
`libGLESv2.dylib`; on Windows `libEGL.dll` and `libGLESv2.dll`, plus
the license files. `build-release.sh` combines the macOS ones into universal libraries with
`lipo`. In a macOS `.app`, put the dylibs in `Contents/Frameworks` and sign them with the app.

## What changed

- `vendor/miniquad/`: git submodule of https://github.com/not-fl3/miniquad at the 0.4.11
  release (`4f13d4a`), with one commit on top (branch `geometry-rays-angle`) that adds
  `src/native/angle.rs` and switches the macOS and Windows backends to it. Linux is upstream.
- `Cargo.toml`: `[patch.crates-io]` entry
- `build.rs`, `fetch-angle.sh`, `fetch-angle.ps1`: new (Windows fetches x64 and arm64)
- `build-release.sh`: macOS universal build, copies ANGLE
- `.github/workflows/package-build.yml`: packages macOS (universal) and Windows builds with ANGLE

Your game source under `src/` is unchanged. Don't set `apple_gfx_api` to `Metal`; that
selects miniquad's own Metal renderer and skips ANGLE.
