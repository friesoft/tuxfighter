use std::sync::OnceLock;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use tuxfighter_sim::achievements::AchievementId;
use tuxfighter_sim::endless::{KernelModule, StageMutator};
use tuxfighter_sim::seasons::{SeasonId, SeasonPreference};

use crate::settings::FrameRateMode;

/// User-selected language preference (`Auto` follows OS / Browser / Android locale).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum LanguagePreference {
    #[default]
    Auto,
    En,
    De,
}

impl LanguagePreference {
    pub fn next(self) -> Self {
        match self {
            LanguagePreference::Auto => LanguagePreference::De,
            LanguagePreference::De => LanguagePreference::En,
            LanguagePreference::En => LanguagePreference::Auto,
        }
    }

    pub fn resolve(self, system_lang: ResolvedLang) -> ResolvedLang {
        match self {
            LanguagePreference::Auto => system_lang,
            LanguagePreference::En => ResolvedLang::En,
            LanguagePreference::De => ResolvedLang::De,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            LanguagePreference::Auto => "Auto",
            LanguagePreference::En => "EN",
            LanguagePreference::De => "DE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ResolvedLang {
    #[default]
    En,
    De,
}

impl ResolvedLang {
    pub fn code(self) -> &'static str {
        match self {
            ResolvedLang::En => "EN",
            ResolvedLang::De => "DE",
        }
    }
}

/// Optional platform locale hint pushed from Android `Locale.getDefault().language` over JNI.
static PLATFORM_LOCALE_HINT: OnceLock<String> = OnceLock::new();

pub fn set_platform_locale_hint(lang_code: String) {
    let _ = PLATFORM_LOCALE_HINT.set(lang_code);
}

pub fn detect_system_language() -> ResolvedLang {
    if let Some(hint) = PLATFORM_LOCALE_HINT.get()
        && hint.to_ascii_lowercase().starts_with("de")
    {
        return ResolvedLang::De;
    }

    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window()
            && let Some(lang) = window.navigator().language()
            && lang.to_ascii_lowercase().starts_with("de")
        {
            return ResolvedLang::De;
        }
        ResolvedLang::En
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        for var in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
            if let Ok(val) = std::env::var(var)
                && !val.is_empty()
            {
                if val.to_ascii_lowercase().starts_with("de") {
                    return ResolvedLang::De;
                }
                break;
            }
        }
        ResolvedLang::En
    }
}

#[derive(Resource, Debug, Clone, Copy)]
pub struct ActiveLanguage {
    pub lang: ResolvedLang,
    pub system_lang: ResolvedLang,
}

impl Default for ActiveLanguage {
    fn default() -> Self {
        let system_lang = detect_system_language();
        Self {
            lang: system_lang,
            system_lang,
        }
    }
}

impl ActiveLanguage {
    pub fn from_preference(pref: LanguagePreference) -> Self {
        let system_lang = detect_system_language();
        Self {
            lang: pref.resolve(system_lang),
            system_lang,
        }
    }

    pub fn apply_preference(&mut self, pref: LanguagePreference) {
        self.lang = pref.resolve(self.system_lang);
    }

    pub fn is_de(self) -> bool {
        self.lang == ResolvedLang::De
    }
}

/// Localized UI strings (English & German, keeping all technical terms in English).
#[derive(Debug, Clone, Copy)]
pub enum UiKey {
    ControlsHint,
    TeamUpReady,
    TeamUpCharging,
    NextStage,
    EnterEndless,
    PlayAgain,
    Repository,
    PauseTitle,
    KernelPanicTitle,
    UpgradeFireRate,
    UpgradeSwarmHp,
    UpgradePowerUps,
    CycleLauncher,
    CyclePrimaryHero,
    CyclePartner,
    CycleFps,
    CycleQuality,
    CycleSeason,
    ToggleAudio,
    CycleLanguage,
    TrophiesBtn,
    ResumeBattle,
    OpenPlayGames,
}

pub fn tr(lang: ResolvedLang, key: UiKey) -> &'static str {
    match (lang, key) {
        (ResolvedLang::En, UiKey::ControlsHint) => {
            "Drag or A/D + Space | [TAB] Repository | [H]/[T] Heroes | [E] Team-Up | [F] FPS"
        }
        (ResolvedLang::De, UiKey::ControlsHint) => {
            "Ziehen oder A/D + Space | [TAB] Repository | [H]/[T] Heroes | [E] Team-Up | [F] FPS"
        }
        (ResolvedLang::En, UiKey::TeamUpReady) => "LAUNCH TEAM-UP! [E]",
        (ResolvedLang::De, UiKey::TeamUpReady) => "TEAM-UP STARTEN! [E]",
        (ResolvedLang::En, UiKey::TeamUpCharging) => "TEAM-UP",
        (ResolvedLang::De, UiKey::TeamUpCharging) => "TEAM-UP",
        (ResolvedLang::En, UiKey::NextStage) => "NEXT STAGE ->",
        (ResolvedLang::De, UiKey::NextStage) => "NÄCHSTE STAGE ->",
        (ResolvedLang::En, UiKey::EnterEndless) => "ENTER ENDLESS 11+ ->",
        (ResolvedLang::De, UiKey::EnterEndless) => "ENDLESS 11+ STARTEN ->",
        (ResolvedLang::En, UiKey::PlayAgain) => "PLAY AGAIN [R]",
        (ResolvedLang::De, UiKey::PlayAgain) => "NOCHMAL SPIELEN [R]",
        (ResolvedLang::En, UiKey::Repository) => "THE REPOSITORY",
        (ResolvedLang::De, UiKey::Repository) => "THE REPOSITORY",
        (ResolvedLang::En, UiKey::PauseTitle) => "PAUSED [ESC / P]",
        (ResolvedLang::De, UiKey::PauseTitle) => "PAUSIERT [ESC / P]",
        (ResolvedLang::En, UiKey::KernelPanicTitle) => "KERNEL PANIC! — Defense Breached",
        (ResolvedLang::De, UiKey::KernelPanicTitle) => "KERNEL PANIC! — Verteidigung durchbrochen",
        (ResolvedLang::En, UiKey::UpgradeFireRate) => "UPGRADE FIRE RATE (+12%)",
        (ResolvedLang::De, UiKey::UpgradeFireRate) => "FIRE RATE UPGRADE (+12%)",
        (ResolvedLang::En, UiKey::UpgradeSwarmHp) => "UPGRADE SWARM HP (+14%)",
        (ResolvedLang::De, UiKey::UpgradeSwarmHp) => "SWARM HP UPGRADE (+14%)",
        (ResolvedLang::En, UiKey::UpgradePowerUps) => "UPGRADE POWER-UPS (+18%)",
        (ResolvedLang::De, UiKey::UpgradePowerUps) => "POWER-UPS UPGRADE (+18%)",
        (ResolvedLang::En, UiKey::CycleLauncher) => "CYCLE / UNLOCK LAUNCHER",
        (ResolvedLang::De, UiKey::CycleLauncher) => "LAUNCHER WECHSELN / KAUFEN",
        (ResolvedLang::En, UiKey::CyclePrimaryHero) => "CYCLE / UNLOCK PRIMARY HERO",
        (ResolvedLang::De, UiKey::CyclePrimaryHero) => "HERO WECHSELN / FREISCHALTEN",
        (ResolvedLang::En, UiKey::CyclePartner) => "CYCLE PARTNER (TEAM-UP)",
        (ResolvedLang::De, UiKey::CyclePartner) => "PARTNER WECHSELN (TEAM-UP)",
        (ResolvedLang::En, UiKey::CycleFps) => "CYCLE FPS / VSYNC [F]",
        (ResolvedLang::De, UiKey::CycleFps) => "FPS / VSYNC WECHSELN [F]",
        (ResolvedLang::En, UiKey::CycleQuality) => "CYCLE 3D QUALITY",
        (ResolvedLang::De, UiKey::CycleQuality) => "3D QUALITY WECHSELN",
        (ResolvedLang::En, UiKey::CycleSeason) => "CYCLE SEASON EVENT",
        (ResolvedLang::De, UiKey::CycleSeason) => "SEASON EVENT WECHSELN",
        (ResolvedLang::En, UiKey::ToggleAudio) => "TOGGLE AUDIO",
        (ResolvedLang::De, UiKey::ToggleAudio) => "AUDIO AN / AUS",
        (ResolvedLang::En, UiKey::CycleLanguage) => "LANGUAGE: EN / DE",
        (ResolvedLang::De, UiKey::CycleLanguage) => "SPRACHE: DE / EN",
        (ResolvedLang::En, UiKey::TrophiesBtn) => "TROPHIES / ACHIEVEMENTS",
        (ResolvedLang::De, UiKey::TrophiesBtn) => "ACHIEVEMENTS",
        (ResolvedLang::En, UiKey::ResumeBattle) => "RESUME BATTLE [TAB]",
        (ResolvedLang::De, UiKey::ResumeBattle) => "WEITERSPIELEN [TAB]",
        (ResolvedLang::En, UiKey::OpenPlayGames) => "OPEN GOOGLE PLAY ACHIEVEMENTS",
        (ResolvedLang::De, UiKey::OpenPlayGames) => "GOOGLE PLAY ACHIEVEMENTS ÖFFNEN",
    }
}

pub fn tr_season_banner(lang: ResolvedLang, season: SeasonId) -> &'static str {
    if lang == ResolvedLang::En {
        return season.modifiers().banner_tagline;
    }
    match season {
        SeasonId::None => "",
        SeasonId::Christmas => "KERNEL FROST EVENT: +20% Commits & +15% Team-Up Charge!",
        SeasonId::NewYear => "EPOCH ROLLOVER EVENT: Feuerwerk aktiv & +25% Commits!",
        SeasonId::Easter => "EASTER EGG HUNT: Crates droppen Golden Egg Commits & Charge!",
        SeasonId::Halloween => "ZOMBIE PROCESS NIGHT: Kürbis-Crates & +20% Commits!",
        SeasonId::KernelDay => "HAPPY BIRTHDAY LINUX! +50% Commits & Goldene Krone für Tux!",
    }
}

pub fn tr_season_short(lang: ResolvedLang, season: SeasonId) -> &'static str {
    if lang == ResolvedLang::En {
        return season.short_label();
    }
    match season {
        SeasonId::None => "Standard",
        SeasonId::Christmas => "Weihnachten",
        SeasonId::NewYear => "Neujahr",
        SeasonId::Easter => "Ostern",
        SeasonId::Halloween => "Halloween",
        SeasonId::KernelDay => "Kernel Day",
    }
}

pub fn tr_season_pref(lang: ResolvedLang, pref: SeasonPreference) -> &'static str {
    if lang == ResolvedLang::En {
        return pref.label();
    }
    match pref {
        SeasonPreference::Auto => "Auto (Kalender)",
        SeasonPreference::Force(s) => tr_season_short(lang, s),
        SeasonPreference::Disabled => "Aus",
    }
}

pub fn tr_fps_mode(lang: ResolvedLang, mode: FrameRateMode) -> &'static str {
    if lang == ResolvedLang::En {
        return mode.label();
    }
    match mode {
        FrameRateMode::AutoVsync => "VSync (Native Hz)",
        FrameRateMode::Mailbox => "Mailbox (Schnell)",
        FrameRateMode::Uncapped => "Uncapped",
    }
}

pub fn tr_mutator_desc(lang: ResolvedLang, m: StageMutator) -> &'static str {
    if lang == ResolvedLang::En {
        return m.short_desc();
    }
    match m {
        StageMutator::ZeroDayStorm => "Schnellere CVEs, 2x Patch Commits",
        StageMutator::Overclock => "Hyper Fire Rate & Speed",
        StageMutator::MirrorGates => "Gates wechseln Polarität bei Nutzung",
        StageMutator::TeamUpFrenzy => "1,8x schnelleres Team-Up Charge",
        StageMutator::RelayRush => "Extra schnelle Capture Relays",
        StageMutator::HeavyMonolith => "+30% Boss HP, +40% Commits",
    }
}

pub fn tr_kernel_module_desc(lang: ResolvedLang, module: KernelModule) -> &'static str {
    if lang == ResolvedLang::En {
        return module.description();
    }
    match module {
        KernelModule::ForkPipe => "+1 extra Tux pro Salve",
        KernelModule::EbpfShield => "Auto-Patch für 2 CVE-Treffer/Stage",
        KernelModule::BorrowChecker => "+35% Swarm HP & +15% DPS",
        KernelModule::DoubleSudo => "Doppelte Team-Up Shockwave + Squad",
        KernelModule::ZeroCopyCache => "+22% Speed & 2x -O3 Speed Pads",
        KernelModule::LivepatchKernel => "Jeder 3. Tux spawnt Hardened",
        KernelModule::OvercommitAlloc => "+1 Bonus-Klon an positiven Gates",
        KernelModule::CronTurbo => "+40% Power-Up Dauer & +30% Charge",
    }
}

pub fn tr_achievement_desc(lang: ResolvedLang, id: AchievementId) -> &'static str {
    if lang == ResolvedLang::En {
        return id.def().description;
    }
    match id {
        AchievementId::FirstBoot => "Besiege den Stage 01 Monolith.",
        AchievementId::KernelMaintainer => "Schaffe alle 10 Campaign Stages.",
        AchievementId::RollingRelease15 => "Schaffe Endless Stage 15 (erster Mega-Boss).",
        AchievementId::RollingRelease25 => "Schaffe Endless Stage 25.",
        AchievementId::DailyBuilder => "Schaffe eine Daily Build Challenge Stage.",
        AchievementId::ZeroDayResponder => "Neutralisiere deinen ersten CVE Elite.",
        AchievementId::Root2ShellSurvivor => "Neutralisiere insgesamt 10 CVE Elites.",
        AchievementId::CleanAudit => "Gewinne eine Boss Stage mit 0 Root2Shell Hijacks.",
        AchievementId::ForkBomb => "Habe 100+ verbündete Tux gleichzeitig aktiv.",
        AchievementId::DreamTeam => "Starte 3 verschiedene Hero Team-Up Ultimates.",
        AchievementId::RelayHijacker => "Erobere insgesamt 10 Capture Relays.",
        AchievementId::PackageCollector => "Öffne insgesamt 15 Power-Up Crates.",
        AchievementId::MemorySafe => "Gewinne eine Stage mit Ferris als Primary oder Partner.",
        AchievementId::KernelModder => "Lade 3 Kernel Modules in einem Endless Run.",
        AchievementId::SantasKernel => "Gewinne ein Match während Kernel Frost (Weihnachten).",
        AchievementId::HappyNewEpoch => "Gewinne ein Match während Epoch Rollover (Neujahr).",
        AchievementId::EasterEggHunter => "Gewinne ein Match während des Easter Egg Hunt Events.",
        AchievementId::SpookyDaemon => {
            "Gewinne ein Match während Zombie Process Night (Halloween)."
        }
        AchievementId::HappyBirthdayLinux => "Gewinne ein Match am Linux Kernel Day (25. Aug.).",
        AchievementId::HighRefreshEnthusiast => "Spiele mit >90 FPS oder Mailbox/Uncapped Mode.",
        AchievementId::FoldableFlex => "Wechsle live in den Foldable Tabletop/Book Modus.",
    }
}
