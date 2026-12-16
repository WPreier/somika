# Änderungen

Jede Änderung bekommt eine neue Versionsnummer (siehe [docs/05-versionierung.md](docs/05-versionierung.md)) und hier einen Eintrag mit Wer, Was und Wann.

## [0.0.1] (16.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier (Hersteller). Auftrag 16.12.2026: Plan für eine portable Windows-App mit möglichst wenig Abhängigkeiten, die Soundeinstellungen und Kamera auf einer Seite zusammenführt; Apache-2.0; Versionierung ab 0.0.1; Implementierungsplan, Dokumentation und CRA-Dokumentation; Sicherung in GitHub (`main`) und Google Drive (`somika`); Versiegelung bei PPC-Seal. Was: Planungsstand, noch kein Programm.

* Lizenz Apache-2.0 (`LICENSE`), `NOTICE` mit Hersteller und Mitautor, `VERSION`.
* Doku: Analyse der Windows-Dialoge Sound und Kamera mit allen Schnittstellen (`docs/01`), Architektur Rust + Win32 mit nur `windows-rs` (`docs/02`), Oberfläche mit Feldgrößen und DPI-Regeln (`docs/03`), Implementierungsplan M0 bis M6 bis 1.0.0 (`docs/04`), Versionierung, Sicherung, Versiegelung (`docs/05`), Fragen und Vorschläge an den Hersteller (`docs/06`).
* CRA-Dokumentation (`cra/`): Einstufung (Standardkategorie, Modul A), Risikobewertung, Anhang I mit Nachweisliste, Schwachstellenbehandlung und Meldepflichten nach Art. 14, Inhaltsverzeichnis der technischen Dokumentation (Anhang VII), Nutzerinformationen (Anhang II), Entwurf der EU-Konformitätserklärung (Anhang V/VI), SBOM (CycloneDX 1.6, `sbom/`), Support-Zeitraum.
* `SECURITY.md`, `CONTRIBUTING.md`.
* Werkzeuge: `ci/version.sh` (Versionsnummer einheitlich), `ci/siegel-liste.sh` (SHA-256 aller Dateien nach `siegel/`), `ci/siegeln.ps1` (Einreichen bei PPC-Seal und Nachweise abholen); CI `.github/workflows/ci.yml`.

[0.0.1]: https://github.com/WPreier/somika/releases/tag/v0.0.1
