#![windows_subsystem = "windows"]
#![allow(non_snake_case, non_camel_case_types, dead_code)]

mod center_mgr;
mod config;

use std::cell::RefCell;
use std::collections::HashSet;
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};

use config::AppConfig;

type HWND = isize;
type HINSTANCE = isize;
type HICON = isize;
type HCURSOR = isize;
type HBRUSH = isize;
type HMENU = isize;
type HHOOK = isize;
type HDC = isize;
type HBITMAP = isize;
type HGDIOBJ = isize;
type HMONITOR = isize;
type HKEY = isize;
type WNDPROC = Option<unsafe extern "system" fn(HWND, u32, usize, isize) -> isize>;
type HOOKPROC = Option<unsafe extern "system" fn(i32, usize, isize) -> isize>;

const APP_NAME: &str = "TopHop";
const APP_VER_BADGE: &str = "v2.1";
const MUTEX_NAME: &str = "TopHop_SingleInstance_7E4A2D19";
const PANEL_CLASS: &str = "TopHopPanelClass_v2";
const OSD_CLASS: &str = "TopHopOsdClass_v2";
const STARTUP_REG_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const STARTUP_VALUE_NAME: &str = "TopHop";
const MAX_PINNED: usize = 5;

const ERROR_ALREADY_EXISTS: u32 = 183;
const ASFW_ANY: u32 = 0xFFFF_FFFF;
const CS_HREDRAW: u32 = 0x0002;
const CS_VREDRAW: u32 = 0x0001;

const WS_POPUP: u32 = 0x8000_0000;
const WS_EX_TOPMOST: u32 = 0x0000_0008;
const WS_EX_TRANSPARENT: u32 = 0x0000_0020;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const WS_EX_LAYERED: u32 = 0x0008_0000;
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;

const GWL_EXSTYLE: i32 = -20;
const HWND_TOPMOST: HWND = -1;
const HWND_NOTOPMOST: HWND = -2;

const SW_HIDE: i32 = 0;
const SW_SHOWMAXIMIZED: i32 = 3;
const SW_SHOWNOACTIVATE: i32 = 4;
const SW_SHOW: i32 = 5;
const SW_RESTORE: i32 = 9;

const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOACTIVATE: u32 = 0x0010;
const SWP_TOPMOST_FLAGS: u32 = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;

const GA_ROOT: u32 = 2;
const WPF_RESTORETOMAXIMIZED: u32 = 0x0002;
const MONITOR_DEFAULTTONEAREST: u32 = 2;

const WH_KEYBOARD_LL: i32 = 13;
const LLKHF_EXTENDED: u32 = 0x0000_0001;
const LLKHF_INJECTED: u32 = 0x0000_0010;

const VK_SHIFT: i32 = 0x10;
const VK_CONTROL: i32 = 0x11;
const VK_MENU: i32 = 0x12;
const VK_ESCAPE: usize = 0x1B;
const VK_LSHIFT: i32 = 0xA0;
const VK_RSHIFT: i32 = 0xA1;
const VK_LCONTROL: i32 = 0xA2;
const VK_RCONTROL: i32 = 0xA3;
const VK_LMENU: i32 = 0xA4;
const VK_RMENU: i32 = 0xA5;
const VK_LWIN: i32 = 0x5B;
const VK_RWIN: i32 = 0x5C;
const VK_OEM_3: i32 = 0xC0;
const SC_TILDE: u32 = 0x29;

const WM_NULL: u32 = 0x0000;
const WM_DESTROY: u32 = 0x0002;
const WM_ACTIVATE: u32 = 0x0006;
const WM_CLOSE: u32 = 0x0010;
const WM_SETCURSOR: u32 = 0x0020;
const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_SYSKEYDOWN: u32 = 0x0104;
const WM_SYSKEYUP: u32 = 0x0105;
const WM_TIMER: u32 = 0x0113;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_CAPTURECHANGED: u32 = 0x0215;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_DPICHANGED: u32 = 0x02E0;

const WM_APP_TRAY: u32 = 0x8001;
const WM_APP_SHOW_PANEL: u32 = 0x8002;
const WM_APP_TOGGLE_PIN: u32 = 0x8003;
const WM_APP_CYCLE: u32 = 0x8004;
const WM_APP_RESET: u32 = 0x8005;
const WM_APP_TOGGLE_TOPMOST: u32 = 0x8006;

const NIM_ADD: u32 = 0x0000_0000;
const NIM_DELETE: u32 = 0x0000_0002;
const NIF_MESSAGE: u32 = 0x0000_0001;
const NIF_ICON: u32 = 0x0000_0002;
const NIF_TIP: u32 = 0x0000_0004;

const MF_STRING: u32 = 0x0000_0000;
const MF_GRAYED: u32 = 0x0000_0001;
const MF_CHECKED: u32 = 0x0000_0008;
const MF_POPUP: u32 = 0x0000_0010;
const MF_SEPARATOR: u32 = 0x0000_0800;
const TPM_RIGHTBUTTON: u32 = 0x0002;
const TPM_NONOTIFY: u32 = 0x0080;
const TPM_RETURNCMD: u32 = 0x0100;

const CMD_TOGGLE_PANEL: u32 = 1001;
const CMD_CENTER_NOW: u32 = 1002;
const CMD_CASCADE_TOGGLE: u32 = 1003;
const CMD_UNPIN_TOPMOST: u32 = 1004;
const CMD_CLEAR_LIST: u32 = 1005;
const CMD_TOGGLE_STARTUP: u32 = 1006;
const CMD_EXIT: u32 = 1007;

const RATIO_PRESETS: &[(u32, u32)] = &[
    (2001, 60),
    (2002, 70),
    (2003, 75),
    (2004, 80),
    (2005, 85),
    (2006, 90),
];

const IDC_ARROW: *const u16 = 32512 as *const u16;
const IDC_HAND: *const u16 = 32649 as *const u16;
const TME_LEAVE: u32 = 0x0000_0002;

const BI_RGB: u32 = 0;
const DIB_RGB_COLORS: u32 = 0;
const ULW_ALPHA: u32 = 0x0000_0002;
const AC_SRC_OVER: u8 = 0;
const AC_SRC_ALPHA: u8 = 1;

const HKEY_CURRENT_USER: HKEY = 0x8000_0001u32 as i32 as isize;
const KEY_READ: u32 = 0x0002_0019;
const KEY_WRITE: u32 = 0x0002_0006;
const REG_SZ: u32 = 1;

const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E_200B;
const SMOOTHING_MODE_ANTIALIAS: i32 = 4;
const TEXT_HINT_ANTIALIAS: i32 = 4;
const UNIT_PIXEL: i32 = 2;
const FONT_STYLE_REGULAR: i32 = 0;
const FONT_STYLE_BOLD: i32 = 1;
const ALIGN_NEAR: i32 = 0;
const ALIGN_CENTER: i32 = 1;
const TRIMMING_ELLIPSIS_CHAR: i32 = 3;
const FORMAT_FLAG_NOWRAP: i32 = 0x1000;

const TIMER_OSD_HOLD: usize = 1;
const TIMER_OSD_FADE: usize = 2;

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct SIZE {
    cx: i32,
    cy: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct RectF {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct GUID {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: POINT,
}

#[repr(C)]
struct WNDCLASSEXW {
    cb_size: u32,
    style: u32,
    lpfn_wnd_proc: WNDPROC,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: HICON,
    h_cursor: HCURSOR,
    h_br_background: HBRUSH,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: HICON,
}

#[repr(C)]
struct KBDLLHOOKSTRUCT {
    vk_code: u32,
    scan_code: u32,
    flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[repr(C)]
struct WINDOWPLACEMENT {
    length: u32,
    flags: u32,
    show_cmd: u32,
    pt_min_position: POINT,
    pt_max_position: POINT,
    rc_normal_position: RECT,
}

#[repr(C)]
struct MONITORINFO {
    cb_size: u32,
    rc_monitor: RECT,
    rc_work: RECT,
    dw_flags: u32,
}

#[repr(C)]
struct NOTIFYICONDATAW {
    cb_size: u32,
    hwnd: HWND,
    u_id: u32,
    u_flags: u32,
    u_callback_message: u32,
    h_icon: HICON,
    sz_tip: [u16; 128],
    dw_state: u32,
    dw_state_mask: u32,
    sz_info: [u16; 256],
    u_timeout_or_version: u32,
    sz_info_title: [u16; 64],
    dw_info_flags: u32,
    guid_item: GUID,
    h_balloon_icon: HICON,
}

#[repr(C)]
struct BITMAPINFOHEADER {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}

#[repr(C)]
struct BITMAPINFO {
    bmi_header: BITMAPINFOHEADER,
    bmi_colors: [u32; 1],
}

#[repr(C)]
struct BLENDFUNCTION {
    blend_op: u8,
    blend_flags: u8,
    source_constant_alpha: u8,
    alpha_format: u8,
}

#[repr(C)]
struct TRACKMOUSEEVENT {
    cb_size: u32,
    dw_flags: u32,
    hwnd_track: HWND,
    dw_hover_time: u32,
}

#[repr(C)]
struct GdiplusStartupInput {
    gdiplus_version: u32,
    debug_event_callback: *mut c_void,
    suppress_background_thread: i32,
    suppress_external_codecs: i32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    fn GetProcAddress(hmodule: HINSTANCE, name: *const u8) -> *const c_void;
    fn CreateMutexW(attrs: *mut c_void, initial_owner: i32, name: *const u16) -> isize;
    fn CloseHandle(handle: isize) -> i32;
    fn GetLastError() -> u32;
    fn GetCurrentThreadId() -> u32;
    fn GetTickCount64() -> u64;
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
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
    fn DestroyWindow(hwnd: HWND) -> i32;
    fn DefWindowProcW(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const MSG) -> i32;
    fn DispatchMessageW(msg: *const MSG) -> isize;
    fn PostQuitMessage(code: i32);
    fn PostMessageW(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> i32;
    fn FindWindowW(class_name: *const u16, window_name: *const u16) -> HWND;
    fn AllowSetForegroundWindow(dw_process_id: u32) -> i32;
    fn RegisterWindowMessageW(msg: *const u16) -> u32;
    fn ShowWindow(hwnd: HWND, cmd: i32) -> i32;
    fn IsWindowVisible(hwnd: HWND) -> i32;
    fn IsWindow(hwnd: HWND) -> i32;
    fn IsIconic(hwnd: HWND) -> i32;
    fn GetForegroundWindow() -> HWND;
    fn SetForegroundWindow(hwnd: HWND) -> i32;
    fn BringWindowToTop(hwnd: HWND) -> i32;
    fn GetAncestor(hwnd: HWND, flags: u32) -> HWND;
    fn GetWindowTextW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    fn GetClassNameW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    fn GetWindowLongPtrW(hwnd: HWND, index: i32) -> isize;
    fn SetWindowPos(hwnd: HWND, insert_after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn GetWindowRect(hwnd: HWND, rect: *mut RECT) -> i32;
    fn GetWindowPlacement(hwnd: HWND, wp: *mut WINDOWPLACEMENT) -> i32;
    fn GetWindowThreadProcessId(hwnd: HWND, pid: *mut u32) -> u32;
    fn AttachThreadInput(attach: u32, attach_to: u32, f_attach: i32) -> i32;
    fn GetAsyncKeyState(vkey: i32) -> i16;
    fn keybd_event(bvk: u8, bscan: u8, flags: u32, extra: usize);
    fn SetWindowsHookExW(id_hook: i32, lpfn: HOOKPROC, hmod: HINSTANCE, thread_id: u32) -> HHOOK;
    fn UnhookWindowsHookEx(hhk: HHOOK) -> i32;
    fn CallNextHookEx(hhk: HHOOK, code: i32, wparam: usize, lparam: isize) -> isize;
    fn GetCursorPos(pt: *mut POINT) -> i32;
    fn LoadCursorW(instance: HINSTANCE, name: *const u16) -> HCURSOR;
    fn SetCursor(cursor: HCURSOR) -> HCURSOR;
    fn SetCapture(hwnd: HWND) -> HWND;
    fn ReleaseCapture() -> i32;
    fn TrackMouseEvent(tme: *mut TRACKMOUSEEVENT) -> i32;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuW(hmenu: HMENU, flags: u32, id: usize, item: *const u16) -> i32;
    fn TrackPopupMenu(hmenu: HMENU, flags: u32, x: i32, y: i32, reserved: i32, hwnd: HWND, rect: *const RECT) -> i32;
    fn DestroyMenu(hmenu: HMENU) -> i32;
    fn MonitorFromWindow(hwnd: HWND, flags: u32) -> HMONITOR;
    fn MonitorFromPoint(pt: POINT, flags: u32) -> HMONITOR;
    fn GetMonitorInfoW(hmon: HMONITOR, info: *mut MONITORINFO) -> i32;
    fn SetTimer(hwnd: HWND, id: usize, elapse: u32, func: *const c_void) -> usize;
    fn KillTimer(hwnd: HWND, id: usize) -> i32;
    fn GetDC(hwnd: HWND) -> HDC;
    fn ReleaseDC(hwnd: HWND, hdc: HDC) -> i32;
    fn UpdateLayeredWindow(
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
    fn DestroyIcon(hicon: HICON) -> i32;
    fn SetProcessDPIAware() -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn DeleteDC(hdc: HDC) -> i32;
    fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: u32,
        ppv_bits: *mut *mut c_void,
        h_section: isize,
        offset: u32,
    ) -> HBITMAP;
    fn SelectObject(hdc: HDC, obj: HGDIOBJ) -> HGDIOBJ;
    fn DeleteObject(obj: HGDIOBJ) -> i32;
    fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(message: u32, data: *const NOTIFYICONDATAW) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(hkey: HKEY, subkey: *const u16, opts: u32, sam: u32, result: *mut HKEY) -> i32;
    fn RegCreateKeyExW(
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
    fn RegQueryValueExW(
        hkey: HKEY,
        val_name: *const u16,
        reserved: *mut u32,
        reg_type: *mut u32,
        data: *mut u8,
        data_len: *mut u32,
    ) -> i32;
    fn RegSetValueExW(
        hkey: HKEY,
        val_name: *const u16,
        reserved: u32,
        reg_type: u32,
        data: *const u8,
        data_len: u32,
    ) -> i32;
    fn RegDeleteValueW(hkey: HKEY, val_name: *const u16) -> i32;
    fn RegCloseKey(hkey: HKEY) -> i32;
}

#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(token: *mut usize, input: *const GdiplusStartupInput, output: *mut c_void) -> i32;
    fn GdiplusShutdown(token: usize);
    fn GdipCreateBitmapFromScan0(
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        scan0: *mut u8,
        bitmap: *mut *mut c_void,
    ) -> i32;
    fn GdipGetImageGraphicsContext(image: *mut c_void, graphics: *mut *mut c_void) -> i32;
    fn GdipDeleteGraphics(graphics: *mut c_void) -> i32;
    fn GdipDisposeImage(image: *mut c_void) -> i32;
    fn GdipCreateHICONFromBitmap(bitmap: *mut c_void, hicon: *mut HICON) -> i32;
    fn GdipSetSmoothingMode(graphics: *mut c_void, mode: i32) -> i32;
    fn GdipSetTextRenderingHint(graphics: *mut c_void, mode: i32) -> i32;
    fn GdipGraphicsClear(graphics: *mut c_void, color: u32) -> i32;
    fn GdipCreateSolidFill(color: u32, brush: *mut *mut c_void) -> i32;
    fn GdipDeleteBrush(brush: *mut c_void) -> i32;
    fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut *mut c_void) -> i32;
    fn GdipDeletePen(pen: *mut c_void) -> i32;
    fn GdipCreatePath(brush_mode: i32, path: *mut *mut c_void) -> i32;
    fn GdipDeletePath(path: *mut c_void) -> i32;
    fn GdipAddPathArc(path: *mut c_void, x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32) -> i32;
    fn GdipClosePathFigure(path: *mut c_void) -> i32;
    fn GdipFillPath(graphics: *mut c_void, brush: *mut c_void, path: *mut c_void) -> i32;
    fn GdipDrawPath(graphics: *mut c_void, pen: *mut c_void, path: *mut c_void) -> i32;
    fn GdipFillEllipse(graphics: *mut c_void, brush: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipDrawLine(graphics: *mut c_void, pen: *mut c_void, x1: f32, y1: f32, x2: f32, y2: f32) -> i32;
    fn GdipCreateFontFamilyFromName(name: *const u16, col: *mut c_void, family: *mut *mut c_void) -> i32;
    fn GdipDeleteFontFamily(family: *mut c_void) -> i32;
    fn GdipCreateFont(family: *const c_void, em_size: f32, style: i32, unit: i32, font: *mut *mut c_void) -> i32;
    fn GdipDeleteFont(font: *mut c_void) -> i32;
    fn GdipCreateStringFormat(attrs: i32, lang: u16, fmt: *mut *mut c_void) -> i32;
    fn GdipDeleteStringFormat(fmt: *mut c_void) -> i32;
    fn GdipSetStringFormatAlign(fmt: *mut c_void, align: i32) -> i32;
    fn GdipSetStringFormatLineAlign(fmt: *mut c_void, align: i32) -> i32;
    fn GdipSetStringFormatTrimming(fmt: *mut c_void, trimming: i32) -> i32;
    fn GdipSetStringFormatFlags(fmt: *mut c_void, flags: i32) -> i32;
    fn GdipDrawString(
        graphics: *mut c_void,
        s: *const u16,
        len: i32,
        font: *const c_void,
        layout: *const RectF,
        fmt: *const c_void,
        brush: *const c_void,
    ) -> i32;
    fn GdipMeasureString(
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

static PANEL_HWND_GLOBAL: AtomicIsize = AtomicIsize::new(0);
static HOOK_HANDLE_GLOBAL: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_CREATED_MSG: AtomicU32 = AtomicU32::new(0);

#[derive(Clone)]
struct WindowEntry {
    hwnd: HWND,
    title: String,
    is_topmost: bool,
}

#[derive(Clone, PartialEq)]
enum HitAction {
    DragHeader,
    Hide,
    UnpinAllTopMost,
    FocusWindow(HWND),
    ToggleTopMost(HWND),
    RemoveWindow(HWND),
    CenterWindows,
    SetCenterRatio(u32),
    ToggleCenterCascade,
    ToggleStartup,
    ClearAll,
    Exit,
}

#[derive(Clone)]
struct HitRegion {
    rect: RectF,
    action: HitAction,
    interactive: bool,
}

struct OsdState {
    hwnd: HWND,
    badge: String,
    message: String,
    badge_bg: u32,
    badge_fg: u32,
    alpha: u8,
    visible: bool,
    width: i32,
    height: i32,
    pos: POINT,
}

struct AppState {
    panel_hwnd: HWND,
    tray_icon: HICON,
    config: AppConfig,
    windows: Vec<WindowEntry>,
    topmost_windows: HashSet<HWND>,
    hit_regions: Vec<HitRegion>,
    hovered_idx: Option<usize>,
    mouse_tracked: bool,
    dragging: bool,
    drag_start_cursor: POINT,
    drag_start_win: POINT,
    last_deactivate_tick: u64,
    combo_active: bool,
    swallow_tilde_up: bool,
    cleaned_up: bool,
    osd: OsdState,
}

impl AppState {
    fn new() -> Self {
        Self {
            panel_hwnd: 0,
            tray_icon: 0,
            config: AppConfig::load(),
            windows: Vec::new(),
            topmost_windows: HashSet::new(),
            hit_regions: Vec::new(),
            hovered_idx: None,
            mouse_tracked: false,
            dragging: false,
            drag_start_cursor: POINT::default(),
            drag_start_win: POINT::default(),
            last_deactivate_tick: 0,
            combo_active: false,
            swallow_tilde_up: false,
            cleaned_up: false,
            osd: OsdState {
                hwnd: 0,
                badge: String::new(),
                message: String::new(),
                badge_bg: 0xFF1B3A36,
                badge_fg: 0xFF76D6C8,
                alpha: 0,
                visible: false,
                width: 100,
                height: 40,
                pos: POINT::default(),
            },
        }
    }
}

thread_local! {
    static APP: RefCell<AppState> = RefCell::new(AppState::new());
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn enable_dpi_awareness() {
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

fn get_dpi_scale_for_hwnd(hwnd: HWND) -> f32 {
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

fn is_startup_enabled() -> bool {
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

fn set_startup_enabled(enable: bool) {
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

// --- GDI+ Drawing Helpers ---

fn make_rounded_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut c_void {
    unsafe {
        let mut path: *mut c_void = null_mut();
        GdipCreatePath(0, &mut path);
        let rad = r.min(w * 0.5).min(h * 0.5).max(0.5);
        let d = rad * 2.0;
        GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
        GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
        GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
        GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
        GdipClosePathFigure(path);
        path
    }
}

fn fill_rounded_rect(gfx: *mut c_void, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32) {
    unsafe {
        let path = make_rounded_path(x, y, w, h, r);
        let mut brush: *mut c_void = null_mut();
        GdipCreateSolidFill(color, &mut brush);
        GdipFillPath(gfx, brush, path);
        GdipDeleteBrush(brush);
        GdipDeletePath(path);
    }
}

fn stroke_rounded_rect(gfx: *mut c_void, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32, width: f32) {
    unsafe {
        let path = make_rounded_path(x, y, w, h, r);
        let mut pen: *mut c_void = null_mut();
        GdipCreatePen1(color, width, UNIT_PIXEL, &mut pen);
        GdipDrawPath(gfx, pen, path);
        GdipDeletePen(pen);
        GdipDeletePath(path);
    }
}

fn fill_ellipse(gfx: *mut c_void, x: f32, y: f32, w: f32, h: f32, color: u32) {
    unsafe {
        let mut brush: *mut c_void = null_mut();
        GdipCreateSolidFill(color, &mut brush);
        GdipFillEllipse(gfx, brush, x, y, w, h);
        GdipDeleteBrush(brush);
    }
}

fn draw_line(gfx: *mut c_void, x1: f32, y1: f32, x2: f32, y2: f32, color: u32, width: f32) {
    unsafe {
        let mut pen: *mut c_void = null_mut();
        GdipCreatePen1(color, width, UNIT_PIXEL, &mut pen);
        GdipDrawLine(gfx, pen, x1, y1, x2, y2);
        GdipDeletePen(pen);
    }
}

fn draw_center_icon(gfx: *mut c_void, x: f32, y: f32, size: f32, s: f32) {
    fill_rounded_rect(gfx, x, y, size, size, 8.0 * s, 0xFF1B3A36);
    stroke_rounded_rect(gfx, x, y, size, size, 8.0 * s, 0xFF2D5A54, 1.0 * s);

    let p = 6.0 * s;
    let arm = 4.5 * s;
    let c = 0xFF76D6C8;
    let w = 1.4 * s;
    let l = x + p;
    let t = y + p;
    let r = x + size - p;
    let b = y + size - p;

    // Four clean alignment corner brackets
    draw_line(gfx, l, t, l + arm, t, c, w);
    draw_line(gfx, l, t, l, t + arm, c, w);
    draw_line(gfx, r, t, r - arm, t, c, w);
    draw_line(gfx, r, t, r, t + arm, c, w);
    draw_line(gfx, l, b, l + arm, b, c, w);
    draw_line(gfx, l, b, l, b - arm, c, w);
    draw_line(gfx, r, b, r - arm, b, c, w);
    draw_line(gfx, r, b, r, b - arm, c, w);

    // Centered inner window tile
    let iw = size * 0.36;
    let ih = size * 0.30;
    fill_rounded_rect(gfx, x + (size - iw) * 0.5, y + (size - ih) * 0.5, iw, ih, 2.0 * s, 0xFFB8F2E8);
}

fn create_ui_font_family() -> *mut c_void {
    unsafe {
        let mut fam: *mut c_void = null_mut();
        for name in ["Segoe UI Variable Text", "Segoe UI", "Arial"] {
            let w = to_wide(name);
            if GdipCreateFontFamilyFromName(w.as_ptr(), null_mut(), &mut fam) == 0 && !fam.is_null() {
                return fam;
            }
        }
        fam
    }
}

fn draw_text(
    gfx: *mut c_void,
    family: *mut c_void,
    text: &str,
    size: f32,
    bold: bool,
    color: u32,
    rect: RectF,
    h_align: i32,
    v_align: i32,
    ellipsis: bool,
) {
    unsafe {
        let mut font: *mut c_void = null_mut();
        let style = if bold { FONT_STYLE_BOLD } else { FONT_STYLE_REGULAR };
        if GdipCreateFont(family, size, style, UNIT_PIXEL, &mut font) != 0 || font.is_null() {
            return;
        }
        let mut fmt: *mut c_void = null_mut();
        GdipCreateStringFormat(0, 0, &mut fmt);
        GdipSetStringFormatAlign(fmt, h_align);
        GdipSetStringFormatLineAlign(fmt, v_align);
        if ellipsis {
            GdipSetStringFormatFlags(fmt, FORMAT_FLAG_NOWRAP);
            GdipSetStringFormatTrimming(fmt, TRIMMING_ELLIPSIS_CHAR);
        }
        let mut brush: *mut c_void = null_mut();
        GdipCreateSolidFill(color, &mut brush);
        let wide: Vec<u16> = text.encode_utf16().collect();
        GdipDrawString(gfx, wide.as_ptr(), wide.len() as i32, font, &rect, fmt, brush);
        GdipDeleteBrush(brush);
        GdipDeleteStringFormat(fmt);
        GdipDeleteFont(font);
    }
}

fn measure_text_width(gfx: *mut c_void, family: *mut c_void, text: &str, size: f32, bold: bool) -> f32 {
    unsafe {
        let mut font: *mut c_void = null_mut();
        let style = if bold { FONT_STYLE_BOLD } else { FONT_STYLE_REGULAR };
        if GdipCreateFont(family, size, style, UNIT_PIXEL, &mut font) != 0 || font.is_null() {
            return 80.0;
        }
        let mut fmt: *mut c_void = null_mut();
        GdipCreateStringFormat(0, 0, &mut fmt);
        GdipSetStringFormatFlags(fmt, FORMAT_FLAG_NOWRAP);
        let wide: Vec<u16> = text.encode_utf16().collect();
        let layout = RectF { x: 0.0, y: 0.0, w: 2000.0, h: 100.0 };
        let mut bounds = RectF::default();
        GdipMeasureString(gfx, wide.as_ptr(), wide.len() as i32, font, &layout, fmt, &mut bounds, null_mut(), null_mut());
        GdipDeleteStringFormat(fmt);
        GdipDeleteFont(font);
        bounds.w
    }
}

fn create_tray_icon() -> HICON {
    unsafe {
        let size = 32i32;
        let mut pixels = vec![0u8; (size * size * 4) as usize];
        let mut bmp: *mut c_void = null_mut();
        if GdipCreateBitmapFromScan0(size, size, size * 4, PIXEL_FORMAT_32BPP_PARGB, pixels.as_mut_ptr(), &mut bmp) != 0 {
            return 0;
        }
        let mut gfx: *mut c_void = null_mut();
        if GdipGetImageGraphicsContext(bmp, &mut gfx) == 0 {
            GdipSetSmoothingMode(gfx, SMOOTHING_MODE_ANTIALIAS);
            GdipGraphicsClear(gfx, 0x0000_0000);
            fill_rounded_rect(gfx, 2.0, 3.0, 18.0, 17.0, 4.5, 0xE0467771);
            fill_rounded_rect(gfx, 11.0, 11.0, 19.0, 18.0, 4.5, 0xFF76D6C8);
            stroke_rounded_rect(gfx, 11.0, 11.0, 19.0, 18.0, 4.5, 0xCC122825, 1.2);
            GdipDeleteGraphics(gfx);
        }
        let mut hicon: HICON = 0;
        GdipCreateHICONFromBitmap(bmp, &mut hicon);
        GdipDisposeImage(bmp);
        hicon
    }
}

fn add_tray_icon(hwnd: HWND, hicon: HICON) {
    unsafe {
        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cb_size = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hwnd = hwnd;
        nid.u_id = 1;
        nid.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.u_callback_message = WM_APP_TRAY;
        nid.h_icon = hicon;
        let tip = "TopHop — Switch, float on top & tidy windows";
        for (i, ch) in tip.encode_utf16().take(127).enumerate() {
            nid.sz_tip[i] = ch;
        }
        Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

fn remove_tray_icon(hwnd: HWND) {
    unsafe {
        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cb_size = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hwnd = hwnd;
        nid.u_id = 1;
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

// --- Window Inspection & Manipulation ---

fn is_window_topmost(hwnd: HWND) -> bool {
    unsafe {
        if hwnd == 0 || IsWindow(hwnd) == 0 {
            return false;
        }
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        (ex & WS_EX_TOPMOST) != 0
    }
}

fn get_valid_active_window() -> HWND {
    let (panel_hwnd, osd_hwnd) = APP.with(|a| {
        let s = a.borrow();
        (s.panel_hwnd, s.osd.hwnd)
    });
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
            if matches!(
                cls.as_str(),
                "Progman"
                    | "WorkerW"
                    | "Shell_TrayWnd"
                    | "Shell_SecondaryTrayWnd"
                    | "Windows.UI.Core.CoreWindow"
                    | "NotifyIconOverflowWindow"
                    | "TaskListThumbnailWnd"
            ) {
                return 0;
            }
        }
        fg
    }
}

fn get_clean_short_title(hwnd: HWND) -> String {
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

fn force_activate_window(target: HWND) {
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

// --- Core Actions ---

fn refresh_windows_state() {
    APP.with(|a| {
        let mut s = a.borrow_mut();
        s.windows.retain(|w| unsafe { IsWindow(w.hwnd) != 0 });
        for w in &mut s.windows {
            w.title = get_clean_short_title(w.hwnd);
            w.is_topmost = is_window_topmost(w.hwnd);
        }
        s.topmost_windows
            .retain(|&h| unsafe { IsWindow(h) != 0 } && is_window_topmost(h));
    });
}

fn action_toggle_pin_active() {
    let active = get_valid_active_window();
    if active == 0 {
        return;
    }
    let title = get_clean_short_title(active);
    let top = is_window_topmost(active);

    enum Outcome {
        Removed(usize),
        Full,
        Added(usize),
    }

    let outcome = APP.with(|a| {
        let mut s = a.borrow_mut();
        if let Some(pos) = s.windows.iter().position(|w| w.hwnd == active) {
            s.windows.remove(pos);
            Outcome::Removed(s.windows.len())
        } else if s.windows.len() >= MAX_PINNED {
            Outcome::Full
        } else {
            s.windows.push(WindowEntry {
                hwnd: active,
                title: title.clone(),
                is_topmost: top,
            });
            Outcome::Added(s.windows.len())
        }
    });

    match outcome {
        Outcome::Removed(c) => show_osd("Removed", &format!("{title} ({c}/{MAX_PINNED})"), 0xFF3F2426, 0xFFF2B8B5, active),
        Outcome::Full => show_osd("Full", &format!("Max {MAX_PINNED} windows"), 0xFF3A3122, 0xFFE8C58E, active),
        Outcome::Added(c) => show_osd("Pinned", &format!("{title} ({c}/{MAX_PINNED})"), 0xFF1B3A36, 0xFF76D6C8, active),
    }
    APP.with(|a| a.borrow_mut().hovered_idx = None);
    rerender_panel_if_visible();
}

fn action_cycle_windows() {
    refresh_windows_state();
    let current = get_valid_active_window();

    let next = APP.with(|a| {
        let s = a.borrow();
        if s.windows.is_empty() {
            return None;
        }
        let idx = s.windows.iter().position(|w| w.hwnd == current).map(|i| (i + 1) % s.windows.len()).unwrap_or(0);
        let entry = &s.windows[idx];
        Some((idx + 1, s.windows.len(), entry.hwnd, entry.title.clone()))
    });

    if let Some((num, total, hwnd, title)) = next {
        force_activate_window(hwnd);
        show_osd(&format!("{num}/{total}"), &title, 0xFF1B3A36, 0xFFB8F2E8, hwnd);
    } else {
        show_osd("Empty", "No pinned windows", 0xFF262B32, 0xFFC8CFD8, unsafe { GetForegroundWindow() });
    }
    rerender_panel_if_visible();
}

fn action_reset_list(badge: &str) {
    APP.with(|a| {
        let mut s = a.borrow_mut();
        s.windows.clear();
        s.hovered_idx = None;
    });
    show_osd(badge, "Pinned list cleared", 0xFF262B32, 0xFFC8CFD8, unsafe { GetForegroundWindow() });
    rerender_panel_if_visible();
}

fn action_toggle_topmost(hwnd: HWND) {
    if hwnd == 0 || unsafe { IsWindow(hwnd) == 0 } {
        return;
    }
    let title = get_clean_short_title(hwnd);
    let was_top = is_window_topmost(hwnd);
    let target_top = !was_top;

    unsafe {
        SetWindowPos(
            hwnd,
            if target_top { HWND_TOPMOST } else { HWND_NOTOPMOST },
            0,
            0,
            0,
            0,
            SWP_TOPMOST_FLAGS,
        );
    }

    let actual_top = is_window_topmost(hwnd);
    if actual_top != target_top {
        show_osd("Blocked", &format!("{title} (Admin)"), 0xFF3F2426, 0xFFF2B8B5, hwnd);
        return;
    }

    APP.with(|a| {
        let mut s = a.borrow_mut();
        if actual_top {
            s.topmost_windows.insert(hwnd);
        } else {
            s.topmost_windows.remove(&hwnd);
        }
        for w in &mut s.windows {
            if w.hwnd == hwnd {
                w.is_topmost = actual_top;
            }
        }
        s.hovered_idx = None;
    });

    if actual_top {
        show_osd("On Top", &title, 0xFF1B3A36, 0xFF76D6C8, hwnd);
    } else {
        show_osd("Normal", &title, 0xFF262B32, 0xFFC8CFD8, hwnd);
    }
    rerender_panel_if_visible();
}

fn action_unpin_all_topmost(notify: bool) {
    let handles: Vec<HWND> = APP.with(|a| a.borrow().topmost_windows.iter().copied().collect());
    let mut count = 0usize;
    for hwnd in handles {
        if unsafe { IsWindow(hwnd) != 0 } && is_window_topmost(hwnd) {
            unsafe { SetWindowPos(hwnd, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_TOPMOST_FLAGS); }
            if !is_window_topmost(hwnd) {
                count += 1;
            }
        }
    }
    APP.with(|a| {
        let mut s = a.borrow_mut();
        s.topmost_windows.clear();
        for w in &mut s.windows {
            w.is_topmost = is_window_topmost(w.hwnd);
        }
        s.hovered_idx = None;
    });
    if notify {
        let msg = if count > 0 {
            format!("{count} window(s) restored")
        } else {
            "No floating windows".to_string()
        };
        show_osd("Unpinned", &msg, 0xFF262B32, 0xFFC8CFD8, unsafe { GetForegroundWindow() });
        rerender_panel_if_visible();
    }
}

fn action_remove_window(hwnd: HWND) {
    let removed = APP.with(|a| {
        let mut s = a.borrow_mut();
        s.hovered_idx = None;
        if let Some(pos) = s.windows.iter().position(|w| w.hwnd == hwnd) {
            Some(s.windows.remove(pos).title)
        } else {
            None
        }
    });
    if let Some(title) = removed {
        show_osd("Removed", &title, 0xFF3F2426, 0xFFF2B8B5, hwnd);
    }
    rerender_panel_if_visible();
}

fn action_center_open_windows(hide_panel_first: bool) {
    if hide_panel_first {
        hide_panel();
    }
    let cfg = APP.with(|a| a.borrow().config);
    let report = center_mgr::center_all_windows(cfg.ratio_percent, cfg.cascade);
    if report.moved > 0 {
        let noun = if report.moved == 1 { "window" } else { "windows" };
        let extra = if cfg.cascade { " · cascade" } else { "" };
        show_osd(
            "Centered",
            &format!("{} {noun} ({}%{extra})", report.moved, cfg.ratio_percent),
            0xFF1B3A36,
            0xFF76D6C8,
            0,
        );
    } else {
        show_osd(
            "All Tidy",
            "No normal windows to center",
            0xFF262B32,
            0xFFC8CFD8,
            0,
        );
    }
}

fn action_set_center_ratio(pct: u32, notify_osd: bool) {
    APP.with(|a| {
        let mut s = a.borrow_mut();
        s.config.ratio_percent = pct.clamp(config::MIN_RATIO_PERCENT, config::MAX_RATIO_PERCENT);
        let _ = s.config.save();
        s.hovered_idx = None;
    });
    rerender_panel_if_visible();
    if notify_osd {
        show_osd("Center Size", &format!("Set to {pct}%"), 0xFF1B3A36, 0xFFB8F2E8, 0);
    }
}

fn action_toggle_center_cascade(notify_osd: bool) {
    let enabled = APP.with(|a| {
        let mut s = a.borrow_mut();
        s.config.cascade = !s.config.cascade;
        let _ = s.config.save();
        s.config.cascade
    });
    rerender_panel_if_visible();
    if notify_osd {
        let msg = if enabled { "Cascade enabled" } else { "Cascade disabled" };
        show_osd("Center Mode", msg, 0xFF1B3A36, 0xFFB8F2E8, 0);
    }
}

// --- OSD Floating Pill Rendering ---

fn show_osd(badge: &str, message: &str, badge_bg: u32, badge_fg: u32, target_hwnd: HWND) {
    let osd_hwnd = APP.with(|a| a.borrow().osd.hwnd);
    if osd_hwnd == 0 {
        return;
    }
    let scale = get_dpi_scale_for_hwnd(if target_hwnd != 0 { target_hwnd } else { osd_hwnd });

    let work_rect = unsafe {
        let hmon = if target_hwnd != 0 && IsWindow(target_hwnd) != 0 {
            MonitorFromWindow(target_hwnd, MONITOR_DEFAULTTONEAREST)
        } else {
            let mut pt = POINT::default();
            GetCursorPos(&mut pt);
            MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST)
        };
        let mut mi: MONITORINFO = zeroed();
        mi.cb_size = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(hmon, &mut mi) != 0 {
            mi.rc_work
        } else {
            RECT { left: 0, top: 0, right: 1920, bottom: 1040 }
        }
    };

    let (pill_w, pill_h) = unsafe {
        let mut dummy_px = [0u8; 16];
        let mut bmp: *mut c_void = null_mut();
        GdipCreateBitmapFromScan0(2, 2, 8, PIXEL_FORMAT_32BPP_PARGB, dummy_px.as_mut_ptr(), &mut bmp);
        let mut gfx: *mut c_void = null_mut();
        GdipGetImageGraphicsContext(bmp, &mut gfx);
        let fam = create_ui_font_family();
        let bw = measure_text_width(gfx, fam, badge, 11.5 * scale, true);
        let mw = measure_text_width(gfx, fam, message, 12.5 * scale, false).min(240.0 * scale);
        GdipDeleteFontFamily(fam);
        GdipDeleteGraphics(gfx);
        GdipDisposeImage(bmp);

        let w = (bw + mw + 62.0 * scale).ceil() as i32;
        let h = (52.0 * scale).ceil() as i32;
        (w, h)
    };

    let pos = POINT {
        x: work_rect.left + ((work_rect.right - work_rect.left) - pill_w) / 2,
        y: work_rect.top + ((work_rect.bottom - work_rect.top) - pill_h) / 2,
    };

    APP.with(|a| {
        let mut s = a.borrow_mut();
        s.osd.badge = badge.to_string();
        s.osd.message = message.to_string();
        s.osd.badge_bg = badge_bg;
        s.osd.badge_fg = badge_fg;
        s.osd.alpha = 248;
        s.osd.visible = true;
        s.osd.width = pill_w;
        s.osd.height = pill_h;
        s.osd.pos = pos;
    });

    render_osd(scale);

    unsafe {
        ShowWindow(osd_hwnd, SW_SHOWNOACTIVATE);
        SetWindowPos(osd_hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_TOPMOST_FLAGS);
        KillTimer(osd_hwnd, TIMER_OSD_HOLD);
        KillTimer(osd_hwnd, TIMER_OSD_FADE);
        SetTimer(osd_hwnd, TIMER_OSD_HOLD, 1600, null());
    }
}

fn render_osd(scale: f32) {
    let (hwnd, badge, msg, b_bg, b_fg, alpha, w, h, pos) = APP.with(|a| {
        let o = &a.borrow().osd;
        (o.hwnd, o.badge.clone(), o.message.clone(), o.badge_bg, o.badge_fg, o.alpha, o.width, o.height, o.pos)
    });
    if hwnd == 0 || w <= 0 || h <= 0 {
        return;
    }

    unsafe {
        let screen_dc = GetDC(0);
        let mem_dc = CreateCompatibleDC(screen_dc);
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmi_header.bi_size = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmi_header.bi_width = w;
        bmi.bmi_header.bi_height = -h;
        bmi.bmi_header.bi_planes = 1;
        bmi.bmi_header.bi_bit_count = 32;
        bmi.bmi_header.bi_compression = BI_RGB;

        let mut bits: *mut c_void = null_mut();
        let hbmp = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, 0, 0);
        if hbmp != 0 && !bits.is_null() {
            let old = SelectObject(mem_dc, hbmp);
            let mut bmp: *mut c_void = null_mut();
            if GdipCreateBitmapFromScan0(w, h, w * 4, PIXEL_FORMAT_32BPP_PARGB, bits as *mut u8, &mut bmp) == 0 {
                let mut gfx: *mut c_void = null_mut();
                if GdipGetImageGraphicsContext(bmp, &mut gfx) == 0 {
                    GdipSetSmoothingMode(gfx, SMOOTHING_MODE_ANTIALIAS);
                    GdipSetTextRenderingHint(gfx, TEXT_HINT_ANTIALIAS);
                    GdipGraphicsClear(gfx, 0x0000_0000);

                    let pad = 7.0 * scale;
                    let cw = w as f32 - pad * 2.0;
                    let ch = h as f32 - pad * 2.0;
                    let rad = ch * 0.5;

                    fill_rounded_rect(gfx, pad, pad + 3.0 * scale, cw, ch, rad, 0x3800_0000);
                    fill_rounded_rect(gfx, pad, pad + 1.5 * scale, cw, ch, rad, 0x4400_0000);
                    fill_rounded_rect(gfx, pad, pad, cw, ch, rad, 0xF416191D);
                    stroke_rounded_rect(gfx, pad, pad, cw, ch, rad, 0xFF313842, 1.0 * scale);

                    let fam = create_ui_font_family();
                    let bw = measure_text_width(gfx, fam, &badge, 11.5 * scale, true) + 18.0 * scale;
                    let bh = ch - 12.0 * scale;
                    let bx = pad + 7.0 * scale;
                    let by = pad + 6.0 * scale;

                    fill_rounded_rect(gfx, bx, by, bw, bh, bh * 0.5, b_bg);
                    draw_text(
                        gfx,
                        fam,
                        &badge,
                        11.5 * scale,
                        true,
                        b_fg,
                        RectF { x: bx, y: by, w: bw, h: bh },
                        ALIGN_CENTER,
                        ALIGN_CENTER,
                        true,
                    );

                    let mx = bx + bw + 9.0 * scale;
                    let mw = (pad + cw - 12.0 * scale - mx).max(20.0);
                    draw_text(
                        gfx,
                        fam,
                        &msg,
                        12.5 * scale,
                        false,
                        0xFFE6E9ED,
                        RectF { x: mx, y: pad, w: mw, h: ch },
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );

                    GdipDeleteFontFamily(fam);
                    GdipDeleteGraphics(gfx);
                }
                GdipDisposeImage(bmp);
            }

            let size = SIZE { cx: w, cy: h };
            let src_pt = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                blend_op: AC_SRC_OVER,
                blend_flags: 0,
                source_constant_alpha: alpha,
                alpha_format: AC_SRC_ALPHA,
            };
            UpdateLayeredWindow(hwnd, screen_dc, &pos, &size, mem_dc, &src_pt, 0, &blend, ULW_ALPHA);

            SelectObject(mem_dc, old);
            DeleteObject(hbmp);
        }
        DeleteDC(mem_dc);
        ReleaseDC(0, screen_dc);
    }
}

// --- Material 3 Panel Rendering ---

fn calc_panel_logical_size(pinned_count: usize, topmost_count: usize) -> (f32, f32) {
    let w = 380.0;
    let banner_h = if topmost_count > 0 { 48.0 } else { 0.0 };
    let list_h = if pinned_count == 0 {
        84.0
    } else {
        (pinned_count as f32) * 44.0 + 6.0
    };
    // top(28) + header(50) + banner + shortcuts(174) + list_hdr(26) + list + center_card(96) + footer(65)
    let h = 439.0 + banner_h + list_h;
    (w, h)
}

fn render_panel(reposition_to_tray: bool) {
    let hwnd = APP.with(|a| a.borrow().panel_hwnd);
    if hwnd == 0 {
        return;
    }

    let (windows, topmost_count, hovered_idx, cfg) = APP.with(|a| {
        let s = a.borrow();
        (s.windows.clone(), s.topmost_windows.len(), s.hovered_idx, s.config)
    });
    let startup_on = is_startup_enabled();

    let scale = get_dpi_scale_for_hwnd(hwnd);
    let (lw, lh) = calc_panel_logical_size(windows.len(), topmost_count);
    let pw = (lw * scale).ceil() as i32;
    let ph = (lh * scale).ceil() as i32;

    let pos = unsafe {
        if reposition_to_tray {
            let mut cur = POINT::default();
            GetCursorPos(&mut cur);
            let hmon = MonitorFromPoint(cur, MONITOR_DEFAULTTONEAREST);
            let mut mi: MONITORINFO = zeroed();
            mi.cb_size = size_of::<MONITORINFO>() as u32;
            let wa = if GetMonitorInfoW(hmon, &mut mi) != 0 {
                mi.rc_work
            } else {
                RECT { left: 0, top: 0, right: 1920, bottom: 1040 }
            };
            POINT {
                x: (wa.right - pw - (6.0 * scale) as i32).max(wa.left),
                y: (wa.bottom - ph - (4.0 * scale) as i32).max(wa.top),
            }
        } else {
            let mut r = RECT::default();
            GetWindowRect(hwnd, &mut r);
            let old_h = r.bottom - r.top;
            let ny = if old_h > 0 && old_h != ph {
                (r.bottom - ph).max(0)
            } else {
                r.top
            };
            POINT { x: r.left, y: ny }
        }
    };

    let mut regions: Vec<HitRegion> = Vec::with_capacity(28);
    let s = scale;

    unsafe {
        let screen_dc = GetDC(0);
        let mem_dc = CreateCompatibleDC(screen_dc);
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmi_header.bi_size = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmi_header.bi_width = pw;
        bmi.bmi_header.bi_height = -ph;
        bmi.bmi_header.bi_planes = 1;
        bmi.bmi_header.bi_bit_count = 32;
        bmi.bmi_header.bi_compression = BI_RGB;

        let mut bits: *mut c_void = null_mut();
        let hbmp = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, 0, 0);
        if hbmp != 0 && !bits.is_null() {
            let old = SelectObject(mem_dc, hbmp);
            let mut bmp: *mut c_void = null_mut();
            if GdipCreateBitmapFromScan0(pw, ph, pw * 4, PIXEL_FORMAT_32BPP_PARGB, bits as *mut u8, &mut bmp) == 0 {
                let mut gfx: *mut c_void = null_mut();
                if GdipGetImageGraphicsContext(bmp, &mut gfx) == 0 {
                    GdipSetSmoothingMode(gfx, SMOOTHING_MODE_ANTIALIAS);
                    GdipSetTextRenderingHint(gfx, TEXT_HINT_ANTIALIAS);
                    GdipGraphicsClear(gfx, 0x0000_0000);

                    let fam = create_ui_font_family();

                    let m = 12.0 * s;
                    let card_x = m;
                    let card_y = m;
                    let card_w = pw as f32 - m * 2.0;
                    let card_h = ph as f32 - m * 2.0;
                    let card_r = 20.0 * s;

                    // Soft layered shadow
                    fill_rounded_rect(gfx, card_x - 1.0 * s, card_y + 5.0 * s, card_w + 2.0 * s, card_h, card_r + 2.0 * s, 0x2400_0000);
                    fill_rounded_rect(gfx, card_x, card_y + 2.5 * s, card_w, card_h, card_r + 1.0 * s, 0x3A00_0000);

                    // Material 3 Dark Surface
                    fill_rounded_rect(gfx, card_x, card_y, card_w, card_h, card_r, 0xFA14171A);
                    stroke_rounded_rect(gfx, card_x, card_y, card_w, card_h, card_r, 0xFF2B3139, 1.0 * s);

                    let pad = 16.0 * s;
                    let ix = card_x + pad;
                    let iw = card_w - pad * 2.0;
                    let mut cy = card_y + 16.0 * s;

                    // --- Header ---
                    regions.push(HitRegion {
                        rect: RectF { x: card_x, y: card_y, w: card_w, h: 58.0 * s },
                        action: HitAction::DragHeader,
                        interactive: false,
                    });

                    let emb_s = 38.0 * s;
                    fill_rounded_rect(gfx, ix, cy, emb_s, emb_s, 11.0 * s, 0xFF1B3A36);
                    stroke_rounded_rect(gfx, ix, cy, emb_s, emb_s, 11.0 * s, 0xFF2D5A54, 1.0 * s);
                    fill_rounded_rect(gfx, ix + 8.0 * s, cy + 8.5 * s, 12.5 * s, 11.5 * s, 3.0 * s, 0xFF4A7E78);
                    fill_rounded_rect(gfx, ix + 15.5 * s, cy + 15.0 * s, 13.5 * s, 12.5 * s, 3.0 * s, 0xFF76D6C8);

                    let tx = ix + emb_s + 11.0 * s;
                    let title_w = measure_text_width(gfx, fam, APP_NAME, 15.5 * s, true);
                    draw_text(
                        gfx,
                        fam,
                        APP_NAME,
                        15.5 * s,
                        true,
                        0xFFE6E9ED,
                        RectF { x: tx, y: cy + 1.0 * s, w: title_w + 6.0 * s, h: 20.0 * s },
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );
                    let badge_x = tx + title_w + 5.0 * s;
                    fill_rounded_rect(gfx, badge_x, cy + 3.5 * s, 36.0 * s, 16.0 * s, 8.0 * s, 0xFF22272D);
                    draw_text(
                        gfx,
                        fam,
                        APP_VER_BADGE,
                        10.0 * s,
                        true,
                        0xFF9AA2AC,
                        RectF { x: badge_x, y: cy + 3.5 * s, w: 36.0 * s, h: 16.0 * s },
                        ALIGN_CENTER,
                        ALIGN_CENTER,
                        true,
                    );
                    draw_text(
                        gfx,
                        fam,
                        "Switch, float on top & tidy windows",
                        11.0 * s,
                        false,
                        0xFF8A939E,
                        RectF { x: tx, y: cy + 21.0 * s, w: 230.0 * s, h: 16.0 * s },
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );

                    let hide_s = 28.0 * s;
                    let hide_rect = RectF { x: ix + iw - hide_s, y: cy + 2.0 * s, w: hide_s, h: hide_s };
                    let hide_idx = regions.len();
                    let hide_hov = hovered_idx == Some(hide_idx);
                    fill_rounded_rect(gfx, hide_rect.x, hide_rect.y, hide_rect.w, hide_rect.h, hide_s * 0.5, if hide_hov { 0xFF313842 } else { 0xFF22272D });
                    draw_line(gfx, hide_rect.x + 9.0 * s, hide_rect.y + hide_s * 0.5, hide_rect.x + hide_s - 9.0 * s, hide_rect.y + hide_s * 0.5, 0xFFC8CFD8, 1.6 * s);
                    regions.push(HitRegion { rect: hide_rect, action: HitAction::Hide, interactive: true });

                    cy += 50.0 * s;

                    // --- Live Always-on-Top Status Banner ---
                    if topmost_count > 0 {
                        let bh = 38.0 * s;
                        fill_rounded_rect(gfx, ix, cy, iw, bh, 13.0 * s, 0xFF17312E);
                        stroke_rounded_rect(gfx, ix, cy, iw, bh, 13.0 * s, 0xFF2C5752, 1.0 * s);
                        fill_ellipse(gfx, ix + 12.0 * s, cy + (bh - 8.0 * s) * 0.5, 8.0 * s, 8.0 * s, 0xFF76D6C8);

                        let label = if topmost_count == 1 {
                            "1 window floating on top".to_string()
                        } else {
                            format!("{topmost_count} windows floating on top")
                        };
                        draw_text(
                            gfx,
                            fam,
                            &label,
                            11.8 * s,
                            false,
                            0xFFB8F2E8,
                            RectF { x: ix + 28.0 * s, y: cy, w: iw - 108.0 * s, h: bh },
                            ALIGN_NEAR,
                            ALIGN_CENTER,
                            true,
                        );

                        let ub_w = 68.0 * s;
                        let ub_h = 24.0 * s;
                        let ub_rect = RectF { x: ix + iw - ub_w - 8.0 * s, y: cy + (bh - ub_h) * 0.5, w: ub_w, h: ub_h };
                        let ub_idx = regions.len();
                        let ub_hov = hovered_idx == Some(ub_idx);
                        fill_rounded_rect(gfx, ub_rect.x, ub_rect.y, ub_rect.w, ub_rect.h, ub_h * 0.5, if ub_hov { 0xFF31635D } else { 0xFF244B46 });
                        draw_text(gfx, fam, "Unpin all", 10.5 * s, true, 0xFFE6FAF7, ub_rect, ALIGN_CENTER, ALIGN_CENTER, true);
                        regions.push(HitRegion { rect: ub_rect, action: HitAction::UnpinAllTopMost, interactive: true });

                        cy += 48.0 * s;
                    }

                    // --- Shortcuts Guide Card ---
                    let sc_h = 162.0 * s;
                    fill_rounded_rect(gfx, ix, cy, iw, sc_h, 15.0 * s, 0xFF1C2025);
                    stroke_rounded_rect(gfx, ix, cy, iw, sc_h, 15.0 * s, 0xFF282E35, 1.0 * s);

                    draw_text(
                        gfx,
                        fam,
                        "QUICK SHORTCUTS",
                        9.8 * s,
                        true,
                        0xFF8A939E,
                        RectF { x: ix + 13.0 * s, y: cy + 9.0 * s, w: 160.0 * s, h: 14.0 * s },
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );

                    let shortcuts = [
                        ("Ctrl", "Win", "Pin or unpin window", "Add active app to quick list", false),
                        ("Alt", "Win", "Switch next", "Cycle pinned apps without resizing", false),
                        ("Win", "~", "Always on top", "Float only active window above others", true),
                        ("Shift", "Win", "Reset list", "Clear all pinned windows", false),
                    ];

                    let mut ry = cy + 29.0 * s;
                    for (k1, k2, title, desc, accent) in shortcuts {
                        let kx = ix + 13.0 * s;
                        let kh = 20.0 * s;
                        let kbg = if accent { 0xFF1B3A36 } else { 0xFF282D34 };
                        let kbr = if accent { 0xFF2F615B } else { 0xFF3A414B };
                        let kfg = if accent { 0xFFB8F2E8 } else { 0xFFE6E9ED };

                        let w1 = if k1.len() >= 4 { 38.0 * s } else { 32.0 * s };
                        fill_rounded_rect(gfx, kx, ry + 4.0 * s, w1, kh, 6.0 * s, kbg);
                        stroke_rounded_rect(gfx, kx, ry + 4.0 * s, w1, kh, 6.0 * s, kbr, 1.0 * s);
                        draw_text(gfx, fam, k1, 10.5 * s, true, kfg, RectF { x: kx, y: ry + 4.0 * s, w: w1, h: kh }, ALIGN_CENTER, ALIGN_CENTER, true);

                        let px = kx + w1 + 2.0 * s;
                        draw_text(gfx, fam, "+", 10.5 * s, false, 0xFF6F7782, RectF { x: px, y: ry + 4.0 * s, w: 11.0 * s, h: kh }, ALIGN_CENTER, ALIGN_CENTER, true);

                        let x2 = px + 11.0 * s;
                        let w2 = if k2.len() == 1 { 24.0 * s } else { 34.0 * s };
                        fill_rounded_rect(gfx, x2, ry + 4.0 * s, w2, kh, 6.0 * s, kbg);
                        stroke_rounded_rect(gfx, x2, ry + 4.0 * s, w2, kh, 6.0 * s, kbr, 1.0 * s);
                        draw_text(gfx, fam, k2, 10.5 * s, true, kfg, RectF { x: x2, y: ry + 4.0 * s, w: w2, h: kh }, ALIGN_CENTER, ALIGN_CENTER, true);

                        let dx = ix + 109.0 * s;
                        let dw = iw - 120.0 * s;
                        draw_text(
                            gfx,
                            fam,
                            title,
                            11.8 * s,
                            accent,
                            if accent { 0xFF76D6C8 } else { 0xFFE6E9ED },
                            RectF { x: dx, y: ry, w: dw, h: 15.0 * s },
                            ALIGN_NEAR,
                            ALIGN_CENTER,
                            true,
                        );
                        draw_text(
                            gfx,
                            fam,
                            desc,
                            10.2 * s,
                            false,
                            0xFF808994,
                            RectF { x: dx, y: ry + 14.5 * s, w: dw, h: 13.5 * s },
                            ALIGN_NEAR,
                            ALIGN_CENTER,
                            true,
                        );

                        ry += 32.0 * s;
                    }

                    cy += sc_h + 12.0 * s;

                    // --- Pinned Windows Header ---
                    draw_text(
                        gfx,
                        fam,
                        "PINNED WINDOWS",
                        9.8 * s,
                        true,
                        0xFF8A939E,
                        RectF { x: ix + 2.0 * s, y: cy, w: 140.0 * s, h: 18.0 * s },
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );
                    let cnt_w = 42.0 * s;
                    fill_rounded_rect(gfx, ix + iw - cnt_w, cy, cnt_w, 18.0 * s, 9.0 * s, 0xFF22272D);
                    draw_text(
                        gfx,
                        fam,
                        &format!("{} / {}", windows.len(), MAX_PINNED),
                        10.2 * s,
                        true,
                        0xFFC8CFD8,
                        RectF { x: ix + iw - cnt_w, y: cy, w: cnt_w, h: 18.0 * s },
                        ALIGN_CENTER,
                        ALIGN_CENTER,
                        true,
                    );
                    cy += 26.0 * s;

                    // --- Pinned List or Empty State ---
                    if windows.is_empty() {
                        let eh = 72.0 * s;
                        fill_rounded_rect(gfx, ix, cy, iw, eh, 13.0 * s, 0xFF191D21);
                        stroke_rounded_rect(gfx, ix, cy, iw, eh, 13.0 * s, 0xFF252B31, 1.0 * s);
                        draw_text(
                            gfx,
                            fam,
                            "No windows pinned yet",
                            12.0 * s,
                            true,
                            0xFFC8CFD8,
                            RectF { x: ix + 10.0 * s, y: cy + 12.0 * s, w: iw - 20.0 * s, h: 18.0 * s },
                            ALIGN_CENTER,
                            ALIGN_CENTER,
                            true,
                        );
                        draw_text(
                            gfx,
                            fam,
                            "Press Ctrl + Win on any app to pin it here,\nor Win + ~ to float it above other windows.",
                            10.6 * s,
                            false,
                            0xFF7D8691,
                            RectF { x: ix + 12.0 * s, y: cy + 31.0 * s, w: iw - 24.0 * s, h: 32.0 * s },
                            ALIGN_CENTER,
                            ALIGN_CENTER,
                            false,
                        );
                        cy += eh + 12.0 * s;
                    } else {
                        for entry in &windows {
                            let row_h = 38.0 * s;
                            let row_rect = RectF { x: ix, y: cy, w: iw, h: row_h };
                            let row_idx = regions.len();
                            let row_hov = hovered_idx == Some(row_idx);

                            fill_rounded_rect(gfx, row_rect.x, row_rect.y, row_rect.w, row_rect.h, 11.0 * s, if row_hov { 0xFF262C34 } else { 0xFF1E2329 });
                            stroke_rounded_rect(gfx, row_rect.x, row_rect.y, row_rect.w, row_rect.h, 11.0 * s, if row_hov { 0xFF3E4753 } else { 0xFF2A3038 }, 1.0 * s);
                            regions.push(HitRegion { rect: row_rect, action: HitAction::FocusWindow(entry.hwnd), interactive: true });

                            draw_text(
                                gfx,
                                fam,
                                &entry.title,
                                12.0 * s,
                                false,
                                0xFFE6E9ED,
                                RectF { x: ix + 12.0 * s, y: cy, w: iw - 108.0 * s, h: row_h },
                                ALIGN_NEAR,
                                ALIGN_CENTER,
                                true,
                            );

                            let top_w = 54.0 * s;
                            let top_h = 22.0 * s;
                            let top_rect = RectF { x: ix + iw - 34.0 * s - top_w, y: cy + (row_h - top_h) * 0.5, w: top_w, h: top_h };
                            let top_idx = regions.len();
                            let top_hov = hovered_idx == Some(top_idx);
                            let tbg = if entry.is_topmost { 0xFF1B3A36 } else if top_hov { 0xFF2E343D } else { 0xFF252A31 };
                            let tbr = if entry.is_topmost { 0xFF4E9C92 } else if top_hov { 0xFF76D6C8 } else { 0xFF373E47 };
                            let tfg = if entry.is_topmost { 0xFF76D6C8 } else { 0xFF8F98A3 };
                            fill_rounded_rect(gfx, top_rect.x, top_rect.y, top_rect.w, top_rect.h, top_h * 0.5, tbg);
                            stroke_rounded_rect(gfx, top_rect.x, top_rect.y, top_rect.w, top_rect.h, top_h * 0.5, tbr, 1.0 * s);
                            draw_text(gfx, fam, "On Top", 9.8 * s, true, tfg, top_rect, ALIGN_CENTER, ALIGN_CENTER, true);
                            regions.push(HitRegion { rect: top_rect, action: HitAction::ToggleTopMost(entry.hwnd), interactive: true });

                            let del_s = 22.0 * s;
                            let del_rect = RectF { x: ix + iw - del_s - 6.0 * s, y: cy + (row_h - del_s) * 0.5, w: del_s, h: del_s };
                            let del_idx = regions.len();
                            let del_hov = hovered_idx == Some(del_idx);
                            if del_hov {
                                fill_rounded_rect(gfx, del_rect.x, del_rect.y, del_rect.w, del_rect.h, del_s * 0.5, 0xFF3F2426);
                            }
                            draw_text(gfx, fam, "✕", 10.0 * s, true, if del_hov { 0xFFF2B8B5 } else { 0xFF8F98A3 }, del_rect, ALIGN_CENTER, ALIGN_CENTER, true);
                            regions.push(HitRegion { rect: del_rect, action: HitAction::RemoveWindow(entry.hwnd), interactive: true });

                            cy += 44.0 * s;
                        }
                        cy += 6.0 * s;
                    }

                    // --- Workspace Rescue Card: Center Open Windows ---
                    let cc_h = 84.0 * s;
                    fill_rounded_rect(gfx, ix, cy, iw, cc_h, 15.0 * s, 0xFF1A2125);
                    stroke_rounded_rect(gfx, ix, cy, iw, cc_h, 15.0 * s, 0xFF28353B, 1.0 * s);

                    draw_center_icon(gfx, ix + 12.0 * s, cy + 12.0 * s, 28.0 * s, s);

                    draw_text(
                        gfx,
                        fam,
                        "Center Open Windows",
                        12.0 * s,
                        true,
                        0xFFE6E9ED,
                        RectF { x: ix + 49.0 * s, y: cy + 10.0 * s, w: 186.0 * s, h: 16.0 * s },
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );
                    draw_text(
                        gfx,
                        fam,
                        "Tidy scattered apps · skips max/min",
                        10.0 * s,
                        false,
                        0xFF83909A,
                        RectF { x: ix + 49.0 * s, y: cy + 26.5 * s, w: 188.0 * s, h: 14.0 * s },
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );

                    // Primary tonal Center pill button
                    let cbtn_w = 68.0 * s;
                    let cbtn_h = 28.0 * s;
                    let cbtn_rect = RectF {
                        x: ix + iw - 12.0 * s - cbtn_w,
                        y: cy + 12.0 * s,
                        w: cbtn_w,
                        h: cbtn_h,
                    };
                    let cbtn_idx = regions.len();
                    let cbtn_hov = hovered_idx == Some(cbtn_idx);
                    fill_rounded_rect(
                        gfx,
                        cbtn_rect.x,
                        cbtn_rect.y,
                        cbtn_rect.w,
                        cbtn_rect.h,
                        cbtn_h * 0.5,
                        if cbtn_hov { 0xFF8BE2D5 } else { 0xFF76D6C8 },
                    );
                    draw_text(gfx, fam, "Center", 11.2 * s, true, 0xFF0E2522, cbtn_rect, ALIGN_CENTER, ALIGN_CENTER, true);
                    regions.push(HitRegion {
                        rect: cbtn_rect,
                        action: HitAction::CenterWindows,
                        interactive: true,
                    });

                    // Subtle controls row: Size presets + Cascade toggle
                    let opt_y = cy + 51.0 * s;
                    let opt_h = 21.0 * s;
                    draw_text(
                        gfx,
                        fam,
                        "Size",
                        10.0 * s,
                        true,
                        0xFF7D8B95,
                        RectF { x: ix + 12.0 * s, y: opt_y, w: 28.0 * s, h: opt_h },
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );

                    let mut chips: Vec<u32> = vec![70, 75, 85];
                    if !chips.contains(&cfg.ratio_percent) {
                        chips.push(cfg.ratio_percent);
                    }
                    let mut chip_x = ix + 42.0 * s;
                    let chip_w = 37.0 * s;
                    for pct in chips {
                        let cr = RectF { x: chip_x, y: opt_y, w: chip_w, h: opt_h };
                        let c_idx = regions.len();
                        let c_hov = hovered_idx == Some(c_idx);
                        let active = cfg.ratio_percent == pct;
                        let bg = if active {
                            0xFF1B3A36
                        } else if c_hov {
                            0xFF283037
                        } else {
                            0xFF21272D
                        };
                        let br = if active {
                            0xFF4E9C92
                        } else if c_hov {
                            0xFF44515C
                        } else {
                            0xFF2F3740
                        };
                        let fg = if active { 0xFFB8F2E8 } else { 0xFF96A1AC };
                        fill_rounded_rect(gfx, cr.x, cr.y, cr.w, cr.h, opt_h * 0.5, bg);
                        stroke_rounded_rect(gfx, cr.x, cr.y, cr.w, cr.h, opt_h * 0.5, br, 1.0 * s);
                        draw_text(gfx, fam, &format!("{pct}%"), 9.8 * s, active, fg, cr, ALIGN_CENTER, ALIGN_CENTER, true);
                        regions.push(HitRegion {
                            rect: cr,
                            action: HitAction::SetCenterRatio(pct),
                            interactive: true,
                        });
                        chip_x += chip_w + 5.0 * s;
                    }

                    // Cascade toggle chip on right
                    let cas_w = 72.0 * s;
                    let cas_rect = RectF {
                        x: ix + iw - 12.0 * s - cas_w,
                        y: opt_y,
                        w: cas_w,
                        h: opt_h,
                    };
                    let cas_idx = regions.len();
                    let cas_hov = hovered_idx == Some(cas_idx);
                    let cas_bg = if cfg.cascade {
                        0xFF1B3A36
                    } else if cas_hov {
                        0xFF283037
                    } else {
                        0xFF21272D
                    };
                    let cas_br = if cfg.cascade {
                        0xFF4E9C92
                    } else if cas_hov {
                        0xFF44515C
                    } else {
                        0xFF2F3740
                    };
                    fill_rounded_rect(gfx, cas_rect.x, cas_rect.y, cas_rect.w, cas_rect.h, opt_h * 0.5, cas_bg);
                    stroke_rounded_rect(gfx, cas_rect.x, cas_rect.y, cas_rect.w, cas_rect.h, opt_h * 0.5, cas_br, 1.0 * s);
                    fill_ellipse(
                        gfx,
                        cas_rect.x + 8.0 * s,
                        cas_rect.y + (opt_h - 6.0 * s) * 0.5,
                        6.0 * s,
                        6.0 * s,
                        if cfg.cascade { 0xFF76D6C8 } else { 0xFF56606A },
                    );
                    draw_text(
                        gfx,
                        fam,
                        "Cascade",
                        9.8 * s,
                        cfg.cascade,
                        if cfg.cascade { 0xFFB8F2E8 } else { 0xFF96A1AC },
                        RectF { x: cas_rect.x + 17.0 * s, y: cas_rect.y, w: cas_w - 20.0 * s, h: opt_h },
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );
                    regions.push(HitRegion {
                        rect: cas_rect,
                        action: HitAction::ToggleCenterCascade,
                        interactive: true,
                    });

                    cy += cc_h + 12.0 * s;

                    // --- Footer Divider & Controls ---
                    draw_line(gfx, ix, cy, ix + iw, cy, 0xFF252B31, 1.0 * s);
                    cy += 11.0 * s;

                    let sw_h = 28.0 * s;
                    let sw_rect = RectF { x: ix, y: cy, w: 175.0 * s, h: sw_h };
                    let tr_w = 38.0 * s;
                    let tr_h = 20.0 * s;
                    let tr_y = cy + (sw_h - tr_h) * 0.5;
                    fill_rounded_rect(gfx, ix, tr_y, tr_w, tr_h, tr_h * 0.5, if startup_on { 0xFF76D6C8 } else { 0xFF2A2E35 });
                    stroke_rounded_rect(gfx, ix, tr_y, tr_w, tr_h, tr_h * 0.5, if startup_on { 0xFF76D6C8 } else { 0xFF525A66 }, 1.2 * s);
                    let thumb_d = 13.0 * s;
                    let thumb_x = if startup_on { ix + tr_w - thumb_d - 3.5 * s } else { ix + 3.5 * s };
                    fill_ellipse(gfx, thumb_x, tr_y + (tr_h - thumb_d) * 0.5, thumb_d, thumb_d, if startup_on { 0xFF0E2522 } else { 0xFF9AA2AC });
                    draw_text(
                        gfx,
                        fam,
                        "Start with Windows",
                        11.2 * s,
                        false,
                        0xFFC8CFD8,
                        RectF { x: ix + tr_w + 9.0 * s, y: cy, w: 130.0 * s, h: sw_h },
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );
                    regions.push(HitRegion { rect: sw_rect, action: HitAction::ToggleStartup, interactive: true });

                    let ex_w = 54.0 * s;
                    let ex_rect = RectF { x: ix + iw - ex_w, y: cy, w: ex_w, h: sw_h };
                    let ex_idx = regions.len();
                    let ex_hov = hovered_idx == Some(ex_idx);
                    fill_rounded_rect(gfx, ex_rect.x, ex_rect.y, ex_rect.w, ex_rect.h, sw_h * 0.5, if ex_hov { 0xFF46282B } else { 0xFF321F21 });
                    stroke_rounded_rect(gfx, ex_rect.x, ex_rect.y, ex_rect.w, ex_rect.h, sw_h * 0.5, 0xFF4E2E31, 1.0 * s);
                    draw_text(gfx, fam, "Exit", 11.2 * s, true, 0xFFF2B8B5, ex_rect, ALIGN_CENTER, ALIGN_CENTER, true);
                    regions.push(HitRegion { rect: ex_rect, action: HitAction::Exit, interactive: true });

                    let cl_w = 58.0 * s;
                    let cl_rect = RectF { x: ex_rect.x - cl_w - 7.0 * s, y: cy, w: cl_w, h: sw_h };
                    let cl_enabled = !windows.is_empty();
                    let cl_idx = regions.len();
                    let cl_hov = cl_enabled && hovered_idx == Some(cl_idx);
                    fill_rounded_rect(
                        gfx,
                        cl_rect.x,
                        cl_rect.y,
                        cl_rect.w,
                        cl_rect.h,
                        sw_h * 0.5,
                        if cl_hov { 0xFF2F363E } else { 0xFF22272D },
                    );
                    draw_text(
                        gfx,
                        fam,
                        "Clear",
                        11.2 * s,
                        true,
                        if cl_enabled { 0xFFC8CFD8 } else { 0xFF5D656F },
                        cl_rect,
                        ALIGN_CENTER,
                        ALIGN_CENTER,
                        true,
                    );
                    if cl_enabled {
                        regions.push(HitRegion { rect: cl_rect, action: HitAction::ClearAll, interactive: true });
                    }

                    GdipDeleteFontFamily(fam);
                    GdipDeleteGraphics(gfx);
                }
                GdipDisposeImage(bmp);
            }

            let size = SIZE { cx: pw, cy: ph };
            let src_pt = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                blend_op: AC_SRC_OVER,
                blend_flags: 0,
                source_constant_alpha: 255,
                alpha_format: AC_SRC_ALPHA,
            };
            UpdateLayeredWindow(hwnd, screen_dc, &pos, &size, mem_dc, &src_pt, 0, &blend, ULW_ALPHA);

            SelectObject(mem_dc, old);
            DeleteObject(hbmp);
        }
        DeleteDC(mem_dc);
        ReleaseDC(0, screen_dc);
    }

    APP.with(|a| a.borrow_mut().hit_regions = regions);
}

fn rerender_panel_if_visible() {
    let hwnd = APP.with(|a| a.borrow().panel_hwnd);
    if hwnd != 0 && unsafe { IsWindowVisible(hwnd) != 0 } {
        render_panel(false);
    }
}

fn show_panel() {
    refresh_windows_state();
    APP.with(|a| a.borrow_mut().hovered_idx = None);
    render_panel(true);
    let hwnd = APP.with(|a| a.borrow().panel_hwnd);
    if hwnd != 0 {
        unsafe {
            ShowWindow(hwnd, SW_SHOW);
            SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_TOPMOST_FLAGS);
            SetForegroundWindow(hwnd);
        }
    }
}

fn hide_panel() {
    let hwnd = APP.with(|a| a.borrow().panel_hwnd);
    if hwnd != 0 {
        unsafe { ShowWindow(hwnd, SW_HIDE); }
    }
    APP.with(|a| a.borrow_mut().hovered_idx = None);
}

fn show_tray_context_menu(hwnd: HWND) {
    refresh_windows_state();
    let (visible, top_count, pin_count, cfg) = APP.with(|a| {
        let s = a.borrow();
        (unsafe { IsWindowVisible(hwnd) != 0 }, s.topmost_windows.len(), s.windows.len(), s.config)
    });
    let startup_on = is_startup_enabled();

    unsafe {
        let hmenu = CreatePopupMenu();
        if hmenu == 0 {
            return;
        }
        let open_txt = if visible { "Hide TopHop Panel" } else { "Open TopHop Panel" };
        AppendMenuW(hmenu, MF_STRING, CMD_TOGGLE_PANEL as usize, to_wide(open_txt).as_ptr());

        AppendMenuW(hmenu, MF_SEPARATOR, 0, null());

        // Workspace Rescue section (always discoverable on right-click)
        let center_txt = format!("Center Open Windows ({}%)", cfg.ratio_percent);
        AppendMenuW(hmenu, MF_STRING, CMD_CENTER_NOW as usize, to_wide(&center_txt).as_ptr());

        let size_menu = CreatePopupMenu();
        for &(cmd_id, pct) in RATIO_PRESETS {
            let flags = if cfg.ratio_percent == pct {
                MF_STRING | MF_CHECKED
            } else {
                MF_STRING
            };
            AppendMenuW(size_menu, flags, cmd_id as usize, to_wide(&format!("{pct}%")).as_ptr());
        }
        let size_label = format!("Center Window Size ({}%)", cfg.ratio_percent);
        AppendMenuW(hmenu, MF_POPUP, size_menu as usize, to_wide(&size_label).as_ptr());

        let cas_flags = if cfg.cascade { MF_STRING | MF_CHECKED } else { MF_STRING };
        AppendMenuW(hmenu, cas_flags, CMD_CASCADE_TOGGLE as usize, to_wide("Cascade Centered Windows").as_ptr());

        AppendMenuW(hmenu, MF_SEPARATOR, 0, null());

        let top_txt = if top_count > 0 {
            format!("Unpin All Always-on-Top ({top_count})")
        } else {
            "Unpin All Always-on-Top".to_string()
        };
        let top_flags = if top_count > 0 { MF_STRING } else { MF_STRING | MF_GRAYED };
        AppendMenuW(hmenu, top_flags, CMD_UNPIN_TOPMOST as usize, to_wide(&top_txt).as_ptr());

        let clear_flags = if pin_count > 0 { MF_STRING } else { MF_STRING | MF_GRAYED };
        AppendMenuW(hmenu, clear_flags, CMD_CLEAR_LIST as usize, to_wide("Clear Pinned List").as_ptr());

        AppendMenuW(hmenu, MF_SEPARATOR, 0, null());

        let st_flags = if startup_on { MF_STRING | MF_CHECKED } else { MF_STRING };
        AppendMenuW(hmenu, st_flags, CMD_TOGGLE_STARTUP as usize, to_wide("Start with Windows").as_ptr());

        AppendMenuW(hmenu, MF_SEPARATOR, 0, null());
        AppendMenuW(hmenu, MF_STRING, CMD_EXIT as usize, to_wide("Exit").as_ptr());

        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(hmenu, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY, pt.x, pt.y, 0, hwnd, null()) as u32;
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(hmenu);

        match cmd {
            CMD_TOGGLE_PANEL => {
                if visible { hide_panel(); } else { show_panel(); }
            }
            CMD_CENTER_NOW => action_center_open_windows(visible),
            CMD_CASCADE_TOGGLE => action_toggle_center_cascade(true),
            CMD_UNPIN_TOPMOST => action_unpin_all_topmost(true),
            CMD_CLEAR_LIST => action_reset_list("Clear"),
            CMD_TOGGLE_STARTUP => {
                set_startup_enabled(!startup_on);
                rerender_panel_if_visible();
            }
            CMD_EXIT => shutdown_cleanly(),
            other => {
                if let Some(&(_, pct)) = RATIO_PRESETS.iter().find(|&&(id, _)| id == other) {
                    action_set_center_ratio(pct, true);
                }
            }
        }
    }
}

fn hit_test(x: f32, y: f32) -> Option<(usize, HitAction, bool)> {
    APP.with(|a| {
        let s = a.borrow();
        for (i, r) in s.hit_regions.iter().enumerate().rev() {
            if x >= r.rect.x && x <= r.rect.x + r.rect.w && y >= r.rect.y && y <= r.rect.y + r.rect.h {
                return Some((i, r.action.clone(), r.interactive));
            }
        }
        None
    })
}

fn shutdown_cleanly() {
    let already = APP.with(|a| {
        let mut s = a.borrow_mut();
        if s.cleaned_up {
            true
        } else {
            s.cleaned_up = true;
            false
        }
    });
    if already {
        return;
    }

    action_unpin_all_topmost(false);

    let hhook = HOOK_HANDLE_GLOBAL.swap(0, Ordering::SeqCst);
    if hhook != 0 {
        unsafe { UnhookWindowsHookEx(hhook); }
    }

    let (panel_hwnd, osd_hwnd, tray_icon) = APP.with(|a| {
        let mut s = a.borrow_mut();
        let res = (s.panel_hwnd, s.osd.hwnd, s.tray_icon);
        s.tray_icon = 0;
        res
    });

    if panel_hwnd != 0 {
        remove_tray_icon(panel_hwnd);
    }
    if tray_icon != 0 {
        unsafe { DestroyIcon(tray_icon); }
    }
    if osd_hwnd != 0 {
        unsafe { DestroyWindow(osd_hwnd); }
    }
    if panel_hwnd != 0 {
        unsafe { DestroyWindow(panel_hwnd); }
    }
    unsafe { PostQuitMessage(0); }
}

// --- Low-Level Keyboard Hook ---

fn is_win_key(vk: i32) -> bool { vk == VK_LWIN || vk == VK_RWIN }
fn is_ctrl_key(vk: i32) -> bool { vk == VK_LCONTROL || vk == VK_RCONTROL || vk == VK_CONTROL }
fn is_alt_key(vk: i32) -> bool { vk == VK_LMENU || vk == VK_RMENU || vk == VK_MENU }
fn is_shift_key(vk: i32) -> bool { vk == VK_LSHIFT || vk == VK_RSHIFT || vk == VK_SHIFT }
fn is_async_down(vk: i32) -> bool { unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 } }
fn is_tilde_key(vk: i32, sc: u32, flags: u32) -> bool {
    (sc == SC_TILDE && (flags & LLKHF_EXTENDED) == 0) || (sc == 0 && vk == VK_OEM_3)
}
fn suppress_start_menu() {
    unsafe {
        keybd_event(0xFF, 0, 0, 0);
        keybd_event(0xFF, 0, 0x0002, 0);
    }
}

unsafe extern "system" fn keyboard_hook_proc(n_code: i32, wparam: usize, lparam: isize) -> isize {
    let hhook = HOOK_HANDLE_GLOBAL.load(Ordering::Relaxed);
    if n_code >= 0 && lparam != 0 {
        let info = &*(lparam as *const KBDLLHOOKSTRUCT);
        if (info.flags & LLKHF_INJECTED) != 0 {
            return CallNextHookEx(hhook, n_code, wparam, lparam);
        }

        let vk = info.vk_code as i32;
        let is_tilde = is_tilde_key(vk, info.scan_code, info.flags);
        let msg = wparam as u32;
        let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;

        let panel_hwnd = PANEL_HWND_GLOBAL.load(Ordering::Relaxed);

        let decision = APP.with(|a| {
            let mut s = a.borrow_mut();

            if is_up {
                if is_tilde && s.swallow_tilde_up {
                    s.swallow_tilde_up = false;
                    s.combo_active = false;
                    return Some(0u32);
                }
                if is_win_key(vk) || is_ctrl_key(vk) || is_alt_key(vk) || is_shift_key(vk) || is_tilde {
                    s.combo_active = false;
                }
                return None;
            }

            if is_down {
                let win_p = is_win_key(vk) || is_async_down(VK_LWIN) || is_async_down(VK_RWIN);
                let ctrl_p = is_ctrl_key(vk) || is_async_down(VK_LCONTROL) || is_async_down(VK_RCONTROL) || is_async_down(VK_CONTROL);
                let alt_p = is_alt_key(vk) || is_async_down(VK_LMENU) || is_async_down(VK_RMENU) || is_async_down(VK_MENU);
                let shift_p = is_shift_key(vk) || is_async_down(VK_LSHIFT) || is_async_down(VK_RSHIFT) || is_async_down(VK_SHIFT);

                if s.combo_active && (!win_p || (!ctrl_p && !alt_p && !shift_p && !is_tilde)) {
                    s.combo_active = false;
                }

                if s.combo_active && is_tilde && win_p {
                    return Some(0u32);
                }

                if !s.combo_active && win_p && is_tilde && !ctrl_p && !alt_p && !shift_p {
                    s.combo_active = true;
                    s.swallow_tilde_up = true;
                    return Some(WM_APP_TOGGLE_TOPMOST);
                }

                if !s.combo_active && win_p && (is_win_key(vk) || is_ctrl_key(vk) || is_alt_key(vk) || is_shift_key(vk)) {
                    if ctrl_p && !alt_p && !shift_p {
                        s.combo_active = true;
                        return Some(WM_APP_TOGGLE_PIN);
                    } else if alt_p && !ctrl_p && !shift_p {
                        s.combo_active = true;
                        return Some(WM_APP_CYCLE);
                    } else if shift_p && !ctrl_p && !alt_p {
                        s.combo_active = true;
                        return Some(WM_APP_RESET);
                    }
                }
            }
            None
        });

        if let Some(action_msg) = decision {
            if action_msg != 0 && panel_hwnd != 0 {
                suppress_start_menu();
                PostMessageW(panel_hwnd, action_msg, 0, 0);
            }
            return 1;
        }
    }
    CallNextHookEx(hhook, n_code, wparam, lparam)
}

// --- Window Procedures ---

unsafe extern "system" fn panel_wnd_proc(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize {
    let tb_msg = TASKBAR_CREATED_MSG.load(Ordering::Relaxed);
    if tb_msg != 0 && msg == tb_msg {
        let icon = APP.with(|a| a.borrow().tray_icon);
        if icon != 0 {
            add_tray_icon(hwnd, icon);
        }
        return 0;
    }

    match msg {
        WM_APP_TRAY => {
            let ev = (lparam as u32) & 0xFFFF;
            if ev == WM_LBUTTONUP {
                let is_vis = IsWindowVisible(hwnd) != 0;
                if is_vis {
                    hide_panel();
                } else {
                    let now = GetTickCount64();
                    let last = APP.with(|a| a.borrow().last_deactivate_tick);
                    if now.saturating_sub(last) > 220 {
                        show_panel();
                    }
                }
            } else if ev == WM_RBUTTONUP {
                show_tray_context_menu(hwnd);
            }
            0
        }
        WM_APP_SHOW_PANEL => {
            show_panel();
            0
        }
        WM_APP_TOGGLE_PIN => {
            action_toggle_pin_active();
            0
        }
        WM_APP_CYCLE => {
            action_cycle_windows();
            0
        }
        WM_APP_RESET => {
            action_reset_list("Reset");
            0
        }
        WM_APP_TOGGLE_TOPMOST => {
            let active = get_valid_active_window();
            action_toggle_topmost(active);
            0
        }
        WM_ACTIVATE => {
            if (wparam & 0xFFFF) == 0 {
                let dragging = APP.with(|a| a.borrow().dragging);
                if !dragging && IsWindowVisible(hwnd) != 0 {
                    APP.with(|a| a.borrow_mut().last_deactivate_tick = GetTickCount64());
                    hide_panel();
                }
            }
            0
        }
        WM_KEYDOWN => {
            if wparam == VK_ESCAPE {
                hide_panel();
            }
            0
        }
        WM_CLOSE => {
            hide_panel();
            0
        }
        WM_DPICHANGED => {
            rerender_panel_if_visible();
            0
        }
        WM_SETCURSOR => {
            let is_hand = APP.with(|a| {
                let s = a.borrow();
                s.hovered_idx
                    .and_then(|i| s.hit_regions.get(i))
                    .map(|r| r.interactive)
                    .unwrap_or(false)
            });
            SetCursor(LoadCursorW(0, if is_hand { IDC_HAND } else { IDC_ARROW }));
            1
        }
        WM_MOUSEMOVE => {
            let dragging = APP.with(|a| a.borrow().dragging);
            if dragging {
                let mut cur = POINT::default();
                GetCursorPos(&mut cur);
                let (sc, sw) = APP.with(|a| {
                    let s = a.borrow();
                    (s.drag_start_cursor, s.drag_start_win)
                });
                let nx = sw.x + (cur.x - sc.x);
                let ny = sw.y + (cur.y - sc.y);
                SetWindowPos(hwnd, 0, nx, ny, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
                return 0;
            }

            let tracked = APP.with(|a| a.borrow().mouse_tracked);
            if !tracked {
                let mut tme = TRACKMOUSEEVENT {
                    cb_size: size_of::<TRACKMOUSEEVENT>() as u32,
                    dw_flags: TME_LEAVE,
                    hwnd_track: hwnd,
                    dw_hover_time: 0,
                };
                TrackMouseEvent(&mut tme);
                APP.with(|a| a.borrow_mut().mouse_tracked = true);
            }

            let x = (lparam as i16) as f32;
            let y = ((lparam >> 16) as i16) as f32;
            let new_hov = hit_test(x, y).and_then(|(idx, _, inter)| if inter { Some(idx) } else { None });
            let changed = APP.with(|a| {
                let mut s = a.borrow_mut();
                if s.hovered_idx != new_hov {
                    s.hovered_idx = new_hov;
                    true
                } else {
                    false
                }
            });
            if changed {
                render_panel(false);
            }
            0
        }
        WM_MOUSELEAVE => {
            let changed = APP.with(|a| {
                let mut s = a.borrow_mut();
                s.mouse_tracked = false;
                if s.hovered_idx.is_some() {
                    s.hovered_idx = None;
                    true
                } else {
                    false
                }
            });
            if changed {
                render_panel(false);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let x = (lparam as i16) as f32;
            let y = ((lparam >> 16) as i16) as f32;
            if let Some((_, action, _)) = hit_test(x, y) {
                match action {
                    HitAction::DragHeader => {
                        let mut cur = POINT::default();
                        GetCursorPos(&mut cur);
                        let mut r = RECT::default();
                        GetWindowRect(hwnd, &mut r);
                        APP.with(|a| {
                            let mut s = a.borrow_mut();
                            s.dragging = true;
                            s.drag_start_cursor = cur;
                            s.drag_start_win = POINT { x: r.left, y: r.top };
                        });
                        SetCapture(hwnd);
                    }
                    HitAction::Hide => hide_panel(),
                    HitAction::UnpinAllTopMost => action_unpin_all_topmost(true),
                    HitAction::FocusWindow(target) => {
                        if IsWindow(target) != 0 {
                            hide_panel();
                            force_activate_window(target);
                        } else {
                            action_remove_window(target);
                        }
                    }
                    HitAction::ToggleTopMost(target) => action_toggle_topmost(target),
                    HitAction::RemoveWindow(target) => action_remove_window(target),
                    HitAction::CenterWindows => action_center_open_windows(true),
                    HitAction::SetCenterRatio(pct) => action_set_center_ratio(pct, false),
                    HitAction::ToggleCenterCascade => action_toggle_center_cascade(false),
                    HitAction::ToggleStartup => {
                        set_startup_enabled(!is_startup_enabled());
                        render_panel(false);
                    }
                    HitAction::ClearAll => action_reset_list("Clear"),
                    HitAction::Exit => shutdown_cleanly(),
                }
            }
            0
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => {
            let was = APP.with(|a| {
                let mut s = a.borrow_mut();
                let w = s.dragging;
                s.dragging = false;
                w
            });
            if was && msg == WM_LBUTTONUP {
                ReleaseCapture();
            }
            0
        }
        WM_DESTROY => 0,
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn osd_wnd_proc(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize {
    match msg {
        WM_TIMER => {
            if wparam == TIMER_OSD_HOLD {
                KillTimer(hwnd, TIMER_OSD_HOLD);
                SetTimer(hwnd, TIMER_OSD_FADE, 16, null());
            } else if wparam == TIMER_OSD_FADE {
                let next_alpha = APP.with(|a| {
                    let mut s = a.borrow_mut();
                    s.osd.alpha = s.osd.alpha.saturating_sub(24);
                    s.osd.alpha
                });
                if next_alpha == 0 {
                    KillTimer(hwnd, TIMER_OSD_FADE);
                    APP.with(|a| a.borrow_mut().osd.visible = false);
                    ShowWindow(hwnd, SW_HIDE);
                } else {
                    let scale = get_dpi_scale_for_hwnd(hwnd);
                    render_osd(scale);
                }
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() {
    enable_dpi_awareness();

    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a.eq_ignore_ascii_case("--center-once")) {
        let cfg = AppConfig::load();
        center_mgr::center_all_windows(cfg.ratio_percent, cfg.cascade);
        return;
    }

    let start_silent = args.iter().any(|a| a.eq_ignore_ascii_case("--silent"));

    unsafe {
        let mutex = CreateMutexW(null_mut(), 1, to_wide(MUTEX_NAME).as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if !start_silent {
                AllowSetForegroundWindow(ASFW_ANY);
                let existing = FindWindowW(to_wide(PANEL_CLASS).as_ptr(), null());
                if existing != 0 {
                    PostMessageW(existing, WM_APP_SHOW_PANEL, 0, 0);
                }
            }
            if mutex != 0 {
                CloseHandle(mutex);
            }
            return;
        }

        let mut gdiplus_token: usize = 0;
        let gdip_in = GdiplusStartupInput {
            gdiplus_version: 1,
            debug_event_callback: null_mut(),
            suppress_background_thread: 0,
            suppress_external_codecs: 0,
        };
        if GdiplusStartup(&mut gdiplus_token, &gdip_in, null_mut()) != 0 {
            if mutex != 0 {
                CloseHandle(mutex);
            }
            return;
        }

        let hinst = GetModuleHandleW(null());
        TASKBAR_CREATED_MSG.store(RegisterWindowMessageW(to_wide("TaskbarCreated").as_ptr()), Ordering::SeqCst);

        let panel_cls = to_wide(PANEL_CLASS);
        let wc_panel = WNDCLASSEXW {
            cb_size: size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfn_wnd_proc: Some(panel_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: 0,
            h_cursor: LoadCursorW(0, IDC_ARROW),
            h_br_background: 0,
            lpsz_menu_name: null(),
            lpsz_class_name: panel_cls.as_ptr(),
            h_icon_sm: 0,
        };
        RegisterClassExW(&wc_panel);

        let osd_cls = to_wide(OSD_CLASS);
        let wc_osd = WNDCLASSEXW {
            cb_size: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfn_wnd_proc: Some(osd_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: 0,
            h_cursor: LoadCursorW(0, IDC_ARROW),
            h_br_background: 0,
            lpsz_menu_name: null(),
            lpsz_class_name: osd_cls.as_ptr(),
            h_icon_sm: 0,
        };
        RegisterClassExW(&wc_osd);

        let panel_hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            panel_cls.as_ptr(),
            to_wide(APP_NAME).as_ptr(),
            WS_POPUP,
            0,
            0,
            10,
            10,
            0,
            0,
            hinst,
            null_mut(),
        );

        let osd_hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            osd_cls.as_ptr(),
            to_wide("TopHop OSD").as_ptr(),
            WS_POPUP,
            0,
            0,
            10,
            10,
            0,
            0,
            hinst,
            null_mut(),
        );

        let tray_icon = create_tray_icon();

        PANEL_HWND_GLOBAL.store(panel_hwnd, Ordering::SeqCst);
        APP.with(|a| {
            let mut s = a.borrow_mut();
            s.panel_hwnd = panel_hwnd;
            s.osd.hwnd = osd_hwnd;
            s.tray_icon = tray_icon;
        });

        add_tray_icon(panel_hwnd, tray_icon);

        let hhook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook_proc), hinst, 0);
        HOOK_HANDLE_GLOBAL.store(hhook, Ordering::SeqCst);

        if !start_silent {
            show_panel();
        }

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        shutdown_cleanly();
        GdiplusShutdown(gdiplus_token);
        if mutex != 0 {
            CloseHandle(mutex);
        }
    }
}