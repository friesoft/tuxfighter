use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use tuxfighter_sim::achievements::AchievementProgress;
use tuxfighter_sim::components::{HeroId, RepositoryUpgrades};

use crate::settings::AppSettings;

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct SaveProfile {
    pub schema_version: u32,
    pub total_commits: u32,
    pub current_stage: usize,
    pub highest_unlocked_stage: usize,
    #[serde(default)]
    pub highest_endless_stage: usize,
    #[serde(default)]
    pub daily_best_date: String,
    #[serde(default)]
    pub daily_best_depth: u32,
    pub unlocked_heroes: Vec<HeroId>,
    pub primary_hero: HeroId,
    pub partner_hero: Option<HeroId>,
    #[serde(default)]
    pub upgrades: RepositoryUpgrades,
    #[serde(default)]
    pub achievements: AchievementProgress,
    #[serde(default)]
    pub stage_stars: Vec<u8>,
    #[serde(default)]
    pub intro_seen: bool,
    pub settings: AppSettings,
}

impl SaveProfile {
    pub fn stars_for_stage(&self, stage_idx: usize) -> u8 {
        self.stage_stars.get(stage_idx).copied().unwrap_or(0)
    }

    pub fn record_stage_stars(&mut self, stage_idx: usize, stars: u8) {
        if self.stage_stars.len() <= stage_idx {
            self.stage_stars.resize(stage_idx + 1, 0);
        }
        let clamped = stars.min(3);
        if clamped > self.stage_stars[stage_idx] {
            self.stage_stars[stage_idx] = clamped;
        }
    }
}

impl Default for SaveProfile {
    fn default() -> Self {
        Self {
            schema_version: 3,
            total_commits: 0,
            current_stage: 0,
            highest_unlocked_stage: 0,
            highest_endless_stage: 10,
            daily_best_date: String::new(),
            daily_best_depth: 0,
            unlocked_heroes: vec![HeroId::CuteTux, HeroId::Ferris],
            primary_hero: HeroId::CuteTux,
            partner_hero: Some(HeroId::Ferris),
            upgrades: RepositoryUpgrades::default(),
            achievements: AchievementProgress::default(),
            stage_stars: Vec::new(),
            intro_seen: false,
            settings: AppSettings::default(),
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub fn load_profile() -> SaveProfile {
    let Some(window) = web_sys::window() else {
        return SaveProfile::default();
    };
    let Ok(Some(storage)) = window.local_storage() else {
        return SaveProfile::default();
    };
    storage
        .get_item("tuxfighter_profile_v2")
        .ok()
        .flatten()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
pub fn save_profile(profile: &SaveProfile) {
    if let Some(window) = web_sys::window()
        && let Ok(Some(storage)) = window.local_storage()
        && let Ok(json) = serde_json::to_string(profile)
    {
        let _ = storage.set_item("tuxfighter_profile_v2", &json);
    }
}

#[cfg(not(target_arch = "wasm32"))]
static PLATFORM_SAVE_DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

#[cfg(not(target_arch = "wasm32"))]
pub fn set_platform_save_dir(path: String) {
    if !path.is_empty() {
        let _ = PLATFORM_SAVE_DIR.set(std::path::PathBuf::from(path));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn resolve_save_dir() -> Option<std::path::PathBuf> {
    if let Some(dir) = PLATFORM_SAVE_DIR.get() {
        return Some(dir.clone());
    }
    directories::ProjectDirs::from("org", "friesoft", "tuxfighter")
        .map(|d| d.data_dir().to_path_buf())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load_profile() -> SaveProfile {
    let Some(dir) = resolve_save_dir() else {
        return SaveProfile::default();
    };
    let path = dir.join("profile_v2.json");
    std::fs::read_to_string(path)
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_profile(profile: &SaveProfile) {
    let Some(dir) = resolve_save_dir() else {
        return;
    };
    if std::fs::create_dir_all(&dir).is_ok()
        && let Ok(json) = serde_json::to_string_pretty(profile)
    {
        let _ = std::fs::write(dir.join("profile_v2.json"), json);
    }
}
