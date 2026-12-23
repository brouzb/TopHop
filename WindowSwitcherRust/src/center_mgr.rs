#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::ffi::c_void;
use std::mem::{size_of, zeroed};

type HWND = isize;
type HMONITOR = isize;
type WNDENUMPROC = Option<unsafe extern "system" fn(HWND, isize) -> i32>;

const CASCADE_STEP_PX: i32 = 24;
const MAX_CASCADE_STEPS: i32 = 5;
const FULLSCREEN_TOLERANCE_PX: i32 = 12;

const GWL_STYLE: i32 = -16;
const GWL_EXSTYLE: i32 = -20;
const GW_OWNER: u32 = 4;

const WS_CHILD: u32 = 0x4000_0000;
const WS_DISABLED: u32 = 0x0800_0000;
const WS_MINIMIZE: u32 = 0x2000_0000;
const WS_MAXIMIZE: u32 = 0x0100_0000;
const WS_THICKFRAME: u32 = 0x0004_0000;

const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const WS_EX_APPWINDOW: u32 = 0x0004_0000;
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;

const SW_HIDE: u32 = 0;
const SW_SHOWMINIMIZED: u32 = 2;
const SW_SHOWMAXIMIZED: u32 = 3;
const SW_MINIMIZE: u32 = 6;
const SW_SHOWMINNOACTIVE: u32 = 7;
const SW_FORCEMINIMIZE: u32 = 11;

const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOACTIVATE: u32 = 0x0010;
const SWP_NOOWNERZORDER: u32 = 0x0200;

const MONITOR_DEFAULTTOPRIMARY: u32 = 1;
const MONITOR_DEFAULTTONEAREST: u32 = 2;

const DWMWA_EXTENDED_FRAME_BOUNDS: u32 = 9;
const DWMWA_CLOAKED: u32 = 14;

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct POINT {
    x: i32,
    y: i32,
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

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcessId() -> u32;
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmGetWindowAttribute(
        hwnd: HWND,
        dw_attribute: u32,
        pv_attribute: *mut c_void,
        cb_attribute: u32,
    ) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn EnumWindows(lp_enum_func: WNDENUMPROC, lparam: isize) -> i32;
    fn IsWindowVisible(hwnd: HWND) -> i32;
    fn IsIconic(hwnd: HWND) -> i32;
    fn IsZoomed(hwnd: HWND) -> i32;
    fn GetWindowThreadProcessId(hwnd: HWND, pid: *mut u32) -> u32;
    fn GetWindowLongW(hwnd: HWND, index: i32) -> i32;
    fn GetWindow(hwnd: HWND, cmd: u32) -> HWND;
    fn GetWindowTextLengthW(hwnd: HWND) -> i32;
    fn GetWindowTextW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    fn GetClassNameW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
    fn GetWindowPlacement(hwnd: HWND, wp: *mut WINDOWPLACEMENT) -> i32;
    fn GetWindowRect(hwnd: HWND, rect: *mut RECT) -> i32;
    fn SetWindowPos(
        hwnd: HWND,
        insert_after: HWND,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        flags: u32,
    ) -> i32;
    fn MonitorFromPoint(pt: POINT, flags: u32) -> HMONITOR;
    fn MonitorFromWindow(hwnd: HWND, flags: u32) -> HMONITOR;
    fn GetMonitorInfoW(hmon: HMONITOR, info: *mut MONITORINFO) -> i32;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct CenterReport {
    pub moved: usize,
    pub skipped: usize,
}

struct EnumContext {
    own_pid: u32,
    primary_monitor: HMONITOR,
    work_area: RECT,
    target_w: i32,
    target_h: i32,
    cascade: bool,
    report: CenterReport,
}

pub fn center_all_windows(ratio_percent: u32, cascade: bool) -> CenterReport {
    let ratio = (ratio_percent.clamp(40, 95) as f64) / 100.0;
    let Some((primary_monitor, work_area)) = primary_work_area() else {
        return CenterReport::default();
    };

    let work_w = work_area.right - work_area.left;
    let work_h = work_area.bottom - work_area.top;
    if work_w <= 0 || work_h <= 0 {
        return CenterReport::default();
    }

    let mut ctx = EnumContext {
        own_pid: unsafe { GetCurrentProcessId() },
        primary_monitor,
        work_area,
        target_w: ((work_w as f64) * ratio).round() as i32,
        target_h: ((work_h as f64) * ratio).round() as i32,
        cascade,
        report: CenterReport::default(),
    };

    unsafe {
        EnumWindows(Some(enum_windows_proc), &mut ctx as *mut EnumContext as isize);
    }

    ctx.report
}

fn primary_work_area() -> Option<(HMONITOR, RECT)> {
    unsafe {
        let hmon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        if hmon == 0 {
            return None;
        }
        let mut info: MONITORINFO = zeroed();
        info.cb_size = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(hmon, &mut info) == 0 {
            return None;
        }
        Some((hmon, info.rc_work))
    }
}

unsafe extern "system" fn enum_windows_proc(hwnd: HWND, lparam: isize) -> i32 {
    let ctx = &mut *(lparam as *mut EnumContext);

    if !is_eligible_window(hwnd, ctx.own_pid) {
        ctx.report.skipped += 1;
        return 1;
    }

    let step = if ctx.cascade {
        (ctx.report.moved as i32) % MAX_CASCADE_STEPS
    } else {
        0
    };

    if center_single_window(hwnd, ctx, step) {
        ctx.report.moved += 1;
    } else {
        ctx.report.skipped += 1;
    }

    1
}

fn is_eligible_window(hwnd: HWND, own_pid: u32) -> bool {
    unsafe {
        if IsWindowVisible(hwnd) == 0 {
            return false;
        }

        if is_maximized_or_minimized(hwnd) {
            return false;
        }

        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == own_pid {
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

        let title = get_window_title(hwnd, title_len);
        if title.is_empty() || title == "Program Manager" {
            return false;
        }

        let class_name = get_window_class(hwnd);
        if is_ignored_class(&class_name) {
            return false;
        }

        true
    }
}

fn is_maximized_or_minimized(hwnd: HWND) -> bool {
    unsafe {
        // Layer 1: Standard Win32 state
        if IsIconic(hwnd) != 0 || IsZoomed(hwnd) != 0 {
            return true;
        }

        // Layer 2: Style bits
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        if (style & (WS_MINIMIZE | WS_MAXIMIZE)) != 0 {
            return true;
        }

        // Layer 3: Window placement
        let mut wp: WINDOWPLACEMENT = zeroed();
        wp.length = size_of::<WINDOWPLACEMENT>() as u32;
        if GetWindowPlacement(hwnd, &mut wp) != 0 {
            let cmd = wp.show_cmd;
            if cmd == SW_HIDE
                || cmd == SW_SHOWMINIMIZED
                || cmd == SW_SHOWMAXIMIZED
                || cmd == SW_MINIMIZE
                || cmd == SW_SHOWMINNOACTIVE
                || cmd == SW_FORCEMINIMIZE
            {
                return true;
            }
        }

        // Layer 4: Extended visible frame bounds vs work/monitor rect + offscreen minimized check
        let mut win_rect: RECT = zeroed();
        if GetWindowRect(hwnd, &mut win_rect) != 0 {
            if win_rect.left <= -30000 && win_rect.top <= -30000 {
                return true;
            }

            let mut frame_rect = win_rect;
            let hr = DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                &mut frame_rect as *mut RECT as *mut c_void,
                size_of::<RECT>() as u32,
            );
            let vis = if hr >= 0 { frame_rect } else { win_rect };

            let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if hmon != 0 {
                let mut mon_info: MONITORINFO = zeroed();
                mon_info.cb_size = size_of::<MONITORINFO>() as u32;
                if GetMonitorInfoW(hmon, &mut mon_info) != 0 {
                    if matches_rect(&vis, &mon_info.rc_work, FULLSCREEN_TOLERANCE_PX)
                        || matches_rect(&vis, &mon_info.rc_monitor, FULLSCREEN_TOLERANCE_PX)
                    {
                        return true;
                    }
                }
            }
        }

        false
    }
}

fn matches_rect(window_rect: &RECT, target: &RECT, tolerance: i32) -> bool {
    (window_rect.left - target.left).abs() <= tolerance
        && (window_rect.top - target.top).abs() <= tolerance
        && (window_rect.right - target.right).abs() <= tolerance
        && (window_rect.bottom - target.bottom).abs() <= tolerance
}

fn is_window_cloaked(hwnd: HWND) -> bool {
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

fn get_window_title(hwnd: HWND, expected_len: i32) -> String {
    let mut buf = vec![0u16; (expected_len as usize) + 2];
    let copied = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if copied <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..copied as usize])
}

fn get_window_class(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let copied = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if copied <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..copied as usize])
}

fn is_ignored_class(class_name: &str) -> bool {
    matches!(
        class_name,
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "DV2ControlHost"
            | "SysShadow"
            | "Windows.UI.Core.CoreWindow"
            | "NotifyIconOverflowWindow"
            | "TaskListThumbnailWnd"
    )
}

fn invisible_border_padding(hwnd: HWND) -> (i32, i32, i32, i32) {
    unsafe {
        let mut win_rect: RECT = zeroed();
        let mut frame_rect: RECT = zeroed();

        if GetWindowRect(hwnd, &mut win_rect) == 0 {
            return (0, 0, 0, 0);
        }

        let hr = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut frame_rect as *mut RECT as *mut c_void,
            size_of::<RECT>() as u32,
        );
        if hr < 0 {
            return (0, 0, 0, 0);
        }

        let pad_left = (frame_rect.left - win_rect.left).clamp(0, 32);
        let pad_top = (frame_rect.top - win_rect.top).clamp(0, 32);
        let pad_right = (win_rect.right - frame_rect.right).clamp(0, 32);
        let pad_bottom = (win_rect.bottom - frame_rect.bottom).clamp(0, 32);

        (pad_left, pad_top, pad_right, pad_bottom)
    }
}

fn center_single_window(hwnd: HWND, ctx: &EnumContext, cascade_step: i32) -> bool {
    unsafe {
        if IsWindowVisible(hwnd) == 0 || is_maximized_or_minimized(hwnd) {
            return false;
        }

        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let is_resizable = (style & WS_THICKFRAME) != 0;

        let work = ctx.work_area;
        let work_w = work.right - work.left;
        let work_h = work.bottom - work.top;

        let (visible_w, visible_h) = if is_resizable {
            (ctx.target_w, ctx.target_h)
        } else {
            let mut cur: RECT = zeroed();
            if GetWindowRect(hwnd, &mut cur) == 0 {
                return false;
            }
            let cur_w = (cur.right - cur.left).clamp(200, work_w);
            let cur_h = (cur.bottom - cur.top).clamp(150, work_h);
            (cur_w, cur_h)
        };

        let (pad_l, pad_t, pad_r, pad_b) = invisible_border_padding(hwnd);
        let offset = cascade_step * CASCADE_STEP_PX;

        let vis_x = (work.left + (work_w - visible_w) / 2 + offset)
            .clamp(work.left, (work.right - visible_w).max(work.left));
        let vis_y = (work.top + (work_h - visible_h) / 2 + offset)
            .clamp(work.top, (work.bottom - visible_h).max(work.top));

        let x = vis_x - pad_l;
        let y = vis_y - pad_t;
        let w = visible_w + pad_l + pad_r;
        let h = visible_h + pad_t + pad_b;

        let prev_mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER;

        let ok = SetWindowPos(hwnd, 0, x, y, w, h, flags) != 0;
        if ok && prev_mon != 0 && prev_mon != ctx.primary_monitor {
            if !is_maximized_or_minimized(hwnd) {
                let _ = SetWindowPos(hwnd, 0, x, y, w, h, flags);
            }
        }
        ok
    }
}