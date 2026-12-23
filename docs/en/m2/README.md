> [Deutsch](../../m2/README.md) | **English**

# Test Reports M2 (Input and Volume Mixer)

This directory contains the results of tests on real hardware for milestone M2 (versions 0.1.2 through 0.2.0). Test IDs continue from W-32. Instructions are in [docs/04](../04-implementierungsplan.md), section M2.

| Date | Machine | Version | What | Report |
|---|---|---|---|---|
| 2026-12-20 | **WOLFI-W1126** | 0.1.2 to 0.1.8 | Input section, level meter, Alt+A and Alt+E (W-32): **passed** (feedback: "Test ok, everything perfect") | – |
| 2026-12-20 | **WOLFI-W1126** | 0.1.4 | `somika verstaerkung`: C920 without boost **correctly detected** (W-33); umlauts broken in pipe (W-33a; 0.1.5 had no effect; **passed** with 0.1.6, W-33b); test with a microphone that supports boost remains open | [2026-12-20-wolfi-w1126-0.1.4.md](2026-12-20-wolfi-w1126-0.1.4.md) |
| 2026-12-20 | **WOLFI-W1126** | 0.1.8 | Listen to microphone (W-34): **passed** (feedback: "Test ok, everything perfect") | – |
| 2026-12-20 | **WOLFI-W1126** | 0.1.11 | Volume mixer (W-35): **passed** (feedback: "Test ok") | – |
| 2026-12-20 | **WOLFI-W1126** | 0.1.11 | Mono audio and "During calls" (W-36): **passed** (feedback: "Test ok") | – |
| 2026-12-20 | **WOLFI-W1126** | 0.1.11 | "About somika" and "Reset" (W-37): **passed** (feedback: "Test ok") | – |
| 2026-12-20 | GitHub (Release v0.1.11) | 0.1.11 | downloaded x64 and ARM64 exe: `SHA256SUMS` matches, `.dep-v0` dependency list present, no network library (verified by Claude) | – |

**M2 completed with 0.2.0** (audit [2026-12-20](../../../sicherheit/en/audits/2026-12-20.md)). Open due to lack of hardware: setting boost with a microphone that supports it (M-6).
