# TopHop

Ultra-lightweight native Rust utility for Windows 10 & 11 (x64) built to solve everyday desktop window friction: instant switching between pinned apps without breaking window sizes, single-window Always on Top with one shortcut, and one-click centering for scattered windows.

![TopHop System Tray Panel](assets/screenshot.png)

## Download

No .NET, WebView2, or VC++ Redistributable required:

- **[TopHop v2.1.0 Installer (TopHop_Setup.exe)](https://github.com/brouzb/TopHop/releases/tag/v2.1.0)** - Silent tray auto-start, Start Menu search (`TopHop`), and clean Windows Uninstall.
- **[TopHop v2.1.0 Standalone EXE (TopHop.exe)](https://github.com/brouzb/TopHop/releases/tag/v2.1.0)** - Single native binary (~200 KB), zero temp extraction.

## Problems TopHop Solves

- **No more unwanted window resizing or broken Aero Snap on switch:** Standard switching APIs like `SwitchToThisWindow` and redundant `ShowWindow` calls often reset snapped or resized windows. TopHop activates windows cleanly via `AttachThreadInput` + `SetForegroundWindow`, restoring minimized windows to their exact previous state (`GetWindowPlacement` + `WPF_RESTORETOMAXIMIZED`) while never altering open window dimensions.
- **Float just ONE window Always on Top (not the whole browser):** Pressing `Win + ~` toggles `WS_EX_TOPMOST` strictly on the active root `HWND` with `SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE`. Pin a single Chrome window without affecting other Chrome windows, independent of keyboard layout (hardware scan code `0x29` works identically on English and Persian keyboards). Admin/UIPI blocks are verified honestly instead of faking success, and all pinned windows restore automatically on Exit.
- **Rescue scattered or off-screen windows safely:** After unplugging a second monitor or working across dozens of apps, **Center Open Windows** (in the tray panel and right-click menu) neatly centers and sizes normal windows with DWM shadow-border compensation and multi-monitor DPI awareness. A 4-layer safety filter guarantees maximized, minimized, cloaked, and borderless fullscreen windows are never touched.
- **Zero bloat, silent by default:** Rewritten from C#/WPF (~68 MB) to pure native Rust + Win32/GDI+ (~200 KB binary, <10 MB RAM, static CRT, zero external crates). Starts quietly in the taskbar tray on install and Windows boot without intrusive popups, and is instantly searchable as `TopHop` in the Windows Start Menu.

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + Win` | Pin or unpin the active window in your quick-switch list (up to 5) |
| `Alt + Win` | Hop to the next pinned window without resizing |
| `Win + ~` | Toggle Always on Top for the active window only (any keyboard layout) |
| `Shift + Win` | Clear the pinned switch list |

## Tray Panel & Workspace Rescue

- **Left-click tray icon:** Opens the dark Material-inspired flyout panel with quick shortcuts, live pinned list (click to focus or toggle `On Top`), a live Always-on-Top banner with **Unpin all**, the **Center Open Windows** rescue card (`70%` / `75%` / `85%` + `Cascade`), **Start with Windows** toggle, and **Exit**.
- **Right-click tray icon:** Direct menu access to **Center Open Windows**, size presets (`60%`-`90%`), **Cascade**, **Unpin All Always-on-Top**, **Start with Windows**, and **Exit**.
- **CLI one-shot mode:** Run `TopHop.exe --center-once` to center open windows once and exit immediately.

## Architecture

- **Language:** Pure Rust (2021 edition, zero external crates, direct Win32 + GDI+ FFI)
- **Compatibility:** Windows 10 & Windows 11 (x64), Per-Monitor DPI Aware v2, static CRT
- **Resilience:** Single-instance `Mutex`, automatic tray icon recovery after Explorer restarts (`TaskbarCreated`), and automatic hotkey state recovery after UAC prompts or `Win + L`

## Notes

- **Windows SmartScreen:** Because the binary is unsigned, Windows may show a SmartScreen warning on first launch; choose **More info -> Run anyway**.
- **Elevated (Administrator) windows:** Windows UIPI prevents non-elevated background hooks from controlling elevated windows.
