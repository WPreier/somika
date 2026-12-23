> [Deutsch](../01-einstufung-und-konformitaetsbewertung.md) | **English**

# 01 Classification and Conformity Assessment

## Product

| Item | Details |
|---|---|
| Name | somika |
| Type | Software (standalone application for Windows), product with digital elements within the meaning of Art. 3(1) |
| Intended purpose | Displaying and configuring audio output, audio input, and camera settings of the user's own Windows PC on a single page |
| Provision | Download (GitHub Releases), portable `.exe`, no remote access, no data processing outside the device |
| Role of PPC | **Manufacturer** within the meaning of Art. 3(13) (develops and publishes under its own name); no CRA obligations due to absence of commercial activity, voluntary application |
| Remote data processing | none (Art. 3(2) not applicable) |

## Applicability

The CRA applies to products made available on the market in the course of a **commercial activity** (Art. 2, Art. 3(22), Recitals 15–19). Free and open-source software developed and supplied **without monetisation** is outside its scope.

**Manufacturer's decision (16 December 2026, answer to F-01):** somika is open source and is neither sold nor made available commercially. **Result: The CRA is not mandatory for somika.** The documentation in this directory is nevertheless maintained in full and the requirements are complied with voluntarily (security in accordance with Annex I, vulnerability handling, SBOM, support period). Not carried out: CE marking and EU declaration of conformity (impermissible for a product outside the scope), mandatory reporting under Art. 14 (instead voluntary reporting under Art. 15, see [04](04-schwachstellenbehandlung.md)).

**Role as "open-source software steward" (Art. 3(14), Art. 24):** not applicable; that role applies to legal persons that systematically provide support on a sustained basis for the development of open-source software intended for commercial activities. PPC does not support somika as part of its business.

### When the CRA does apply

This classification must be reviewed for every version (audit checkpoint). The CRA takes effect as soon as somika is made available **in the course of a commercial activity**, for example if:

* somika or a version thereof is sold or licensed for a price,
* paid support, paid setup, or paid maintenance is offered for somika,
* somika is supplied as part of a paid product or paid service by PPC (e.g. pre-installed on sold PCs),
* personal data are processed for purposes other than exclusively improving security, compatibility, or interoperability (Recital 15) — somika does not process any personal data,
* donations do not exceed cost recovery and do **not** constitute a commercial activity (Recital 15).

From that point onward, all obligations in this directory become legally binding: conformity assessment (below), EU declaration of conformity ([07](07-eu-konformitaetserklaerung.md)), CE marking, and reporting obligations under Art. 14. Because the documentation is already maintained, the transition effort is small.

## Category

| Check | Result |
|---|---|
| Annex IV (critical: HSMs, smart meter gateways, smartcards) | no |
| Annex III Class II (hypervisors, firewalls, IDS/IPS, tamper-resistant microprocessors, …) | no |
| Annex III Class I (inter alia identity management systems, browsers, password managers, anti-malware, VPNs, network management systems, SIEM, boot managers, PKI, physical and virtual network interfaces, **operating systems**, routers, microprocessors with security-related functionalities, smart home security products, …) | no: somika is **not an operating system** and not a security product, but an application calling documented user-mode interfaces of the operating system. The exact wording of the Commission implementing regulation specifying the technical description of the categories (Art. 7(4)) must be checked again at acceptance (M6). |
| Result | **Default category** ("default") |

## Conformity Assessment Procedure (Only in Case of Commercial Activity)

Currently not to be carried out. In the event of a commercial activity, the applicable procedure is: **Module A, internal control procedure** (Art. 32(1)(a), Annex VIII Part I): the manufacturer ensures and declares on its own responsibility that the product and processes satisfy Annex I. No notified body required.

Steps (voluntarily prepared up to 1.0.0, mandatory only in case of commercial activity):

1. Draw up technical documentation in accordance with Annex VII ([05](05-technische-dokumentation.md)).
2. Satisfy Annex I Part I and Part II with supporting evidence ([03](03-grundlegende-anforderungen.md)).
3. Draw up the EU declaration of conformity ([07](07-eu-konformitaetserklaerung.md)).
4. CE marking: for software, affixed to the EU declaration of conformity and on the download website / in the application (About dialog) (Art. 30(2)).
5. Keep the documentation for 10 years.

Harmonised standards: As of 16 December 2026, the horizontal CRA standards (CEN/CENELEC JTC 13 WG 9, ETSI) have not yet been cited in the Official Journal of the European Union. Until then, we follow the published draft standards of these bodies, BSI TR-03183 (Part 1 and Part 2 SBOM), and OWASP SAMM as the state of the art. Re-check at acceptance M6.
