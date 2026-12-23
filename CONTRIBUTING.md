> **Deutsch** | [English](CONTRIBUTING.en.md)

# Mitwirken

* **Sprache:** Doku und Kommentare auf Deutsch; Bezeichner im Code auf Deutsch, Windows-Namen (COM-Schnittstellen, Konstanten) bleiben im Original.
* **Qualität:** `cargo fmt`, Clippy ohne Warnungen (`-D warnings`). `unsafe` nur in den Modulen unter `src/win/` (Windows-Aufrufe), jede Stelle mit Kommentar `// SICHER:` (warum der Aufruf korrekt ist). Die CI prüft ab 0.2.0, dass `unsafe` nirgends sonst steht. Kein `unwrap`/`expect`/`panic` außerhalb der Tests.
* **Abhängigkeiten:** Nur `windows`/`windows-core` (Microsoft). Jede weitere Abhängigkeit braucht eine Begründung im CHANGELOG, eine Lizenz aus `deny.toml` und eine Bewertung nach [cra/04-schwachstellenbehandlung.md](cra/04-schwachstellenbehandlung.md).
* **Version und CHANGELOG:** Jede Änderung in `main` erhöht die Version und bekommt einen CHANGELOG-Eintrag (Wer, Was, Wann). `ci/version.sh` prüft das.
* **Sicherheitslücken** nie als öffentliches Issue, sondern nach [SECURITY.md](SECURITY.md).
* **Lizenz:** Beiträge stehen unter Apache-2.0 (Abschnitt 5 der Lizenz). Neue Dateien tragen den Kopf `SPDX-License-Identifier: Apache-2.0`.

Die Hauptentwicklung committet direkt in `main` (Vorgabe des Herstellers). Externe Beiträge bitte als Pull Request.
