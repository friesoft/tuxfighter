pub mod audio;
pub mod camera;
pub mod input;
pub mod interpolation;
pub mod render;
pub mod save;
pub mod settings;
pub mod ui;
pub mod vfx;

use bevy::asset::AssetMetaCheck;
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use tuxfighter_sim::TuxFighterSimPlugin;
use tuxfighter_sim::components::{
    CaptureRelay, CronGear, EnemyBase, Gate, LaneObstacle, MatchState, MatchStats, PlayerLauncher,
    PowerUpCrate, SimConfig, SpeedPad, SwarmUnit,
};
use tuxfighter_sim::heroes::HeroLoadout;
use tuxfighter_sim::level::{CampaignCatalog, spawn_level};
use tuxfighter_sim::powerups::ActivePowerUps;

use crate::save::{SaveProfile, save_profile};
use crate::settings::DisplayLayoutInfo;
use crate::ui::{RepositoryMenuOpen, StageActionQueue};
use crate::vfx::CameraShake;

pub struct TuxFighterAppPlugin;

impl Plugin for TuxFighterAppPlugin {
    fn build(&self, app: &mut App) {
        let profile = save::load_profile();

        app.add_plugins((TuxFighterSimPlugin, FrameTimeDiagnosticsPlugin::default()))
            .insert_resource(profile.settings.clone())
            .insert_resource(profile.upgrades.clone())
            .insert_resource(HeroLoadout {
                primary: profile.primary_hero,
                partner: profile.partner_hero,
                unlocked_heroes: profile.unlocked_heroes.clone(),
            })
            .insert_resource(profile)
            .init_resource::<DisplayLayoutInfo>()
            .init_resource::<StageActionQueue>()
            .init_resource::<RepositoryMenuOpen>()
            .init_resource::<CameraShake>()
            .add_systems(
                Startup,
                (
                    camera::spawn_battle_camera,
                    render::setup_render_assets_and_arena,
                    vfx::setup_vfx_assets,
                    audio::setup_procedural_audio,
                    ui::spawn_hud,
                    start_current_stage,
                )
                    .chain(),
            )
            .add_systems(
                OnEnter(MatchState::Victory),
                (award_victory_progression, audio::play_match_end_audio),
            )
            .add_systems(
                OnEnter(MatchState::KernelPanic),
                audio::play_match_end_audio,
            )
            .add_systems(
                Update,
                (
                    settings::sync_foldable_bridge,
                    settings::apply_present_mode,
                    camera::apply_graphics_quality,
                    camera::update_adaptive_camera,
                    input::gather_player_input,
                    render::attach_sim_visuals,
                    render::sync_dynamic_materials,
                    interpolation::interpolate_battle_transforms,
                    vfx::spawn_feedback_vfx,
                    vfx::tick_vfx_and_shake,
                    audio::track_audio_focus,
                    audio::play_sim_feedback_audio,
                    ui::update_hud_status,
                    ui::update_hud_controls,
                    handle_stage_and_menu_actions,
                ),
            );
    }
}

fn start_current_stage(
    mut commands: Commands,
    profile: Res<SaveProfile>,
    catalog: Res<CampaignCatalog>,
    config: Res<SimConfig>,
    mut stats: ResMut<MatchStats>,
    mut powerups: ResMut<ActivePowerUps>,
) {
    let idx = profile
        .current_stage
        .min(catalog.levels.len().saturating_sub(1));
    let level = catalog.stage(idx);
    spawn_level(
        &mut commands,
        idx + 1,
        level,
        &config,
        &mut stats,
        &mut powerups,
    );
}

fn award_victory_progression(
    stats: Res<MatchStats>,
    catalog: Res<CampaignCatalog>,
    mut profile: ResMut<SaveProfile>,
) {
    profile.total_commits = profile.total_commits.saturating_add(stats.commits_earned);
    let next = (profile.current_stage + 1).min(catalog.levels.len().saturating_sub(1));
    if next > profile.highest_unlocked_stage {
        profile.highest_unlocked_stage = next;
    }
    save_profile(&profile);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn handle_stage_and_menu_actions(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut queue: ResMut<StageActionQueue>,
    mut repo_open: ResMut<RepositoryMenuOpen>,
    mut profile: ResMut<SaveProfile>,
    catalog: Res<CampaignCatalog>,
    state: Res<State<MatchState>>,
    mut next_state: ResMut<NextState<MatchState>>,
    config: Res<SimConfig>,
    mut stats: ResMut<MatchStats>,
    mut powerups: ResMut<ActivePowerUps>,
    cleanup_q: Query<
        Entity,
        Or<(
            With<SwarmUnit>,
            With<Gate>,
            With<LaneObstacle>,
            With<PowerUpCrate>,
            With<CronGear>,
            With<SpeedPad>,
            With<CaptureRelay>,
            With<EnemyBase>,
            With<PlayerLauncher>,
        )>,
    >,
) {
    if keys.just_pressed(KeyCode::Tab) || queue.toggle_repository {
        queue.toggle_repository = false;
        repo_open.0 = !repo_open.0;
        if repo_open.0 && *state.get() == MatchState::Playing {
            next_state.set(MatchState::Paused);
        } else if !repo_open.0 && *state.get() == MatchState::Paused {
            next_state.set(MatchState::Playing);
        }
    }

    let mut target_stage = queue.load_stage.take();
    if queue.restart_current
        || (keys.just_pressed(KeyCode::KeyR) && *state.get() != MatchState::Playing)
    {
        queue.restart_current = false;
        target_stage = Some(profile.current_stage);
    }

    if let Some(stage_idx) = target_stage {
        let clamped = stage_idx.min(catalog.levels.len().saturating_sub(1));
        profile.current_stage = clamped;
        save_profile(&profile);
        repo_open.0 = false;

        for entity in &cleanup_q {
            commands.entity(entity).despawn();
        }
        let level = catalog.stage(clamped);
        spawn_level(
            &mut commands,
            clamped + 1,
            level,
            &config,
            &mut stats,
            &mut powerups,
        );
        next_state.set(MatchState::Playing);
    }
}

/// Shared entrypoint invoked by Desktop (Linux/Windows), Web (WASM + WebGPU), and Android.
pub fn build_app() -> App {
    let mut app = App::new();
    let settings = save::load_profile().settings;

    app.add_plugins(
        DefaultPlugins
            .set(AssetPlugin {
                meta_check: AssetMetaCheck::Never,
                ..default()
            })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "TuxFighter — Open-Source Swarm Siege".to_string(),
                    present_mode: settings.frame_rate_mode.to_present_mode(),
                    fit_canvas_to_parent: true,
                    prevent_default_event_handling: true,
                    ..default()
                }),
                ..default()
            }),
    )
    .add_plugins(TuxFighterAppPlugin);

    app
}

pub fn run_app() {
    build_app().run();
}
