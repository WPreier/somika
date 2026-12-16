# 01 Einstufung und Konformitätsbewertung

## Produkt

| Angabe | Inhalt |
|---|---|
| Name | somika |
| Art | Software (eigenständiges Anwendungsprogramm für Windows), Produkt mit digitalen Elementen nach Art. 3 Nr. 1 |
| Zweck | Anzeige und Einstellung von Audio-Ausgabe, Audio-Eingabe und Kamera des eigenen Windows-PCs auf einer Seite |
| Bereitstellung | Download (GitHub-Releases), portable exe, kein Fernzugriff, keine Datenverarbeitung außerhalb des Geräts |
| Rolle PPC | **Hersteller** (Art. 3 Nr. 13): entwickelt und bringt unter eigenem Namen in Verkehr |
| Fernverarbeitung | keine (Art. 3 Nr. 2 nicht einschlägig) |

## Anwendbarkeit

Der CRA gilt für Produkte, die im Rahmen einer **Geschäftstätigkeit** auf dem Markt bereitgestellt werden (Art. 2, Art. 3 Nr. 22, Erwägungsgründe 15–19). Freie Open-Source-Software ohne Monetarisierung fällt nicht darunter. Der Hersteller hat entschieden, somika **wie ein Produkt mit vollen Herstellerpflichten** zu behandeln (Frage F-01 in [docs/06](../docs/06-fragen-und-vorschlaege.md)).

## Kategorie

| Prüfung | Ergebnis |
|---|---|
| Anhang IV (kritisch: HSM, Smart-Meter-Gateways, Smartcards) | nein |
| Anhang III Klasse II (Hypervisoren, Firewalls, IDS/IPS, manipulationssichere Mikroprozessoren …) | nein |
| Anhang III Klasse I (u. a. Identitätsmanagement, Browser, Passwortmanager, Malware-Schutz, VPN, Netzwerkverwaltung, SIEM, Boot-Manager, PKI, physische und virtuelle Netzwerkschnittstellen, **Betriebssysteme**, Router, Mikroprozessoren mit Sicherheitsfunktionen, Smart-Home-Sicherheitsprodukte …) | nein: somika ist **kein Betriebssystem** und kein Sicherheitsprodukt, sondern eine Anwendung, die dokumentierte Benutzerschnittstellen des Betriebssystems aufruft. Die Durchführungsverordnung der Kommission mit der technischen Beschreibung der Kategorien (Art. 7 Abs. 4) ist bei der Abnahme (M6) im genauen Wortlaut erneut zu prüfen. |
| Ergebnis | **Standardkategorie** („default“) |

## Konformitätsbewertungsverfahren

**Modul A, interne Kontrolle** (Art. 32 Abs. 1 a, Anhang VIII Teil I): Der Hersteller stellt selbst sicher und erklärt, dass Produkt und Prozesse Anhang I erfüllen. Keine benannte Stelle.

Schritte bis 1.0.0:

1. Technische Dokumentation nach Anhang VII erstellen ([05](05-technische-dokumentation.md)).
2. Anhang I Teil I und II mit Nachweisen erfüllen ([03](03-grundlegende-anforderungen.md)).
3. EU-Konformitätserklärung ausstellen ([07](07-eu-konformitaetserklaerung.md)).
4. CE-Kennzeichnung: bei Software in der Konformitätserklärung und auf der Download-Seite/im Programm (Info-Dialog) (Art. 30 Abs. 2).
5. Unterlagen 10 Jahre aufbewahren.

Harmonisierte Normen: Zum Stand 16.12.2026 sind die horizontalen CRA-Normen (CEN/CENELEC JTC 13 WG 9, ETSI) noch nicht im Amtsblatt zitiert. Bis dahin richten wir uns nach den veröffentlichten Normentwürfen dieser Gruppen, BSI TR-03183 (Teil 1 und Teil 2 SBOM) und OWASP SAMM als Stand der Technik. Bei der Abnahme M6 erneut prüfen.
