pub mod camera;
pub mod input;
pub mod interpolation;
pub mod render;
pub mod save;
pub mod settings;
pub mod ui;

use bevy::asset::AssetMetaCheck;
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use tuxfighter_sim::TuxFighterSimPlugin;
use tuxfighter_sim::components::{
    EnemyBase, Gate, LaneObstacle, MatchState, MatchStats, PlayerLauncher, PowerUpCrate, SimConfig,
    SwarmUnit,
};
use tuxfighter_sim::heroes::HeroLoadout;
use tuxfighter_sim::level::{LevelDef, spawn_level};
use tuxfighter_sim::powerups::ActivePowerUps;

use crate::settings::DisplayLayoutInfo;
use crate::ui::RetryRequested;

pub struct TuxFighterAppPlugin;

impl Plugin for TuxFighterAppPlugin {
    fn build(&self, app: &mut App) {
        let profile = save::load_profile();

        app.add_plugins((TuxFighterSimPlugin, FrameTimeDiagnosticsPlugin::default()))
            .insert_resource(profile.settings.clone())
            .insert_resource(HeroLoadout {
                primary: profile.primary_hero,
                partner: profile.partner_hero,
                unlocked_heroes: profile.unlocked_heroes.clone(),
            })
            .init_resource::<DisplayLayoutInfo>()
            .init_resource::<RetryRequested>()
            .add_systems(
                Startup,
                (
                    camera::spawn_battle_camera,
                    render::setup_render_assets_and_arena,
                    ui::spawn_hud,
                    start_stage_one,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    settings::sync_foldable_bridge,
                    settings::apply_present_mode,
                    camera::update_adaptive_camera,
                    input::gather_player_input,
                    render::attach_sim_visuals,
                    render::sync_gate_materials,
                    interpolation::interpolate_battle_transforms,
                    ui::update_hud_status,
                    ui::update_hud_controls,
                    handle_retry_button,
                ),
            );
    }
}

fn start_stage_one(
    mut commands: Commands,
    config: Res<SimConfig>,
    mut stats: ResMut<MatchStats>,
    mut powerups: ResMut<ActivePowerUps>,
) {
    let level = LevelDef::stage_one();
    spawn_level(&mut commands, &level, &config, &mut stats, &mut powerups);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn handle_retry_button(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut retry: ResMut<RetryRequested>,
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
            With<EnemyBase>,
            With<PlayerLauncher>,
        )>,
    >,
) {
    if *state.get() == MatchState::Playing {
        retry.0 = false;
        return;
    }
    if !(retry.0 || keys.just_pressed(KeyCode::KeyR)) {
        return;
    }
    retry.0 = false;

    for entity in &cleanup_q {
        commands.entity(entity).despawn();
    }
    let level = LevelDef::stage_one();
    spawn_level(&mut commands, &level, &config, &mut stats, &mut powerups);
    next_state.set(MatchState::Playing);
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
