use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::heroes::TeamUpKind;

/// Cross-platform achievements tracked in Rust and optionally synced to Google Play Games Services v2
/// on Android via `play_games_key`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AchievementId {
    FirstBoot,
    KernelMaintainer,
    RollingRelease15,
    RollingRelease25,
    DailyBuilder,
    ZeroDayResponder,
    Root2ShellSurvivor,
    CleanAudit,
    ForkBomb,
    DreamTeam,
    RelayHijacker,
    PackageCollector,
    MemorySafe,
    KernelModder,
    SantasKernel,
    HappyNewEpoch,
    EasterEggHunter,
    SpookyDaemon,
    HappyBirthdayLinux,
    HighRefreshEnthusiast,
    FoldableFlex,
}

#[derive(Debug, Clone, Copy)]
pub struct AchievementDef {
    pub id: AchievementId,
    pub title: &'static str,
    pub description: &'static str,
    pub target: u32,
    pub reward_commits: u32,
    /// Resource key mapped to `@string/achievement_<key>` in Android `games-ids.xml`.
    pub play_games_key: &'static str,
}

pub const ACHIEVEMENT_CATALOG: [AchievementDef; 21] = [
    AchievementDef {
        id: AchievementId::FirstBoot,
        title: "First Boot",
        description: "Overthrow Stage 01 Monolith.",
        target: 1,
        reward_commits: 50,
        play_games_key: "first_boot",
    },
    AchievementDef {
        id: AchievementId::KernelMaintainer,
        title: "Kernel Maintainer",
        description: "Clear all 10 Campaign Stages.",
        target: 1,
        reward_commits: 250,
        play_games_key: "kernel_maintainer",
    },
    AchievementDef {
        id: AchievementId::RollingRelease15,
        title: "Rolling Release",
        description: "Clear Endless Stage 15 (First Mega-Boss).",
        target: 1,
        reward_commits: 200,
        play_games_key: "rolling_release_15",
    },
    AchievementDef {
        id: AchievementId::RollingRelease25,
        title: "Arch-Tier Legend",
        description: "Clear Endless Stage 25.",
        target: 1,
        reward_commits: 400,
        play_games_key: "rolling_release_25",
    },
    AchievementDef {
        id: AchievementId::DailyBuilder,
        title: "Nightly CI",
        description: "Clear a Daily Build challenge stage.",
        target: 1,
        reward_commits: 120,
        play_games_key: "daily_builder",
    },
    AchievementDef {
        id: AchievementId::ZeroDayResponder,
        title: "Zero-Day Responder",
        description: "Neutralize your first CVE elite.",
        target: 1,
        reward_commits: 60,
        play_games_key: "zero_day_responder",
    },
    AchievementDef {
        id: AchievementId::Root2ShellSurvivor,
        title: "Root2Shell Survivor",
        description: "Neutralize 10 CVE elites across matches.",
        target: 10,
        reward_commits: 180,
        play_games_key: "root2shell_survivor",
    },
    AchievementDef {
        id: AchievementId::CleanAudit,
        title: "Clean Security Audit",
        description: "Win a Boss stage with 0 Root2Shell hijacks.",
        target: 1,
        reward_commits: 160,
        play_games_key: "clean_audit",
    },
    AchievementDef {
        id: AchievementId::ForkBomb,
        title: "Fork Bomb :(){ :|:& };:",
        description: "Have 100+ friendly Tux units active at once.",
        target: 1,
        reward_commits: 120,
        play_games_key: "fork_bomb",
    },
    AchievementDef {
        id: AchievementId::DreamTeam,
        title: "Upstream Dream Team",
        description: "Unleash 3 different Hero Team-Up Ultimates.",
        target: 3,
        reward_commits: 150,
        play_games_key: "dream_team",
    },
    AchievementDef {
        id: AchievementId::RelayHijacker,
        title: "Relay Hijacker",
        description: "Capture 10 intermediate Relays.",
        target: 10,
        reward_commits: 140,
        play_games_key: "relay_hijacker",
    },
    AchievementDef {
        id: AchievementId::PackageCollector,
        title: "Package Manager Pro",
        description: "Smash open 15 Power-Up crates.",
        target: 15,
        reward_commits: 120,
        play_games_key: "package_collector",
    },
    AchievementDef {
        id: AchievementId::MemorySafe,
        title: "Memory Safe by Default",
        description: "Win a stage with Ferris as Primary or Partner.",
        target: 1,
        reward_commits: 80,
        play_games_key: "memory_safe",
    },
    AchievementDef {
        id: AchievementId::KernelModder,
        title: "insmod Master",
        description: "Load 3 Kernel Modules in a single Endless run.",
        target: 1,
        reward_commits: 150,
        play_games_key: "kernel_modder",
    },
    AchievementDef {
        id: AchievementId::SantasKernel,
        title: "Santa's Little Kernel",
        description: "Win a match during Kernel Frost (Christmas).",
        target: 1,
        reward_commits: 100,
        play_games_key: "santas_kernel",
    },
    AchievementDef {
        id: AchievementId::HappyNewEpoch,
        title: "Happy New Epoch",
        description: "Win a match during Epoch Rollover (New Year).",
        target: 1,
        reward_commits: 100,
        play_games_key: "happy_new_epoch",
    },
    AchievementDef {
        id: AchievementId::EasterEggHunter,
        title: "Easter Egg Hunter",
        description: "Win a match during the Easter Egg Hunt event.",
        target: 1,
        reward_commits: 100,
        play_games_key: "easter_egg_hunter",
    },
    AchievementDef {
        id: AchievementId::SpookyDaemon,
        title: "SIGKILL the Zombies",
        description: "Win a match during Zombie Process Night (Halloween).",
        target: 1,
        reward_commits: 100,
        play_games_key: "spooky_daemon",
    },
    AchievementDef {
        id: AchievementId::HappyBirthdayLinux,
        title: "Happy Birthday Linux",
        description: "Win a match during Linux Kernel Day (Aug 25).",
        target: 1,
        reward_commits: 120,
        play_games_key: "happy_birthday_linux",
    },
    AchievementDef {
        id: AchievementId::HighRefreshEnthusiast,
        title: "Silky Smooth Hz",
        description: "Play with high-refresh (>90 FPS) or Mailbox/Uncapped mode.",
        target: 1,
        reward_commits: 60,
        play_games_key: "high_refresh_enthusiast",
    },
    AchievementDef {
        id: AchievementId::FoldableFlex,
        title: "Foldable Flex",
        description: "Adapt live to a foldable Tabletop/Book hinge posture.",
        target: 1,
        reward_commits: 80,
        play_games_key: "foldable_flex",
    },
];

impl AchievementId {
    pub fn def(self) -> &'static AchievementDef {
        ACHIEVEMENT_CATALOG
            .iter()
            .find(|d| d.id == self)
            .expect("every AchievementId must be present in ACHIEVEMENT_CATALOG")
    }
}

/// Outcome returned when updating achievement progress so app & platform bridges can react.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AchievementUpdate {
    pub id: AchievementId,
    pub delta_applied: u32,
    pub newly_unlocked: bool,
}

/// Persistent achievement unlock and incremental progress state stored in `SaveProfile`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AchievementProgress {
    #[serde(default)]
    pub unlocked: Vec<AchievementId>,
    #[serde(default)]
    pub counters: BTreeMap<AchievementId, u32>,
    #[serde(default)]
    pub teamups_used: Vec<TeamUpKind>,
}

impl AchievementProgress {
    pub fn is_unlocked(&self, id: AchievementId) -> bool {
        self.unlocked.contains(&id)
    }

    pub fn count(&self, id: AchievementId) -> u32 {
        let def = id.def();
        if self.is_unlocked(id) {
            def.target
        } else {
            self.counters.get(&id).copied().unwrap_or(0).min(def.target)
        }
    }

    pub fn unlocked_count(&self) -> usize {
        self.unlocked.len()
    }

    pub fn total_count() -> usize {
        ACHIEVEMENT_CATALOG.len()
    }

    /// Unlocks a one-shot achievement immediately if not yet unlocked.
    pub fn unlock(&mut self, id: AchievementId) -> Option<AchievementUpdate> {
        if self.is_unlocked(id) {
            return None;
        }
        let target = id.def().target;
        self.unlocked.push(id);
        self.counters.insert(id, target);
        Some(AchievementUpdate {
            id,
            delta_applied: target,
            newly_unlocked: true,
        })
    }

    /// Increments an incremental achievement by `delta` and unlocks it when `count >= target`.
    pub fn increment(&mut self, id: AchievementId, delta: u32) -> Option<AchievementUpdate> {
        if delta == 0 || self.is_unlocked(id) {
            return None;
        }
        let target = id.def().target;
        let entry = self.counters.entry(id).or_insert(0);
        let before = *entry;
        *entry = entry.saturating_add(delta).min(target);
        let applied = *entry - before;
        if applied == 0 {
            return None;
        }
        let newly_unlocked = *entry >= target;
        if newly_unlocked {
            self.unlocked.push(id);
        }
        Some(AchievementUpdate {
            id,
            delta_applied: applied,
            newly_unlocked,
        })
    }

    /// Records a distinct Team-Up Ultimate used and updates `DreamTeam`.
    pub fn record_teamup(&mut self, teamup: TeamUpKind) -> Option<AchievementUpdate> {
        if self.teamups_used.contains(&teamup) {
            return None;
        }
        self.teamups_used.push(teamup);
        self.increment(AchievementId::DreamTeam, 1)
    }
}
