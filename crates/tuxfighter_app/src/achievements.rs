use std::collections::VecDeque;
use std::sync::OnceLock;

use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;
use tuxfighter_sim::achievements::{AchievementId, AchievementUpdate};
use tuxfighter_sim::components::{HeroId, MatchStats, SimFeedback};
use tuxfighter_sim::endless::EndlessRunState;
use tuxfighter_sim::heroes::HeroLoadout;
use tuxfighter_sim::seasons::{ActiveSeason, SeasonId};

use crate::save::{SaveProfile, save_profile};
use crate::settings::{AppSettings, DisplayLayoutInfo, FoldPosture, FrameRateMode};

/// Platform bridge trait implemented by Android's Google Play Games Services v2 JNI bridge
/// (no-op on Desktop/Web or when Play Games Services is not configured/enabled).
pub trait PlatformAchievementSink: Send + Sync + 'static {
    fn is_available(&self) -> bool;
    fn unlock(&self, play_games_key: &str);
    fn increment(&self, play_games_key: &str, delta: u32);
    fn show_native_ui(&self);
}

static PLATFORM_SINK: OnceLock<Box<dyn PlatformAchievementSink>> = OnceLock::new();

pub fn register_platform_achievement_sink(sink: impl PlatformAchievementSink) {
    let _ = PLATFORM_SINK.set(Box::new(sink));
}

pub fn platform_achievements_available() -> bool {
    PLATFORM_SINK
        .get()
        .map(|s| s.is_available())
        .unwrap_or(false)
}

pub fn open_platform_achievements_ui() {
    if let Some(sink) = PLATFORM_SINK.get()
        && sink.is_available()
    {
        sink.show_native_ui();
    }
}

fn sync_to_platform(update: AchievementUpdate) {
    let Some(sink) = PLATFORM_SINK.get() else {
        return;
    };
    if !sink.is_available() {
        return;
    }
    let def = update.id.def();
    if def.target > 1 {
        if update.delta_applied > 0 {
            sink.increment(def.play_games_key, update.delta_applied);
        }
        if update.newly_unlocked {
            sink.unlock(def.play_games_key);
        }
    } else if update.newly_unlocked {
        sink.unlock(def.play_games_key);
    }
}

/// Toast notification queue displayed in the HUD when achievements unlock.
#[derive(Resource, Debug, Default)]
pub struct AchievementToastQueue {
    pub pending: VecDeque<(String, u32)>,
    pub active: Option<(String, u32, f32)>,
    pub chime_requested: bool,
}

pub fn record_achievement_update(
    update: Option<AchievementUpdate>,
    profile: &mut SaveProfile,
    toasts: &mut AchievementToastQueue,
) -> bool {
    let Some(update) = update else {
        return false;
    };
    sync_to_platform(update);
    if update.newly_unlocked {
        let def = update.id.def();
        profile.total_commits = profile.total_commits.saturating_add(def.reward_commits);
        toasts
            .pending
            .push_back((def.title.to_string(), def.reward_commits));
        toasts.chime_requested = true;
    }
    true
}

/// Evaluates real-time gameplay, hardware, and foldable achievements during Update.
#[allow(clippy::too_many_arguments)]
pub fn track_live_achievements(
    time: Res<Time>,
    diagnostics: Res<DiagnosticsStore>,
    settings: Res<AppSettings>,
    layout: Res<DisplayLayoutInfo>,
    stats: Res<MatchStats>,
    endless: Res<EndlessRunState>,
    mut feedback: MessageReader<SimFeedback>,
    mut profile: ResMut<SaveProfile>,
    mut toasts: ResMut<AchievementToastQueue>,
) {
    let mut dirty = false;

    for ev in feedback.read() {
        match ev {
            SimFeedback::CveNeutralized { .. } => {
                dirty |= record_achievement_update(
                    profile.achievements.unlock(AchievementId::ZeroDayResponder),
                    &mut profile,
                    &mut toasts,
                );
                dirty |= record_achievement_update(
                    profile
                        .achievements
                        .increment(AchievementId::Root2ShellSurvivor, 1),
                    &mut profile,
                    &mut toasts,
                );
            }
            SimFeedback::RelayCaptured { .. } => {
                dirty |= record_achievement_update(
                    profile
                        .achievements
                        .increment(AchievementId::RelayHijacker, 1),
                    &mut profile,
                    &mut toasts,
                );
            }
            SimFeedback::PowerUpActivated { .. } => {
                dirty |= record_achievement_update(
                    profile
                        .achievements
                        .increment(AchievementId::PackageCollector, 1),
                    &mut profile,
                    &mut toasts,
                );
            }
            SimFeedback::TeamUpUnleashed {
                team_up: Some(kind),
                ..
            } => {
                dirty |= record_achievement_update(
                    profile.achievements.record_teamup(*kind),
                    &mut profile,
                    &mut toasts,
                );
            }
            _ => {}
        }
    }

    if stats.peak_friendly_swarm >= 100
        && !profile.achievements.is_unlocked(AchievementId::ForkBomb)
    {
        dirty |= record_achievement_update(
            profile.achievements.unlock(AchievementId::ForkBomb),
            &mut profile,
            &mut toasts,
        );
    }

    if endless.active
        && endless.loaded_modules.len() >= 3
        && !profile
            .achievements
            .is_unlocked(AchievementId::KernelModder)
    {
        dirty |= record_achievement_update(
            profile.achievements.unlock(AchievementId::KernelModder),
            &mut profile,
            &mut toasts,
        );
    }

    if layout.posture != FoldPosture::Flat
        && !profile
            .achievements
            .is_unlocked(AchievementId::FoldableFlex)
    {
        dirty |= record_achievement_update(
            profile.achievements.unlock(AchievementId::FoldableFlex),
            &mut profile,
            &mut toasts,
        );
    }

    if !profile
        .achievements
        .is_unlocked(AchievementId::HighRefreshEnthusiast)
    {
        let fps = diagnostics
            .get(&FrameTimeDiagnosticsPlugin::FPS)
            .and_then(|d| d.smoothed())
            .unwrap_or(0.0);
        if settings.frame_rate_mode != FrameRateMode::AutoVsync || fps >= 90.0 {
            dirty |= record_achievement_update(
                profile
                    .achievements
                    .unlock(AchievementId::HighRefreshEnthusiast),
                &mut profile,
                &mut toasts,
            );
        }
    }

    if dirty {
        save_profile(&profile);
    }

    // Advance active toast display timer.
    let dt = time.delta_secs();
    if let Some((_, _, ref mut remaining)) = toasts.active {
        *remaining -= dt;
        if *remaining <= 0.0 {
            toasts.active = None;
        }
    }
    if toasts.active.is_none()
        && let Some((title, reward)) = toasts.pending.pop_front()
    {
        toasts.active = Some((title, reward, 3.8));
    }
}

/// Evaluates campaign, endless, seasonal, security-audit, and hero achievements on stage victory.
pub fn evaluate_victory_achievements(
    stats: &MatchStats,
    loadout: &HeroLoadout,
    endless: &EndlessRunState,
    season: &ActiveSeason,
    profile: &mut SaveProfile,
    toasts: &mut AchievementToastQueue,
) {
    if stats.level_index >= 1 {
        record_achievement_update(
            profile.achievements.unlock(AchievementId::FirstBoot),
            profile,
            toasts,
        );
    }
    if !endless.active && stats.level_index >= 10 {
        record_achievement_update(
            profile.achievements.unlock(AchievementId::KernelMaintainer),
            profile,
            toasts,
        );
    }
    if endless.active {
        if endless.daily_mode {
            record_achievement_update(
                profile.achievements.unlock(AchievementId::DailyBuilder),
                profile,
                toasts,
            );
        }
        if stats.level_index >= 15 {
            record_achievement_update(
                profile.achievements.unlock(AchievementId::RollingRelease15),
                profile,
                toasts,
            );
        }
        if stats.level_index >= 25 {
            record_achievement_update(
                profile.achievements.unlock(AchievementId::RollingRelease25),
                profile,
                toasts,
            );
        }
    }
    if stats.boss_stage && stats.root2shell_hijacks == 0 {
        record_achievement_update(
            profile.achievements.unlock(AchievementId::CleanAudit),
            profile,
            toasts,
        );
    }
    if loadout.primary == HeroId::Ferris || loadout.partner == Some(HeroId::Ferris) {
        record_achievement_update(
            profile.achievements.unlock(AchievementId::MemorySafe),
            profile,
            toasts,
        );
    }

    let seasonal_ach = match season.season {
        SeasonId::Christmas => Some(AchievementId::SantasKernel),
        SeasonId::NewYear => Some(AchievementId::HappyNewEpoch),
        SeasonId::Easter => Some(AchievementId::EasterEggHunter),
        SeasonId::Halloween => Some(AchievementId::SpookyDaemon),
        SeasonId::KernelDay => Some(AchievementId::HappyBirthdayLinux),
        SeasonId::None => None,
    };
    if let Some(id) = seasonal_ach {
        record_achievement_update(profile.achievements.unlock(id), profile, toasts);
    }
}
