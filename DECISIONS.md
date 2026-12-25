# Architectural Decisions

A short record of the key engineering trade-offs behind **TopHop**.

## 1. Why Migrate from C# / WPF to Native Rust?
- **Footprint for an always-on tray tool:** A background utility that lives in the system tray all day should be invisible in Task Manager. The initial self-contained C# / WPF prototype weighed ~68 MB on disk and pulled in a managed runtime, while WebView-based stacks (Electron / Tauri) add WebView2 process overhead (~50–100+ MB RAM) for a simple flyout panel.
- **Predictable latency & clean teardown:** Native Rust compiles directly to machine code with deterministic RAII cleanup (`Drop` on `PowerEngine`), ensuring kernel power requests and `WS_EX_TOPMOST` states are released cleanly on exit without GC pauses.
- **Zero runtime prerequisites:** The resulting binary runs on any Windows 10/11 x64 machine without requiring .NET Desktop Runtime, WebView2, or VC++ Redistributable.

## 2. How the Binary Stays Around ~337 KB (and <9 MB RAM)
- **Zero external crates:** `Cargo.toml` has no `[dependencies]`. Eliminating third-party crates avoids transitive code bloat and keeps builds fast and auditable.
- **Aggressive release profile:** `Cargo.toml` enables `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, and `strip = true`, while `.cargo/config.toml` links the CRT statically (`-C target-feature=+crt-static`).
- **On-demand layered rendering & event-driven timers:** The tray flyout and OSD render into 32-bit premultiplied ARGB DIB sections via GDI+ (`UpdateLayeredWindow`) only when visible or hovered. Window focus tracking uses `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` (zero polling), and the Keep-Awake 1-second `SetTimer` runs only while a countdown is active.

## 3. Working Directly with Win32, DWM, and GDI+ APIs
- **Minimal FFI surface (`src/win32.rs`, `src/power.rs`):** Only the exact C structs, constants, and `extern "system"` functions actually used (`user32`, `kernel32`, `gdi32`, `gdiplus`, `dwmapi`, `shell32`, `advapi32`) are declared with explicit `#[repr(C)]` layouts verified for 64-bit Windows (such as the 32-byte `REASON_CONTEXT` used by `PowerCreateRequest`).
- **Containment of `unsafe`:** Raw Win32 handles and FFI calls are isolated behind safe module boundaries (`win32.rs`, `gfx.rs`, `power.rs`, `center_mgr.rs`), while pure logic (decimal/Persian hour parsing in `state.rs` and centered rectangle math in `center_mgr.rs`) remains safe Rust covered by unit tests.
- **OS-level edge cases handled explicitly:**
  - **Layout-independent hotkey:** `Win + ~` checks hardware scan code `0x29` so it works identically on English and Persian keyboard layouts.
  - **UIPI honesty:** After `SetWindowPos(..., HWND_TOPMOST)` or `ShowWindow(..., SW_RESTORE)`, TopHop re-queries actual window state to detect elevated (Admin) blocks instead of falsely reporting success.
  - **DWM invisible borders & DPI:** `DWMWA_EXTENDED_FRAME_BOUNDS` compensates for Windows 10/11 drop-shadow margins, and a second positioning pass runs if frame metrics settle differently right after exiting Maximize.