# TopHop

[![CI](https://github.com/brouzb/TopHop/actions/workflows/ci.yml/badge.svg)](https://github.com/brouzb/TopHop/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/brouzb/TopHop?color=2ea043)](https://github.com/brouzb/TopHop/releases/latest) [![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE) [![Platform](https://img.shields.io/badge/Windows-10%20%26%2011%20x64-0078D4)](https://github.com/brouzb/TopHop/releases/latest) [![Rust](https://img.shields.io/badge/Rust-zero%20external%20crates-orange)](DECISIONS.md)

Ultra-lightweight native Rust utility for Windows 10 & 11 (x64) built to solve everyday desktop friction: instant switching between pinned windows without breaking window sizes, single-window Always on Top (`Win + ~`) with a live per-window unpin list, click-only timed Keep-Awake with decimal hours, and one-click centering for the active window (including maximized windows).

![TopHop System Tray Panel](assets/screenshot.jpg)

## Download

No .NET, WebView2, or VC++ Redistributable required:

- **[TopHop v1.0.1 Installer (TopHop_Setup.exe)](https://github.com/brouzb/TopHop/releases/tag/v1.0.1)** - Silent tray auto-start, Start Menu search (`TopHop`), and clean Windows Uninstall (~2.1 MB).
- **[TopHop v1.0.1 Standalone EXE (TopHop.exe)](https://github.com/brouzb/TopHop/releases/tag/v1.0.1)** - Single native binary (~341 KB), zero temp extraction, under 10 MB RAM.

## Problems TopHop Solves

- **No more broken window sizes or Aero Snap on switch:** Standard switching APIs like `SwitchToThisWindow` or redundant `ShowWindow` calls often reset snapped or resized windows. TopHop activates windows cleanly via `AttachThreadInput` + `SetForegroundWindow`, restoring minimized windows to their exact previous state (`GetWindowPlacement` + `WPF_RESTORETOMAXIMIZED`) without ever resizing open windows.
- **Float just ONE window Always on Top & manage pinned windows easily:** Pressing `Win + ~` toggles `WS_EX_TOPMOST` strictly on the active root `HWND` with `SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE` (hardware scan code `0x29` works identically on English and Persian keyboards). Every pinned window appears live in the **ALWAYS ON TOP** panel card and the tray right-click menu with a dedicated **`✕`** button to unpin individually, plus **Unpin all** and automatic cleanup on Exit, and crash/force-kill session recovery (`session.dat`) on relaunch. Admin/UIPI blocks are verified honestly.
- **Center & resize ONLY the active window (even if maximized):** Powered by a zero-CPU foreground event tracker (`SetWinEventHook` / `EVENT_SYSTEM_FOREGROUND`), TopHop remembers your active window even after clicking the tray icon and shows its exact name in the panel. Clicking **Center** restores a maximized window cleanly (`SW_RESTORE`) and centers/resizes it (`60%` / `70%` / `75%` / `85%` / `90%`) on its current monitor with DWM shadow-border compensation while leaving all other windows untouched.
- **Accident-proof Timed Keep-Awake (click-only, decimal hours):** Activated only by clicking and entering a duration in hours (supports decimals like `.5`, `0.5`, `1.1`, `2` plus English and Persian digits with live human-readable preview). Automatically stops when finished so you cannot accidentally leave your PC awake indefinitely. Uses official Win32 kernel power requests (`PowerCreateRequest` + `SetThreadExecutionState`) with zero mouse-jiggling hacks: default mode blocks Sleep & Hibernate while keeping display timeout, screensaver, and auto-lock untouched; an optional session-only **Display** toggle resets automatically on timer end or restart.
- **Zero bloat, silent by default:** Pure native Rust + Win32/GDI+ (~337 KB binary, ~8.4 MB RAM, static CRT, zero external crates). Starts quietly in the taskbar tray on install and Windows boot without intrusive popups, and is instantly searchable as `TopHop` in the Windows Start Menu.

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + Win` | Add or remove the active window in your Quick Switch list (up to 5) |
| `Alt + Win` | Hop to the next window in Quick Switch without resizing |
| `Win + ~` | Toggle Always on Top for the active window only (any keyboard layout) |
| `Shift + Win` | Clear the Quick Switch list |

## Tray Panel & CLI

- **Left-click tray icon:** Opens the dark Material-inspired flyout panel featuring the live **ALWAYS ON TOP** card (click any row to focus, click `✕` to unpin individually), quick shortcuts, **QUICK SWITCH** list, **Keep Awake** decimal-hours prompt (`Enter` or **Start**, `Esc` to cancel), **Center Active Window** (shows live target window name + `60%`-`90%` presets), **Start with Windows** toggle, and **Exit**.
- **Right-click tray icon:** Direct access to **Keep Awake (Enter Hours)...**, **Center "<Active Window>"**, size presets (`60%`-`90%`), **Always on Top (N)** submenu with per-window `✕ Unpin` and **Unpin All**, **Start with Windows**, and **Exit**.
- **CLI one-shot mode:** Run `TopHop.exe --center-once` to center and resize the current active window once and exit immediately.

## Modular Architecture (`src/`)

100% pure Rust (2021 edition) with **zero external crates**, statically linked CRT, and Per-Monitor DPI Aware v2:

| Module | Responsibility |
| :--- | :--- |
| `main.rs` | Entry point, message loop, action dispatch, and clean lifecycle teardown |
| `state.rs` | App state, ordered Always-on-Top list, Keep-Awake state machine, and decimal/Persian hours parser |
| `power.rs` | Native Win32 kernel power requests (`PowerCreateRequest` / `SetThreadExecutionState`) |
| `center_mgr.rs` | Single active-window resolver and centering/resizing engine (handles Maximized restore & DWM borders) |
| `ui_panel.rs` | Material-inspired layered GDI+ flyout layout, Always-on-Top list card, live input box, and hit-testing |
| `osd.rs` | Click-through floating pill notifications positioned on the active monitor |
| `tray.rs` | System tray icon with live status dot, countdown tooltip, and context menu |
| `hook.rs` | Low-level keyboard hook (scan-code layout independence) and zero-CPU `EVENT_SYSTEM_FOREGROUND` tracker |
| `gfx.rs` | GDI+ drawing primitives, typographic text measurement, and vector icons |
| `win32.rs` | Direct Win32/DWM/GDI+ FFI bindings, DPI helpers, Startup registry, and window activation |
| `config.rs` | Lightweight offline INI settings (`config.ini`) and crash-recovery session journal (`session.dat`) |

## Verification & Notes

- **Verify Keep-Awake in an Admin terminal:** Run `powercfg /requests`. In default System mode, `TopHop.exe` appears under `SYSTEM` and `EXECUTION` while `DISPLAY` remains `None`. With **Display** enabled, `TopHop.exe` also appears under `DISPLAY`. Stopping or expiring clears all requests immediately.
- **Windows SmartScreen:** Because the binary is unsigned, Windows may show a SmartScreen prompt on first launch; choose **More info -> Run anyway**.
- **Elevated (Administrator) windows:** Windows UIPI prevents non-elevated background hooks from controlling elevated windows.
