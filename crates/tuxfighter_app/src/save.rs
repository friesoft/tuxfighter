use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use tuxfighter_sim::achievements::AchievementProgress;
use tuxfighter_sim::components::{BossKind, HeroId, RepositoryUpgrades, UnitKind};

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

/// All 11 inspectable Enemy & Stage Boss archetypes featured in the 3D Enemy Showroom.
pub const SHOWROOM_ENEMIES: [UnitKind; 11] = [
    UnitKind::TelemetryDrone,
    UnitKind::DrmLock,
    UnitKind::BloatwareCube,
    UnitKind::KernelOgre,
    UnitKind::DirtyWrapUnpriv,
    UnitKind::DirtyWrapRoot,
    UnitKind::Root2ShellElite,
    UnitKind::UafEcho,
    UnitKind::Boss(BossKind::SpiderMech),
    UnitKind::Boss(BossKind::DrmTitan),
    UnitKind::Boss(BossKind::Root2ShellOverlord),
];

pub struct EnemyShowroomInfo {
    pub kind: UnitKind,
    pub name_en: &'static str,
    pub name_de: &'static str,
    pub role_en: &'static str,
    pub role_de: &'static str,
    pub desc_en: &'static str,
    pub desc_de: &'static str,
    pub tip_en: &'static str,
    pub tip_de: &'static str,
    pub accent: Color,
    pub showroom_scale: f32,
}

impl EnemyShowroomInfo {
    pub fn name(&self, is_de: bool) -> &'static str {
        if is_de { self.name_de } else { self.name_en }
    }
    pub fn role(&self, is_de: bool) -> &'static str {
        if is_de { self.role_de } else { self.role_en }
    }
    pub fn desc(&self, is_de: bool) -> &'static str {
        if is_de { self.desc_de } else { self.desc_en }
    }
    pub fn tip(&self, is_de: bool) -> &'static str {
        if is_de { self.tip_de } else { self.tip_en }
    }
}

pub fn enemy_showroom_info(kind: UnitKind) -> EnemyShowroomInfo {
    match kind {
        UnitKind::TelemetryDrone => EnemyShowroomInfo {
            kind,
            name_en: "Telemetry Spy-Drone",
            name_de: "Telemetry Spy-Drone",
            role_en: "FAST SCOUT",
            role_de: "SCHNELLER SCOUT",
            desc_en: "A nimble surveillance wasp that swarms down the lane trying to phone home user data. Fragile alone, dangerous in packs!",
            desc_de: "Eine flinke Überwachungs-Drohne, die im Schwarm angreift und Nutzerdaten abgreifen will. Allein schwach, in Gruppen gefährlich!",
            tip_en: "Multiply your Tux squad early or grab a 3-Way Laser to sweep whole swarms.",
            tip_de: "Vergrößere dein Tux-Team früh oder schnapp dir den 3-Fach Laser für ganze Schwärme.",
            accent: Color::srgb(0.98, 0.34, 0.34),
            showroom_scale: 1.55,
        },
        UnitKind::DrmLock => EnemyShowroomInfo {
            kind,
            name_en: "DRM Padlock Bot",
            name_de: "DRM Padlock Bot",
            role_en: "ARMORED GUARD",
            role_de: "GEPANZERTER WÄCHTER",
            desc_en: "A heavy steel padlock that tries to lock down open software and block your squad. Tougher shell than Spy-Drones.",
            desc_de: "Ein schweres Stahl-Vorhängeschloss, das Open-Source-Software sperren will. Deutlich stärker gepanzert als Spy-Drones.",
            tip_en: "Use Piercing Railgun or Explosive Barrels to crack its armor fast.",
            tip_de: "Nutze die Piercing Railgun oder Explosive Barrels, um die Panzerung schnell zu knacken.",
            accent: Color::srgb(0.96, 0.72, 0.20),
            showroom_scale: 1.48,
        },
        UnitKind::BloatwareCube => EnemyShowroomInfo {
            kind,
            name_en: "Bloatware Tank-Mech",
            name_de: "Bloatware Tank-Mech",
            role_en: "HEAVY TANK",
            role_de: "SCHWERER TANK",
            desc_en: "An overheating mainframe juggernaut stuffed with unwanted background apps. Slow, noisy, and packed with HP!",
            desc_de: "Ein überhitzender Mainframe-Koloss voller unnötiger Hintergrund-Apps. Langsam, laut und mit sehr viel HP!",
            tip_en: "Cryo Rounds slow it to a crawl while Chain Lightning shreds its escorts.",
            tip_de: "Cryo Rounds bremsen ihn extrem ab, während Chain Lightning seine Begleiter trifft.",
            accent: Color::srgb(0.98, 0.46, 0.18),
            showroom_scale: 1.28,
        },
        UnitKind::KernelOgre => EnemyShowroomInfo {
            kind,
            name_en: "Kernel Panic Ogre",
            name_de: "Kernel Panic Ogre",
            role_en: "MID-WAVE BRUTE",
            role_de: "WELLEN-KOLOSS",
            desc_en: "A towering mid-wave armored brute that marches straight for your defenders, shrugging off light fire.",
            desc_de: "Ein riesiger gepanzerter Koloss mitten in der Welle, der direkt auf deine Tux-Verteidiger zustampft.",
            tip_en: "Focus fire with your full squad or unleash your Team-Up Ultimate!",
            tip_de: "Konzentriere das Feuer deines Teams oder zünde dein Team-Up Ultimate!",
            accent: Color::srgb(0.96, 0.22, 0.46),
            showroom_scale: 1.05,
        },
        UnitKind::DirtyWrapUnpriv => EnemyShowroomInfo {
            kind,
            name_en: "DirtyWrap (uid=1000)",
            name_de: "DirtyWrap (uid=1000)",
            role_en: "CVE-2026-145930",
            role_de: "CVE-2026-145930",
            desc_en: "Starts as a small unprivileged bio-slime (uid=1000). If it touches a gate or an unhardened unit, it escalates to Root!",
            desc_de: "Startet als kleiner Bio-Schleim ohne Admin-Rechte (uid=1000). Berührt er ein Gate, eskaliert er sofort zu Root!",
            tip_en: "Blast it quickly before it reaches any lane gate to stop privilege escalation.",
            tip_de: "Besiege ihn schnell, bevor er ein Gate erreicht und sich zu Root verwandelt.",
            accent: Color::srgb(0.42, 0.96, 0.28),
            showroom_scale: 1.55,
        },
        UnitKind::DirtyWrapRoot => EnemyShowroomInfo {
            kind,
            name_en: "DirtyWrap Root (uid=0)",
            name_de: "DirtyWrap Root (uid=0)",
            role_en: "ESCALATED ROOT",
            role_de: "ESKALIERTER ROOT",
            desc_en: "An escalated CVE-2026-145930 brute with full uid=0 privileges, heavy armor, and massive damage!",
            desc_de: "Ein eskalierter CVE-2026-145930 Koloss mit vollen uid=0 Rechten, schwerer Panzerung und enormem Schaden!",
            tip_en: "Keep your squad Hardened via Livepatch gates or Ferris's Rust-in-the-Kernel Team-Up.",
            tip_de: "Halte dein Team mit Livepatch-Gates oder Ferris' Rust-in-the-Kernel Team-Up geschützt.",
            accent: Color::srgb(0.68, 1.0, 0.22),
            showroom_scale: 1.22,
        },
        UnitKind::Root2ShellElite => EnemyShowroomInfo {
            kind,
            name_en: "Root2Shell Reaper",
            name_de: "Root2Shell Reaper",
            role_en: "CVE-2025-55182 RCE",
            role_de: "CVE-2025-55182 RCE",
            desc_en: "A shadowy Remote Code Execution wraith with twin cyber scythes. Fires hijack pulses that can convert unhardened Tuxes!",
            desc_de: "Ein finsterer Remote Code Execution Geist mit Cyber-Sensen. Kann ungeschützte Tuxes mit Hijack-Pulsen übernehmen!",
            tip_en: "Pass through Livepatch shields or trigger Overdrive Fever to melt it fast.",
            tip_de: "Nutze Livepatch-Schilde oder Overdrive Fever, um ihn blitzschnell auszuschalten.",
            accent: Color::srgb(0.96, 0.24, 0.86),
            showroom_scale: 1.25,
        },
        UnitKind::UafEcho => EnemyShowroomInfo {
            kind,
            name_en: "UAF Glitch Echo",
            name_de: "UAF Glitch Echo",
            role_en: "CVE-2026-98432",
            role_de: "CVE-2026-98432",
            desc_en: "A hyper-fast Use-After-Free memory phantom that flickers down the highway at top speed. Low HP, super sneaky!",
            desc_de: "Ein blitzschnelles Use-After-Free Speicher-Phantom, das über die Bahn flitzt. Wenig HP, aber super flink!",
            tip_en: "Orbit Drones and Ricochet Shots automatically catch fast phantoms.",
            tip_de: "Orbit Drones und Ricochet Shots fangen schnelle Phantome automatisch ab.",
            accent: Color::srgb(0.32, 0.92, 1.0),
            showroom_scale: 1.62,
        },
        UnitKind::Boss(BossKind::SpiderMech) => EnemyShowroomInfo {
            kind,
            name_en: "Crimson Spider-Mech",
            name_de: "Crimson Spider-Mech",
            role_en: "STAGE BOSS · SHIELD",
            role_de: "STAGE BOSS · SCHILD",
            desc_en: "A 4-legged dreadnought walker armed with twin rotary cannons and a regenerating Cyan Shield Core!",
            desc_de: "Ein vierbeiniger Dreadnought-Läufer mit Zwillingskanonen und einem aufladbaren Cyan Shield Core!",
            tip_en: "Shatter its Cyan Shield Core to trigger a +160 bonus damage stagger burst!",
            tip_de: "Zerstöre seinen Cyan Shield Core für einen +160 Bonus-Schaden Stagger-Burst!",
            accent: Color::srgb(1.0, 0.26, 0.34),
            showroom_scale: 0.78,
        },
        UnitKind::Boss(BossKind::DrmTitan) => EnemyShowroomInfo {
            kind,
            name_en: "DRM Padlock Titan",
            name_de: "DRM Padlock Titan",
            role_en: "STAGE BOSS · BOMBS",
            role_de: "STAGE BOSS · BOMBEN",
            desc_en: "A colossal armored vault-titan with a spinning chrome shackle crown that bowls glowing Bowling Bombs down your lane!",
            desc_de: "Ein gewaltiger Tresor-Titan mit drehender Krone, der leuchtende Bowling Bombs die Bahn hinunterrollt!",
            tip_en: "Dodge or shoot the Rolling Bowling Bombs before they hit your squad!",
            tip_de: "Weiche den Rolling Bowling Bombs aus oder schieße sie rechtzeitig ab!",
            accent: Color::srgb(1.0, 0.78, 0.24),
            showroom_scale: 0.78,
        },
        UnitKind::Boss(BossKind::Root2ShellOverlord) => EnemyShowroomInfo {
            kind,
            name_en: "Root2Shell Overlord",
            name_de: "Root2Shell Overlord",
            role_en: "STAGE BOSS · SPLITTER",
            role_de: "STAGE BOSS · SPLITTER",
            desc_en: "The winged obsidian-magenta apex exploit! At 50% HP it unleashes a Splitter Surge of elite reinforcements.",
            desc_de: "Der geflügelte Obsidian-Magenta Endboss! Bei 50% HP entfesselt er eine Splitter Surge voller Eliten.",
            tip_en: "Save your Team-Up Ultimate or Explosive Barrels for its 50% HP Splitter Surge!",
            tip_de: "Spare dein Team-Up Ultimate oder Explosive Barrels für die 50%-HP Splitter Surge auf!",
            accent: Color::srgb(0.96, 0.22, 0.90),
            showroom_scale: 0.74,
        },
        _ => EnemyShowroomInfo {
            kind,
            name_en: "Unknown Threat",
            name_de: "Unbekannte Gefahr",
            role_en: "MALWARE",
            role_de: "MALWARE",
            desc_en: "A mysterious rogue process spotted on the Linux highway.",
            desc_de: "Ein geheimnisvoller Prozess auf dem Linux-Highway.",
            tip_en: "Keep firing and multiplying your Tux squad!",
            tip_de: "Feuere weiter und vergrößere dein Tux-Team!",
            accent: Color::srgb(0.60, 0.70, 0.85),
            showroom_scale: 1.25,
        },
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
    pub encountered_enemies: Vec<UnitKind>,
    #[serde(default)]
    pub intro_seen: bool,
    pub settings: AppSettings,
}

impl SaveProfile {
    pub fn record_enemy_encounter(&mut self, kind: UnitKind) -> bool {
        if SHOWROOM_ENEMIES.contains(&kind) && !self.encountered_enemies.contains(&kind) {
            self.encountered_enemies.push(kind);
            true
        } else {
            false
        }
    }

    pub fn has_encountered_enemy(&self, kind: UnitKind) -> bool {
        if self.encountered_enemies.contains(&kind) {
            return true;
        }
        // Existing players who already cleared stages before the Showroom update get Stage 1 basics unlocked!
        if self.highest_unlocked_stage > 0
            && matches!(
                kind,
                UnitKind::TelemetryDrone | UnitKind::DrmLock | UnitKind::Boss(BossKind::SpiderMech)
            )
        {
            return true;
        }
        false
    }

    pub fn discovered_enemy_count(&self) -> usize {
        SHOWROOM_ENEMIES
            .iter()
            .filter(|&&k| self.has_encountered_enemy(k))
            .count()
    }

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
            encountered_enemies: Vec::new(),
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
