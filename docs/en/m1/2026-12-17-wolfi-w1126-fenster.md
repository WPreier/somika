> [Deutsch](../../m1/2026-12-17-wolfi-w1126-fenster.md) | **English**

# WOLFI-W1126: First Window (somika 0.0.13)

* **Date:** 2026-12-17
* **Machine:** WOLFI-W1126, Windows 11 26H2 (Build 26300), x64, Teufel CINEBAR ONE, multiple monitors
* **Tested by:** Wolfgang Preier (manufacturer)
* **Program:** somika 0.0.13, artifact `somika-x86_64-pc-windows-msvc` from CI run 50095292764
* **Instructions:** [04-implementierungsplan.md](../04-implementierungsplan.md), "How to test the window"

## Result

Feedback from the manufacturer: "Thanks, everything works."

| No. | Test Item | Result |
|---|---|---|
| W-24.1 | Double-clicking opens the window without a console | yes |
| W-24.2 | Device list shows only active devices, default device selected | yes |
| W-24.3 | Volume slider and taskbar stay in sync | yes |
| W-24.4 | Mute | yes |
| W-24.5 | Balance | yes |
| W-24.6 | "Set as default" switches the default device | yes |
| W-24.7 | "Open in Windows" | yes |
| W-24.8 | Reflow on narrow window and different scaling | yes |
| W-24.9 | Navigation with Tab and arrow keys | yes |

## Request (W-25)

"In addition to window position and size, also remember the monitor."

**Implemented in 0.0.14:** On close, somika writes position, size, maximized state, and monitor to `somika.ini` and reopens there on the next launch. somika identifies the monitor via its device interface (which remains constant when re-plugging), falling back to the display name (`\\.\DISPLAY2`). If the monitor is missing, the window opens centered on the primary monitor. If the monitor's scaling has changed, the size is recalculated; if the work area has shrunk, the window is shifted completely inside it.
