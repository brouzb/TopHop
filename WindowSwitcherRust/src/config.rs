use std::fs;
use std::io;
use std::path::PathBuf;

pub const MIN_RATIO_PERCENT: u32 = 40;
pub const MAX_RATIO_PERCENT: u32 = 95;
pub const DEFAULT_RATIO_PERCENT: u32 = 75;

#[derive(Debug, Clone, Copy)]
pub struct AppConfig {
    pub ratio_percent: u32,
    pub cascade: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            ratio_percent: DEFAULT_RATIO_PERCENT,
            cascade: false,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> Option<PathBuf> {
        let appdata = std::env::var_os("APPDATA")?;
        Some(PathBuf::from(appdata).join("TopHop").join("config.ini"))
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
                match key.trim() {
                    "ratio_percent" => {
                        if let Ok(parsed) = val.trim().parse::<u32>() {
                            cfg.ratio_percent = parsed.clamp(MIN_RATIO_PERCENT, MAX_RATIO_PERCENT);
                        }
                    }
                    "cascade" => {
                        cfg.cascade = matches!(val.trim(), "1" | "true" | "yes");
                    }
                    _ => {}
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
        let cascade = if self.cascade { "true" } else { "false" };
        let body = format!("ratio_percent={ratio}\ncascade={cascade}\n");
        fs::write(path, body)
    }
}