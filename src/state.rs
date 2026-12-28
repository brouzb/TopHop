use std::cell::RefCell;
use std::sync::atomic::{AtomicIsize, AtomicU32};
use std::time::Instant;

use crate::config::AppConfig;
use crate::power::PowerEngine;
use crate::win32::{HICON, HWND, POINT, RectF};

pub(crate) const APP_NAME: &str = "TopHop";
pub(crate) const APP_VER_BADGE: &str = "v1.0.1";
pub(crate) const MAX_PINNED: usize = 5;
pub(crate) const MAX_AWAKE_HOURS: f64 = 24.0;
pub(crate) const MIN_AWAKE_SECS: u64 = 30;
pub(crate) const MAX_INPUT_LEN: usize = 6;

pub(crate) static PANEL_HWND_GLOBAL: AtomicIsize = AtomicIsize::new(0);
pub(crate) static HOOK_HANDLE_GLOBAL: AtomicIsize = AtomicIsize::new(0);
pub(crate) static TASKBAR_CREATED_MSG: AtomicU32 = AtomicU32::new(0);
pub(crate) static LAST_ACTIVE_HWND: AtomicIsize = AtomicIsize::new(0);
pub(crate) static WIN_EVENT_HOOK_GLOBAL: AtomicIsize = AtomicIsize::new(0);

#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum AwakeMode {
    Off,
    System,
    Display,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum ParsedHours {
    Empty,
    Valid(u64),
    TooShort,
    TooLong,
    Invalid,
}

#[derive(Clone)]
pub(crate) struct AwakeUiSnapshot {
    pub(crate) mode: AwakeMode,
    pub(crate) keep_display: bool,
    pub(crate) remaining_secs: u64,
    pub(crate) total_secs: u64,
    pub(crate) input_open: bool,
    pub(crate) input_text: String,
    pub(crate) input_cursor: usize,
    pub(crate) input_select_all: bool,
    pub(crate) input_error: bool,
    pub(crate) caret_visible: bool,
}

pub(crate) struct AwakeState {
    pub(crate) active: bool,
    pub(crate) keep_display: bool,
    pub(crate) total_secs: u64,
    pub(crate) ends_at: Option<Instant>,
    pub(crate) last_pulse: Instant,
    pub(crate) engine: PowerEngine,
    pub(crate) tray_mode: AwakeMode,
    pub(crate) input_open: bool,
    pub(crate) input_text: String,
    pub(crate) input_cursor: usize,
    pub(crate) input_select_all: bool,
    pub(crate) input_error: bool,
    pub(crate) caret_visible: bool,
}

impl AwakeState {
    pub(crate) fn new() -> Self {
        Self {
            active: false,
            keep_display: false,
            total_secs: 0,
            ends_at: None,
            last_pulse: Instant::now(),
            engine: PowerEngine::new(),
            tray_mode: AwakeMode::Off,
            input_open: false,
            input_text: String::new(),
            input_cursor: 0,
            input_select_all: false,
            input_error: false,
            caret_visible: true,
        }
    }

    pub(crate) fn mode(&self) -> AwakeMode {
        if !self.active {
            AwakeMode::Off
        } else if self.keep_display {
            AwakeMode::Display
        } else {
            AwakeMode::System
        }
    }

    pub(crate) fn remaining_secs(&self) -> u64 {
        if !self.active {
            return 0;
        }
        match self.ends_at {
            Some(end) => end.saturating_duration_since(Instant::now()).as_secs(),
            None => 0,
        }
    }

    pub(crate) fn ui_snapshot(&self) -> AwakeUiSnapshot {
        AwakeUiSnapshot {
            mode: self.mode(),
            keep_display: self.keep_display,
            remaining_secs: self.remaining_secs(),
            total_secs: self.total_secs,
            input_open: self.input_open,
            input_text: self.input_text.clone(),
            input_cursor: self.input_cursor,
            input_select_all: self.input_select_all,
            input_error: self.input_error,
            caret_visible: self.caret_visible,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum CursorKind {
    Arrow,
    Hand,
    IBeam,
}

#[derive(Clone)]
pub(crate) struct WindowEntry {
    pub(crate) hwnd: HWND,
    pub(crate) title: String,
    pub(crate) is_topmost: bool,
}

#[derive(Clone)]
pub(crate) struct TopMostEntry {
    pub(crate) hwnd: HWND,
    pub(crate) pid: u32,
    pub(crate) title: String,
}

#[derive(Clone, PartialEq)]
pub(crate) enum HitAction {
    DragHeader,
    Hide,
    UnpinTopMost(HWND),
    UnpinAllTopMost,
    FocusWindow(HWND),
    ToggleTopMost(HWND),
    RemoveWindow(HWND),
    OpenAwakeInput,
    FocusAwakeInput,
    ConfirmAwakeInput,
    CancelAwakeInput,
    StopAwake,
    ToggleAwakeDisplay,
    CenterWindows,
    SetCenterRatio(u32),
    ToggleStartup,
    ClearAll,
    Exit,
}

#[derive(Clone)]
pub(crate) struct HitRegion {
    pub(crate) rect: RectF,
    pub(crate) action: HitAction,
    pub(crate) cursor: CursorKind,
}

pub(crate) struct OsdState {
    pub(crate) hwnd: HWND,
    pub(crate) badge: String,
    pub(crate) message: String,
    pub(crate) badge_bg: u32,
    pub(crate) badge_fg: u32,
    pub(crate) alpha: u8,
    pub(crate) visible: bool,
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) pos: POINT,
}

pub(crate) struct AppState {
    pub(crate) panel_hwnd: HWND,
    pub(crate) tray_icon: HICON,
    pub(crate) config: AppConfig,
    pub(crate) awake: AwakeState,
    pub(crate) windows: Vec<WindowEntry>,
    pub(crate) topmost_windows: Vec<TopMostEntry>,
    pub(crate) active_target_hwnd: HWND,
    pub(crate) active_target_title: String,
    pub(crate) hit_regions: Vec<HitRegion>,
    pub(crate) hovered_idx: Option<usize>,
    pub(crate) mouse_tracked: bool,
    pub(crate) dragging: bool,
    pub(crate) drag_start_cursor: POINT,
    pub(crate) drag_start_win: POINT,
    pub(crate) last_deactivate_tick: u64,
    pub(crate) combo_active: bool,
    pub(crate) swallow_tilde_up: bool,
    pub(crate) cleaned_up: bool,
    pub(crate) osd: OsdState,
}

impl AppState {
    pub(crate) fn new() -> Self {
        Self {
            panel_hwnd: 0,
            tray_icon: 0,
            config: AppConfig::load(),
            awake: AwakeState::new(),
            windows: Vec::new(),
            topmost_windows: Vec::new(),
            active_target_hwnd: 0,
            active_target_title: String::new(),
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
    pub(crate) static APP: RefCell<AppState> = RefCell::new(AppState::new());
}

pub(crate) fn normalize_input_char(ch: char) -> Option<char> {
    match ch {
        '0'..='9' => Some(ch),
        '\u{06F0}'..='\u{06F9}' => Some((b'0' + (ch as u32 - 0x06F0) as u8) as char),
        '\u{0660}'..='\u{0669}' => Some((b'0' + (ch as u32 - 0x0660) as u8) as char),
        '.' | ',' | '\u{066B}' | '/' => Some('.'),
        _ => None,
    }
}

pub(crate) fn parse_hours_input(raw: &str) -> ParsedHours {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return ParsedHours::Empty;
    }
    if trimmed == "." {
        return ParsedHours::Invalid;
    }

    let normalized = if trimmed.starts_with('.') {
        format!("0{trimmed}")
    } else if trimmed.ends_with('.') {
        format!("{trimmed}0")
    } else {
        trimmed.to_string()
    };

    let Ok(hours) = normalized.parse::<f64>() else {
        return ParsedHours::Invalid;
    };
    if !hours.is_finite() || hours <= 0.0 {
        return ParsedHours::TooShort;
    }
    if hours > MAX_AWAKE_HOURS {
        return ParsedHours::TooLong;
    }

    let secs = (hours * 3600.0).round() as u64;
    if secs < MIN_AWAKE_SECS {
        return ParsedHours::TooShort;
    }
    ParsedHours::Valid(secs)
}

pub(crate) fn format_hms(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

pub(crate) fn format_human_duration(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    match (h, m, s) {
        (h, m, s) if h > 0 && m > 0 && s > 0 => format!("{h}h {m}m {s}s"),
        (h, m, 0) if h > 0 && m > 0 => format!("{h}h {m}m"),
        (h, 0, s) if h > 0 && s > 0 => format!("{h}h {s}s"),
        (1, 0, 0) => "1 hr".to_string(),
        (h, 0, 0) if h > 1 => format!("{h} hrs"),
        (0, m, s) if m > 0 && s > 0 => format!("{m}m {s}s"),
        (0, m, 0) if m > 0 => format!("{m} min"),
        _ => format!("{s} sec"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_decimal_and_whole_hour_inputs() {
        assert_eq!(parse_hours_input(".5"), ParsedHours::Valid(1800));
        assert_eq!(parse_hours_input("0.5"), ParsedHours::Valid(1800));
        assert_eq!(parse_hours_input("1.1"), ParsedHours::Valid(3960));
        assert_eq!(parse_hours_input("2"), ParsedHours::Valid(7200));
        assert_eq!(parse_hours_input("1."), ParsedHours::Valid(3600));
        assert_eq!(parse_hours_input("24"), ParsedHours::Valid(86400));
    }

    #[test]
    fn rejects_empty_invalid_and_out_of_range_inputs() {
        assert_eq!(parse_hours_input(""), ParsedHours::Empty);
        assert_eq!(parse_hours_input("   "), ParsedHours::Empty);
        assert_eq!(parse_hours_input("."), ParsedHours::Invalid);
        assert_eq!(parse_hours_input("abc"), ParsedHours::Invalid);
        assert_eq!(parse_hours_input("0"), ParsedHours::TooShort);
        assert_eq!(parse_hours_input("0.001"), ParsedHours::TooShort);
        assert_eq!(parse_hours_input("24.5"), ParsedHours::TooLong);
    }

    #[test]
    fn normalizes_persian_arabic_digits_and_separators() {
        assert_eq!(normalize_input_char('\u{06F0}'), Some('0'));
        assert_eq!(normalize_input_char('\u{06F5}'), Some('5'));
        assert_eq!(normalize_input_char('\u{0663}'), Some('3'));
        assert_eq!(normalize_input_char('\u{066B}'), Some('.'));
        assert_eq!(normalize_input_char(','), Some('.'));
        assert_eq!(normalize_input_char('/'), Some('.'));
        assert_eq!(normalize_input_char('x'), None);
    }

    #[test]
    fn formats_countdown_and_human_durations() {
        assert_eq!(format_hms(1800), "30:00");
        assert_eq!(format_hms(3960), "01:06:00");
        assert_eq!(format_human_duration(1800), "30 min");
        assert_eq!(format_human_duration(3600), "1 hr");
        assert_eq!(format_human_duration(3960), "1h 6m");
        assert_eq!(format_human_duration(7200), "2 hrs");
        assert_eq!(format_human_duration(45), "45 sec");
    }
}