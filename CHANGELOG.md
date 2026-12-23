> **Deutsch** | [English](CHANGELOG.en.md)

# Änderungen

Jede Änderung bekommt eine neue Versionsnummer (siehe [docs/05-versionierung.md](docs/05-versionierung.md)) und hier einen Eintrag mit Wer, Was und Wann.

## [0.4.6] (23.12.2026)

Wer: Antigravity (Gemini) im Auftrag von Wolfgang Preier. Auftrag 23.12.2026: Aufräumen und sichern, Englisch als Rückfallsprache, alle Dokumente auf Deutsch und Englisch, App in den 34 wichtigsten lebendigen Sprachen (> 1 Mio. Muttersprachler, lateinische Schrift) fest eingebunden mit automatischer Windows-Erkennung, Sprachauswahl in der Oberfläche und Englisch-Rückfall. Was: Programm, Doku, CRA, Build/Git.

* **34 Oberflächensprachen fest eingebunden:** `en, de, es, pt, fr, it, nl, pl, ro, cs, sk, hu, sv, da, nb, fi, hr, sl, bs, sq, lt, lv, et, ca, gl, tr, az, uz, vi, id, ms, fil, sw, af` in [src/sprache.rs](src/sprache.rs) und dem neuen Übersetzungskatalog [src/sprache/katalog.rs](src/sprache/katalog.rs) (266 UI-Texte, keine neue Abhängigkeit, automatischer Rückfall auf **Englisch** für nicht enthaltene oder nicht-lateinische Sprachen; Dezimalpunkt/-komma sprachabhängig).
* **Automatische Erkennung & Sprachauswahl in der Fußzeile:** Erkennung aller 34 Sprachen über die Windows-`LANGID` (`GetUserDefaultUILanguage`, inkl. Trennung Kroatisch/Bosnisch sowie Lateinisch/Kyrillisch für Aserbaidschanisch/Usbekisch). Neue kompakte Schaltfläche in der Fußzeile (`DE ▾`, `EN ▾` …) mit Auswahlmenü „Automatisch (Windows: …)“ und allen 34 Sprachen in Eigensprache; speichert `[sprache] wahl=` in `somika.ini` und öffnet das Fenster bei Wechsel sofort in der gewählten Sprache neu (`layout::Fuss`, `win::fenster::sprache_menue`).
* **Vollständige zweisprachige Dokumentation (Deutsch & Englisch):** Alle 44 Markdown-Dokumente vollständig ins Englische gespiegelt (`README.en.md`, `CHANGELOG.en.md`, `SECURITY.en.md`, `CONTRIBUTING.en.md`, `docs/en/` inkl. `m0`–`m5`, `cra/en/`, `sicherheit/en/audits/`) mit gegenseitigen Sprach-Links am Kopf jeder Datei.
* **Aufräumen & Tests:** Verwaiste Git-Lockdatei entfernt, lokale Google-Drive-Bundles (`somika-*.bundle*`, `somika-*-siegel.json`) in `.gitignore` aufgenommen; neue Unit-Tests für alle 34 Sprachen, Windows-`LANGID`-Erkennung, Katalog-Sortierung und Platzhalter-Konsistenz.

## [0.4.5] (23.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 22.12.2026: „Test ok weiter“ (W-51 mit 0.4.4 bestanden), nächster Schritt M5-4. Was: Programm, Doku.

* **Englische Oberfläche** (M5-4): nach der Anzeigesprache von Windows (Deutsch, wenn Windows deutsch ist, sonst Englisch) oder fest mit `[sprache] wahl=de|en` in `somika.ini`; neues Modul `src/sprache.rs`.
* Übersetzt sind Fenster, Tooltips, Meldungen, Rückfragen, Menüs, großes Kamerafenster, „Über somika“, Namen für den Bildschirmleser; eigene englische Zugriffstasten. Prüfbericht, Kommandozeile, Protokoll und Doku bleiben deutsch.
* README mit kurzem Abschnitt „In English“; W-51 als bestanden eingetragen; 100 Tests.

## [0.4.4] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: „Test ok weiter“ (W-50 mit 0.4.3 bestanden), nächster Schritt M5-3. Was: Programm, Doku.

* **Bedienungshilfen** (M5-3): eindeutige Namen für Bildschirmleser („Ausgabe: Lautstärke“, „Stumm ‹App›“, Kamera-Schalter und -Auswahl), neues Modul `src/win/zugang.rs` (dynamische Annotation von Windows).
* Die Hinweiszeile wird vorgelesen, wenn sich ihr Text ändert (Live-Region).
* Hochkontrast: leere Vorschau in den Farben von Windows.
* W-50 als bestanden eingetragen, Audit-Maßnahme M-7 erledigt.

## [0.4.3] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: „Test ok weiter“ (W-49 mit 0.4.2 bestanden), nächster Schritt M5-2. Was: Programm, Doku.

* **Bildlauf** (M5-2, Audit M-7): Ist das Fenster niedriger, als der Inhalt braucht, erscheint rechts eine Bildlaufleiste; Mausrad, Leiste und Tab (blättert zum Feld mit dem Fokus) führen zu jedem Feld.
* Bei einer Spalte (schmales Fenster) steht der Lautstärkemixer jetzt unter der Eingabe, statt zu fehlen.
* W-49 (großes Kamerafenster) als bestanden eingetragen; 98 Tests.

## [0.4.2] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: „Überlege bitte einen guten Weg die Kamera in einem 2. Fenster und größer darzustellen“, Vorschlag angenommen („Ja bitte mach das so“). Was: Programm, Doku, CRA.

* **Großes Kamerafenster** (M5-1): Knopf „⤢ Groß“, F11 oder Doppelklick auf die Vorschau; eigenes Fenster mit Eintrag in der Taskleiste, Vollbild (F11, Doppelklick, Esc), Rechtsklick: Spiegeln, Immer im Vordergrund, Drittel-Raster; Lage und Schalter in `somika.ini` (`[kamerafenster]`).
* Die Kamera bleibt einmal offen; die Vorschau läuft, solange eines der beiden Fenster sichtbar ist; mit großem Fenster bis 1920 × 1080.
* Neues Modul `src/win/fenster/grossbild.rs`; 96 Tests.

## [0.4.1] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: „Jetzt ist das advisory online und private vulnerability reporting eingeschaltet“. Was: Doku, CRA (Programm unverändert).

* Security Advisory [GHSA-gxph-9qw3-hvg2](https://github.com/WPreier/somika/security/advisories/GHSA-gxph-9qw3-hvg2) zu M4-B1 in `SECURITY.md`, README, R-02 und im Audit M4 eingetragen.
* Private Vulnerability Reporting ist eingeschaltet (geprüft über die GitHub-Schnittstelle); Audit M4: B-04 und B-06 erfüllt, M-3 und M-9 erledigt.

## [0.4.0] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: „Test ok weiter“ (W-48 mit 0.3.11 bestanden). Was: Programm, Doku, CRA.

* **M4 abgeschlossen:** Kamera-Standardwerte für alle Apps, Video-HDR und Studio Effects, Audiogeräte deaktivieren/aktivieren, Audioverbesserungen, Umbenennen, jeweils mit UAC nur bei Bedarf; geprüft auf WOLFI-W1126 (W-42c bis W-48).
* **Sicherheitsaudit M4** ([sicherheit/audits/2026-12-21-m4.md](sicherheit/audits/2026-12-21-m4.md)): eine ernste Schwachstelle gefunden und in 0.3.11 behoben (**M4-B1**, DLL-Planting neben der exe, betroffen alle Versionen bis 0.3.10, mit Administratorrechten ab 0.3.4). **Wer 0.3.4 bis 0.3.10 nutzt, bitte auf 0.4.0 wechseln.**
* **Protokoll** der Aktionen, die Windows für alle Benutzer ändern: `somika-protokoll.txt` am Ort von `somika.ini`, abschaltbar (`[protokoll] an=0`); neues Modul `src/protokoll.rs` (4 Tests); 94 Tests.

## [0.3.11] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: „Test ok weiter“ (W-47 bestanden), weiter mit M4-5 (Sicherheitsaudit). Was: Programm, Build, CI, Doku, CRA.

* **Sicherheit (Befund M4-B1):** DLLs, die nicht zu den KnownDLLs von Windows gehören (Media Foundation, `propsys`, `dwmapi`, `uxtheme`, `bcryptprimitives`), werden erst bei Bedarf und nur aus System32 geladen (`/DELAYLOAD`, `/DEPENDENTLOADFLAG:0x800`); vorher konnte eine gleichnamige DLL neben somika.exe geladen werden, auch im erhöhten Prozess.
* DLL-Suche auf System32 beschränken ist jetzt der erste Schritt in `main`, auf jedem Weg.
* Neues Prüfskript `ci/importe.py` in CI und Release.
* M4-4 Umbenennen bestanden (W-47).

## [0.3.10] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: „Test ok weiter“ (W-46a bestanden), weiter mit M4-4. Was: Programm, Doku, CRA.

* **Audiogerät umbenennen** im Menü der Geräteauswahl: Eingabefenster, ändert wie Windows den ersten Teil des Namens; UAC (`somika --admin audio-umbenennen`) nur nach „Zugriff verweigert“.
* Neues Modul `src/eingabe.rs` (Vorlage des Eingabefensters, Prüfung des Namens; 2 Tests); 90 Tests.
* M4-4 Audioverbesserungen bestanden (W-46a).

## [0.3.9] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: Bildschirmfotos „Audioverbesserungen ausgeschaltet“ in somika, Windows zeigt weiter „Gerätestandardeffekte“; keine UAC-Abfrage, beim Mikrofon ebenso (W-46). Was: Programm, Doku.

* **Audioverbesserungen** werden jetzt zuerst in den Effekt-Speicher (FxProperties) geschrieben, den die Windows-Einstellungen lesen, dann in den Endpunkt-Speicher; der Haken im Menü kommt aus dem Effekt-Speicher.
* Gerät umbenennen folgt mit 0.3.10.

## [0.3.8] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: „Test ok weiter“ (W-45 bestanden), weiter mit M4-4. Was: Programm, Doku, CRA.

* **Audioverbesserungen ein/aus** (M4-4) im Menü der Geräteauswahl (Rechtsklick), mit Haken; erst als Benutzer, UAC (`somika --admin audio-verbesserungen-an|aus`) nur nach „Zugriff verweigert“. Wirkt, sobald eine App das Gerät neu öffnet.
* Neuer Befehl `somika audioverbesserungen <id> an|aus`.
* M4-3 (W-45) bestanden. Gerät umbenennen folgt mit 0.3.9.

## [0.3.7] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: „Test ok weiter“ (W-42c und W-44 bestanden), weiter mit M4-3. Was: Programm, Doku, CRA.

* **Audiogerät deaktivieren und aktivieren** (M4-3): Rechtsklick (oder Umschalt+F10) auf die Geräteauswahl von Ausgabe oder Eingabe; wie „Zulassen“ / „Nicht zulassen“ in Windows. Erst als Benutzer, mit UAC-Abfrage (`somika --admin audio-deaktivieren|audio-aktivieren`) nur nach „Zugriff verweigert“; der erhöhte Prozess prüft ID-Form, Gerät und Zustand (R-03).
* Neuer Befehl `somika audiogeraet <id> an|aus`.
* M4-1 (W-42c) und M4-2 (W-44) bestanden.
* `admin::id_ok`, `audio_text` (1 Test), `audio::deaktivierte_geraete`, `policy_config::sichtbar_setzen`; 88 Tests.

## [0.3.6] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: „Test ok weiter“ (W-43a bestanden), weiter mit M4-2. Was: Programm, Doku, CRA.

* **M4-2: Erweiterte Steuerungen** unter „Weitere Regler“: Video-HDR (Aus, Ein, Automatisch) und die Windows Studio Effects Auto-Rahmen, Hintergrund (Weichzeichnen, Porträt-Unschärfe) und Blickkontakt (Ein, Verstärkt). Nur, wenn die Kamera sie meldet; nur Einstellungen, die sie kann. Studio Effects sind nicht auf echter Hardware geprüft (F-11, R-11).
* Erweiterte Steuerungen werden nicht für alle Apps gespeichert und sind nicht auf der Kommandozeile.
* `regler::ERWEITERT`, `erweitert_info`, `optionen`, `zeilen` (1 Test); `steuerung::Gruppe::Erweitert`; 87 Tests.
* Versionen von M4-3 (Audiogerät) und M4-4 auf 0.3.7 und 0.3.8 verschoben.

## [0.3.5] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: Bildschirmfoto „Vorschau nicht möglich: Element nicht gefunden. (0x80070490)“ beim Start über eine UNC-Freigabe, Antworten auf vier Rückfragen (W-43). Was: Programm, Doku.

* Befund W-43: Von einer Netzwerkfreigabe oder einem Netzlaufwerk gestartet, öffnet Windows für somika keine Kamera. somika muss lokal liegen (Festplatte oder USB-Stick); docs/02 2.4 ergänzt.
* Bei diesem Fehler steht jetzt „Vom Netz gestartet: keine Kamera. somika auf diesen PC kopieren.“ in der Hinweiszeile (ganzer Text im Tooltip).
* `vorschau::ort` (1 Test), `system::vom_netz`; windows-Funktion `Win32_Storage_FileSystem` für `GetDriveTypeW` (dieselbe Bibliothek); 86 Tests.

## [0.3.4] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: Ausgabe von `kamera-standard` als Benutzer („Zugriff verweigert“) und als Administrator („Ja das funktioniert“), W-42b. Was: Programm, Doku, CRA.

* **Administrator-Aufruf** `somika --admin` (aus M4-3 vorgezogen, R-03): „Für alle Apps speichern“ und „↺“ mit Schild-Symbol starten nur diese eine Aktion mit UAC-Abfrage; der erhöhte Prozess prüft Aktion, Kamera, Regler und Werte selbst (gegen die Bereiche der Kamera), öffnet kein Fenster und meldet das Ergebnis als Zahl.
* Befund W-42b: Kamera-Standardwerte schreiben braucht Administratorrechte; Angabe aus M0-4 in docs/01 und docs/m0 korrigiert.
* `kamera-standard` nennt bei „Zugriff verweigert“ den Grund.
* Neues Modul `src/admin.rs` (5 Tests), `src/win/admin.rs`; 85 Tests.

## [0.3.3] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: Bildschirmfoto „Frame Server: nicht gespeichert (Zugriff verweigert (0x80070005))“ (W-42a). Was: Programm, Doku.

* **Für alle Apps speichern** und **↺** halten die Vorschau kurz an, damit die Kamera frei ist (der Frame Server lehnte bei offener Kamera mit „Zugriff verweigert“ ab), und starten sie danach wieder. Ergebnis in der Hinweiszeile.
* Versionen der weiteren M4-Aufgaben um eins verschoben (M4-2 jetzt 0.3.4).

## [0.3.2] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: „Fehler: Frame Server nicht gespeichert 0x8007000D Sonst ist alles ok“. Was: Programm, Doku.

* **Für alle Apps speichern:** jeder Wert wird einzeln gespeichert; lehnt der Frame Server einen ab (`0x8007000D`, Daten ungültig), fällt nur dieser weg und wird in der Statuszeile mit Fehlercode genannt. Vorher scheiterte das Speichern ganz.
* `regler::speicher_text`, 1 neuer Test; 81 Tests.
* Versionen der weiteren M4-Aufgaben um eins verschoben (M4-2 jetzt 0.3.3).

## [0.3.1] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: „M4 starten“. Was: Programm, Doku, CRA.

* **M4 begonnen**, Aufteilung M4-1 bis M4-5 in docs/04.
* **Für alle Apps speichern** (M4-1): speichert die jetzigen Kamerawerte beim Frame Server als Standard für alle Apps (wie Einstellungen › Kameras), „Auto“ als Automatik; **↺** entfernt nach Rückfrage alle gespeicherten Standardwerte der Kamera. Eigener Thread, Ergebnis in der Statuszeile.
* Tests: `regler::vorgaben`, Kamera-Layout mit zweiter Knopfzeile; 80 Tests.
* W-41a (OBSBOT Tiny 2) auf WOLFI-W1126 bestanden; M3 mit 0.3.0 abgeschlossen.

## [0.3.0] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: „Test ok weiter“ (W-41a mit 0.2.8 bestanden). Was: Programm, Doku, CRA.

* **M3 abgeschlossen:** Bereich Kamera mit Auswahl, Hot-Plug, Live-Vorschau, Drehung, Zeitlimit, Reglern mit „Auto“ und „Weitere Regler“; geprüft auf WOLFI-W1126 mit C920 und OBSBOT Tiny 2 (W-38 bis W-41a).
* **Sicherheitsaudit M3** ([sicherheit/audits/2026-12-21.md](sicherheit/audits/2026-12-21.md)): keine bekannte ausnutzbare Schwachstelle; exe von v0.2.8 geprüft (Hashes, keine Netzwerk-Bibliothek).
* **Gehärtet (M3-B1):** Bilder über 16 384 Bildpunkte je Seite gelten als ungültig (`vorschau::groesse_ok`); 79 Tests.

## [0.2.8] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: „Ich habe mit Obsbot Tine 2 getestet. Wenn ich den Zoomregler nach links ziehe kann ich Schwenken und Drehen nicht mehr bedienen. Nur einen Millimeter nach rechts und es funktioniert wieder. Drehen hat gar keine Funktion“. Was: Programm, Doku.

* **Schwenken und Neigen** sind nicht mehr gesperrt, wenn der Zoom ganz draußen steht: Kameras mit Motor (OBSBOT Tiny 2) schwenken bei jedem Zoom. Der Tooltip sagt, dass Kameras ohne Motor (C920) nur hineingezoomt schwenken.
* **Drehen:** Hinweis im Tooltip, dass manche Kameras den Regler melden, ohne das Bild zu drehen (die Tiny 2 hat keine Drehachse).
* `regler::gesperrt` entfällt, neu `regler::hinweis`; 78 Tests.

## [0.2.7] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: „Test ok weiter“ (W-40a mit 0.2.6 bestanden). Was: Programm, Doku, CRA.

* **Drehung** (M3-4): Meldet die Kamera `MF_MT_VIDEO_ROTATION` (90°, 180°, 270°), dreht die Vorschau das Bild aufrecht; hochkant wird die Vorschau höher, die Statuszeile nennt die Drehung. Noch nicht mit einer gedrehten Kamera geprüft.
* **Zeitlimit:** Eine Wache beendet die Kamera-Quelle nach 10 s ohne erstes Bild bzw. 5 s ohne weiteres Bild („Die Kamera liefert keine Bilder.“) und sofort beim Anhalten, Minimieren oder Schließen, auch während der Thread auf ein Bild wartet (R-04).
* Tests: `vorschau::drehen`, `gedreht`, `aufrichten`, Statuszeile mit Drehung; 78 Tests.
* W-40a (Darstellung beim Höhe-Ändern) auf WOLFI-W1126 bestanden.

## [0.2.6] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 21.12.2026: „Die Regler funktionieren alle, aber wenn ich die Höhe des Fensters ändere überschreiben sich regler und Buttons im Kamerateil gegenseitig und zerstören das ganze bild. … Bitte prüf das noch einmal.“ Was: Programm, Doku.

* **Darstellung im Kamerabereich** beim Ändern der Fensterhöhe korrigiert (W-40a): Steuerelemente werden mit `SWP_NOCOPYBITS` verschoben (kein Mitkopieren alter Bildreste), haben `WS_CLIPSIBLINGS` (die laufende Vorschau malt nicht in Nachbarn), und der Kamerabereich wird nach jeder Anordnung ganz neu gemalt.
* Anordnung: Bei sehr niedrigem Fenster und großer Schrift fallen erst „Weitere Regler“, dann die letzten Hauptregler weg, statt in die Fußzeile zu ragen.
* Neuer Test `layout::kamera_ueberlappt_nie` (keine Überdeckung bei vielen Fenstergrößen, zwei Schriftgrößen); 76 Tests.
* W-40 (weitere Regler) auf WOLFI-W1126: Regler bestanden.

## [0.2.5] (21.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: „Test ok weiter“ (Fortsetzung von 0.2.4). Was: Programm, Doku.

* **0.2.4 nicht veröffentlicht:** Der Bau in der CI (Rust 1.100) scheiterte an der neuen Clippy-Regel `map_or_identity` in `src/win/fenster.rs`; der Release-Workflow brach deshalb vor dem Release ab. Zeile korrigiert, sonst gleich wie 0.2.4.
* Lokale Prüfung jetzt mit derselben Rust-Version wie die CI (1.100.1).

## [0.2.4] (20.12.2026) – nicht veröffentlicht

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: „Test ok weiter“ (W-39 mit 0.2.3 bestanden). Was: Programm, Doku, CRA.

* **Weitere Regler** (M3-3): Knopf „▸ Weitere Regler (N)“ klappt Sättigung, Schärfe, Gamma, Farbton, Verstärkung, Gegenlicht, Netzfrequenz, Farbe ein, Zoom, Schwenken, Neigen, Drehen und Blende auf, soweit die Kamera sie hat. Die Vorschau bleibt dabei mindestens 90 DIP hoch.
* **Gegenlicht** und **Farbe ein** (Bereich 0–1) als Schalter, **Netzfrequenz** als Auswahl 50 Hz / 60 Hz (UVC), **Schwenken/Neigen** gesperrt, solange der Zoom ganz draußen steht.
* Tests: `regler::alle`, `Art`, `auswahl`, `gesperrt`, `layout::kamera` mit weiteren Reglern; 75 Tests.
* Test W-39 (Kamera-Regler) auf WOLFI-W1126 bestanden. Weitere Regler noch nicht auf echter Hardware geprüft (W-40).

## [0.2.3] (20.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: „Test ok weiter“ (W-38a mit 0.2.2 bestanden). Was: Programm, Doku, CRA.

* **Kamera-Regler** (M3-2): Helligkeit, Kontrast, Weißabgleich (in K), Belichtung (als Zeit) und Fokus unter der Vorschau, nur die, die die Kamera hat; Kästchen „Auto“; Doppelklick auf einen Regler stellt den Standardwert ein; Bereich und Standard im Tooltip.
* Gestellt über den Thread der Vorschau (die Kamera wird nicht zweimal geöffnet); Werte werden jede Sekunde nachgelesen. Ohne laufende Vorschau sind die Regler gesperrt.
* Treiberwerte geprüft (R-05): `src/regler.rs` (7 Tests), `kamera::Steuer`, `layout::kamera` mit Regler-Zeilen (1 Test). 71 Tests.
* Test W-38a (Bild richtig herum) auf WOLFI-W1126 bestanden. Regler noch nicht auf echter Hardware geprüft (W-39).

## [0.2.2] (20.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: „Nicht ganz ok, Das Kamerabild ist upside down. Alles andere passt.“ (Test W-38 mit 0.2.1). Was: Programm, Doku.

* **Kamera-Vorschau stand auf dem Kopf** (W-38a): Windows speichert RGB32-Bilder von unten nach oben, gab das aber nicht im Format an. somika liest jetzt die oberste Zeile und den Zeilenabstand direkt aus dem Bildpuffer (`IMF2DBuffer2`); sonst gilt „RGB ohne Angabe = von unten nach oben“. Neue Funktion `vorschau::zeilen_ab` mit Test (65 Tests).
* Test W-38 sonst bestanden (Vorschau, Minimieren, Anhalten, belegt, abziehen, Datenschutz, dunkel).

## [0.2.1] (20.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: „M3 starten“. Was: Programm, Doku, CRA.

* **Bereich Kamera** (M3-1) statt des Platzhalters: Auswahl der Kamera (Alt+K), **Live-Vorschau** mit dem Seitenverhältnis der Kamera, Statuszeile mit Format und Bildrate, Knöpfe „■ Vorschau anhalten“ (Alt+C) und „In Windows öffnen“ (Alt+Ö).
* Die Vorschau läuft nur, solange das Fenster nicht minimiert ist, und gibt die Kamera beim Minimieren, Anhalten, Wechseln und Schließen frei (R-04). Bilder liegen nur im Arbeitsspeicher und werden nie gespeichert.
* Verständliche Fehler: Kamera belegt, getrennt, vom Windows-Datenschutz gesperrt (dann öffnet „In Windows öffnen“ Datenschutz › Kamera). Neue und abgezogene Kameras erkennt somika ohne Neustart.
* Neue Module `src/vorschau.rs` (5 Tests) und `src/win/vorschau.rs` (eigener Thread, Source Reader von Media Foundation), `layout::kamera` (2 Tests), `kamera::liste`. 64 Tests.
* Neue Frage F-15 (Vorschau automatisch oder erst auf Klick). Noch nicht auf echter Hardware geprüft (W-38).

## [0.2.0] (20.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: „Test ok weiter“ (Tests W-35 bis W-37 mit 0.1.11 auf WOLFI-W1126 bestanden). Was: Programm, CI, Doku, Audit.

* **M2 abgeschlossen:** Eingabe mit Pegel, Verstärkung und „Mikrofon anhören“, Lautstärkemixer, Monoaudio, „Bei Anrufen“, „Über somika“ und „Zurücksetzen“, alles auf WOLFI-W1126 geprüft (W-32 bis W-37).
* **Sicherheitsaudit M2** in `sicherheit/audits/2026-12-20.md`: keine bekannte ausnutzbare Schwachstelle; offen beim Hersteller Code-Signatur, PPC-Seal und Private Vulnerability Reporting.
* **Befund M2-B1 behoben:** Ein `unsafe`-Aufruf stand seit 0.1.4 in `src/main.rs` statt in `src/win/` (gegen die eigene Regel, kein Sicherheitsfehler). Verlegt nach `src/win/topologie.rs`; die CI bricht ab, wenn `unsafe` außerhalb von `src/win/` steht.
* Sonst unverändert gegenüber 0.1.11.

## [0.1.11] (20.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: „M2-6 jetzt bauen“. Was: Programm, CI, Doku, CRA, Audit.

* **Über somika** (Alt+Ü oder F1, Audit M-5): Task-Dialog mit Version, Architektur, Hersteller, Lizenz, Ort der somika.ini und Links zu Releases, Sicherheitsmeldung, Quellcode und Lizenz. Nur diese vier Adressen werden geöffnet, und nur auf Klick (`src/info.rs`, 3 Tests).
* **Zurücksetzen …** (Alt+Z, Audit M-5): löscht nach Rückfrage (Vorgabe „Nein“) die somika.ini, setzt das Fenster mittig und speichert die Lage bis zum nächsten Start nicht. Windows-Einstellungen bleiben unberührt.
* Fußzeile: Hinweiszeile links, die beiden Knöpfe rechts (`layout::fuss`, getestet).
* **`cargo auditable`** im Release-Workflow (Audit M-4): Abhängigkeitsliste in der exe; der Workflow prüft, dass sie da ist.
* M2 ist damit gebaut. Noch nicht auf echter Hardware geprüft (W-35 bis W-37); danach Audit M2 und 0.2.0.

## [0.1.10] (20.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: „M2-5 jetzt bauen“. Was: Programm, Doku, CRA.

* **Monoaudio** (M2-5, F-12 Variante a): Kästchen in der Ausgabe (Alt+O) und Knopf „In Windows umschalten“ (Alt+I, öffnet Barrierefreiheit › Audio). Nach dem Umschalten steht „Wirkt nach Ab- und Anmelden“ in der Hinweiszeile.
* **Bei Anrufen** (Ducking): Auswahl in der Eingabe (Alt+N) mit den vier Stufen der Systemsteuerung, wirkt sofort.
* Beide folgen Änderungen in Windows spätestens nach 5 s. Ausgabe 8 Zeilen, Eingabe 9 Zeilen; neue Tests in `src/layout.rs` und `src/steuerung.rs` (`DUCKING_STUFEN`, `ducking_index`).
* Neues Risiko R-12 (Registry-Werte anderer Bereiche) in der Risikobewertung; Nutzerinformation ergänzt. Noch nicht auf echter Hardware geprüft (W-36).

## [0.1.9] (20.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: „Test ok, alles perfekt, bitte weiter machen.“ Was: Programm, Doku, CRA.

* **Lautstärkemixer** (M2-4): Gruppe „LAUTSTÄRKEMIXER“ (Alt+X) mit einer Zeile je App für das in somika gewählte Ausgabegerät: Name, Regler, Zahl, Stumm. Bei drei Spalten unter der Ausgabe, bei zwei unter der Eingabe. Nachlesen jede Sekunde, nicht im minimierten Fenster.
* Neues Modul `src/mixer.rs` (Sitzungen je Prozess zusammenfassen, Namen ohne „.exe“, Systemsounds zuerst, doppelte Namen mit Prozess-ID; 6 Tests), `Mixer` in `src/win/audio.rs`, `layout::mixer_platz` und `layout::mixer` (2 Tests).
* Tests W-32 (Eingabe) und W-34 (Mikrofon anhören) auf WOLFI-W1126 bestanden. Mixer noch nicht auf echter Hardware geprüft (W-35).

## [0.1.8] (20.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: „M2-3 jetzt bauen“. Was: Programm, Doku, CRA.

* **Mikrofon anhören** (M2-3): Knopf in der Eingabe (Alt+H). Das gewählte Mikrofon ist sofort über das in somika gewählte Ausgabegerät zu hören; eigener Thread `src/win/anhoeren.rs`, Windows wandelt Formate um, höchstens 60 ms Vorrat. Die Windows-Einstellung „Dieses Gerät als Wiedergabequelle verwenden“ bleibt unberührt.
* **Rückkopplungswarnung:** Ist das Ausgabegerät kein Kopfhörer oder Headset (Bauart aus `PKEY_AudioEndpoint_FormFactor`), fragt somika vorher, Vorgabe „Nein“.
* Anhören endet beim zweiten Klick, beim Minimieren und bei Wechsel von Mikrofon oder Ausgabegerät (R-04). Fehler stehen in der Hinweiszeile.
* Layout: Die Eingabe hat unten links jetzt ebenfalls einen Knopf; Knopfbreite aus dem längsten Text gemessen. Neue Tests in `src/ausgabe.rs` und `src/layout.rs`.
* Risikobewertung R-04 und Nutzerinformation ergänzt. Noch nicht auf echter Hardware geprüft (W-34).

## [0.1.7] (20.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: Ausgabe von `somika konsole` mit 0.1.6 auf WOLFI-W1126. Was: Doku.

* Test W-33b bestanden: Umlaute über `| Out-Host` richtig (Konsole 850). Befund: Auf WOLFI-W1126 ist die UTF-8-Beta von Windows eingeschaltet (OEM und ANSI 65001); das erklärt, warum 0.1.5 noch UTF-8 schrieb.
* Programm unverändert gegenüber 0.1.6 (nur die Versionsnummer).

## [0.1.6] (20.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: Nachtest 0.1.5 auf WOLFI-W1126 (Umlaute weiter kaputt; PowerShell 5.1, Codepage 850). Was: Programm, CI, Doku.

* **Fehler behoben (W-33b):** Die Korrektur aus 0.1.5 wirkte nicht. Mit `| Out-Host` war somika an keine Konsole angehängt; Windows lieferte keine brauchbare Codepage, und somika fiel auf UTF-8 zurück. Jetzt hängt sich somika immer an die Konsole des Aufrufers an und stellt umgeleitete Kanäle danach wieder her; umgewandelt wird in die Codepage dieser Konsole, ohne Konsole in die OEM-Codepage, nie mehr in UTF-8.
* Neuer Befehl `somika konsole`: zeigt Art der Ausgabe, Codepages und eine Probezeile mit Umlauten. CI führt ihn aus.

## [0.1.5] (20.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: Testergebnis `somika verstaerkung` auf WOLFI-W1126 (W-33). Was: Programm, CI, Doku.

* **Fehler behoben (W-33a):** Über `| Out-Host` (und jede andere Pipe oder Umleitung) kamen Umlaute und Anführungszeichen kaputt an, z. B. „Lautst├ñrke“. Alle Befehle schreiben jetzt über `win::system::schreiben`: in eine Konsole wie bisher Unicode, in eine Pipe oder Datei in der Codepage der Konsole (ohne Konsole: OEM-Codepage). Neues Windows-Merkmal `Win32_Globalization` (nur `WideCharToMultiByte`, `GetOEMCP` aus kernel32).
* Test W-33: Die Logitech C920 hat keine Mikrofonverstärkung; somika erkennt das richtig (Bericht in `docs/m2/`).
* CI führt `somika verstaerkung` aus und zeigt eine Zeile der Hilfe über eine Pipe an.

## [0.1.4] (20.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: „M2-2 jetzt bauen“. Was: Programm, Doku.

* **Mikrofonverstärkung** (M2-2): neue Zeile „Verstärkung“ in der Eingabe mit Regler und Wert in dB (Alt+V), wie „Mikrofonverstärkung“ unter Eigenschaften › Pegel in Windows. Gelesen aus der Audio-Topologie des Treibers (`src/win/topologie.rs`); welcher Knoten die Verstärkung ist, entscheidet `src/verstaerkung.rs` (7 Tests, u. a. Logitech C920 ohne Verstärkung, W-08). Ohne Verstärkung: Regler gesperrt, „–“.
* Neuer Befehl `somika verstaerkung`: listet je Mikrofon alle Teile der Topologie mit Bereich und Wert und die Wahl von somika. Ändert nichts.
* Layout: Eingabe hat 8 Zeilen (`layout::audio_hoehe`).
* Noch nicht auf echter Hardware geprüft (Test W-33 in docs/04).

## [0.1.3] (20.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: „Automatisch lassen“ (Antwort auf F-14). Was: Doku, CRA.

* Entscheidung F-14: Die Pegelanzeige misst weiter automatisch, solange das Fenster sichtbar ist; kein Knopf „Pegel messen“. Eingetragen in docs/03, docs/04, docs/06 und Risikobewertung R-04.
* Programm unverändert gegenüber 0.1.2 (nur die Versionsnummer).

## [0.1.2] (20.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: „dann mach weiter“ (M2). Was: Programm, Doku, CRA.

* **Bereich Eingabe** (M2-1): Mikrofon wählen und als Standard setzen, Lautstärke, Stumm, Format, „In Windows öffnen“. Windows meldet Änderungen wie bei der Ausgabe sofort.
* **Pegelanzeige** mit 20 Segmenten (grün, gelb, rot; hell, dunkel, Hochkontrast). Dafür ein eigener Aufnahme-Strom, nur solange das Fenster nicht minimiert ist; die Daten werden sofort ungelesen verworfen. Gesperrtes Mikrofon (Datenschutz) wird einmal gemeldet. Neu `src/pegel.rs` (getestet), `src/win/pegelmesser.rs`.
* Zugriffstasten Alt+A (Ausgabe) und Alt+E (Eingabe); Eingabe: D, R, M, F.
* Umbau: Ausgabe und Eingabe teilen sich einen Audio-Bereich im Fenster (`Bereich`, `layout::audio`).
* Risikobewertung R-04 und Nutzerinformation zur Aufnahme ergänzt; neue Frage F-14 (Pegel automatisch oder erst nach Klick).
* Testberichte für M2 in `docs/m2/`.

## [0.1.1] (20.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 20.12.2026: „somika ist jetzt public, bitte passe alles daran an“. Was: Doku, SECURITY.md, Release-Hinweise.

* Das Repository ist seit 20.12.2026 **öffentlich**. Releases lassen sich jetzt **ohne Anmeldung** herunterladen; README, docs/04 und die Release-Hinweise sagen das.
* Vor der Anpassung geprüft: keine Schlüssel oder Zugangsdaten in Dateien oder Git-Geschichte.
* `SECURITY.md`: Weg zu „Report a vulnerability“ mit Link; Hinweis, dass ein Issue jetzt jeder sieht.
* Fragen F-08 und F-13 erledigt. Offen beim Hersteller: unter Settings › Security „Private vulnerability reporting“ einschalten.
* Sicherheitsaudit 2026-12-19 um einen Nachtrag ergänzt.
* Programm unverändert gegenüber 0.1.0 (nur die Versionsnummer).

## [0.1.0] (19.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 19.12.2026: „0.1.0 jetzt“. Was: CI, Doku, CRA, Audit.

**Meilenstein M1 abgeschlossen:** Fenster mit dem Bereich **Ausgabe** (Gerät, Als Standard, Lautstärke, Stumm, Balance, Format, Testton), Lage/Größe/Monitor merken, Benachrichtigungen von Windows, Tastatur, Tooltips, Dunkelmodus, Hochkontrast, Release-Workflow, Versionsangaben. Inhaltlich wie 0.0.13 bis 0.0.20 (siehe dort), alles auf WOLFI-W1126 geprüft.

* **Test 0.0.20 bestanden** (W-31): Bericht in `docs/m1/`. Bekannt: Windows SmartScreen warnt, weil die exe noch nicht signiert ist; 0.1.0 erscheint auf Wunsch des Herstellers trotzdem (F-09 offen).
* **Sicherheitsaudit** zum Abschluss von M1: `sicherheit/audits/2026-12-19.md` (Ergebnis je Anforderung aus `cra/03`, Maßnahmen M-1 bis M-5).
* CI und Release-Workflow prüfen, dass keine Netzwerk-Bibliothek in der exe steht (`ws2_32`, `winhttp`, `wininet`, `webio`; cra/03 A-05).
* Neu `.github/workflows/rustsec.yml`: `cargo deny` jede Woche gegen die aktuelle RustSec-Datenbank (cra/03 B-03).
* **Korrektur:** In 0.0.19 stand, die Release-Seite gehe „ohne Anmeldung“. Das stimmt nicht, solange das Repository privat ist; neue Frage F-13 (Repository öffentlich machen).
* Erstes normales Release (nicht mehr „Pre-release“). Hilfetext ohne „Vorversuch M0“.

## [0.0.20] (19.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 19.12.2026: „bitte mach weiter“. Was: Code (Bau), CI, Doku.

* **Erstes automatisches Release** [v0.0.19](https://github.com/WPreier/somika/releases/tag/v0.0.19) entstanden und nachgeprüft: alle Aufträge grün, Prüfsumme der x64-exe stimmt.
* **Versionsressource** der exe (`VS_VERSIONINFO`, docs/05): Dateiversion, Produktversion, Produktname, Hersteller, Copyright, Beschreibung, Originaldateiname; Sprache Deutsch. `build.rs` erzeugt die `.res`-Datei mit `src/versionsressource.rs` (2 Tests, jetzt 31) und übergibt sie dem Linker; kein Ressourcen-Compiler, keine Bibliothek.
* CI und Release-Workflow prüfen, dass die Angaben in der exe zu `VERSION` passen.
* Doku: `docs/02`, `docs/04` (Stand, Anleitung „Versionsangaben“), `docs/05`, `docs/09`, `docs/m1`.

## [0.0.19] (19.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 19.12.2026: „Danke passt alles, bitte mach weiter“. Was: CI, Skript, Doku, CRA.

* **Test 0.0.18 auf WOLFI-W1126 bestanden** (W-30): Bericht in `docs/m1/`.
* **Release-Workflow** (M1-6, `.github/workflows/release.yml`): Bei jeder neuen `VERSION` in `main` prüft er Version, Clippy, Tests, `cargo deny` und Manifest, baut die exe für x64 und ARM64 und legt das GitHub-Release `vX.Y.Z` mit Tag an. Am Release: `somika-X.Y.Z-x64.exe`, `somika-X.Y.Z-arm64.exe`, `SHA256SUMS`, `SICHERHEITSBERICHT-X.Y.Z.md`, SBOM, Siegel-Liste, `LICENSE`, `NOTICE`; Versionshinweise aus diesem CHANGELOG. 0.0.x als Vorabversion.
* **Sicherheitsbericht** `ci/sicherheitsbericht.sh`: Version, Commit, Werkzeuge, Ergebnis `cargo deny`, Tests, Prüfsummen, Abhängigkeiten.
* Download ohne GitHub-Anmeldung über die Release-Seite. Tags entstehen ab jetzt im Workflow.
* Doku: `docs/04` (Stand, Anleitung „holen und prüfen“), `docs/05` (Ablauf), `docs/09`, README; CRA: `cra/03` A-01, A-06, B-07, `cra/05` Nr. 6.

## [0.0.18] (17.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 17.12.2026: „Ja Test ist ok, bitte weiter machen“. Was: Code, Doku.

* **Test 0.0.16 und 0.0.17 auf WOLFI-W1126 bestanden** (W-28, W-29): Bericht in `docs/m1/`.
* **Dunkelmodus** (M1-1): folgt „Standard-App-Modus“ von Windows, umschalten ohne Neustart. Dunkle Titelleiste (`DwmSetWindowAttribute`), Knöpfe, Auswahlliste und Tooltips mit Windows-Themen, eigene Farben für Texte und Hintergrund (Windows-11-Werte, Kontrast nach WCAG getestet).
* **Hochkontrast**: hat Vorrang; somika malt dann nichts selbst.
* Neu: `src/farben.rs` (2 Tests, jetzt 29), `system::farbmodus`. Neue Funktionsgruppen von `windows-rs`: `Win32_Graphics_Dwm`, `Win32_UI_Accessibility`; kein neuer Baustein.
* Doku: `docs/03` (Umsetzung, bekannte Grenze), `docs/04` (Stand, Testanleitung „Dunkelmodus und Hochkontrast“), `docs/09`.

## [0.0.17] (17.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 17.12.2026: „Bitte mach weiter“ (M1). Was: Code, Doku.

* **Testton** (M1-3): Knopf „▶ Testton“ (Alt + T) neben „In Windows öffnen“. Sinus 440 Hz, 1 s, −12 dBFS, 10 ms ein- und ausgeblendet; bei Stereo erst links, dann rechts; auf dem in somika gewählten Gerät. Eigener Thread mit eigenem COM, `IAudioClient` im gemeinsamen Modus mit dem Mischformat (32 Bit Gleitkomma, 16/24/32 Bit Ganzzahl). Während er spielt, ist der Knopf gesperrt; Ergebnis in der Hinweiszeile.
* Neu: `src/win/testton.rs`; Tonerzeugung und Umwandlung in `src/ausgabe.rs` mit 2 Tests (jetzt 27). Layout: letzte Zeile der Ausgabe mit zwei Knöpfen (Test in `src/layout.rs` erweitert).
* Doku: `docs/04` (Stand, Testanleitung „Testton“), `docs/09`.

## [0.0.16] (17.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 17.12.2026: „Test zeigt alles ok. Bitte mach weiter“. Was: Code, Doku.

* **Test 0.0.14 und 0.0.15 auf WOLFI-W1126 bestanden** (W-26, W-27): Bericht in `docs/m1/`.
* **Zugriffstasten** (M1-1, Bedienbarkeit): Alt + G (Gerät), S (Als Standard), L (Lautstärke), U (Stumm), B (Balance), W (In Windows öffnen).
* **Tooltips** mit vollem Gerätenamen und vollem Format (für abgeschnittene Texte).
* Werte-Texte (Rolle, Format, Zahl, Hinweiszeile) zeigen „&“ als Zeichen (`SS_NOPREFIX`), damit Gerätenamen wie „Bang & Olufsen“ richtig erscheinen.
* Doku: `docs/04` (Stand, Testanleitung „Zugriffstasten und Tooltips“), `docs/m1`.

## [0.0.15] (17.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 17.12.2026: „weiter mit M1“. Was: Code, Doku.

* **Benachrichtigungen von Windows** (M1-4): `IMMNotificationClient` (Gerät angesteckt, abgezogen, Zustand, Standardgerät, Eigenschaften wie das Format) und `IAudioEndpointVolumeCallback` (Lautstärke, Stumm, Kanäle des gewählten Geräts). Die Rückrufe schicken dem Fenster nur eine Nachricht; gleichartige Meldungen werden zusammengefasst. Neu: `src/win/melder.rs`.
* Das Nachlesen alle 0,4 s entfällt; Rückfall-Takt alle 5 s (0,4 s, falls die Anmeldung scheitert). Weniger Prozessorlast, sofortige Anzeige.
* Kein neuer Baustein: Das Makro `implement` kommt aus `windows-core`, das schon benutzt wird.
* Doku: `docs/04` (Stand, Testanleitung „Benachrichtigungen“), `docs/09`, `docs/m1`.

## [0.0.14] (17.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 17.12.2026: „Zusätzlich zur Fensterposition und Größe auch den Monitor merken. […] weiter mit M1“. Was: Code, CI, Doku, CRA.

* **Test 0.0.13 auf WOLFI-W1126 bestanden** (alle 9 Prüfpunkte, W-24): neuer Ordner `docs/m1/` mit Bericht.
* **`somika.ini`** (M1-2, Teil; Wunsch W-25): Das Fenster merkt sich beim Schließen Lage, Größe, „maximiert“ und den **Monitor** und öffnet sich beim nächsten Start wieder dort. Monitor wird an seiner Geräteschnittstelle erkannt, ersatzweise am Anzeige-Namen; fehlt er, mittig auf dem Hauptmonitor. Andere Skalierung: Größe umgerechnet; kleinere Arbeitsfläche: Fenster ganz hineingeschoben. Das Fenster wird gleich am Zielort angelegt und hat so von Anfang an die richtige Skalierung.
* Ort: neben der exe (portabel), sonst `%APPDATA%\somika\somika.ini`. Schreiben über Zwischendatei. Strenge Prüfung nach R-07 (64 KiB, Zahlenbereiche, keine Steuerzeichen), unbekannte Schlüssel bleiben erhalten.
* Neue Befehle `somika einstellungen` (Ort und Inhalt) und `somika einstellungen zuruecksetzen` (Werkseinstellungen, CRA A-02). CI ruft `einstellungen` auf.
* Neu: `src/einstellungen.rs` (7 Tests, jetzt 25), `src/win/monitor.rs`.
* Doku: `docs/02`, `docs/03`, `docs/04` (Stand, Testanleitung „Lage und Monitor“), `docs/09`; CRA: `cra/02` R-07 umgesetzt, `cra/06` Datenliste.

## [0.0.13] (17.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 17.12.2026: „M1 starten“. Was: Code (erstes Fenster), CI, Doku.

* **Erstes Programmfenster** (M1-1, M1-3 teilweise): `somika.exe` ohne Angaben öffnet ein Fenster mit dem Bereich **Ausgabe**: nur aktive Geräte, Rolle und „Als Standard“ (`IPolicyConfig`), Lautstärke mit Zahl, Stumm, Balance (zwei Kanäle), Format, „In Windows öffnen“ (`ms-settings:sound`), Hinweiszeile. Eingabe und Kamera als Platzhalter. Änderungen von außen werden alle 0,4 s nachgelesen.
* Layout nach `docs/03` in `src/layout.rs` (drei/zwei/eine Spalte, Feldregeln, DIP↔Pixel) mit Tests; Systemschrift je DPI, Neuberechnung bei `WM_DPICHANGED`, Mindestgröße 480 × 400 DIP, Startgröße 1180 × 720 DIP (höchstens 80 % der Arbeitsfläche), Tab-Taste zwischen den Feldern.
* **Manifest** (`res/somika.exe.manifest`: `asInvoker`, `PerMonitorV2`, Common Controls 6, UTF-8, `longPathAware`), eingebettet durch `build.rs` über den Microsoft-Linker, ohne zusätzliche Bibliothek. CI prüft das.
* **Fensterprogramm:** keine Konsole beim Doppelklick; Kommandozeilen-Befehle hängen sich an die aufrufende Konsole an (in PowerShell `| Out-Host`). CI entsprechend angepasst.
* `src/ausgabe.rs` (Prozent, Balance) mit Tests; jetzt 18 Tests. Neue Funktionsgruppen von `windows-rs` (Gdi, Controls, HiDpi, Shell, WindowsAndMessaging, Console); kein neuer Baustein.
* Doku: `docs/04` (Stand M1, Testanleitung für das Fenster), `docs/02` (Manifest, Fensterprogramm, Threads), `docs/09` (Hinweis `| Out-Host`, Code-Aufbau).

## [0.0.12] (17.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 17.12.2026: Antwort auf F-12 „Variante a nehmen“. Was: Doku.

* Entscheidung Monoaudio (F-12, Variante a): somika schreibt den Wert, zeigt „Wirkt nach Ab- und Anmelden“ und daneben „Sofort in Windows umschalten“. Eingetragen in `docs/06`, `docs/03`, `docs/04` (M2) und im M0-Bericht.

## [0.0.11] (17.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 17.12.2026: Rückmeldung „Monoaudio funktioniert getestet mit Urbanista Headset aber nur nach Ab- und Wieder anmelden. Ja die Einstellungsseite hat korrekt angezeigt.“ Was: Doku, Abschluss M0.

* W-23: Monoaudio über die Registry wird von den Einstellungen sofort angezeigt, wirkt aber erst nach Ab- und Anmelden. Eingetragen in `docs/m0/2026-12-17-wolfi-w1126-m0-4-m0-5.md` (mit Ergebnis M0), `docs/m0/README.md`, `docs/01` (Schnittstellentabelle und Ergebnisse), `docs/03` (Monoaudio in der Oberfläche).
* **M0 abgeschlossen** (`docs/04`: M0-4 bestanden, M0-5 mit Einschränkung, M0-6 erledigt).
* `docs/06`: neue Frage F-12 (wie Monoaudio anbieten) und Vorschlag V-07.

## [0.0.10] (17.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 17.12.2026: Rückmeldung „Kamera: Ja, Ducking: Ja. Wie kann ich Monoaudio testen?“. Was: Doku.

* Ergebnisse M0-4 und M0-5 auf WOLFI-W1126: `docs/m0/2026-12-17-wolfi-w1126-m0-4-m0-5.md` (W-21 Kamera-Standardwert bestanden, W-22 Ducking bestanden, W-23 Monoaudio ausstehend) mit Anleitung „So hört man Monoaudio“.
* `docs/04` (M0-4, M0-5, Hörprobe), `docs/m0/README.md` nachgezogen.

## [0.0.9] (17.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 17.12.2026: „M0-4 und M0-5 bauen“. Was: Code, CI, Doku.

* **M0-4 `somika kamera-standard`:** zeigt Kameras mit Nummer und gespeicherte Standardwerte für alle Apps; `kamera-standard <nr> <regler> <wert>` speichert einen Regler über den Frame Server (`IMFCameraConfigurationManager`, `GetOrAddControl`, `SaveDefaults`, wie im Microsoft-Beispiel CameraSettingsExternalSettingsApp), vorher Prüfung gegen den Bereich der Kamera; `… entfernen` löscht ihn wieder. 18 Regler (Bild und Kamerasteuerung).
* **M0-5 `somika mono [an|aus]`** und **`somika ducking [stumm|80|50|nichts|standard]`:** lesen bzw. schreiben nur `AccessibilityMonoMixState` und `UserDuckingPreference` unter `HKCU\Software\Microsoft\Multimedia\Audio`; jede Änderung zeigt vorher/nachher und den Befehl zum Zurückstellen.
* Neu `src/steuerung.rs` (Regler-Namen, Ducking-Stufen) mit Tests; Tests für die neuen Befehle; jetzt 9 Tests.
* CI ruft die neuen Befehle nur lesend auf (der Runner hat keine Kamera).
* Doku: Testanleitung „So testest Du M0-4 und M0-5“ in `docs/04`, Befehle und Funktionsweise in `docs/09`, `docs/m0/README.md`.

## [0.0.8] (17.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 17.12.2026: zweiter Bericht von `somika probe` (0.0.5) auf WOLFI-W1126 übergeben. Was: Doku.

* Zweiter M0-Lauf ausgewertet: `docs/m0/2026-12-17-wolfi-w1126-0.0.5.md` (Befunde W-15 bis W-20). Frame-Server-Standardwerte **vorhanden** (bestätigt die Korrektur aus 0.0.5), C920 ohne gespeicherte Standardwerte, Programmnamen im Mixer („chrome.exe“), Automatik-Regler ändern ihre Werte selbst, fehlende erweiterte Steuerungen mit 0x80070490 oder 0x80070492.
* M0-2 abgeschlossen; `docs/01`, `docs/04`, `docs/m0/README.md` nachgezogen.

## [0.0.7] (17.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 17.12.2026: Antwort auf F-11 „Kein solches Gerät“. Was: Doku.

* Es gibt **kein Testgerät mit Windows Studio Effects**. Folgen eingetragen: `docs/06` (F-11 beantwortet), `docs/04` (M0-2 und Risiko), `docs/m0/README.md` (Lauf entfällt), `docs/01`.
* CRA (freiwillig): neues Risiko **R-11** „Studio Effects nie auf echter Hardware geprüft“ mit Maßnahmen in `cra/02`; Hinweis für Nutzer in `cra/06` (Anhang II Nr. 5).

## [0.0.6] (17.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 17.12.2026: Antwort „Studio Effects fehlen“ (Einstellungen auf WOLFI-W1126 geprüft); „bitte immer alles in den main branch mergen, auf GitHub committen und auf Google Drive sichern“. Was: Doku.

* WOLFI-W1126 ist **kein Testgerät für Windows Studio Effects** (USB-Kamera C920, in den Einstellungen bestätigt). Eingetragen in `docs/m0/2026-12-17-wolfi-w1126.md` (W-13, offene Fragen), `docs/m0/README.md`, `docs/01`, `docs/04` (M0-2, Risiko Studio Effects mit Vorgehen ohne Gerät), `docs/06` (F-06 Nachtrag, neue Frage F-11: Gerät mit Studio Effects).
* Korrektur: In `docs/m0/README.md` stand in 0.0.5 noch die alte Zeile „WOLFI-W1226, ausstehend“; jetzt der ausgewertete Lauf.

## [0.0.5] (17.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 17.12.2026: Bericht von `somika probe` auf WOLFI-W1126 übergeben (Auswertung und Ablage unter `docs/m0/`); „bitte keinen Mandanten in PPC-Seal anlegen, nur PPC-Seal wie als externe Benutzer benutzen“. Was: M0-Auswertung, Korrekturen im Prüfprogramm, Doku.

* **M0 auf WOLFI-W1126** ausgewertet: `docs/m0/2026-12-17-wolfi-w1126.md` (Befunde W-01 bis W-14, offene Fragen, Bericht unverändert). Ergebnisse in `docs/01`, Folgen für die Oberfläche in `docs/03` (nur aktive Audiogeräte, Netzfrequenz als 50/60 Hz, Gegenlicht als Schalter, Weißabgleich in Kelvin, App-Namen im Mixer).
* Korrektur Prüfprogramm: Die Frame-Server-Prüfung suchte eine nicht vorhandene Funktion in `mfsensorgroup.dll` und meldete deshalb immer „fehlt“. Jetzt `CoCreateInstance(CLSID_CameraConfigurationManager)`; zusätzlich je Kamera die Anzahl gespeicherter Standardwerte (`LoadDefaults`, nur lesen).
* Neu: Lautstärkemixer zeigt den Namen der exe, wenn eine Sitzung keinen Anzeigenamen hat (`OpenProcess` nur mit Leserechten, `QueryFullProcessImageNameW`). Neue Funktionsgruppe `Win32_System_Threading` von `windows-rs` (kein neuer Baustein).
* Korrektur: Der Testrechner heißt **WOLFI-W1126** (bis 0.0.4 stand „WOLFI-W1226“).
* **PPC-Seal ohne eigenen Mandanten:** `docs/08` 8.2 neu: somika nutzt PPC-Seal wie ein externer Benutzer; was auf PPC-Seal-Seite zu tun ist (Zertifikat von `seals.ppc.at` reparieren, normalen Zugang ausgeben oder vorhandenen weiterbenutzen). `docs/05`, `docs/06` (F-07 geändert), README, `ci/siegeln.ps1` (Kommentar) angepasst.

## [0.0.4] (16.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier (Fortsetzung M0). Was: Korrektur im Prüfbericht, erster M0-Lauf dokumentiert.

* Erster automatischer Lauf von `somika probe` auf Windows (GitHub-Runner, Windows Server 2025, Build 26100, ohne Geräte) erfolgreich; CI für x64 und ARM64 grün; `somika.exe` x64 = 281 kB. Dokumentiert in `docs/m0/` (neu, mit Übersicht der ausstehenden Läufe).
* Korrektur: `IPolicyConfig` meldete ohne Standard-Ausgabegerät fälschlich „fehlt“; jetzt drei Stufen (funktionsfähig / vorhanden, nicht geprüft / fehlt).
* Fehlende Registry-Werte erscheinen als „nicht gesetzt“ statt „Registry-Fehler 2“.
* Doku: `docs/04` (M0-1 erledigt), `docs/09` (Lesehilfe), README.

## [0.0.3] (16.12.2026)

Wer: Claude (Anthropic) als Mitautor im Auftrag von Wolfgang Preier. Auftrag 16.12.2026: „dann kannst Du schon mit M0 starten“. Was: erster Code (Vorversuch M0), CI, SBOM, Doku.

* **Rust-Projekt** `somika` (Edition 2024, ab Rust 1.88), einzige Bibliothek `windows-rs` 0.101 (Microsoft); statische C-Laufzeit (`.cargo/config.toml`), Release-Profil auf Größe optimiert.
* **Prüfprogramm `somika probe [--datei <pfad>]`** (M0-2): liest Windows-Version, Datenschutz-Freigaben, Ducking/Monoaudio aus der Registry, alle Audio-Endpunkte (Name, ID, Zustand, Standard/Kommunikation, Lautstärke, Stumm, Kanäle und Balance, dB-Bereich, Geräte- und Mischformat, Audioverbesserungen, Lautstärkemixer je Programm), prüft `IPolicyConfig` und die Kamera-Standardwerte des Frame Servers, liest alle Kameras mit Bildreglern, Kamerasteuerung und erweiterten Steuerungen (Windows Studio Effects, HDR). Ändert nichts.
* **`somika standard <ID> [alle|standard|kommunikation]`** (M0-3): Standardgerät setzen über `IPolicyConfig`.
* Schutz: Windows-Version ≥ Build 26100 wird geprüft, DLLs nur aus System32, `unsafe` nur unter `src/win/` mit Begründung, Gerätenamen für Tabellen entschärft.
* Tests für die plattformunabhängige Logik (Befehle, Zeit, Prozent, Balance, Formate, Tabellen).
* **CI** erweitert: Format, Clippy, Tests (Linux), `cargo deny`, Bau und Clippy für Windows x64 und ARM64 mit Probelauf; `somika.exe` mit Prüfsumme als Artefakt am Lauf. `deny.toml` neu.
* **SBOM** mit `ci/sbom.sh` (CycloneDX 1.6, Hersteller ergänzt, Bau-Bausteine markiert, lokale Pfade entfernt): `sbom/somika-0.0.3.cdx.json`.
* Doku: `docs/09-pruefprogramm.md` neu; Anleitung „So führst Du den Vorversuch aus“ in `docs/04` (Abschnitt M0, für WOLFI-W1226); `docs/02`, `cra/08`, `NOTICE`, README (Bauen und prüfen), `docs/00` nachgezogen; `.gitignore` um `/target/` ergänzt.
* Offen in M0: Läufe auf echten Rechnern (WOLFI-W1226), M0-4 Kamera-Standardwerte speichern, M0-5 Monoaudio/Ducking ändern (0.0.4).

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

[0.4.6]: https://github.com/WPreier/somika/compare/v0.4.5...v0.4.6
[0.4.5]: https://github.com/WPreier/somika/compare/v0.4.4...v0.4.5
[0.4.4]: https://github.com/WPreier/somika/compare/v0.4.3...v0.4.4
[0.4.3]: https://github.com/WPreier/somika/compare/v0.4.2...v0.4.3
[0.4.2]: https://github.com/WPreier/somika/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/WPreier/somika/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/WPreier/somika/compare/v0.3.11...v0.4.0
[0.3.11]: https://github.com/WPreier/somika/compare/v0.3.10...v0.3.11
[0.3.10]: https://github.com/WPreier/somika/compare/v0.3.9...v0.3.10
[0.3.9]: https://github.com/WPreier/somika/compare/v0.3.8...v0.3.9
[0.3.8]: https://github.com/WPreier/somika/compare/v0.3.7...v0.3.8
[0.3.7]: https://github.com/WPreier/somika/compare/v0.3.6...v0.3.7
[0.3.6]: https://github.com/WPreier/somika/compare/v0.3.5...v0.3.6
[0.3.5]: https://github.com/WPreier/somika/compare/v0.3.4...v0.3.5
[0.3.4]: https://github.com/WPreier/somika/compare/v0.3.3...v0.3.4
[0.3.3]: https://github.com/WPreier/somika/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/WPreier/somika/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/WPreier/somika/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/WPreier/somika/compare/v0.2.8...v0.3.0
[0.2.8]: https://github.com/WPreier/somika/compare/v0.2.7...v0.2.8
[0.2.7]: https://github.com/WPreier/somika/compare/v0.2.6...v0.2.7
[0.2.6]: https://github.com/WPreier/somika/compare/v0.2.5...v0.2.6
[0.2.5]: https://github.com/WPreier/somika/compare/v0.2.3...v0.2.5
[0.2.4]: https://github.com/WPreier/somika/commit/2b4c813
[0.2.3]: https://github.com/WPreier/somika/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/WPreier/somika/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/WPreier/somika/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/WPreier/somika/compare/v0.1.11...v0.2.0
[0.1.11]: https://github.com/WPreier/somika/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/WPreier/somika/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/WPreier/somika/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/WPreier/somika/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/WPreier/somika/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/WPreier/somika/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/WPreier/somika/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/WPreier/somika/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/WPreier/somika/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/WPreier/somika/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/WPreier/somika/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/WPreier/somika/compare/v0.0.20...v0.1.0
[0.0.20]: https://github.com/WPreier/somika/compare/v0.0.19...v0.0.20
[0.0.19]: https://github.com/WPreier/somika/compare/v0.0.18...v0.0.19
[0.0.18]: https://github.com/WPreier/somika/compare/v0.0.17...v0.0.18
[0.0.17]: https://github.com/WPreier/somika/compare/v0.0.16...v0.0.17
[0.0.16]: https://github.com/WPreier/somika/compare/v0.0.15...v0.0.16
[0.0.15]: https://github.com/WPreier/somika/compare/v0.0.14...v0.0.15
[0.0.14]: https://github.com/WPreier/somika/compare/v0.0.13...v0.0.14
[0.0.13]: https://github.com/WPreier/somika/compare/v0.0.12...v0.0.13
[0.0.12]: https://github.com/WPreier/somika/compare/v0.0.11...v0.0.12
[0.0.11]: https://github.com/WPreier/somika/compare/v0.0.10...v0.0.11
[0.0.10]: https://github.com/WPreier/somika/compare/v0.0.9...v0.0.10
[0.0.9]: https://github.com/WPreier/somika/compare/v0.0.8...v0.0.9
[0.0.8]: https://github.com/WPreier/somika/compare/v0.0.7...v0.0.8
[0.0.7]: https://github.com/WPreier/somika/compare/v0.0.6...v0.0.7
[0.0.6]: https://github.com/WPreier/somika/compare/v0.0.5...v0.0.6
[0.0.5]: https://github.com/WPreier/somika/compare/v0.0.4...v0.0.5
[0.0.4]: https://github.com/WPreier/somika/compare/v0.0.3...v0.0.4
[0.0.3]: https://github.com/WPreier/somika/compare/v0.0.2...v0.0.3
[0.0.2]: https://github.com/WPreier/somika/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/WPreier/somika/releases/tag/v0.0.1
