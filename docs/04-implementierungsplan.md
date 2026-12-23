> **Deutsch** | [English](en/04-implementierungsplan.md)

# 4 Implementierungsplan

Stand 0.0.1 (16.12.2026). Jeder Meilenstein endet mit einer Version, einem Tag, einem Sicherheitsbericht und einer Sicherung (Google Drive + PPC-Seal). Aufwand in Personentagen (PT) für einen Entwickler mit KI-Unterstützung.

```mermaid
gantt
  dateFormat YYYY-MM-DD
  title somika bis 1.0.0
  section Grundlage
  M0 Vorversuch APIs (0.0.x)        :m0, 2027-01-04, 5d
  M1 Gerüst + Ausgabe (0.1.0)        :m1, after m0, 8d
  section Funktionen
  M2 Eingabe + Mixer (0.2.0)         :m2, after m1, 6d
  M3 Kamera Vorschau + Regler (0.3.0):m3, after m2, 8d
  M4 Kamera erweitert + Admin (0.4.0):m4, after m3, 6d
  section Abschluss
  M5 Feinschliff, Bedienungshilfen (0.5.0) :m5, after m4, 5d
  M6 Release-Kandidat, CRA-Abnahme (1.0.0) :m6, after m5, 5d
```

## M0 Vorversuch (0.0.3 bis 0.0.x, 5 PT)

Ziel: alle mit „prüfen in M0“ markierten Punkte aus [01-windows-analyse.md](01-windows-analyse.md) auf echten Geräten bestätigen.

**Stand 0.0.3 (16.12.2026):** M0-1 und M0-2 umgesetzt, M0-3 als Befehl vorbereitet. Das Prüfprogramm `somika probe` ist fertig und wird von der CI für x64 und ARM64 gebaut; die Läufe auf echten Rechnern (insbesondere **WOLFI-W1126**) stehen aus. **Stand 0.0.5 (17.12.2026):** erster Lauf auf WOLFI-W1126 ausgewertet ([m0/2026-12-17-wolfi-w1126.md](m0/2026-12-17-wolfi-w1126.md)); Frame-Server-Prüfung korrigiert, Programmnamen im Lautstärkemixer ergänzt; **Zweiter Lauf mit 0.0.5 ausgewertet** ([m0/2026-12-17-wolfi-w1126-0.0.5.md](m0/2026-12-17-wolfi-w1126-0.0.5.md)): Frame Server vorhanden, Programmnamen funktionieren. M0-2 ist damit abgeschlossen. **Stand 0.0.9 (17.12.2026):** Befehle für **M0-4** (`somika kamera-standard`) und **M0-5** (`somika mono`, `somika ducking`) gebaut;**Stand 0.0.11 (17.12.2026): M0 abgeschlossen.** Kamera-Standardwert und Ducking funktionieren, Monoaudio erst nach Ab- und Anmelden ([m0/2026-12-17-wolfi-w1126-m0-4-m0-5.md](m0/2026-12-17-wolfi-w1126-m0-4-m0-5.md)). Als Nächstes M1 (0.1.0).

### So führst Du den Vorversuch auf einem Rechner aus (z. B. WOLFI-W1126)

1. **Programm holen:** Auf GitHub im Repository `WPreier/somika` → Reiter **Actions** → oberster grüner Lauf „CI“ → unten unter **Artifacts** `somika-x86_64-pc-windows-msvc` (normale PCs) oder `somika-aarch64-pc-windows-msvc` (PCs mit Snapdragon-/ARM-Prozessor, z. B. viele Copilot+ PCs) herunterladen und entpacken. Welche Art WOLFI-W1126 hat: Einstellungen › System › Info › „Systemtyp“ („ARM-basierter Prozessor“ = ARM64).
2. **Prüfsumme vergleichen** (optional): `Get-FileHash -Algorithm SHA256 .\somika.exe` muss mit `somika.exe.sha256` übereinstimmen.
3. **Starten:** PowerShell im entpackten Ordner öffnen und eingeben:
   ```powershell
   .\somika.exe probe --datei "probe-$env:COMPUTERNAME.md"
   ```
   Windows zeigt ggf. „Der Computer wurde durch Windows geschützt“, weil das Programm noch nicht signiert ist ([07](07-code-signing.md)): „Weitere Informationen“ → „Trotzdem ausführen“. Die Kamera-Leuchte kann kurz aufleuchten; es wird kein Bild aufgenommen und nichts verändert.
4. **Vorher am besten:** Headset und Kamera anschließen, und in einer zweiten App (z. B. Browser mit Musik) Ton abspielen, damit der Lautstärkemixer etwas zeigt. Für Windows Studio Effects in Einstellungen › Bluetooth & Geräte › Kameras kurz prüfen, dass sie angeboten werden.
5. **Ergebnis:** Die Datei `probe-WOLFI-W1126.md` enthält Gerätenamen, Formate, Reglerbereiche und welche Schnittstellen vorhanden sind (keine persönlichen Daten außer dem Rechnernamen und den Gerätenamen). Bitte ins Repository unter `docs/m0/` legen (Übersicht: [m0/README.md](m0/README.md)) (oder mir in den Chat kopieren); ich werte sie aus und trage die Ergebnisse in [01](01-windows-analyse.md) ein.
6. **Standardgerät setzen testen (M0-3):** Eine Geräte-ID aus dem Bericht kopieren (Zeile „ID“, z. B. `{0.0.0.00000000}.{…}`) und:
   ```powershell
   .\somika.exe standard "{0.0.0.00000000}.{…}"
   ```
   Danach in Einstellungen › System › Sound nachsehen, ob das Gerät als Ausgabe gewählt ist. Zurückstellen mit der ID des vorherigen Geräts.

### So testest Du M0-4 und M0-5 (ab somika 0.0.9)

Diese Befehle **ändern Einstellungen**. Jeder Befehl zeigt danach an, wie man zurückstellt. Programm holen wie oben (Schritt 1), Version prüfen mit `.\somika.exe version` (mindestens 0.0.9).

**M0-4: Kamera-Standardwert für alle Apps** (wie „Standard“ in den Windows-Kameraeinstellungen)

1. Kameras und gespeicherte Werte anzeigen:
   ```powershell
   .\somika.exe kamera-standard
   ```
   Erwartet: „Kamera 1: HD Pro Webcam C920 – keine Standardwerte gespeichert“.
2. Helligkeit deutlich erhöhen (Bereich der C920: 0 bis 255, Vorgabe 128):
   ```powershell
   .\somika.exe kamera-standard 1 helligkeit 200
   ```
3. **Windows-Kamera-App** öffnen (Start › „Kamera“). Ist das Bild deutlich heller?
4. **Einstellungen › Bluetooth und Geräte › Kameras › HD Pro Webcam C920**: Steht der Regler „Helligkeit“ bei etwa 200?
5. Gegenprobe: Dort in den Einstellungen die Helligkeit auf einen anderen Wert schieben, dann noch einmal `.\somika.exe kamera-standard`. Zeigt somika den neuen Wert? (Dann benutzen somika und Windows denselben Speicher.)
6. Optional: Rechner neu starten und Kamera-App öffnen. Ist das Bild immer noch heller?
7. Zurückstellen:
   ```powershell
   .\somika.exe kamera-standard 1 helligkeit entfernen
   ```
   Tipp: Mit `.\somika.exe kamera-standard 1 netzfrequenz 1` speicherst Du 50 Hz dauerhaft für alle Apps; das verhindert Flimmern bei Kunstlicht (Befund W-11).

**M0-5: Monoaudio**

1. Zustand anzeigen: `.\somika.exe mono` (erwartet: aus).
2. Einschalten: `.\somika.exe mono an`
3. Hörprobe (ausführlich: [m0, „So hört man Monoaudio“](m0/2026-12-17-wolfi-w1126-m0-4-m0-5.md#so-hört-man-monoaudio)): `mmsys.cpl` › Wiedergabe › Gerät › Konfigurieren › Testen spielt den Ton erst links, dann rechts; mit Monoaudio kommt er beide Male aus beiden Seiten. Am besten mit Kopfhörer. Kommt der Ton sofort aus beiden Seiten gleich? Falls nicht: Musik-App neu starten. Falls immer noch nicht: ab- und wieder anmelden.
4. Einstellungen › Barrierefreiheit › Audio (Seite neu öffnen): Steht „Monoaudio“ auf **Ein**?
5. Zurückstellen: `.\somika.exe mono aus`

**M0-5: Kommunikationsaktivität (Ducking)**

1. Zustand anzeigen: `.\somika.exe ducking` (erwartet: „andere Töne um 80 % verringern“, Registry nicht gesetzt).
2. Ändern: `.\somika.exe ducking nichts`
3. `mmsys.cpl` starten (Windows-Taste + R) › Reiter **Kommunikation**: Ist „Nichts unternehmen“ gewählt?
4. Zurückstellen: `.\somika.exe ducking standard`

**Bitte melde mir danach** (Text in den Chat genügt), je Punkt ja/nein: M0-4 Schritt 3, 4, 5, 6 · Monoaudio Schritt 3 (sofort / nach App-Neustart / erst nach Anmelden / gar nicht), Schritt 4 · Ducking Schritt 3. Und die Ausgaben der Befehle, falls eine Fehlermeldung kam.

Damit Claude den Vorversuch selbst ausführen kann, müsste WOLFI-W1126 mit einer Claude-Sitzung verbunden sein (Claude Desktop App auf dem Rechner, oder `claude remote-control` im Projektordner); aus der Cloud-Sitzung ist Dein Netz nicht erreichbar (Frage F-10).

| Nr. | Aufgabe | Abnahme |
|---|---|---|
| M0-1 | Rust-Projekt, `windows`-Features festlegen, `Cargo.lock`, `deny.toml`, statische C-Laufzeit, CI `windows-2025` (x64, ARM64), SBOM | CI grün, exe < 500 kB · **erledigt 0.0.3**: CI grün, `somika.exe` x64 = 281 kB |
| M0-2 | Kommandozeilen-Probe `somika probe` (**umgesetzt 0.0.3**, Läufe ausstehend): listet Audio-Endpunkte, Standardgeräte, Lautstärken, Formate, Kameras, ProcAmp-Bereiche, erweiterte Steuerungen | Ausgabe auf **WOLFI-W1126** (Windows 11 26H2, x64, USB-Kamera, **ohne** Studio Effects; Lauf 17.12.2026). Ein Rechner mit Studio Effects steht nicht zur Verfügung (F-11). |
| M0-3 | `IPolicyConfig::SetDefaultEndpoint` und `SetDeviceFormat` auf Windows 11 24H2/25H2 | Standardgerät wechselt, Windows-Einstellungen zeigen es |
| M0-4 | `IMFCameraConfigurationManager`: Helligkeit als Standard speichern, Windows-Kamera-App übernimmt den Wert (Befehl `kamera-standard` ab 0.0.9) | Wert bleibt nach Neustart · **bestanden 17.12.2026** auf WOLFI-W1126 (W-21; Neustart nicht gesondert gemeldet) |
| M0-5 | Monoaudio und Ducking über Registry; nötiger Neustart des Audiomoduls? (Befehle `mono`, `ducking` ab 0.0.9) | dokumentiert · Ducking **bestanden** 17.12.2026 (W-22); Monoaudio **wirkt erst nach Ab- und Anmelden** (W-23, Vorschlag V-07) |
| M0-6 | Ergebnis: Analyse aktualisiert, Entscheidungen eingetragen | Doku-Commit · **erledigt 0.0.11** (offen nur die Entscheidung F-12 zu Monoaudio) |

## M1 Gerüst und Ausgabe (0.1.0, 8 PT) – abgeschlossen 19.12.2026

**Stand 0.0.13 (17.12.2026):** erster Schritt gebaut. Ohne Angaben gestartet öffnet `somika.exe` jetzt ein Fenster mit dem Bereich **Ausgabe**: Gerät (nur aktive Geräte), Rolle mit Knopf „Als Standard“, Lautstärke mit Zahl und Stumm, Balance, Format, „In Windows öffnen“, Hinweiszeile. Eingabe und Kamera sind Platzhalter. Layout nach [03](03-oberflaeche.md) mit drei, zwei oder einer Spalte je nach Breite, Systemschrift, DPI je Monitor. Änderungen von außen (z. B. Lautstärketasten) liest das Fenster alle 0,4 s nach. **Test auf WOLFI-W1126 bestanden** (alle 9 Punkte, [docs/m1](m1/2026-12-17-wolfi-w1126-fenster.md)).

**Stand 0.0.14 (17.12.2026):** `somika.ini` (M1-2, Teil): Das Fenster merkt sich Lage, Größe, „maximiert“ **und den Monitor** (Wunsch W-25) und öffnet sich beim nächsten Start wieder dort. Neue Befehle `somika einstellungen` und `somika einstellungen zuruecksetzen`.

**Stand 0.0.15 (17.12.2026):** Benachrichtigungen von Windows (M1-4): Windows meldet angesteckte oder abgezogene Geräte, einen Wechsel des Standardgeräts, geänderte Formate und jede Änderung von Lautstärke, Stumm und Balance sofort an somika. Das Nachlesen alle 0,4 s entfällt; ein Rückfall-Takt alle 5 s bleibt (und 0,4 s, falls Windows die Anmeldung verweigert). **0.0.14 und 0.0.15 auf WOLFI-W1126 bestanden** ([docs/m1](m1/2026-12-17-wolfi-w1126-0.0.15.md)).

**Stand 0.0.16 (17.12.2026):** **Zugriffstasten** (Alt + unterstrichener Buchstabe): **G**erät, Als **S**tandard, **L**autstärke, St**u**mm, **B**alance, In **W**indows öffnen. **Tooltips** mit vollem Gerätenamen (über der Auswahlliste) und vollem Format, wenn der Text abgeschnitten ist. Gerätenamen und Meldungen mit „&“ werden richtig angezeigt.

**Stand 0.0.17 (17.12.2026):** **Testton** (M1-3) über den Knopf „▶ Testton“ (Alt + T): Sinus 440 Hz, 1 Sekunde, leise (−12 dBFS), bei Stereo erst 0,5 s links, dann 0,5 s rechts, auf dem in somika gewählten Gerät (nicht unbedingt dem Standardgerät). Eigener Thread, gemeinsamer Modus mit dem Mischformat des Geräts. **0.0.16 und 0.0.17 auf WOLFI-W1126 bestanden** ([docs/m1](m1/2026-12-17-wolfi-w1126-0.0.17.md)).

**Stand 0.0.18 (17.12.2026):** **Dunkelmodus und Hochkontrast** (M1-1): somika folgt „Standard-App-Modus“ (Einstellungen › Personalisierung › Farben) und schaltet um, sobald man ihn in Windows ändert, ohne Neustart. Dunkle Titelleiste (`DWMWA_USE_IMMERSIVE_DARK_MODE`), dunkle Knöpfe, Auswahlliste und Tooltips (Windows-Themen `DarkMode_Explorer`, `DarkMode_CFD`), Texte und Hintergrund in den Farben von Windows 11 (#202020, weiß, gesperrt #9D9D9D; Kontrast geprüft). Bei **Hochkontrast** malt somika nichts selbst; alle Farben kommen von Windows. **Auf WOLFI-W1126 bestanden** ([docs/m1](m1/2026-12-19-wolfi-w1126-0.0.18.md)).

**Stand 0.0.19 (19.12.2026):** **Release-Workflow** (M1-6, `.github/workflows/release.yml`): Jede neue Version in `main` erzeugt automatisch ein GitHub-Release `vX.Y.Z` mit Tag: `somika-X.Y.Z-x64.exe`, `somika-X.Y.Z-arm64.exe`, `SHA256SUMS`, Sicherheitsbericht (`ci/sicherheitsbericht.sh`), SBOM, Siegel-Liste, Lizenz. Vorher werden Clippy, Tests, `cargo deny` und das Manifest noch einmal geprüft. 0.0.x erscheint als Vorabversion. Herunterladen über https://github.com/WPreier/somika/releases (**seit 20.12.2026 öffentlich, ohne Anmeldung**; vorher nur für Berechtigte, Korrektur 0.1.0). Damit sind alle Teile von M1 gebaut; nächster Schritt: Version 0.1.0. Erstes Release [v0.0.19](https://github.com/WPreier/somika/releases/tag/v0.0.19) entstanden und nachgeprüft (Prüfsumme der x64-exe stimmt).

**Stand 0.0.20 (19.12.2026):** **Versionsangaben in der exe** (`VS_VERSIONINFO`): Dateiversion, Produktversion, Produktname, Hersteller, Copyright, Beschreibung; unter Eigenschaften › Details sichtbar. Erzeugt von `build.rs` mit `src/versionsressource.rs` (ohne Ressourcen-Compiler, unter Linux getestet); CI und Release-Workflow prüfen, dass die Angaben zur Datei `VERSION` passen.

**M1 abgeschlossen mit 0.1.0 (19.12.2026):** alle Aufgaben M1-1 bis M1-6 gebaut und auf WOLFI-W1126 geprüft (W-24 bis W-31, [docs/m1](m1/README.md)); Sicherheitsaudit [sicherheit/audits/2026-12-19.md](../sicherheit/audits/2026-12-19.md). Bewusst ohne Code-Signatur (Entscheidung des Herstellers 19.12.2026; F-09 offen). Neu in 0.1.0: CI prüft, dass keine Netzwerk-Bibliothek eingebunden ist; RustSec-Prüfung wöchentlich. Als Nächstes **M2** (0.2.0).

### So testest Du das Fenster (ab somika 0.0.13)

1. exe holen wie bei M0 (GitHub › Actions › neuester Lauf › Artifacts) und **doppelklicken**. Es öffnet sich ein Fenster „somika 0.0.13“, ohne schwarzes Konsolenfenster.
2. **Gerät:** Die Liste zeigt nur aktive Ausgabegeräte (z. B. Teufel CINEBAR ONE, BenQ, PL3482WQ), das Standardgerät ist gewählt. Rolle: „Standard und Kommunikation“.
3. **Lautstärke:** Regler bewegen. Ändert sich die Lautstärke hörbar, und zeigt das Lautstärke-Symbol in der Taskleiste denselben Wert? Umgekehrt: Lautstärke mit der Taskleiste oder den Tasten ändern. Folgt der Regler in somika innerhalb einer halben Sekunde?
4. **Stumm** anklicken und wieder lösen.
5. **Balance** nach links schieben: Ton nur noch links (Kopfhörer). Wieder in die Mitte.
6. **Als Standard:** anderes Gerät wählen (z. B. BenQ), „Als Standard“ klicken. Wechselt der Ton dorthin, und zeigt Einstellungen › System › Sound das neue Gerät? Danach Teufel wieder als Standard setzen.
7. **In Windows öffnen** öffnet die Sound-Einstellungen.
8. **Fenstergröße:** Fenster schmaler ziehen (unter etwa 960 und unter 640 Punkte Breite): Die Bereiche ordnen sich um, nichts überlappt. Fenster auf einen Monitor mit anderer Skalierung schieben: Schrift und Felder passen sich an.
9. **Tastatur:** Mit Tab durch die Felder, mit Pfeiltasten Regler bewegen.

Bitte melde mir je Punkt ja/nein und was Dir auffällt (gern mit Bildschirmfoto: Windows-Taste + Umschalt + S).

### So testest Du das Merken von Lage und Monitor (ab somika 0.0.14)

1. somika 0.0.14 starten. Beim allerersten Start erscheint das Fenster mittig auf dem **Hauptmonitor**.
2. Fenster auf einen **anderen Monitor** ziehen (gern einen mit anderer Skalierung), Größe ändern, schließen.
3. Neu starten: Erscheint das Fenster auf **demselben Monitor**, an derselben Stelle und in derselben Größe?
4. **Maximieren** auf diesem Monitor, schließen, neu starten: Erscheint es dort maximiert? „Verkleinern“ (mittlerer Knopf oben rechts) bringt die Größe von vorher zurück.
5. Eingabeaufforderung oder PowerShell im Ordner der exe: `.\somika.exe einstellungen | Out-Host` zeigt, wo `somika.ini` liegt (neben der exe, sonst unter `%APPDATA%\somika`) und was darin steht.
6. **Monitor fehlt:** Fenster auf einem Zweitmonitor schließen, diesen Monitor abstecken (oder in Einstellungen › System › Bildschirm „Nur auf 1 anzeigen“), somika starten: Das Fenster erscheint mittig auf dem Hauptmonitor, nicht unsichtbar daneben. Danach Monitor wieder anschließen.
7. **Zurücksetzen:** Fenster schließen, `.\somika.exe einstellungen zuruecksetzen | Out-Host`, somika starten: wieder mittig auf dem Hauptmonitor.

### So prüfst Du die Versionsangaben (ab somika 0.0.20)

1. Von https://github.com/WPreier/somika/releases `somika-0.0.20-x64.exe` und `SHA256SUMS` holen, Prüfsumme wie unten vergleichen.
2. Im Explorer Rechtsklick auf die exe › **Eigenschaften** › Reiter **Details**: Dateibeschreibung „somika – Sound, Mikrofon und Kamera auf einer Seite“, Dateiversion und Produktversion **0.0.20**, Produktname „somika“, Copyright „© 2026 Wolfgang Preier (PPC) …“, Originaldateiname „somika.exe“, Sprache Deutsch (Deutschland).
3. Task-Manager › Details: Spalte „Beschreibung“ zeigt den Text von oben statt nur „somika.exe“.
4. Programm starten: alles wie in 0.0.18.

### So holst und prüfst Du somika ab 0.0.19 (Release-Seite)

1. https://github.com/WPreier/somika/releases öffnen (keine Anmeldung nötig, das Repository ist seit 20.12.2026 öffentlich). Oben steht „somika 0.0.19“ mit dem Vermerk **Pre-release**.
2. Unter **Assets** `somika-0.0.19-x64.exe` herunterladen (für WOLFI-W1126), dazu `SHA256SUMS`.
3. PowerShell im Download-Ordner: `Get-FileHash -Algorithm SHA256 .\somika-0.0.19-x64.exe`. Der Wert (Groß-/Kleinschreibung egal) muss in `SHA256SUMS` in der Zeile von `somika-0.0.19-x64.exe` stehen.
4. exe starten (SmartScreen: „Weitere Informationen“ › „Trotzdem ausführen“), Titel „somika 0.0.19“, alles wie in 0.0.18.
5. `SICHERHEITSBERICHT-0.0.19.md` öffnen: Version, Commit, Ergebnis von `cargo deny`, Prüfsummen und Bausteinliste sind lesbar.

### So testest Du Dunkelmodus und Hochkontrast (ab somika 0.0.18)

1. somika 0.0.18 starten, daneben Einstellungen › Personalisierung › Farben öffnen.
2. „Standard-App-Modus“ auf **Dunkel**: somika wird sofort dunkel: Titelleiste, Hintergrund, Texte hell, Knöpfe und Geräteliste dunkel. Ist alles gut lesbar? Gibt es weiße Flächen oder schwarze Schrift auf dunklem Grund?
3. Geräteliste aufklappen: dunkle Liste mit heller Schrift? Maus über einen abgeschnittenen Namen: dunkler Tooltip?
4. „Stumm“ an und aus: Häkchen und Text gut sichtbar? Gerät ohne Lautstärkeregelung (falls vorhanden): gesperrte Felder grau, aber lesbar.
5. Fenster neu starten (schließen, öffnen): startet gleich dunkel, ohne helles Aufblitzen?
6. „Standard-App-Modus“ zurück auf **Hell**: somika wird sofort wieder hell, wie in 0.0.17.
7. **Hochkontrast:** Einstellungen › Barrierefreiheit › Kontrastdesigns, z. B. „Wüste“ oder „Nachthimmel“ anwenden: somika übernimmt die Farben des Designs (gelbe/grüne Texte usw.). Danach „Keine“ wählen.

### So testest Du den Testton (ab somika 0.0.17)

1. somika 0.0.17 starten, Gerät **Teufel CINEBAR ONE** wählen, „▶ Testton“ klicken (oder Alt + T).
2. Ein kurzer Ton erklingt, **erst links, dann rechts**; während er spielt, ist der Knopf grau. Danach steht in der Hinweiszeile „Testton beendet.“
3. Ein **anderes Gerät** wählen, das nicht Standard ist (z. B. ein Monitor mit Lautsprecher oder der Urbanista-Kopfhörer): Der Ton kommt dort, nicht auf dem Standardgerät.
4. **Balance** ganz nach links, Testton: Nur der linke Teil ist zu hören. Balance wieder in die Mitte.
5. **Stumm** an, Testton: nichts zu hören, aber keine Fehlermeldung.
6. Vergleich: Einstellungen › System › Sound › Gerät › „Testen“ klingt anders (Windows-Klang), die Lautstärke sollte aber ähnlich sein.

### So testest Du Zugriffstasten und Tooltips (ab somika 0.0.16)

1. somika 0.0.16 starten, **Alt** drücken und halten: In „Gerät“, „Als Standard“, „Lautstärke“, „Stumm“, „Balance“ und „In Windows öffnen“ ist je ein Buchstabe unterstrichen.
2. **Alt + L**, dann Pfeiltasten: Der Lautstärke-Regler hat den Fokus und bewegt sich. **Alt + B** genauso für Balance.
3. **Alt + U** schaltet Stumm ein und aus. **Alt + G** setzt den Fokus in die Geräteliste (Alt + Pfeil nach unten klappt sie auf).
4. **Alt + W** öffnet die Sound-Einstellungen. **Alt + S** setzt das gewählte Gerät als Standard (nur wenn es das noch nicht ist).
5. Fenster schmal ziehen, bis der Gerätename abgeschnitten ist („…“), Maus über die Geräteliste halten: Der **Tooltip** zeigt den vollen Namen. Ebenso über dem Format.

### So testest Du die Benachrichtigungen (ab somika 0.0.15)

1. somika 0.0.15 starten, daneben das Lautstärke-Symbol der Taskleiste.
2. **Lautstärke** mit den Tasten oder der Taskleiste ändern: Folgen Regler und Zahl in somika **sofort** (ohne spürbare Verzögerung)?
3. **Stumm** über die Taskleiste: Häkchen in somika sofort gesetzt?
4. **Gerät anstecken:** Bluetooth-Kopfhörer (z. B. Urbanista) verbinden: Erscheint er innerhalb von 1 bis 2 Sekunden in der Geräteliste? Trennen: Verschwindet er?
5. **Standardgerät in Windows wechseln** (Einstellungen › System › Sound): Zeigt die Rolle in somika sofort, ob das gewählte Gerät noch Standard ist?
6. **Gegenprobe ohne Fehler:** somika 2 Minuten offen lassen, Task-Manager › somika: Prozessorlast nahe 0 %.

| Nr. | Aufgabe |
|---|---|
| M1-1 | Fenster, Manifest, DPI (`PerMonitorV2`), Layout-Engine nach [03-oberflaeche.md](03-oberflaeche.md), Systemschrift, Dunkelmodus, Hinweiszeile (**0.0.13:** alles außer Dunkelmodus) (**0.0.16:** Zugriffstasten, Tooltips) (**0.0.18:** Dunkelmodus, Hochkontrast) |
| M1-2 | `win/system`: COM-Hilfen (RAII), `ms-settings`-Sprünge, `somika.ini` (**0.0.14:** `somika.ini` mit Fensterlage und Monitor) |
| M1-3 | Ausgabe: Geräteliste, Standard setzen (Console/Communications), Lautstärke, Stumm, Balance, Format anzeigen, Testton (**0.0.13:** alles außer Testton) (**0.0.17:** Testton) |
| M1-4 | Änderungen von außen live übernehmen (`IMMNotificationClient`, `IAudioEndpointVolumeCallback`) (**0.0.15:** umgesetzt) |
| M1-5 | Tests: Layout-Berechnung (reine Funktionen, unter Linux und Windows testbar), INI-Leser, Wertumrechnung dB/Skalar (**0.0.13:** Layout und Prozent/Balance getestet) |
| M1-6 | SBOM, Sicherheitsbericht, Release-Workflow mit `SHA256SUMS` (**0.0.19:** umgesetzt) |

## M2 Eingabe und Lautstärkemixer (0.2.0, 6 PT) – abgeschlossen 20.12.2026

Eingabegerät, Eingangslautstärke, Pegelanzeige (eigener Capture-Strom, nur solange sichtbar), Mikrofonverstärkung (DeviceTopology), Format, „Mikrofon anhören“ (Loopback in eigenem Strom, mit Rückkopplungswarnung), Lautstärkemixer je App mit Programmsymbol, Ducking-Einstellung, Monoaudio. Monoaudio nach F-12 Variante a: Kontrollkästchen schreibt die Registry, Hinweis „Wirkt nach Ab- und Anmelden“, Verknüpfung „Sofort in Windows umschalten“.

Aufgaben: **M2-1** Bereich Eingabe mit Pegelanzeige (0.1.2) · **M2-2** Mikrofonverstärkung (0.1.4) · **M2-3** „Mikrofon anhören“ (0.1.8) · **M2-4** Lautstärkemixer (0.1.9) · **M2-5** Ducking und Monoaudio (0.1.10) · **M2-6** Info-Dialog und Knopf „Zurücksetzen“ (aus dem Audit 2026-12-19, M-5) und `cargo auditable` (M-4) (0.1.11). Testberichte: [docs/m2](m2/README.md).

**Stand 0.1.2 (20.12.2026):** **Bereich Eingabe** (M2-1) in der mittleren Spalte, gleich aufgebaut wie Ausgabe: Gerät (nur aktive Mikrofone), Rolle mit „Als Standard“, Lautstärke mit Zahl und Stumm, **Pegel**, Format, „In Windows öffnen“. Der Code der Ausgabe wurde dafür zu einem gemeinsamen Audio-Bereich umgebaut (Ausgabe und Eingabe teilen sich Layout, Benachrichtigungen, Tooltips und Farben).

* **Pegelanzeige:** 20 Segmente, grün bis 70 %, gelb bis 90 %, rot darüber (Farben für hell und dunkel mit Kontrast ≥ 3 : 1 getestet, im Hochkontrast Systemfarben). Steigt sofort, fällt in einer Sekunde ab. Windows misst den Pegel eines Mikrofons nur, solange ein Programm aufnimmt; somika öffnet dafür einen eigenen Aufnahme-Strom, **nur solange das Fenster nicht minimiert ist**, und verwirft die Daten sofort, ungelesen. Windows zeigt währenddessen das Mikrofon-Symbol in der Taskleiste („somika verwendet Ihr Mikrofon“). Automatisch, ohne eigenen Knopf (Entscheidung F-14, 20.12.2026). Ist das Mikrofon für Desktop-Apps gesperrt (Einstellungen › Datenschutz und Sicherheit › Mikrofon), steht das einmal in der Hinweiszeile.
* **Zugriffstasten:** Alt+**A** springt zur Auswahl Ausgabe, Alt+**E** zur Auswahl Eingabe (docs/03). Eingabe: Als Standar**d**, Lautstä**r**ke, Stu**m**m, In Windows ö**f**fnen.
* Bekannt: Im ganz schmalen Fenster (unter 640 Punkte) passt die Eingabe nicht mehr ganz hinein; Bildlauf folgt in M5.

**Stand 0.1.4 (20.12.2026):** **Mikrofonverstärkung** (M2-2) als neue Zeile „Verstärkung“ in der Eingabe, wie Weitere Sound-Einstellungen › Aufnahme › Eigenschaften › Pegel › „Mikrofonverstärkung“. somika liest dazu die Audio-Topologie des Treibers (DeviceTopology API, `src/win/topologie.rs`): vom Endpunkt rückwärts bis zum Mikrofon alle Lautstärke-Knoten. Als Verstärkung gilt ein Knoten, dessen Name nach Verstärkung klingt („Boost“, „Verstärkung“), sonst einer, der nur anhebt (ab 0 dB) und nicht der normalen Lautstärke entspricht (`src/verstaerkung.rs`, getestet). Hat das Mikrofon keine Verstärkung (z. B. viele USB-Mikrofone und Webcams), ist der Regler gesperrt und zeigt „–“. Der Tooltip über dem Regler nennt den Namen im Treiber. Änderungen von außen (z. B. in den Windows-Eigenschaften) zeigt somika bei der nächsten Meldung von Windows, spätestens nach 5 s. Neuer Befehl **`somika verstaerkung`** listet für jedes Mikrofon alle Teile der Topologie und die Wahl; damit lässt sich prüfen, ob somika den richtigen Knoten nimmt. Zugriffstaste Alt+**V**.

**Stand 0.1.5 (20.12.2026):** Erster Test (W-33): Die Logitech C920 hat keine Verstärkung, somika erkennt das richtig. Dabei gefunden (W-33a): Über `| Out-Host` kamen Umlaute kaputt an („Lautst├ñrke“). Ab 0.1.5 schreibt somika in eine Pipe oder Datei in der Codepage der Konsole; direkt in die Konsole wie bisher Unicode. CI zeigt `somika verstaerkung` und eine Zeile der Hilfe über eine Pipe an.

**Stand 0.1.6 (20.12.2026):** Die Korrektur aus 0.1.5 wirkte auf WOLFI-W1126 nicht (W-33b, PowerShell 5.1, Codepage 850): Ohne angehängte Konsole fiel somika auf UTF-8 zurück. Jetzt hängt sich somika immer an die Konsole des Aufrufers an (Pipe und Datei bleiben erhalten) und wandelt in deren Codepage um, ohne Konsole in die OEM-Codepage. Neuer Befehl `somika konsole` zeigt Art der Ausgabe und Codepages. **Auf WOLFI-W1126 bestanden** (W-33b): Konsole 850, OEM und ANSI 65001 (UTF-8-Beta eingeschaltet), Umlaute richtig.

**Stand 0.1.8 (20.12.2026):** **Mikrofon anhören** (M2-3): Knopf „Mikrofon anhören“ (Alt+H) unten links in der Eingabe. somika gibt das gewählte Mikrofon sofort über das in somika gewählte **Ausgabegerät** wieder (eigener Thread, `src/win/anhoeren.rs`); Windows wandelt Abtastrate und Kanäle um. Die Einstellung „Dieses Gerät als Wiedergabequelle verwenden“ in Windows bleibt unberührt. Verzögerung etwa 20 bis 70 ms (höchstens 60 ms Vorrat, darüber wird verworfen). **Rückkopplung:** Ist das Ausgabegerät kein Kopfhörer oder Headset (Bauart von Windows), fragt somika vorher („Trotzdem anhören?“, Vorgabe Nein). Anhören endet beim zweiten Klick, beim Minimieren und wenn sich Mikrofon oder Ausgabegerät ändern (R-04). Nichts wird gespeichert.

**Stand 0.1.9 (20.12.2026):** Test W-34 („Mikrofon anhören“) und W-32 (Bereich Eingabe) auf WOLFI-W1126 bestanden. **Lautstärkemixer** (M2-4): Gruppe „LAUTSTÄRKEMIXER“ mit einer Zeile je App, die das in somika gewählte Ausgabegerät nutzt: Name, Lautstärke (0 bis 100, relativ zur Gerätelautstärke wie in Windows), Zahl, Stumm. Bei drei Spalten steht er unter der Ausgabe, bei zwei Spalten unter der Eingabe; im ganz schmalen Fenster fehlt er noch (Bildlauf in M5). Mehrere Sitzungen eines Programms sind eine Zeile. Namen wie im Prüfprogramm (W-07), aber ohne „.exe“; gleiche Namen bekommen die Prozess-ID. somika liest die Sitzungen jede Sekunde nach (nicht, solange es minimiert ist) und ändert nur, was sich geändert hat (`src/mixer.rs` getestet, `src/win/audio.rs` `Mixer`). Passen nicht alle Apps hinein, steht darunter „+ N weitere Apps (Fenster höher ziehen)“. Programmsymbole und Ausgabegerät je App folgen später.

**Stand 0.1.10 (20.12.2026):** **Monoaudio und „Bei Anrufen“** (M2-5), umgesetzt nach den Schreibversuchen M0-5 (W-22, W-23) und Entscheidung F-12 Variante a. In der Ausgabe unter „Format“ das Kästchen **Monoaudio** (Alt+O) und der Knopf **In Windows umschalten** (Alt+I). somika schreibt den Wert in die Registry des Benutzers; Windows übernimmt ihn erst nach Ab- und Anmelden, das steht nach dem Umschalten in der Hinweiszeile. Sofort wirkt das Umschalten über den Knopf in den Windows-Einstellungen. In der Eingabe unter „Format“ die Auswahl **Bei Anrufen** (Alt+N) mit den vier Stufen der Systemsteuerung (Sound › Kommunikation); sie wirkt sofort. Beide Felder folgen Änderungen in Windows spätestens nach 5 s. Neues Risiko R-12 (nur diese zwei Werte, nur auf Klick). Die Bereiche sind eine Zeile höher; der Mixer rückt nach unten.

**Stand 0.1.11 (20.12.2026):** **M2-6**, die letzte Aufgabe von M2. Unten rechts neben der Hinweiszeile die Knöpfe **Zurücksetzen …** (Alt+Z) und **Über somika** (Alt+Ü oder F1). „Über somika“ zeigt Version, Hersteller, Lizenz und Links zu neuen Versionen und zur Sicherheitsmeldung; Links öffnen den Browser erst auf Klick, und nur diese festen Adressen (`src/info.rs`). „Zurücksetzen“ löscht nach Rückfrage die somika.ini und setzt das Fenster mittig. Der Release-Workflow baut die exe jetzt mit **`cargo auditable`** (0.7.8): Die Liste der Abhängigkeiten mit Versionen steckt in der exe (Abschnitt `.dep-v0`), sodass Prüfwerkzeuge wie `cargo audit bin` eine heruntergeladene exe prüfen können; der Workflow bricht ab, wenn sie fehlt. Damit sind die Maßnahmen M-4 und M-5 aus dem Audit erledigt. **Nächster Schritt:** Tests W-35 bis W-37 auf WOLFI-W1126, dann Sicherheitsaudit M2 und Version **0.2.0**.

**M2 abgeschlossen mit 0.2.0 (20.12.2026):** alle Aufgaben M2-1 bis M2-6 gebaut und auf WOLFI-W1126 geprüft (W-32 bis W-37, [docs/m2](m2/README.md)); Sicherheitsaudit [sicherheit/audits/2026-12-20.md](../sicherheit/audits/2026-12-20.md). Gefunden und behoben: ein `unsafe`-Aufruf außerhalb von `src/win/` (Befund M2-B1); die CI prüft das jetzt. Programmumfang sonst wie 0.1.11, weiter ohne Code-Signatur (F-09). Nicht prüfbar mangels Gerät: Setzen der Mikrofonverstärkung (Maßnahme M-6). Als Nächstes **M3** (Kamera, 0.3.0).

### So testest Du „Über somika“ und „Zurücksetzen“ (ab somika 0.1.11)

1. **F1** drücken (oder „Über somika“): Zeigt der Dialog „somika 0.1.11“, „für x64“, Hersteller, Lizenz und den Ort der somika.ini?
2. Auf „GitHub › Releases“ klicken: öffnet der Browser die Release-Seite? „Vertraulich melden“: öffnet sich die Seite mit der Sicherheitsrichtlinie? Mit „OK“ oder Esc schließen.
3. Fenster verschieben und schließen, wieder starten: Lage gemerkt (wie bisher)?
4. **Zurücksetzen …** (Alt+Z): Frage mit „Nein“ vorgewählt? „Nein“: nichts passiert. Noch einmal, „Ja“: Fenster springt mittig auf den Hauptmonitor, Hinweiszeile „Zurückgesetzt: somika.ini gelöscht …“?
5. Fenster verschieben, schließen, neu starten: startet somika mittig (die Lage wurde nach dem Zurücksetzen nicht gespeichert)? Danach verschieben, schließen, neu starten: wieder gemerkt?
6. Optional (PowerShell): `Select-String -Path .\somika-0.1.11-x64.exe -Pattern '.dep-v0' -SimpleMatch -Quiet` zeigt `True`.

### So testest Du Monoaudio und „Bei Anrufen“ (ab somika 0.1.10)

1. somika starten. Zeigt **Monoaudio** denselben Zustand wie Windows (Einstellungen › Barrierefreiheit › Audio)? Zeigt **Bei Anrufen** dasselbe wie `mmsys.cpl` › Reiter Kommunikation (ohne frühere Änderung: „Andere Töne um 80 % verringern“)?
2. **Bei Anrufen** auf „Nichts unternehmen“ stellen. `mmsys.cpl` › Kommunikation neu öffnen: „Nichts unternehmen“ gewählt? Hinweiszeile „… (wirkt sofort)“?
3. Umgekehrt in `mmsys.cpl` eine andere Stufe wählen und „OK“: folgt somika spätestens nach 5 s? Danach auf „Andere Töne um 80 % verringern“ zurückstellen.
4. **Monoaudio** anklicken: Hinweiszeile „Monoaudio ein gespeichert. Wirkt nach Ab- und Anmelden …“? Windows-Einstellungen › Barrierefreiheit › Audio (Seite neu öffnen): steht Monoaudio auf Ein?
5. **In Windows umschalten** (Alt+I): öffnet sich Barrierefreiheit › Audio? Dort aus- und einschalten: folgt somika innerhalb von 5 s? Wirkt es sofort hörbar (Testton in somika: links/rechts kommt beide Male aus beiden Seiten)?
6. Monoaudio wieder **aus** (in somika oder Windows).
7. Tastatur: Alt+O, Alt+I und Alt+N; im Dunkelmodus Text gut lesbar?

### So testest Du den Lautstärkemixer (ab somika 0.1.9)

1. Vorher in zwei Programmen Ton abspielen, z. B. Browser mit Musik und ein Video in einem anderen Programm. somika breit genug ziehen (drei Spalten) und unter **Ausgabe** das Gerät wählen, auf dem der Ton läuft.
2. Stehen unter **LAUTSTÄRKEMIXER** die Systemsounds und beide Programme, mit lesbaren Namen? Zum Vergleich: Windows-Einstellungen › System › Sound › Lautstärkemixer.
3. Regler einer App bewegen: wird nur diese App leiser? Ändert sich der Regler im Windows-Mixer mit? Umgekehrt im Windows-Mixer ändern: folgt somika innerhalb einer Sekunde?
4. **Stumm** einer App anklicken: App still, Windows zeigt sie stumm? Wieder ausschalten.
5. Ein Programm beenden: Verschwindet die Zeile nach spätestens ein paar Sekunden? Ein neues starten: erscheint sie?
6. Unter **Ausgabe** ein anderes Gerät wählen: zeigt der Mixer die Apps dieses Geräts (oft nur Systemsounds oder „Keine App …“)?
7. Fenster schmaler ziehen (zwei Spalten): steht der Mixer unter der Eingabe? Fenster niedriger ziehen: erscheint „+ N weitere Apps“?
8. Tastatur: **Alt+X** springt zum ersten Regler, Pfeiltasten ändern die Lautstärke, Tab geht zu „Stumm“ und zur nächsten Zeile.
9. Dunkelmodus: Sind Namen und „Stumm“ gut lesbar?

### So testest Du „Mikrofon anhören“ (ab somika 0.1.8)

1. Kopfhörer oder Headset anschließen und in somika unter **Ausgabe** wählen. Unter **Eingabe** die C920 wählen.
2. **Mikrofon anhören** klicken. Hörst Du Dich im Kopfhörer, mit kurzer Verzögerung? Der Knopf heißt jetzt „■ Anhören beenden“. Erscheint das Mikrofon-Symbol in der Taskleiste?
3. Noch einmal klicken: Ton weg, Hinweis „Anhören beendet.“
4. Wieder starten, dann somika **minimieren**: Ton weg? Wiederherstellen: Hinweis „Anhören beendet (Fenster minimiert).“
5. Wieder starten, dann unter **Ausgabe** ein anderes Gerät wählen: Anhören endet („Gerät gewechselt“).
6. **Rückfrage:** Unter Ausgabe die Lautsprecher (Teufel) wählen, Lautstärke **leise**, „Mikrofon anhören“: Kommt die Frage „… ist kein Kopfhörer … Trotzdem anhören?“ mit „Nein“ vorgewählt? „Nein“: nichts passiert. Optional „Ja“ mit leiser Lautstärke, dann sofort beenden.
7. Hält die Wiedergabe 2 bis 3 Minuten ohne Knacken oder wachsende Verzögerung?
8. Wird der Kopfhörer unter „Ausgabe“ als Kopfhörer erkannt (keine Rückfrage)? Wenn doch eine Frage kommt: Bauart in Windows bitte melden (Sound › Gerät › Eigenschaften).

### So prüfst Du die Umlaute (ab somika 0.1.6)

```
.\somika-0.1.6-x64.exe konsole | Out-Host
```

Erwartet: „Ausgabe: umgeleitet (Pipe oder Datei)“, „Codepage der Konsole: 850“, „somika wandelt um in Codepage: 850“ und die Probezeile mit richtigen Umlauten (`„“` können als `"` erscheinen, weil es sie in Codepage 850 nicht gibt). Danach noch einmal `.\somika-0.1.6-x64.exe verstaerkung | Out-Host`.

### So testest Du die Mikrofonverstärkung (ab somika 0.1.4)

1. In PowerShell im Ordner der exe: `.\somika-0.1.4-x64.exe verstaerkung | Out-Host`. Bitte die ganze Ausgabe an mich schicken (sie enthält nur Gerätenamen und dB-Werte).
2. Windows öffnen: Weitere Sound-Einstellungen (`mmsys.cpl`) › Aufnahme › Mikrofon › Eigenschaften › **Pegel**. Gibt es dort „Mikrofonverstärkung“? Bereich (z. B. 0 bis +30 dB)?
3. somika starten. Zeigt die Zeile **Verstärkung** denselben Wert wie Windows? Ohne Verstärkung in Windows: Regler gesperrt, „–“.
4. Regler in somika um eine Stufe bewegen (Maus oder Alt+V und Pfeiltasten). Fenster „Pegel“ in Windows schließen und neu öffnen: gleicher Wert? Pegel in somika wird lauter?
5. Umgekehrt in Windows ändern und „Übernehmen“: Folgt somika (spätestens nach 5 s)?
6. Verstärkung wieder auf den alten Wert stellen.

### So testest Du den Bereich Eingabe (ab somika 0.1.2)

1. somika 0.1.2 von der [Release-Seite](https://github.com/WPreier/somika/releases) holen und starten. In der Mitte steht jetzt **EINGABE**.
2. **Gerät:** Die Liste zeigt die aktiven Mikrofone, das Standard-Mikrofon ist gewählt; Rolle wie in Einstellungen › System › Sound › Eingabe.
3. **Pegel:** Ins Mikrofon sprechen. Bewegen sich die Segmente wie die Anzeige „Eingangslautstärke“ in den Windows-Einstellungen? Laut klatschen: gelb/rot? Erscheint das Mikrofon-Symbol in der Taskleiste, und nennt es somika?
4. **Minimieren:** somika minimieren. Verschwindet das Mikrofon-Symbol (bzw. somika daraus) nach ein paar Sekunden? Wiederherstellen: Pegel läuft wieder.
5. **Lautstärke und Stumm:** Regler bewegen und Stumm setzen; folgt die Anzeige in den Windows-Einstellungen? Umgekehrt in Windows ändern: folgt somika sofort?
6. **Als Standard:** anderes Mikrofon wählen, „Als Standard“; danach das bisherige wieder.
7. **Abziehen:** ein USB-Headset abziehen und wieder anstecken: Liste aktualisiert sich, kein Absturz.
8. **Tastatur:** Alt+A, Alt+E, Alt+R, Alt+M ausprobieren.
9. **Dunkelmodus** einschalten: Pegelanzeige gut lesbar? Optional Hochkontrast.
10. Optional: Einstellungen › Datenschutz und Sicherheit › Mikrofon › „Desktop-Apps Zugriff auf Ihr Mikrofon erlauben“ **aus**, somika neu starten: verständlicher Hinweis statt Pegel? Danach wieder einschalten.

Bitte melde mir je Punkt ja/nein und was Dir auffällt.

## M3 Kamera: Vorschau und Regler (0.3.0, 8 PT)

Kameraliste mit Hot-Plug, Vorschau (Source Reader → RGB32 → GDI), Seitenverhältnis und Drehung, ProcAmp- und CameraControl-Regler mit Auto, „Weitere Regler“, Standardwert per Doppelklick, Freigabe der Kamera beim Minimieren, Fehlermeldungen (belegt, kein Zugriff → Link zu `ms-settings:privacy-webcam`).

Begonnen am 20.12.2026 (Auftrag „M3 starten“). Aufteilung:

| Aufgabe | Inhalt | Version | Stand |
|---|---|---|---|
| M3-1 | Bereich **Kamera**: Auswahl, Hot-Plug, Live-Vorschau, Statuszeile, Freigabe beim Minimieren, verständliche Fehler, „In Windows öffnen“ | 0.2.1, 0.2.2 | **fertig**, auf WOLFI-W1126 bestanden (W-38, W-38a) |
| M3-2 | Regler Helligkeit, Kontrast, Weißabgleich (ProcAmp) und Belichtung, Fokus (CameraControl) mit „Auto“; Standardwert per Doppelklick | 0.2.3 | **fertig**, auf WOLFI-W1126 bestanden (W-39) |
| M3-3 | „Weitere Regler“ (aufklappbar), Netzfrequenz als Auswahl 50/60 Hz, Gegenlicht als Schalter, Belichtung als Zeit (schon 0.2.3) | 0.2.4 bis 0.2.6 | **fertig**, auf WOLFI-W1126 bestanden (W-40, W-40a) |
| M3-4 | Drehung (`MF_MT_VIDEO_ROTATION`), Zeitlimit für Kameras ohne Bilder; Schwenken/Neigen ohne Sperre | 0.2.7, 0.2.8 | **fertig**, auf WOLFI-W1126 bestanden (W-41, W-41a) |
| M3-5 | Sicherheitsaudit M3 und **0.3.0** | 0.3.0 | **fertig** |

**Stand 0.2.1 (20.12.2026):** **M3-1.** Die rechte Spalte zeigt jetzt den Bereich **KAMERA** (Alt+K springt zur Auswahl): Gerät, darunter die **Live-Vorschau**, eine Statuszeile und die Knöpfe **Vorschau anhalten** (Alt+C) und **In Windows öffnen** (Alt+Ö). Die Vorschau startet von selbst, sobald das Fenster sichtbar ist (wie die Pegelanzeige, F-14; Rückfrage F-15), und endet beim Minimieren (R-04): Dann ist die Kamera für andere Programme frei, die Kamera-LED geht aus. somika wählt das größte Format bis 1280 × 720 mit mindestens 15 Bildern/s, lässt es von Windows in RGB32 umwandeln und malt es mit GDI, Seitenverhältnis wie die Kamera, höchstens 55 % der Fensterhöhe (`src/vorschau.rs`, `src/win/vorschau.rs`, `layout::kamera`, alles außer dem Windows-Teil unter Linux getestet). Die Statuszeile zeigt Format und Bildrate („Vorschau 1280 × 720, 30 Bilder/s“) oder einen verständlichen Fehler: Kamera von einer anderen App belegt, getrennt, vom Windows-Datenschutz gesperrt (dann öffnet „In Windows öffnen“ Datenschutz › Kamera). Neue oder abgezogene Kameras erkennt somika ohne Neustart (`WM_DEVICECHANGE`, nach 500 ms nachlesen). Kein Bild wird gespeichert, nichts verlässt den Rechner. **Nächster Schritt:** Test W-38 auf WOLFI-W1126, dann M3-2 (Regler).

**Stand 0.2.2 (20.12.2026):** Test W-38 auf WOLFI-W1126 mit 0.2.1: alles bestanden bis auf einen Fehler, **das Bild stand auf dem Kopf** (W-38a). Ursache: Windows liefert RGB32-Bilder von unten nach oben gespeichert; die C920 bzw. der Bildwandler von Windows gibt dazu keinen Zeilenabstand im Format an (`MF_MT_DEFAULT_STRIDE` fehlt), und somika nahm dann „von oben nach unten“ an. Jetzt liest somika die oberste Zeile und den echten Zeilenabstand direkt aus dem Bildpuffer (`IMF2DBuffer2::Lock2DSize`, mit Prüfung, dass alles im gemeldeten Speicher liegt, `vorschau::zeilen_ab` getestet); nur wenn der Puffer das nicht kann, gilt die Regel von Microsoft („Image Stride“): ohne Angabe ist RGB von unten nach oben. **Test W-38a:** somika 0.2.2 starten; steht das Bild richtig (rechte Hand rechts wie im Spiegel der Windows-Kamera-App, oben ist oben)? **Bestanden** am 20.12.2026 („Test ok weiter“).

**Stand 0.2.3 (20.12.2026):** **M3-2, Kamera-Regler.** Unter der Statuszeile je eine Zeile für **Helligkeit, Kontrast, Weißabgleich, Belichtung und Fokus**, aber nur die, die die Kamera meldet (bei der C920 alle fünf): Name, Schieberegler, Wert mit Einheit („4000 K“, Belichtung als Zeit „1/64 s“) und das Kästchen **Auto**, wo die Kamera selbst regeln kann. Bei „Auto“ ist der Schieberegler gesperrt und zeigt, was die Kamera gerade eingestellt hat. **Doppelklick** auf einen Regler stellt den Standardwert der Kamera ein; Bereich und Standard stehen im Tooltip. Gestellt wird über den Thread der Vorschau, der die Kamera ohnehin geöffnet hat (kein zweites Öffnen); er führt die Änderungen zwischen zwei Bildern aus und liest die Werte jede Sekunde nach, damit Änderungen aus anderen Programmen erscheinen. Läuft keine Vorschau (angehalten, Fehler), sind die Regler gesperrt. Werte des Treibers werden geprüft (R-05): ohne Bereich kein Regler, höchstens 10 000 Stellungen, Werte im Bereich und auf dem Raster des Treibers (`src/regler.rs`, 7 Tests; `layout::kamera` mit Regler-Zeilen, Test). Die Vorschau wird um die Regler niedriger. Die Werte behält die Kamera, bis sie abgesteckt wird; „Als Standard für alle Apps“ folgt mit M4. **Nächster Schritt:** Test W-39, dann M3-3.

### So testest Du die Kamera-Regler (ab somika 0.2.3, Test W-39)

1. somika starten. Stehen unter der Vorschau Helligkeit, Kontrast, Weißabgleich, Belichtung und Fokus mit Werten (Weißabgleich in K, Belichtung z. B. „1/32 s“)?
2. **Helligkeit** ziehen: Wird das Bild sofort heller oder dunkler? Zeigt die Windows-Kamera-Seite (Einstellungen › Bluetooth und Geräte › Kameras › C920) danach denselben Wert?
3. **Doppelklick** auf den Helligkeitsregler: Springt er auf den Standardwert (128 bei der C920)?
4. **Weißabgleich:** „Auto“ aus, Regler auf 2800 K: Wird das Bild bläulich? „Auto“ wieder an: Ist der Regler gesperrt, und stellt sich das Bild zurück?
5. **Belichtung:** „Auto“ aus, Regler ganz nach links und rechts: Wird das Bild dunkler und heller (rechts längere Zeit, im Dunkeln ruckelnd)? Danach „Auto“ wieder an.
6. **Fokus:** „Auto“ aus, Regler ziehen: Wird das Bild unscharf und wieder scharf? „Auto“ wieder an.
7. „■ Vorschau anhalten“: Sind die Regler gesperrt? Starten: wieder frei, Werte gleich?
8. Mit der Tastatur: Tab bis zu einem Regler, Pfeiltasten und Bild-auf/ab: Ändert sich der Wert?

Rückmeldung: „Test ok“ oder was anders war.

**W-39 bestanden** am 20.12.2026 mit 0.2.3 („Test ok weiter“).

**Stand 0.2.4 (20.12.2026):** **M3-3, weitere Regler.** Unter den fünf Hauptreglern steht der Knopf **„▸ Weitere Regler (N)“**; er klappt die übrigen Regler auf, die die Kamera meldet, in dieser Reihenfolge: Sättigung, Schärfe, Gamma, Farbton, Verstärkung, Gegenlicht, Netzfrequenz, Farbe ein, Zoom, Schwenken, Neigen, Drehen, Blende (`regler::WEITERE`). Regler mit dem Bereich 0–1 (bei der C920 **Gegenlicht**) sind ein **Schalter** „Ein“ statt eines Schiebereglers (Befund W-10). Die **Netzfrequenz** ist eine **Auswahl** „50 Hz (Europa)“ / „60 Hz (Amerika)“ (UVC: 1 und 2; dazu „Aus“ und „Automatisch“, wenn die Kamera sie meldet); in Europa vermeidet 50 Hz das Flimmern unter Lampen. **Schwenken und Neigen** sind gesperrt, solange der Zoom ganz draußen steht (Befund W-12), und werden frei, sobald man hineinzoomt. Aufgeklappt bleibt die Vorschau mindestens 90 DIP hoch; passen nicht alle Regler hinein, sagt das der Tooltip des Knopfs („Fenster höher ziehen“; Bildlauf folgt mit M5). Zuklappen mit „▾ Weniger Regler“. Getestet: `regler::alle`, `Art`, `auswahl`, `gesperrt` (4 neue Tests), `layout::kamera` mit weiteren Reglern (1 neuer Test); 75 Tests. Bekannt: Mit der Tab-Taste kommt der Knopf „Weitere Regler“ erst nach den aufgeklappten Reglern (Reihenfolge der Tab-Taste wird in M5 geprüft). **Nächster Schritt:** Test W-40, dann M3-4 (Drehung, Zeitlimit), Audit M3 und 0.3.0.

**Stand 0.2.5 (21.12.2026):** 0.2.4 wurde **nicht veröffentlicht**: Die CI baut mit dem neuesten Rust (1.100), dessen Clippy eine neue Regel kennt (`map_or_identity`); eine Zeile in `src/win/fenster.rs` verstieß dagegen, und der Release-Workflow brach vor dem Release ab (so gewollt: ohne grüne Prüfung keine exe). Behoben in 0.2.5, sonst gleich wie 0.2.4. Claude prüft jetzt lokal mit derselben Rust-Version wie die CI. **Test W-40 mit 0.2.5.**

**W-40 am 21.12.2026 mit 0.2.5:** Die Regler funktionieren alle. **Fehler:** Beim Ändern der Fensterhöhe überschreiben sich Regler und Knöpfe im Kamerabereich gegenseitig und zerstören die Darstellung; die anderen Bereiche sind in Ordnung.

**Stand 0.2.6 (21.12.2026):** **Darstellung im Kamerabereich korrigiert (W-40a).** Ursache: Im Kamerabereich verschiebt sich beim Höhe-Ändern alles (die Vorschau wird größer oder kleiner, alle Zeilen darunter rutschen mit). Windows kopierte beim Verschieben eines Steuerelements den alten Bildinhalt an die neue Stelle, statt es neu malen zu lassen; zugleich malte die Vorschau bis zu 30-mal je Sekunde und durfte dabei in Nachbarn hineinmalen, solange diese noch nicht verschoben waren. So wanderten Reste von Bild, Reglern und Knöpfen mit. Behoben: (1) Steuerelemente werden mit `SWP_NOCOPYBITS` verschoben und malen sich an der neuen Stelle ganz neu; (2) alle Steuerelemente haben `WS_CLIPSIBLINGS`, keines malt in ein anderes hinein; (3) nach jeder Anordnung wird der Kamerabereich ganz neu gemalt. Dazu die Anordnung selbst: Bei sehr niedrigem Fenster mit großer Schrift ragten Knöpfe unten aus dem Bereich in die Fußzeile; jetzt fallen zuerst „Weitere Regler“, dann die letzten Hauptregler weg. Neuer Test `layout::kamera_ueberlappt_nie` prüft 7 Breiten × 143 Höhen × 3 Zustände × 2 Schriftgrößen: kein Feld überdeckt ein anderes oder die Fußzeile; 76 Tests. **Test W-40a mit 0.2.6.**

**W-40a bestanden** am 21.12.2026 mit 0.2.6 („Test ok weiter“).

**Stand 0.2.7 (21.12.2026):** **M3-4, Drehung und Zeitlimit.** (1) **Drehung:** Meldet eine Kamera im Bildformat eine Drehung (`MF_MT_VIDEO_ROTATION`, 90°, 180° oder 270°; üblich bei eingebauten Kameras in Tablets und 2-in-1-Geräten), dreht somika jedes Bild aufrecht (`vorschau::drehen`, im Uhrzeigersinn um den gemeldeten Wert; Microsoft beschreibt den Wert als Drehung des Bilds gegen den Uhrzeigersinn). Bei 90° und 270° wird die Vorschau hochkant; die Statuszeile sagt „um 90° gedreht“. Die C920 meldet keine Drehung; ob die Richtung bei einer gedrehten Kamera stimmt, ist mangels Gerät **noch nicht auf Hardware geprüft**. (2) **Zeitlimit:** Bisher wartete die Vorschau unbegrenzt auf das nächste Bild; lieferte ein Treiber keines, blieb die Kamera belegt, auch nach „Anhalten“ oder Minimieren. Jetzt wacht ein zweiter kurzer Thread (`wache_starten`, alle 200 ms): Kommt beim Start 10 s lang, später 5 s lang kein Bild, beendet er die Kamera-Quelle; in der Statuszeile steht „Die Kamera liefert keine Bilder. Kamera abziehen und wieder anstecken, dann „Vorschau starten“.“ Wird die Vorschau angehalten, minimiert oder geschlossen, beendet die Wache die Quelle sofort, auch wenn der Thread gerade auf ein Bild wartet (R-04). Getestet: `vorschau::drehen` mit allen Winkeln und viermal 90°, Größenprüfung, Text mit Drehung (2 neue Tests); 78 Tests. **Test W-41 mit 0.2.7**, danach Sicherheitsaudit M3 und 0.3.0.

### So testest Du Drehung und Zeitlimit (ab somika 0.2.7, Test W-41)

1. somika starten: Kommt das Bild der C920 wie bisher, aufrecht, und steht in der Statuszeile **kein** „gedreht“?
2. „■ Vorschau anhalten“ und Minimieren: Geht die Kamera-LED wie bisher innerhalb von 1 s aus? Wieder starten: Kommt das Bild?
3. Vorschau 2 Minuten laufen lassen, auch bei wenig Licht (Hand vor die Linse): Läuft sie weiter, ohne dass „liefert keine Bilder“ erscheint?
4. Kamera abziehen: Steht wie bisher „Die Kamera wurde getrennt.“?
5. Falls Du ein Tablet oder einen 2-in-1-Rechner mit eingebauter Kamera hast (freiwillig): Steht das Bild dort aufrecht, auch hochkant gehalten?

Rückmeldung: „Test ok“ oder was anders war.

**W-41 am 21.12.2026 mit 0.2.7, getestet mit der OBSBOT Tiny 2:** „Wenn ich den Zoomregler nach links ziehe kann ich Schwenken und Drehen nicht mehr bedienen. Nur einen Millimeter nach rechts und es funktioniert wieder. Drehen hat gar keine Funktion.“ Befund: (1) Die Sperre von Schwenken und Neigen bei Zoom ganz draußen (seit 0.2.4) stammt von der C920, die nur digital schwenkt (Befund W-12). Die Tiny 2 hat einen Motor (Gimbal) und schwenkt und neigt bei jedem Zoom; somika kann über die Windows-Schnittstelle nicht erkennen, ob eine Kamera einen Motor hat. (2) „Drehen“ (`CameraControl_Roll`) meldet die Tiny 2 mit Bereich, sie hat aber nur zwei Motorachsen (Schwenken, Neigen) und dreht das Bild nicht. Auch das kann somika nicht erkennen: Der Treiber nimmt den Wert an.

**Stand 0.2.8 (21.12.2026):** Schwenken und Neigen sind **nie mehr gesperrt**. Der Tooltip sagt: „Bei Kameras ohne Motor wirkt es nur, wenn hineingezoomt ist.“ „Drehen“ bleibt sichtbar, weil andere Kameras es wirklich können; der Tooltip sagt: „Manche Kameras melden diesen Regler, ohne das Bild zu drehen.“ `regler::gesperrt` entfällt, neu `regler::hinweis` (sein Test ersetzt den alten); 78 Tests. **Test W-41a mit 0.2.8** (dazu die Schritte von W-41 mit der C920, falls noch nicht gemacht).

**W-41a bestanden** am 21.12.2026 mit 0.2.8 („Test ok weiter“).

**M3 abgeschlossen mit 0.3.0 (21.12.2026):** alle Aufgaben M3-1 bis M3-5 gebaut und auf WOLFI-W1126 mit Logitech C920 und OBSBOT Tiny 2 geprüft (W-38 bis W-41a, [docs/m3](m3/README.md)); Sicherheitsaudit [sicherheit/audits/2026-12-21.md](../sicherheit/audits/2026-12-21.md). Gehärtet: Bildgröße vom Treiber höchstens 16 384 je Seite (Befund M3-B1, `vorschau::groesse_ok`, 1 neuer Test, 79 Tests). Programmumfang sonst wie 0.2.8, weiter ohne Code-Signatur (F-09). Nicht prüfbar mangels Gerät: Richtung der Drehung (M-8). Weiter offen: F-15 (Vorschau automatisch oder erst auf Klick; gebaut ist automatisch). **Nächster Meilenstein:** M4 (Studio-Effekte gibt es auf WOLFI-W1126 nicht, F-11; Administrator-Aktionen), auf Zuruf „M4 starten“.

### So testest Du Schwenken und Neigen ohne Zoom (ab somika 0.2.8, Test W-41a)

1. OBSBOT Tiny 2 wählen, „▸ Weitere Regler“ aufklappen, Zoom ganz nach links (Doppelklick).
2. Schwenken und Neigen ziehen: Bewegt sich der Kopf der Kamera?
3. Maus auf Schwenken und auf Drehen halten: Stehen die Hinweise im Tooltip?
4. Mit der C920: Lassen sich Schwenken und Neigen bei Zoom ganz links ziehen, ohne dass etwas passiert, und wirken sie hineingezoomt?

Rückmeldung: „Test ok“ oder was anders war.

### So testest Du die Darstellung beim Höhe-Ändern (ab somika 0.2.6, Test W-40a)

1. somika starten, Vorschau läuft, „▸ Weitere Regler“ aufklappen.
2. Fenster am unteren Rand langsam und schnell **niedriger und höher** ziehen, auch bis ganz klein und maximiert: Bleiben Vorschau, Statuszeile, Regler und Knöpfe sauber getrennt, ohne Reste oder Überdeckungen?
3. Dasselbe mit zugeklappten Reglern und im Dunkelmodus.
4. Danach noch einmal einen Regler ziehen: Wirkt er weiter?

Rückmeldung: „Test ok“ oder was anders war (am besten mit Bildschirmfoto).

### So testest Du die weiteren Regler (ab somika 0.2.5, Test W-40)

1. Steht unter Fokus der Knopf „▸ Weitere Regler (N)“? Klicken: Erscheinen Sättigung, Schärfe, Verstärkung, Gegenlicht, Netzfrequenz, Zoom, Schwenken, Neigen (bei der C920; was fehlt, meldet die Kamera nicht)? Wird die Vorschau kleiner?
2. **Gegenlicht:** Ist es ein Kästchen „Ein“? Umschalten: Wird das Bild im Gegenlicht heller?
3. **Netzfrequenz:** Auswahl mit 50 Hz und 60 Hz? Auf 60 Hz stellen und unter einer Deckenlampe schauen: Flimmern Streifen? Wieder auf **50 Hz** stellen.
4. **Zoom:** Steht der Zoom ganz links, sind Schwenken und Neigen gesperrt? Zoom etwas nach rechts: Werden sie frei, und verschiebt Schwenken den Bildausschnitt? Zoom wieder ganz nach links (Doppelklick).
5. Sättigung und Schärfe ziehen und mit Doppelklick zurück: Wirkt es?
6. Fenster niedriger ziehen: Bleibt die Vorschau sichtbar, verschwinden unten Regler, und sagt der Tooltip von „▾ Weniger Regler“, wie viele fehlen?
7. „▾ Weniger Regler“: Sind nur noch die fünf Hauptregler da?

Rückmeldung: „Test ok“ oder was anders war.

### So testest Du die Kamera-Vorschau (ab somika 0.2.1, Test W-38)

1. somika starten. Erscheint rechts „KAMERA“ mit „HD Pro Webcam C920“ (oder wie Windows die Kamera nennt) und nach höchstens 2 s das Live-Bild? Geht die Kamera-LED an, und steht in der Statuszeile z. B. „Vorschau 1280 × 720, 30 Bilder/s“?
2. Fenster breiter, schmäler und höher ziehen: Bleibt das Bild unverzerrt (schwarze Ränder statt gestreckt)? Ruckelt oder flackert es?
3. **Minimieren:** Geht die Kamera-LED innerhalb von 1 s aus? Wiederherstellen: Kommt das Bild zurück?
4. „■ Vorschau anhalten“ (Alt+C): LED aus, Text „Vorschau angehalten“ im Bild, Knopf heißt „▶ Vorschau starten“. Noch einmal klicken: Bild kommt wieder.
5. **Belegt:** Windows-Kamera-App öffnen (somika läuft weiter), dann in somika anhalten und wieder starten. Was steht in der Statuszeile? (Erwartet: „Die Kamera wird gerade von einer anderen App benutzt.“ oder ein Bild, falls Windows die Kamera teilt.)
6. **Abziehen:** C920 während der Vorschau abziehen: Steht „Die Kamera wurde getrennt.“ und nach etwa 1 s „Keine Kamera gefunden.“? Wieder anstecken: Startet die Vorschau von selbst?
7. **Datenschutz:** Einstellungen › Datenschutz und Sicherheit › Kamera › „Desktop-Apps den Zugriff erlauben“ aus, somika anhalten und starten: Steht die Sperre in der Statuszeile? Öffnet „In Windows öffnen“ jetzt diese Seite? Danach wieder einschalten.
8. Dunkelmodus: Sind Auswahl und Knöpfe der Kamera dunkel?

Rückmeldung: „Test ok“ oder was anders war (am besten mit Bildschirmfoto).


## M4 Kamera erweitert und Administrator-Aktionen (0.4.0, 6 PT)

Windows Studio Effects (Hintergrund, Blickkontakt, Auto-Rahmen), Video-HDR, „Als Standard für alle Apps“ und „Zurücksetzen“ (Frame Server), Administrator-Aktionen per eigenem UAC-Aufruf (`--admin`): Gerät deaktivieren/aktivieren, Audioverbesserungen umschalten, Gerät umbenennen. Prüfung der Parameter im erhöhten Prozess (nur bekannte Aktionen, nur vorhandene Geräte-IDs).

Begonnen am 21.12.2026 (Auftrag „M4 starten“). Aufteilung:

| Aufgabe | Inhalt | Version | Stand |
|---|---|---|---|
| M4-1 | Kamera: **„Für alle Apps speichern“** und **„↺“** (Standardwerte des Frame Servers, wie Einstellungen › Kameras) | 0.3.1 bis 0.3.4 | **fertig**, W-42c bestanden |
| M4-2 | Erweiterte Steuerungen: **Video-HDR**, Windows Studio Effects (Hintergrund, Blickkontakt, Auto-Rahmen) nur, wenn die Kamera sie meldet (auf WOLFI-W1126 nicht vorhanden, F-11, R-11) | 0.3.6 | **fertig**, W-44 bestanden (Studio Effects ohne Testgerät, F-11) |
| M4-3 | Administrator-Aufruf `somika --admin <aktion> …` mit UAC: feste Aktionsliste, Prüfung im erhöhten Prozess (R-03) (**vorgezogen in 0.3.4** für die Kamera-Standardwerte); weitere Aktion: Audiogerät deaktivieren/aktivieren | 0.3.4, 0.3.7 | **fertig**, W-45 bestanden |
| M4-4 | weitere Administrator-Aktionen: Audioverbesserungen ein/aus (0.3.8), Gerät umbenennen (0.3.10); UAC jeweils nur, wenn Windows als Benutzer ablehnt | 0.3.8 bis 0.3.10 | **fertig**, W-46a und W-47 bestanden |
| M4-5 | Sicherheitsaudit M4 und **0.4.0**; Befund M4-B1 (DLL-Planting) behoben in 0.3.11; Protokoll (A-12) in 0.4.0 | 0.3.11, 0.4.0 | **fertig**, W-48 bestanden |

**Stand 0.3.1 (21.12.2026):** **M4-1.** Unter „Vorschau anhalten“ und „In Windows öffnen“ steht eine zweite Knopfzeile: **„Für alle A&pps speichern“** (Alt+P) speichert die jetzigen Werte aller Regler der Kamera beim **Frame Server** von Windows als Standard für alle Apps, so wie es die Windows-Einstellungen (Bluetooth und Geräte › Kameras) für Helligkeit und Kontrast tun. Regler mit „Auto“ werden als Automatik gespeichert, die anderen mit ihrem Wert, in den Bereich des Treibers gezwungen (R-05). Die Werte gelten, sobald eine App die Kamera öffnet (Teams, Zoom, Windows-Kamera …). Bisher galten Werte aus somika nur, solange die Kamera offen war. Der Knopf **„↺“** entfernt nach einer Rückfrage (Vorgabe „Nein“) **alle** für diese Kamera gespeicherten Standardwerte, auch die aus den Windows-Einstellungen; danach nimmt die Kamera wieder ihre eigenen. Beides läuft in einem eigenen kurzen Thread (die Oberfläche hängt nicht); das Ergebnis steht in der Statuszeile. Gleicher Schreibweg wie der Befehl `somika kamera-standard` (in M0-4 auf WOLFI-W1126 bestanden, Befunde W-21 bis W-23). Schwenken, Neigen und Zoom werden mitgespeichert (bei der OBSBOT Tiny 2 heißt das: jede App startet mit dieser Kopfstellung). Getestet: `regler::vorgaben` (1 neuer Test), `layout::kamera` mit zweiter Knopfzeile (Tests angepasst, Überdeckungstest mit den neuen Knöpfen); 80 Tests. **Test W-42 mit 0.3.1.**

### So testest Du „Für alle Apps speichern“ (ab somika 0.3.1, Test W-42)

1. somika starten, C920 läuft. Steht unter den Knöpfen „Für alle Apps speichern“ und „↺“? Ist „Für alle Apps speichern“ erst bedienbar, wenn die Regler da sind?
2. Helligkeit deutlich höher stellen, Weißabgleich auf Auto lassen, „Für alle Apps speichern“ (Alt+P): Steht in der Statuszeile „HD Pro Webcam C920: N Werte als Standard für alle Apps gespeichert.“?
3. somika schließen, **Windows-Kamera-App** öffnen: Ist das Bild genauso hell? Einstellungen › Bluetooth und Geräte › Kameras › C920: Steht die Helligkeit auf dem gespeicherten Wert?
4. Mit der OBSBOT Tiny 2: Kopf nach links schwenken, speichern, somika schließen, Kamera-App öffnen: Schaut die Kamera nach links?
5. In somika „↺“: Kommt die Rückfrage mit „Nein“ vorgewählt? „Ja“: Steht „gespeicherte Standardwerte entfernt“? Kamera-App neu öffnen: Wieder die eigenen Werte der Kamera?
6. Dunkelmodus: Sind die zwei neuen Knöpfe dunkel? Tooltips vorhanden?

Rückmeldung: „Test ok“ oder was anders war.

**W-42 am 21.12.2026 mit 0.3.1:** „Fehler: Frame Server nicht gespeichert 0x8007000D. Sonst ist alles ok.“ `0x8007000D` heißt „Daten ungültig“ (`ERROR_INVALID_DATA`): Der Frame Server nahm mindestens einen der Werte nicht an, und weil somika alle auf einmal speicherte, scheiterte alles. In M0-4 war nur ein einzelner Wert gespeichert worden.

**Stand 0.3.2 (21.12.2026):** somika speichert jetzt **jeden Wert einzeln** (Eintrag schreiben, `SaveDefaults`); lehnt der Frame Server einen ab, nimmt somika ihn wieder heraus und macht mit dem nächsten weiter. Die Statuszeile nennt, was nicht angenommen wurde, mit Fehlercode und „(Auto)“ bei Automatik, z. B. „HD Pro Webcam C920: 12 Werte als Standard für alle Apps gespeichert. Nicht angenommen: Zoom 0x8007000D.“ (`regler::speicher_text`, 1 neuer Test; 81 Tests). So zeigt der nächste Test, welche Regler Windows nicht als Standard annimmt; danach entscheiden wir, ob somika diese gar nicht erst anbietet. **Test W-42a mit 0.3.2.**

### So testest Du „Für alle Apps speichern“ noch einmal (ab somika 0.3.2, Test W-42a)

1. Wie W-42, Schritte 2 bis 5, mit der C920 und mit der OBSBOT Tiny 2.
2. Bitte den **ganzen Text der Statuszeile** nach dem Speichern zurückmelden (Maus darauf zeigt ihn als Tooltip, falls er abgeschnitten ist), je Kamera.

Rückmeldung: „Test ok“ und die zwei Statuszeilen.

**W-42a am 21.12.2026 mit 0.3.2:** Statuszeile „Frame Server: nicht gespeichert (Zugriff verweigert (0x80070005))“: Schon der erste Wert wurde abgelehnt. Unterschied zu M0-4, wo der Weg funktionierte (W-21): Damals war die Kamera zu, jetzt hielt die Vorschau von somika sie offen. Annahme: Der Frame Server nimmt Standardwerte nicht an, solange eine App die Kamera benutzt.

**Stand 0.3.3 (21.12.2026):** „Für alle Apps speichern“ und „↺“ **halten die Vorschau kurz an** (die Kamera wird frei, Statuszeile „Vorschau kurz angehalten: speichere für alle Apps …“), warten 1 s, bis sie freigegeben ist, speichern bzw. entfernen und starten die Vorschau wieder. Das Ergebnis steht danach in der **Hinweiszeile** unten im Fenster (die Statuszeile zeigt wieder die Vorschau). Benutzt eine andere App die Kamera gerade (Teams …), kann es weiter „Zugriff verweigert“ geben. **Test W-42b mit 0.3.3.**

### So testest Du „Für alle Apps speichern“ mit angehaltener Vorschau (ab somika 0.3.3, Test W-42b)

1. Keine andere App mit Kamera offen. somika, C920: Helligkeit höher, „Für alle Apps speichern“: Geht die Vorschau kurz aus und wieder an? Was steht in der **Hinweiszeile** unten?
2. somika schließen, Windows-Kamera-App: Ist das Bild heller? „↺“ in somika, Kamera-App neu: wieder normal?
3. Dasselbe mit der OBSBOT Tiny 2.
4. **Nur falls es wieder „Zugriff verweigert“ meldet:** somika schließen, in einer normalen Eingabeaufforderung (nicht „als Administrator“) im Ordner der exe `somika-0.3.3-x64.exe kamera-standard` und dann `somika-0.3.3-x64.exe kamera-standard 1 helligkeit 150` ausführen und die Ausgabe schicken (danach `… kamera-standard 1 helligkeit entfernen`). Das ist der Weg, der in M0-4 funktionierte.

Rückmeldung: „Test ok“ und der Text der Hinweiszeile je Kamera, oder die Ausgabe aus Schritt 4.

**W-42b am 21.12.2026 mit 0.3.3:** Auch mit angehaltener Vorschau „Zugriff verweigert“. Schritt 4: `kamera-standard` listet für die C920 gespeicherte Werte (Helligkeit = 200 aus M0-4, Weißabgleich = 3000), `kamera-standard 1 helligkeit 150` in einer **normalen** Eingabeaufforderung: „Fehler: Zugriff verweigert (0x80070005)“; in einer Eingabeaufforderung **als Administrator** gespeichert und wieder entfernt („Ja das funktioniert“). **Befund:** Windows speichert Kamera-Standardwerte (`SaveDefaults`) nur mit Administratorrechten; der M0-4-Test (W-21) lief offenbar als Administrator, die Angabe „ohne Administratorrechte“ in docs/01 und docs/m0 war falsch und ist korrigiert. Die Windows-Einstellungen können es trotzdem, vermutlich weil sie über einen Systemdienst gehen (nicht geprüft).

**Stand 0.3.4 (21.12.2026):** Der **Administrator-Aufruf** aus M4-3 ist vorgezogen. „Für alle Apps speichern“ und „↺“ tragen das **Schild-Symbol** von Windows. Ein Klick hält die Vorschau kurz an und startet `somika.exe --admin kamera-vorgaben "<Kamera>" helligkeit=150 fokus=auto …` (bzw. `kamera-vorgaben-entfernen "<Kamera>"`) mit **UAC-Abfrage**; nur diese eine Aktion läuft erhöht, ohne Fenster, und meldet ihr Ergebnis als Zahl. Der erhöhte Prozess glaubt dem Aufrufer nichts: Er prüft Aktion, Kamera (muss in der aktuellen Aufzählung stehen), Regler (nur bekannte, jeder einmal, höchstens 32) und Werte (gegen die Bereiche, die er selbst von der Kamera liest), siehe R-03. Ergebnis in der Hinweiszeile, z. B. „HD Pro Webcam C920: 12 Werte als Standard für alle Apps gespeichert.“, „… 11 von 12 Werten …; 1 nahm Windows nicht an.“ oder „Abgebrochen: Ohne Administratorrechte speichert Windows keine Kamera-Standardwerte.“. Der Befehl `kamera-standard` sagt bei „Zugriff verweigert“ jetzt dazu, dass er Administratorrechte braucht. Getestet: `admin` (5 neue Tests: Links, Lesen und Bauen, Ablehnen, Prüfen gegen die Kamera, Texte); 85 Tests. **Test W-42c mit 0.3.4.**

### So testest Du „Für alle Apps speichern“ mit UAC (ab somika 0.3.4, Test W-42c)

1. somika (normal, nicht als Administrator) starten, C920. Haben „Für alle Apps speichern“ und „↺“ das blau-gelbe Schild?
2. Helligkeit höher, „Für alle Apps speichern“: Kommt die UAC-Abfrage (Programm somika, Herausgeber unbekannt, solange die exe nicht signiert ist)? **Ja**: Was steht in der Hinweiszeile unten? Kommt die Vorschau wieder?
3. Noch einmal, in der UAC-Abfrage **Nein**: Steht „Abgebrochen: …“?
4. somika schließen, Windows-Kamera-App: Ist das Bild heller? Einstellungen › Kameras › C920: Helligkeit wie gespeichert?
5. „↺“: zuerst die Rückfrage von somika, dann UAC; danach Kamera-App: wieder normal?
6. Dasselbe mit der OBSBOT Tiny 2 (Kopf nach links, speichern, Kamera-App).

Rückmeldung: „Test ok“ und der Text der Hinweiszeile je Kamera.

**Befund W-43 (21.12.2026, zweiter PC mit OBSBOT Tiny 2 Lite):** Von einer UNC-Freigabe gestartet, zeigt somika die Kamera in der Liste, die Vorschau scheitert aber mit „Element nicht gefunden. (0x80070490)“; lokal gestartet funktioniert sie. Antworten auf die Rückfragen: 0.3.3 vom Netz nicht anders; verbundenes Laufwerk ebenso; unter „Letzte Aktivität“ steht nichts; die Windows-Kamera-App funktioniert. Folgerung: Windows gibt die Kamera an Programme vom Netz nicht frei; das lässt sich in somika nicht beheben (docs/02, 2.4).

**Stand 0.3.5 (21.12.2026):** somika erkennt den Start vom Netz (UNC-Pfad, `\\?\UNC\…` oder Laufwerk vom Typ „Netzlaufwerk“) und schreibt bei `0x80070490` statt „Element nicht gefunden“: „Vom Netz gestartet: keine Kamera. somika auf diesen PC kopieren.“ (ganzer Hinweis im Tooltip). Getestet: `vorschau::ort` (1 neuer Test); 86 Tests.

### So testest Du den Hinweis beim Start vom Netz (ab somika 0.3.5, Test W-43a)

1. Auf dem zweiten PC somika 0.3.5 von der UNC-Freigabe starten: Steht unter der Vorschau „Vom Netz gestartet: keine Kamera. somika auf diesen PC kopieren.“? Zeigt der Tooltip den ganzen Text?
2. Dasselbe über das verbundene Laufwerk (z. B. `Z:`).
3. Die exe auf den PC kopieren und von dort starten: Vorschau wie gewohnt?

Rückmeldung: „Test ok“ oder was abweicht.

**Ergebnis W-42c (21.12.2026):** bestanden („Test ok weiter“, zusammen mit W-44).

**Ergebnis W-43a (21.12.2026):** bestanden („Test ok weiter“).

**Stand 0.3.6 (21.12.2026):** **M4-2.** Unter „Weitere Regler“ stehen nach den bisherigen Reglern bis zu vier **erweiterte Steuerungen**, jede als Auswahl, und nur, wenn die Kamera sie über `IMFExtendedCameraController` meldet:

| Zeile | Steuerung (`KSPROPERTY_CAMERACONTROL_EXTENDED_…`) | Einstellungen (`KSCAMERA_EXTENDEDPROP_…`) |
|---|---|---|
| Video-HDR | `VIDEOHDR` (30) | Aus, Ein, Automatisch |
| Auto-Rahmen | `DIGITALWINDOW` (43) | Aus, Ein (`AUTOFACEFRAMING`) |
| Hintergrund | `BACKGROUNDSEGMENTATION` (41) | Aus, Weichzeichnen (`BLUR`), Porträt-Unschärfe (`BLUR` + `SHALLOWFOCUS`) |
| Blickkontakt | `EYEGAZECORRECTION` (40) | Aus, Ein, Verstärkt (`ON` + `STARE`) |

Angeboten wird nur, was die Kamera in `GetCapabilities` meldet; Bits, die somika nicht kennt (z. B. `MASK`, nur Daten für Apps), fallen weg (R-05, R-11). Setzen: `SetFlags` und `CommitSettings` im Thread der Vorschau, danach wird der Stand neu gelesen und angezeigt. Die Steuerungen gelten wie die anderen Regler nur, solange die Kamera offen ist; „Für alle Apps speichern“ lässt sie weg (der Frame Server speichert sie anders). Die Kommandozeile kennt sie nicht. Auf WOLFI-W1126 meldet keine Kamera diese Steuerungen (M0, W-19); die Zeilen bleiben dort also verborgen. Studio Effects sind **nicht auf echter Hardware geprüft** (F-11, R-11). Getestet: `regler::erweitert_info`, `optionen`, `auswahl` (1 neuer Test); 87 Tests. **Test W-44 mit 0.3.6.**

### So testest Du die erweiterten Steuerungen (ab somika 0.3.6, Test W-44)

1. C920 und OBSBOT Tiny 2 (Lite): „Weitere Regler“ aufklappen. Sind die Zeilen wie bisher, ohne Video-HDR, Auto-Rahmen, Hintergrund, Blickkontakt (die Kameras melden sie nicht)? Überdeckt sich nichts, auch nicht beim Ändern der Fensterhöhe?
2. Falls eine Kamera eine der vier Zeilen zeigt: Einstellung wechseln. Ändert sich das Bild? Bleibt die Auswahl stehen (oder springt sie zurück, dann hat die Kamera abgelehnt)?
3. Hast Du Zugang zu einem Copilot+ PC mit Studio Effects (NPU): dort dasselbe; sonst bleibt das offen (F-11).

Rückmeldung: „Test ok“ oder was abweicht.

**Ergebnis W-44 (21.12.2026):** bestanden („Test ok weiter“).

**Stand 0.3.7 (21.12.2026):** **M4-3, Audiogerät deaktivieren und aktivieren.** Rechtsklick (oder Umschalt+F10) auf die **Geräteauswahl** von Ausgabe oder Eingabe öffnet ein Menü: „„<Gerät>“ deaktivieren …“ für das gewählte Gerät (mit Rückfrage, Vorgabe „Nein“) und darunter „„<Gerät>“ aktivieren“ für jedes deaktivierte Gerät dieser Richtung (oder grau „Keine deaktivierten Geräte“). Das ist dasselbe wie „Zulassen“ / „Nicht zulassen“ in den Windows-Einstellungen (Ton › Geräteeigenschaften) und wie „Deaktivieren“ in der Systemsteuerung › Sound (`IPolicyConfig::SetEndpointVisibility`). somika versucht es zuerst als normaler Benutzer; **nur wenn Windows mit „Zugriff verweigert“ ablehnt**, startet es `somika --admin audio-deaktivieren|audio-aktivieren "<Geräte-ID>"` mit UAC-Abfrage. Der erhöhte Prozess nimmt nur IDs in der Form, die Windows liefert (`{0.0.…}.{…}`, nur Hex-Ziffern, Punkt, Bindestrich, Klammern, höchstens 128 Zeichen), und schaltet nur, wenn es das Gerät gibt und es im passenden Zustand ist (aktiv zum Deaktivieren, deaktiviert zum Aktivieren); R-03. Das Ergebnis steht in der Hinweiszeile, die Gerätelisten folgen von selbst. Neu auf der Kommandozeile: `somika audiogeraet <id> an|aus` (ohne UAC, sagt bei „Zugriff verweigert“, dass Administratorrechte nötig sind). Ob Windows 11 dafür Administratorrechte verlangt, zeigt Test W-45 (docs/01 nahm es an, geprüft war es nicht). Getestet: `admin::id_ok`, Lesen und Bauen der neuen Aktionen, `audio_text` (1 neuer Test), Kommandozeile; 88 Tests. **Test W-45 mit 0.3.7.**

### So testest Du Audiogerät deaktivieren und aktivieren (ab somika 0.3.7, Test W-45)

1. Eingabeaufforderung **als normaler Benutzer**: `somika-0.3.7-x64.exe probe | more`, eine Geräte-ID eines Geräts suchen, das Du gerade nicht brauchst (z. B. ein zweiter Ausgang), dann `somika-0.3.7-x64.exe audiogeraet "<id>" aus`. Steht „deaktiviert“ oder „braucht Administratorrechte“? Danach `… audiogeraet "<id>" an`.
2. somika normal starten, **Rechtsklick auf die Geräteauswahl der Ausgabe**: Erscheint das Menü mit „„<Gerät>“ deaktivieren …“ und „Keine deaktivierten Geräte“? Mit der Tastatur: Geräteauswahl anwählen, Umschalt+F10.
3. Ein Gerät deaktivieren: Rückfrage „Ja“; kommt eine UAC-Abfrage oder nicht? Was steht in der Hinweiszeile? Verschwindet das Gerät aus der Liste (und in Windows › Ton)?
4. Wieder Rechtsklick: Steht das Gerät unter „… aktivieren“? Aktivieren: ist es wieder in der Liste?
5. Dasselbe in der Eingabe mit einem Mikrofon.

Rückmeldung: „Test ok“, und ob eine UAC-Abfrage kam.

**Ergebnis W-45 (21.12.2026):** bestanden („Test ok weiter“).

**Stand 0.3.8 (21.12.2026):** **M4-4, Audioverbesserungen.** Im Menü der Geräteauswahl (Rechtsklick oder Umschalt+F10) steht unter „… deaktivieren …“ der Eintrag **„Audioverbesserungen“** mit Haken, wenn sie an sind. Ein Klick schaltet um, wie der Schalter „Audioverbesserungen“ in den Windows-Einstellungen (Ton › Geräteeigenschaften): somika schreibt `PKEY_AudioEndpoint_Disable_SysFx` (1 = aus) über `IPolicyConfig::SetPropertyValue`. Wie beim Deaktivieren erst als Benutzer, mit UAC-Abfrage (`somika --admin audio-verbesserungen-an|aus "<Geräte-ID>"`) nur nach „Zugriff verweigert“; der erhöhte Prozess schaltet nur aktive Geräte (R-03). Die Änderung wirkt, sobald eine App das Gerät neu öffnet (laufende Wiedergabe behält den alten Zustand); das sagt auch die Hinweiszeile. Neu auf der Kommandozeile: `somika audioverbesserungen <id> an|aus`. Getestet: Lesen und Bauen der neuen Aktionen, Texte, Kommandozeile (Tests erweitert); 88 Tests. **Test W-46 mit 0.3.8.**

### So testest Du die Audioverbesserungen (ab somika 0.3.8, Test W-46)

1. Rechtsklick auf die Geräteauswahl der Ausgabe: Steht „Audioverbesserungen“ mit dem gleichen Zustand wie in Windows › Ton › <Gerät> › Audioverbesserungen?
2. Anklicken: Kommt eine UAC-Abfrage? Was steht in der Hinweiszeile? Zeigt Windows (Einstellungsseite neu öffnen) den neuen Zustand? Ist der Haken beim nächsten Rechtsklick umgesprungen?
3. Zurückschalten. Dasselbe in der Eingabe mit dem Mikrofon.

Rückmeldung: „Test ok“, und ob eine UAC-Abfrage kam.

**Befund W-46 (21.12.2026, WOLFI-W1126, „Digitale Ausgabe (2- AMD High Definition Audio Device)“ und Mikrofon):** Hinweiszeile „… Audioverbesserungen ausgeschaltet. Wirkt, sobald eine App das Gerät neu öffnet.“, **keine UAC-Abfrage**, aber Windows › Sound › Eigenschaften zeigt weiter „Gerätestandardeffekte“. Ursache: somika schrieb `Disable_SysFx` nur in den **Endpunkt-Speicher** (`IPolicyConfig::SetPropertyValue` mit `fx = FALSE`). Die Windows-Einstellungen und die Audioverarbeitung lesen den **Effekt-Speicher** (FxProperties, `fx = TRUE`); beide Speicher sind voneinander unabhängig. Hinweis darauf aus dem offenen Projekt peilinok/winaudio (Pull Request 191, gleiche Schnittstelle), auf WOLFI-W1126 noch zu bestätigen.

**Stand 0.3.9 (21.12.2026):** somika schreibt den Wert jetzt **zuerst in den Effekt-Speicher, dann in den Endpunkt-Speicher**, und liest den Haken im Menü aus dem Effekt-Speicher (ohne Eintrag: an, wie Windows). Verlangt Windows für den Effekt-Speicher Administratorrechte, kommt jetzt die UAC-Abfrage (der Weg über `somika --admin audio-verbesserungen-an|aus` ist seit 0.3.8 da). 88 Tests. **Test W-46a mit 0.3.9.**

### So testest Du die Audioverbesserungen noch einmal (ab somika 0.3.9, Test W-46a)

1. Windows › Sound › „Digitale Ausgabe“ › Eigenschaften offen lassen. In somika Rechtsklick auf die Geräteauswahl der Ausgabe: Passt der Haken zu „Gerätestandardeffekte“ (Haken) bzw. „Aus“ (kein Haken)?
2. „Audioverbesserungen“ anklicken: Kommt eine UAC-Abfrage? Was steht in der Hinweiszeile? Zeigt Windows nach dem Neuöffnen der Eigenschaften „Aus“?
3. Wieder einschalten: Zeigt Windows „Gerätestandardeffekte“?
4. Dasselbe mit dem Mikrofon.

Rückmeldung: „Test ok“, und ob eine UAC-Abfrage kam.

**Ergebnis W-46a (21.12.2026):** bestanden („Test ok weiter“); der Effekt-Speicher war die richtige Stelle.

**Stand 0.3.10 (21.12.2026):** **M4-4, Umbenennen.** Im Menü der Geräteauswahl steht **„Umbenennen …“**. Es öffnet ein kleines Eingabefenster („Neuer Name für „Digitale Ausgabe“:“, Feld mit dem jetzigen Namen markiert, OK und Abbrechen). Geändert wird wie in den Windows-Einstellungen nur der **erste Teil** des Namens (`PKEY_Device_DeviceDesc`); der Teil in Klammern („2- AMD High Definition Audio Device“) kommt vom Treiber und bleibt. Der Name muss 1 bis 64 Zeichen haben, ohne Anführungszeichen, Steuerzeichen und `\` am Ende (er geht auch an `somika --admin audio-umbenennen "<Geräte-ID>" "<Name>"`, falls Windows Administratorrechte verlangt); sonst sagt das Fenster es und bleibt offen. Das Fenster ist eine Vorlage im Speicher (`DialogBoxIndirectParamW`), berechnet in `src/eingabe.rs`, keine Ressourcendatei. Getestet: `eingabe::name_ok`, `eingabe::vorlage` (Aufbau, 4-Byte-Grenzen, Kennungen; 2 neue Tests), neue Admin-Aktion; 90 Tests. **Test W-47 mit 0.3.10.**

### So testest Du das Umbenennen (ab somika 0.3.10, Test W-47)

1. Rechtsklick auf die Geräteauswahl der Ausgabe › „Umbenennen …“: Kommt das Eingabefenster mit dem jetzigen Namen (markiert)? Passt alles hinein, bei 100 % und bei Deiner üblichen Skalierung?
2. Einen Namen mit Anführungszeichen versuchen (z. B. `Büro "links"`): Sagt das Fenster „1 bis 64 Zeichen, ohne Anführungszeichen:“ und bleibt offen?
3. `Büro` eingeben, OK: Kommt eine UAC-Abfrage? Was steht in der Hinweiszeile? Heißt das Gerät in somika und in Windows › Sound jetzt „Büro (2- AMD …)“?
4. Wieder auf den alten Namen zurück umbenennen. Abbrechen ändert nichts.
5. Dasselbe in der Eingabe mit dem Mikrofon.

Rückmeldung: „Test ok“, und ob eine UAC-Abfrage kam.

**Ergebnis W-47 (21.12.2026):** bestanden („Test ok weiter“).

**Stand 0.3.11 (21.12.2026):** **M4-5, Befund M4-B1 aus dem Sicherheitsaudit.** somika.exe lud beim Start Media Foundation (`mf.dll`, `mfplat.dll`, `mfreadwrite.dll`), `propsys.dll`, `dwmapi.dll`, `uxtheme.dll` und `bcryptprimitives.dll` über die Import-Tabelle. Diese DLLs stehen nicht in der festen Systemliste von Windows (KnownDLLs); Windows sucht sie deshalb **zuerst im Ordner der exe**, noch bevor somika die DLL-Suche auf System32 beschränken kann. Wer eine gleichnamige DLL neben somika.exe legt (Downloads, USB-Stick), hätte damit Code in somika ausgeführt, auch im erhöhten Prozess `somika --admin` (R-02, R-03). Der in R-02 genannte Linker-Schalter `/DEPENDENTLOADFLAG:0x800` war nie gesetzt. Behoben: Diese DLLs werden jetzt **bei Bedarf** geladen (`/DELAYLOAD`, `build.rs`), also erst nach `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)`, das jetzt der **allererste Schritt** in `main` ist; dazu `/DEPENDENTLOADFLAG:0x800`. Neues Prüfskript `ci/importe.py` (nur Python-Standardbibliothek) liest die Import-Tabelle jeder exe in CI und Release und bricht ab, wenn beim Start etwas anderes als KnownDLLs geladen würde, eine der genannten DLLs nicht verzögert ist oder `DependentLoadFlags` fehlt; an der exe von 0.3.10 meldet es die Lücke. **Test W-48 mit 0.3.11.**

### So testest Du den Schutz vor fremden DLLs (ab somika 0.3.11, Test W-48)

1. somika 0.3.11 in einen eigenen Ordner legen, z. B. `C:\somika-test`. Starten: Läuft alles wie bisher (Ausgabe, Eingabe, Kamera mit Vorschau, Rechtsklick-Menü)? Das zeigt, dass das spätere Laden klappt.
2. Eine harmlose Windows-DLL unter falschem Namen danebenlegen (PowerShell): `Copy-Item C:\Windows\System32\version.dll C:\somika-test\dwmapi.dll`
3. somika 0.3.11 aus `C:\somika-test` starten: Startet es normal? (Es muss die echte `dwmapi.dll` aus System32 nehmen.)
4. Zum Vergleich somika 0.3.10 in denselben Ordner legen und starten: Vermutlich meldet Windows „Der Prozedureinsprungpunkt … wurde nicht gefunden“ oder somika startet nicht. Das war die Lücke.
5. Die Datei `C:\somika-test\dwmapi.dll` wieder löschen.

Rückmeldung: „Test ok“, und was 0.3.10 in Schritt 4 tat.

**Ergebnis W-48 (21.12.2026):** bestanden („Test ok weiter“).

**M4 abgeschlossen mit 0.4.0 (21.12.2026):** alle Aufgaben M4-1 bis M4-5 gebaut und auf WOLFI-W1126 (C920, OBSBOT Tiny 2) und einem zweiten PC geprüft (W-42c bis W-48, [docs/m4](m4/README.md)); Sicherheitsaudit [sicherheit/audits/2026-12-21-m4.md](../sicherheit/audits/2026-12-21-m4.md). Neu in 0.4.0: **Protokoll** (cra/03 A-12): Jede Aktion, die Windows für alle Benutzer ändert (Kamera-Standardwerte speichern oder entfernen, Audiogerät deaktivieren oder aktivieren, Audioverbesserungen, Umbenennen), ergibt eine Zeile in `somika-protokoll.txt` am Ort von `somika.ini`: Zeit (UTC), Weg (Benutzer oder UAC), Aktion, Gerät, Werte bzw. Name, Ergebnis; auch abgelehnte UAC-Abfragen und Fehler. Geschrieben wird nur vom Fenster, nie vom erhöhten Prozess; höchstens 256 KiB, dann `somika-protokoll.alt.txt`; abschalten mit `[protokoll]` `an=0` in `somika.ini` (`src/protokoll.rs`, 4 Tests; 94 Tests). Kein eigener Test nötig; wer mag: nach einem Umbenennen `somika-protokoll.txt` ansehen.

## M5 Feinschliff (0.5.0, 5 PT)

Bedienungshilfen (UI Automation prüfen mit Accessibility Insights, Sprachausgabe), Hochkontrast, Tastatur, Englisch, Größen bei 100/150/200/300 %, Leistung (Start, CPU, Speicher), ARM64-Build, Authenticode-Signatur, Benutzerhandbuch.

Begonnen am 21.12.2026 mit einem Wunsch des Herstellers: „Überlege bitte einen guten Weg die Kamera in einem 2. Fenster und größer darzustellen“, Vorschlag angenommen („Ja bitte mach das so“).

| Aufgabe | Inhalt | Version | Stand |
|---|---|---|---|
| M5-1 | **Großes Kamerafenster**: eigenes Fenster mit Eintrag in der Taskleiste, Vollbild, Spiegeln, Drittel-Raster, Immer im Vordergrund; bis 1920 × 1080, solange es offen und groß ist | 0.4.2 | **erledigt**, W-49 bestanden |
| M5-2 | Bildlauf für sehr kleine Fenster (Audit M-7), Größen bei 100/150/200/300 % | 0.4.3 | **erledigt**, W-50 bestanden |
| M5-3 | Bedienungshilfen, Hochkontrast, Tastatur, Sprachausgabe | 0.4.4 | **erledigt**, W-51 bestanden |
| M5-4 | Englische Oberfläche | 0.4.5 | gebaut, Test W-52 offen |
| M5-5 | Leistung messen (Start, CPU, Speicher; auch das große Fenster bei 4K), ARM64 | – | offen |
| M5-6 | Benutzerhandbuch (A-13), Signatur (F-09), Sicherheitsaudit M5 und **0.5.0** | 0.5.0 | offen |

**Stand 0.4.2 (21.12.2026):** **M5-1, großes Kamerafenster.** Neben „↺“ steht der Knopf **„⤢ Groß“**; dasselbe tun **F11** im Hauptfenster und ein **Doppelklick auf die Vorschau**. Es öffnet sich ein eigenes Fenster „somika – <Kamera>“ mit eigenem Eintrag in der Taskleiste: nur das Bild, eingepasst, schwarze Ränder, frei in Größe und Lage, auch auf einem zweiten Monitor. Im Fenster: **F11** oder **Doppelklick** schaltet Vollbild auf diesem Monitor, **Esc** beendet erst das Vollbild, dann das Fenster; **Rechtsklick**: Spiegeln (nur die Anzeige, wie die Selbstansicht in Teams; Vorgabe aus), Immer im Vordergrund, Drittel-Raster, Vollbild, Schließen. Lage, Größe, Monitor und die drei Schalter stehen in `somika.ini` (Abschnitt `[kamerafenster]`), Vollbild nicht. Technik: Die Kamera ist **nur einmal offen**; das große Fenster malt dasselbe neueste Bild wie die kleine Vorschau (gemeinsame Malroutine `bild_malen`, GDI). Die Vorschau läuft, solange **eines** der beiden Fenster sichtbar und nicht minimiert ist (R-04, F-14, F-15): Das Hauptfenster darf also minimiert sein. Ist das große Fenster offen und größer als 1280 × 720 Bildpunkte, holt somika das beste Format bis **1920 × 1080** mit mindestens 15 Bildern/s, sonst wie bisher bis 1280 × 720; entschieden wird erst, wenn das Ziehen der Größe vorbei ist. Beim Wechsel startet die Vorschau neu (etwa eine halbe Sekunde ohne Bild). Neues Modul `src/win/fenster/grossbild.rs`. Getestet: Formatwahl mit 1080p (`vorschau::typ_waehlen`, `gross_noetig`), Drittel-Raster, `[kamerafenster]` in `somika.ini`, Layout mit dem neuen Knopf (Überdeckungstest); 96 Tests. **Test W-49 mit 0.4.2.**

### So testest Du das große Kamerafenster (ab somika 0.4.2, Test W-49)

1. somika starten, C920 läuft. „⤢ Groß“ drücken: Öffnet sich ein zweites Fenster mit dem Bild, eigenem Eintrag in der Taskleiste und dem Kameranamen im Titel? Läuft das Bild flüssig? Was steht in der Hinweiszeile unter der kleinen Vorschau (Format, z. B. 1920 × 1080)?
2. Das große Fenster kleiner und größer ziehen, auch auf den zweiten Monitor: Bleibt das Bild unverzerrt? Wird es nach dem Loslassen bei einem kleinen Fenster (unter 1280 × 720) kurz schwarz und dann wieder da (Wechsel auf 720p)?
3. F11 oder Doppelklick ins Bild: Vollbild auf diesem Monitor? Esc: zurück. Noch einmal Esc: Fenster zu.
4. Rechtsklick: Spiegeln (Hand heben: rechts ist dann rechts), Drittel-Raster, Immer im Vordergrund. Wirkt alles? Bleibt der Haken beim nächsten Öffnen?
5. Hauptfenster minimieren: Läuft das große Bild weiter? Beide minimieren: Geht die Kamera-LED aus? Wiederherstellen: Bild kommt wieder?
6. Im Hauptfenster die Kamera wechseln (OBSBOT Tiny 2), einen Regler bewegen: Folgt das große Bild? „Vorschau anhalten“: zeigt es „Vorschau angehalten“?
7. F11 im Hauptfenster und Doppelklick auf die kleine Vorschau: Öffnen beide das große Fenster bzw. holen es nach vorne?
8. somika schließen und neu starten, „⤢ Groß“: Erscheint das Fenster wieder an derselben Stelle und in derselben Größe?
9. Wenn Du magst: Task-Manager › CPU von somika im Vollbild mit 1080p (Zahl genügt).

Rückmeldung: „Test ok“, und die CPU-Zahl aus Schritt 9.

**Ergebnis W-49:** bestanden am 21.12.2026 („Test ok weiter“).

**Stand 0.4.3 (21.12.2026):** **M5-2, Bildlauf (Audit M-7).** Bisher schnitt somika bei niedrigen Fenstern ab, was nicht passte: bei einer Spalte (unter 640 DIP Breite) fehlte der Lautstärkemixer ganz, die Kamera bekam nur den Rest bis zur Fußzeile, und weitere Regler verschwanden. Jetzt rechnet somika aus, wie hoch das Fenster bei dieser Breite sein müsste, damit alles ganz zu sehen ist (`layout::bedarf`: beide Audio-Bereiche, Mixer mit allen Apps, Kamera mit allen gezeigten Reglern und einer Vorschau von mindestens 90 DIP, Fußzeile). Ist das Fenster niedriger, ordnet somika alles in dieser Höhe an und zeigt rechts eine **Bildlaufleiste**; das **Mausrad** blättert drei Zeilen je Raste (über einem Schieberegler oder einer Auswahlliste bewegt das Rad wie bisher dieses Feld), **Tab** und die Pfeiltasten blättern automatisch zum Feld mit dem Fokus. Bei einer Spalte steht der Mixer jetzt unter der Eingabe. Ob die Leiste nötig ist, entscheidet die Breite *mit* Leiste, damit sie an der Grenze nicht hin und her springt. Ist das Fenster groß genug, ändert sich nichts. Getestet: für 9 Breiten von 480 bis 1600 DIP, zwei Zeilenhöhen (100 % und große Schrift) und drei Fälle (keine App, 3 Apps, 12 Apps mit 13 weiteren Reglern) passt in der Bedarfshöhe alles, nichts überdeckt sich, nichts liegt auf der Fußzeile (`bedarf_passt_alles`); Blättern zum Feld (`bildlauf_zum_feld`); 98 Tests. **Test W-50 mit 0.4.3.**

### So testest Du den Bildlauf (ab somika 0.4.3, Test W-50)

1. somika starten, ein paar Apps mit Ton laufen lassen (Browser mit Video, Musik). Das Fenster groß ziehen: Sieht alles aus wie in 0.4.2, ohne Bildlaufleiste?
2. Das Fenster niedrig ziehen (etwa 500 hoch, breit lassen): Erscheint rechts eine Bildlaufleiste? Mit Mausrad (auf freier Fläche), Ziehen am Schieber und Klick in die Leiste nach unten: Kommen Mixer, alle Kamera-Regler und die Knöpfe ganz zum Vorschein? Bleibt die Fußzeile mit „Zurücksetzen“ und „Über somika“ unten am Inhalt?
3. Das Fenster ganz schmal ziehen (eine Spalte): Steht der Lautstärkemixer jetzt unter der Eingabe, und darunter die Kamera mit Vorschau? Blättern bis ganz unten: ist alles erreichbar?
4. „Weitere Regler“ aufklappen: Wird der Bildlauf länger, und sind alle Regler erreichbar? Zuklappen: kürzer?
5. Mit **Tab** durch alle Felder gehen: Blättert das Fenster mit, sodass das Feld mit dem Fokus immer zu sehen ist?
6. Während des Blätterns: Bleibt das Kamerabild sauber (keine Streifen oder Reste an falscher Stelle)? Wird der Pegel weiter angezeigt?
7. Windows-Einstellungen › Anzeige › Skalierung nacheinander auf **100 %, 150 %, 200 %** (und 300 %, wenn der Monitor es anbietet), jeweils somika groß und klein ziehen: Passen Texte in die Felder, nichts abgeschnitten oder übereinander? Fenster auf den anderen Monitor ziehen (andere Skalierung): passt es sich an?
8. Fenster wieder groß: Verschwindet die Leiste, und steht alles wie vorher?

Rückmeldung: „Test ok“, oder was bei welcher Skalierung und Fenstergröße nicht passt (Bildschirmfoto hilft).

**Ergebnis W-50:** bestanden am 21.12.2026 („Test ok weiter“). Damit ist Audit-Maßnahme M-7 erledigt.

**Stand 0.4.4 (21.12.2026):** **M5-3, Bedienungshilfen.** somika verwendet die Steuerelemente von Windows; Tastatur (Tab, Zugriffstasten mit Alt), Hochkontrast und Bildschirmleser funktionieren damit grundsätzlich seit M1. Den Namen, den ein Bildschirmleser vorliest, nimmt Windows aber aus der Beschriftung *vor* dem Steuerelement, und das reichte an mehreren Stellen nicht: Im Mixer hießen alle Kästchen nur „Stumm“, Kamera-Schalter und -Auswahllisten (z. B. Netzfrequenz) hatten gar keinen Namen, und Ausgabe und Eingabe ließen sich nicht unterscheiden („Gerät“, „Lautstärke“, „Stumm“ doppelt). Neu (Modul `src/win/zugang.rs`): somika setzt die Namen ausdrücklich mit der *dynamischen Annotation* von Windows (`IAccPropServices` aus oleacc, über COM mit vollem Pfad geladen, keine neue Abhängigkeit): „Ausgabe: Gerät“, „Ausgabe: Lautstärke“, „Ausgabe: Stumm“, „Eingabe: …“, „Eingabe: Pegel“, im Mixer „Lautstärke ‹App›“ und „Stumm ‹App›“, bei der Kamera „‹Regler›“, „‹Regler› ein“, „‹Regler› automatisch“, dazu „Kamerabild (Doppelklick: groß)“. Die **Hinweiszeile** ist eine *Live-Region*: Ändert sich ihr Text, liest der Bildschirmleser ihn vor, ohne dass der Fokus wandert (z. B. „Gespeichert“ oder eine Fehlermeldung). Im **Hochkontrast** zeigt die Vorschau ohne Bild die Farben von Windows statt Grau auf Schwarz. Nicht automatisch prüfbar (braucht Windows und einen Bildschirmleser); 98 Tests unverändert grün. **Test W-51 mit 0.4.4.**

### So testest Du die Bedienungshilfen (ab somika 0.4.4, Test W-51)

Sprachausgabe ein/aus: **Windows + Strg + Eingabe**. Hochkontrast ein/aus: **linke Alt + linke Umschalt + Druck**.

1. somika starten, Sprachausgabe einschalten. Mit **Tab** durch die Ausgabe gehen: Sagt sie „Ausgabe: Gerät“, „Ausgabe: Lautstärke“ mit Wert, „Ausgabe: Stumm, Kontrollkästchen“? Ebenso in der Eingabe „Eingabe: …“?
2. Im Lautstärkemixer (Alt+X springt hin): Sagt sie bei jedem Regler „Lautstärke ‹App›“ und bei jedem Kästchen „Stumm ‹App›“?
3. Kamera, „Weitere Regler“ aufklappen: Haben alle Regler, die Auto-Kästchen („Helligkeit automatisch“), die Schalter und die Auswahllisten (Netzfrequenz) einen Namen?
4. Etwas auslösen, das die Hinweiszeile ändert (z. B. „Als Standard“ oder bei der Kamera „Für alle Apps speichern“ und dann abbrechen): Liest die Sprachausgabe die Meldung von selbst vor, ohne dass Du dorthin gehst?
5. Nur mit der Tastatur: Alle Zugriffstasten (Alt+unterstrichener Buchstabe) erreichen ihr Feld? F11 öffnet das große Fenster, Umschalt+F10 dort das Menü, Esc schließt es?
6. Hochkontrast einschalten (auch mit Vorschau angehalten): Ist alles lesbar, Ränder und Fokus deutlich, die leere Vorschau in den Farben des Hochkontrasts? Wieder aus: alles wie vorher?
7. Wenn Du magst: Einstellungen › Barrierefreiheit › Textgröße auf 150 % und somika neu starten: passt alles (dank Bildlauf auch in kleinen Fenstern)?

Rückmeldung: „Test ok“, oder welches Feld falsch oder gar nicht angesagt wird.

**Ergebnis W-51:** bestanden am 22.12.2026 („Test ok weiter“).

**Stand 0.4.5 (23.12.2026):** **M5-4, englische Oberfläche.** Neues Modul `src/sprache.rs`: Jeder sichtbare Text steht an der Stelle, an der er gebraucht wird, in beiden Sprachen (`t("Stumm", "Mute")`, mit Werten `f("Lautstärke: {}", "Volume: {}", …)`). So bleibt die Übersetzung neben dem deutschen Text, und es gibt keine Tabelle, die auseinanderlaufen kann. **Welche Sprache:** beim Start einmal festgelegt, nach `[sprache] wahl=` in `somika.ini` (`de`, `en` oder `auto`), bei `auto` oder ohne Eintrag nach der Anzeigesprache von Windows: Deutsch, wenn sie deutsch ist (Deutschland, Österreich, Schweiz …), sonst Englisch. **Übersetzt:** alle Beschriftungen, Knöpfe, Tooltips, Meldungen der Hinweis- und Statuszeile, Rückfragen, Menüs, das große Kamerafenster, „Über somika“, die Namen für den Bildschirmleser, die Kamera-Regler (Anzeigename; auf der Kommandozeile bleiben die deutschen Namen) und „Bei Anrufen“ (wie in der englischen Systemsteuerung); im Englischen Dezimalpunkt statt Komma. **Deutsch bleiben** Prüfbericht (`probe`), Kommandozeile, Protokoll (`somika-protokoll.txt`) und Doku. **Zugriffstasten (Alt+…) auf Englisch:** Output O, Device D, Set as default S, Volume V, Mute M, Balance B, Mono audio U, Switch in Windows W, Open in Windows I, Test tone T; Input N, Set as default F, Volume L, Mute E, Gain G, During calls A, Listen to microphone H, Open in Windows P; Volume mixer X; Camera C, Preview R, Apply to all apps Y; About somika K; ohne Taste: „Open in Windows“ der Kamera und „Reset …“ (eindeutig geprüft). Getestet: Wahl der Sprache (`sprache::wahl`, auch Österreich 0x0C07 und Schweiz 0x0807), Einsetzen von Werten (`werte_einsetzen`); 100 Tests. **Test W-52 mit 0.4.5.**

### So testest Du die englische Oberfläche (ab somika 0.4.5, Test W-52)

1. somika 0.4.5 starten (Windows deutsch): Alles deutsch wie bisher? somika schließen.
2. „Über somika“ zeigt, wo `somika.ini` liegt. Die Datei mit dem Editor öffnen und am Ende zwei Zeilen anfügen: `[sprache]` und darunter `wahl=en`. Speichern, somika starten.
3. Ist alles englisch: Bereiche OUTPUT, INPUT, CAMERA, VOLUME MIXER, Knöpfe, Tooltips (Maus über Felder halten), Hinweiszeile („Changes take effect in Windows immediately.“), Kamera-Regler (Brightness, White balance …), „During calls“-Liste, Rechtsklick-Menü der Geräteauswahl, „About somika“ (F1), großes Kamerafenster samt Rechtsklick-Menü?
4. Passen die englischen Texte überall hinein (nichts abgeschnitten), auch bei schmalem Fenster und 150 %?
5. Zugriffstasten: Alt+O, Alt+V, Alt+N, Alt+X, Alt+C, Alt+R: springt jede zum richtigen Feld bzw. löst den Knopf aus?
6. Wenn Du magst: Sprachausgabe (Windows + Strg + Eingabe): Sagt sie „Output: Volume“, „Volume ‹App›“ usw.?
7. In `somika.ini` `wahl=de` eintragen (oder die zwei Zeilen löschen), neu starten: wieder deutsch?

Rückmeldung: „Test ok“, oder welcher Text falsch, holprig oder abgeschnitten ist (Bildschirmfoto hilft).

**Stand 0.4.6 (23.12.2026):** **M5-4 erweitert: 34 Sprachen, Sprachauswahl in der Fußzeile & vollständige zweisprachige Dokumentation (DE/EN).** Auf Basis von `0.4.5` wurden die 34 wichtigsten lebendigen Sprachen mit > 1 Million Muttersprachlern und lateinischer Schrift fest in `somika.exe` eingebunden (`src/sprache.rs`, `src/sprache/katalog.rs`; 266 UI-Texte, keine neue Abhängigkeit): `en, de, es, pt, fr, it, nl, pl, ro, cs, sk, hu, sv, da, nb, fi, hr, sl, bs, sq, lt, lv, et, ca, gl, tr, az, uz, vi, id, ms, fil, sw, af`. Die automatische Erkennung nutzt `GetUserDefaultUILanguage()` für alle 34 Sprachen mit **Englisch als Rückfallsprache**. Neu in der Fußzeile: eine kompakte **Sprachauswahl-Schaltfläche** (`DE ▾`, `EN ▾` …) neben „Zurücksetzen …“ und „Über somika“ mit Menü „Automatisch (Windows: …)“ und allen 34 Sprachen in Eigensprache; bei Auswahl wird `[sprache] wahl=` sofort in `somika.ini` gespeichert und das Fenster ohne Neustart der exe direkt in der neuen Sprache neu geöffnet. Zudem wurden **alle 44 Markdown-Dokumente** vollständig ins Englische gespiegelt (`README.en.md`, `CHANGELOG.en.md`, `SECURITY.en.md`, `CONTRIBUTING.en.md`, `docs/en/`, `cra/en/`, `sicherheit/en/audits/`). **Test W-53 mit 0.4.6.**

### So testest Du die 34 Sprachen und die Sprachauswahl (ab somika 0.4.6, Test W-53)

1. somika 0.4.6 starten: Steht in der Fußzeile links neben „Zurücksetzen …“ der Sprachknopf (`DE ▾` auf deutschem Windows)?
2. Knopf anklicken: Öffnet sich das Menü mit „Automatisch (Windows: Deutsch)“ (angehakt) und allen 34 Sprachen alphabetisch in ihrer Eigensprache?
3. z. B. **English (en)**, **Español (es)**, **Français (fr)** oder **Türkçe (tr)** wählen: Öffnet sich das Fenster sofort an gleicher Stelle in der neuen Sprache? Passen alle Texte?
4. somika schließen und neu starten: Bleibt die gewählte Sprache erhalten (`somika.ini` → `[sprache] wahl=...`)?
5. Wieder auf **Automatisch (Windows: Deutsch)** stellen: Wechselt sofort zurück auf Deutsch?

## M6 Release-Kandidat und Abnahme (1.0.0, 5 PT)

Sicherheitsaudit nach [cra/03-grundlegende-anforderungen.md](../cra/03-grundlegende-anforderungen.md) mit Selbstangriff (bösartige Gerätenamen, fehlerhafte Treiberwerte, `--admin` mit manipulierten Argumenten, DLL-Suchpfad), Risikobewertung aktualisieren, technische Dokumentation (Anhang VII, freiwillig) vervollständigen, Einstufung „keine Geschäftstätigkeit“ bestätigen (sonst Konformitätserklärung und CE), Support-Zeitraum (5 Jahre) beginnt, Release mit SBOM und Prüfsummen, alles versiegelt.

## Risiken

| Risiko | Gegenmaßnahme |
|---|---|
| `IPolicyConfig` ändert sich in einem Windows-Update | Prüfung beim Start, sonst Funktion aus + Link zu Windows; Test in CI-Matrix mit aktuellen Windows-Images |
| Kameratreiber liefern falsche Bereiche oder hängen | Zeitlimit 2 s je Aufruf im Vorschau-Thread, Werte auf Bereich begrenzen |
| Virenscanner melden unsignierte portable exe | Authenticode-Signatur, Einreichung bei Microsoft Defender |
| Windows Studio Effects nur auf NPU-Geräten testbar | **WOLFI-W1126 hat keine Studio Effects** (bestätigt 17.12.2026), **ein anderes Gerät gibt es nicht** (F-11, 17.12.2026). Deshalb: Code für Studio Effects nur gegen die Microsoft-Dokumentation bauen, Bereich ausblenden, wenn die Kamera ihn nicht meldet (so getestet auf WOLFI-W1126), und in den Release-Notes als „nicht auf echter Hardware geprüft“ kennzeichnen |
