use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct ProgramEntry {
    pub name: String,
    pub path: String,
    pub enabled: bool,
    pub kill_now: bool,
}

impl Default for ProgramEntry {
    fn default() -> Self {
        Self { name: String::new(), path: String::new(), enabled: true, kill_now: false }
    }
}

impl ProgramEntry {
    /// File name of the configured executable (e.g. "notepad.exe").
    pub fn file_name(&self) -> String {
        exe_file_name(&self.path)
    }
    pub fn display_name(&self) -> String {
        if !self.name.trim().is_empty() {
            self.name.clone()
        } else {
            self.file_name()
        }
    }
}

/// Returns the file name part of a path (everything after the last slash or backslash).
pub fn exe_file_name(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or(path).to_string()
}

/// Interval after which the screen is turned off again.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reoff {
    One,
    Two,
    Five,
    Custom,
}

impl Default for Reoff {
    fn default() -> Self {
        Reoff::Two
    }
}

impl Reoff {
    pub fn key(self) -> &'static str {
        match self {
            Reoff::One => "1",
            Reoff::Two => "2",
            Reoff::Five => "5",
            Reoff::Custom => "custom",
        }
    }
    pub fn from_key(s: &str) -> Reoff {
        match s {
            "1" => Reoff::One,
            "5" => Reoff::Five,
            "custom" => Reoff::Custom,
            _ => Reoff::Two,
        }
    }
}

impl Serialize for Reoff {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.key())
    }
}

impl<'de> Deserialize<'de> for Reoff {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> serde::de::Visitor<'de> for V {
            type Value = Reoff;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a number of minutes (\"1\", \"2\", \"5\") or \"custom\"")
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Reoff, E> {
                Ok(Reoff::from_key(v))
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Reoff, E> {
                Ok(Reoff::from_key(&v.to_string()))
            }
        }
        d.deserialize_any(V)
    }
}

/// Accepts a JSON number or a numeric string (older configs stored min/sec as strings).
fn de_num<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
    struct V;
    impl<'de> serde::de::Visitor<'de> for V {
        type Value = u32;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("a number or a numeric string")
        }
        fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<u32, E> {
            Ok(v.min(u32::MAX as u64) as u32)
        }
        fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<u32, E> {
            Ok(v.clamp(0, u32::MAX as i64) as u32)
        }
        fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<u32, E> {
            Ok(v.clamp(0.0, u32::MAX as f64) as u32)
        }
        fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<u32, E> {
            Ok(v.trim().parse::<u64>().unwrap_or(0).min(u32::MAX as u64) as u32)
        }
    }
    d.deserialize_any(V)
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    pub language: String, // "de" | "en"
    pub dark: bool,
    pub always_on_top: bool,
    pub confirm_start: bool,
    pub confirm_cancel: bool,
    pub show_tray: bool,
    pub minimize_to_tray: bool,
    pub remember_position: bool,
    pub action: String, // "shutdown" | "sleep" | "screen"
    #[serde(deserialize_with = "de_num")]
    pub shutdown_min: u32,
    #[serde(deserialize_with = "de_num")]
    pub shutdown_sec: u32,
    #[serde(deserialize_with = "de_num")]
    pub sleep1_min: u32,
    #[serde(deserialize_with = "de_num")]
    pub sleep1_sec: u32,
    #[serde(deserialize_with = "de_num")]
    pub sleep2_min: u32,
    #[serde(deserialize_with = "de_num")]
    pub sleep2_sec: u32,
    pub reoff: Reoff,
    #[serde(deserialize_with = "de_num")]
    pub reoff_custom: u32,
    pub programs: Vec<ProgramEntry>,
    pub win_pos: Option<[f32; 2]>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: "de".into(),
            dark: false,
            always_on_top: false,
            confirm_start: true,
            confirm_cancel: true,
            show_tray: true,
            minimize_to_tray: true,
            remember_position: true,
            action: "shutdown".into(),
            shutdown_min: 10,
            shutdown_sec: 0,
            sleep1_min: 5,
            sleep1_sec: 0,
            sleep2_min: 30,
            sleep2_sec: 0,
            reoff: Reoff::Two,
            reoff_custom: 10,
            programs: Vec::new(),
            win_pos: None,
        }
    }
}

impl Config {
    /// Keeps loaded values inside the ranges the UI allows.
    fn sanitize(&mut self) {
        self.shutdown_min = self.shutdown_min.min(9999);
        self.sleep1_min = self.sleep1_min.min(9999);
        self.sleep2_min = self.sleep2_min.min(9999);
        self.shutdown_sec = self.shutdown_sec.min(59);
        self.sleep1_sec = self.sleep1_sec.min(59);
        self.sleep2_sec = self.sleep2_sec.min(59);
        self.reoff_custom = self.reoff_custom.clamp(1, 999);
    }
}

pub fn default_config_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("SleepyRust").join("config.json")
}

/// Copies the configuration from the old program folder ("SleepTimerUltimate") once,
/// if the new configuration file does not exist yet.
pub fn adopt_legacy(new_path: &Path) {
    if new_path.exists() {
        return;
    }
    let Some(base) = std::env::var_os("APPDATA").map(PathBuf::from) else { return };
    let old = base.join("SleepTimerUltimate").join("config.json");
    if !old.is_file() {
        return;
    }
    if let Some(dir) = new_path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::copy(&old, new_path);
}

pub fn load(path: &Path) -> Config {
    match std::fs::read_to_string(path) {
        Ok(text) => {
            let mut cfg: Config = serde_json::from_str(&text).unwrap_or_default();
            cfg.sanitize();
            cfg
        }
        Err(_) => Config::default(),
    }
}

pub fn save(path: &Path, cfg: &Config) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string_pretty(cfg) {
        let _ = std::fs::write(path, text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_old_config_with_string_numbers() {
        let text = r#"{
            "action": "sleep",
            "shutdown_min": "10", "shutdown_sec": "05",
            "sleep1_min": "7", "sleep1_sec": "30",
            "sleep2_min": "45", "sleep2_sec": "15",
            "reoff": "custom", "reoff_custom": "25"
        }"#;
        let mut cfg: Config = serde_json::from_str(text).unwrap();
        cfg.sanitize();
        assert_eq!(cfg.action, "sleep");
        assert_eq!(cfg.shutdown_min, 10);
        assert_eq!(cfg.shutdown_sec, 5);
        assert_eq!(cfg.sleep1_min, 7);
        assert_eq!(cfg.sleep1_sec, 30);
        assert_eq!(cfg.sleep2_min, 45);
        assert_eq!(cfg.sleep2_sec, 15);
        assert_eq!(cfg.reoff, Reoff::Custom);
        assert_eq!(cfg.reoff_custom, 25);
        // Missing fields still use the defaults.
        assert!(cfg.confirm_start);
        assert!(cfg.programs.is_empty());
    }

    #[test]
    fn writes_numbers_and_reads_them_back() {
        let mut cfg = Config::default();
        cfg.reoff = Reoff::Five;
        cfg.sleep2_min = 42;
        let text = serde_json::to_string(&cfg).unwrap();
        assert!(text.contains("\"sleep2_min\":42"));
        assert!(text.contains("\"reoff_custom\":10"));
        assert!(text.contains("\"reoff\":\"5\""));
        let back: Config = serde_json::from_str(&text).unwrap();
        assert_eq!(back.sleep2_min, 42);
        assert_eq!(back.reoff, Reoff::Five);
        assert_eq!(back.reoff_custom, 10);
    }

    #[test]
    fn sanitize_limits_loaded_values() {
        let text = r#"{"shutdown_min": 99999, "sleep1_sec": 99, "sleep2_min": 50000, "reoff_custom": 0}"#;
        let mut cfg: Config = serde_json::from_str(text).unwrap();
        cfg.sanitize();
        assert_eq!(cfg.shutdown_min, 9999);
        assert_eq!(cfg.sleep1_sec, 59);
        assert_eq!(cfg.sleep2_min, 9999);
        assert_eq!(cfg.reoff_custom, 1);
    }

    #[test]
    fn reoff_defaults_and_keys() {
        assert_eq!(Reoff::default(), Reoff::Two);
        for r in [Reoff::One, Reoff::Two, Reoff::Five, Reoff::Custom] {
            assert_eq!(Reoff::from_key(r.key()), r);
        }
        let cfg: Config = serde_json::from_str(r#"{"reoff": "1"}"#).unwrap();
        assert_eq!(cfg.reoff, Reoff::One);
        let cfg: Config = serde_json::from_str(r#"{"reoff": 5}"#).unwrap();
        assert_eq!(cfg.reoff, Reoff::Five);
    }
}
