> **Deutsch** | [English](en/00-einfuehrung.md)

# 0 Einführung: somika in einfachen Worten

Stand 0.4.5 (23.12.2026). Dieses Dokument ist der Einstieg. Es setzt kein Fachwissen voraus; Fachbegriffe sind unten im Abschnitt „Begriffe“ erklärt.

## Was ist somika?

Wer an Videokonferenzen teilnimmt, kennt das: Der Ton kommt aus dem falschen Lautsprecher, das Mikrofon ist zu leise, die Kamera zu dunkel. Unter Windows 11 sind diese Einstellungen auf mehrere Seiten verteilt: „Einstellungen › System › Sound“ für Lautsprecher und Mikrofon, „Einstellungen › Bluetooth & Geräte › Kameras“ für die Kamera, und manches nur noch in der alten Systemsteuerung.

**somika** (aus **So**und, **Mi**krofon, **Ka**mera) zeigt alles **auf einer Seite**:

* links die **Ausgabe**: welcher Lautsprecher oder Kopfhörer, wie laut, Balance, Testton, und die Lautstärke jedes Programms,
* in der Mitte die **Eingabe**: welches Mikrofon, wie empfindlich, eine Pegelanzeige zum Testen,
* rechts die **Kamera**: ein Vorschaubild, Helligkeit, Kontrast, Drehung und – auf neueren Geräten – die Windows-Studio-Effekte (Hintergrund weichzeichnen, Blickkontakt, automatischer Bildausschnitt).

Änderungen wirken sofort und für alle Programme, genau wie in den Windows-Einstellungen. somika ist eine einzige Datei, die man ohne Installation starten kann, auch vom USB-Stick.

## Was somika nicht tut

* Es nimmt **kein Bild und keinen Ton auf** und speichert nichts davon.
* Es hat **keinen Internetzugang**, sendet keine Daten, zeigt keine Werbung.
* Es installiert **keine Treiber** und läuft nicht im Hintergrund.
* Es ändert nur, was Du ausdrücklich änderst.

## Wer macht somika?

Hersteller ist **Wolfgang Preier, Penguin Power Communication (PPC)** in Pilgersdorf, Österreich. Mitautor von Code und Dokumentation ist **Claude** (ein KI-Assistent von Anthropic). somika ist **Open Source** unter der Apache-Lizenz 2.0: Jeder darf es kostenlos nutzen, ansehen, verändern und weitergeben, solange Lizenz und Hinweise (Datei `NOTICE`) mitgegeben werden.

## Wie weit ist somika?

| Version | Inhalt | Stand |
|---|---|---|
| 0.0.1 | Plan, Dokumentation, CRA-Unterlagen | fertig (16.12.2026) |
| 0.0.2 | Antworten des Herstellers eingearbeitet, Anleitungen Code-Signing und PPC-Seal, diese Einführung | fertig (16.12.2026) |
| 0.0.3 | **M0 Vorversuch** begonnen: Prüfprogramm `somika probe`, das auf echten PCs nachsieht, was Windows und die Geräte können | fertig (16.12.2026) |
| 0.0.4 | Korrekturen im Prüfbericht, erster Lauf auf Windows (GitHub-Runner) | fertig (16.12.2026) |
| 0.0.5 | Lauf auf WOLFI-W1126 ausgewertet, Prüfprogramm verbessert, PPC-Seal ohne eigenen Mandanten | fertig (17.12.2026) |
| 0.0.6 | Ergebnis eingetragen: WOLFI-W1126 hat keine Studio Effects | fertig (17.12.2026) |
| 0.0.7 | kein Testgerät für Studio Effects: Folgen und Risiko R-11 eingetragen | fertig (17.12.2026) |
| 0.0.8 | zweiter Lauf auf WOLFI-W1126 ausgewertet, M0-2 abgeschlossen | fertig (17.12.2026) |
| 0.0.9 | Befehle für die Schreibversuche M0-4 (Kamera-Standardwerte) und M0-5 (Monoaudio, Ducking) | fertig (17.12.2026) |
| 0.0.10 | Kamera-Standardwert und Ducking auf WOLFI-W1126 bestätigt | fertig (17.12.2026) |
| 0.0.11 | Monoaudio geprüft (wirkt nach Ab- und Anmelden), **M0 abgeschlossen** | fertig (17.12.2026) |
| 0.0.12 | Entscheidung, wie somika Monoaudio anbietet | fertig (17.12.2026) |
| 0.0.13 | **M1 begonnen:** erstes Fenster mit dem Bereich Ausgabe | fertig (17.12.2026), auf WOLFI-W1126 bestanden |
| 0.0.14 | `somika.ini`: Fenster merkt sich Lage, Größe und Monitor | fertig (17.12.2026), auf WOLFI-W1126 bestanden |
| 0.0.15 | Benachrichtigungen von Windows statt Nachlesen | fertig (17.12.2026), auf WOLFI-W1126 bestanden |
| 0.0.16 | Zugriffstasten und Tooltips | fertig (17.12.2026), auf WOLFI-W1126 bestanden |
| 0.0.17 | Testton | fertig (17.12.2026), auf WOLFI-W1126 bestanden |
| 0.0.18 | Dunkelmodus und Hochkontrast | fertig (17.12.2026), auf WOLFI-W1126 bestanden |
| 0.0.19 | Release-Workflow: Download über GitHub-Releases mit Prüfsummen und Sicherheitsbericht | fertig (19.12.2026), erstes Release geprüft |
| 0.0.20 | Versionsangaben in der exe | fertig (19.12.2026), auf WOLFI-W1126 bestanden |
| **0.1.0** | **M1 abgeschlossen:** Fenster mit Bereich Ausgabe, Sicherheitsaudit | fertig (19.12.2026), ohne Code-Signatur |
| 0.1.1 | Repository öffentlich: Doku, SECURITY.md, Release-Hinweise angepasst | fertig (20.12.2026) |
| 0.1.2 | M2-1: Bereich Eingabe mit Pegelanzeige, Alt+A/Alt+E | fertig (20.12.2026), Test auf WOLFI-W1126 ausstehend |
| 0.1.3 | Entscheidung F-14 (Pegel automatisch) dokumentiert | fertig (20.12.2026) |
| 0.1.4 | M2-2: Mikrofonverstärkung, Befehl `somika verstaerkung` | fertig (20.12.2026), C920 auf WOLFI-W1126 richtig erkannt (W-33) |
| 0.1.5 | Umlaute der Kommandozeile in Pipes (W-33a) | fertig (20.12.2026), wirkte auf WOLFI-W1126 nicht (W-33b) |
| 0.1.6 | Umlaute: an Konsole anhängen, OEM statt UTF-8; Befehl `somika konsole` | fertig (20.12.2026), auf WOLFI-W1126 bestanden (W-33b) |
| 0.1.7 | Testergebnis W-33b eingetragen | fertig (20.12.2026) |
| 0.1.8 | M2-3: Mikrofon anhören mit Rückfrage bei Lautsprechern | fertig (20.12.2026), auf WOLFI-W1126 bestanden (W-34) |
| 0.1.9 | M2-4: Lautstärkemixer je App | fertig (20.12.2026), auf WOLFI-W1126 bestanden (W-35) |
| 0.1.10 | M2-5: Monoaudio und „Bei Anrufen“ (Ducking) im Fenster | fertig (20.12.2026), auf WOLFI-W1126 bestanden (W-36) |
| 0.1.11 | M2-6: „Über somika“, „Zurücksetzen“, Abhängigkeitsliste in der exe (`cargo auditable`) | fertig (20.12.2026), auf WOLFI-W1126 bestanden (W-37) |
| **0.2.0** | **M2 abgeschlossen:** Eingabe, Lautstärkemixer, Monoaudio, Bei Anrufen, Info-Dialog; Sicherheitsaudit | fertig (20.12.2026), ohne Code-Signatur |
| 0.2.1 | M3-1: Bereich Kamera mit Auswahl, Live-Vorschau, Statuszeile; Vorschau nur bei sichtbarem Fenster | fertig (20.12.2026), W-38: Bild stand auf dem Kopf (W-38a) |
| 0.2.2 | Kamera-Vorschau richtig herum (Zeilenabstand aus dem Bildpuffer) | fertig (20.12.2026), auf WOLFI-W1126 bestanden (W-38a) |
| 0.2.3 | M3-2: Kamera-Regler Helligkeit, Kontrast, Weißabgleich, Belichtung, Fokus mit „Auto“, Standard per Doppelklick | fertig (20.12.2026), auf WOLFI-W1126 bestanden (W-39) |
| 0.2.4 | M3-3: Weitere Regler (aufklappbar), Gegenlicht und Farbe als Schalter, Netzfrequenz als Auswahl, Schwenken/Neigen nur mit Zoom | nicht veröffentlicht (Bau in der CI scheiterte an einer neuen Clippy-Regel) |
| 0.2.5 | wie 0.2.4, Bau mit Rust 1.100 korrigiert | fertig (21.12.2026), W-40: Regler bestanden, Darstellung beim Höhe-Ändern zerstört (W-40a) |
| 0.2.6 | Kamerabereich: Darstellung beim Ändern der Fensterhöhe korrigiert | fertig (21.12.2026), auf WOLFI-W1126 bestanden (W-40a) |
| 0.2.7 | M3-4: Drehung gedrehter Kameras, Zeitlimit für Kameras ohne Bilder | fertig (21.12.2026), W-41 mit OBSBOT Tiny 2: Schwenken/Neigen ohne Zoom gesperrt, Drehen ohne Wirkung (W-41a) |
| 0.2.8 | Schwenken und Neigen immer bedienbar, Hinweise im Tooltip | fertig (21.12.2026), auf WOLFI-W1126 bestanden (W-41a) |
| **0.3.0** | **M3 abgeschlossen:** Kamera mit Vorschau, Drehung, Zeitlimit, Reglern und weiteren Reglern; Sicherheitsaudit | fertig (21.12.2026), ohne Code-Signatur |
| 0.3.1 | M4-1: Kamerawerte „Für alle Apps speichern“ und „↺“ (Frame Server) | fertig (21.12.2026), W-42: Speichern scheiterte mit 0x8007000D, sonst in Ordnung (W-42a) |
| 0.3.2 | Für alle Apps speichern: jeder Wert einzeln, abgelehnte werden genannt | fertig (21.12.2026), W-42a: „Zugriff verweigert“ (W-42b) |
| 0.3.3 | Für alle Apps speichern: Vorschau dabei kurz angehalten, Ergebnis in der Hinweiszeile | fertig (21.12.2026), W-42b: braucht Administratorrechte |
| 0.3.4 | Für alle Apps speichern und „↺“ mit UAC-Abfrage (`somika --admin`) | fertig (21.12.2026), W-42c bestanden |
| 0.3.5 | Hinweis, wenn die Kamera nicht aufgeht, weil somika vom Netz gestartet wurde (W-43) | fertig (21.12.2026), W-43a bestanden |
| 0.3.6 | M4-2: Video-HDR und Studio Effects (Auto-Rahmen, Hintergrund, Blickkontakt), nur wenn die Kamera sie meldet | fertig (21.12.2026), W-44 bestanden |
| 0.3.7 | M4-3: Audiogerät deaktivieren und aktivieren (Rechtsklick auf die Geräteauswahl, `somika audiogeraet`) | fertig (21.12.2026), W-45 bestanden |
| 0.3.8 | M4-4: Audioverbesserungen ein/aus im Menü der Geräteauswahl (`somika audioverbesserungen`) | fertig (21.12.2026), W-46: in Windows ohne Wirkung |
| 0.3.9 | Audioverbesserungen im Effekt-Speicher wie die Windows-Einstellungen (W-46) | fertig (21.12.2026), W-46a bestanden |
| 0.3.10 | M4-4: Audiogerät umbenennen (Menü der Geräteauswahl, eigenes Eingabefenster) | fertig (21.12.2026), W-47 bestanden |
| 0.3.11 | Sicherheitsaudit M4: DLLs neben somika.exe werden nicht mehr geladen (M4-B1) | fertig (21.12.2026), W-48 bestanden |
| 0.4.0 | **M4 abgeschlossen**: Sicherheitsaudit M4, Protokoll der Administrator-Aktionen (`somika-protokoll.txt`) | fertig (21.12.2026) |
| 0.4.1 | Security Advisory GHSA-gxph-9qw3-hvg2 und Private Vulnerability Reporting eingetragen | fertig (21.12.2026) |
| 0.4.2 | M5: großes Kamerafenster (Vollbild, Spiegeln, Raster, Vordergrund), bis 1080p | fertig (21.12.2026), W-49 bestanden |
| 0.4.3 | M5: Bildlauf, wenn das Fenster zu klein ist (Mixer und alle Regler erreichbar) | fertig (21.12.2026), W-50 bestanden |
| 0.4.4 | M5: Bedienungshilfen: eindeutige Namen für den Bildschirmleser, Hinweiszeile wird vorgelesen, Hochkontrast in der Vorschau | fertig (21.12.2026), W-51 bestanden |
| 0.4.5 | M5: englische Oberfläche (nach der Anzeigesprache von Windows oder `[sprache] wahl=` in somika.ini) | fertig (23.12.2026), Test W-52 offen |
| 0.4.x bis 0.5.0 | Feinschliff (M5) | geplant |
| 1.0.0 | erste fertige Version, ab dann 5 Jahre Sicherheitsupdates | geplant (Frühjahr 2027) |

## Leseplan

| Du bist … | lies |
|---|---|
| **Hersteller** (Entscheidungen) | diese Einführung → [06 Fragen](06-fragen-und-vorschlaege.md) → [04 Plan](04-implementierungsplan.md) → [07 Code-Signing](07-code-signing.md) → [08 PPC-Seal](08-ppc-seal.md) → [cra/README](../cra/README.md) |
| **Entwickler** | [01 Windows-Analyse](01-windows-analyse.md) → [02 Architektur](02-architektur.md) → [03 Oberfläche](03-oberflaeche.md) → [04 Plan](04-implementierungsplan.md) → [05 Versionierung](05-versionierung.md) → [CONTRIBUTING](../CONTRIBUTING.md) |
| **Prüfer / Sicherheit** | [cra/README](../cra/README.md) → [cra/02 Risikobewertung](../cra/02-risikobewertung.md) → [cra/03 Anforderungen](../cra/03-grundlegende-anforderungen.md) → [SECURITY](../SECURITY.md) |
| **Nutzer** | ab 1.0.0 das Handbuch (Entwurf: [cra/06](../cra/06-nutzerinformationen.md)) |

## Wie Änderungen ablaufen

Jede Änderung bekommt eine neue **Versionsnummer** (z. B. 0.0.2 → 0.0.3) und einen Eintrag im [CHANGELOG](../CHANGELOG.md): wer, was, wann, in wessen Auftrag. Danach wird sie dreifach gesichert:

1. **GitHub** (Repository `WPreier/somika`, Zweig `main`): der Arbeitsstand mit vollständiger Geschichte.
2. **Google Drive** (Ordner `somika`): eine Kopie des gesamten Repositories als eine Datei (`somika-X.Y.Z.bundle`), falls GitHub ausfällt.
3. **PPC-Seal**: die Prüfsummen aller Dateien werden versiegelt, damit man später beweisen kann, dass nichts nachträglich geändert wurde.

## Begriffe

| Begriff | Bedeutung |
|---|---|
| **Endpunkt** (Audio) | ein Ein- oder Ausgang, den Windows als „Gerät“ anzeigt, z. B. „Lautsprecher (Realtek)“ oder „Mikrofon (USB-Headset)“. Ein Headset hat meist zwei Endpunkte. |
| **Standardgerät** | das Gerät, das Programme benutzen, wenn sie nichts anderes wählen. Windows unterscheidet „Standard“ und „Standard für Kommunikation“ (für Telefonie-Programme). |
| **API / Schnittstelle** | eine von Windows angebotene Funktion, die Programme aufrufen können, z. B. „Lautstärke setzen“. |
| **COM** | die Technik, mit der Windows viele dieser Schnittstellen bereitstellt (Namen beginnen meist mit `I`, z. B. `IAudioEndpointVolume`). |
| **dokumentiert / nicht dokumentiert** | Microsoft beschreibt die meisten Schnittstellen öffentlich und hält sie stabil. Ein paar, die Windows intern nutzt (z. B. „Standardgerät setzen“), sind nicht beschrieben und können sich mit Updates ändern; somika prüft sie deshalb beim Start. |
| **Frame Server** | ein Windows-Dienst, über den alle Programme auf die Kamera zugreifen. Dort speichert Windows 11 auch Kamera-Standardwerte wie Helligkeit. |
| **Windows Studio Effects** | KI-Kameraeffekte, die auf dem NPU-Chip neuer PCs (Copilot+ PCs) laufen. |
| **NPU** | „Neural Processing Unit“, ein Chip für KI-Berechnungen. |
| **DPI / Skalierung** | wie groß Windows Schrift und Fenster darstellt (100 %, 150 %, 200 % …). somika passt alle Felder daran an. |
| **UAC** | die Windows-Abfrage „Möchten Sie zulassen, dass …?“, wenn ein Programm Administratorrechte braucht. |
| **portabel** | ohne Installation lauffähig; zum Entfernen genügt Löschen. |
| **Rust** | die Programmiersprache von somika; schützt vor vielen typischen Programmierfehlern, die zu Sicherheitslücken führen. |
| **CRA** | Cyber Resilience Act, EU-Verordnung 2024/2847 über Cybersicherheit von Produkten mit Software. Für somika als nicht kommerzielles Open-Source-Projekt nicht verpflichtend, wird aber freiwillig eingehalten. |
| **SBOM** | „Software Bill of Materials“, eine Stückliste aller fremden Bausteine im Programm. |
| **Code-Signing** | digitale Unterschrift des Herstellers in der `.exe` (siehe [07](07-code-signing.md)). |
| **Hash / Prüfsumme (SHA-256)** | ein „Fingerabdruck“ einer Datei: 64 Zeichen, die sich bei jeder Änderung der Datei völlig ändern. |
| **Git-Bundle** | eine einzelne Datei, die ein ganzes Git-Repository mit Geschichte enthält. |
| **Semantische Version** | Nummer `MAJOR.MINOR.PATCH`: PATCH für Korrekturen, MINOR für neue Funktionen, MAJOR für große, nicht rückwärtskompatible Änderungen. |
