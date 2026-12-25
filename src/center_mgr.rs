use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::sync::atomic::Ordering;

use crate::state::LAST_ACTIVE_HWND;
use crate::win32::*;

const MIN_RESIZED_W: i32 = 360;
const MIN_RESIZED_H: i32 = 240;

#[derive(Debug, Clone)]
pub(crate) enum CenterOutcome {
    Centered {
        hwnd: HWND,
        title: String,
        resized: bool,
    },
    BlockedAdmin {
        title: String,
    },
    NoActiveWindow,
}

/// Resolves the best visible user window to act on:
/// 1) Tracked last active foreground window (captured via EVENT_SYSTEM_FOREGROUND before tray click)
/// 2) Current foreground window (e.g. CLI --center-once)
/// 3) Topmost visible non-minimized user window in Z-order fallback
pub(crate) fn resolve_active_window(preferred_hwnd: HWND, panel_hwnd: HWND, osd_hwnd: HWND) -> Option<(HWND, String)> {
    if let Some(hwnd) = validate_candidate(preferred_hwnd, panel_hwnd, osd_hwnd) {
        return Some((hwnd, get_clean_short_title(hwnd)));
    }

    let fg = unsafe { GetForegroundWindow() };
    if let Some(hwnd) = validate_candidate(fg, panel_hwnd, osd_hwnd) {
        return Some((hwnd, get_clean_short_title(hwnd)));
    }

    find_topmost_user_window(panel_hwnd, osd_hwnd).map(|h| (h, get_clean_short_title(h)))
}

fn validate_candidate(raw_hwnd: HWND, panel_hwnd: HWND, osd_hwnd: HWND) -> Option<HWND> {
    if raw_hwnd == 0 {
        return None;
    }
    let root = unsafe {
        let r = GetAncestor(raw_hwnd, GA_ROOT);
        if r != 0 { r } else { raw_hwnd }
    };
    if !is_valid_user_window(root, panel_hwnd, osd_hwnd) {
        return None;
    }
    if is_minimized_window(root) {
        return None;
    }
    Some(root)
}

struct ZScanCtx {
    panel_hwnd: HWND,
    osd_hwnd: HWND,
    found: HWND,
}

fn find_topmost_user_window(panel_hwnd: HWND, osd_hwnd: HWND) -> Option<HWND> {
    let mut ctx = ZScanCtx {
        panel_hwnd,
        osd_hwnd,
        found: 0,
    };
    unsafe {
        EnumWindows(Some(z_scan_proc), &mut ctx as *mut ZScanCtx as isize);
    }
    if ctx.found != 0 { Some(ctx.found) } else { None }
}

unsafe extern "system" fn z_scan_proc(hwnd: HWND, lparam: isize) -> i32 {
    let ctx = &mut *(lparam as *mut ZScanCtx);
    if is_valid_user_window(hwnd, ctx.panel_hwnd, ctx.osd_hwnd) && !is_minimized_window(hwnd) {
        ctx.found = hwnd;
        return 0;
    }
    1
}

fn is_minimized_window(hwnd: HWND) -> bool {
    unsafe {
        if IsIconic(hwnd) != 0 {
            return true;
        }
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        if (style & WS_MINIMIZE) != 0 {
            return true;
        }
        let mut wp: WINDOWPLACEMENT = zeroed();
        wp.length = size_of::<WINDOWPLACEMENT>() as u32;
        if GetWindowPlacement(hwnd, &mut wp) != 0 {
            let cmd = wp.show_cmd;
            if cmd == (SW_HIDE as u32)
                || cmd == SW_SHOWMINIMIZED
                || cmd == SW_MINIMIZE
                || cmd == SW_SHOWMINNOACTIVE
                || cmd == SW_FORCEMINIMIZE
            {
                return true;
            }
        }
        let mut rect: RECT = zeroed();
        if GetWindowRect(hwnd, &mut rect) != 0 && rect.left <= -30000 && rect.top <= -30000 {
            return true;
        }
        false
    }
}

fn is_maximized_window(hwnd: HWND) -> bool {
    unsafe {
        if IsZoomed(hwnd) != 0 {
            return true;
        }
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        if (style & WS_MAXIMIZE) != 0 {
            return true;
        }
        let mut wp: WINDOWPLACEMENT = zeroed();
        wp.length = size_of::<WINDOWPLACEMENT>() as u32;
        GetWindowPlacement(hwnd, &mut wp) != 0 && wp.show_cmd == (SW_SHOWMAXIMIZED as u32)
    }
}

fn target_monitor_work_area(hwnd: HWND) -> Option<RECT> {
    unsafe {
        let mut hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if hmon == 0 {
            hmon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        }
        if hmon == 0 {
            return None;
        }
        let mut info: MONITORINFO = zeroed();
        info.cb_size = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(hmon, &mut info) == 0 {
            return None;
        }
        Some(info.rc_work)
    }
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

fn visible_window_size(hwnd: HWND) -> Option<(i32, i32)> {
    unsafe {
        let mut frame_rect: RECT = zeroed();
        let hr = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut frame_rect as *mut RECT as *mut c_void,
            size_of::<RECT>() as u32,
        );
        if hr >= 0 {
            let w = frame_rect.right - frame_rect.left;
            let h = frame_rect.bottom - frame_rect.top;
            if w > 0 && h > 0 {
                return Some((w, h));
            }
        }
        let mut win_rect: RECT = zeroed();
        if GetWindowRect(hwnd, &mut win_rect) != 0 {
            let w = win_rect.right - win_rect.left;
            let h = win_rect.bottom - win_rect.top;
            if w > 0 && h > 0 {
                return Some((w, h));
            }
        }
        None
    }
}

/// Centers and resizes ONLY the active user window on its current monitor.
/// If the active window is maximized, cleanly restores it first so the resize takes effect.
pub(crate) fn center_active_window(
    preferred_hwnd: HWND,
    ratio_percent: u32,
    panel_hwnd: HWND,
    osd_hwnd: HWND,
) -> CenterOutcome {
    let Some((hwnd, title)) = resolve_active_window(preferred_hwnd, panel_hwnd, osd_hwnd) else {
        return CenterOutcome::NoActiveWindow;
    };

    let Some(work) = target_monitor_work_area(hwnd) else {
        return CenterOutcome::NoActiveWindow;
    };
    let work_w = work.right - work.left;
    let work_h = work.bottom - work.top;
    if work_w <= 0 || work_h <= 0 {
        return CenterOutcome::NoActiveWindow;
    }

    let was_maximized = is_maximized_window(hwnd);
    if was_maximized {
        unsafe {
            ShowWindow(hwnd, SW_RESTORE);
        }
        if is_maximized_window(hwnd) {
            return CenterOutcome::BlockedAdmin { title };
        }
    }

    let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) as u32 };
    let is_resizable = (style & WS_THICKFRAME) != 0 || was_maximized;
    let ratio = (ratio_percent.clamp(40, 95) as f64) / 100.0;

    let (visible_w, visible_h) = if is_resizable {
        let tw = ((work_w as f64) * ratio).round() as i32;
        let th = ((work_h as f64) * ratio).round() as i32;
        (
            tw.clamp(MIN_RESIZED_W.min(work_w), work_w),
            th.clamp(MIN_RESIZED_H.min(work_h), work_h),
        )
    } else {
        let Some((cw, ch)) = visible_window_size(hwnd) else {
            return CenterOutcome::NoActiveWindow;
        };
        (cw.clamp(200.min(work_w), work_w), ch.clamp(150.min(work_h), work_h))
    };

    let vis_x = work.left + (work_w - visible_w) / 2;
    let vis_y = work.top + (work_h - visible_h) / 2;

    let pad1 = invisible_border_padding(hwnd);
    let x1 = vis_x - pad1.0;
    let y1 = vis_y - pad1.1;
    let w1 = visible_w + pad1.0 + pad1.2;
    let h1 = visible_h + pad1.1 + pad1.3;

    let flags = SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_FRAMECHANGED;
    let ok = unsafe { SetWindowPos(hwnd, 0, x1, y1, w1, h1, flags) != 0 };
    if !ok {
        return CenterOutcome::BlockedAdmin { title };
    }

    // Second pass after exiting Maximize so settled DWM borders sit dead-center
    let pad2 = invisible_border_padding(hwnd);
    if pad2 != pad1 {
        let x2 = vis_x - pad2.0;
        let y2 = vis_y - pad2.1;
        let w2 = visible_w + pad2.0 + pad2.2;
        let h2 = visible_h + pad2.1 + pad2.3;
        unsafe {
            let _ = SetWindowPos(hwnd, 0, x2, y2, w2, h2, SWP_NOZORDER | SWP_NOOWNERZORDER);
        }
    }

    force_activate_window(hwnd);
    LAST_ACTIVE_HWND.store(hwnd, Ordering::SeqCst);

    CenterOutcome::Centered {
        hwnd,
        title,
        resized: is_resizable,
    }
}