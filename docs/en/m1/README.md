> [Deutsch](../../m1/README.md) | **English**

# Tests of M1 (UI, Output Section)

This directory contains feedback on the windowed versions of somika (M1, 0.0.13 through 0.1.0). The test instructions are located in [04-implementierungsplan.md](../04-implementierungsplan.md), section M1. Filename convention: `YYYY-MM-DD-<machine>-<topic>.md`.

| Date | Machine | somika | Result | File |
|---|---|---|---|---|
| 2026-12-17 | **WOLFI-W1126** (Windows 11 26H2, x64) | 0.0.13 | First window: **all 9 test items passed**; request: also remember the monitor (implemented in 0.0.14) | [2026-12-17-wolfi-w1126-fenster.md](2026-12-17-wolfi-w1126-fenster.md) |
| 2026-12-17 | **WOLFI-W1126** | 0.0.14 and 0.0.15 | Remember window position with monitor, Windows notifications: **all passed** | [2026-12-17-wolfi-w1126-0.0.15.md](2026-12-17-wolfi-w1126-0.0.15.md) |
| 2026-12-17 | **WOLFI-W1126** | 0.0.16 and 0.0.17 | Access keys, tooltips, test tone: **all passed** | [2026-12-17-wolfi-w1126-0.0.17.md](2026-12-17-wolfi-w1126-0.0.17.md) |
| 2026-12-19 | **WOLFI-W1126** | 0.0.18 | Dark mode and High Contrast: **passed** | [2026-12-19-wolfi-w1126-0.0.18.md](2026-12-19-wolfi-w1126-0.0.18.md) |
| 2026-12-19 | GitHub (Release workflow) | 0.0.19 | First automated release [v0.0.19](https://github.com/WPreier/somika/releases/tag/v0.0.19): all 5 jobs green, 8 files attached to the release; downloaded x64 `.exe` matches `SHA256SUMS` (verified by Claude) | – |
| 2026-12-19 | **WOLFI-W1126** | 0.0.20 | Release page, checksum, version info: **passed**; SmartScreen warning due to missing signature (expected, F-09) | [2026-12-19-wolfi-w1126-0.0.20.md](2026-12-19-wolfi-w1126-0.0.20.md) |
