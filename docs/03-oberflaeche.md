# 3 Oberfläche: eine Seite, Felder passend zur Größe

Stand 0.0.1 (16.12.2026). Alle Maße in **DIP** (geräteunabhängige Pixel, 96 DPI = 100 %); somika rechnet sie mit `GetDpiForWindow` je Monitor um (`PerMonitorV2`) und baut das Layout bei `WM_DPICHANGED` neu. Schrift: Systemschrift aus `SystemParametersInfoForDpi(SPI_GETNONCLIENTMETRICS)` (Segoe UI 9 pt, bei 100 % ≈ 15 DIP Zeilenhöhe). Breiten von Beschriftungen werden **gemessen** (`GetTextExtentPoint32W`) und nicht fest eingetragen, damit Deutsch und Englisch und größere Systemschrift (Bedienungshilfen) passen.

## 3.1 Aufbau

Breites Fenster (≥ 960 DIP): drei Spalten **Ausgabe | Eingabe | Kamera**. Schmales Fenster (< 960 DIP): Ausgabe und Eingabe untereinander links, Kamera rechts. Sehr schmal (< 640 DIP): alles untereinander mit Bildlauf.

```
┌──────────────────────────────────────────────────────────────────────────────────────────┐
│ somika                                                       [In Windows öffnen ▾] [?] │
├──────────────────────────┬──────────────────────────┬────────────────────────────────────┤
│ 🔊 AUSGABE               │ 🎤 EINGABE               │ 📷 KAMERA                          │
│ Gerät [Lautspr. (Realt▾]│ Gerät [Mikrofon (USB) ▾]│ Kamera [Integrated Webcam      ▾] │
│ ◉ Standard  ○ Kommun.    │ ◉ Standard  ○ Kommun.    │ ┌────────────────────────────────┐ │
│ Lautstärke ━━━━━●━━  62 🔇│ Lautstärke ━━━━━━●━ 80 🔇│ │                                │ │
│ Balance  L ━━━●━━━ R     │ Pegel ▮▮▮▮▮▮▯▯▯▯▯▯▯▯▯▯   │ │         Vorschau 16:9          │ │
│ Format 24 Bit, 48 kHz ▾  │ Boost ━━●━━━━ +10 dB     │ │                                │ │
│ ☐ Monoaudio              │ Format 16 Bit, 48 kHz ▾  │ └────────────────────────────────┘ │
│ ☑ Audioverbesserungen 🛡 │ ☑ Audioverbesserungen 🛡 │ Helligkeit ━━━━●━━━━ 128  [Auto]   │
│ Räuml. Klang: Aus  ↗     │ [Mikrofon anhören]       │ Kontrast   ━━━━●━━━━  32           │
│ [▶ Testton]              │                          │ Drehung [0° ▾]   ☐ Video-HDR       │
│──────────────────────────│ ──────────────────────── │ Studio Effects: ☐ Hintergrund ▾    │
│ LAUTSTÄRKEMIXER          │ Bei Anrufen andere Töne: │   ☐ Blickkontakt ☐ Auto-Rahmen     │
│ Firefox    ━━━━●━━ 70 🔇 │ [um 80 % dämpfen     ▾]  │ ▸ Weitere Regler (Belichtung, …)   │
│ Teams      ━━━━━━● 100 🔇│                          │ [Als Standard für alle Apps] [↺]   │
├──────────────────────────┴──────────────────────────┴────────────────────────────────────┤
│ Hinweiszeile: z. B. „Kamera wird von einer anderen App benutzt“                         │
└──────────────────────────────────────────────────────────────────────────────────────────┘
```

## 3.2 Feldgrößen (Regeln)

| Feld | Regel | Mindest | Bevorzugt | Höchst |
|---|---|---|---|---|
| Fenster | Start: 80 % der Arbeitsfläche, höchstens 1280 × 760 | 480 × 400 | 1180 × 720 | Arbeitsfläche |
| Spaltenbreite Audio | (Fensterbreite − Kamera − Ränder) / 2 | 280 | 320 | 420 |
| Spalte Kamera | erhält den Rest, weil die Vorschau am meisten profitiert | 320 | 480 | – |
| Beschriftungsspalte | größte gemessene Beschriftung der Spalte + 8 | 64 | – | 40 % der Spalte |
| Geräteauswahl (ComboBox) | Spaltenbreite − Beschriftung; Liste aufgeklappt so breit wie der längste Gerätename (`CB_SETDROPPEDWIDTH`, höchstens 2 × Feldbreite); gekürzte Namen mit „…“ und Tooltip mit vollem Namen | 160 | Rest | – |
| Schieberegler (Trackbar) | Rest der Zeile nach Beschriftung, Zahlenfeld und Stumm-Knopf | 120 | Rest | – |
| Zahlenfeld | Breite von „100“ bzw. größtem Wert des Bereichs (z. B. „−10000“) gemessen + 6 | 28 | – | 64 |
| Stumm-Knopf, Auto-Knopf | quadratisch, Zeilenhöhe | 24 | 28 | 32 |
| Pegelanzeige | Breite wie Schieberegler, Höhe 10, 20 Segmente, Farben grün/gelb/rot aus Systemfarben bzw. Hochkontrast | 120 × 8 | – | – |
| Vorschau | Breite der Kamera-Spalte, Höhe nach **tatsächlichem Seitenverhältnis** der Kamera (4:3, 16:9, gedreht 9:16); begrenzt auf 55 % der Fensterhöhe, dann schmaler und zentriert (Letterbox) | 240 × 135 | Spaltenbreite | 1280 × 720 |
| Zeilenhöhe | max(Schrifthöhe + 10, 28) | 28 | – | – |
| Abstände | Rand 12, zwischen Zeilen 6, zwischen Spalten 16, Gruppentitel oben 12 | | | |
| Lautstärkemixer | eine Zeile je App: Name (ein Drittel der Spaltenbreite, höchstens 40 %), Regler, Zahl, Stumm; so viele Zeilen, wie Platz ist, darunter „+ N weitere Apps“ (Bildlauf folgt mit M5) | Regler 80 | – | – |

Weitere Regeln:

* **Nur sinnvolle Felder:** Regler, die die Kamera nicht unterstützt (`GetRange` schlägt fehl), werden nicht angezeigt statt ausgegraut; „Weitere Regler“ klappt die selteneren (Belichtung, Fokus, Zoom, Schärfe, Sättigung, Gamma, Weißabgleich, Gegenlicht, Netzfrequenz) auf.
* **Welche Audiogeräte erscheinen (Befund M0 W-05):** nur **aktive** Endpunkte. Gekoppelte, aber nicht verbundene Bluetooth-Geräte („nicht angeschlossen“) stehen eingeklappt unter „Gekoppelt, nicht verbunden“; Einträge „nicht vorhanden“ (alte Monitore, Docks) nie. Gleiche Namen werden mit dem Gerätetyp oder der Nummer von Windows unterschieden („2- …“ bleibt sichtbar).
* **Kamera-Regler nach Art (Befunde W-10 bis W-12):** Bereich 0–1 (Gegenlicht) = **Schalter**; Netzfrequenz = **Auswahl 50 Hz / 60 Hz** (UVC: 1 = 50 Hz, 2 = 60 Hz), wird von „Auf Standard zurücksetzen“ ausgenommen, weil der Gerätestandard oft 60 Hz ist und in Europa Flimmern bringt; Weißabgleich mit Einheit **K**; Belichtung als Zeit (Wert −6 = 1/64 s); Schwenken/Neigen nur aktiv, wenn Zoom über dem Minimum steht.
* **Monoaudio (W-23, Vorschlag V-07):** Kontrollkästchen zeigt den Zustand. Beim Umschalten schreibt somika den Wert und zeigt darunter „Wirkt nach Ab- und Anmelden“ sowie die Verknüpfung „Sofort in Windows umschalten“ (`ms-settings:easeofaccess-audio`). Entschieden am 17.12.2026 (F-12, Variante a). **Umgesetzt 0.1.10:** Zeile unter „Format“ in der Ausgabe: links „Monoaudio“ (Alt+O), rechts der Knopf „In Windows umschalten“ (Alt+I, öffnet Barrierefreiheit › Audio). Der Knopf steht immer da (nicht erst nach dem Umschalten), damit man den sofort wirksamen Weg findet; „Wirkt nach Ab- und Anmelden“ steht nach dem Umschalten in der Hinweiszeile und im Tooltip. Die Ausgabe hat damit 8 Zeilen.
* **Fußzeile (ab 0.1.11):** links die Hinweiszeile, rechts die Knöpfe „Zurücksetzen …“ (Alt+Z) und „Über somika“ (Alt+Ü oder F1), je so breit wie die anderen Textknöpfe, zusammen höchstens die halbe Zeile. Damit ersetzt „Über somika“ den Knopf „?“ aus dem Entwurf oben.
* **Über somika (ab 0.1.11, Audit M-5):** Task-Dialog von Windows mit Version und Architektur, Hersteller, Mitautor, Lizenz, Hinweis „sucht nicht selbst nach Updates, verbindet sich nie mit dem Internet“, Ort der somika.ini und Links zu Releases, Sicherheitsmeldung (SECURITY.md), Quellcode und Lizenztext. Links öffnet erst der Klick, im Browser; somika öffnet nur diese vier festen Adressen (`src/info.rs`, getestet). Kann Windows den Task-Dialog nicht zeigen, kommt ein Meldungsfenster mit den Adressen als Text.
* **Zurücksetzen (ab 0.1.11, Audit M-5, cra/03 A-02):** Rückfrage mit „Nein“ als Vorgabe; dann löscht somika die somika.ini (wie `somika einstellungen zuruecksetzen`), setzt das Fenster mittig auf den Hauptmonitor und speichert die Lage bis zum nächsten Start nicht mehr. Windows-Einstellungen bleiben unberührt.
* **Bei Anrufen (Ducking, ab 0.1.10):** Zeile unter „Format“ in der Eingabe, Beschriftung „Bei Anrufen“ (Alt+N), Auswahl wie Systemsteuerung › Sound › Kommunikation: „Alle anderen Töne stummschalten“, „Andere Töne um 80 % verringern“ (Vorgabe, auch wenn nichts gespeichert ist), „Andere Töne um 50 % verringern“, „Nichts unternehmen“. Wirkt sofort. Die Eingabe hat damit 9 Zeilen.
* **Lautstärkemixer (W-07):** App-Name aus dem Anzeigenamen der Sitzung, sonst aus dem Namen der exe (ohne „.exe“), sonst „Prozess N“. **Umgesetzt 0.1.9:** Gruppe „LAUTSTÄRKEMIXER“ (Alt+X springt zum ersten Regler) für das in somika gewählte Ausgabegerät; bei drei Spalten unter der Ausgabe, bei zwei Spalten unter der Eingabe, bei einer Spalte noch nicht (M5). Alle Sitzungen eines Prozesses sind eine Zeile (Regler setzt alle; angezeigt wird die lauteste, „Stumm“ nur, wenn alle stumm sind). Systemsounds zuerst, dann nach Name; gleiche Namen bekommen die Prozess-ID dahinter. Beendete Programme fehlen. Voller Name und Prozess-ID im Tooltip. Nachlesen jede Sekunde, nicht solange das Fenster minimiert ist; Werte und Zeilen ändern sich nur, wenn sich etwas geändert hat. Ohne App: „Keine App nutzt gerade dieses Gerät.“ Programmsymbole folgen später.
* **Kamera-Bereich (ab 0.2.1, M3-1):** Titel „KAMERA“ (Alt+K springt zur Auswahl), Zeile „Gerät“ mit Auswahl wie bei Audio (voller Name im Tooltip), darunter die Vorschau über die ganze Spaltenbreite, Höhe nach dem Seitenverhältnis des Bildes (vor dem ersten Bild 16:9), höchstens 55 % der Fensterhöhe und höchstens der Platz über Statuszeile und Knöpfen (`layout::kamera`, getestet). Das Bild wird eingepasst, die Ränder sind schwarz (Letterbox), gemalt mit `StretchDIBits` im Modus `HALFTONE` (glatt verkleinert). Ohne Bild steht grau in der Mitte „Keine Kamera“, „Vorschau angehalten“ oder „Keine Vorschau“. Darunter die Statuszeile (Format und Bildrate oder der Fehler, langer Text im Tooltip) und die Knöpfe „■ Vorschau anhalten“ / „▶ Vorschau starten“ (Alt+C) und „In Windows öffnen“ (Alt+Ö; `ms-settings:camera`, nach „gesperrt“ `ms-settings:privacy-webcam`). Format der Vorschau: das größte bis 1280 × 720 mit mindestens 15 Bildern/s (bei Gleichstand das schnellere), sonst das kleinste (`src/vorschau.rs`). Neue oder abgezogene Kameras: `WM_DEVICECHANGE` (`DBT_DEVNODES_CHANGED`), einmal nach 500 ms nachlesen; die gewählte Kamera bleibt, solange es sie gibt.
* **Kamera-Regler (ab 0.2.3, M3-2):** Zeilen zwischen Statuszeile und Knöpfen, wie beim Mixer: Name (breitester Name gemessen + 8, höchstens 40 % der Spalte), Schieberegler (Rest), Wert (breitester von „7500 K“ und „1/2048 s“ gemessen + 6, rechtsbündig), Kästchen „Auto“. Nur Regler, die die Kamera meldet; Reihenfolge Helligkeit, Kontrast, Weißabgleich, Belichtung, Fokus (`regler::HAUPT`); die übrigen folgen mit „Weitere Regler“ (M3-3). Eine Stellung des Schiebereglers je Schritt des Treibers (höchstens 10 000), Bild-auf/ab ein Zehntel. „Auto“ an: Regler gesperrt, zeigt den Wert der Kamera. Doppelklick: Standardwert. Ohne laufende Vorschau gesperrt.
* **Schrittweite der Regler** aus `GetRange` (Schritt, Standard); Bild-auf/ab = 10 Schritte; Doppelklick auf den Regler = Standardwert.
* **Bedienung ohne Maus:** Tab-Reihenfolge spaltenweise, Zugriffstasten (Alt+A Ausgabe, Alt+E Eingabe, Alt+K Kamera), alle Felder mit Namen für UI Automation. **Umgesetzt:** Ausgabe ab 0.0.16 (G, S, L, U, B, W, T), Alt+A und Alt+E sowie Eingabe (D, R, M, F) ab 0.1.2, Alt+K mit C und Ö ab 0.2.1.
* **Mikrofon anhören (ab 0.1.8):** Knopf unten links in der Eingabe, wo bei der Ausgabe „Testton“ steht; läuft das Anhören, heißt er „■ Anhören beenden“. Breite der Knöpfe aus dem längsten Text gemessen. Rückfrage als Meldungsfenster mit „Nein“ als Vorgabe, wenn das Ausgabegerät kein Kopfhörer oder Headset ist.
* **Verstärkung (ab 0.1.4):** Zeile unter „Pegel“ nur in der Eingabe; Regler so breit wie die Lautstärke, rechts daneben der Wert wie in Windows („+10 dB“). Rasterung nach dem Schritt des Treibers (z. B. 0, +10, +20, +30 dB), höchstens 200 Stellungen. Kein Knoten gefunden: Regler gesperrt, „–“, Tooltip „Dieses Mikrofon hat keine einstellbare Verstärkung“. Die Eingabe hat damit 8 Zeilen, die Ausgabe 7.
* **Pegelanzeige (ab 0.1.2):** selbst gemalt (`SS_OWNERDRAW`), 20 Segmente mit 2 DIP Abstand, 10 DIP hoch, senkrecht mittig in der Zeile, wo bei der Ausgabe „Balance“ steht. Grün bis 70 %, gelb bis 90 %, rot darüber; hell #107C10/#8A5D00/#C42B1C auf #F0F0F0, dunkel #6CCB5F/#FCE100/#FF99A4 auf #202020 (Kontrast ≥ 3 : 1, Test in `src/farben.rs`); Hochkontrast: Markierungsfarbe und grauer Text von Windows. Linear wie Windows, aufgerundet (jedes Geräusch ist sichtbar), Abklingen 5 % je 50 ms (`src/pegel.rs`). Misst automatisch, solange das Fenster sichtbar ist (R-04; entschieden 20.12.2026, F-14: kein eigener Knopf „Pegel messen“).
* **Hochkontrast und Dunkelmodus:** Farben nur aus `GetSysColor`/`UISettings`, Titelleiste dunkel per `DwmSetWindowAttribute(DWMWA_USE_IMMERSIVE_DARK_MODE)`. **Umsetzung (0.0.18):** Hochkontrast hat Vorrang (dann malt somika nichts selbst). Dunkel, wenn `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme` = 0 (ohne WinRT, `UISettings` wäre eine zweite Programmierschnittstelle). Für den dunklen Modus liefert `GetSysColor` keine Farben; somika nimmt die Farben von Windows 11 (Hintergrund #202020, Liste #2B2B2B, Text #FFFFFF, gesperrt #9D9D9D; WCAG-Kontrast ≥ 7 bzw. ≥ 4,5 getestet in `src/farben.rs`). Knöpfe und Tooltips mit dem Windows-Thema `DarkMode_Explorer`, Auswahlliste mit `DarkMode_CFD`, „Stumm“ ohne Thema (sonst bleibt der Text schwarz). Umschalten ohne Neustart bei `WM_SETTINGCHANGE`. Bekannte Grenze: Die Bildlaufleiste der aufgeklappten Liste bleibt hell (dunkel nur über eine nicht dokumentierte Funktion von `uxtheme.dll`, die somika nicht benutzt).
* **Fensterlage, Fenstergröße, „maximiert“ und der Monitor** werden in `somika.ini` gemerkt (ab 0.0.14, Wunsch W-25). Beim Start erscheint das Fenster auf demselben Monitor an derselben Stelle; fehlt der Monitor, mittig auf dem Hauptmonitor. Andere Skalierung: Größe wird umgerechnet. Kleinere Arbeitsfläche: Fenster wird ganz hineingeschoben, nie halb außerhalb. Das Layout wird nur bei `WM_SIZE`/`WM_DPICHANGED` neu berechnet (ein Durchlauf, `DeferWindowPos`, kein Flackern).
