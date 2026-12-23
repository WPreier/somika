> [Deutsch](../09-support-zeitraum.md) | **English**

# 09 Support Period (Art. 13(8), (9), (19))

**Determined (manufacturer, 16 December 2026):** 5 years from the release of version 1.0.0 (corresponding to the minimum period under Art. 13(8)). The end date is specified at least as month and year in the release, in the manual, and in the application (Help › About) (Art. 13(19)). Example: if 1.0.0 is released in March 2027 → security updates until **March 2032**. Voluntary commitment, as the CRA is not mandatory for somika.

Prerequisite on the user's side: a Windows 11 version supported by Microsoft (24H2 or newer). When Microsoft ends support for a Windows version, support for somika on that version ends as well.

Rationale (Annex VII point 4):

* **Expected product lifetime:** A settings utility is used for as long as the underlying Windows version; Microsoft is expected to support Windows 11 beyond 2031. Five years cover the typical hardware lifecycle of office PCs.
* **Operating system dependency:** If a Windows interface used by somika is removed, PPC provides an update or disables the affected feature and informs users.
* **Effort:** Single dependency, no server; security updates can be sustained over 5 years with low effort.

Additional rules:

* Every security update remains available for at least **10 years** after it has been issued or for the remainder of the support period, whichever is longer (Art. 13(9)): GitHub Releases are never deleted, with additional backups in Google Drive.
* Security updates are provided separately from functionality updates as PATCH versions where technically feasible (Annex I Part II point 2).
* Prior to 1.0.0 (0.x): development stage; only the latest version receives fixes.
