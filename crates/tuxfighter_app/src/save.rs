use serde::{Deserialize, Serialize};
use tuxfighter_sim::components::HeroId;

use crate::settings::AppSettings;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveProfile {
    pub schema_version: u32,
    pub total_commits: u32,
    pub unlocked_heroes: Vec<HeroId>,
    pub primary_hero: HeroId,
    pub partner_hero: Option<HeroId>,
    pub settings: AppSettings,
}

impl Default for SaveProfile {
    fn default() -> Self {
        Self {
            schema_version: 1,
            total_commits: 0,
            unlocked_heroes: vec![HeroId::CuteTux, HeroId::Ferris],
            primary_hero: HeroId::CuteTux,
            partner_hero: Some(HeroId::Ferris),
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
        .get_item("tuxfighter_profile_v1")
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
        let _ = storage.set_item("tuxfighter_profile_v1", &json);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load_profile() -> SaveProfile {
    let Some(dirs) = directories::ProjectDirs::from("org", "friesoft", "tuxfighter") else {
        return SaveProfile::default();
    };
    let path = dirs.data_dir().join("profile.json");
    std::fs::read_to_string(path)
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_profile(profile: &SaveProfile) {
    let Some(dirs) = directories::ProjectDirs::from("org", "friesoft", "tuxfighter") else {
        return;
    };
    let dir = dirs.data_dir();
    if std::fs::create_dir_all(dir).is_ok()
        && let Ok(json) = serde_json::to_string_pretty(profile)
    {
        let _ = std::fs::write(dir.join("profile.json"), json);
    }
}
