# Änderungen

Jede Änderung bekommt eine neue Versionsnummer (siehe [docs/05-versionierung.md](docs/05-versionierung.md)) und hier einen Eintrag mit Wer, Was und Wann.

## [0.0.2] (16.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 16.12.2026 (Antworten auf die Fragen aus 0.0.1): somika wird Open Source, weder verkauft noch geschäftlich bereitgestellt; eigener Mandant bei PPC-Seal; Anleitung für Code-Signing (Let's Encrypt? InterSSL?); kein Windows 10, Testgerät WOLFI-W1226 (Copilot+ PC); Support-Zeitraum 5 Jahre; Dokumentation ausführlich und für Menschen lesbar. Was: Doku.

* **CRA freiwillig:** Einstufung „nicht im Rahmen einer Geschäftstätigkeit“ → CRA nicht verpflichtend, Unterlagen werden freiwillig vollständig geführt; keine CE-Kennzeichnung, keine Konformitätserklärung (nur Vorlage), Meldungen freiwillig nach Art. 15; neue Liste „Wann der CRA doch gilt“ (`cra/01`). Angepasst: `cra/README`, `cra/04`, `cra/05`, `cra/06`, `cra/07`, `SECURITY.md`.
* **Support-Zeitraum** 5 Jahre ab 1.0.0 festgelegt (`cra/09`).
* **Nur Windows 11 ab 24H2** (Build 26100), Windows 10 entfällt (`docs/01`, `docs/02`, `docs/04`, `cra/02`, `cra/06`); Testgerät für Windows Studio Effects: WOLFI-W1226.
* Neu: `docs/00-einfuehrung.md` (Einführung in einfachen Worten, Leseplan, Begriffe), `docs/07-code-signing.md` (warum, Let's Encrypt geht nicht, Vergleich Azure Artifact Signing, InterSSL/Sectigo, Certum, SignPath, Schritt-für-Schritt), `docs/08-ppc-seal.md` (Mandant „somika“ anlegen, versiegeln, Fehlersuche).
* `docs/06`: Antworten eingetragen, neue Fragen F-09 (Signierweg) und F-10 (Zugang zu WOLFI-W1226).
* Hinweis: Der Tag `v0.0.1` konnte aus der Cloud-Sitzung nicht gepusht werden (vom Git-Proxy abgelehnt); er liegt im Bundle `somika-0.0.1.bundle`.

## [0.0.1] (16.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier (Hersteller). Auftrag 16.12.2026: Plan für eine portable Windows-App mit möglichst wenig Abhängigkeiten, die Soundeinstellungen und Kamera auf einer Seite zusammenführt; Apache-2.0; Versionierung ab 0.0.1; Implementierungsplan, Dokumentation und CRA-Dokumentation; Sicherung in GitHub (`main`) und Google Drive (`somika`); Versiegelung bei PPC-Seal. Was: Planungsstand, noch kein Programm.

* Lizenz Apache-2.0 (`LICENSE`), `NOTICE` mit Hersteller und Mitautor, `VERSION`.
* Doku: Analyse der Windows-Dialoge Sound und Kamera mit allen Schnittstellen (`docs/01`), Architektur Rust + Win32 mit nur `windows-rs` (`docs/02`), Oberfläche mit Feldgrößen und DPI-Regeln (`docs/03`), Implementierungsplan M0 bis M6 bis 1.0.0 (`docs/04`), Versionierung, Sicherung, Versiegelung (`docs/05`), Fragen und Vorschläge an den Hersteller (`docs/06`).
* CRA-Dokumentation (`cra/`): Einstufung (Standardkategorie, Modul A), Risikobewertung, Anhang I mit Nachweisliste, Schwachstellenbehandlung und Meldepflichten nach Art. 14, Inhaltsverzeichnis der technischen Dokumentation (Anhang VII), Nutzerinformationen (Anhang II), Entwurf der EU-Konformitätserklärung (Anhang V/VI), SBOM (CycloneDX 1.6, `sbom/`), Support-Zeitraum.
* `SECURITY.md`, `CONTRIBUTING.md`.
* Werkzeuge: `ci/version.sh` (Versionsnummer einheitlich), `ci/siegel-liste.sh` (SHA-256 aller Dateien nach `siegel/`), `ci/siegeln.ps1` (Einreichen bei PPC-Seal und Nachweise abholen); CI `.github/workflows/ci.yml`.

[0.0.2]: https://github.com/WPreier/somika/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/WPreier/somika/releases/tag/v0.0.1
