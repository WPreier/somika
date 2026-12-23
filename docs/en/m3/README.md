> [Deutsch](../../m3/README.md) | **English**

# Test Reports M3 (Camera: Preview and Controls)

This directory contains the results of tests on real hardware for milestone M3 (versions 0.2.1 through 0.3.0). Test IDs continue from W-38. Instructions are in [docs/04](../04-implementierungsplan.md), section M3.

| Date | Machine | Version | What | Report |
|---|---|---|---|---|
| 2026-12-20 | **WOLFI-W1126** | 0.2.1 | Camera preview, minimize, pause, in-use, unplug, privacy (W-38): **passed except for image orientation** (feedback: "The camera image is upside down. Everything else is fine.") | – |
| 2026-12-20 | **WOLFI-W1126** | 0.2.2 | Image right-side up (W-38a): **passed** (feedback: "Test ok continue") | – |
| 2026-12-20 | **WOLFI-W1126** | 0.2.3 | Camera controls with Auto and double-click (W-39): **passed** (feedback: "Test ok continue") | – |
| 2026-12-21 | **WOLFI-W1126** | 0.2.5 | More controls, backlight compensation, power line frequency, zoom with pan/tilt (W-40): **controls passed, rendering broken when changing height** (feedback: "The controls all work, but when I change the window height, sliders and buttons in the camera section overwrite each other …") → W-40a | – |
| 2026-12-21 | **WOLFI-W1126** | 0.2.6 | Rendering in the camera section when changing window height (W-40a): **passed** (feedback: "Test ok continue") | – |
| 2026-12-21 | **WOLFI-W1126** | 0.2.7 | With OBSBOT Tiny 2 (W-41): **defect** – pan/tilt disabled when zoom is all the way left, even though the camera has a motor; "Roll" has no effect (feedback: "When I drag the zoom slider to the left I can no longer use Pan and Roll … Roll has no function at all") → W-41a | – |
| 2026-12-21 | **WOLFI-W1126** | 0.2.8 | Pan and tilt without zoom, tooltip hints (W-41a); rotation and timeout with the C920 (steps W-41): **passed** (feedback: "Test ok continue") | – |
| 2026-12-21 | GitHub (Release v0.2.8) | 0.2.8 | downloaded x64 and ARM64 exe: `SHA256SUMS` matches, `.dep-v0` present, no network library (verified by Claude) | – |

**M3 completed with 0.3.0** (audit [2026-12-21](../../../sicherheit/en/audits/2026-12-21.md)). Open due to lack of hardware: direction of rotation on a camera that reports one (M-8).
