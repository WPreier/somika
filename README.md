# Somika

**So**und · **Mi**krofon · **Ka**mera: ein kleines, portables Open-Source-Tool für Windows 10/11, das Lautsprecher/Kopfhörer, Mikrofon und Kamera auf **einer Seite** zeigt und die wichtigsten Einstellungen direkt änderbar macht. Es fasst die Windows-11-Dialoge **Soundeinstellungen** und **Kamera** zusammen.

## Funktionen

| Bereich | Was geht |
|---|---|
| **Lautsprecher / Kopfhörer** | Standardgerät wählen, Lautstärke, Stummschalten, Live-Pegel, Format (kHz/Kanäle) |
| **Mikrofon** | Standardgerät wählen, Aufnahmepegel, Stummschalten, Mikrofontest mit Pegelanzeige |
| **Kamera** | Kamera wählen, Live-Vorschau, Helligkeit, Kontrast, Farbton, Belichtung, Weißabgleich, Fokus, Zoom, Gegenlichtausgleich (jeweils mit *Auto* und *Standardwert*, sofern die Kamera es unterstützt) |
| **Windows** | Direkte Knöpfe zu den Soundeinstellungen, zum klassischen Sound-Dialog (`mmsys.cpl`), zu den Kameraeinstellungen und zum Datenschutz |

Änderungen von außen (Lautstärketasten, andere Apps, Gerät angesteckt/abgezogen) werden sofort übernommen.

## Portabel

- Eine einzige `Somika.exe`. Keine Installation, kein installiertes .NET nötig.
- Keine Administratorrechte nötig.
- Schreibt nichts in die Registry und legt keine Dateien an.

Download: unter **Releases** `Somika-win-x64.exe` (oder `Somika-win-arm64.exe` für ARM-Geräte) laden und starten.

> Windows SmartScreen kann beim ersten Start warnen, weil die EXE nicht signiert ist: *Weitere Informationen › Trotzdem ausführen*.

## Bauen

Voraussetzung: [.NET 10 SDK](https://dotnet.microsoft.com/download).

```powershell
# Entwickeln / starten
dotnet run --project src/Somika

# Portable EXE erzeugen (liegt danach in publish\Somika.exe)
dotnet publish src/Somika -c Release -r win-x64 -o publish
```

GitHub Actions baut bei jedem Push die EXE für x64 und ARM64. Ein Tag `v*` (z. B. `v0.1.0`) hängt die EXEs automatisch an ein Release.

## Technik

- C# / .NET 10, WPF mit Windows-11-Optik (`ThemeMode="System"`, hell/dunkel nach System)
- Audio: Windows Core Audio (WASAPI) über [NAudio](https://github.com/naudio/NAudio); das Standardgerät wird wie in den Windows-Einstellungen über die Schnittstelle `IPolicyConfig` gesetzt
- Kamera: WinRT `Windows.Media.Capture` (`MediaCapture`, `MediaFrameReader`, `VideoDeviceController`)

```
src/Somika/
  Audio/            Core-Audio-Zugriff, Standardgerät setzen
  ViewModels/       Logik für Lautsprecher, Mikrofon, Kamera
  Infrastructure/   MVVM-Helfer, Aufruf der Windows-Dialoge
  MainWindow.xaml   Die eine Seite
```

## Hinweise

- **Datenschutz:** Für Kamera und Mikrofon muss unter *Einstellungen › Datenschutz und Sicherheit* der Zugriff für **Desktop-Apps** erlaubt sein.
- Der **Mikrofontest** öffnet das Mikrofon nur, solange er eingeschaltet ist (Windows zeigt dann das Mikrofonsymbol). Es wird nichts gespeichert oder gesendet.
- Nutzt eine andere App die Kamera exklusiv (z. B. Teams), zeigt Somika nur die Vorschau und sperrt die Regler.

## Lizenz

[Apache License 2.0](LICENSE)
