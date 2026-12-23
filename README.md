# TopHop

Ultra-lightweight native Rust utility for Windows 10 & 11 (x64) built to solve everyday desktop friction: instant switching between pinned windows without breaking window sizes, single-window Always on Top (`Win + ~`), click-only timed Keep-Awake with decimal hours, and one-click centering for scattered windows.

![TopHop System Tray Panel](assets/screenshot.jpg)

## Download

No .NET, WebView2, or VC++ Redistributable required:

- **[TopHop v1.0.0 Installer (TopHop_Setup.exe)](https://github.com/brouzb/TopHop/releases/tag/v1.0.0)** - Silent tray auto-start, Start Menu search (`TopHop`), and clean Windows Uninstall (~2.1 MB).
- **[TopHop v1.0.0 Standalone EXE (TopHop.exe)](https://github.com/brouzb/TopHop/releases/tag/v1.0.0)** - Single native binary (~335 KB), zero temp extraction, under 10 MB RAM.

## Problems TopHop Solves

- **No more broken window sizes or Aero Snap on switch:** Standard switching APIs like `SwitchToThisWindow` or redundant `ShowWindow` calls often reset snapped or resized windows. TopHop activates pinned windows cleanly via `AttachThreadInput` + `SetForegroundWindow`, restoring minimized windows to their exact previous state (`GetWindowPlacement` + `WPF_RESTORETOMAXIMIZED`) without ever resizing open windows.
- **Float just ONE window Always on Top (not the whole browser):** Pressing `Win + ~` toggles `WS_EX_TOPMOST` strictly on the active root `HWND` with `SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE`. Pin one Chrome window without affecting other Chrome windows, independent of keyboard layout (hardware scan code `0x29` works identically on English and Persian keyboards). Admin/UIPI blocks are verified honestly, and all pinned windows restore automatically on Exit.
- **Accident-proof Timed Keep-Awake (click-only, decimal hours):** Activated only by clicking and typing a custom duration in hours (supports decimals like `.5`, `0.5`, `1.1`, `2`, plus English and Persian digits with live human-readable preview). Automatically shuts off when the timer ends so you can never accidentally leave your PC awake indefinitely. Uses official Win32 kernel power requests (`PowerCreateRequest` + `SetThreadExecutionState`) with zero mouse-jiggling hacks: default mode blocks Sleep & Hibernate while leaving display timeout, screensaver, and auto-lock untouched; an optional session-only **Display** toggle blocks screen/auto-lock when needed and resets to off on finish or restart.
- **Rescue scattered or off-screen windows safely:** After unplugging a second monitor or juggling dozens of apps, **Center Open Windows** (in the tray panel and right-click menu) neatly centers and sizes normal windows with DWM shadow-border compensation and multi-monitor DPI awareness. A 4-layer safety filter guarantees maximized, minimized, cloaked, and borderless fullscreen windows are never touched.
- **Zero bloat, silent by default:** Pure native Rust + Win32/GDI+ (~335 KB binary, ~8.5 MB RAM, static CRT, zero external crates). Starts quietly in the taskbar tray on install and Windows boot without intrusive popups, and is instantly searchable as `TopHop` in the Windows Start Menu.

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + Win` | Pin or unpin the active window in your quick-switch list (up to 5) |
| `Alt + Win` | Hop to the next pinned window without resizing |
| `Win + ~` | Toggle Always on Top for the active window only (any keyboard layout) |
| `Shift + Win` | Clear the pinned switch list |

## Tray Panel & CLI

- **Left-click tray icon:** Opens the dark Material-inspired flyout panel with quick shortcuts, live pinned windows (click to focus or toggle `On Top`), a live Always-on-Top banner with **Unpin all**, **Keep Awake** decimal-hours input (confirm with `Enter` or **Start**, cancel with `Esc`), **Center Open Windows** (`70%` / `75%` / `85%` + `Cascade`), **Start with Windows** toggle, and **Exit**.
- **Right-click tray icon:** Direct access to **Keep Awake (Enter Hours)...**, **Center Open Windows**, size presets (`60%`-`90%`), **Cascade**, **Unpin All Always-on-Top**, **Start with Windows**, and **Exit**.
- **CLI one-shot mode:** Run `TopHop.exe --center-once` to center open windows once and exit immediately.

## Modular Architecture (`src/`)

100% pure Rust (2021 edition) with **zero external crates**, statically linked CRT, and Per-Monitor DPI Aware v2:

| Module | Responsibility |
| :--- | :--- |
| `main.rs` | Entry point, message loop, action dispatch, and lifecycle teardown |
| `state.rs` | App state, Keep-Awake state machine, and decimal/Persian hours parser |
| `power.rs` | Native Win32 kernel power requests (`PowerCreateRequest` / `SetThreadExecutionState`) |
| `center_mgr.rs` | 4-layer safe window centering engine with DWM border and DPI handling |
| `ui_panel.rs` | Material-inspired layered GDI+ flyout layout, live input box, and hit-testing |
| `osd.rs` | Click-through floating pill notifications positioned on the active monitor |
| `tray.rs` | System tray icon with live status dot, countdown tooltip, and context menu |
| `hook.rs` | Low-level keyboard hook with scan-code layout independence and UAC/Lock recovery |
| `gfx.rs` | GDI+ drawing primitives, typographic text measurement, and vector icons |
| `win32.rs` | Direct Win32/GDI+ FFI bindings, DPI helpers, Startup registry, and window activation |
| `config.rs` | Lightweight offline INI persistence (`%APPDATA%\TopHop\config.ini`) |

## Verification & Notes

- **Verify Keep-Awake in an Admin terminal:** Run `powercfg /requests`. In default System mode, `TopHop.exe` appears under `SYSTEM` and `EXECUTION` while `DISPLAY` remains `None`. With **Display** enabled, `TopHop.exe` also appears under `DISPLAY`. Stopping or expiring clears all requests immediately.
- **Windows SmartScreen:** Because the binary is unsigned, Windows may show a SmartScreen prompt on first launch; choose **More info -> Run anyway**.
- **Elevated (Administrator) windows:** Windows UIPI prevents non-elevated background hooks from controlling elevated windows.
