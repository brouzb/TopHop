#![windows_subsystem = "windows"]

mod center_mgr;
mod config;
mod gfx;
mod hook;
mod osd;
mod power;
mod state;
mod tray;
mod ui_panel;
mod win32;

use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use center_mgr::CenterOutcome;
use config::{AppConfig, SessionRecord};
use state::*;
use tray::TrayMenuSelection;
use ui_panel::{hit_test, render_panel, rerender_panel_if_visible};
use win32::*;

fn get_active_window() -> HWND {
    let (panel_hwnd, osd_hwnd) = APP.with(|a| {
        let s = a.borrow();
        (s.panel_hwnd, s.osd.hwnd)
    });
    get_valid_active_window(panel_hwnd, osd_hwnd)
}

fn persist_topmost_session() {
    let records: Vec<SessionRecord> = APP.with(|a| {
        a.borrow()
            .topmost_windows
            .iter()
            .map(|e| SessionRecord { hwnd: e.hwnd, pid: e.pid })
            .collect()
    });
    if records.is_empty() {
        config::clear_pinned_session();
    } else {
        config::save_pinned_session(&records);
    }
}

/// Recovers TopHop-pinned windows left behind after an unexpected crash or Force-Kill,
/// validating HWND liveness, matching PID (prevents HWND reuse bugs), and live WS_EX_TOPMOST.
fn recover_topmost_session() {
    let saved = config::load_pinned_session();
    if saved.is_empty() {
        return;
    }

    let mut recovered: Vec<TopMostEntry> = Vec::new();
    for rec in saved {
        if rec.hwnd == 0 || rec.pid == 0 {
            continue;
        }
        if unsafe { IsWindow(rec.hwnd) == 0 } {
            continue;
        }
        let actual_pid = get_window_pid(rec.hwnd);
        if actual_pid != rec.pid || !is_window_topmost(rec.hwnd) {
            continue;
        }
        if !recovered.iter().any(|e| e.hwnd == rec.hwnd) {
            recovered.push(TopMostEntry {
                hwnd: rec.hwnd,
                pid: actual_pid,
                title: get_clean_short_title(rec.hwnd),
            });
        }
    }

    APP.with(|a| {
        a.borrow_mut().topmost_windows = recovered;
    });
    persist_topmost_session();
}

fn refresh_windows_state() {
    let (panel_hwnd, osd_hwnd) = APP.with(|a| {
        let s = a.borrow();
        (s.panel_hwnd, s.osd.hwnd)
    });

    let preferred = LAST_ACTIVE_HWND.load(Ordering::Relaxed);
    let resolved = center_mgr::resolve_active_window(preferred, panel_hwnd, osd_hwnd);

    let topmost_pruned = APP.with(|a| {
        let mut s = a.borrow_mut();

        s.windows.retain(|w| unsafe { IsWindow(w.hwnd) != 0 });
        for w in &mut s.windows {
            w.title = get_clean_short_title(w.hwnd);
            w.is_topmost = is_window_topmost(w.hwnd);
        }

        let before = s.topmost_windows.len();
        s.topmost_windows.retain(|e| {
            let alive = unsafe { IsWindow(e.hwnd) != 0 };
            alive && get_window_pid(e.hwnd) == e.pid && is_window_topmost(e.hwnd)
        });
        for e in &mut s.topmost_windows {
            e.title = get_clean_short_title(e.hwnd);
        }
        let pruned = s.topmost_windows.len() != before;

        match resolved {
            Some((hwnd, title)) => {
                s.active_target_hwnd = hwnd;
                s.active_target_title = title;
                LAST_ACTIVE_HWND.store(hwnd, Ordering::SeqCst);
            }
            None => {
                s.active_target_hwnd = 0;
                s.active_target_title.clear();
            }
        }
        pruned
    });

    if topmost_pruned {
        persist_topmost_session();
    }
}

// --- Panel Visibility ---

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
    let hwnd = APP.with(|a| {
        let mut s = a.borrow_mut();
        s.hovered_idx = None;
        s.awake.input_open = false;
        s.awake.input_text.clear();
        s.awake.input_cursor = 0;
        s.awake.input_select_all = false;
        s.awake.input_error = false;
        s.panel_hwnd
    });
    if hwnd != 0 {
        unsafe {
            KillTimer(hwnd, TIMER_CARET_BLINK);
            ShowWindow(hwnd, SW_HIDE);
        }
    }
}

// --- Timed Keep-Awake Input & Actions ---

fn reset_caret_blink(hwnd: HWND) {
    APP.with(|a| a.borrow_mut().awake.caret_visible = true);
    if hwnd != 0 {
        unsafe {
            KillTimer(hwnd, TIMER_CARET_BLINK);
            SetTimer(hwnd, TIMER_CARET_BLINK, 530, null());
        }
    }
}

fn enter_awake_input(reposition_to_tray: bool) {
    refresh_windows_state();
    let hwnd = APP.with(|a| {
        let mut s = a.borrow_mut();
        s.awake.input_open = true;
        s.awake.input_text.clear();
        s.awake.input_cursor = 0;
        s.awake.input_select_all = false;
        s.awake.input_error = false;
        s.awake.caret_visible = true;
        s.hovered_idx = None;
        s.panel_hwnd
    });

    if hwnd == 0 {
        return;
    }

    let was_visible = unsafe { IsWindowVisible(hwnd) != 0 };
    render_panel(reposition_to_tray || !was_visible);

    unsafe {
        if !was_visible {
            ShowWindow(hwnd, SW_SHOW);
        }
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_TOPMOST_FLAGS);
        SetForegroundWindow(hwnd);
        SetFocus(hwnd);
    }
    reset_caret_blink(hwnd);
}

fn cancel_awake_input() {
    let hwnd = APP.with(|a| {
        let mut s = a.borrow_mut();
        s.awake.input_open = false;
        s.awake.input_text.clear();
        s.awake.input_cursor = 0;
        s.awake.input_select_all = false;
        s.awake.input_error = false;
        s.hovered_idx = None;
        s.panel_hwnd
    });
    if hwnd != 0 {
        unsafe { KillTimer(hwnd, TIMER_CARET_BLINK); }
    }
    rerender_panel_if_visible();
}

fn confirm_awake_input() {
    let parsed = APP.with(|a| parse_hours_input(&a.borrow().awake.input_text));
    match parsed {
        ParsedHours::Valid(secs) => action_start_awake_secs(secs, true),
        _ => {
            let hwnd = APP.with(|a| {
                let mut s = a.borrow_mut();
                s.awake.input_error = true;
                s.panel_hwnd
            });
            reset_caret_blink(hwnd);
            rerender_panel_if_visible();
        }
    }
}

fn handle_awake_char(ch: char) {
    let Some(norm) = normalize_input_char(ch) else {
        return;
    };
    let hwnd = APP.with(|a| {
        let mut s = a.borrow_mut();
        if !s.awake.input_open {
            return 0;
        }
        if s.awake.input_select_all {
            s.awake.input_text.clear();
            s.awake.input_cursor = 0;
            s.awake.input_select_all = false;
        }
        if norm == '.' && s.awake.input_text.contains('.') {
            return s.panel_hwnd;
        }
        if s.awake.input_text.len() >= MAX_INPUT_LEN {
            return s.panel_hwnd;
        }
        let pos = s.awake.input_cursor.min(s.awake.input_text.len());
        s.awake.input_text.insert(pos, norm);
        s.awake.input_cursor = pos + 1;
        s.awake.input_error = false;
        s.panel_hwnd
    });
    if hwnd != 0 {
        reset_caret_blink(hwnd);
        rerender_panel_if_visible();
    }
}

fn handle_awake_keydown(vk: usize) -> bool {
    let is_open = APP.with(|a| a.borrow().awake.input_open);
    if !is_open {
        return false;
    }

    let ctrl = is_async_down(VK_CONTROL) || is_async_down(VK_LCONTROL) || is_async_down(VK_RCONTROL);

    match vk {
        VK_RETURN => {
            confirm_awake_input();
            return true;
        }
        VK_ESCAPE => {
            cancel_awake_input();
            return true;
        }
        VK_BACK => {
            let hwnd = APP.with(|a| {
                let mut s = a.borrow_mut();
                if ctrl || s.awake.input_select_all {
                    s.awake.input_text.clear();
                    s.awake.input_cursor = 0;
                    s.awake.input_select_all = false;
                } else if s.awake.input_cursor > 0 && s.awake.input_cursor <= s.awake.input_text.len() {
                    let del_idx = s.awake.input_cursor - 1;
                    s.awake.input_text.remove(del_idx);
                    s.awake.input_cursor = del_idx;
                }
                s.awake.input_error = false;
                s.panel_hwnd
            });
            reset_caret_blink(hwnd);
            rerender_panel_if_visible();
            return true;
        }
        VK_DELETE => {
            let hwnd = APP.with(|a| {
                let mut s = a.borrow_mut();
                if s.awake.input_select_all {
                    s.awake.input_text.clear();
                    s.awake.input_cursor = 0;
                    s.awake.input_select_all = false;
                } else if s.awake.input_cursor < s.awake.input_text.len() {
                    let idx = s.awake.input_cursor;
                    s.awake.input_text.remove(idx);
                }
                s.awake.input_error = false;
                s.panel_hwnd
            });
            reset_caret_blink(hwnd);
            rerender_panel_if_visible();
            return true;
        }
        VK_LEFT => {
            let hwnd = APP.with(|a| {
                let mut s = a.borrow_mut();
                if s.awake.input_select_all {
                    s.awake.input_select_all = false;
                    s.awake.input_cursor = 0;
                } else {
                    s.awake.input_cursor = s.awake.input_cursor.saturating_sub(1);
                }
                s.panel_hwnd
            });
            reset_caret_blink(hwnd);
            rerender_panel_if_visible();
            return true;
        }
        VK_RIGHT => {
            let hwnd = APP.with(|a| {
                let mut s = a.borrow_mut();
                if s.awake.input_select_all {
                    s.awake.input_select_all = false;
                    s.awake.input_cursor = s.awake.input_text.len();
                } else {
                    s.awake.input_cursor = (s.awake.input_cursor + 1).min(s.awake.input_text.len());
                }
                s.panel_hwnd
            });
            reset_caret_blink(hwnd);
            rerender_panel_if_visible();
            return true;
        }
        VK_HOME => {
            let hwnd = APP.with(|a| {
                let mut s = a.borrow_mut();
                s.awake.input_select_all = false;
                s.awake.input_cursor = 0;
                s.panel_hwnd
            });
            reset_caret_blink(hwnd);
            rerender_panel_if_visible();
            return true;
        }
        VK_END => {
            let hwnd = APP.with(|a| {
                let mut s = a.borrow_mut();
                s.awake.input_select_all = false;
                s.awake.input_cursor = s.awake.input_text.len();
                s.panel_hwnd
            });
            reset_caret_blink(hwnd);
            rerender_panel_if_visible();
            return true;
        }
        VK_KEY_A if ctrl => {
            let hwnd = APP.with(|a| {
                let mut s = a.borrow_mut();
                if !s.awake.input_text.is_empty() {
                    s.awake.input_select_all = true;
                    s.awake.input_cursor = s.awake.input_text.len();
                }
                s.panel_hwnd
            });
            reset_caret_blink(hwnd);
            rerender_panel_if_visible();
            return true;
        }
        VK_KEY_V if ctrl => {
            let hwnd = APP.with(|a| a.borrow().panel_hwnd);
            if let Some(clip) = read_clipboard_text(hwnd) {
                APP.with(|a| {
                    let mut s = a.borrow_mut();
                    if s.awake.input_select_all {
                        s.awake.input_text.clear();
                        s.awake.input_cursor = 0;
                        s.awake.input_select_all = false;
                    }
                    for raw_ch in clip.chars() {
                        if s.awake.input_text.len() >= MAX_INPUT_LEN {
                            break;
                        }
                        if let Some(norm) = normalize_input_char(raw_ch) {
                            if norm == '.' && s.awake.input_text.contains('.') {
                                continue;
                            }
                            let pos = s.awake.input_cursor.min(s.awake.input_text.len());
                            s.awake.input_text.insert(pos, norm);
                            s.awake.input_cursor = pos + 1;
                        }
                    }
                    s.awake.input_error = false;
                });
                reset_caret_blink(hwnd);
                rerender_panel_if_visible();
            }
            return true;
        }
        _ => {}
    }
    false
}

fn action_start_awake_secs(secs: u64, notify_osd: bool) {
    let clamped = secs.clamp(MIN_AWAKE_SECS, (MAX_AWAKE_HOURS as u64) * 3600);
    let (hwnd, keep_display) = APP.with(|a| {
        let mut s = a.borrow_mut();
        s.awake.active = true;
        s.awake.total_secs = clamped;
        s.awake.ends_at = Some(Instant::now() + Duration::from_secs(clamped));
        s.awake.last_pulse = Instant::now();
        s.awake.input_open = false;
        s.awake.input_text.clear();
        s.awake.input_cursor = 0;
        s.awake.input_select_all = false;
        s.awake.input_error = false;
        let kd = s.awake.keep_display;
        s.awake.engine.apply(true, kd);
        s.hovered_idx = None;
        (s.panel_hwnd, kd)
    });

    if hwnd != 0 {
        unsafe {
            KillTimer(hwnd, TIMER_CARET_BLINK);
            KillTimer(hwnd, TIMER_AWAKE_TICK);
            SetTimer(hwnd, TIMER_AWAKE_TICK, 1000, null());
        }
    }

    tray::sync_tray_icon_and_tip();
    rerender_panel_if_visible();

    if notify_osd {
        let dur = format_human_duration(clamped);
        if keep_display {
            osd::show_osd("Display Awake", &format!("{dur} · screen & lock blocked"), 0xFF3A2E1A, 0xFFFFBE4F, 0);
        } else {
            osd::show_osd("System Awake", &format!("{dur} · display & lock normal"), 0xFF1B3A36, 0xFF76D6C8, 0);
        }
    }
}

fn action_stop_awake(expired: bool, notify_osd: bool) {
    let (hwnd, was_active) = APP.with(|a| {
        let mut s = a.borrow_mut();
        let was = s.awake.active;
        s.awake.active = false;
        s.awake.keep_display = false;
        s.awake.total_secs = 0;
        s.awake.ends_at = None;
        s.awake.engine.apply(false, false);
        s.hovered_idx = None;
        (s.panel_hwnd, was)
    });

    if hwnd != 0 {
        unsafe { KillTimer(hwnd, TIMER_AWAKE_TICK); }
    }

    tray::sync_tray_icon_and_tip();
    rerender_panel_if_visible();

    if notify_osd && was_active {
        if expired {
            osd::show_osd("Awake Ended", "Timer finished · power normal", 0xFF262B32, 0xFFC8CFD8, 0);
        } else {
            osd::show_osd("Awake Off", "Normal power rules active", 0xFF262B32, 0xFFC8CFD8, 0);
        }
    }
}

fn action_toggle_awake_display(notify_osd: bool) {
    let (hwnd, is_active, keep_display, is_input_open) = APP.with(|a| {
        let mut s = a.borrow_mut();
        s.awake.keep_display = !s.awake.keep_display;
        let active = s.awake.active;
        let kd = s.awake.keep_display;
        let open = s.awake.input_open;
        s.awake.engine.apply(active, kd);
        s.awake.last_pulse = Instant::now();
        s.hovered_idx = None;
        (s.panel_hwnd, active, kd, open)
    });

    if is_input_open && hwnd != 0 {
        unsafe { SetFocus(hwnd); }
        reset_caret_blink(hwnd);
    }

    tray::sync_tray_icon_and_tip();
    rerender_panel_if_visible();

    if notify_osd && !is_input_open && is_active {
        if keep_display {
            osd::show_osd("Display Awake", "Screen & auto-lock now blocked", 0xFF3A2E1A, 0xFFFFBE4F, 0);
        } else {
            osd::show_osd("System Only", "Display & auto-lock restored", 0xFF1B3A36, 0xFF76D6C8, 0);
        }
    }
}

fn on_awake_tick() {
    enum TickResult { Idle, Expired, Running }

    let res = APP.with(|a| {
        let mut s = a.borrow_mut();
        if !s.awake.active {
            return TickResult::Idle;
        }
        match s.awake.ends_at {
            Some(end) if Instant::now() >= end => return TickResult::Expired,
            None => return TickResult::Expired,
            _ => {}
        }

        if s.awake.keep_display && s.awake.last_pulse.elapsed() >= Duration::from_secs(30) {
            s.awake.last_pulse = Instant::now();
            s.awake.engine.pulse_display_if_needed(true, true);
        }
        TickResult::Running
    });

    match res {
        TickResult::Idle => {
            let hwnd = APP.with(|a| a.borrow().panel_hwnd);
            if hwnd != 0 {
                unsafe { KillTimer(hwnd, TIMER_AWAKE_TICK); }
            }
        }
        TickResult::Expired => action_stop_awake(true, true),
        TickResult::Running => {
            tray::sync_tray_icon_and_tip();
            rerender_panel_if_visible();
        }
    }
}

// --- Window Switcher, Always-on-Top & Active Window Centering ---

fn action_toggle_pin_active() {
    let active = get_active_window();
    if active == 0 {
        return;
    }
    LAST_ACTIVE_HWND.store(active, Ordering::SeqCst);
    let title = get_clean_short_title(active);
    let top = is_window_topmost(active);

    enum Outcome { Removed(usize), Full, Added(usize) }

    let outcome = APP.with(|a| {
        let mut s = a.borrow_mut();
        if let Some(pos) = s.windows.iter().position(|w| w.hwnd == active) {
            s.windows.remove(pos);
            Outcome::Removed(s.windows.len())
        } else if s.windows.len() >= MAX_PINNED {
            Outcome::Full
        } else {
            s.windows.push(WindowEntry { hwnd: active, title: title.clone(), is_topmost: top });
            Outcome::Added(s.windows.len())
        }
    });

    match outcome {
        Outcome::Removed(c) => osd::show_osd("Removed", &format!("{title} ({c}/{MAX_PINNED})"), 0xFF3F2426, 0xFFF2B8B5, active),
        Outcome::Full => osd::show_osd("Full", &format!("Max {MAX_PINNED} windows"), 0xFF3A3122, 0xFFE8C58E, active),
        Outcome::Added(c) => osd::show_osd("Pinned", &format!("{title} ({c}/{MAX_PINNED})"), 0xFF1B3A36, 0xFF76D6C8, active),
    }
    APP.with(|a| a.borrow_mut().hovered_idx = None);
    rerender_panel_if_visible();
}

fn action_cycle_windows() {
    refresh_windows_state();
    let current = get_active_window();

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
        LAST_ACTIVE_HWND.store(hwnd, Ordering::SeqCst);
        osd::show_osd(&format!("{num}/{total}"), &title, 0xFF1B3A36, 0xFFB8F2E8, hwnd);
    } else {
        osd::show_osd("Empty", "No pinned windows", 0xFF262B32, 0xFFC8CFD8, unsafe { GetForegroundWindow() });
    }
    rerender_panel_if_visible();
}

fn action_reset_list(badge: &str) {
    APP.with(|a| {
        let mut s = a.borrow_mut();
        s.windows.clear();
        s.hovered_idx = None;
    });
    osd::show_osd(badge, "Switch list cleared", 0xFF262B32, 0xFFC8CFD8, unsafe { GetForegroundWindow() });
    rerender_panel_if_visible();
}

fn action_toggle_topmost(hwnd: HWND) {
    if hwnd == 0 || unsafe { IsWindow(hwnd) == 0 } {
        return;
    }
    let title = get_clean_short_title(hwnd);
    let pid = get_window_pid(hwnd);
    let target_top = !is_window_topmost(hwnd);

    unsafe {
        SetWindowPos(
            hwnd,
            if target_top { HWND_TOPMOST } else { HWND_NOTOPMOST },
            0, 0, 0, 0,
            SWP_TOPMOST_FLAGS,
        );
    }

    let actual_top = is_window_topmost(hwnd);
    if actual_top != target_top {
        osd::show_osd("Blocked", &format!("{title} (Admin)"), 0xFF3F2426, 0xFFF2B8B5, hwnd);
        return;
    }

    APP.with(|a| {
        let mut s = a.borrow_mut();
        if actual_top {
            if let Some(existing) = s.topmost_windows.iter_mut().find(|e| e.hwnd == hwnd) {
                existing.pid = pid;
                existing.title = title.clone();
            } else {
                s.topmost_windows.push(TopMostEntry { hwnd, pid, title: title.clone() });
            }
        } else {
            s.topmost_windows.retain(|e| e.hwnd != hwnd);
        }
        for w in &mut s.windows {
            if w.hwnd == hwnd {
                w.is_topmost = actual_top;
            }
        }
        s.hovered_idx = None;
    });

    persist_topmost_session();

    if actual_top {
        osd::show_osd("On Top", &title, 0xFF1B3A36, 0xFF76D6C8, hwnd);
    } else {
        osd::show_osd("Normal", &title, 0xFF262B32, 0xFFC8CFD8, hwnd);
    }
    rerender_panel_if_visible();
}

fn action_unpin_single_topmost(hwnd: HWND) {
    let fallback_title = APP.with(|a| {
        a.borrow()
            .topmost_windows
            .iter()
            .find(|e| e.hwnd == hwnd)
            .map(|e| e.title.clone())
            .unwrap_or_else(|| "Window".to_string())
    });

    let alive = hwnd != 0 && unsafe { IsWindow(hwnd) != 0 };
    let title = if alive { get_clean_short_title(hwnd) } else { fallback_title };

    if alive && is_window_topmost(hwnd) {
        unsafe { SetWindowPos(hwnd, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_TOPMOST_FLAGS); }
        if is_window_topmost(hwnd) {
            osd::show_osd("Blocked", &format!("{title} (Admin)"), 0xFF3F2426, 0xFFF2B8B5, hwnd);
            return;
        }
    }

    APP.with(|a| {
        let mut s = a.borrow_mut();
        s.topmost_windows.retain(|e| e.hwnd != hwnd);
        for w in &mut s.windows {
            if w.hwnd == hwnd {
                w.is_topmost = false;
            }
        }
        s.hovered_idx = None;
    });

    persist_topmost_session();

    osd::show_osd("Normal", &title, 0xFF262B32, 0xFFC8CFD8, if alive { hwnd } else { 0 });
    rerender_panel_if_visible();
}

fn action_unpin_all_topmost(notify: bool) {
    let entries: Vec<(HWND, u32)> = APP.with(|a| {
        a.borrow()
            .topmost_windows
            .iter()
            .map(|e| (e.hwnd, e.pid))
            .collect()
    });
    let mut count = 0usize;
    for (hwnd, pid) in entries {
        if unsafe { IsWindow(hwnd) != 0 } && get_window_pid(hwnd) == pid && is_window_topmost(hwnd) {
            unsafe { SetWindowPos(hwnd, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_TOPMOST_FLAGS); }
            if !is_window_topmost(hwnd) {
                count += 1;
            }
        }
    }
    APP.with(|a| {
        let mut s = a.borrow_mut();
        s.topmost_windows.retain(|e| {
            let alive = unsafe { IsWindow(e.hwnd) != 0 };
            alive && get_window_pid(e.hwnd) == e.pid && is_window_topmost(e.hwnd)
        });
        for w in &mut s.windows {
            w.is_topmost = is_window_topmost(w.hwnd);
        }
        s.hovered_idx = None;
    });

    persist_topmost_session();

    if notify {
        let msg = if count > 0 { format!("{count} window(s) restored") } else { "No floating windows".to_string() };
        osd::show_osd("Unpinned", &msg, 0xFF262B32, 0xFFC8CFD8, unsafe { GetForegroundWindow() });
        rerender_panel_if_visible();
    }
}

fn action_remove_window(hwnd: HWND) {
    let removed = APP.with(|a| {
        let mut s = a.borrow_mut();
        s.hovered_idx = None;
        s.windows.iter().position(|w| w.hwnd == hwnd).map(|pos| s.windows.remove(pos).title)
    });
    if let Some(title) = removed {
        osd::show_osd("Removed", &title, 0xFF3F2426, 0xFFF2B8B5, hwnd);
    }
    rerender_panel_if_visible();
}

fn action_center_active_window(hide_panel_first: bool) {
    let (preferred, ratio, panel_hwnd, osd_hwnd) = APP.with(|a| {
        let s = a.borrow();
        let pref = if s.active_target_hwnd != 0 {
            s.active_target_hwnd
        } else {
            LAST_ACTIVE_HWND.load(Ordering::Relaxed)
        };
        (pref, s.config.ratio_percent, s.panel_hwnd, s.osd.hwnd)
    });

    if hide_panel_first {
        hide_panel();
    }

    match center_mgr::center_active_window(preferred, ratio, panel_hwnd, osd_hwnd) {
        CenterOutcome::Centered { hwnd, title, resized } => {
            let msg = if resized {
                format!("{title} ({ratio}%)")
            } else {
                format!("{title} (fixed size)")
            };
            osd::show_osd("Centered", &msg, 0xFF1B3A36, 0xFF76D6C8, hwnd);
        }
        CenterOutcome::BlockedAdmin { title } => {
            osd::show_osd("Blocked", &format!("{title} (Admin)"), 0xFF3F2426, 0xFFF2B8B5, 0);
        }
        CenterOutcome::NoActiveWindow => {
            osd::show_osd("Center", "No active window found", 0xFF262B32, 0xFFC8CFD8, 0);
        }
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
        osd::show_osd("Center Size", &format!("Set to {pct}%"), 0xFF1B3A36, 0xFFB8F2E8, 0);
    }
}

fn shutdown_cleanly() {
    let already = APP.with(|a| {
        let mut s = a.borrow_mut();
        if s.cleaned_up {
            true
        } else {
            s.cleaned_up = true;
            s.awake.active = false;
            s.awake.keep_display = false;
            s.awake.ends_at = None;
            s.awake.input_open = false;
            s.awake.engine.shutdown();
            false
        }
    });
    if already {
        return;
    }

    action_unpin_all_topmost(false);
    hook::uninstall_foreground_tracker();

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
        unsafe {
            KillTimer(panel_hwnd, TIMER_AWAKE_TICK);
            KillTimer(panel_hwnd, TIMER_CARET_BLINK);
        }
        tray::remove_tray_icon(panel_hwnd);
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

// --- Main Panel Window Procedure ---

unsafe extern "system" fn panel_wnd_proc(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize {
    let tb_msg = TASKBAR_CREATED_MSG.load(Ordering::Relaxed);
    if tb_msg != 0 && msg == tb_msg {
        let (icon, tip) = APP.with(|a| {
            let s = a.borrow();
            (s.tray_icon, tray::build_tray_tooltip(&s.awake.ui_snapshot()))
        });
        if icon != 0 {
            tray::add_tray_icon(hwnd, icon, &tip);
        }
        return 0;
    }

    match msg {
        WM_APP_TRAY => {
            let ev = (lparam as u32) & 0xFFFF;
            if ev == WM_LBUTTONUP {
                if IsWindowVisible(hwnd) != 0 {
                    hide_panel();
                } else {
                    let now = GetTickCount64();
                    let last = APP.with(|a| a.borrow().last_deactivate_tick);
                    if now.saturating_sub(last) > 220 {
                        show_panel();
                    }
                }
            } else if ev == WM_RBUTTONUP {
                refresh_windows_state();
                match tray::popup_tray_menu(hwnd) {
                    TrayMenuSelection::None => {}
                    TrayMenuSelection::TogglePanel(vis) => {
                        if vis { hide_panel(); } else { show_panel(); }
                    }
                    TrayMenuSelection::PromptAwake => {
                        PostMessageW(hwnd, WM_APP_PROMPT_AWAKE, 0, 0);
                    }
                    TrayMenuSelection::StopAwake => action_stop_awake(false, true),
                    TrayMenuSelection::ToggleAwakeDisplay => action_toggle_awake_display(true),
                    TrayMenuSelection::CenterActive(vis) => action_center_active_window(vis),
                    TrayMenuSelection::SetCenterRatio(pct) => action_set_center_ratio(pct, true),
                    TrayMenuSelection::UnpinSingleTopMost(target) => action_unpin_single_topmost(target),
                    TrayMenuSelection::UnpinAllTopMost => action_unpin_all_topmost(true),
                    TrayMenuSelection::ClearList => action_reset_list("Clear"),
                    TrayMenuSelection::ToggleStartup(was_on) => {
                        set_startup_enabled(!was_on);
                        rerender_panel_if_visible();
                    }
                    TrayMenuSelection::Exit => shutdown_cleanly(),
                }
            }
            0
        }
        WM_APP_SHOW_PANEL => { show_panel(); 0 }
        WM_APP_PROMPT_AWAKE => { enter_awake_input(true); 0 }
        WM_APP_TOGGLE_PIN => { action_toggle_pin_active(); 0 }
        WM_APP_CYCLE => { action_cycle_windows(); 0 }
        WM_APP_RESET => { action_reset_list("Reset"); 0 }
        WM_APP_TOGGLE_TOPMOST => {
            let active = get_active_window();
            if active != 0 {
                LAST_ACTIVE_HWND.store(active, Ordering::SeqCst);
            }
            action_toggle_topmost(active);
            0
        }
        WM_TIMER => {
            if wparam == TIMER_AWAKE_TICK {
                on_awake_tick();
            } else if wparam == TIMER_CARET_BLINK {
                let should_draw = APP.with(|a| {
                    let mut s = a.borrow_mut();
                    if s.awake.input_open {
                        s.awake.caret_visible = !s.awake.caret_visible;
                        true
                    } else {
                        false
                    }
                });
                if should_draw {
                    rerender_panel_if_visible();
                } else {
                    KillTimer(hwnd, TIMER_CARET_BLINK);
                }
            }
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
            if handle_awake_keydown(wparam) {
                return 0;
            }
            if wparam == VK_ESCAPE {
                hide_panel();
            }
            0
        }
        WM_SYSKEYDOWN => {
            // Alt+F4 on the flyout dismisses the panel rather than killing the tray app
            if wparam == VK_F4 {
                hide_panel();
                return 0;
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_CHAR => {
            if wparam >= 0x20 {
                if let Some(ch) = char::from_u32(wparam as u32) {
                    handle_awake_char(ch);
                }
            }
            0
        }
        WM_CLOSE => {
            // External close requests (Inno Setup updater / taskkill) perform full clean teardown
            shutdown_cleanly();
            0
        }
        WM_ENDSESSION => {
            if wparam != 0 {
                shutdown_cleanly();
            }
            0
        }
        WM_DPICHANGED => { rerender_panel_if_visible(); 0 }
        WM_SETCURSOR => {
            let kind = APP.with(|a| {
                let s = a.borrow();
                s.hovered_idx
                    .and_then(|i| s.hit_regions.get(i))
                    .map(|r| r.cursor)
                    .unwrap_or(CursorKind::Arrow)
            });
            let cur_res = match kind {
                CursorKind::Hand => IDC_HAND,
                CursorKind::IBeam => IDC_IBEAM,
                CursorKind::Arrow => IDC_ARROW,
            };
            SetCursor(LoadCursorW(0, cur_res));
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
                SetWindowPos(hwnd, 0, sw.x + (cur.x - sc.x), sw.y + (cur.y - sc.y), 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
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
            let new_hov = hit_test(x, y).and_then(|(idx, _, cur)| if cur != CursorKind::Arrow { Some(idx) } else { None });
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
                    HitAction::UnpinTopMost(target) => action_unpin_single_topmost(target),
                    HitAction::UnpinAllTopMost => action_unpin_all_topmost(true),
                    HitAction::FocusWindow(target) => {
                        if IsWindow(target) != 0 {
                            hide_panel();
                            force_activate_window(target);
                            LAST_ACTIVE_HWND.store(target, Ordering::SeqCst);
                        } else {
                            action_remove_window(target);
                        }
                    }
                    HitAction::ToggleTopMost(target) => action_toggle_topmost(target),
                    HitAction::RemoveWindow(target) => action_remove_window(target),
                    HitAction::OpenAwakeInput => enter_awake_input(false),
                    HitAction::FocusAwakeInput => {
                        APP.with(|a| {
                            let mut s = a.borrow_mut();
                            s.awake.input_select_all = false;
                            s.awake.input_cursor = s.awake.input_text.len();
                        });
                        SetFocus(hwnd);
                        reset_caret_blink(hwnd);
                        render_panel(false);
                    }
                    HitAction::ConfirmAwakeInput => confirm_awake_input(),
                    HitAction::CancelAwakeInput => cancel_awake_input(),
                    HitAction::StopAwake => action_stop_awake(false, true),
                    HitAction::ToggleAwakeDisplay => action_toggle_awake_display(true),
                    HitAction::CenterWindows => action_center_active_window(true),
                    HitAction::SetCenterRatio(pct) => action_set_center_ratio(pct, false),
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

fn main() {
    enable_dpi_awareness();

    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a.eq_ignore_ascii_case("--center-once")) {
        let cfg = AppConfig::load();
        let _ = center_mgr::center_active_window(0, cfg.ratio_percent, 0, 0);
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
            lpfn_wnd_proc: Some(osd::osd_wnd_proc),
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
            0, 0, 10, 10,
            0, 0, hinst, null_mut(),
        );

        let osd_hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            osd_cls.as_ptr(),
            to_wide("TopHop OSD").as_ptr(),
            WS_POPUP,
            0, 0, 10, 10,
            0, 0, hinst, null_mut(),
        );

        let tray_icon = gfx::create_tray_icon_for_mode(AwakeMode::Off);

        PANEL_HWND_GLOBAL.store(panel_hwnd, Ordering::SeqCst);
        let init_tip = APP.with(|a| {
            let mut s = a.borrow_mut();
            s.panel_hwnd = panel_hwnd;
            s.osd.hwnd = osd_hwnd;
            s.tray_icon = tray_icon;
            tray::build_tray_tooltip(&s.awake.ui_snapshot())
        });

        tray::add_tray_icon(panel_hwnd, tray_icon, &init_tip);
        recover_topmost_session();
        hook::install_foreground_tracker();

        let hhook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook::keyboard_hook_proc), hinst, 0);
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