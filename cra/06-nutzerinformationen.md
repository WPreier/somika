# 06 Informationen und Anleitungen für Nutzer (Anhang II)

Entwurf, freiwillig nach Anhang II (CRA für somika nicht verpflichtend, siehe [01](01-einstufung-und-konformitaetsbewertung.md)). Wird mit 1.0.0 als `HANDBUCH.md` neben die exe ins Release-Archiv gelegt und im Programm (Hilfe › Über somika) verlinkt. Sprache: Deutsch und Englisch.

| Anhang II Nr. | Angabe | Inhalt für somika |
|---|---|---|
| 1 | Name, eingetragener Handelsname oder Marke, Postanschrift, E-Mail/elektronischer Kontakt, Website | Wolfgang Preier, Penguin Power Communication (PPC), Sportplatzgasse 3, 7441 Pilgersdorf, Österreich · preier@ppc.at · https://www.ppc.at |
| 2 | zentrale Anlaufstelle für Schwachstellenmeldungen, Fundstelle der Offenlegungsregeln | preier@ppc.at, GitHub Private Vulnerability Reporting; Regeln: `SECURITY.md` |
| 3 | Name, Art, zusätzliche Angaben zur eindeutigen Identifizierung | somika, portable Windows-Anwendung, Version X.Y.Z, Architektur x64/ARM64, SHA-256 der exe (`SHA256SUMS`) |
| 4 | Verwendungszweck, Sicherheitsumgebung, wesentliche Funktionen, Sicherheitseigenschaften | Einstellen von Ausgabe, Eingabe, Kamera des eigenen PCs; Windows 11 24H2 oder neuer; läuft mit Benutzerrechten, kein Netzwerk, speichert weder Bild noch Ton. Ab 0.1.2 nimmt somika für die Pegelanzeige vom Mikrofon auf, solange das Fenster sichtbar ist; die Daten werden sofort verworfen, Windows zeigt dabei das Mikrofon-Symbol. Ab 0.1.8 gibt „Mikrofon anhören“ das Mikrofon auf Klick über das gewählte Ausgabegerät wieder, ohne zu speichern. Ab 0.1.9 zeigt der Lautstärkemixer, welche Programme das Ausgabegerät nutzen (Name der exe, nur lesend nachgeschlagen), und ändert deren Lautstärke nur auf Nutzeraktion. Ab 0.1.10 ändert somika auf Klick zwei Windows-Einstellungen in der Registry des Benutzers: Monoaudio (wirkt nach Ab- und Anmelden) und „Bei Anrufen“ (Ducking). Ab 0.1.11 zeigt „Über somika“ (F1) Version, Hersteller, Lizenz und die Links zu neuen Versionen und zur Sicherheitsmeldung. Ab 0.2.1 zeigt somika das Bild der gewählten Kamera, solange das Fenster nicht minimiert ist (Kamera-LED und Windows-Anzeige leuchten dann); anhalten mit „■ Vorschau anhalten“; kein Bild wird gespeichert. Ab 0.2.3 ändert somika auf Nutzeraktion Bildeinstellungen der Kamera (Helligkeit, Kontrast, Weißabgleich, Belichtung, Fokus; ab 0.2.4 auch die weiteren Regler wie Netzfrequenz, Gegenlicht, Zoom); die Kamera behält sie, bis sie abgesteckt wird, und andere Programme sehen sie auch |
| 5 | bekannte/vorhersehbare Umstände mit erheblichem Cybersicherheitsrisiko | Start einer exe aus unbekannter Quelle (nur von GitHub-Releases laden, Signatur prüfen); dauerhafter Start als Administrator (nicht nötig, nicht empfohlen); Kopie in Ordner, in den andere Benutzer schreiben können (DLL-Risiko gemindert, trotzdem vermeiden); **Windows Studio Effects** konnten mangels Testgerät nicht auf echter Hardware geprüft werden (Risikobewertung R-11) |
| 6 | Internetadresse der EU-Konformitätserklärung | entfällt (CRA nicht anwendbar, keine Konformitätserklärung); stattdessen Hinweis „Open Source, nicht im Rahmen einer Geschäftstätigkeit bereitgestellt; Sicherheitsanforderungen des CRA freiwillig angewandt“ |
| 7 | Art der technischen Sicherheitsunterstützung und Ende des Support-Zeitraums (mindestens Monat und Jahr) | Sicherheitsupdates kostenlos über GitHub-Releases bis **Monat/Jahr von 1.0.0 plus 5 Jahre** (festgelegt 16.12.2026, [09](09-support-zeitraum.md)); das genaue Datum wird mit 1.0.0 eingetragen |
| 8 a | erforderliche Maßnahmen bei Inbetriebnahme und während der Lebensdauer | exe herunterladen, Signatur/Prüfsumme prüfen (`Get-FileHash -Algorithm SHA256 .\somika.exe`), starten; regelmäßig auf neue Version prüfen (Hilfe › Nach Updates sehen öffnet die Release-Seite) |
| 8 b | wie Änderungen am Produkt die Sicherheit der Daten beeinflussen können | Änderungen an Geräten wirken systemweit wie in den Windows-Einstellungen; Administrator-Aktionen fragen über UAC |
| 8 c | wie sicherheitsrelevante Updates installiert werden | alte exe durch neue ersetzen; Einstellungen bleiben erhalten |
| 8 d | sichere Außerbetriebnahme und Löschen der Nutzerdaten | `somika.exe`, `somika.ini` daneben und Ordner `%APPDATA%\somika` löschen; Kamera-Standardwerte vorher mit „↺“ zurücksetzen, falls gewünscht |
| 8 e | wie automatische Updates abgeschaltet werden | entfällt: somika installiert keine Updates selbst |
| 8 f | bei Einbau in andere Produkte: nötige Informationen | entfällt (eigenständige Anwendung) |
| 9 | wo die SBOM abrufbar ist (falls bereitgestellt) | am GitHub-Release `somika-X.Y.Z.cdx.json`; zusätzlich in der exe eingebettet (`cargo auditable`) |

## Gespeicherte Daten

| Datei | Inhalt | personenbezogen |
|---|---|---|
| `somika.ini` | Fenstergröße/-lage, „maximiert“, Monitor (technische Kennung des Monitors mit Hersteller- und Modellkürzel und Anzeige-Name, ab 0.0.14), später gewählte Kamera (Geräte-ID), Sprache, Vorschau an/aus | nein |
| `%APPDATA%\somika\protokoll.txt` (nur ohne Ereignisprotokoll) | Zeit, Administrator-Aktion, Gerät, Ergebnis | nein (Geräte-IDs) |
| Kamera-Standardwerte | gespeichert von **Windows** (Frame Server), nicht von somika | nein |
