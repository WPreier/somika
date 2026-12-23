> **Deutsch** | [English](en/README.md)

# CRA-Dokumentation somika

Verordnung (EU) 2024/2847 über horizontale Cybersicherheitsanforderungen für Produkte mit digitalen Elementen (**Cyber Resilience Act, CRA**). In Kraft seit 10.12.2024; Meldepflichten (Art. 14) gelten seit **11.9.2026**, alle übrigen Pflichten ab **11.12.2027**. Hinweis: technische und organisatorische Umsetzung für die Entwicklung, keine Rechtsberatung.

> **Freiwillig angewandt.** somika ist Open Source und wird **weder verkauft noch im Rahmen einer Geschäftstätigkeit bereitgestellt** (Entscheidung des Herstellers, 16.12.2026). Damit fällt somika nach Art. 2 und den Erwägungsgründen 18 und 19 **nicht** unter den CRA. Der Hersteller wendet die Anforderungen trotzdem **freiwillig** an, weil sie gute Praxis sind und weil sie sofort gelten würden, sobald somika doch geschäftlich bereitgestellt wird (siehe [01](01-einstufung-und-konformitaetsbewertung.md), Abschnitt „Wann der CRA doch gilt“). Es gibt deshalb **keine CE-Kennzeichnung und keine EU-Konformitätserklärung**; beides wäre für ein nicht erfasstes Produkt unzulässig.

Stand 0.0.2 (16.12.2026). Hersteller: Wolfgang Preier, Penguin Power Communication (PPC), Sportplatzgasse 3, 7441 Pilgersdorf, Österreich.

| Nr. | Dokument | CRA-Grundlage | Stand |
|---|---|---|---|
| 01 | [Einstufung und Konformitätsbewertung](01-einstufung-und-konformitaetsbewertung.md) | Art. 2, 3, 7, 8, 32, Anhang III, IV, VIII | Entwurf |
| 02 | [Cybersicherheits-Risikobewertung](02-risikobewertung.md) | Art. 13 Abs. 2–4 | Entwurf (Planung) |
| 03 | [Grundlegende Anforderungen, Nachweisliste](03-grundlegende-anforderungen.md) | Anhang I Teil I und II | Plan |
| 04 | [Schwachstellenbehandlung und Meldepflichten](04-schwachstellenbehandlung.md) | Art. 13 Abs. 6–8, Art. 14, Anhang I Teil II | gilt ab 0.0.1 |
| 05 | [Technische Dokumentation (Inhaltsverzeichnis)](05-technische-dokumentation.md) | Art. 31, Anhang VII | Gerüst |
| 06 | [Informationen und Anleitungen für Nutzer](06-nutzerinformationen.md) | Art. 13 Abs. 18, Anhang II | Entwurf |
| 07 | [EU-Konformitätserklärung (Vorlage)](07-eu-konformitaetserklaerung.md) | Art. 28, Anhang V, Art. 30 (CE) | **nicht anwendbar**, Vorlage nur für den Fall einer Geschäftstätigkeit |
| 08 | [SBOM und Lieferkette](08-sbom.md) | Art. 13 Abs. 5, Anhang I Teil II 1 | ab 0.1.0 automatisch |
| 09 | [Support-Zeitraum](09-support-zeitraum.md) | Art. 13 Abs. 8, 9, 19 | **festgelegt: 5 Jahre ab 1.0.0** |

Aufbewahrung: alle Unterlagen **10 Jahre** nach Inverkehrbringen oder für die Dauer des Support-Zeitraums, je nachdem, was länger ist (Art. 13 Abs. 13), im Repository (Git-Historie), als Bundle in Google Drive (`somika`) und mit Hashes versiegelt bei PPC-Seal.

Abgestimmt mit dem Verfahren in ppc-sealservice (`docs/sicherheitsaudit.md`) und PPCShop/ShopPlan; Begriffe und Rollen wie in CRADiPa-Plan (`docs/01-regulatory-landscape.md`).
