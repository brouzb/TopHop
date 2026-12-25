use std::sync::atomic::Ordering;

use crate::center_mgr;
use crate::state::{APP, HOOK_HANDLE_GLOBAL, LAST_ACTIVE_HWND, PANEL_HWND_GLOBAL, WIN_EVENT_HOOK_GLOBAL};
use crate::win32::*;

fn is_win_key(vk: i32) -> bool { vk == VK_LWIN || vk == VK_RWIN }
fn is_ctrl_key(vk: i32) -> bool { vk == VK_LCONTROL || vk == VK_RCONTROL || vk == VK_CONTROL }
fn is_alt_key(vk: i32) -> bool { vk == VK_LMENU || vk == VK_RMENU || vk == VK_MENU }
fn is_shift_key(vk: i32) -> bool { vk == VK_LSHIFT || vk == VK_RSHIFT || vk == VK_SHIFT }
fn is_tilde_key(vk: i32, sc: u32, flags: u32) -> bool {
    (sc == SC_TILDE && (flags & LLKHF_EXTENDED) == 0) || (sc == 0 && vk == VK_OEM_3)
}

pub(crate) fn install_foreground_tracker() {
    let panel_hwnd = PANEL_HWND_GLOBAL.load(Ordering::Relaxed);
    if let Some((seed_hwnd, _)) = center_mgr::resolve_active_window(0, panel_hwnd, 0) {
        LAST_ACTIVE_HWND.store(seed_hwnd, Ordering::SeqCst);
    }

    unsafe {
        let h = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            0,
            Some(foreground_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        WIN_EVENT_HOOK_GLOBAL.store(h, Ordering::SeqCst);
    }
}

pub(crate) fn uninstall_foreground_tracker() {
    let h = WIN_EVENT_HOOK_GLOBAL.swap(0, Ordering::SeqCst);
    if h != 0 {
        unsafe { UnhookWinEvent(h); }
    }
}

unsafe extern "system" fn foreground_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _event_thread: u32,
    _event_time: u32,
) {
    if event != EVENT_SYSTEM_FOREGROUND || hwnd == 0 {
        return;
    }

    let root = {
        let r = GetAncestor(hwnd, GA_ROOT);
        if r != 0 { r } else { hwnd }
    };
    let panel_hwnd = PANEL_HWND_GLOBAL.load(Ordering::Relaxed);
    if is_valid_user_window(root, panel_hwnd, 0) && IsIconic(root) == 0 {
        LAST_ACTIVE_HWND.store(root, Ordering::SeqCst);
    }
}

pub(crate) unsafe extern "system" fn keyboard_hook_proc(n_code: i32, wparam: usize, lparam: isize) -> isize {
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