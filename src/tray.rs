use std::mem::{size_of, zeroed};
use std::ptr::null;

use crate::gfx::create_tray_icon_for_mode;
use crate::state::{format_hms, AwakeMode, AwakeUiSnapshot, APP};
use crate::win32::*;

const CMD_TOGGLE_PANEL: u32 = 1001;
const CMD_CENTER_NOW: u32 = 1002;
const CMD_CASCADE_TOGGLE: u32 = 1003;
const CMD_UNPIN_TOPMOST: u32 = 1004;
const CMD_CLEAR_LIST: u32 = 1005;
const CMD_TOGGLE_STARTUP: u32 = 1006;
const CMD_EXIT: u32 = 1007;
const CMD_AWAKE_PROMPT: u32 = 1008;
const CMD_AWAKE_STOP: u32 = 1009;
const CMD_AWAKE_DISPLAY: u32 = 1010;

const RATIO_PRESETS: &[(u32, u32)] = &[
    (2001, 60),
    (2002, 70),
    (2003, 75),
    (2004, 80),
    (2005, 85),
    (2006, 90),
];

pub(crate) enum TrayMenuSelection {
    None,
    TogglePanel(bool),
    PromptAwake,
    StopAwake,
    ToggleAwakeDisplay,
    CenterNow(bool),
    SetCenterRatio(u32),
    ToggleCascade,
    UnpinAllTopMost,
    ClearList,
    ToggleStartup(bool),
    Exit,
}

pub(crate) fn build_tray_tooltip(snap: &AwakeUiSnapshot) -> String {
    match snap.mode {
        AwakeMode::Off => "TopHop — Switch, float on top & tidy windows".to_string(),
        AwakeMode::System => format!("TopHop — System Awake ({} left)", format_hms(snap.remaining_secs)),
        AwakeMode::Display => format!("TopHop — Display & Lock Awake ({} left)", format_hms(snap.remaining_secs)),
    }
}

pub(crate) fn add_tray_icon(hwnd: HWND, hicon: HICON, tip: &str) {
    unsafe {
        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cb_size = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hwnd = hwnd;
        nid.u_id = 1;
        nid.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.u_callback_message = WM_APP_TRAY;
        nid.h_icon = hicon;
        for (i, ch) in tip.encode_utf16().take(127).enumerate() {
            nid.sz_tip[i] = ch;
        }
        Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

pub(crate) fn sync_tray_icon_and_tip() {
    let (hwnd, snap, mode_changed) = APP.with(|a| {
        let s = a.borrow();
        let snap = s.awake.ui_snapshot();
        let changed = snap.mode != s.awake.tray_mode;
        (s.panel_hwnd, snap, changed)
    });
    if hwnd == 0 {
        return;
    }

    let tip = build_tray_tooltip(&snap);

    if mode_changed {
        let new_icon = create_tray_icon_for_mode(snap.mode);
        let old_icon = APP.with(|a| {
            let mut s = a.borrow_mut();
            let old = s.tray_icon;
            if new_icon != 0 {
                s.tray_icon = new_icon;
            }
            s.awake.tray_mode = snap.mode;
            old
        });

        let active_icon = if new_icon != 0 { new_icon } else { old_icon };
        unsafe {
            let mut nid: NOTIFYICONDATAW = zeroed();
            nid.cb_size = size_of::<NOTIFYICONDATAW>() as u32;
            nid.hwnd = hwnd;
            nid.u_id = 1;
            nid.u_flags = NIF_ICON | NIF_TIP;
            nid.h_icon = active_icon;
            for (i, ch) in tip.encode_utf16().take(127).enumerate() {
                nid.sz_tip[i] = ch;
            }
            Shell_NotifyIconW(NIM_MODIFY, &nid);
            if new_icon != 0 && old_icon != 0 {
                DestroyIcon(old_icon);
            }
        }
    } else {
        unsafe {
            let mut nid: NOTIFYICONDATAW = zeroed();
            nid.cb_size = size_of::<NOTIFYICONDATAW>() as u32;
            nid.hwnd = hwnd;
            nid.u_id = 1;
            nid.u_flags = NIF_TIP;
            for (i, ch) in tip.encode_utf16().take(127).enumerate() {
                nid.sz_tip[i] = ch;
            }
            Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }
}

pub(crate) fn remove_tray_icon(hwnd: HWND) {
    unsafe {
        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cb_size = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hwnd = hwnd;
        nid.u_id = 1;
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

pub(crate) fn popup_tray_menu(hwnd: HWND) -> TrayMenuSelection {
    let (visible, top_count, pin_count, cfg, awake) = APP.with(|a| {
        let s = a.borrow();
        (
            unsafe { IsWindowVisible(hwnd) != 0 },
            s.topmost_windows.len(),
            s.windows.len(),
            s.config,
            s.awake.ui_snapshot(),
        )
    });
    let startup_on = is_startup_enabled();

    unsafe {
        let hmenu = CreatePopupMenu();
        if hmenu == 0 {
            return TrayMenuSelection::None;
        }
        let open_txt = if visible { "Hide TopHop Panel" } else { "Open TopHop Panel" };
        AppendMenuW(hmenu, MF_STRING, CMD_TOGGLE_PANEL as usize, to_wide(open_txt).as_ptr());

        AppendMenuW(hmenu, MF_SEPARATOR, 0, null());

        if awake.mode != AwakeMode::Off {
            let stop_txt = format!("Stop Keep Awake ({} left)", format_hms(awake.remaining_secs));
            AppendMenuW(hmenu, MF_STRING, CMD_AWAKE_STOP as usize, to_wide(&stop_txt).as_ptr());
            AppendMenuW(hmenu, MF_STRING, CMD_AWAKE_PROMPT as usize, to_wide("Change Keep Awake Hours...").as_ptr());
            let disp_flags = if awake.keep_display { MF_STRING | MF_CHECKED } else { MF_STRING };
            AppendMenuW(
                hmenu,
                disp_flags,
                CMD_AWAKE_DISPLAY as usize,
                to_wide("Keep Display & Lock Awake (session)").as_ptr(),
            );
        } else {
            AppendMenuW(hmenu, MF_STRING, CMD_AWAKE_PROMPT as usize, to_wide("Keep Awake (Enter Hours)...").as_ptr());
        }

        AppendMenuW(hmenu, MF_SEPARATOR, 0, null());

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
            CMD_TOGGLE_PANEL => TrayMenuSelection::TogglePanel(visible),
            CMD_AWAKE_PROMPT => TrayMenuSelection::PromptAwake,
            CMD_AWAKE_STOP => TrayMenuSelection::StopAwake,
            CMD_AWAKE_DISPLAY => TrayMenuSelection::ToggleAwakeDisplay,
            CMD_CENTER_NOW => TrayMenuSelection::CenterNow(visible),
            CMD_CASCADE_TOGGLE => TrayMenuSelection::ToggleCascade,
            CMD_UNPIN_TOPMOST => TrayMenuSelection::UnpinAllTopMost,
            CMD_CLEAR_LIST => TrayMenuSelection::ClearList,
            CMD_TOGGLE_STARTUP => TrayMenuSelection::ToggleStartup(startup_on),
            CMD_EXIT => TrayMenuSelection::Exit,
            other => {
                if let Some(&(_, pct)) = RATIO_PRESETS.iter().find(|&&(id, _)| id == other) {
                    TrayMenuSelection::SetCenterRatio(pct)
                } else {
                    TrayMenuSelection::None
                }
            }
        }
    }
}