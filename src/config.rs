use std::fs;
use std::io;
use std::path::PathBuf;

pub const MIN_RATIO_PERCENT: u32 = 40;
pub const MAX_RATIO_PERCENT: u32 = 95;
pub const DEFAULT_RATIO_PERCENT: u32 = 75;

#[derive(Debug, Clone, Copy)]
pub struct AppConfig {
    pub ratio_percent: u32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            ratio_percent: DEFAULT_RATIO_PERCENT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionRecord {
    pub hwnd: isize,
    pub pid: u32,
}

fn app_dir() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(appdata).join("TopHop"))
}

impl AppConfig {
    pub fn config_path() -> Option<PathBuf> {
        Some(app_dir()?.join("config.ini"))
    }

    pub fn load() -> Self {
        let mut cfg = Self::default();
        let Some(path) = Self::config_path() else {
            return cfg;
        };

        let Ok(content) = fs::read_to_string(&path) else {
            let _ = cfg.save();
            return cfg;
        };

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((key, val)) = line.split_once('=') {
                if key.trim() == "ratio_percent" {
                    if let Ok(parsed) = val.trim().parse::<u32>() {
                        cfg.ratio_percent = parsed.clamp(MIN_RATIO_PERCENT, MAX_RATIO_PERCENT);
                    }
                }
            }
        }

        cfg
    }

    pub fn save(&self) -> io::Result<()> {
        let Some(path) = Self::config_path() else {
            return Ok(());
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let ratio = self.ratio_percent.clamp(MIN_RATIO_PERCENT, MAX_RATIO_PERCENT);
        fs::write(path, format!("ratio_percent={ratio}\n"))
    }
}

pub fn session_path() -> Option<PathBuf> {
    Some(app_dir()?.join("session.dat"))
}

pub fn parse_session_records(content: &str) -> Vec<SessionRecord> {
    let mut out = Vec::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((raw_hwnd, raw_pid)) = line.split_once(',') else {
            continue;
        };
        let (Ok(hwnd), Ok(pid)) = (raw_hwnd.trim().parse::<isize>(), raw_pid.trim().parse::<u32>()) else {
            continue;
        };
        if hwnd == 0 || pid == 0 {
            continue;
        }
        if !out.iter().any(|r: &SessionRecord| r.hwnd == hwnd) {
            out.push(SessionRecord { hwnd, pid });
        }
    }
    out
}

pub fn format_session_records(records: &[SessionRecord]) -> String {
    let mut body = String::new();
    for rec in records {
        if rec.hwnd != 0 && rec.pid != 0 {
            body.push_str(&format!("{},{}\n", rec.hwnd, rec.pid));
        }
    }
    body
}

pub fn load_pinned_session() -> Vec<SessionRecord> {
    let Some(path) = session_path() else {
        return Vec::new();
    };
    let Ok(content) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    parse_session_records(&content)
}

pub fn save_pinned_session(records: &[SessionRecord]) {
    if records.is_empty() {
        clear_pinned_session();
        return;
    }
    let Some(path) = session_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let body = format_session_records(records);
    if body.is_empty() {
        clear_pinned_session();
    } else {
        let _ = fs::write(path, body);
    }
}

pub fn clear_pinned_session() {
    if let Some(path) = session_path() {
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_deduplicated_session_records() {
        let raw = "# TopHop session\n123456, 4096\n789012,8192\n123456,9999\n";
        let parsed = parse_session_records(raw);
        assert_eq!(
            parsed,
            vec![
                SessionRecord { hwnd: 123456, pid: 4096 },
                SessionRecord { hwnd: 789012, pid: 8192 },
            ]
        );
    }

    #[test]
    fn ignores_malformed_and_zero_session_lines() {
        let raw = "\n0,123\n456,0\ngarbage\nabc,def\n55555,777\n";
        let parsed = parse_session_records(raw);
        assert_eq!(parsed, vec![SessionRecord { hwnd: 55555, pid: 777 }]);
    }

    #[test]
    fn roundtrips_session_records_cleanly() {
        let input = vec![
            SessionRecord { hwnd: 1111, pid: 2222 },
            SessionRecord { hwnd: 0, pid: 3333 },
            SessionRecord { hwnd: 4444, pid: 5555 },
        ];
        let text = format_session_records(&input);
        assert_eq!(text, "1111,2222\n4444,5555\n");
        assert_eq!(
            parse_session_records(&text),
            vec![
                SessionRecord { hwnd: 1111, pid: 2222 },
                SessionRecord { hwnd: 4444, pid: 5555 },
            ]
        );
    }
}