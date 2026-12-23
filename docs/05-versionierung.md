> **Deutsch** | [English](en/05-versionierung.md)

# 5 Versionierung, Sicherung, Versiegelung

Gilt wie in ppc-sealservice und PPCShop (Vorgabe Wolfgang Preier). Für somika festgelegt am 16.12.2026.

## Regeln

* **Semantische Versionen** `MAJOR.MINOR.PATCH`, **begonnen mit 0.0.1**. Vor 1.0.0: MINOR für neue Funktionen (Meilensteine M1 bis M5), PATCH für Korrekturen, Doku, CI und Vorversuche. Ab 1.0.0: MAJOR bei Bruch (z. B. neue Mindest-Windows-Version), MINOR für Funktionen, PATCH für Korrekturen und **Sicherheitsupdates**.
* **Eine Nummer überall:** `VERSION`, Kopfzeile im `README.md`, oberster Eintrag im `CHANGELOG.md` (mit Datum), ab 0.1.0 auch `Cargo.toml`/`Cargo.lock` und die Versionsressource der exe (umgesetzt ab 0.0.20: `build.rs` schreibt sie aus der Version in `Cargo.toml`; CI und Release-Workflow vergleichen sie mit `VERSION`). `ci/version.sh` prüft das bei jedem Push.
* **Jede Änderung** in `main` bekommt eine neue Version und einen CHANGELOG-Eintrag mit Wer, Was, Wann und dem Auftrag.
* **Direkt in `main`** committen und pushen (keine Zweige für Pull Requests in der Hauptentwicklung).
* **Autor:** Commits tragen den Hersteller als Autor und `Co-Authored-By: Claude` als Mitautor.

## Ablauf einer Änderung

1. Änderung und Doku im selben Commit.
2. Version erhöhen (`VERSION`, README, CHANGELOG; ab 0.1.0 `Cargo.toml` + `cargo update -w`).
3. `bash ci/version.sh` (ab 0.1.0 zusätzlich `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`).
4. Commit und Push in `main`.
5. **Release und Tag** (ab 0.0.19): Der Workflow `.github/workflows/release.yml` sieht die geänderte `VERSION`, prüft und baut noch einmal und legt das GitHub-Release `vX.Y.Z` samt Tag an (exe für x64 und ARM64, `SHA256SUMS`, Sicherheitsbericht, SBOM, Siegel-Liste). Bis 0.0.18 wurden annotierte Tags von Hand angelegt; sie liegen in den Git-Bundles in Google Drive (das Hochladen von Tags war aus der Arbeitsumgebung von Claude gesperrt) und können vom Hersteller mit `git push origin --tags` aus einem Bundle-Klon nachgereicht werden.
6. **Sicherung** in Google Drive (unten).
7. **Versiegelung** bei PPC-Seal (unten).

## Sicherung in Google Drive

Ordner **somika** in Google Drive. Je Version:

* `somika-X.Y.Z.bundle`: Git-Bundle mit allen Zweigen und Tags (`git bundle create somika-X.Y.Z.bundle --all`, `git bundle verify …`). Wiederherstellen: `git clone .\somika-X.Y.Z.bundle somika`.
* `somika-X.Y.Z-siegel.json`: Liste der versiegelten Hashes (siehe unten).

Ältere Dateien bleiben liegen.

## Versiegelung bei PPC-Seal (seals.ppc.at)

Schritt-für-Schritt-Anleitung mit Zugang als externer Benutzer: [08-ppc-seal.md](08-ppc-seal.md). Kurzfassung:

Ziel: nachweisen, dass Plan, Dokumentation, CRA-Unterlagen und Code einer Version zu einem Zeitpunkt in genau dieser Form vorlagen (CRA Art. 13 Abs. 13: Aufbewahrung der technischen Dokumentation 10 Jahre). Es verlassen **nur SHA-256-Hashes** das Haus, nie die Dateien.

1. `bash ci/siegel-liste.sh` erzeugt `siegel/somika-X.Y.Z.json`: SHA-256 jeder versionierten Datei, sortiert, ohne den Ordner `siegel/` selbst. Die Liste wird mit der Version committet. Das Skript in Schritt 2 versiegelt zusätzlich den Hash der Liste und (mit `-Bundle`) den des Git-Bundles.
2. Mit `ci/siegeln.ps1` (PowerShell 7) die Hashes an `POST https://seals.ppc.at/v1/hashes` senden (`bezug` = `somika-X.Y.Z`), Anmeldung mit einem normalen Benutzerzugang, kein eigener Mandant für somika (HMAC, siehe ppc-sealservice `docs/api.md`). Den Schlüssel liest das Skript aus der Umgebungsvariablen `SOMIKA_SEAL_SCHLUESSEL`, nie aus einer Datei im Repository.
3. Nach dem nächsten Checkpoint (≤ 60 s) mit `ci/siegeln.ps1 -Nachweise` je Hash den Nachweis (`ppc-nachweis/1`) abholen; die Nachweise liegen unter `siegel/nachweise/X.Y.Z/` und werden im nächsten Commit mit eingecheckt.
4. Prüfen ohne PPC: mit `seal-verify` (ppc-sealservice D2), sobald verfügbar.
