// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Bettet das Manifest `res/somika.exe.manifest` und (ab 0.0.20) die Versionsressource in die exe
//! ein. Ohne zusätzliche Bibliothek: Der Microsoft-Linker kann beides selbst
//! (`/MANIFEST:EMBED /MANIFESTINPUT:`, `.res`-Datei als Eingabe).

#[path = "src/versionsressource.rs"]
mod versionsressource;

fn main() {
    println!("cargo:rerun-if-changed=res/somika.exe.manifest");
    println!("cargo:rerun-if-changed=src/versionsressource.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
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

        // DLL-Planting (cra/02 R-02, Audit M4-B1): Bibliotheken, die nicht in den KnownDLLs von
        // Windows stehen, würde Windows beim Start zuerst im Ordner der exe suchen (Downloads,
        // USB-Stick). Sie werden deshalb erst bei Bedarf geladen, nach
        // `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` am Anfang von `main`, also nur
        // aus System32. Die übrigen Importe sucht Windows ebenfalls nur in System32
        // (`/DEPENDENTLOADFLAG`). Geprüft von `ci/importe.py` in CI und Release.
        for dll in [
            "mf.dll",
            "mfplat.dll",
            "mfreadwrite.dll",
            "propsys.dll",
            "dwmapi.dll",
            "uxtheme.dll",
            "bcryptprimitives.dll",
        ] {
            println!("cargo:rustc-link-arg-bins=/DELAYLOAD:{dll}");
        }
        println!("cargo:rustc-link-arg-bins=delayimp.lib");
        println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");

        // Versionsressource (Eigenschaften › Details)
        let version = std::env::var("CARGO_PKG_VERSION").unwrap();
        let zahlen = versionsressource::zahlen(&version).expect("Version MAJOR.MINOR.PATCH");
        let info = versionsressource::versionsinfo(
            zahlen,
            &[
                (
                    "CompanyName",
                    "Wolfgang Preier, Penguin Power Communication (PPC)",
                ),
                (
                    "FileDescription",
                    "somika – Sound, Mikrofon und Kamera auf einer Seite",
                ),
                ("FileVersion", &version),
                ("InternalName", "somika"),
                (
                    "LegalCopyright",
                    "© 2026 Wolfgang Preier (PPC). Apache-2.0. Mitautor: Claude (Anthropic)",
                ),
                ("OriginalFilename", "somika.exe"),
                ("ProductName", "somika"),
                ("ProductVersion", &version),
                ("Comments", "https://github.com/WPreier/somika"),
            ],
        );
        let res = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("version.res");
        std::fs::write(&res, versionsressource::res_datei(&info)).expect("version.res schreiben");
        println!("cargo:rustc-link-arg-bins={}", res.display());
    }
}
