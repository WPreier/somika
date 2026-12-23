> [Deutsch](../../m4/README.md) | **English**

# Test Reports M4 (Extended Camera and Administrator Actions)

This directory contains the results of tests on real hardware for milestone M4 (versions 0.3.1 through 0.4.0). Test IDs continue from W-42. Instructions are in [docs/04](../04-implementierungsplan.md), section M4.

| Date | Machine | Version | What | Report |
|---|---|---|---|---|
| 2026-12-21 | **WOLFI-W1126** | 0.3.1 | Camera defaults "Save for all apps" and "↺" (W-42): **error while saving**, otherwise fine (feedback: "Error: Frame Server not saved 0x8007000D Otherwise everything is ok") → W-42a | – |
| 2026-12-21 | **WOLFI-W1126** | 0.3.2 | Saving value by value (W-42a): **error** "Frame Server: not saved (Access denied (0x80070005))" (screenshot) → W-42b | – |
| 2026-12-21 | **WOLFI-W1126** | 0.3.3 | Saving with briefly paused preview (W-42b): **access denied**; `kamera-standard` as standard user: access denied, **as administrator: saved and removed** ("Yes that works") → saving requires administrator privileges | – |
| 2026-12-21 | **WOLFI-W1126** | 0.3.4 | Saving and "↺" with UAC prompt (W-42c): **passed** ("Test ok continue") | – |
| 2026-12-21 | second PC (OBSBOT Tiny 2 Lite) | 0.3.4 | Launching from a UNC share (W-43): **no preview** "Element not found. (0x80070490)"; also via a mapped network drive; not listed under "Recent activity"; Windows Camera app works; local launch works → Windows blocks camera access for programs launched over the network | – |
| 2026-12-21 | second PC | 0.3.5 | Notice when launching from network (W-43a): **passed** ("Test ok continue") | – |
| 2026-12-21 | **WOLFI-W1126** | 0.3.6 | Extended controls Video HDR and Studio Effects (W-44): **passed** (C920 and Tiny 2 do not report them; Studio Effects without test hardware, F-11) | – |
| 2026-12-21 | **WOLFI-W1126** | 0.3.7 | Disable and enable audio device (W-45): **passed** ("Test ok continue") | – |
| 2026-12-21 | **WOLFI-W1126** | 0.3.8 | Audio enhancements on/off (W-46): **no effect** in Windows (output and microphone), no UAC prompt; somika only wrote the endpoint property store → W-46a | – |
| 2026-12-21 | **WOLFI-W1126** | 0.3.9 | Audio enhancements in the effects property store (W-46a): **passed** ("Test ok continue") | – |
| 2026-12-21 | **WOLFI-W1126** | 0.3.10 | Rename audio device (W-47): **passed** ("Test ok continue") | – |
| 2026-12-21 | **WOLFI-W1126** | 0.3.11 | No foreign DLLs loaded from somika's directory (W-48): **passed** ("Test ok continue") | – |
| 2026-12-21 | GitHub (Releases v0.3.10, v0.3.11) | 0.3.10, 0.3.11 | downloaded x64 and ARM64 exe: `SHA256SUMS` matches; `ci/importe.py`: 0.3.10 violation (M4-B1), 0.3.11 ok (verified by Claude) | – |

**M4 completed with 0.4.0** (audit [2026-12-21-m4](../../../sicherheit/en/audits/2026-12-21-m4.md)). Open due to lack of hardware: Windows Studio Effects (F-11).
