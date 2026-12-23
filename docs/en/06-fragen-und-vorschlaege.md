> [Deutsch](../06-fragen-und-vorschlaege.md) | **English**

# 6 Questions and Change Proposals for the Manufacturer

Questions from 0.0.1, answers from Wolfgang Preier on 2026-12-16, and what follows from them. New questions are listed below.

## Answered (2026-12-16)

| No. | Question | Answer | Consequence |
|---|---|---|---|
| F-01 | Will somika be sold or made available commercially? | **Neither; somika will be open source.** | CRA is not mandatory; documentation is maintained **voluntarily** in full; no CE marking and no declaration of conformity; reporting is voluntary under Art. 15. See [cra/01](../../cra/en/01-einstufung-und-konformitaetsbewertung.md) for the list of cases in which the CRA does apply. |
| F-02 | Name "somika"? | (no objections) | kept |
| F-03 | Contact for security reports | (open) | until further notice `preier@ppc.at` + GitHub Private Vulnerability Reporting |
| F-04 | Support period of 5 years from 1.0.0? | **Yes, that is sufficient.** | established in [cra/09](../../cra/en/09-support-zeitraum.md) |
| F-05 | Code-signing certificate? Let's Encrypt? InterSSL? | **Yes, instructions please.** | [07-code-signing.md](07-code-signing.md): Let's Encrypt does not work; recommendation and steps documented there |
| F-06 | Test devices: Copilot+ and Windows 10? | **No Windows 10** (no software will be provided for it). Copilot+ PC with Windows Studio Effects: **WOLFI-W1126** on the manufacturer's network. **Addendum 2026-12-17:** WOLFI-W1126 does not show Studio Effects (USB camera C920, no built-in camera); see F-11. | Minimum version **Windows 11 24H2**; probe M0 runs on WOLFI-W1126 (see [04](04-implementierungsplan.md), section M0) |
| F-07 | Dedicated tenant "somika" on PPC-Seal? | 2026-12-16: yes. **Changed 2026-12-17: no, no dedicated tenant; PPC-Seal is used just like by an external user.** | What needs to be done on the PPC-Seal side (fix certificate, issue a normal account or continue using an existing one): [08-ppc-seal.md, 8.2](08-ppc-seal.md#82-one-time-setup-access-as-an-external-user) |
| F-08 | Make the repository public? | **public since 2026-12-20** (see F-13) | this would also make SignPath (free signing) possible, though it remains not recommended (`docs/07`, Option D) |

## New Questions

| No. | Question | Proposal Until Answered |
|---|---|---|
| F-09 | Which code-signing option (see [07](07-code-signing.md))? | Recommendation: Azure Artifact Signing as organization PPC, otherwise Certum Open Source Code Signing |
| F-10 | Can WOLFI-W1126 be made reachable for Claude (Claude Desktop App there, or `claude remote-control` in the project folder)? Otherwise you run the probe there yourself and place the output in the repository. | You run `somika.exe probe` (instructions in [04](04-implementierungsplan.md)) |
| F-11 | Is there a device **with Windows Studio Effects** for M0 (Copilot+ PC with a built-in camera, e.g., a laptop with Snapdragon X, Intel Core Ultra 200V, or AMD Ryzen AI 300)? Identifiable under Settings › Bluetooth & devices › Cameras › built-in camera: section "Windows Studio Effects". | **Answer 2026-12-17: "No such device."** The Studio Effects part (M4) will be built strictly according to Microsoft documentation, hidden whenever the camera does not report support for it, and marked as "not tested on real hardware" in the release notes and `cra/06`. Feedback from users with Studio Effects is welcome (issue tracker template from 0.4.0 onward). |
| F-12 | **Mono audio** via the registry only takes effect after signing out and back in (M0, W-23). How should somika offer it? (a) Toggle with note "takes effect after signing out and back in" plus a link "Switch immediately in Windows" (proposal V-07); (b) display only, changing only via the link; (c) investigate the undocumented path used by Windows Settings (risk similar to `IPolicyConfig`, R-06). | **Answer 2026-12-17: "Go with option a."** M2 implements mono audio this way: write the registry value, display the note "Takes effect after signing out and back in", and place "Switch immediately in Windows" (`ms-settings:easeofaccess-audio`) alongside it. |
| F-13 | Make the repository public? As long as it was private, only authorized users could see the releases, and GitHub's "Private Vulnerability Reporting" and Security Advisories could not be used. | **done 2026-12-20:** public (manufacturer's decision). Checked beforehand: no secrets in the repository or Git history. Still to do by the manufacturer: enable Settings › Security › "Private vulnerability reporting" (Claude is not permitted to change this setting) |
| F-09 (Reminder 2026-12-19) | SmartScreen warns on startup (W-31a) until the `.exe` is signed. | open; 0.1.0 unsigned as requested |
| F-14 | **Input level meter (0.1.2):** somika measures the level automatically as long as the window is open and not minimized, just like Windows Settings. To do so, it captures from the microphone (data is discarded immediately), and Windows displays "somika is using your microphone" the entire time. Alternative: measure level only after clicking "Measure level" (and turn off automatically after 60 s). Which option? | **decided 2026-12-20: keep automatic** (manufacturer) |
| F-15 | **Camera preview (0.2.1):** Like the level meter (F-14), the preview starts automatically as soon as the window is visible and stops when minimized; the camera LED and Windows privacy indicator ("somika is using your camera") are then active. Alternative: start preview only after clicking "▶ Start preview". Should it stay automatic? | open; built as **automatic** (like F-14 and like the Cameras page in Windows Settings), can be paused with Alt+C |

## Change Proposals

| No. | Proposal | Rationale |
|---|---|---|
| V-01 | **Rust + Win32 instead of .NET/WinUI** (ADR-0001 in [02-architektur.md](02-architektur.md)) | single dependency (Microsoft `windows-rs`), no runtime, < 2 MB |
| V-02 | Administrator actions only as individual elevated invocations, not the entire program as administrator | least privilege (CRA Annex I Part I 2(d), (j)) |
| V-03 | No built-in update mechanism; notification of new versions via GitHub Releases | no network access = smaller attack surface |
| V-04 | Per-app output device only after 1.0.0 | only available via undocumented WinRT interface |
| V-05 | Notification area (tray) icon with quick output device selector (from 1.1.0 onward) | most frequent use case |
| V-06 | Profiles ("Meeting", "Music") from 1.1.0 onward | typical request for video conferences |
| V-07 | Mono audio as in F-12(a): write to the registry, honestly display "takes effect after signing out and back in", with "Switch immediately in Windows" next to it | documented storage, no additional undocumented interface; the user still has a way to switch immediately |
