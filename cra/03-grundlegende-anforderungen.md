> **Deutsch** | [English](en/03-grundlegende-anforderungen.md)

# 03 Grundlegende Anforderungen (Anhang I) mit Nachweisen

Prüfliste im selben Aufbau wie ppc-sealservice (`docs/sicherheitsaudit.md`). Ergebnis je Punkt bei jedem Audit: erfüllt / teilweise / offen, mit Beleg (Commit, Test, Bericht). Stand 0.0.1: alles **geplant**. **Stand 0.1.0:** Ergebnis je Punkt im Audit [sicherheit/audits/2026-12-19.md](../sicherheit/audits/2026-12-19.md).

## Teil I: Eigenschaften des Produkts

| Nr. | Anforderung | Umsetzung in somika | Nachweis | ab |
|---|---|---|---|---|
| A-00 | Teil I 1: angemessenes Cybersicherheitsniveau nach Risiken | Risikobewertung [02](02-risikobewertung.md) | Risikobewertung je Meilenstein | 0.0.1 |
| A-01 | 2 a: keine bekannten ausnutzbaren Schwachstellen bei Auslieferung | `cargo deny` (RustSec) GRÜN am Release-Commit, Audit M6 | Sicherheitsbericht im Release (**ab 0.0.19 automatisch**: `SICHERHEITSBERICHT-X.Y.Z.md`, kein Release ohne grünes `cargo deny`) | 0.1.0 |
| A-02 | 2 b: sichere Standardkonfiguration, Rücksetzen auf Werkseinstellungen | keine Einstellungen nötig, kein Netzwerk; „Zurücksetzen“ löscht `somika.ini` (**Knopf im Fenster ab 0.1.11**); Kamera-Standard „↺“ setzt Windows-Standardwerte | Test, Handbuch | 0.1.0 |
| A-03 | 2 c: Sicherheitsupdates, Information der Nutzer, Aufschub möglich | Releases auf GitHub, Info-Dialog mit Version und Link (**ab 0.1.11:** „Über somika“, F1), Sicherheitshinweise (GitHub Advisories/CSAF); kein Zwangs-Update (portable) | Release-Workflow, Anleitung [06](06-nutzerinformationen.md) | 0.1.0 |
| A-04 | 2 d: Schutz vor unbefugtem Zugriff | läuft mit Benutzerrechten (`asInvoker`), Administrator-Aktionen einzeln über UAC mit Parameterprüfung | Manifest, Tests `--admin` | 0.4.0 |
| A-05 | 2 e: Vertraulichkeit | keine Speicherung/Übertragung von Bild und Ton, kein Netzwerk | Code-Durchsicht, Import-Tabelle ohne `ws2_32`/`winhttp` (CI-Prüfung) | 0.1.0 |
| A-06 | 2 f: Integrität von Programm und Daten | Authenticode, `SHA256SUMS`, PPC-Seal; strenge Prüfung von `somika.ini` | Release, Tests (**0.0.19:** `SHA256SUMS` am Release; **0.0.14:** INI-Prüfung; Authenticode offen, F-09) | 0.1.0 |
| A-07 | 2 g: Datenminimierung | nur Darstellungs-Einstellungen in `somika.ini`; keine personenbezogenen Daten | Datenliste in [06](06-nutzerinformationen.md) | 0.1.0 |
| A-08 | 2 h: Verfügbarkeit wesentlicher Funktionen, auch bei Angriffen | Fehler im Bereich anzeigen statt abstürzen, Zeitlimits bei Treibern, keine Sperren im UI | Fehlertests mit fehlenden/defekten Geräten | 0.3.0 |
| A-09 | 2 i: keine negativen Auswirkungen auf andere Geräte/Netze | ändert nur, was der Nutzer ändert; gibt Kamera frei, sobald nicht sichtbar | Test | 0.3.0 |
| A-10 | 2 j: kleine Angriffsfläche | eine Abhängigkeit, keine Netzwerkschnittstelle, keine Dienste, DLL-Suchpfad auf System32 | SBOM, Import-Tabelle | 0.1.0 |
| A-11 | 2 k: Auswirkungen von Vorfällen begrenzen | Rust, `unsafe` nur in `win/`, erhöhter Prozess nur für eine Aktion | Code-Durchsicht | 0.4.0 |
| A-12 | 2 l: Protokollierung sicherheitsrelevanter Vorgänge, mit Abschaltmöglichkeit | Administrator-Aktionen ins Windows-Ereignisprotokoll (Anwendung, Quelle „somika“, nur wenn registriert; sonst `%APPDATA%\somika\protokoll.txt`), abschaltbar. **Umgesetzt 0.4.0** als Datei `somika-protokoll.txt` neben `somika.ini` (`src/protokoll.rs`; eine Ereignisquelle zu registrieren bräuchte selbst Administratorrechte), abschaltbar mit `[protokoll] an=0` | Test | 0.4.0 |
| A-13 | 2 m: Daten sicher und dauerhaft löschen | exe und `%APPDATA%\somika` löschen; Anleitung | Handbuch | 0.5.0 |

## Teil II: Behandlung von Schwachstellen

| Nr. | Anforderung | Umsetzung | ab |
|---|---|---|---|
| B-01 | 1: Komponenten erfassen, SBOM in maschinenlesbarem Format | CycloneDX 1.6 je Release, `cargo auditable` in der exe (**ab 0.1.11**, Workflow prüft den Abschnitt `.dep-v0`) ([08](08-sbom.md)) | 0.1.0 |
| B-02 | 2: Schwachstellen unverzüglich beheben, Sicherheitsupdates getrennt von Funktionsupdates möglich | Fristen in [04](04-schwachstellenbehandlung.md), PATCH-Versionen | 0.0.1 |
| B-03 | 3: regelmäßige Tests und Überprüfungen | CI je Push, RustSec wöchentlich, Audit je Meilenstein | 0.1.0 |
| B-04 | 4: behobene Schwachstellen veröffentlichen | GitHub Security Advisories, CHANGELOG, CSAF/VEX ab 1.0.0 | 0.1.0 |
| B-05 | 5: Regeln zur koordinierten Offenlegung | [SECURITY.md](../SECURITY.md) | 0.0.1 |
| B-06 | 6: Kontaktadresse, Informationsaustausch | SECURITY.md, Private Vulnerability Reporting | 0.0.1 |
| B-07 | 7: sichere Verteilung von Updates | signierte exe, `SHA256SUMS`, Release nur aus CI, Tags signiert (**0.0.19:** Release und Tag nur aus CI, `SHA256SUMS`; Signatur der exe offen, F-09; Tags legt der Workflow an, unsigniert) | 0.1.0 |
| B-08 | 8: Sicherheitsupdates kostenlos und mit Hinweisen | alle Releases kostenlos, Hinweis im CHANGELOG und Advisory | 0.1.0 |
