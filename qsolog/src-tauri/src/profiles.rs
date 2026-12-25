use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StationProfile {
    pub id: String,
    pub my_op: String,
    pub my_qth: String,
    pub my_rig: String,
    pub my_ant: String,
    pub my_pwr: String,
    pub my_grid: String,
}

fn profiles_path() -> PathBuf {
    config::config_dir().join("profiles.json")
}

pub fn list_profiles() -> Result<Vec<StationProfile>, String> {
    let path = profiles_path();
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}

pub fn save_profile(profile: &StationProfile) -> Result<(), String> {
    let mut profiles = list_profiles()?;
    profiles.push(profile.clone());
    write_profiles(&profiles)
}

pub fn delete_profile(id: &str) -> Result<(), String> {
    let mut profiles = list_profiles()?;
    profiles.retain(|p| p.id != id);
    write_profiles(&profiles)
}

fn write_profiles(profiles: &[StationProfile]) -> Result<(), String> {
    let dir = config::config_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let raw = serde_json::to_string_pretty(profiles).map_err(|e| e.to_string())?;
    fs::write(profiles_path(), raw).map_err(|e| e.to_string())
}
