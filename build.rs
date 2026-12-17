// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Bettet das Manifest `res/somika.exe.manifest` in die exe ein. Ohne zusätzliche Bibliothek:
//! der Microsoft-Linker kann das selbst (`/MANIFEST:EMBED /MANIFESTINPUT:`).

fn main() {
    println!("cargo:rerun-if-changed=res/somika.exe.manifest");
    let windows = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    if windows && msvc {
        let pfad = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap())
            .join("res")
            .join("somika.exe.manifest");
        println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}",
            pfad.display()
        );
        // Der Linker soll keinen eigenen UAC-Abschnitt ergänzen: unser Manifest enthält ihn schon.
        println!("cargo:rustc-link-arg-bins=/MANIFESTUAC:NO");
    }
}
