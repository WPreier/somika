// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Layout-Berechnung nach docs/03-oberflaeche.md. Reine Funktionen in DIP (96 DPI = 100 %),
//! ohne Windows-Code, daher unter Linux getestet. Das Fenster rechnet das Ergebnis mit der
//! DPI des Monitors in Pixel um.

/// Rechteck in DIP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rechteck {
    pub x: i32,
    pub y: i32,
    pub b: i32,
    pub h: i32,
}

impl Rechteck {
    pub const fn neu(x: i32, y: i32, b: i32, h: i32) -> Self {
        Self { x, y, b, h }
    }
    pub const fn rechts(&self) -> i32 {
        self.x + self.b
    }
    pub const fn unten(&self) -> i32 {
        self.y + self.h
    }
}

pub const RAND: i32 = 12;
pub const ZEILENABSTAND: i32 = 6;
pub const SPALTENABSTAND: i32 = 16;
pub const MIN_FENSTER: (i32, i32) = (480, 400);
/// Kleinste Größe des großen Kamerafensters (DIP, ab 0.4.2).
pub const MIN_KAMERAFENSTER: (i32, i32) = (320, 200);
pub const AUDIO_MIN: i32 = 280;
pub const AUDIO_MAX: i32 = 420;
pub const KAMERA_MIN: i32 = 320;

/// Wie die drei Bereiche angeordnet sind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anordnung {
    /// ≥ 960 DIP: Ausgabe | Eingabe | Kamera
    DreiSpalten,
    /// 640 bis 959 DIP: Ausgabe und Eingabe links untereinander, Kamera rechts
    ZweiSpalten,
    /// < 640 DIP: alles untereinander
    EineSpalte,
}

pub fn anordnung(breite: i32) -> Anordnung {
    if breite >= 960 {
        Anordnung::DreiSpalten
    } else if breite >= 640 {
        Anordnung::ZweiSpalten
    } else {
        Anordnung::EineSpalte
    }
}

/// Maße, die vom Text abhängen (gemessen mit der Systemschrift).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Masse {
    /// Zeilenhöhe: max(Schrifthöhe + 10, 28)
    pub zeile: i32,
    /// breiteste Beschriftung der Spalte + 8
    pub beschriftung: i32,
    /// Breite des Zahlenfelds („100“ gemessen + 6)
    pub zahl: i32,
    /// Breite des Stumm-Knopfs (Text gemessen + Kästchen)
    pub stumm: i32,
    /// Breite eines Textknopfs („Als Standard“, gemessen + 24)
    pub knopf: i32,
    /// Breite des Kästchens „Monoaudio“ (Text gemessen + Kästchen, ab 0.1.10)
    pub kaestchen: i32,
}

pub fn zeilenhoehe(schrift: i32) -> i32 {
    (schrift + 10).max(28)
}

/// Die drei Bereiche und die Hinweiszeile. `hoehe_audio` ist die Höhe, die Ausgabe bzw. Eingabe
/// brauchen (für die Anordnung untereinander).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bereiche {
    pub anordnung: Anordnung,
    pub ausgabe: Rechteck,
    pub eingabe: Rechteck,
    pub kamera: Rechteck,
    pub hinweis: Rechteck,
}

#[cfg(test)]
pub fn bereiche(breite: i32, hoehe: i32, zeile: i32, hoehe_audio: i32) -> Bereiche {
    bereiche_mixer(breite, hoehe, zeile, hoehe_audio, 0)
}

/// Wie `bereiche`; bei einer Spalte bekommt die Eingabe darunter `mixer` DIP für den
/// Lautstärkemixer (ab 0.4.3, M5-2; 0: kein Mixer, wie bisher).
pub fn bereiche_mixer(
    breite: i32,
    hoehe: i32,
    zeile: i32,
    hoehe_audio: i32,
    mixer: i32,
) -> Bereiche {
    let breite = breite.max(MIN_FENSTER.0);
    let hoehe = hoehe.max(MIN_FENSTER.1);
    let hinweis = Rechteck::neu(RAND, hoehe - RAND - zeile, breite - 2 * RAND, zeile);
    let oben = RAND;
    let nutzhoehe = (hinweis.y - ZEILENABSTAND - oben).max(zeile);
    let innen = breite - 2 * RAND;
    let a = anordnung(breite);
    let (ausgabe, eingabe, kamera) = match a {
        Anordnung::DreiSpalten => {
            let audio = (innen * 3 / 10).clamp(AUDIO_MIN, AUDIO_MAX);
            let kam = innen - 2 * audio - 2 * SPALTENABSTAND;
            let x2 = RAND + audio + SPALTENABSTAND;
            let x3 = x2 + audio + SPALTENABSTAND;
            (
                Rechteck::neu(RAND, oben, audio, nutzhoehe),
                Rechteck::neu(x2, oben, audio, nutzhoehe),
                Rechteck::neu(x3, oben, kam.max(KAMERA_MIN.min(kam)), nutzhoehe),
            )
        }
        Anordnung::ZweiSpalten => {
            let audio = (innen * 45 / 100).clamp(AUDIO_MIN, AUDIO_MAX);
            let kam = innen - audio - SPALTENABSTAND;
            let h1 = hoehe_audio.min(nutzhoehe);
            (
                Rechteck::neu(RAND, oben, audio, h1),
                Rechteck::neu(
                    RAND,
                    oben + h1 + SPALTENABSTAND,
                    audio,
                    (nutzhoehe - h1 - SPALTENABSTAND).max(0),
                ),
                Rechteck::neu(RAND + audio + SPALTENABSTAND, oben, kam, nutzhoehe),
            )
        }
        Anordnung::EineSpalte => {
            let b = innen;
            let y2 = oben + hoehe_audio + SPALTENABSTAND;
            let h2 = if mixer > 0 {
                hoehe_audio + SPALTENABSTAND + mixer
            } else {
                hoehe_audio
            };
            let y3 = y2 + h2 + SPALTENABSTAND;
            (
                Rechteck::neu(RAND, oben, b, hoehe_audio),
                Rechteck::neu(RAND, y2, b, h2),
                Rechteck::neu(RAND, y3, b, (hinweis.y - ZEILENABSTAND - y3).max(0)),
            )
        }
    };
    Bereiche {
        anordnung: a,
        ausgabe,
        eingabe,
        kamera,
        hinweis,
    }
}

/// Felder eines Audio-Bereichs (Ausgabe oder Eingabe). Bei der Eingabe steht in `balance` die
/// Pegelanzeige und in `testton` der Knopf „Mikrofon anhören“ (ab 0.1.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AudioFelder {
    pub titel: Rechteck,
    pub geraet_text: Rechteck,
    pub geraet: Rechteck,
    pub rolle_text: Rechteck,
    pub rolle: Rechteck,
    pub als_standard: Rechteck,
    pub laut_text: Rechteck,
    pub laut: Rechteck,
    pub laut_zahl: Rechteck,
    pub stumm: Rechteck,
    pub balance_text: Rechteck,
    pub balance: Rechteck,
    pub format_text: Rechteck,
    pub format: Rechteck,
    /// Nur Ausgabe (ab 0.1.10): Kästchen Monoaudio und Knopf „In Windows umschalten“
    pub mono: Rechteck,
    pub mono_windows: Rechteck,
    /// Nur Eingabe (ab 0.1.10): „Bei Anrufen“ (Ducking) mit Auswahl
    pub ducking_text: Rechteck,
    pub ducking: Rechteck,
    /// Nur Eingabe (ab 0.1.4): Mikrofonverstärkung; bei der Ausgabe leer
    pub boost_text: Rechteck,
    pub boost: Rechteck,
    pub boost_zahl: Rechteck,
    pub testton: Rechteck,
    pub windows: Rechteck,
    /// Höhe des ganzen Bereichs
    pub hoehe: i32,
}

/// Zeilen der Ausgabe: Titel, Gerät, Rolle, Lautstärke, Balance, Format, Monoaudio (ab 0.1.10),
/// Knöpfe „Testton“ und „In Windows öffnen“.
pub const AUSGABE_ZEILEN: i32 = 8;

/// Zeilen der Eingabe: Titel, Gerät, Rolle, Lautstärke, Pegel, Verstärkung (ab 0.1.4), Format,
/// „Bei Anrufen“ (ab 0.1.10), Knöpfe.
pub const EINGABE_ZEILEN: i32 = 9;

fn zeilen_hoehe(n: i32, zeile: i32) -> i32 {
    n * zeile + (n - 1) * ZEILENABSTAND
}

pub fn ausgabe_hoehe(zeile: i32) -> i32 {
    zeilen_hoehe(AUSGABE_ZEILEN, zeile)
}

/// Höhe, die ein Audio-Bereich höchstens braucht (die Eingabe), für die Anordnung untereinander.
pub fn audio_hoehe(zeile: i32) -> i32 {
    zeilen_hoehe(EINGABE_ZEILEN, zeile)
}

/// Felder eines Audio-Bereichs. `ausgabe`: 8 Zeilen mit „Monoaudio“; sonst Eingabe mit den Zeilen
/// „Verstärkung“ und „Bei Anrufen“ (9 Zeilen). Unten links steht immer ein Knopf (Testton bzw. Mikrofon anhören), rechts
/// daneben „In Windows öffnen“.
pub fn audio(s: Rechteck, m: &Masse, ausgabe: bool) -> AudioFelder {
    let z = m.zeile;
    let schritt = z + ZEILENABSTAND;
    let y = |n: i32| s.y + n * schritt;
    let besch = m.beschriftung.min(s.b * 2 / 5);
    let feld_x = s.x + besch;
    let feld_b = (s.rechts() - feld_x).max(0);
    let beschriftung = |n: i32| Rechteck::neu(s.x, y(n), besch, z);
    // Lautstärke: Regler | Zahl | Stumm
    let stumm = Rechteck::neu(s.rechts() - m.stumm, y(3), m.stumm, z);
    let laut_zahl = Rechteck::neu(stumm.x - 4 - m.zahl, y(3), m.zahl, z);
    let laut = Rechteck::neu(feld_x, y(3), (laut_zahl.x - 4 - feld_x).max(0), z);
    let knopf = m.knopf.min(feld_b);
    // Eingabe: Zeile 5 Verstärkung (Regler so breit wie die Lautstärke, Zahl rechts daneben),
    // danach Format und Knöpfe eine Zeile tiefer
    let (z_format, z_extra, z_knoepfe) = if ausgabe { (5, 6, 7) } else { (6, 7, 8) };
    // Ausgabe: [☐ Monoaudio]  …  [In Windows umschalten]; Eingabe: Bei Anrufen [Auswahl]
    let (mono, mono_windows, ducking_text, ducking) = if ausgabe {
        let kb = m.kaestchen.min(s.b / 2).max(0);
        let wb = m.knopf.min((s.b - kb - 8).max(0));
        (
            Rechteck::neu(s.x, y(z_extra), kb, z),
            Rechteck::neu(s.rechts() - wb, y(z_extra), wb, z),
            Rechteck::default(),
            Rechteck::default(),
        )
    } else {
        (
            Rechteck::default(),
            Rechteck::default(),
            beschriftung(z_extra),
            Rechteck::neu(feld_x, y(z_extra), feld_b, z),
        )
    };
    let (boost_text, boost, boost_zahl) = if ausgabe {
        Default::default()
    } else {
        (
            beschriftung(5),
            Rechteck::neu(feld_x, y(5), laut.b, z),
            Rechteck::neu(
                laut.rechts() + 4,
                y(5),
                (s.rechts() - laut.rechts() - 4).max(0),
                z,
            ),
        )
    };
    // letzte Zeile: [Testton] [In Windows öffnen], zusammen höchstens so breit wie der Bereich
    let tt_b = m.knopf.min((s.b - 8) / 2).max(0);
    let testton = Rechteck::neu(s.x, y(z_knoepfe), tt_b, z);
    let win_x = testton.rechts() + 8;
    let win_b = m.knopf.max(160).min(s.rechts() - win_x).max(0);
    AudioFelder {
        titel: Rechteck::neu(s.x, y(0), s.b, z),
        geraet_text: beschriftung(1),
        geraet: Rechteck::neu(feld_x, y(1), feld_b, z),
        rolle_text: beschriftung(2),
        rolle: Rechteck::neu(feld_x, y(2), (feld_b - knopf - 4).max(0), z),
        als_standard: Rechteck::neu(s.rechts() - knopf, y(2), knopf, z),
        laut_text: beschriftung(3),
        laut,
        laut_zahl,
        stumm,
        balance_text: beschriftung(4),
        balance: Rechteck::neu(feld_x, y(4), (laut_zahl.rechts() - feld_x).max(0), z),
        format_text: beschriftung(z_format),
        format: Rechteck::neu(feld_x, y(z_format), feld_b, z),
        mono,
        mono_windows,
        ducking_text,
        ducking,
        boost_text,
        boost,
        boost_zahl,
        testton,
        windows: Rechteck::neu(win_x, y(z_knoepfe), win_b, z),
        hoehe: if ausgabe {
            ausgabe_hoehe(z)
        } else {
            audio_hoehe(z)
        },
    }
}

/// Fußzeile (ab 0.1.11, Sprach-Knopf ab 0.4.6): Hinweistext links, rechts die Knöpfe
/// Sprache, „Zurücksetzen…“ und „Über somika“ (zusammen höchstens gut die Hälfte der Zeile).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fuss {
    pub hinweis: Rechteck,
    pub sprache: Rechteck,
    pub zuruecksetzen: Rechteck,
    pub info: Rechteck,
}

pub fn fuss(zeile: Rechteck, knopf: i32) -> Fuss {
    // Drei Knöpfe rechts: Sprache (etwa 60 % eines normalen Knopfs), Zurücksetzen, Info.
    // Auf schmalen Fenstern schrumpfen sie proportional, sodass für die Hinweiszeile Platz bleibt.
    let sb_wunsch = (knopf * 3 / 5).max(56).min(knopf);
    let max_rechts = (zeile.b * 3 / 5 - 16).max(0);
    let summe = 2 * knopf + sb_wunsch;
    let (kb, sb) = if summe > max_rechts && summe > 0 {
        let kb = (knopf * max_rechts / summe).max(0);
        let sb = (max_rechts - 2 * kb).max(0);
        (kb, sb)
    } else {
        (knopf.max(0), sb_wunsch.max(0))
    };
    let info = Rechteck::neu(zeile.rechts() - kb, zeile.y, kb, zeile.h);
    let zuruecksetzen = Rechteck::neu(info.x - 8 - kb, zeile.y, kb, zeile.h);
    let sprache = Rechteck::neu(zuruecksetzen.x - 8 - sb, zeile.y, sb, zeile.h);
    Fuss {
        hinweis: Rechteck::neu(zeile.x, zeile.y, (sprache.x - 8 - zeile.x).max(0), zeile.h),
        sprache,
        zuruecksetzen,
        info,
    }
}

/// Platz für den Lautstärkemixer (ab 0.1.9): bei drei Spalten unter der Ausgabe, bei zwei
/// Spalten und (ab 0.4.3) bei einer Spalte unter der Eingabe. Passen nicht einmal Titel und eine
/// Zeile: None.
pub fn mixer_platz(b: &Bereiche, zeile: i32) -> Option<Rechteck> {
    let (s, belegt) = match b.anordnung {
        Anordnung::DreiSpalten => (b.ausgabe, ausgabe_hoehe(zeile)),
        Anordnung::ZweiSpalten | Anordnung::EineSpalte => (b.eingabe, audio_hoehe(zeile)),
    };
    let y = s.y + belegt + SPALTENABSTAND;
    let h = s.unten() - y;
    (h >= zeilen_hoehe(2, zeile)).then(|| Rechteck::neu(s.x, y, s.b, h))
}

/// Höhe des Mixers mit Titel und `apps` Zeilen (ohne App: Titel und „Keine App …“).
pub fn mixer_hoehe(zeile: i32, apps: usize) -> i32 {
    zeilen_hoehe(1 + apps.max(1) as i32, zeile)
}

/// Höhe (DIP), die das Fenster bei dieser Breite braucht, damit alles ganz zu sehen ist: beide
/// Audio-Bereiche, der Mixer mit allen `apps`, die Kamera mit allen Reglern aus `rm` und einer
/// Vorschau von mindestens `MIN_BILD`, die Fußzeile (ab 0.4.3, M5-2). Ist das Fenster niedriger,
/// blättert somika (Bildlauf).
pub fn bedarf(breite: i32, zeile: i32, rm: &ReglerMasse, apps: usize) -> i32 {
    let schritt = zeile + ZEILENABSTAND;
    let audio = audio_hoehe(zeile);
    let regler = rm.anzahl as i32 + i32::from(rm.knopf) + rm.weitere as i32;
    let kamera = (ZEILEN_FEST + regler) * schritt + MIN_BILD;
    let mixer = mixer_hoehe(zeile, apps);
    let inhalt = match anordnung(breite.max(MIN_FENSTER.0)) {
        Anordnung::DreiSpalten => (ausgabe_hoehe(zeile) + SPALTENABSTAND + mixer)
            .max(audio)
            .max(kamera),
        Anordnung::ZweiSpalten => (2 * audio + 2 * SPALTENABSTAND + mixer).max(kamera),
        Anordnung::EineSpalte => 2 * audio + 3 * SPALTENABSTAND + mixer + kamera,
    };
    (RAND + inhalt + ZEILENABSTAND + zeile + RAND).max(MIN_FENSTER.1)
}

/// Neue Stellung des Bildlaufs (Pixel), damit ein Steuerelement von `oben` bis `unten` (Pixel im
/// Fenster, schon verschoben) ganz zu sehen ist; `hoehe`: sichtbare Höhe, `stellung`: jetzt,
/// `hoechstens`: größte Stellung.
pub fn bildlauf_zeigen(oben: i32, unten: i32, hoehe: i32, stellung: i32, hoechstens: i32) -> i32 {
    let neu = if oben < 0 {
        stellung + oben
    } else if unten > hoehe {
        stellung + (unten - hoehe).min(oben)
    } else {
        stellung
    };
    neu.clamp(0, hoechstens.max(0))
}

/// Eine Zeile im Mixer: App-Name | Regler | Zahl | Stumm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MixerZeile {
    pub name: Rechteck,
    pub regler: Rechteck,
    pub zahl: Rechteck,
    pub stumm: Rechteck,
}

/// Felder des Mixers für `anzahl` Apps.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MixerFelder {
    pub titel: Rechteck,
    /// So viele Zeilen, wie hineinpassen (höchstens `anzahl`)
    pub zeilen: Vec<MixerZeile>,
    /// Zeile unter den Apps: „Keine App …“ oder „+ N weitere …“ (leer, wenn alles passt)
    pub rest: Rechteck,
}

pub fn mixer(s: Rechteck, m: &Masse, anzahl: usize) -> MixerFelder {
    let z = m.zeile;
    let schritt = z + ZEILENABSTAND;
    let y = |n: i32| s.y + n * schritt;
    // Zeilen unter dem Titel
    let platz = ((s.h + ZEILENABSTAND) / schritt - 1).max(0) as usize;
    let sichtbar = if anzahl <= platz {
        anzahl
    } else {
        platz.saturating_sub(1)
    };
    // App-Namen sind länger als Beschriftungen: ein Drittel der Breite, höchstens 40 %
    let name_b = m.beschriftung.max(s.b / 3).min(s.b * 2 / 5);
    let zeilen = (0..sichtbar as i32)
        .map(|i| {
            let yy = y(i + 1);
            let stumm = Rechteck::neu(s.rechts() - m.stumm, yy, m.stumm, z);
            let zahl = Rechteck::neu(stumm.x - 4 - m.zahl, yy, m.zahl, z);
            let x = s.x + name_b;
            MixerZeile {
                name: Rechteck::neu(s.x, yy, (name_b - 4).max(0), z),
                regler: Rechteck::neu(x, yy, (zahl.x - 4 - x).max(0), z),
                zahl,
                stumm,
            }
        })
        .collect();
    let rest = if sichtbar < anzahl || anzahl == 0 {
        Rechteck::neu(s.x, y(sichtbar as i32 + 1), s.b, z)
    } else {
        Rechteck::default()
    };
    MixerFelder {
        titel: Rechteck::neu(s.x, y(0), s.b, z),
        zeilen,
        rest,
    }
}

/// Felder des Kamera-Bereichs (ab 0.2.1): Titel, Gerät, Vorschau, Statuszeile, ab 0.2.3 die
/// Regler (je Zeile Name | Schieberegler | Wert | Auto, wie beim Mixer) und unten die Knöpfe
/// „Vorschau anhalten“ und „In Windows öffnen“.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KameraFelder {
    /// Hauptregler, dann die gezeigten weiteren Regler
    pub regler: Vec<MixerZeile>,
    /// Knopf „Weitere Regler“ (Breite 0: kein Knopf)
    pub weitere_knopf: Rechteck,
    /// So viele weitere Regler passen hinein (höchstens `ReglerMasse::weitere`)
    pub weitere_gezeigt: usize,
    pub titel: Rechteck,
    pub geraet_text: Rechteck,
    pub geraet: Rechteck,
    pub bild: Rechteck,
    pub status: Rechteck,
    pub anhalten: Rechteck,
    pub windows: Rechteck,
    /// Knopf „Für alle Apps speichern“ (ab 0.3.1, M4-1)
    pub standard: Rechteck,
    /// Knopf „↺“: gespeicherte Standardwerte entfernen
    pub entfernen: Rechteck,
    /// Knopf „⤢ Groß“: großes Kamerafenster (ab 0.4.2)
    pub gross: Rechteck,
}

/// Kamera-Bereich: die Vorschau ist so breit wie der Bereich, ihre Höhe folgt dem Seitenverhältnis
/// des Bildes (`seiten`, vorher 16:9), höchstens 55 % der Fensterhöhe `fenster` und höchstens der
/// Platz, der unter Titel und Gerät bleibt, wenn Status und Knöpfe darunter passen.
/// So hoch bleibt die Vorschau mindestens, wenn die weiteren Regler aufgeklappt sind (DIP).
pub const MIN_BILD: i32 = 90;
/// Zeilen im Kamera-Bereich außer Vorschau und Reglern: Titel, Gerät, Status, zwei Knopfzeilen.
const ZEILEN_FEST: i32 = 5;

/// Maße der Regler-Zeilen im Kamera-Bereich: Anzahl, breiteste Beschriftung, breitester Wert
/// („7500 K“, „1/2048 s“), Breite des Kästchens „Auto“.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReglerMasse {
    /// Hauptregler (immer sichtbar)
    pub anzahl: usize,
    /// Weitere Regler, die gezeigt werden sollen (aufgeklappt; ab 0.2.4)
    pub weitere: usize,
    /// Zeile mit dem Knopf „Weitere Regler“ (die Kamera hat weitere)
    pub knopf: bool,
    pub beschriftung: i32,
    pub zahl: i32,
    pub auto: i32,
}

pub fn kamera(
    s: Rechteck,
    m: &Masse,
    seiten: (u32, u32),
    fenster: i32,
    rm: &ReglerMasse,
) -> KameraFelder {
    let z = m.zeile;
    let schritt = z + ZEILENABSTAND;
    let besch = m.beschriftung.max(rm.beschriftung).min(s.b * 2 / 5);
    let feld_x = s.x + besch;
    let bild_y = s.y + 2 * schritt;
    // Aufgeklappt: weitere Regler nur, solange die Vorschau mindestens `MIN_BILD` hoch bleibt
    let mut k = i32::from(rm.knopf);
    let mut w = rm.weitere as i32;
    while w > 0 && s.h - (ZEILEN_FEST + rm.anzahl as i32 + k + w) * schritt < MIN_BILD {
        w -= 1;
    }
    // Reicht der Platz nicht einmal ohne Vorschau (große Schrift, niedriges Fenster), fallen
    // erst der Knopf, dann die letzten Hauptregler weg, statt unten hinauszuragen (ab 0.2.6)
    let mut haupt = rm.anzahl as i32;
    if s.h < (ZEILEN_FEST + haupt + k + w) * schritt {
        k = 0;
    }
    while haupt > 0 && s.h < (ZEILEN_FEST + haupt + w) * schritt {
        haupt -= 1;
    }
    let n = haupt + w;
    let platz = (s.h - (ZEILEN_FEST + n + k) * schritt).max(0);
    let bild_h = crate::vorschau::hoehe(s.b, seiten, fenster, platz);
    let bild = Rechteck::neu(s.x, bild_y, s.b, bild_h);
    let status_y = bild.unten() + ZEILENABSTAND;
    let regler = (0..n)
        .map(|i| {
            // nach den Hauptreglern kommt die Zeile mit dem Knopf
            let zeile = if i < haupt { i } else { i + k };
            let yy = status_y + (zeile + 1) * schritt;
            let auto = Rechteck::neu(s.rechts() - rm.auto, yy, rm.auto, z);
            let zahl = Rechteck::neu(auto.x - 4 - rm.zahl, yy, rm.zahl, z);
            MixerZeile {
                name: Rechteck::neu(s.x, yy, (besch - 4).max(0), z),
                regler: Rechteck::neu(feld_x, yy, (zahl.x - 4 - feld_x).max(0), z),
                zahl,
                stumm: auto,
            }
        })
        .collect();
    let weitere_knopf = if k > 0 {
        Rechteck::neu(
            s.x,
            status_y + (haupt + 1) * schritt,
            m.knopf.max(160).min(s.b),
            z,
        )
    } else {
        Rechteck::default()
    };
    let knopf_y = status_y + (n + k + 1) * schritt;
    let an_b = m.knopf.min((s.b - 8) / 2).max(0);
    let anhalten = Rechteck::neu(s.x, knopf_y, an_b, z);
    let win_x = anhalten.rechts() + 8;
    let win_b = m.knopf.max(160).min(s.rechts() - win_x).max(0);
    // zweite Knopfzeile: „Für alle Apps speichern“ und „↺“
    let zweite_y = knopf_y + schritt;
    // „↺“ mit Schild-Symbol (UAC), dann „⤢ Groß“ (ab 0.4.2) rechts daneben
    let ent_b = 52.min(s.b);
    let gross_b = 84.min(s.b);
    let std_b = m.knopf.max(190).min(s.b - ent_b - gross_b - 16).max(0);
    let standard = Rechteck::neu(s.x, zweite_y, std_b, z);
    let entfernen = Rechteck::neu(standard.rechts() + 8, zweite_y, ent_b, z);
    let gross = Rechteck::neu(entfernen.rechts() + 8, zweite_y, gross_b, z);
    KameraFelder {
        standard,
        entfernen,
        gross,
        regler,
        weitere_knopf,
        weitere_gezeigt: w as usize,
        titel: Rechteck::neu(s.x, s.y, s.b, z),
        geraet_text: Rechteck::neu(s.x, s.y + schritt, besch, z),
        geraet: Rechteck::neu(feld_x, s.y + schritt, (s.rechts() - feld_x).max(0), z),
        bild,
        status: Rechteck::neu(s.x, status_y, s.b, z),
        anhalten,
        windows: Rechteck::neu(win_x, knopf_y, win_b, z),
    }
}

/// DIP in Pixel bei `dpi` (gerundet wie `MulDiv`).
pub fn px(dip: i32, dpi: u32) -> i32 {
    let dpi = dpi as i64;
    ((dip as i64 * dpi + 48) / 96) as i32
}

/// Pixel in DIP bei `dpi`.
pub fn dip(px: i32, dpi: u32) -> i32 {
    let dpi = (dpi as i64).max(1);
    ((px as i64 * 96 + dpi / 2) / dpi) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    const M: Masse = Masse {
        zeile: 28,
        beschriftung: 80,
        zahl: 28,
        stumm: 64,
        knopf: 110,
        kaestchen: 96,
    };

    fn innerhalb(r: &Rechteck, s: &Rechteck) -> bool {
        r.x >= s.x && r.rechts() <= s.rechts() && r.b >= 0 && r.h >= 0
    }

    #[test]
    fn anordnungen() {
        assert_eq!(anordnung(1180), Anordnung::DreiSpalten);
        assert_eq!(anordnung(960), Anordnung::DreiSpalten);
        assert_eq!(anordnung(959), Anordnung::ZweiSpalten);
        assert_eq!(anordnung(640), Anordnung::ZweiSpalten);
        assert_eq!(anordnung(639), Anordnung::EineSpalte);
    }

    #[test]
    fn zeile() {
        assert_eq!(zeilenhoehe(15), 28);
        assert_eq!(zeilenhoehe(24), 34);
    }

    #[test]
    fn bereiche_ueberlappen_nicht() {
        for breite in [480, 600, 640, 800, 959, 960, 1180, 1600, 2560] {
            let b = bereiche(breite, 720, 28, audio_hoehe(28));
            assert!(b.ausgabe.b >= AUDIO_MIN.min(breite - 2 * RAND), "{breite}");
            assert!(b.ausgabe.rechts() <= breite - RAND, "{breite}");
            assert!(b.kamera.rechts() <= breite - RAND, "{breite}");
            assert!(b.hinweis.unten() <= 720 - RAND + 1);
            match b.anordnung {
                Anordnung::DreiSpalten => {
                    assert!(b.ausgabe.rechts() < b.eingabe.x);
                    assert!(b.eingabe.rechts() < b.kamera.x);
                    assert!(b.kamera.b >= KAMERA_MIN, "{breite}: {}", b.kamera.b);
                    assert!(b.ausgabe.b <= AUDIO_MAX);
                }
                Anordnung::ZweiSpalten => {
                    assert!(b.ausgabe.unten() < b.eingabe.y);
                    assert!(b.ausgabe.rechts() < b.kamera.x);
                }
                Anordnung::EineSpalte => {
                    assert!(b.ausgabe.unten() < b.eingabe.y);
                    assert!(b.eingabe.unten() < b.kamera.y);
                }
            }
        }
    }

    #[test]
    fn mindestgroesse() {
        let b = bereiche(100, 100, 28, ausgabe_hoehe(28));
        assert_eq!(b.hinweis.b, MIN_FENSTER.0 - 2 * RAND);
    }

    #[test]
    fn ausgabe_felder() {
        for breite in [280, 320, 420] {
            let s = Rechteck::neu(12, 12, breite, 400);
            let f = audio(s, &M, true);
            for r in [
                f.titel,
                f.geraet_text,
                f.geraet,
                f.rolle_text,
                f.rolle,
                f.als_standard,
                f.laut_text,
                f.laut,
                f.laut_zahl,
                f.stumm,
                f.balance_text,
                f.balance,
                f.format_text,
                f.format,
                f.testton,
                f.windows,
            ] {
                assert!(innerhalb(&r, &s), "{breite}: {r:?}");
            }
            // Regler, Zahl und Stumm überlappen nicht
            assert!(f.laut.rechts() <= f.laut_zahl.x);
            assert!(f.laut_zahl.rechts() <= f.stumm.x);
            assert!(f.laut.b >= 100, "{breite}: Regler zu schmal");
            assert!(f.rolle.rechts() <= f.als_standard.x);
            // Balance genauso breit wie Lautstärke + Zahl
            assert_eq!(f.balance.rechts(), f.laut_zahl.rechts());
            assert_eq!(f.windows.unten(), s.y + f.hoehe);
            assert!(f.testton.rechts() < f.windows.x && f.testton.b >= 100);
            // Monoaudio zwischen Format und Knöpfen, Knopf rechts daneben
            assert!(f.format.unten() < f.mono.y && f.mono.unten() < f.windows.y);
            assert_eq!(f.mono.y, f.mono_windows.y);
            assert!(f.mono.rechts() < f.mono_windows.x && innerhalb(&f.mono_windows, &s));
            assert_eq!(f.mono_windows.rechts(), s.rechts());
            assert_eq!(f.ducking.b, 0);
            assert_eq!(f.hoehe, ausgabe_hoehe(28));
        }
    }

    #[test]
    fn eingabe() {
        for breite in [280, 320, 420] {
            let s = Rechteck::neu(400, 12, breite, 400);
            let f = audio(s, &M, false);
            // unten: [Mikrofon anhören] [In Windows öffnen]
            assert_eq!(f.testton.x, s.x);
            assert!(f.testton.b >= 100 && f.testton.rechts() < f.windows.x);
            assert!(innerhalb(&f.windows, &s) && f.windows.b >= 110);
            // oben wie bei der Ausgabe
            let a = audio(s, &M, true);
            assert_eq!((f.geraet, f.laut, f.balance), (a.geraet, a.laut, a.balance));
            // Verstärkung: Regler unter der Lautstärke, Zahl rechts daneben, Format darunter
            assert_eq!((f.boost.x, f.boost.b), (f.laut.x, f.laut.b));
            assert!(f.boost_zahl.x > f.boost.rechts() && innerhalb(&f.boost_zahl, &s));
            assert!(f.boost_zahl.b >= M.zahl + M.stumm);
            assert!(f.boost.unten() < f.format.y && f.format.unten() < f.windows.y);
            // „Bei Anrufen“ zwischen Format und Knöpfen, Auswahl so breit wie das Gerät
            assert!(f.format.unten() < f.ducking.y && f.ducking.unten() < f.windows.y);
            assert_eq!((f.ducking.x, f.ducking.b), (f.geraet.x, f.geraet.b));
            assert_eq!(f.ducking_text.y, f.ducking.y);
            assert_eq!(f.mono.b, 0);
            assert_eq!(f.windows.unten(), s.y + f.hoehe);
            assert_eq!(f.hoehe, audio_hoehe(28));
            assert_eq!(a.boost.b, 0);
        }
    }

    #[test]
    fn beschriftung_hoechstens_40_prozent() {
        let m = Masse {
            beschriftung: 300,
            ..M
        };
        let f = audio(Rechteck::neu(0, 0, 300, 400), &m, true);
        assert_eq!(f.geraet.x, 120);
    }

    #[test]
    fn mixer_platz_je_anordnung() {
        let z = 28;
        let drei = bereiche(1180, 720, z, audio_hoehe(z));
        let p = mixer_platz(&drei, z).expect("drei Spalten");
        assert_eq!(p.x, drei.ausgabe.x);
        assert!(p.y > drei.ausgabe.y + ausgabe_hoehe(z));
        assert_eq!(p.unten(), drei.ausgabe.unten());
        let zwei = bereiche(800, 900, z, audio_hoehe(z));
        let p = mixer_platz(&zwei, z).expect("zwei Spalten");
        assert!(p.y > zwei.eingabe.y + audio_hoehe(z));
        assert_eq!(p.unten(), zwei.eingabe.unten());
        assert_eq!(
            mixer_platz(&bereiche(600, 2000, z, audio_hoehe(z)), z),
            None
        );
        // zu niedrig: kein Mixer
        assert_eq!(mixer_platz(&bereiche(800, 400, z, audio_hoehe(z)), z), None);
    }

    #[test]
    fn mixer_zeilen() {
        let s = Rechteck::neu(12, 300, 320, 5 * 28 + 4 * ZEILENABSTAND);
        // passt: Titel + 4 Zeilen
        let f = mixer(s, &M, 4);
        assert_eq!(f.zeilen.len(), 4);
        assert_eq!(f.rest, Rechteck::default());
        for r in &f.zeilen {
            for x in [r.name, r.regler, r.zahl, r.stumm] {
                assert!(innerhalb(&x, &s) && x.unten() <= s.unten(), "{x:?}");
            }
            assert!(r.name.rechts() < r.regler.x && r.regler.rechts() <= r.zahl.x);
            assert!(r.zahl.rechts() <= r.stumm.x && r.regler.b >= 80);
        }
        // zu viele: 3 Zeilen und „+ 2 weitere“
        let f = mixer(s, &M, 5);
        assert_eq!(f.zeilen.len(), 3);
        assert_eq!(f.rest.unten(), s.unten());
        // keine App: Hinweis in der ersten Zeile
        let f = mixer(s, &M, 0);
        assert!(f.zeilen.is_empty());
        assert_eq!(f.rest.y, f.titel.y + 28 + ZEILENABSTAND);
        // nur Platz für den Titel
        assert!(mixer(Rechteck::neu(0, 0, 300, 28), &M, 3).zeilen.is_empty());
    }

    #[test]
    fn fusszeile() {
        let z = Rechteck::neu(12, 680, 1156, 28);
        let f = fuss(z, 110);
        assert_eq!(f.info.rechts(), z.rechts());
        assert!(f.zuruecksetzen.rechts() < f.info.x);
        assert!(f.sprache.rechts() < f.zuruecksetzen.x);
        assert!(f.hinweis.rechts() < f.sprache.x);
        assert_eq!((f.info.b, f.zuruecksetzen.b), (110, 110));
        assert!(f.sprache.b >= 56 && f.sprache.b <= 110);
        assert_eq!(f.hinweis.x, z.x);
        // schmal: Knöpfe schrumpfen, Hinweis behält mindestens 35 % der Zeile
        let f = fuss(Rechteck::neu(12, 0, 300, 28), 200);
        assert!(f.info.b + f.zuruecksetzen.b + f.sprache.b + 16 <= 180);
        assert!(f.hinweis.b >= 110);
    }

    #[test]
    fn kamera_felder() {
        for breite in [320, 480, 640] {
            let s = Rechteck::neu(800, 12, breite, 680);
            let f = kamera(s, &M, (16, 9), 720, &ReglerMasse::default());
            for r in [
                f.titel,
                f.geraet_text,
                f.geraet,
                f.bild,
                f.status,
                f.anhalten,
                f.windows,
            ] {
                assert!(
                    innerhalb(&r, &s) && r.unten() <= s.unten(),
                    "{breite}: {r:?}"
                );
            }
            assert!(f.titel.unten() < f.geraet.y && f.geraet.unten() < f.bild.y);
            assert!(f.bild.unten() < f.status.y && f.status.unten() < f.anhalten.y);
            assert_eq!(f.anhalten.y, f.windows.y);
            assert!(f.anhalten.rechts() < f.windows.x);
            // 16:9, aber höchstens 55 % von 720
            assert_eq!(f.bild.h, (breite * 9 / 16).min(396), "{breite}");
        }
    }

    #[test]
    fn kamera_bild_passt_in_den_bereich() {
        // niedriger Bereich: Vorschau wird kleiner, Knöpfe bleiben innen
        let s = Rechteck::neu(0, 0, 640, 300);
        let f = kamera(s, &M, (4, 3), 2000, &ReglerMasse::default());
        assert_eq!(f.bild.h, 300 - ZEILEN_FEST * (28 + ZEILENABSTAND));
        assert_eq!(f.standard.unten(), s.unten());
        assert!(f.windows.unten() < f.standard.y && f.standard.rechts() < f.entfernen.x);
        // 4:3 bei genug Platz
        let f = kamera(
            Rechteck::neu(0, 0, 400, 2000),
            &M,
            (4, 3),
            2000,
            &ReglerMasse::default(),
        );
        assert_eq!(f.bild.h, 300);
        // kein Platz: Vorschau 0 hoch, nichts negativ
        let f = kamera(
            Rechteck::neu(0, 0, 320, 0),
            &M,
            (16, 9),
            720,
            &ReglerMasse::default(),
        );
        assert_eq!(f.bild.h, 0);
        assert!(f.anhalten.b >= 0 && f.windows.b >= 0);
    }

    #[test]
    fn kamera_regler_zeilen() {
        let rm = ReglerMasse {
            anzahl: 5,
            weitere: 0,
            knopf: false,
            beschriftung: 96,
            zahl: 64,
            auto: 56,
        };
        let s = Rechteck::neu(800, 12, 400, 680);
        let f = kamera(s, &M, (16, 9), 720, &rm);
        assert_eq!(f.regler.len(), 5);
        // zwischen Statuszeile und Knöpfen, untereinander ohne Überlappung
        assert!(f.status.unten() < f.regler[0].name.y);
        assert!(f.regler[4].name.unten() < f.anhalten.y);
        for (i, z) in f.regler.iter().enumerate() {
            for r in [z.name, z.regler, z.zahl, z.stumm] {
                assert!(innerhalb(&r, &s), "{i}: {r:?}");
            }
            assert!(z.name.rechts() < z.regler.x && z.regler.rechts() < z.zahl.x);
            assert!(z.zahl.rechts() < z.stumm.x && z.regler.b >= 100);
            assert_eq!(z.regler.x, s.x + 96);
            if i > 0 {
                assert!(f.regler[i - 1].name.unten() < z.name.y);
            }
        }
        // Vorschau macht den Reglern Platz
        let s = Rechteck::neu(0, 0, 640, 400);
        let ohne = kamera(s, &M, (16, 9), 2000, &ReglerMasse::default());
        let mit = kamera(s, &M, (16, 9), 2000, &rm);
        assert_eq!(ohne.bild.h - mit.bild.h, 5 * (28 + ZEILENABSTAND));
        assert_eq!(mit.entfernen.unten(), s.unten());
    }

    #[test]
    fn kamera_weitere_regler() {
        let rm = ReglerMasse {
            anzahl: 5,
            weitere: 13,
            knopf: true,
            beschriftung: 96,
            zahl: 64,
            auto: 56,
        };
        let schritt = 28 + ZEILENABSTAND;
        // genug Platz: alle 13, Knopf zwischen Haupt- und weiteren Reglern
        let s = Rechteck::neu(0, 0, 400, 1400);
        let f = kamera(s, &M, (16, 9), 2000, &rm);
        assert_eq!((f.regler.len(), f.weitere_gezeigt), (18, 13));
        assert!(f.regler[4].name.unten() < f.weitere_knopf.y);
        assert!(f.weitere_knopf.unten() < f.regler[5].name.y);
        assert!(f.regler[17].name.unten() < f.anhalten.y);
        assert!(f.windows.unten() <= s.unten() && f.standard.unten() <= s.unten());
        // wenig Platz: Vorschau bleibt mindestens MIN_BILD hoch, weniger weitere Regler
        let s = Rechteck::neu(0, 0, 400, 680);
        let f = kamera(s, &M, (16, 9), 720, &rm);
        assert!(f.weitere_gezeigt < 13 && f.bild.h >= MIN_BILD, "{f:?}");
        assert_eq!(f.regler.len(), 5 + f.weitere_gezeigt);
        assert!(f.windows.unten() <= s.unten() && f.standard.unten() <= s.unten());
        // eine Zeile mehr hätte die Vorschau unter MIN_BILD gedrückt
        let n = ZEILEN_FEST + 5 + 1 + f.weitere_gezeigt as i32 + 1;
        assert!(s.h - n * schritt < MIN_BILD);
        // zugeklappt: nur der Knopf
        let f = kamera(s, &M, (16, 9), 720, &ReglerMasse { weitere: 0, ..rm });
        assert_eq!((f.regler.len(), f.weitere_gezeigt), (5, 0));
        assert!(f.weitere_knopf.b > 0 && f.weitere_knopf.unten() < f.anhalten.y);
    }

    #[test]
    fn kamera_ueberlappt_nie() {
        fn schneidet(a: &Rechteck, b: &Rechteck) -> bool {
            a.b > 0
                && a.h > 0
                && b.b > 0
                && b.h > 0
                && a.x < b.rechts()
                && b.x < a.rechts()
                && a.y < b.unten()
                && b.y < a.unten()
        }
        // Zeilenhöhe 28 (Standard) und 40 (große Schrift)
        for m in [M, Masse { zeile: 40, ..M }] {
            for breite in [480, 640, 800, 959, 960, 1180, 1600] {
                for hoehe in (400..=1400).step_by(7) {
                    for (weitere, knopf) in [(0, false), (0, true), (13, true)] {
                        let rm = ReglerMasse {
                            anzahl: 5,
                            weitere,
                            knopf,
                            beschriftung: 96,
                            zahl: 64,
                            auto: 56,
                        };
                        let ber = bereiche(breite, hoehe, m.zeile, audio_hoehe(m.zeile));
                        if ber.anordnung == Anordnung::EineSpalte {
                            continue;
                        }
                        let f = kamera(ber.kamera, &m, (16, 9), hoehe, &rm);
                        let fuss = fuss(ber.hinweis, m.knopf);
                        let mut alle = vec![
                            f.titel,
                            f.geraet,
                            f.bild,
                            f.status,
                            f.weitere_knopf,
                            f.anhalten,
                            f.windows,
                            f.standard,
                            f.entfernen,
                            f.gross,
                        ];
                        for z in &f.regler {
                            alle.extend([z.name, z.regler, z.zahl, z.stumm]);
                        }
                        let ort =
                            format!("{breite} × {hoehe}, Zeile {}, {weitere}/{knopf}", m.zeile);
                        // Regler-Zeilen sind ein Anfang der Liste: erst Haupt-, dann weitere Regler
                        assert!(f.regler.len() <= 5 || f.regler.len() == 5 + f.weitere_gezeigt);
                        for (i, a) in alle.iter().enumerate() {
                            assert!(a.unten() <= ber.kamera.unten(), "{ort}: {a:?} unten raus");
                            for b in [fuss.sprache, fuss.zuruecksetzen, fuss.info, fuss.hinweis] {
                                assert!(!schneidet(a, &b), "{ort}: {a:?} auf Fußzeile {b:?}");
                            }
                            for b in &alle[i + 1..] {
                                assert!(!schneidet(a, b), "{ort}: {a:?} auf {b:?}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn bedarf_passt_alles() {
        fn schneidet(a: &Rechteck, b: &Rechteck) -> bool {
            a.b > 0
                && a.h > 0
                && b.b > 0
                && b.h > 0
                && a.x < b.rechts()
                && b.x < a.rechts()
                && a.y < b.unten()
                && b.y < a.unten()
        }
        for m in [M, Masse { zeile: 40, ..M }] {
            for breite in [480, 560, 639, 640, 800, 959, 960, 1180, 1600] {
                for (weitere, knopf, apps) in [(0, false, 0), (0, true, 3), (13, true, 12)] {
                    let rm = ReglerMasse {
                        anzahl: 5,
                        weitere,
                        knopf,
                        beschriftung: 96,
                        zahl: 64,
                        auto: 56,
                    };
                    let hoehe = bedarf(breite, m.zeile, &rm, apps);
                    let ort = format!("{breite} × {hoehe}, Zeile {}, {weitere}/{apps}", m.zeile);
                    let ber = bereiche_mixer(
                        breite,
                        hoehe,
                        m.zeile,
                        audio_hoehe(m.zeile),
                        mixer_hoehe(m.zeile, apps),
                    );
                    // Kamera: alle Regler und die weiteren, Vorschau mindestens MIN_BILD
                    let f = kamera(ber.kamera, &m, (16, 9), hoehe, &rm);
                    assert_eq!(f.regler.len(), 5 + weitere, "{ort}");
                    assert!(
                        f.bild.h >= MIN_BILD.min(hoehe * 55 / 100),
                        "{ort}: {:?}",
                        f.bild
                    );
                    assert!(f.gross.unten() <= ber.kamera.unten(), "{ort}");
                    // Mixer: alle Apps
                    let p = mixer_platz(&ber, m.zeile).expect("Mixer hat Platz");
                    let mx = mixer(p, &m, apps);
                    assert_eq!(mx.zeilen.len(), apps, "{ort}");
                    // nichts überdeckt sich, nichts ragt unten hinaus
                    let fa = audio(ber.ausgabe, &m, true);
                    let fe = audio(ber.eingabe, &m, false);
                    let mut alle = vec![f.bild, f.status, f.anhalten, f.standard, f.gross];
                    alle.extend(f.regler.iter().flat_map(|z| [z.name, z.regler, z.stumm]));
                    alle.extend(mx.zeilen.iter().flat_map(|z| [z.name, z.regler, z.stumm]));
                    alle.extend([mx.titel, mx.rest, fa.testton, fa.windows, fe.testton]);
                    for (i, a) in alle.iter().enumerate() {
                        assert!(a.unten() <= ber.hinweis.y, "{ort}: {a:?} auf der Fußzeile");
                        for b in &alle[i + 1..] {
                            assert!(!schneidet(a, b), "{ort}: {a:?} auf {b:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn bildlauf_zum_feld() {
        // sichtbar: bleibt
        assert_eq!(bildlauf_zeigen(100, 130, 400, 50, 500), 50);
        // unten verdeckt: gerade so weit, dass das Feld unten am Rand steht
        assert_eq!(bildlauf_zeigen(390, 420, 400, 50, 500), 70);
        // oben verdeckt: Feld an den oberen Rand
        assert_eq!(bildlauf_zeigen(-30, 0, 400, 50, 500), 20);
        // nie über die Grenzen
        assert_eq!(bildlauf_zeigen(-300, -270, 400, 50, 500), 0);
        assert_eq!(bildlauf_zeigen(900, 930, 400, 450, 500), 500);
    }

    #[test]
    fn umrechnung() {
        assert_eq!(px(100, 96), 100);
        assert_eq!(px(100, 144), 150);
        assert_eq!(px(28, 120), 35);
        assert_eq!(dip(150, 144), 100);
        assert_eq!(dip(px(333, 168), 168), 333);
    }
}
