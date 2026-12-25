use std::fs;
use std::path::PathBuf;

use crate::model::Config;

pub fn config_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join(".config")
        .join("bczhc")
        .join("qsolog")
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

pub fn db_path() -> PathBuf {
    config_dir().join("log.db")
}

pub fn load_config() -> Config {
    let path = config_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(info) = serde_json::from_str::<Config>(&raw) {
            return info;
        }
    }
    Config::default()
}

pub fn save_config(info: &Config) -> Result<(), String> {
    let dir = config_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let raw = serde_json::to_string_pretty(info).map_err(|e| e.to_string())?;
    fs::write(config_path(), raw).map_err(|e| e.to_string())
}
