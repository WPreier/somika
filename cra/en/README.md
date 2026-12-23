> [Deutsch](../README.md) | **English**

# CRA Documentation somika

Regulation (EU) 2024/2847 on horizontal cybersecurity requirements for products with digital elements (**Cyber Resilience Act, CRA**). In force since 10 December 2024; reporting obligations (Art. 14) have applied since **11 September 2026**, all other obligations apply from **11 December 2027**. Note: technical and organisational implementation for development, not legal advice.

> **Voluntarily applied.** somika is open source and is **neither sold nor made available in the course of a commercial activity** (manufacturer's decision, 16 December 2026). Accordingly, pursuant to Art. 2 and Recitals 18 and 19, somika does **not** fall within the scope of the CRA. The manufacturer nevertheless applies the requirements **voluntarily**, because they represent good practice and because they would apply immediately should somika ever be made available commercially (see [01](01-einstufung-und-konformitaetsbewertung.md), section "When the CRA does apply"). Consequently, there is **no CE marking and no EU declaration of conformity**; both would be impermissible for a product outside the scope of the Regulation.

Version 0.0.2 (16 December 2026). Manufacturer: Wolfgang Preier, Penguin Power Communication (PPC), Sportplatzgasse 3, 7441 Pilgersdorf, Austria.

| No. | Document | CRA Basis | Status |
|---|---|---|---|
| 01 | [Classification and Conformity Assessment](01-einstufung-und-konformitaetsbewertung.md) | Art. 2, 3, 7, 8, 32, Annex III, IV, VIII | Draft |
| 02 | [Cybersecurity Risk Assessment](02-risikobewertung.md) | Art. 13(2)–(4) | Draft (planning) |
| 03 | [Essential Requirements, Evidence Checklist](03-grundlegende-anforderungen.md) | Annex I Part I and Part II | Plan |
| 04 | [Vulnerability Handling and Reporting Obligations](04-schwachstellenbehandlung.md) | Art. 13(6)–(8), Art. 14, Annex I Part II | applies from 0.0.1 |
| 05 | [Technical Documentation (Table of Contents)](05-technische-dokumentation.md) | Art. 31, Annex VII | Skeleton |
| 06 | [Information and Instructions to the User](06-nutzerinformationen.md) | Art. 13(18), Annex II | Draft |
| 07 | [EU Declaration of Conformity (Template)](07-eu-konformitaetserklaerung.md) | Art. 28, Annex V, Art. 30 (CE) | **not applicable**, template only in the event of a commercial activity |
| 08 | [SBOM and Supply Chain](08-sbom.md) | Art. 13(5), Annex I Part II point 1 | automatic from 0.1.0 |
| 09 | [Support Period](09-support-zeitraum.md) | Art. 13(8), (9), (19) | **determined: 5 years from 1.0.0** |

Retention: all documentation is kept for **10 years** after the product has been placed on the market or for the duration of the support period, whichever is longer (Art. 13(13)), in the repository (Git history), as a bundle in Google Drive (`somika`), and hash-sealed with PPC-Seal.

Aligned with the procedure in ppc-sealservice (`docs/sicherheitsaudit.md`) and PPCShop/ShopPlan; terminology and roles as in CRADiPa-Plan (`docs/01-regulatory-landscape.md`).
