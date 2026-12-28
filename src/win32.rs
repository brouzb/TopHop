#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

pub(crate) type HWND = isize;
pub(crate) type HINSTANCE = isize;
pub(crate) type HICON = isize;
pub(crate) type HCURSOR = isize;
pub(crate) type HBRUSH = isize;
pub(crate) type HMENU = isize;
pub(crate) type HHOOK = isize;
pub(crate) type HWINEVENTHOOK = isize;
pub(crate) type HDC = isize;
pub(crate) type HBITMAP = isize;
pub(crate) type HGDIOBJ = isize;
pub(crate) type HMONITOR = isize;
pub(crate) type HKEY = isize;
pub(crate) type WNDPROC = Option<unsafe extern "system" fn(HWND, u32, usize, isize) -> isize>;
pub(crate) type HOOKPROC = Option<unsafe extern "system" fn(i32, usize, isize) -> isize>;
pub(crate) type WNDENUMPROC = Option<unsafe extern "system" fn(HWND, isize) -> i32>;
pub(crate) type WINEVENTPROC = Option<unsafe extern "system" fn(HWINEVENTHOOK, u32, HWND, i32, i32, u32, u32)>;

pub(crate) const MUTEX_NAME: &str = "TopHop_SingleInstance_7E4A2D19";
pub(crate) const PANEL_CLASS: &str = "TopHopPanelClass_v2";
pub(crate) const OSD_CLASS: &str = "TopHopOsdClass_v2";
pub(crate) const STARTUP_REG_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
pub(crate) const STARTUP_VALUE_NAME: &str = "TopHop";

pub(crate) const ERROR_ALREADY_EXISTS: u32 = 183;
pub(crate) const ASFW_ANY: u32 = 0xFFFF_FFFF;
pub(crate) const CS_HREDRAW: u32 = 0x0002;
pub(crate) const CS_VREDRAW: u32 = 0x0001;

pub(crate) const WS_POPUP: u32 = 0x8000_0000;
pub(crate) const WS_CHILD: u32 = 0x4000_0000;
pub(crate) const WS_MINIMIZE: u32 = 0x2000_0000;
pub(crate) const WS_DISABLED: u32 = 0x0800_0000;
pub(crate) const WS_MAXIMIZE: u32 = 0x0100_0000;
pub(crate) const WS_THICKFRAME: u32 = 0x0004_0000;

pub(crate) const WS_EX_TOPMOST: u32 = 0x0000_0008;
pub(crate) const WS_EX_TRANSPARENT: u32 = 0x0000_0020;
pub(crate) const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub(crate) const WS_EX_APPWINDOW: u32 = 0x0004_0000;
pub(crate) const WS_EX_LAYERED: u32 = 0x0008_0000;
pub(crate) const WS_EX_NOACTIVATE: u32 = 0x0800_0000;

pub(crate) const GWL_STYLE: i32 = -16;
pub(crate) const GWL_EXSTYLE: i32 = -20;
pub(crate) const GW_OWNER: u32 = 4;
pub(crate) const HWND_TOPMOST: HWND = -1;
pub(crate) const HWND_NOTOPMOST: HWND = -2;

pub(crate) const SW_HIDE: i32 = 0;
pub(crate) const SW_SHOWNORMAL: i32 = 1;
pub(crate) const SW_SHOWMINIMIZED: u32 = 2;
pub(crate) const SW_SHOWMAXIMIZED: i32 = 3;
pub(crate) const SW_SHOWNOACTIVATE: i32 = 4;
pub(crate) const SW_SHOW: i32 = 5;
pub(crate) const SW_MINIMIZE: u32 = 6;
pub(crate) const SW_SHOWMINNOACTIVE: u32 = 7;
pub(crate) const SW_RESTORE: i32 = 9;
pub(crate) const SW_FORCEMINIMIZE: u32 = 11;

pub(crate) const SWP_NOSIZE: u32 = 0x0001;
pub(crate) const SWP_NOMOVE: u32 = 0x0002;
pub(crate) const SWP_NOZORDER: u32 = 0x0004;
pub(crate) const SWP_NOACTIVATE: u32 = 0x0010;
pub(crate) const SWP_FRAMECHANGED: u32 = 0x0020;
pub(crate) const SWP_NOOWNERZORDER: u32 = 0x0200;
pub(crate) const SWP_TOPMOST_FLAGS: u32 = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;

pub(crate) const GA_ROOT: u32 = 2;
pub(crate) const WPF_RESTORETOMAXIMIZED: u32 = 0x0002;
pub(crate) const MONITOR_DEFAULTTOPRIMARY: u32 = 1;
pub(crate) const MONITOR_DEFAULTTONEAREST: u32 = 2;

pub(crate) const DWMWA_EXTENDED_FRAME_BOUNDS: u32 = 9;
pub(crate) const DWMWA_CLOAKED: u32 = 14;

pub(crate) const EVENT_SYSTEM_FOREGROUND: u32 = 0x0003;
pub(crate) const WINEVENT_OUTOFCONTEXT: u32 = 0x0000;
pub(crate) const WINEVENT_SKIPOWNPROCESS: u32 = 0x0002;

pub(crate) const WH_KEYBOARD_LL: i32 = 13;
pub(crate) const LLKHF_EXTENDED: u32 = 0x0000_0001;
pub(crate) const LLKHF_INJECTED: u32 = 0x0000_0010;

pub(crate) const VK_BACK: usize = 0x08;
pub(crate) const VK_RETURN: usize = 0x0D;
pub(crate) const VK_SHIFT: i32 = 0x10;
pub(crate) const VK_CONTROL: i32 = 0x11;
pub(crate) const VK_MENU: i32 = 0x12;
pub(crate) const VK_ESCAPE: usize = 0x1B;
pub(crate) const VK_END: usize = 0x23;
pub(crate) const VK_HOME: usize = 0x24;
pub(crate) const VK_LEFT: usize = 0x25;
pub(crate) const VK_RIGHT: usize = 0x27;
pub(crate) const VK_DELETE: usize = 0x2E;
pub(crate) const VK_KEY_A: usize = 0x41;
pub(crate) const VK_KEY_V: usize = 0x56;
pub(crate) const VK_F4: usize = 0x73;
pub(crate) const VK_LSHIFT: i32 = 0xA0;
pub(crate) const VK_RSHIFT: i32 = 0xA1;
pub(crate) const VK_LCONTROL: i32 = 0xA2;
pub(crate) const VK_RCONTROL: i32 = 0xA3;
pub(crate) const VK_LMENU: i32 = 0xA4;
pub(crate) const VK_RMENU: i32 = 0xA5;
pub(crate) const VK_LWIN: i32 = 0x5B;
pub(crate) const VK_RWIN: i32 = 0x5C;
pub(crate) const VK_OEM_3: i32 = 0xC0;
pub(crate) const SC_TILDE: u32 = 0x29;

pub(crate) const CF_UNICODETEXT: u32 = 13;

pub(crate) const WM_NULL: u32 = 0x0000;
pub(crate) const WM_DESTROY: u32 = 0x0002;
pub(crate) const WM_ACTIVATE: u32 = 0x0006;
pub(crate) const WM_CLOSE: u32 = 0x0010;
pub(crate) const WM_ENDSESSION: u32 = 0x0016;
pub(crate) const WM_SETCURSOR: u32 = 0x0020;
pub(crate) const WM_KEYDOWN: u32 = 0x0100;
pub(crate) const WM_KEYUP: u32 = 0x0101;
pub(crate) const WM_CHAR: u32 = 0x0102;
pub(crate) const WM_SYSKEYDOWN: u32 = 0x0104;
pub(crate) const WM_SYSKEYUP: u32 = 0x0105;
pub(crate) const WM_TIMER: u32 = 0x0113;
pub(crate) const WM_MOUSEMOVE: u32 = 0x0200;
pub(crate) const WM_LBUTTONDOWN: u32 = 0x0201;
pub(crate) const WM_LBUTTONUP: u32 = 0x0202;
pub(crate) const WM_RBUTTONUP: u32 = 0x0205;
pub(crate) const WM_CAPTURECHANGED: u32 = 0x0215;
pub(crate) const WM_MOUSELEAVE: u32 = 0x02A3;
pub(crate) const WM_DPICHANGED: u32 = 0x02E0;

pub(crate) const WM_APP_TRAY: u32 = 0x8001;
pub(crate) const WM_APP_SHOW_PANEL: u32 = 0x8002;
pub(crate) const WM_APP_TOGGLE_PIN: u32 = 0x8003;
pub(crate) const WM_APP_CYCLE: u32 = 0x8004;
pub(crate) const WM_APP_RESET: u32 = 0x8005;
pub(crate) const WM_APP_TOGGLE_TOPMOST: u32 = 0x8006;
pub(crate) const WM_APP_PROMPT_AWAKE: u32 = 0x8007;

pub(crate) const NIM_ADD: u32 = 0x0000_0000;
pub(crate) const NIM_MODIFY: u32 = 0x0000_0001;
pub(crate) const NIM_DELETE: u32 = 0x0000_0002;
pub(crate) const NIF_MESSAGE: u32 = 0x0000_0001;
pub(crate) const NIF_ICON: u32 = 0x0000_0002;
pub(crate) const NIF_TIP: u32 = 0x0000_0004;

pub(crate) const MF_STRING: u32 = 0x0000_0000;
pub(crate) const MF_GRAYED: u32 = 0x0000_0001;
pub(crate) const MF_CHECKED: u32 = 0x0000_0008;
pub(crate) const MF_POPUP: u32 = 0x0000_0010;
pub(crate) const MF_SEPARATOR: u32 = 0x0000_0800;
pub(crate) const TPM_RIGHTBUTTON: u32 = 0x0002;
pub(crate) const TPM_NONOTIFY: u32 = 0x0080;
pub(crate) const TPM_RETURNCMD: u32 = 0x0100;

pub(crate) const IDC_ARROW: *const u16 = 32512 as *const u16;
pub(crate) const IDC_IBEAM: *const u16 = 32513 as *const u16;
pub(crate) const IDC_HAND: *const u16 = 32649 as *const u16;
pub(crate) const TME_LEAVE: u32 = 0x0000_0002;

pub(crate) const BI_RGB: u32 = 0;
pub(crate) const DIB_RGB_COLORS: u32 = 0;
pub(crate) const ULW_ALPHA: u32 = 0x0000_0002;
pub(crate) const AC_SRC_OVER: u8 = 0;
pub(crate) const AC_SRC_ALPHA: u8 = 1;

pub(crate) const HKEY_CURRENT_USER: HKEY = 0x8000_0001u32 as i32 as isize;
pub(crate) const KEY_READ: u32 = 0x0002_0019;
pub(crate) const KEY_WRITE: u32 = 0x0002_0006;
pub(crate) const REG_SZ: u32 = 1;

pub(crate) const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E_200B;
pub(crate) const SMOOTHING_MODE_ANTIALIAS: i32 = 4;
pub(crate) const TEXT_HINT_ANTIALIAS: i32 = 4;
pub(crate) const UNIT_PIXEL: i32 = 2;
pub(crate) const FONT_STYLE_REGULAR: i32 = 0;
pub(crate) const FONT_STYLE_BOLD: i32 = 1;
pub(crate) const ALIGN_NEAR: i32 = 0;
pub(crate) const ALIGN_CENTER: i32 = 1;
pub(crate) const ALIGN_FAR: i32 = 2;
pub(crate) const TRIMMING_ELLIPSIS_CHAR: i32 = 3;
pub(crate) const FORMAT_FLAG_NOWRAP: i32 = 0x1000;

pub(crate) const TIMER_OSD_HOLD: usize = 1;
pub(crate) const TIMER_OSD_FADE: usize = 2;
pub(crate) const TIMER_AWAKE_TICK: usize = 3;
pub(crate) const TIMER_CARET_BLINK: usize = 4;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct POINT {
    pub(crate) x: i32,
    pub(crate) y: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct SIZE {
    pub(crate) cx: i32,
    pub(crate) cy: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct RECT {
    pub(crate) left: i32,
    pub(crate) top: i32,
    pub(crate) right: i32,
    pub(crate) bottom: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct RectF {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) w: f32,
    pub(crate) h: f32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct GUID {
    pub(crate) data1: u32,
    pub(crate) data2: u16,
    pub(crate) data3: u16,
    pub(crate) data4: [u8; 8],
}

#[repr(C)]
pub(crate) struct MSG {
    pub(crate) hwnd: HWND,
    pub(crate) message: u32,
    pub(crate) wparam: usize,
    pub(crate) lparam: isize,
    pub(crate) time: u32,
    pub(crate) pt: POINT,
}

#[repr(C)]
pub(crate) struct WNDCLASSEXW {
    pub(crate) cb_size: u32,
    pub(crate) style: u32,
    pub(crate) lpfn_wnd_proc: WNDPROC,
    pub(crate) cb_cls_extra: i32,
    pub(crate) cb_wnd_extra: i32,
    pub(crate) h_instance: HINSTANCE,
    pub(crate) h_icon: HICON,
    pub(crate) h_cursor: HCURSOR,
    pub(crate) h_br_background: HBRUSH,
    pub(crate) lpsz_menu_name: *const u16,
    pub(crate) lpsz_class_name: *const u16,
    pub(crate) h_icon_sm: HICON,
}

#[repr(C)]
pub(crate) struct KBDLLHOOKSTRUCT {
    pub(crate) vk_code: u32,
    pub(crate) scan_code: u32,
    pub(crate) flags: u32,
    pub(crate) time: u32,
    pub(crate) dw_extra_info: usize,
}

#[repr(C)]
pub(crate) struct WINDOWPLACEMENT {
    pub(crate) length: u32,
    pub(crate) flags: u32,
    pub(crate) show_cmd: u32,
    pub(crate) pt_min_position: POINT,
    pub(crate) pt_max_position: POINT,
    pub(crate) rc_normal_position: RECT,
}

#[repr(C)]
pub(crate) struct MONITORINFO {
    pub(crate) cb_size: u32,
    pub(crate) rc_monitor: RECT,
    pub(crate) rc_work: RECT,
    pub(crate) dw_flags: u32,
}

#[repr(C)]
pub(crate) struct NOTIFYICONDATAW {
    pub(crate) cb_size: u32,
    pub(crate) hwnd: HWND,
    pub(crate) u_id: u32,
    pub(crate) u_flags: u32,
    pub(crate) u_callback_message: u32,
    pub(crate) h_icon: HICON,
    pub(crate) sz_tip: [u16; 128],
    pub(crate) dw_state: u32,
    pub(crate) dw_state_mask: u32,
    pub(crate) sz_info: [u16; 256],
    pub(crate) u_timeout_or_version: u32,
    pub(crate) sz_info_title: [u16; 64],
    pub(crate) dw_info_flags: u32,
    pub(crate) guid_item: GUID,
    pub(crate) h_balloon_icon: HICON,
}

#[repr(C)]
pub(crate) struct BITMAPINFOHEADER {
    pub(crate) bi_size: u32,
    pub(crate) bi_width: i32,
    pub(crate) bi_height: i32,
    pub(crate) bi_planes: u16,
    pub(crate) bi_bit_count: u16,
    pub(crate) bi_compression: u32,
    pub(crate) bi_size_image: u32,
    pub(crate) bi_x_pels_per_meter: i32,
    pub(crate) bi_y_pels_per_meter: i32,
    pub(crate) bi_clr_used: u32,
    pub(crate) bi_clr_important: u32,
}

#[repr(C)]
pub(crate) struct BITMAPINFO {
    pub(crate) bmi_header: BITMAPINFOHEADER,
    pub(crate) bmi_colors: [u32; 1],
}

#[repr(C)]
pub(crate) struct BLENDFUNCTION {
    pub(crate) blend_op: u8,
    pub(crate) blend_flags: u8,
    pub(crate) source_constant_alpha: u8,
    pub(crate) alpha_format: u8,
}

#[repr(C)]
pub(crate) struct TRACKMOUSEEVENT {
    pub(crate) cb_size: u32,
    pub(crate) dw_flags: u32,
    pub(crate) hwnd_track: HWND,
    pub(crate) dw_hover_time: u32,
}

#[repr(C)]
pub(crate) struct GdiplusStartupInput {
    pub(crate) gdiplus_version: u32,
    pub(crate) debug_event_callback: *mut c_void,
    pub(crate) suppress_background_thread: i32,
    pub(crate) suppress_external_codecs: i32,
}

#[link(name = "kernel32")]
extern "system" {
    pub(crate) fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    pub(crate) fn GetProcAddress(hmodule: HINSTANCE, name: *const u8) -> *const c_void;
    pub(crate) fn CreateMutexW(attrs: *mut c_void, initial_owner: i32, name: *const u16) -> isize;
    pub(crate) fn CloseHandle(handle: isize) -> i32;
    pub(crate) fn GetLastError() -> u32;
    pub(crate) fn GetCurrentThreadId() -> u32;
    pub(crate) fn GetCurrentProcessId() -> u32;
    pub(crate) fn GetTickCount64() -> u64;
    pub(crate) fn GlobalLock(hmem: isize) -> *const c_void;
    pub(crate) fn GlobalUnlock(hmem: isize) -> i32;
}

#[link(name = "dwmapi")]
extern "system" {
    pub(crate) fn DwmGetWindowAttribute(
        hwnd: HWND,
        dw_attribute: u32,
        pv_attribute: *mut c_void,
        cb_attribute: u32,
    ) -> i32;
}

#[link(name = "user32")]
extern "system" {
    pub(crate) fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    pub(crate) fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: HMENU,
        instance: HINSTANCE,
        param: *mut c_void,
    ) -> HWND;
    pub(crate) fn DestroyWindow(hwnd: HWND) -> i32;
    pub(crate) fn DefWindowProcW(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize;
    pub(crate) fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> i32;
    pub(crate) fn TranslateMessage(msg: *const MSG) -> i32;
    pub(crate) fn DispatchMessageW(msg: *const MSG) -> isize;
    pub(crate) fn PostQuitMessage(code: i32);
    pub(crate) fn PostMessageW(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> i32;
    pub(crate) fn FindWindowW(class_name: *const u16, window_name: *const u16) -> HWND;
    pub(crate) fn AllowSetForegroundWindow(dw_process_id: u32) -> i32;
    pub(crate) fn RegisterWindowMessageW(msg: *const u16) -> u32;
    pub(crate) fn EnumWindows(lp_enum_func: WNDENUMPROC, lparam: isize) -> i32;
    pub(crate) fn ShowWindow(hwnd: HWND, cmd: i32) -> i32;
    pub(crate) fn IsWindowVisible(hwnd: HWND) -> i32;
    pub(crate) fn IsWindow(hwnd: HWND) -> i32;
    pub(crate) fn IsIconic(hwnd: HWND) -> i32;
    pub(crate) fn IsZoomed(hwnd: HWND) -> i32;
    pub(crate) fn GetForegroundWindow() -> HWND;
    pub(crate) fn SetForegroundWindow(hwnd: HWND) -> i32;
    pub(crate) fn SetFocus(hwnd: HWND) -> HWND;
    pub(crate) fn BringWindowToTop(hwnd: HWND) -> i32;
    pub(crate) fn GetAncestor(hwnd: HWND, flags: u32) -> HWND;
    pub(crate) fn GetWindow(hwnd: HWND, cmd: u32) -> HWND;
    pub(crate) fn GetWindowTextLengthW(hwnd: HWND) -> i32;
    pub(crate) fn GetWindowTextW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    pub(crate) fn GetClassNameW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    pub(crate) fn GetWindowLongW(hwnd: HWND, index: i32) -> i32;
    pub(crate) fn GetWindowLongPtrW(hwnd: HWND, index: i32) -> isize;
    pub(crate) fn SetWindowPos(hwnd: HWND, insert_after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    pub(crate) fn GetWindowRect(hwnd: HWND, rect: *mut RECT) -> i32;
    pub(crate) fn GetWindowPlacement(hwnd: HWND, wp: *mut WINDOWPLACEMENT) -> i32;
    pub(crate) fn GetWindowThreadProcessId(hwnd: HWND, pid: *mut u32) -> u32;
    pub(crate) fn AttachThreadInput(attach: u32, attach_to: u32, f_attach: i32) -> i32;
    pub(crate) fn GetAsyncKeyState(vkey: i32) -> i16;
    pub(crate) fn keybd_event(bvk: u8, bscan: u8, flags: u32, extra: usize);
    pub(crate) fn SetWindowsHookExW(id_hook: i32, lpfn: HOOKPROC, hmod: HINSTANCE, thread_id: u32) -> HHOOK;
    pub(crate) fn UnhookWindowsHookEx(hhk: HHOOK) -> i32;
    pub(crate) fn CallNextHookEx(hhk: HHOOK, code: i32, wparam: usize, lparam: isize) -> isize;
    pub(crate) fn SetWinEventHook(
        event_min: u32,
        event_max: u32,
        hmod_win_event_proc: HINSTANCE,
        lpfn_win_event_proc: WINEVENTPROC,
        id_process: u32,
        id_thread: u32,
        dw_flags: u32,
    ) -> HWINEVENTHOOK;
    pub(crate) fn UnhookWinEvent(h_win_event_hook: HWINEVENTHOOK) -> i32;
    pub(crate) fn GetCursorPos(pt: *mut POINT) -> i32;
    pub(crate) fn LoadCursorW(instance: HINSTANCE, name: *const u16) -> HCURSOR;
    pub(crate) fn SetCursor(cursor: HCURSOR) -> HCURSOR;
    pub(crate) fn SetCapture(hwnd: HWND) -> HWND;
    pub(crate) fn ReleaseCapture() -> i32;
    pub(crate) fn TrackMouseEvent(tme: *mut TRACKMOUSEEVENT) -> i32;
    pub(crate) fn CreatePopupMenu() -> HMENU;
    pub(crate) fn AppendMenuW(hmenu: HMENU, flags: u32, id: usize, item: *const u16) -> i32;
    pub(crate) fn TrackPopupMenu(hmenu: HMENU, flags: u32, x: i32, y: i32, reserved: i32, hwnd: HWND, rect: *const RECT) -> i32;
    pub(crate) fn DestroyMenu(hmenu: HMENU) -> i32;
    pub(crate) fn MonitorFromWindow(hwnd: HWND, flags: u32) -> HMONITOR;
    pub(crate) fn MonitorFromPoint(pt: POINT, flags: u32) -> HMONITOR;
    pub(crate) fn GetMonitorInfoW(hmon: HMONITOR, info: *mut MONITORINFO) -> i32;
    pub(crate) fn SetTimer(hwnd: HWND, id: usize, elapse: u32, func: *const c_void) -> usize;
    pub(crate) fn KillTimer(hwnd: HWND, id: usize) -> i32;
    pub(crate) fn GetDC(hwnd: HWND) -> HDC;
    pub(crate) fn ReleaseDC(hwnd: HWND, hdc: HDC) -> i32;
    pub(crate) fn UpdateLayeredWindow(
        hwnd: HWND,
        hdc_dst: HDC,
        ppt_dst: *const POINT,
        psize: *const SIZE,
        hdc_src: HDC,
        ppt_src: *const POINT,
        cr_key: u32,
        pblend: *const BLENDFUNCTION,
        dw_flags: u32,
    ) -> i32;
    pub(crate) fn DestroyIcon(hicon: HICON) -> i32;
    pub(crate) fn SetProcessDPIAware() -> i32;
    pub(crate) fn OpenClipboard(hwnd: HWND) -> i32;
    pub(crate) fn GetClipboardData(format: u32) -> isize;
    pub(crate) fn CloseClipboard() -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub(crate) fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub(crate) fn DeleteDC(hdc: HDC) -> i32;
    pub(crate) fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: u32,
        ppv_bits: *mut *mut c_void,
        h_section: isize,
        offset: u32,
    ) -> HBITMAP;
    pub(crate) fn SelectObject(hdc: HDC, obj: HGDIOBJ) -> HGDIOBJ;
    pub(crate) fn DeleteObject(obj: HGDIOBJ) -> i32;
    pub(crate) fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    pub(crate) fn Shell_NotifyIconW(message: u32, data: *const NOTIFYICONDATAW) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    pub(crate) fn RegOpenKeyExW(hkey: HKEY, subkey: *const u16, opts: u32, sam: u32, result: *mut HKEY) -> i32;
    pub(crate) fn RegCreateKeyExW(
        hkey: HKEY,
        subkey: *const u16,
        reserved: u32,
        class: *const u16,
        opts: u32,
        sam: u32,
        sec: *const c_void,
        result: *mut HKEY,
        disp: *mut u32,
    ) -> i32;
    pub(crate) fn RegQueryValueExW(
        hkey: HKEY,
        val_name: *const u16,
        reserved: *mut u32,
        reg_type: *mut u32,
        data: *mut u8,
        data_len: *mut u32,
    ) -> i32;
    pub(crate) fn RegSetValueExW(
        hkey: HKEY,
        val_name: *const u16,
        reserved: u32,
        reg_type: u32,
        data: *const u8,
        data_len: u32,
    ) -> i32;
    pub(crate) fn RegDeleteValueW(hkey: HKEY, val_name: *const u16) -> i32;
    pub(crate) fn RegCloseKey(hkey: HKEY) -> i32;
}

#[link(name = "gdiplus")]
extern "system" {
    pub(crate) fn GdiplusStartup(token: *mut usize, input: *const GdiplusStartupInput, output: *mut c_void) -> i32;
    pub(crate) fn GdiplusShutdown(token: usize);
    pub(crate) fn GdipCreateBitmapFromScan0(
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        scan0: *mut u8,
        bitmap: *mut *mut c_void,
    ) -> i32;
    pub(crate) fn GdipGetImageGraphicsContext(image: *mut c_void, graphics: *mut *mut c_void) -> i32;
    pub(crate) fn GdipDeleteGraphics(graphics: *mut c_void) -> i32;
    pub(crate) fn GdipDisposeImage(image: *mut c_void) -> i32;
    pub(crate) fn GdipCreateHICONFromBitmap(bitmap: *mut c_void, hicon: *mut HICON) -> i32;
    pub(crate) fn GdipSetSmoothingMode(graphics: *mut c_void, mode: i32) -> i32;
    pub(crate) fn GdipSetTextRenderingHint(graphics: *mut c_void, mode: i32) -> i32;
    pub(crate) fn GdipGraphicsClear(graphics: *mut c_void, color: u32) -> i32;
    pub(crate) fn GdipCreateSolidFill(color: u32, brush: *mut *mut c_void) -> i32;
    pub(crate) fn GdipDeleteBrush(brush: *mut c_void) -> i32;
    pub(crate) fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut *mut c_void) -> i32;
    pub(crate) fn GdipDeletePen(pen: *mut c_void) -> i32;
    pub(crate) fn GdipCreatePath(brush_mode: i32, path: *mut *mut c_void) -> i32;
    pub(crate) fn GdipDeletePath(path: *mut c_void) -> i32;
    pub(crate) fn GdipAddPathArc(path: *mut c_void, x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32) -> i32;
    pub(crate) fn GdipClosePathFigure(path: *mut c_void) -> i32;
    pub(crate) fn GdipFillPath(graphics: *mut c_void, brush: *mut c_void, path: *mut c_void) -> i32;
    pub(crate) fn GdipDrawPath(graphics: *mut c_void, pen: *mut c_void, path: *mut c_void) -> i32;
    pub(crate) fn GdipFillEllipse(graphics: *mut c_void, brush: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
    pub(crate) fn GdipDrawLine(graphics: *mut c_void, pen: *mut c_void, x1: f32, y1: f32, x2: f32, y2: f32) -> i32;
    pub(crate) fn GdipCreateFontFamilyFromName(name: *const u16, col: *mut c_void, family: *mut *mut c_void) -> i32;
    pub(crate) fn GdipDeleteFontFamily(family: *mut c_void) -> i32;
    pub(crate) fn GdipCreateFont(family: *const c_void, em_size: f32, style: i32, unit: i32, font: *mut *mut c_void) -> i32;
    pub(crate) fn GdipDeleteFont(font: *mut c_void) -> i32;
    pub(crate) fn GdipCreateStringFormat(attrs: i32, lang: u16, fmt: *mut *mut c_void) -> i32;
    pub(crate) fn GdipStringFormatGetGenericTypographic(fmt: *mut *mut c_void) -> i32;
    pub(crate) fn GdipCloneStringFormat(fmt: *const c_void, new_fmt: *mut *mut c_void) -> i32;
    pub(crate) fn GdipDeleteStringFormat(fmt: *mut c_void) -> i32;
    pub(crate) fn GdipSetStringFormatAlign(fmt: *mut c_void, align: i32) -> i32;
    pub(crate) fn GdipSetStringFormatLineAlign(fmt: *mut c_void, align: i32) -> i32;
    pub(crate) fn GdipSetStringFormatTrimming(fmt: *mut c_void, trimming: i32) -> i32;
    pub(crate) fn GdipSetStringFormatFlags(fmt: *mut c_void, flags: i32) -> i32;
    pub(crate) fn GdipDrawString(
        graphics: *mut c_void,
        s: *const u16,
        len: i32,
        font: *const c_void,
        layout: *const RectF,
        fmt: *const c_void,
        brush: *const c_void,
    ) -> i32;
    pub(crate) fn GdipMeasureString(
        graphics: *mut c_void,
        s: *const u16,
        len: i32,
        font: *const c_void,
        layout: *const RectF,
        fmt: *const c_void,
        bounds: *mut RectF,
        chars: *mut i32,
        lines: *mut i32,
    ) -> i32;
}

pub(crate) fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub(crate) fn is_async_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

pub(crate) fn suppress_start_menu() {
    unsafe {
        keybd_event(0xFF, 0, 0, 0);
        keybd_event(0xFF, 0, 0x0002, 0);
    }
}

pub(crate) fn enable_dpi_awareness() {
    unsafe {
        let user32 = GetModuleHandleW(to_wide("user32.dll").as_ptr());
        if user32 != 0 {
            let proc = GetProcAddress(user32, b"SetProcessDpiAwarenessContext\0".as_ptr());
            if !proc.is_null() {
                let func: extern "system" fn(isize) -> i32 = std::mem::transmute(proc);
                if func(-4) != 0 {
                    return;
                }
            }
        }
        SetProcessDPIAware();
    }
}

pub(crate) fn get_dpi_scale_for_hwnd(hwnd: HWND) -> f32 {
    unsafe {
        let user32 = GetModuleHandleW(to_wide("user32.dll").as_ptr());
        if user32 != 0 && hwnd != 0 {
            let proc = GetProcAddress(user32, b"GetDpiForWindow\0".as_ptr());
            if !proc.is_null() {
                let func: extern "system" fn(HWND) -> u32 = std::mem::transmute(proc);
                let dpi = func(hwnd);
                if dpi >= 96 {
                    return dpi as f32 / 96.0;
                }
            }
        }
        let hdc = GetDC(0);
        let dpi = if hdc != 0 {
            let d = GetDeviceCaps(hdc, 88);
            ReleaseDC(0, hdc);
            d
        } else {
            96
        };
        (dpi.max(96) as f32) / 96.0
    }
}

pub(crate) fn is_startup_enabled() -> bool {
    unsafe {
        let subkey = to_wide(STARTUP_REG_PATH);
        let val_name = to_wide(STARTUP_VALUE_NAME);
        let mut hkey: HKEY = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) == 0 {
            let mut reg_type: u32 = 0;
            let mut len: u32 = 0;
            let ok = RegQueryValueExW(hkey, val_name.as_ptr(), null_mut(), &mut reg_type, null_mut(), &mut len) == 0
                && len > 2;
            RegCloseKey(hkey);
            if ok {
                return true;
            }
        }
    }
    false
}

pub(crate) fn set_startup_enabled(enable: bool) {
    if let Ok(appdata) = std::env::var("APPDATA") {
        let legacy = std::path::PathBuf::from(appdata)
            .join("Microsoft\\Windows\\Start Menu\\Programs\\Startup\\Window Switcher.lnk");
        let _ = std::fs::remove_file(legacy);
    }

    unsafe {
        let subkey = to_wide(STARTUP_REG_PATH);
        let val_name = to_wide(STARTUP_VALUE_NAME);
        let old_name = to_wide("Window Switcher");
        let mut hkey: HKEY = 0;
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            null(),
            0,
            KEY_WRITE,
            null(),
            &mut hkey,
            null_mut(),
        ) == 0
        {
            RegDeleteValueW(hkey, old_name.as_ptr());
            if enable {
                if let Ok(exe) = std::env::current_exe() {
                    let cmd = format!("\"{}\" --silent", exe.display());
                    let wide = to_wide(&cmd);
                    RegSetValueExW(
                        hkey,
                        val_name.as_ptr(),
                        0,
                        REG_SZ,
                        wide.as_ptr() as *const u8,
                        (wide.len() * 2) as u32,
                    );
                }
            } else {
                RegDeleteValueW(hkey, val_name.as_ptr());
            }
            RegCloseKey(hkey);
        }
    }
}

pub(crate) fn read_clipboard_text(hwnd: HWND) -> Option<String> {
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return None;
        }
        let mut out = None;
        let hdata = GetClipboardData(CF_UNICODETEXT);
        if hdata != 0 {
            let ptr = GlobalLock(hdata) as *const u16;
            if !ptr.is_null() {
                let mut len = 0usize;
                while len < 64 && *ptr.add(len) != 0 {
                    len += 1;
                }
                let slice = std::slice::from_raw_parts(ptr, len);
                out = Some(String::from_utf16_lossy(slice));
                GlobalUnlock(hdata);
            }
        }
        CloseClipboard();
        out
    }
}

pub(crate) fn is_window_topmost(hwnd: HWND) -> bool {
    unsafe {
        if hwnd == 0 || IsWindow(hwnd) == 0 {
            return false;
        }
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        (ex & WS_EX_TOPMOST) != 0
    }
}

pub(crate) fn is_window_cloaked(hwnd: HWND) -> bool {
    unsafe {
        let mut cloaked: u32 = 0;
        let hr = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut c_void,
            size_of::<u32>() as u32,
        );
        hr >= 0 && cloaked != 0
    }
}

pub(crate) fn is_shell_or_ignored_class(cls: &str) -> bool {
    matches!(
        cls,
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "DV2ControlHost"
            | "SysShadow"
            | "Windows.UI.Core.CoreWindow"
            | "NotifyIconOverflowWindow"
            | "TaskListThumbnailWnd"
            | "TopLevelWindowForOverflowXamlIsland"
            | "Xaml_WindowedPopupClass"
            | "ForegroundStaging"
            | "MultitaskingViewFrame"
            | "ApplicationManager_DesktopShellWindow"
    )
}

pub(crate) fn is_valid_user_window(hwnd: HWND, panel_hwnd: HWND, osd_hwnd: HWND) -> bool {
    unsafe {
        if hwnd == 0 || IsWindow(hwnd) == 0 || IsWindowVisible(hwnd) == 0 {
            return false;
        }
        if (panel_hwnd != 0 && hwnd == panel_hwnd) || (osd_hwnd != 0 && hwnd == osd_hwnd) {
            return false;
        }

        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == GetCurrentProcessId() {
            return false;
        }

        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        if (style & WS_CHILD) != 0 || (style & WS_DISABLED) != 0 {
            return false;
        }

        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if (ex_style & WS_EX_TOOLWINDOW) != 0 || (ex_style & WS_EX_NOACTIVATE) != 0 {
            return false;
        }

        if GetWindow(hwnd, GW_OWNER) != 0 && (ex_style & WS_EX_APPWINDOW) == 0 {
            return false;
        }

        if is_window_cloaked(hwnd) {
            return false;
        }

        let title_len = GetWindowTextLengthW(hwnd);
        if title_len <= 0 {
            return false;
        }

        let mut tbuf = [0u16; 64];
        let copied = GetWindowTextW(hwnd, tbuf.as_mut_ptr(), tbuf.len() as i32);
        if copied <= 0 {
            return false;
        }
        let title_probe = String::from_utf16_lossy(&tbuf[..copied as usize]);
        if title_probe.trim().is_empty() || title_probe == "Program Manager" {
            return false;
        }

        let mut cbuf = [0u16; 128];
        let clen = GetClassNameW(hwnd, cbuf.as_mut_ptr(), cbuf.len() as i32);
        if clen > 0 {
            let cls = String::from_utf16_lossy(&cbuf[..clen as usize]);
            if is_shell_or_ignored_class(&cls) {
                return false;
            }
        }

        true
    }
}

pub(crate) fn get_valid_active_window(panel_hwnd: HWND, osd_hwnd: HWND) -> HWND {
    unsafe {
        let mut fg = GetForegroundWindow();
        if fg == 0 {
            return 0;
        }
        let root = GetAncestor(fg, GA_ROOT);
        if root != 0 {
            fg = root;
        }
        if (panel_hwnd != 0 && fg == panel_hwnd) || (osd_hwnd != 0 && fg == osd_hwnd) {
            return 0;
        }
        let mut buf = [0u16; 128];
        let len = GetClassNameW(fg, buf.as_mut_ptr(), buf.len() as i32);
        if len > 0 {
            let cls = String::from_utf16_lossy(&buf[..len as usize]);
            if is_shell_or_ignored_class(&cls) {
                return 0;
            }
        }
        fg
    }
}

pub(crate) fn get_clean_short_title(hwnd: HWND) -> String {
    unsafe {
        let mut buf = [0u16; 256];
        let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if len <= 0 {
            return "Window".to_string();
        }
        let mut raw = String::from_utf16_lossy(&buf[..len as usize]).trim().to_string();
        if raw.is_empty() {
            return "Window".to_string();
        }
        if raw.to_ascii_lowercase().ends_with(" - file explorer") {
            let new_len = raw.len().saturating_sub(" - File Explorer".len());
            raw = raw[..new_len].trim().to_string();
        }
        if raw.contains('\\') || raw.contains('/') {
            let trimmed = raw.trim_end_matches(|c| c == '\\' || c == '/');
            if let Some(pos) = trimmed.rfind(|c| c == '\\' || c == '/') {
                if pos + 1 < trimmed.len() {
                    raw = trimmed[pos + 1..].to_string();
                }
            }
        } else if raw.contains(" - ") {
            if let Some(last) = raw.split(" - ").filter(|s| !s.trim().is_empty()).last() {
                raw = last.trim().to_string();
            }
        }
        let chars: Vec<char> = raw.chars().collect();
        if chars.len() > 26 {
            let mut s: String = chars[..24].iter().collect();
            s.push('…');
            s
        } else {
            raw
        }
    }
}

pub(crate) fn force_activate_window(target: HWND) {
    unsafe {
        if target == 0 || IsWindow(target) == 0 {
            return;
        }
        if IsIconic(target) != 0 {
            let mut wp: WINDOWPLACEMENT = zeroed();
            wp.length = size_of::<WINDOWPLACEMENT>() as u32;
            if GetWindowPlacement(target, &mut wp) != 0 && (wp.flags & WPF_RESTORETOMAXIMIZED) != 0 {
                ShowWindow(target, SW_SHOWMAXIMIZED);
            } else {
                ShowWindow(target, SW_RESTORE);
            }
        }

        let fore = GetForegroundWindow();
        if fore == target {
            return;
        }

        let fore_thread = if fore != 0 {
            GetWindowThreadProcessId(fore, null_mut())
        } else {
            0
        };
        let target_thread = GetWindowThreadProcessId(target, null_mut());
        let app_thread = GetCurrentThreadId();

        let mut attached_fore = false;
        let mut attached_target = false;

        if fore_thread != 0 && fore_thread != app_thread {
            attached_fore = AttachThreadInput(app_thread, fore_thread, 1) != 0;
        }
        if target_thread != 0 && target_thread != app_thread && target_thread != fore_thread {
            attached_target = AttachThreadInput(app_thread, target_thread, 1) != 0;
        }

        BringWindowToTop(target);
        SetForegroundWindow(target);

        if attached_target {
            AttachThreadInput(app_thread, target_thread, 0);
        }
        if attached_fore {
            AttachThreadInput(app_thread, fore_thread, 0);
        }
    }
}

pub(crate) fn get_window_pid(hwnd: HWND) -> u32 {
    if hwnd == 0 {
        return 0;
    }
    let mut pid: u32 = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
    }
    pid
}