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
    MenuBtn,
    TabUpgrades,
    TabHeroes,
    TabStages,
    TabSettings,
    ToggleShowFps,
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
    UpgradeGarrison,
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
    PlayTitleBtn,
    TitleSubtitle,
    StartMenuBtn,
    TapToContinue,
    HowToPlayBtn,
    BuildWheelBtn,
    BootKernelBtn,
    SpinWheelBtn,
    CloseBtn,
    CycleDifficulty,
    ToggleTerminology,
    CycleScreenShake,
    PlayTutorialBtn,
    ToggleMusic,
    ToggleHaptics,
    TabDev,
    ToggleDevMode,
    ShieldBtn,
    ShopSquadBtn,
    EnemiesBtn,
    CycleScarf,
    TabScores,
    NewGameBtn,
    ClearNameBtn,
    RescueBtn,
}

pub fn tr(lang: ResolvedLang, key: UiKey) -> &'static str {
    match (lang, key) {
        (ResolvedLang::En, UiKey::MenuBtn) => "SETTINGS",
        (ResolvedLang::De, UiKey::MenuBtn) => "OPTIONEN",
        (ResolvedLang::En, UiKey::TabUpgrades) => "SHOP",
        (ResolvedLang::De, UiKey::TabUpgrades) => "SHOP",
        (ResolvedLang::En, UiKey::TabHeroes) => "SQUAD",
        (ResolvedLang::De, UiKey::TabHeroes) => "TEAM",
        (ResolvedLang::En, UiKey::TabStages) => "MODES",
        (ResolvedLang::De, UiKey::TabStages) => "MODI",
        (ResolvedLang::En, UiKey::TabSettings) => "SETTINGS",
        (ResolvedLang::De, UiKey::TabSettings) => "OPTIONEN",
        (ResolvedLang::En, UiKey::ToggleShowFps) => "SHOW FPS COUNTER",
        (ResolvedLang::De, UiKey::ToggleShowFps) => "FPS ANZEIGE AN / AUS",
        (ResolvedLang::En, UiKey::TeamUpReady) => "TEAM-UP!",
        (ResolvedLang::De, UiKey::TeamUpReady) => "TEAM-UP!",
        (ResolvedLang::En, UiKey::TeamUpCharging) => "TEAM-UP",
        (ResolvedLang::De, UiKey::TeamUpCharging) => "TEAM-UP",
        (ResolvedLang::En, UiKey::NextStage) => "NEXT STAGE",
        (ResolvedLang::De, UiKey::NextStage) => "NÄCHSTE STAGE",
        (ResolvedLang::En, UiKey::EnterEndless) => "ENDLESS 16+",
        (ResolvedLang::De, UiKey::EnterEndless) => "ENDLESS 16+",
        (ResolvedLang::En, UiKey::PlayAgain) => "PLAY AGAIN",
        (ResolvedLang::De, UiKey::PlayAgain) => "NOCHMAL",
        (ResolvedLang::En, UiKey::Repository) => "SETTINGS",
        (ResolvedLang::De, UiKey::Repository) => "OPTIONEN",
        (ResolvedLang::En, UiKey::PauseTitle) => "PAUSED",
        (ResolvedLang::De, UiKey::PauseTitle) => "PAUSIERT",
        (ResolvedLang::En, UiKey::KernelPanicTitle) => "DEFEATED — Squad Overrun",
        (ResolvedLang::De, UiKey::KernelPanicTitle) => "VERLOREN — Team überrannt",
        (ResolvedLang::En, UiKey::UpgradeFireRate) => "FIRE RATE +12%",
        (ResolvedLang::De, UiKey::UpgradeFireRate) => "FEUERRATE +12%",
        (ResolvedLang::En, UiKey::UpgradeSwarmHp) => "SQUAD HP +14%",
        (ResolvedLang::De, UiKey::UpgradeSwarmHp) => "TEAM-HP +14%",
        (ResolvedLang::En, UiKey::UpgradePowerUps) => "POWER-UPS +18%",
        (ResolvedLang::De, UiKey::UpgradePowerUps) => "POWER-UPS +18%",
        (ResolvedLang::En, UiKey::UpgradeGarrison) => "+1 STARTING TUX",
        (ResolvedLang::De, UiKey::UpgradeGarrison) => "+1 START-TUX",
        (ResolvedLang::En, UiKey::CycleLauncher) => "SWITCH BLASTER",
        (ResolvedLang::De, UiKey::CycleLauncher) => "BLASTER WECHSELN",
        (ResolvedLang::En, UiKey::CyclePrimaryHero) => "PRIMARY HERO",
        (ResolvedLang::De, UiKey::CyclePrimaryHero) => "HAUPTHELD",
        (ResolvedLang::En, UiKey::CyclePartner) => "PARTNER (TEAM-UP)",
        (ResolvedLang::De, UiKey::CyclePartner) => "PARTNER (TEAM-UP)",
        (ResolvedLang::En, UiKey::CycleFps) => "FPS / VSYNC MODE",
        (ResolvedLang::De, UiKey::CycleFps) => "FPS / VSYNC MODE",
        (ResolvedLang::En, UiKey::CycleQuality) => "GRAPHICS",
        (ResolvedLang::De, UiKey::CycleQuality) => "GRAFIK",
        (ResolvedLang::En, UiKey::EnemiesBtn) => "ENEMIES",
        (ResolvedLang::De, UiKey::EnemiesBtn) => "GEGNER",
        (ResolvedLang::En, UiKey::CycleSeason) => "SEASON EVENT",
        (ResolvedLang::De, UiKey::CycleSeason) => "SEASON EVENT",
        (ResolvedLang::En, UiKey::ToggleAudio) => "AUDIO ON / OFF",
        (ResolvedLang::De, UiKey::ToggleAudio) => "AUDIO AN / AUS",
        (ResolvedLang::En, UiKey::CycleLanguage) => "LANGUAGE: EN / DE",
        (ResolvedLang::De, UiKey::CycleLanguage) => "SPRACHE: DE / EN",
        (ResolvedLang::En, UiKey::TrophiesBtn) => "TROPHIES",
        (ResolvedLang::De, UiKey::TrophiesBtn) => "ERFOLGE",
        (ResolvedLang::En, UiKey::ResumeBattle) => "RESUME",
        (ResolvedLang::De, UiKey::ResumeBattle) => "WEITER",
        (ResolvedLang::En, UiKey::OpenPlayGames) => "GOOGLE PLAY ACHIEVEMENTS",
        (ResolvedLang::De, UiKey::OpenPlayGames) => "GOOGLE PLAY ACHIEVEMENTS",
        (ResolvedLang::En, UiKey::PlayTitleBtn) => "PLAY",
        (ResolvedLang::De, UiKey::PlayTitleBtn) => "SPIELEN",
        (ResolvedLang::En, UiKey::TitleSubtitle) => "",
        (ResolvedLang::De, UiKey::TitleSubtitle) => "",
        (ResolvedLang::En, UiKey::StartMenuBtn) => "START MENU",
        (ResolvedLang::De, UiKey::StartMenuBtn) => "STARTMENÜ",
        (ResolvedLang::En, UiKey::TapToContinue) => "Tap card to skip countdown",
        (ResolvedLang::De, UiKey::TapToContinue) => "Tippen zum Überspringen",
        (ResolvedLang::En, UiKey::HowToPlayBtn) => "HOW TO PLAY",
        (ResolvedLang::De, UiKey::HowToPlayBtn) => "ANLEITUNG",
        (ResolvedLang::En, UiKey::BuildWheelBtn) => "STYLE & BONUS",
        (ResolvedLang::De, UiKey::BuildWheelBtn) => "STIL & BONUS",
        (ResolvedLang::En, UiKey::BootKernelBtn) => "LET'S GO!",
        (ResolvedLang::De, UiKey::BootKernelBtn) => "LOS GEHT'S!",
        (ResolvedLang::En, UiKey::SpinWheelBtn) => "SPIN BONUS WHEEL!",
        (ResolvedLang::De, UiKey::SpinWheelBtn) => "BONUS-RAD DREHEN!",
        (ResolvedLang::En, UiKey::CloseBtn) => "DONE",
        (ResolvedLang::De, UiKey::CloseBtn) => "FERTIG",
        (ResolvedLang::En, UiKey::CycleDifficulty) => "DIFFICULTY",
        (ResolvedLang::De, UiKey::CycleDifficulty) => "SCHWIERIGKEIT",
        (ResolvedLang::En, UiKey::ToggleTerminology) => "LABELS: SIMPLE / TECH",
        (ResolvedLang::De, UiKey::ToggleTerminology) => "BEGRIFFE: EINFACH / TECH",
        (ResolvedLang::En, UiKey::CycleScreenShake) => "SCREEN SHAKE",
        (ResolvedLang::De, UiKey::CycleScreenShake) => "KAMERA-SHAKE",
        (ResolvedLang::En, UiKey::PlayTutorialBtn) => "WARM-UP",
        (ResolvedLang::De, UiKey::PlayTutorialBtn) => "TUTORIAL",
        (ResolvedLang::En, UiKey::ToggleMusic) => "MUSIC ON / OFF",
        (ResolvedLang::De, UiKey::ToggleMusic) => "MUSIK AN / AUS",
        (ResolvedLang::En, UiKey::ToggleHaptics) => "HAPTICS ON / OFF",
        (ResolvedLang::De, UiKey::ToggleHaptics) => "VIBRATION AN / AUS",
        (ResolvedLang::En, UiKey::TabDev) => "DEV",
        (ResolvedLang::De, UiKey::TabDev) => "DEV",
        (ResolvedLang::En, UiKey::ToggleDevMode) => "DEV MENU",
        (ResolvedLang::De, UiKey::ToggleDevMode) => "DEV-MENÜ",
        (ResolvedLang::En, UiKey::ShieldBtn) => "SHIELD",
        (ResolvedLang::De, UiKey::ShieldBtn) => "SCHILD",
        (ResolvedLang::En, UiKey::ShopSquadBtn) => "SHOP & SQUAD",
        (ResolvedLang::De, UiKey::ShopSquadBtn) => "SHOP & TEAM",
        (ResolvedLang::En, UiKey::CycleScarf) => "TUX SCARF STYLE",
        (ResolvedLang::De, UiKey::CycleScarf) => "TUX-SCHAL STIL",
        (ResolvedLang::En, UiKey::TabScores) => "RANKING",
        (ResolvedLang::De, UiKey::TabScores) => "RANGLISTE",
        (ResolvedLang::En, UiKey::NewGameBtn) => "NEW GAME",
        (ResolvedLang::De, UiKey::NewGameBtn) => "NEUES SPIEL",
        (ResolvedLang::En, UiKey::ClearNameBtn) => "CLEAR",
        (ResolvedLang::De, UiKey::ClearNameBtn) => "LEEREN",
        (ResolvedLang::En, UiKey::RescueBtn) => "RESCUE",
        (ResolvedLang::De, UiKey::RescueBtn) => "RETTEN",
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
        AchievementId::HighRefreshEnthusiast => "Spiele mit 90+ FPS oder Mailbox/Uncapped Mode.",
        AchievementId::FoldableFlex => "Wechsle live in den Foldable Tabletop/Book Modus.",
    }
}

/// Concise post-stage Security Debrief explaining the real-world Linux/CVE concepts encountered!
pub fn tr_stage_debrief(lang: ResolvedLang, stage_1based: usize) -> &'static str {
    let is_de = lang == ResolvedLang::De;
    match (stage_1based, is_de) {
        (1, true) => {
            "FIELD NOTE — Fork Bomb & Telemetry:\n\
             Blaue '| fork x2' Gates nutzen fork(), um deine Tux-Prozesse blitzschnell zu vervielfachen (wie eine kontrollierte Fork Bomb ':(){ :|:& };:').\n\
             Cyber-Wasp Telemetry Drones spionieren offene Systeme aus — gut abgewehrt!"
        }
        (1, false) => {
            "FIELD NOTE — Fork Bomb & Telemetry:\n\
             Blue '| fork x2' gates use Unix fork() to multiply your Tux processes rapidly (like a controlled Fork Bomb ':(){ :|:& };:').\n\
             Cyber-Wasp Telemetry Drones harvest data from open systems — well defended!"
        }
        (2, true) => {
            "FIELD NOTE — DRM Locks & iptables Firewalls:\n\
             DRM Vault Mechs sperren Nutzer aus ihrer eigenen Hardware aus.\n\
             Solide 'iptables' Firewall-Wände blocken Schüsse als Deckung — sie zu durchbrechen löst eine Breach-Schockwelle (+1 Tux) aus!"
        }
        (2, false) => {
            "FIELD NOTE — DRM Locks & iptables Firewalls:\n\
             DRM Vault Mechs lock users out of their own devices.\n\
             Solid 'iptables' Firewall walls block shots as enemy cover — breaching one triggers an explosive shockwave (+1 Tux)!"
        }
        (3, true) => {
            "FIELD NOTE — XZ Backdoor (CVE-2024-3094):\n\
             2024 wurde eine versteckte Backdoor in 'xz-utils' kurz vor der Auslieferung entdeckt.\n\
             Verdächtige grüne 'XZ?' Gates sind getarnte Fallen — beschieße sie zuerst zum Audit & Patchen!"
        }
        (3, false) => {
            "FIELD NOTE — XZ Backdoor (CVE-2024-3094):\n\
             In 2024, a covert supply-chain backdoor in 'xz-utils' was caught just before hitting major distros.\n\
             Suspicious green 'XZ?' gates are traps — shoot them first to audit & cleanse them!"
        }
        (4, true) => {
            "FIELD NOTE — Dirty Wrap (CVE-2026-145930):\n\
             Unprivilegierte 'uid=1000' Prozesse versuchen eine Privilege Escalation zu 'uid=0' (root), sobald sie ungesicherte Gates berühren.\n\
             Schalte sie aus, bevor sie zu gepanzerten Root-Hulks mutieren!"
        }
        (4, false) => {
            "FIELD NOTE — Dirty Wrap (CVE-2026-145930):\n\
             Unprivileged 'uid=1000' units attempt local Privilege Escalation to 'uid=0' (root) on touching unhardened gates.\n\
             Eliminate them before they mutate into armored Root-Hulks!"
        }
        (5, true) => {
            "FIELD NOTE — Root2Shell (CVE-2025-55182):\n\
             Kritische RCE-Lücken (CVSS 10.0) übernehmen ungeschützte Prozesse aus der Ferne.\n\
             Goldene 'LIVEPATCH' Schilde härten deinen Tux-Squad und blockieren Root2Shell-Hijacks komplett!"
        }
        (5, false) => {
            "FIELD NOTE — Root2Shell (CVE-2025-55182):\n\
             Critical Remote Code Execution flaws (CVSS 10.0) hijack unhardened processes.\n\
             Golden 'LIVEPATCH' shields harden your Tux Squad and completely block Root2Shell takeovers!"
        }
        (6, true) => {
            "FIELD NOTE — regreSSHion (CVE-2024-6387):\n\
             Eine Race Condition im OpenSSH SIGALRM Signal-Handler löst plötzliche Gegner-Wellen aus.\n\
             Halte Flächenwaffen wie 'grep 3-Way' oder 'rm -rf Plasma' für Surges bereit!"
        }
        (6, false) => {
            "FIELD NOTE — regreSSHion (CVE-2024-6387):\n\
             An OpenSSH SIGALRM signal-handler race condition triggers sudden enemy surge waves.\n\
             Keep crowd-control weapons like 'grep 3-Way' or 'rm -rf Plasma' ready for surges!"
        }
        (7, true) => {
            "FIELD NOTE — Use-After-Free & Rust Memory Safety:\n\
             Speicherfehler (UAF) lassen nach dem Besiegen von Bloatware gefährliche Glitch-Echos zurück.\n\
             Mit Ferris (Rust) im Team verhindern Memory-Safe Treffer diese UAF-Echos!"
        }
        (7, false) => {
            "FIELD NOTE — Use-After-Free & Rust Memory Safety:\n\
             Dangling-pointer UAF bugs leave fragile glitch echoes behind when Bloatware falls.\n\
             Bringing Ferris (Rust) grants Memory-Safe hits that prevent UAF echoes!"
        }
        (8, true) => {
            "FIELD NOTE — Heartbleed (CVE-2014-0160):\n\
             Ein OpenSSL TLS Heartbeat Buffer-Overread ließ vertrauliche Daten seitlich aus dem Speicher lecken.\n\
             Im Kampf flankieren Heartbleed-Leaks von den Bahnrändern!"
        }
        (8, false) => {
            "FIELD NOTE — Heartbleed (CVE-2014-0160):\n\
             An OpenSSL TLS heartbeat buffer over-read leaked private memory from the edges.\n\
             In battle, Heartbleed Leaks flank from the left and right edges of the lane!"
        }
        (9, true) => {
            "FIELD NOTE — Log4Shell (CVE-2021-44228):\n\
             Unsichere '${jndi:...}' Log-Lookups erschütterten das gesamte Internet mit einer Schockwelle.\n\
             Livepatch-Hardening schützt deinen Squad vor dem Rückstoß!"
        }
        (9, false) => {
            "FIELD NOTE — Log4Shell (CVE-2021-44228):\n\
             Unsafe '${jndi:...}' log lookups sent shockwaves across the internet.\n\
             Livepatch hardening shields your squad from the knockback wave!"
        }
        (10, true) => {
            "FIELD NOTE — System-Defense & Multi-CVE:\n\
             Kernel Ogres & Bosse testen jede Schutzschicht: Livepatch, Memory Safety, Weapon-Crates und dein Distro-Build!"
        }
        (10, false) => {
            "FIELD NOTE — System Defense & Multi-CVE:\n\
             Kernel Ogres & Bosses test every defense layer: Livepatch, Memory Safety, Weapon Crates, and your Distro build!"
        }
        (11, true) => {
            "FIELD NOTE — Fork-Bomb Imp & Crypto-Miner Rig:\n\
             Fork-Bomb Imps teilen sich bei normalen Treffern in 2 UAF Echoes — stoppe sie mit Plasma oder Cryo!\n\
             Crypto-Miner Rigs feuern goldene Schildbrecher-Lanzen."
        }
        (11, false) => {
            "FIELD NOTE — Fork-Bomb Imp & Crypto-Miner Rig:\n\
             Fork-Bomb Imps split into 2 UAF Echoes on normal kills — vaporize them with Plasma or Cryo!\n\
             Crypto-Miner Rigs launch golden Shield Breaker lances."
        }
        (12, true) => {
            "FIELD NOTE — Packet Siphon Leech & Zero-Day Specter:\n\
             Packet Siphon Leeches heilen sich laufend — halte schnelles Dauerfeuer drauf!\n\
             Zero-Day Specter blinken seitlich aus und sind anfällig gegen Memory-Safe Treffer."
        }
        (12, false) => {
            "FIELD NOTE — Packet Siphon Leech & Zero-Day Specter:\n\
             Packet Siphon Leeches regenerate continuously — overwhelm them with rapid fire!\n\
             Zero-Day Specters phase-blink sideways and take heavy Memory-Safe damage."
        }
        (13, true) => {
            "FIELD NOTE — Ransomware Warden & Botnet Hive Node:\n\
             Ransomware Wardens entziehen Schilden 2,5s Laufzeit. Botnet Hive Nodes rufen ständig Drohnen — zerstöre sie zuerst!"
        }
        (13, false) => {
            "FIELD NOTE — Ransomware Warden & Botnet Hive Node:\n\
             Ransomware Wardens drain 2.5s of shield duration. Botnet Hive Nodes summon drones — focus them first!"
        }
        (14, true) => {
            "FIELD NOTE — Buffer-Overflow Ram & DNS-Poison Spore:\n\
             Buffer-Overflow Rams sprinten kurz vor deiner Linie los und brechen Schilde.\n\
             DNS-Poison Spores legen Gift-Zonen — weiche dem inneren Zündkreis aus!"
        }
        (14, false) => {
            "FIELD NOTE — Buffer-Overflow Ram & DNS-Poison Spore:\n\
             Buffer-Overflow Rams accelerate at close range and break shields.\n\
             DNS-Poison Spores drop hazard pools — step out before the inner fuse ring fills!"
        }
        (_, true) => {
            "FIELD NOTE — Quantum Core Apex:\n\
             Kernel Panic Vortex & Proprietary Cloud Hydra prüfen alle Fähigkeiten entlang des Quantum Bus. Kombiniere Cryo, Railgun, Plasma und Livepatch!"
        }
        (_, false) => {
            "FIELD NOTE — Quantum Core Apex:\n\
             Kernel Panic Vortex & Proprietary Cloud Hydra test every skill along the Quantum Bus. Combine Cryo, Railgun, Plasma, and Livepatch!"
        }
    }
}

pub fn tr_campaign_act_name(lang: ResolvedLang, act_number: u8) -> &'static str {
    let is_de = lang == ResolvedLang::De;
    match (act_number, is_de) {
        (1, true) => "AKT I · Boot Highway",
        (1, false) => "ACT I · Boot Highway",
        (2, true) => "AKT II · Cryo Data Center",
        (2, false) => "ACT II · Cryo Data Center",
        (3, true) => "AKT III · Neon Mainframe",
        (3, false) => "ACT III · Neon Mainframe",
        (4, true) => "AKT IV · Container Dockyard",
        (4, false) => "ACT IV · Container Dockyard",
        (5, true) => "AKT V · Quantum Citadel",
        (5, false) => "ACT V · Quantum Citadel",
        (_, true) => "ENDLESS OVERDRIVE",
        (_, false) => "ENDLESS OVERDRIVE",
    }
}

pub fn tr_campaign_act_goal(lang: ResolvedLang, act_number: u8) -> &'static str {
    let is_de = lang == ResolvedLang::De;
    match (act_number, is_de) {
        (1, true) => "Durchbrich die Perimeter-Sperre",
        (1, false) => "Break the Perimeter Lock",
        (2, true) => "Stoppe den Supply-Chain Breach",
        (2, false) => "Stop the Supply-Chain Breach",
        (3, true) => "Reinige die Memory Corruptors",
        (3, false) => "Purge the Memory Corruptors",
        (4, true) => "Zerschmettere den Walled Garden",
        (4, false) => "Shatter the Walled Garden",
        (5, true) => "Besiege die Cloud Hydra & befreie das System",
        (5, false) => "Defeat the Cloud Hydra & Free the System",
        (_, true) => "Verteidige das befreite Netzwerk gegen Apex-Ränge",
        (_, false) => "Defend the Liberated Network Against Apex Ranks",
    }
}

pub fn tr_campaign_progress_debrief(
    lang: ResolvedLang,
    stage_1based: usize,
    nodes_liberated: usize,
    endless: bool,
) -> String {
    let is_de = lang == ResolvedLang::De;
    let next_stage = stage_1based + 1;
    let next_lv = tuxfighter_sim::components::SwarmUnit::base_enemy_level_for_stage(next_stage);
    if endless || stage_1based >= 16 {
        if is_de {
            format!(
                "ENDLESS FORTSCHRITT: Stage {stage_1based} gesichert! Nächste Welle: Apex-Gegner LV.{next_lv}."
            )
        } else {
            format!(
                "ENDLESS PROGRESS: Stage {stage_1based} secured! Next sector: Apex enemies LV.{next_lv}."
            )
        }
    } else if nodes_liberated >= 15 {
        if is_de {
            format!(
                "SYSTEM BEFREIT ({nodes_liberated}/15 Core Nodes)! Wage dich in Endless Overdrive (LV.{next_lv}+) für neue Rekorde!"
            )
        } else {
            format!(
                "SYSTEM LIBERATED ({nodes_liberated}/15 Core Nodes)! Push into Endless Overdrive (LV.{next_lv}+) for new records!"
            )
        }
    } else {
        let act = tuxfighter_sim::level::campaign_act_for_stage(next_stage.min(15));
        let act_name = tr_campaign_act_name(lang, act.act_number);
        let armor_note = if next_lv >= 2 {
            if is_de {
                format!(" · Gegner LV.{next_lv} (Armor Shield!)")
            } else {
                format!(" · Enemies LV.{next_lv} (Armor Shield!)")
            }
        } else {
            String::new()
        };
        if is_de {
            format!(
                "MISSION: {nodes_liberated}/15 Core Nodes befreit · Nächstes Ziel: {act_name} (S{next_stage:02}){armor_note}"
            )
        } else {
            format!(
                "MISSION: {nodes_liberated}/15 Core Nodes liberated · Next: {act_name} (S{next_stage:02}){armor_note}"
            )
        }
    }
}
