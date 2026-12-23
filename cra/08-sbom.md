> **Deutsch** | [English](en/08-sbom.md)

# 08 SBOM und Lieferkette

* **Format:** CycloneDX 1.6 (JSON), erfüllt BSI TR-03183-2 (Komponenten mit Name, Version, Lizenz, Hersteller, SHA-512-Hash, Abhängigkeitsbeziehungen).
* **Erzeugung:** ab 0.1.0 automatisch in der CI mit `cargo cyclonedx --format json --spec-version 1.6`, ergänzt um Herstellerangaben; `cargo auditable build` bettet die Abhängigkeitsliste zusätzlich in die exe ein.
* **Ablage:** `sbom/somika-X.Y.Z.cdx.json` im Repository und am Release, versiegelt bei PPC-Seal.
* **Erzeugen:** `bash ci/sbom.sh` (seit 0.0.3) ruft `cargo cyclonedx` auf und ergänzt Hersteller, Autoren und den Hinweis, welche Bausteine nur beim Bauen gebraucht werden (`scope: excluded`). Lokale Pfade des Bau-Rechners werden durch die Paket-URL ersetzt.
* **Stand 0.0.3:** [sbom/somika-0.0.3.cdx.json](../sbom/somika-0.0.3.cdx.json) mit 17 Komponenten, alle MIT OR Apache-2.0 (`unicode-ident` zusätzlich Unicode-3.0):
  * **in somika.exe:** `windows`, `windows-core`, `windows-link`, `windows-result`, `windows-strings`, `windows-collections`, `windows-future`, `windows-numerics`, `windows-reference`, `windows-threading`, `windows-time` (alle Microsoft, 0.101.0),
  * **nur beim Bauen:** `windows-implement`, `windows-interface` (Microsoft), `proc-macro2`, `quote`, `syn`, `unicode-ident` (David Tolnay u. a.).
* 0.0.1 und 0.0.2 hatten noch kein Programm: [sbom/somika-0.0.1.cdx.json](../sbom/somika-0.0.1.cdx.json) ohne Komponenten.
* Werkzeuge im Bau (nicht in der exe): Rust-Toolchain, `cargo-deny`, `cargo-cyclonedx`, `cargo-auditable` 0.7.8 (ab 0.1.11).
* **Sorgfaltspflicht für Komponenten (Art. 13 Abs. 5):** Herkunft crates.io mit Prüfsumme in `Cargo.lock`, Lizenzprüfung (`deny.toml`: nur MIT, Apache-2.0, Unicode-3.0), RustSec-Prüfung, Prüfung der Pflege (Microsoft, regelmäßige Releases).
