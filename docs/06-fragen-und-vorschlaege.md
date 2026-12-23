> **Deutsch** | [English](en/06-fragen-und-vorschlaege.md)

# 6 Fragen und Änderungsvorschläge an den Hersteller

Fragen aus 0.0.1, Antworten von Wolfgang Preier am 16.12.2026 und was daraus folgt. Neue Fragen stehen unten.

## Beantwortet (16.12.2026)

| Nr. | Frage | Antwort | Folge |
|---|---|---|---|
| F-01 | Wird somika verkauft oder geschäftlich bereitgestellt? | **Weder noch, somika wird Open Source.** | CRA nicht verpflichtend; Unterlagen werden **freiwillig** vollständig geführt; keine CE-Kennzeichnung und keine Konformitätserklärung; Meldungen freiwillig nach Art. 15. Siehe [cra/01](../cra/01-einstufung-und-konformitaetsbewertung.md) mit der Liste, wann der CRA doch gilt. |
| F-02 | Name „somika“? | (keine Einwände) | bleibt |
| F-03 | Kontakt für Sicherheitsmeldungen | (offen) | bis auf Weiteres `preier@ppc.at` + GitHub Private Vulnerability Reporting |
| F-04 | Support-Zeitraum 5 Jahre ab 1.0.0? | **Ja, das reicht.** | [cra/09](../cra/09-support-zeitraum.md) festgelegt |
| F-05 | Code-Signing-Zertifikat? Let's Encrypt? InterSSL? | **Ja, bitte Anleitung.** | [07-code-signing.md](07-code-signing.md): Let's Encrypt geht nicht; Empfehlung und Schritte dort |
| F-06 | Testgeräte Copilot+ und Windows 10? | **Kein Windows 10** (dafür wird keine Software bereitgestellt). Copilot+ PC mit Windows Studio Effects: **WOLFI-W1126** im Netz des Herstellers. **Nachtrag 17.12.2026:** WOLFI-W1126 zeigt keine Studio Effects (USB-Kamera C920, keine eingebaute Kamera); siehe F-11. | Mindestversion **Windows 11 24H2**; Probe M0 läuft auf WOLFI-W1126 (siehe [04](04-implementierungsplan.md), Abschnitt M0) |
| F-07 | Eigener Mandant „somika“ bei PPC-Seal? | 16.12.: ja. **Geändert 17.12.2026: nein, kein eigener Mandant; PPC-Seal wird wie von einem externen Benutzer verwendet.** | Was auf PPC-Seal-Seite zu tun ist (Zertifikat reparieren, normalen Zugang ausgeben oder vorhandenen weiterbenutzen): [08-ppc-seal.md, 8.2](08-ppc-seal.md#82-einmalig-zugang-als-externer-benutzer) |
| F-08 | Repository öffentlich machen? | **öffentlich seit 20.12.2026** (siehe F-13) | damit wäre auch SignPath (kostenlose Signatur) möglich, bleibt aber nicht empfohlen (docs/07, Weg D) |

## Neue Fragen

| Nr. | Frage | Vorschlag bis zur Antwort |
|---|---|---|
| F-09 | Welcher Code-Signing-Weg (siehe [07](07-code-signing.md))? | Empfehlung: Azure Artifact Signing als Organisation PPC, sonst Certum Open Source Code Signing |
| F-10 | Kann WOLFI-W1126 für Claude erreichbar gemacht werden (Claude Desktop App dort, oder `claude remote-control` im Projektordner)? Sonst führst Du die Probe dort selbst aus und legst die Ausgabe ins Repository. | Du führst `somika.exe probe` aus (Anleitung in [04](04-implementierungsplan.md)) |
| F-11 | Gibt es ein Gerät **mit Windows Studio Effects** für M0 (Copilot+ PC mit eingebauter Kamera, z. B. ein Notebook mit Snapdragon X, Intel Core Ultra 200V oder AMD Ryzen AI 300)? Erkennbar in Einstellungen › Bluetooth und Geräte › Kameras › eingebaute Kamera: Abschnitt „Windows Studio Effects“. | **Antwort 17.12.2026: „Kein solches Gerät.“** Der Studio-Effects-Teil (M4) wird nur nach der Microsoft-Dokumentation gebaut, ist ausgeblendet, wenn die Kamera ihn nicht meldet, und wird in Release-Notes und `cra/06` als „nicht auf echter Hardware geprüft“ gekennzeichnet. Rückmeldungen von Nutzern mit Studio Effects sind erwünscht (Vorlage im Issue-Tracker ab 0.4.0). |
| F-12 | **Monoaudio** wirkt über die Registry erst nach Ab- und Anmelden (M0, W-23). Wie soll somika es anbieten? (a) Umschalten mit Hinweis „wirkt nach Ab- und Anmelden“ plus Verknüpfung „Sofort in Windows umschalten“ (Vorschlag V-07); (b) nur anzeigen, Ändern nur über die Verknüpfung; (c) den nicht dokumentierten Weg der Windows-Einstellungen untersuchen (Risiko wie `IPolicyConfig`, R-06). | **Antwort 17.12.2026: „Variante a nehmen“.** M2 setzt Monoaudio so um: Registry schreiben, Hinweis „Wirkt nach Ab- und Anmelden“, daneben „Sofort in Windows umschalten“ (`ms-settings:easeofaccess-audio`). |

| F-13 | Repository öffentlich machen? Solange es privat war, sahen nur Berechtigte die Releases, und GitHubs „Private Vulnerability Reporting“ und Security Advisories ließen sich nicht nutzen. | **erledigt 20.12.2026:** öffentlich (Entscheidung des Herstellers). Vorher geprüft: keine Geheimnisse im Repository und in der Git-Geschichte. Noch zu tun beim Hersteller: Settings › Security › „Private vulnerability reporting“ einschalten (Claude darf diese Einstellung nicht ändern) |
| F-09 (Erinnerung 19.12.2026) | SmartScreen warnt beim Start (W-31a), bis die exe signiert ist. | offen; 0.1.0 auf Wunsch ohne Signatur |

| F-14 | **Pegelanzeige der Eingabe (0.1.2):** somika misst den Pegel automatisch, solange das Fenster offen und nicht minimiert ist, wie die Windows-Einstellungen. Dafür nimmt es vom Mikrofon auf (Daten werden sofort verworfen), und Windows zeigt die ganze Zeit „somika verwendet Ihr Mikrofon“. Alternative: Pegel erst nach Klick auf „Pegel messen“ (und nach 60 s von selbst aus). Welche Variante? | **entschieden 20.12.2026: automatisch lassen** (Hersteller) |
| F-15 | **Kamera-Vorschau (0.2.1):** Wie die Pegelanzeige (F-14) startet die Vorschau von selbst, sobald das Fenster sichtbar ist, und endet beim Minimieren; Kamera-LED und die Datenschutzanzeige von Windows („somika verwendet Ihre Kamera“) sind dann an. Alternative: Vorschau erst nach Klick auf „▶ Vorschau starten“. Soll es automatisch bleiben? | offen; gebaut ist **automatisch** (wie F-14 und wie die Kamera-Seite der Windows-Einstellungen), anhalten geht mit Alt+C |

## Änderungsvorschläge

| Nr. | Vorschlag | Begründung |
|---|---|---|
| V-01 | **Rust + Win32 statt .NET/WinUI** (ADR-0001 in [02-architektur.md](02-architektur.md)) | eine einzige Abhängigkeit (Microsoft `windows-rs`), keine Laufzeit, < 2 MB |
| V-02 | Administrator-Aktionen nur als einzelne, erhöhte Aufrufe, nicht das ganze Programm als Administrator | kleinste Rechte (CRA Anhang I Teil I 2 d, j) |
| V-03 | Kein eingebauter Update-Mechanismus; Hinweis auf neue Version über GitHub-Releases | kein Netzwerkzugriff = kleinere Angriffsfläche |
| V-04 | Ausgabegerät je App erst nach 1.0.0 | nur über nicht dokumentierte WinRT-Schnittstelle |
| V-05 | Infobereichs-Symbol (Tray) mit Schnellwahl des Ausgabegeräts (ab 1.1.0) | häufigster Anwendungsfall |
| V-06 | Profile („Besprechung“, „Musik“) ab 1.1.0 | typischer Wunsch bei Videokonferenzen |
| V-07 | Monoaudio wie in F-12 (a): Registry schreiben, ehrlich „wirkt nach Ab- und Anmelden“ anzeigen, daneben „Sofort in Windows umschalten“ | dokumentierter Speicher, keine weitere nicht dokumentierte Schnittstelle; der Nutzer hat trotzdem einen Weg zum sofortigen Umschalten |
