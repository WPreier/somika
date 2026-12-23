> **Deutsch** | [English](en/01-einstufung-und-konformitaetsbewertung.md)

# 01 Einstufung und Konformitätsbewertung

## Produkt

| Angabe | Inhalt |
|---|---|
| Name | somika |
| Art | Software (eigenständiges Anwendungsprogramm für Windows), Produkt mit digitalen Elementen nach Art. 3 Nr. 1 |
| Zweck | Anzeige und Einstellung von Audio-Ausgabe, Audio-Eingabe und Kamera des eigenen Windows-PCs auf einer Seite |
| Bereitstellung | Download (GitHub-Releases), portable exe, kein Fernzugriff, keine Datenverarbeitung außerhalb des Geräts |
| Rolle PPC | **Hersteller** im Sinne von Art. 3 Nr. 13 (entwickelt und veröffentlicht unter eigenem Namen); mangels Geschäftstätigkeit ohne CRA-Pflichten, freiwillige Anwendung |
| Fernverarbeitung | keine (Art. 3 Nr. 2 nicht einschlägig) |

## Anwendbarkeit

Der CRA gilt für Produkte, die im Rahmen einer **Geschäftstätigkeit** auf dem Markt bereitgestellt werden (Art. 2, Art. 3 Nr. 22, Erwägungsgründe 15–19). Freie und quelloffene Software, die **ohne Monetarisierung** entwickelt und bereitgestellt wird, fällt nicht darunter.

**Entscheidung des Herstellers (16.12.2026, Antwort auf F-01):** somika wird Open Source, weder verkauft noch geschäftlich bereitgestellt. **Ergebnis: Der CRA ist für somika nicht verpflichtend.** Die Unterlagen in diesem Ordner werden trotzdem vollständig geführt und die Anforderungen freiwillig eingehalten (Sicherheit nach Anhang I, Schwachstellenbehandlung, SBOM, Support-Zeitraum). Nicht gemacht werden: CE-Kennzeichnung und EU-Konformitätserklärung (für ein nicht erfasstes Produkt unzulässig), Pflichtmeldungen nach Art. 14 (stattdessen freiwillige Meldung nach Art. 15, siehe [04](04-schwachstellenbehandlung.md)).

**Rolle als „Verwalter quelloffener Software“ (Art. 3 Nr. 14, Art. 24):** nicht einschlägig; diese Rolle haben juristische Personen, die Open-Source-Software für eine Geschäftstätigkeit dauerhaft unterstützen. PPC unterstützt somika nicht als Teil seines Geschäfts.

### Wann der CRA doch gilt

Diese Einstufung ist bei jeder Version zu prüfen (Punkt im Audit). Der CRA greift, sobald somika **im Rahmen einer Geschäftstätigkeit** bereitgestellt wird, zum Beispiel wenn:

* somika oder eine Fassung davon gegen Geld verkauft oder lizenziert wird,
* bezahlter Support, bezahlte Einrichtung oder Wartung für somika angeboten wird,
* somika als Teil eines bezahlten Produkts oder einer bezahlten Dienstleistung von PPC ausgeliefert wird (z. B. auf verkauften PCs vorinstalliert),
* personenbezogene Daten zu anderen Zwecken als Sicherheit, Kompatibilität oder Interoperabilität verarbeitet werden (Erwägungsgrund 15) – somika verarbeitet keine,
* Spenden gehen nicht über die Deckung der Kosten hinaus und sind **keine** Geschäftstätigkeit (Erwägungsgrund 15).

Dann gelten ab diesem Zeitpunkt alle Pflichten dieses Ordners verbindlich: Konformitätsbewertung (unten), EU-Konformitätserklärung ([07](07-eu-konformitaetserklaerung.md)), CE-Kennzeichnung, Meldepflichten nach Art. 14. Weil die Unterlagen schon geführt werden, ist der Umstieg klein.

## Kategorie

| Prüfung | Ergebnis |
|---|---|
| Anhang IV (kritisch: HSM, Smart-Meter-Gateways, Smartcards) | nein |
| Anhang III Klasse II (Hypervisoren, Firewalls, IDS/IPS, manipulationssichere Mikroprozessoren …) | nein |
| Anhang III Klasse I (u. a. Identitätsmanagement, Browser, Passwortmanager, Malware-Schutz, VPN, Netzwerkverwaltung, SIEM, Boot-Manager, PKI, physische und virtuelle Netzwerkschnittstellen, **Betriebssysteme**, Router, Mikroprozessoren mit Sicherheitsfunktionen, Smart-Home-Sicherheitsprodukte …) | nein: somika ist **kein Betriebssystem** und kein Sicherheitsprodukt, sondern eine Anwendung, die dokumentierte Benutzerschnittstellen des Betriebssystems aufruft. Die Durchführungsverordnung der Kommission mit der technischen Beschreibung der Kategorien (Art. 7 Abs. 4) ist bei der Abnahme (M6) im genauen Wortlaut erneut zu prüfen. |
| Ergebnis | **Standardkategorie** („default“) |

## Konformitätsbewertungsverfahren (nur bei Geschäftstätigkeit)

Derzeit nicht durchzuführen. Für den Fall einer Geschäftstätigkeit gilt: **Modul A, interne Kontrolle** (Art. 32 Abs. 1 a, Anhang VIII Teil I): Der Hersteller stellt selbst sicher und erklärt, dass Produkt und Prozesse Anhang I erfüllen. Keine benannte Stelle.

Schritte (freiwillig vorbereitet bis 1.0.0, verbindlich erst bei Geschäftstätigkeit):

1. Technische Dokumentation nach Anhang VII erstellen ([05](05-technische-dokumentation.md)).
2. Anhang I Teil I und II mit Nachweisen erfüllen ([03](03-grundlegende-anforderungen.md)).
3. EU-Konformitätserklärung ausstellen ([07](07-eu-konformitaetserklaerung.md)).
4. CE-Kennzeichnung: bei Software in der Konformitätserklärung und auf der Download-Seite/im Programm (Info-Dialog) (Art. 30 Abs. 2).
5. Unterlagen 10 Jahre aufbewahren.

Harmonisierte Normen: Zum Stand 16.12.2026 sind die horizontalen CRA-Normen (CEN/CENELEC JTC 13 WG 9, ETSI) noch nicht im Amtsblatt zitiert. Bis dahin richten wir uns nach den veröffentlichten Normentwürfen dieser Gruppen, BSI TR-03183 (Teil 1 und Teil 2 SBOM) und OWASP SAMM als Stand der Technik. Bei der Abnahme M6 erneut prüfen.
