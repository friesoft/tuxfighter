use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use tuxfighter_sim::achievements::AchievementProgress;
use tuxfighter_sim::components::{HeroId, RepositoryUpgrades};

use crate::settings::AppSettings;

/// Cozy unlockable Tux Hero Scarf cosmetics earned naturally via Stage Stars (zero pay-to-win).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum TuxScarfStyle {
    #[default]
    CyberCyan,
    GoldenKernel,
    MintOpenSource,
    CrimsonRoot,
    RoyalArch,
}

impl TuxScarfStyle {
    pub const ALL: [TuxScarfStyle; 5] = [
        TuxScarfStyle::CyberCyan,
        TuxScarfStyle::GoldenKernel,
        TuxScarfStyle::MintOpenSource,
        TuxScarfStyle::CrimsonRoot,
        TuxScarfStyle::RoyalArch,
    ];

    pub fn required_stars(self) -> u32 {
        match self {
            TuxScarfStyle::CyberCyan => 0,
            TuxScarfStyle::GoldenKernel => 3,
            TuxScarfStyle::MintOpenSource => 6,
            TuxScarfStyle::CrimsonRoot => 12,
            TuxScarfStyle::RoyalArch => 18,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            TuxScarfStyle::CyberCyan => "Cyber Cyan",
            TuxScarfStyle::GoldenKernel => "Golden Kernel",
            TuxScarfStyle::MintOpenSource => "Mint FOSS",
            TuxScarfStyle::CrimsonRoot => "Crimson Root",
            TuxScarfStyle::RoyalArch => "Royal Arch",
        }
    }

    pub fn colors(self) -> (Color, LinearRgba) {
        match self {
            TuxScarfStyle::CyberCyan => (
                Color::srgb(0.24, 0.92, 1.0),
                LinearRgba::rgb(0.35, 1.55, 2.2),
            ),
            TuxScarfStyle::GoldenKernel => (
                Color::srgb(1.0, 0.84, 0.22),
                LinearRgba::rgb(2.2, 1.55, 0.24),
            ),
            TuxScarfStyle::MintOpenSource => (
                Color::srgb(0.26, 0.96, 0.62),
                LinearRgba::rgb(0.35, 1.85, 1.0),
            ),
            TuxScarfStyle::CrimsonRoot => (
                Color::srgb(1.0, 0.24, 0.36),
                LinearRgba::rgb(2.4, 0.35, 0.50),
            ),
            TuxScarfStyle::RoyalArch => (
                Color::srgb(0.72, 0.42, 1.0),
                LinearRgba::rgb(1.4, 0.55, 2.5),
            ),
        }
    }
}

/// Fun unlockable 3D Tux Hats & Gear earned quickly through gameplay milestones!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum TuxHatStyle {
    #[default]
    None,
    Sunglasses,
    WizardHat,
    VikingHelmet,
    Jetpack,
    Crown,
}

impl TuxHatStyle {
    pub const ALL: [TuxHatStyle; 6] = [
        TuxHatStyle::None,
        TuxHatStyle::Sunglasses,
        TuxHatStyle::WizardHat,
        TuxHatStyle::VikingHelmet,
        TuxHatStyle::Jetpack,
        TuxHatStyle::Crown,
    ];

    pub fn display_name(self, is_de: bool) -> &'static str {
        match (self, is_de) {
            (TuxHatStyle::None, true) => "Kein Hut",
            (TuxHatStyle::None, false) => "No Hat",
            (TuxHatStyle::Sunglasses, true) => "Coole Sonnenbrille",
            (TuxHatStyle::Sunglasses, false) => "Cool Shades",
            (TuxHatStyle::WizardHat, true) => "Zauberer-Hut",
            (TuxHatStyle::WizardHat, false) => "Wizard Hat",
            (TuxHatStyle::VikingHelmet, true) => "Wikinger-Helm",
            (TuxHatStyle::VikingHelmet, false) => "Viking Helmet",
            (TuxHatStyle::Jetpack, true) => "Turbo-Jetpack",
            (TuxHatStyle::Jetpack, false) => "Turbo Jetpack",
            (TuxHatStyle::Crown, true) => "Königs-Krone",
            (TuxHatStyle::Crown, false) => "Royal Crown",
        }
    }

    pub fn is_unlocked(self, profile: &SaveProfile) -> bool {
        match self {
            TuxHatStyle::None => true,
            TuxHatStyle::Sunglasses => profile.lifetime_enemies_defeated >= 15,
            TuxHatStyle::WizardHat => profile.total_stars() >= 1,
            TuxHatStyle::VikingHelmet => profile.lifetime_enemies_defeated >= 50,
            TuxHatStyle::Jetpack => profile.total_stars() >= 3,
            TuxHatStyle::Crown => profile.total_stars() >= 6,
        }
    }
}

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
    pub active_scarf: TuxScarfStyle,
    #[serde(default)]
    pub active_hat: TuxHatStyle,
    #[serde(default)]
    pub unlocked_hats: Vec<TuxHatStyle>,
    #[serde(default)]
    pub lifetime_enemies_defeated: u32,
    #[serde(default)]
    pub intro_seen: bool,
    pub settings: AppSettings,
}

impl SaveProfile {
    pub fn stars_for_stage(&self, stage_idx: usize) -> u8 {
        self.stage_stars.get(stage_idx).copied().unwrap_or(0)
    }

    pub fn total_stars(&self) -> u32 {
        self.stage_stars.iter().map(|&s| s.min(3) as u32).sum()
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

    /// Checks all unlockable Tux Hats and auto-equips the newest unlocked hat!
    pub fn sync_hat_unlocks(&mut self) -> Vec<TuxHatStyle> {
        let mut newly = Vec::new();
        for &hat in &TuxHatStyle::ALL {
            if hat == TuxHatStyle::None {
                continue;
            }
            if hat.is_unlocked(self) && !self.unlocked_hats.contains(&hat) {
                self.unlocked_hats.push(hat);
                self.active_hat = hat;
                newly.push(hat);
            }
        }
        newly
    }

    /// Returns a crisp, motivating "Next Reward" goal string for the Title screen!
    pub fn next_unlock_goal(&self, is_de: bool) -> String {
        let kills = self.lifetime_enemies_defeated;
        let stars = self.total_stars();
        if kills < 15 {
            if is_de {
                format!("NÄCHSTE BELOHNUNG: Coole Sonnenbrille ({kills}/15 Gegner)")
            } else {
                format!("NEXT UNLOCK: Cool Shades Tux ({kills}/15 enemies)")
            }
        } else if stars < 1 {
            if is_de {
                "NÄCHSTE BELOHNUNG: Zauberer-Hut (Schaffe Stage 01!)".to_string()
            } else {
                "NEXT UNLOCK: Wizard Hat Tux (Clear Stage 01!)".to_string()
            }
        } else if kills < 50 {
            if is_de {
                format!("NÄCHSTE BELOHNUNG: Wikinger-Helm ({kills}/50 Gegner)")
            } else {
                format!("NEXT UNLOCK: Viking Helmet Tux ({kills}/50 enemies)")
            }
        } else if stars < 3 {
            if is_de {
                format!("NÄCHSTE BELOHNUNG: Turbo-Jetpack ({stars}/3 Sterne)")
            } else {
                format!("NEXT UNLOCK: Turbo Jetpack Tux ({stars}/3 Stars)")
            }
        } else if stars < 6 {
            if is_de {
                format!("NÄCHSTE BELOHNUNG: Königs-Krone ({stars}/6 Sterne)")
            } else {
                format!("NEXT UNLOCK: Royal Crown Tux ({stars}/6 Stars)")
            }
        } else if is_de {
            format!("ALLE HÜTE FREIGESCHALTET! ({stars} Sterne · {kills} Gegner)")
        } else {
            format!("ALL HATS UNLOCKED! ({stars} Stars · {kills} Enemies)")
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
            active_scarf: TuxScarfStyle::CyberCyan,
            active_hat: TuxHatStyle::None,
            unlocked_hats: Vec::new(),
            lifetime_enemies_defeated: 0,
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
