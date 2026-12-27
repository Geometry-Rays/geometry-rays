// Copies the ANGLE libraries for the target platform next to the built executable.
// ANGLE is only used on macOS and Windows; Linux uses miniquad's own GLX/EGL path.
use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=angle");
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();

    // Only the files the game actually loads (plus licenses), not the whole download.
    let files: &[&str] = match os.as_str() {
        // libGLESv2 is still needed: miniquad resolves the GL functions from it.
        "macos" => &["libEGL.dylib", "libGLESv2.dylib", "LICENSE"],
        // Shader compiler d3dcompiler_47.dll comes from Windows itself (System32).
        "windows" => &["libEGL.dll", "libGLESv2.dll", "LICENSE"],
        _ => return,
    };

    let src = PathBuf::from("angle").join(format!("{os}-{arch}"));
    if !src.is_dir() {
        println!("cargo:warning=ANGLE not found in {}. Run fetch-angle first.", src.display());
        return;
    }
    // The profile directory is the parent of the "build" directory that holds OUT_DIR.
    // (Its depth differs between Cargo versions.)
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let dest = out
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == "build"))
        .and_then(|p| p.parent())
        .expect("unexpected OUT_DIR layout");
    for name in files {
        let from = src.join(name);
        println!("cargo:rerun-if-changed={}", from.display());
        fs::copy(&from, dest.join(name))
            .unwrap_or_else(|e| panic!("failed to copy {}: {e}", from.display()));
    }
}
