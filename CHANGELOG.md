# Changelog

All notable changes to **TopHop** are documented in this file.

## [1.0.1] - 2026-12-28

### Added
- **Crash & Force-Kill Recovery for Always-on-Top (`session.dat`):** TopHop now records pinned `(HWND, PID)` pairs in `%APPDATA%\TopHop\session.dat` while active and clears the file on clean exit or when all windows are unpinned. If TopHop is terminated unexpectedly (e.g., Task Manager End Task), relaunching validates each surviving window's handle, PID, and `WS_EX_TOPMOST` state and restores it to the **ALWAYS ON TOP** panel card and tray menu so no window is ever orphaned.
- **Unit tests for session journal persistence:** Added tests covering valid parsing, deduplication, malformed-line tolerance, and formatting round-trips in `src/config.rs`.

### Fixed
- **Graceful external close (`WM_CLOSE` vs. `Alt + F4`):** External `WM_CLOSE` requests (such as Inno Setup upgrades or `taskkill`) now run full teardown (`shutdown_cleanly()`), unpinning all Always-on-Top windows and clearing Keep-Awake power requests cleanly, while `Alt + F4` on the flyout panel safely hides the panel without exiting the tray app.
## [1.0.0] - 2026-12-25 (Native Rust Rewrite & First Official Release)

### Version History Note (Why `v1.0.0` After Legacy `v1.1.0` / Internal `v2.x`)
This repository originally started as a C# / WPF prototype named **WindowSwitcher** (`v1.0.0`–`v1.1.0`). During the full rewrite to pure native Rust, internal transition commits were briefly labeled `v2.1.0` / `v2.2.0` before the legacy C# project was removed from `main` and the repository was renamed to **TopHop**. Because the rewritten application is a clean-slate Rust codebase with a new name, architecture, and zero prior public downloads, pre-launch tags were consolidated into a single official **`v1.0.0`** release. All future releases will strictly follow Semantic Versioning (`v1.0.1`, `v1.1.0`, etc.) without modifying published tags.

### Added
- **Pure Native Rust Core (`src/`, 11 modules):** Rewritten from scratch in Rust (2021 edition) with zero external crates, direct Win32/DWM/GDI+ FFI, static CRT (`+crt-static`), and Per-Monitor DPI Aware v2 (~337 KB standalone EXE, ~8.4 MB RAM).
- **Quick Switch Without Resizing (`Ctrl + Win` / `Alt + Win` / `Shift + Win`):** Preserves Aero Snap, Maximize, and Restore geometry via `AttachThreadInput` + `SetForegroundWindow` + `GetWindowPlacement`.
- **Single-Window Always on Top (`Win + ~`) with Live Unpin List:** Toggles `WS_EX_TOPMOST` strictly on the active root `HWND` using hardware scan code `0x29` (layout-independent across English and Persian keyboards), with per-window **`✕`** unpin buttons in both the tray panel and right-click menu, honest UIPI/Admin verification, and automatic restore on Exit.
- **Active Window Centering (Including Maximized Windows):** Zero-CPU foreground tracker (`SetWinEventHook` / `EVENT_SYSTEM_FOREGROUND`) remembers the active window before tray clicks, cleanly restores maximized windows (`SW_RESTORE`), and centers/resizes only that window (`60%`–`90%`) on its current monitor with DWM shadow-border compensation.
- **Click-Only Timed Keep-Awake (Decimal Hours):** Supports decimal and Persian/English hour inputs (e.g., `.5`, `0.5`, `1.1`, `2`) with live preview, auto-stop on expiry, native Win32 kernel power requests (`PowerCreateRequest` + `SetThreadExecutionState`), and a session-only **Display** toggle.
- **Silent System Tray Lifecycle & Inno Setup Installer:** Quiet startup (`--silent`), automatic tray recovery after Explorer restarts (`TaskbarCreated`), Start Menu search discoverability (`TopHop`), and clean Uninstall.

### Removed
- Removed legacy C# / WPF `WindowSwitcher` source tree (~68 MB runtime footprint) from `main` (preserved in Git history).

---

## [Legacy C# Archive: WindowSwitcher 1.1.0] - 2026-12-21
- Fixed unwanted window resizing during `Alt + Win` switching in the original C# / WPF implementation.
- Superseded by the native Rust rewrite in **TopHop v1.0.0**.