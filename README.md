# Window Switcher

Lightweight Windows 10/11 utility for pinning up to 5 windows and switching between them quickly using keyboard shortcuts, with a minimal HUD notification and system tray controls.

## Download

Get the standalone installer from the latest release:

- [Window Switcher v1.1.0 (WindowSwitcher_Setup.exe)](https://github.com/brouzb/WindowSwitcher/releases/tag/v1.1.0)

No Inno Setup or .NET runtime installation is required on target machines.

## What's New in v1.1.0

- Fixed unwanted window resizing on switch: Removed SwitchToThisWindow and redundant ShowWindow(..., SW_SHOW) calls during activation so maximized, snapped, and tiled windows keep their exact size and layout.
- Preserved minimized window state: Uses GetWindowPlacement and WPF_RESTORETOMAXIMIZED when restoring minimized windows.
- Safer thread focus handling: Wrapped AttachThreadInput calls in try/finally blocks.
- Stability and UX improvements: Single-instance Mutex (plus Inno Setup AppMutex), silent startup (--silent) with a tray toggle, auto-recovery for stuck modifier states after UAC or Win + L, click-to-switch rows, live title updates, and multi-monitor OSD positioning.

## Shortcuts

| Shortcut | Action |
| :--- | :--- |
| Ctrl + Win | Pin / unpin the active window (up to 5) |
| Alt + Win | Cycle to the next pinned window |
| Shift + Win | Clear all pinned windows |

## Notes

- SmartScreen prompt: Because the installer is unsigned, Windows may show a SmartScreen warning on first run; select More info -> Run anyway.
- Elevated windows: Windows UIPI prevents non-elevated background hooks from intercepting hotkeys inside Administrator windows.
