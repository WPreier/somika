# 08 SBOM und Lieferkette

* **Format:** CycloneDX 1.6 (JSON), erfüllt BSI TR-03183-2 (Komponenten mit Name, Version, Lizenz, Hersteller, SHA-512-Hash, Abhängigkeitsbeziehungen).
* **Erzeugung:** ab 0.1.0 automatisch in der CI mit `cargo cyclonedx --format json --spec-version 1.6`, ergänzt um Herstellerangaben; `cargo auditable build` bettet die Abhängigkeitsliste zusätzlich in die exe ein.
* **Ablage:** `sbom/somika-X.Y.Z.cdx.json` im Repository und am Release, versiegelt bei PPC-Seal.
* **Umfang 0.0.1:** noch kein Programm, daher nur Kopfdaten und keine Komponenten: [sbom/somika-0.0.1.cdx.json](../sbom/somika-0.0.1.cdx.json).
* **Geplante Komponenten ab 0.1.0:** `windows`, `windows-core`, `windows-implement`, `windows-interface`, `windows-result`, `windows-strings`, `windows-targets` und plattformabhängig `windows_x86_64_msvc`/`windows_aarch64_msvc` (alle Microsoft, MIT OR Apache-2.0). Werkzeuge im Bau (nicht in der exe): Rust-Toolchain, `cargo-deny`, `cargo-cyclonedx`, `cargo-auditable`.
* **Sorgfaltspflicht für Komponenten (Art. 13 Abs. 5):** Herkunft crates.io mit Prüfsumme in `Cargo.lock`, Lizenzprüfung (`deny.toml`: nur MIT, Apache-2.0, Unicode-3.0), RustSec-Prüfung, Prüfung der Pflege (Microsoft, regelmäßige Releases).
