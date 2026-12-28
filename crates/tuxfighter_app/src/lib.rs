pub mod achievements;
pub mod audio;
pub mod camera;
pub mod i18n;
pub mod input;
pub mod interpolation;
pub mod render;
pub mod save;
pub mod settings;
pub mod textures;
pub mod ui;
pub mod vfx;

use bevy::asset::AssetMetaCheck;
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use tuxfighter_sim::TuxFighterSimPlugin;
use tuxfighter_sim::components::{
    BossHazardZone, CaptureRelay, CronGear, CursedCrate, DefenderSentinel, DefenseGarrison,
    EnemyBase, Gate, ImpactJuice, LaneObstacle, MatchState, MatchStats, PlayerLauncher,
    PowerUpCrate, Projectile, RepositoryUpgrades, ShowcasePause, SimConfig, SpeedPad, SwarmUnit,
    TutorialState, WaveDirector, WeaponCrate,
};
use tuxfighter_sim::endless::{EndlessRunState, generate_endless_stage};
use tuxfighter_sim::heroes::HeroLoadout;
use tuxfighter_sim::level::{CampaignCatalog, spawn_level};
use tuxfighter_sim::powerups::ActivePowerUps;
use tuxfighter_sim::seasons::ActiveSeason;
use tuxfighter_sim::tutorial::spawn_tutorial_stage;

use crate::achievements::{AchievementToastQueue, evaluate_victory_achievements};
use crate::i18n::ActiveLanguage;
use crate::save::{SaveProfile, save_profile};
use crate::settings::{DisplayLayoutInfo, current_calendar_ymd};
use crate::ui::{
    DistroWheelModal, IntroModalOpen, RepoTab, RepositoryActiveTab, RepositoryMenuOpen,
    StageActionQueue,
};
use crate::vfx::CameraShake;

pub struct TuxFighterAppPlugin;

impl Plugin for TuxFighterAppPlugin {
    fn build(&self, app: &mut App) {
        let profile = save::load_profile();
        let (year, month, day) = current_calendar_ymd();
        let active_season =
            ActiveSeason::from_ymd(year, month, day, profile.settings.season_preference);
        let active_lang = ActiveLanguage::from_preference(profile.settings.language);

        app.add_plugins((TuxFighterSimPlugin, FrameTimeDiagnosticsPlugin::default()))
            .insert_resource(active_season)
            .insert_resource(active_lang)
            .insert_resource(profile.settings.clone())
            .insert_resource(profile.upgrades.clone())
            .insert_resource(HeroLoadout {
                primary: profile.primary_hero,
                partner: profile.partner_hero,
                unlocked_heroes: profile.unlocked_heroes.clone(),
            })
            .insert_resource(IntroModalOpen(false))
            .insert_resource(DistroWheelModal::default())
            .insert_resource(ui::ShowroomModal::default())
            .insert_resource(profile)
            .init_resource::<DisplayLayoutInfo>()
            .init_resource::<StageActionQueue>()
            .init_resource::<RepositoryMenuOpen>()
            .init_resource::<RepositoryActiveTab>()
            .init_resource::<AchievementToastQueue>()
            .init_resource::<CameraShake>()
            .init_resource::<ui::MenuScrollMomentum>()
            .init_resource::<ui::ScoreBoardView>()
            .init_resource::<ui::NameInputState>()
            .init_resource::<ui::LastRecordedRun>()
            .init_resource::<ui::NewGameConfirmState>()
            .init_resource::<render::CachedAnimGraphs>()
            .add_systems(
                Startup,
                (
                    camera::spawn_battle_camera,
                    render::setup_gltf_model_library,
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
                (record_loss_history, audio::play_match_end_audio),
            )
            .add_systems(
                Update,
                (
                    settings::sync_foldable_bridge,
                    settings::apply_present_mode,
                    camera::apply_graphics_quality,
                    camera::update_adaptive_camera,
                    input::gather_player_input,
                    input::handle_pinch_and_wheel_zoom,
                    render::attach_sim_visuals,
                    render::attach_projectile_visuals,
                    render::attach_pickup_visuals,
                    render::attach_and_sync_fun_visuals,
                    render::attach_and_sync_civilian_car_visuals,
                    render::attach_and_sync_fork_bomb_visuals,
                ),
            )
            .add_systems(
                Update,
                (
                    render::sync_tux_commander_and_hats,
                    render::sync_enemy_showroom_stage,
                    render::sync_biome_vista_scenery,
                    render::animate_scrolling_world,
                    render::sync_dynamic_materials,
                    render::sync_unit_hp_bars,
                    render::sync_relay_and_overclock_visuals,
                    render::sync_boss_hazard_visuals,
                    render::sync_squad_shield_dome,
                    render::sync_tux_scarf_material,
                    render::sync_arena_theme,
                ),
            )
            .add_systems(
                Update,
                (
                    render::attach_loaded_gltf_scenes,
                    render::tame_gltf_materials,
                    render::sync_character_animation_states,
                    render::drive_gltf_animations,
                    interpolation::interpolate_battle_transforms,
                    interpolation::interpolate_pickup_crates,
                    interpolation::animate_character_limbs,
                    vfx::spawn_feedback_vfx,
                    vfx::emit_projectile_trails,
                    vfx::tick_vfx_and_shake,
                    vfx::tick_floating_popups,
                    vfx::tick_impact_juice,
                ),
            )
            .add_systems(
                Update,
                (
                    audio::track_audio_focus,
                    audio::update_adaptive_music_and_wheel_audio,
                    audio::play_sim_feedback_audio,
                    achievements::track_live_achievements,
                    ui::apply_ui_font_to_all_text,
                    ui::sync_localized_labels,
                    ui::update_hud_status,
                    ui::update_defender_badge,
                    ui::update_weapon_and_title_ui,
                    ui::update_intro_and_distro_wheel,
                    ui::update_tutorial_banner,
                    ui::apply_safe_area_insets,
                    ui::apply_predictive_back_visuals,
                ),
            )
            .add_systems(
                Update,
                (
                    ui::update_showcase_popup,
                    ui::update_perk_draft_and_fun_ui,
                    ui::update_showroom_ui,
                    ui::update_rescue_button,
                    ui::update_fork_bomb_button,
                    ui::update_shield_button,
                    ui::update_ultimate_button,
                    ui::update_repository_drawer,
                    ui::handle_menu_scrolling,
                    ui::handle_player_name_input,
                    ui::sync_visual_scores_tab,
                    ui::sync_visual_upgrades_and_settings,
                    ui::sync_visual_heroes_and_cosmetics,
                    ui::sync_visual_achievements_hall,
                    ui::sync_world_map_stars,
                    ui::update_overlay_and_toasts,
                    ui::update_victory_debrief,
                    handle_back_navigation,
                    handle_stage_and_menu_actions,
                ),
            );
    }
}

/// Unified Back button navigation across Android hardware/gesture Back, `Escape`, `BrowserBack`,
/// and Gamepad East (`B`/`Circle`): closes topmost modals first, pauses active battle into the
/// Repository menu, resumes if paused, or returns from Victory/KernelPanic to the Title screen.
#[allow(clippy::too_many_arguments)]
fn handle_back_navigation(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    state: Res<State<MatchState>>,
    mut next_state: ResMut<NextState<MatchState>>,
    mut showroom: ResMut<ui::ShowroomModal>,
    mut wheel: ResMut<DistroWheelModal>,
    mut intro_open: ResMut<IntroModalOpen>,
    mut showcase: ResMut<ShowcasePause>,
    mut repo_open: ResMut<RepositoryMenuOpen>,
    mut active_tab: ResMut<RepositoryActiveTab>,
    mut name_input: ResMut<ui::NameInputState>,
    mut queue: ResMut<StageActionQueue>,
) {
    if name_input.editing {
        if keys.just_pressed(KeyCode::Escape) {
            name_input.editing = false;
        }
        let _ = settings::take_platform_back_pressed();
        settings::set_at_root_title(false);
        return;
    }

    let gamepad_back = gamepads
        .iter()
        .any(|gp| gp.just_pressed(GamepadButton::East));
    let back_pressed = settings::take_platform_back_pressed()
        || keys.just_pressed(KeyCode::Escape)
        || keys.just_pressed(KeyCode::BrowserBack)
        || gamepad_back;

    if back_pressed {
        if showroom.open {
            showroom.open = false;
            showroom.mode = ui::ShowroomMode::Bestiary;
            showroom.dragging = false;
        } else if wheel.open {
            wheel.open = false;
        } else if intro_open.0 {
            intro_open.0 = false;
        } else if showcase.active {
            showcase.dismiss();
        } else if repo_open.0 {
            repo_open.0 = false;
            active_tab.0 = RepoTab::Upgrades;
            if *state.get() == MatchState::Paused {
                next_state.set(MatchState::Playing);
            }
        } else {
            match *state.get() {
                MatchState::Playing => {
                    repo_open.0 = true;
                    next_state.set(MatchState::Paused);
                }
                MatchState::Paused => {
                    next_state.set(MatchState::Playing);
                }
                MatchState::Victory | MatchState::KernelPanic => {
                    queue.return_to_title = true;
                }
                MatchState::Title => {}
            }
        }
    }

    settings::set_at_root_title(
        *state.get() == MatchState::Title
            && !showroom.open
            && !wheel.open
            && !intro_open.0
            && !repo_open.0
            && !showcase.active,
    );
}

fn clamp_visible_squad_for_platform(garrison: &mut DefenseGarrison) {
    if cfg!(all(
        target_arch = "wasm32",
        feature = "webgl2",
        not(feature = "webgpu")
    )) {
        garrison.max_visible_squad = 12;
    }
}

#[allow(clippy::too_many_arguments)]
fn start_current_stage(
    mut commands: Commands,
    profile: Res<SaveProfile>,
    catalog: Res<CampaignCatalog>,
    config: Res<SimConfig>,
    upgrades: Res<RepositoryUpgrades>,
    mut garrison: ResMut<DefenseGarrison>,
    mut director: ResMut<WaveDirector>,
    mut endless: ResMut<EndlessRunState>,
    mut stats: ResMut<MatchStats>,
    mut powerups: ResMut<ActivePowerUps>,
) {
    let idx = profile
        .current_stage
        .min(catalog.levels.len().saturating_sub(1));
    endless.reset_campaign(idx + 1);
    let level = catalog.stage(idx);
    spawn_level(
        &mut commands,
        idx + 1,
        level,
        &config,
        &upgrades,
        &mut garrison,
        &mut director,
        &mut stats,
        &mut powerups,
    );
    clamp_visible_squad_for_platform(&mut garrison);
}

#[allow(clippy::too_many_arguments)]
fn award_victory_progression(
    stats: Res<MatchStats>,
    catalog: Res<CampaignCatalog>,
    loadout: Res<HeroLoadout>,
    season: Res<ActiveSeason>,
    tutorial: Res<TutorialState>,
    mut endless: ResMut<EndlessRunState>,
    mut profile: ResMut<SaveProfile>,
    mut last_run: ResMut<ui::LastRecordedRun>,
    mut toasts: ResMut<AchievementToastQueue>,
) {
    profile.total_commits = profile.total_commits.saturating_add(stats.commits_earned);

    if !tutorial.active {
        let (timestamp, unix_secs) = settings::current_timestamp_ymd_hm();
        let entry = save::RunHistoryEntry {
            player_name: profile.player_name.clone(),
            victory: true,
            stage_index: stats.level_index.max(1),
            stage_name: stats.stage_name.clone(),
            endless: endless.active,
            daily: endless.daily_mode,
            score: save::compute_run_score(&stats, true, endless.active),
            stars: stats.stars_earned.clamp(1, 3),
            enemies_defeated: stats.enemies_defeated,
            commits_earned: stats.commits_earned,
            duration_secs: stats.elapsed_secs.round().max(0.0) as u32,
            timestamp,
            unix_secs,
        };
        let idx = profile.record_run(entry);
        last_run.0 = Some(idx);
    }

    if endless.active {
        if stats.level_index > profile.highest_endless_stage {
            profile.highest_endless_stage = stats.level_index;
        }
        if endless.daily_mode {
            let today = season.date_string();
            if profile.daily_best_date != today {
                profile.daily_best_date = today;
                profile.daily_best_depth = endless.depth;
            } else if endless.depth > profile.daily_best_depth {
                profile.daily_best_depth = endless.depth;
            }
        }
        endless.roll_module_draft();
    } else {
        let stage_idx = profile.current_stage;
        profile.record_stage_stars(stage_idx, stats.stars_earned);
        let next = (profile.current_stage + 1).min(catalog.levels.len());
        if next > profile.highest_unlocked_stage {
            profile.highest_unlocked_stage = next;
        }
    }

    evaluate_victory_achievements(
        &stats,
        &loadout,
        &endless,
        &season,
        &mut profile,
        &mut toasts,
    );
    save_profile(&profile);
}

fn record_loss_history(
    stats: Res<MatchStats>,
    endless: Res<EndlessRunState>,
    tutorial: Res<TutorialState>,
    mut profile: ResMut<SaveProfile>,
    mut last_run: ResMut<ui::LastRecordedRun>,
) {
    if tutorial.active {
        return;
    }
    let (timestamp, unix_secs) = settings::current_timestamp_ymd_hm();
    let entry = save::RunHistoryEntry {
        player_name: profile.player_name.clone(),
        victory: false,
        stage_index: stats.level_index.max(1),
        stage_name: stats.stage_name.clone(),
        endless: endless.active,
        daily: endless.daily_mode,
        score: save::compute_run_score(&stats, false, endless.active),
        stars: 0,
        enemies_defeated: stats.enemies_defeated,
        commits_earned: stats.commits_earned,
        duration_secs: stats.elapsed_secs.round().max(0.0) as u32,
        timestamp,
        unix_secs,
    };
    let idx = profile.record_run(entry);
    last_run.0 = Some(idx);
    save_profile(&profile);
}

#[derive(bevy::ecs::system::SystemParam)]
struct StageSpawnRes<'w> {
    catalog: Res<'w, CampaignCatalog>,
    season: Res<'w, ActiveSeason>,
    upgrades: ResMut<'w, RepositoryUpgrades>,
    loadout: ResMut<'w, HeroLoadout>,
    config: Res<'w, SimConfig>,
    garrison: ResMut<'w, DefenseGarrison>,
    director: ResMut<'w, WaveDirector>,
    showcase: ResMut<'w, ShowcasePause>,
    tutorial: ResMut<'w, TutorialState>,
    juice: ResMut<'w, ImpactJuice>,
    perks: ResMut<'w, tuxfighter_sim::components::RunPerks>,
    perk_draft: ResMut<'w, tuxfighter_sim::components::WavePerkDraft>,
    endless: ResMut<'w, EndlessRunState>,
    stats: ResMut<'w, MatchStats>,
    powerups: ResMut<'w, ActivePowerUps>,
    last_run: ResMut<'w, ui::LastRecordedRun>,
    new_game_confirm: ResMut<'w, ui::NewGameConfirmState>,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn handle_stage_and_menu_actions(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut queue: ResMut<StageActionQueue>,
    mut repo_open: ResMut<RepositoryMenuOpen>,
    intro_open: Res<IntroModalOpen>,
    wheel: Res<DistroWheelModal>,
    name_input: Res<ui::NameInputState>,
    mut active_tab: ResMut<RepositoryActiveTab>,
    mut profile: ResMut<SaveProfile>,
    state: Res<State<MatchState>>,
    mut next_state: ResMut<NextState<MatchState>>,
    mut spawn_res: StageSpawnRes,
    cleanup_q: Query<
        Entity,
        Or<(
            Or<(
                With<SwarmUnit>,
                With<DefenderSentinel>,
                With<Projectile>,
                With<Gate>,
                With<LaneObstacle>,
                With<PowerUpCrate>,
                With<WeaponCrate>,
                With<CursedCrate>,
                With<CronGear>,
            )>,
            Or<(
                With<SpeedPad>,
                With<CaptureRelay>,
                With<EnemyBase>,
                With<BossHazardZone>,
                With<PlayerLauncher>,
                With<tuxfighter_sim::components::ExplosiveBarrel>,
                With<tuxfighter_sim::components::GoldenLootBug>,
                With<tuxfighter_sim::components::RollingBomb>,
                With<tuxfighter_sim::components::ThrownForkBomb>,
                With<render::ForkBombTargetRing>,
                With<tuxfighter_sim::components::EnemyProjectile>,
                With<tuxfighter_sim::components::CivilianCar>,
            )>,
        )>,
    >,
) {
    let catalog = &spawn_res.catalog;
    let season = &spawn_res.season;
    let upgrades = &mut spawn_res.upgrades;
    let loadout = &mut spawn_res.loadout;
    let config = &spawn_res.config;
    let garrison = &mut spawn_res.garrison;
    let director = &mut spawn_res.director;
    let showcase = &mut spawn_res.showcase;
    let tutorial = &mut spawn_res.tutorial;
    let juice = &mut spawn_res.juice;
    let perks = &mut spawn_res.perks;
    let perk_draft = &mut spawn_res.perk_draft;
    let endless = &mut spawn_res.endless;
    let stats = &mut spawn_res.stats;
    let powerups = &mut spawn_res.powerups;
    let last_run = &mut spawn_res.last_run;
    let new_game_confirm = &mut spawn_res.new_game_confirm;

    if queue.return_to_title
        || queue.restart_current
        || queue.load_stage.is_some()
        || queue.start_endless
        || queue.start_daily
        || queue.start_tutorial
        || queue.start_new_game
    {
        perks.reset();
        perk_draft.close();
        last_run.0 = None;
    }

    // Fresh New Game reset (preserves settings, player name, achievements, daily records, and run history).
    if queue.start_new_game {
        queue.start_new_game = false;
        new_game_confirm.0 = false;
        last_run.0 = None;
        profile.reset_campaign_for_new_game();
        **upgrades = profile.upgrades.clone();
        **loadout = HeroLoadout {
            primary: profile.primary_hero,
            partner: profile.partner_hero,
            unlocked_heroes: profile.unlocked_heroes.clone(),
        };
        save_profile(&profile);
        repo_open.0 = false;
        active_tab.0 = RepoTab::Upgrades;
        showcase.dismiss();
        tutorial.stop();
        juice.reset();
        for entity in &cleanup_q {
            commands.entity(entity).despawn();
        }
        endless.reset_campaign(1);
        let level = catalog.stage(0);
        spawn_level(
            &mut commands,
            1,
            level,
            config,
            upgrades,
            garrison,
            director,
            stats,
            powerups,
        );
        clamp_visible_squad_for_platform(garrison);
        next_state.set(MatchState::Playing);
        return;
    }

    // Tutorial completion or SKIP -> mark intro_seen and launch Stage 1 cleanly!
    if tutorial.active && (tutorial.completed || queue.skip_tutorial) {
        queue.skip_tutorial = false;
        tutorial.stop();
        juice.reset();
        showcase.dismiss();
        if !profile.intro_seen {
            profile.intro_seen = true;
            save_profile(&profile);
        }
        queue.load_stage = Some(profile.current_stage);
    }
    queue.skip_tutorial = false;

    // Return cleanly to the Start Menu (Title screen) from any running or ended match!
    if queue.return_to_title {
        queue.return_to_title = false;
        repo_open.0 = false;
        active_tab.0 = RepoTab::Upgrades;
        showcase.dismiss();
        tutorial.stop();
        juice.reset();
        for entity in &cleanup_q {
            commands.entity(entity).despawn();
        }
        let clamped = profile
            .current_stage
            .min(catalog.levels.len().saturating_sub(1));
        endless.reset_campaign(clamped + 1);
        let level = catalog.stage(clamped);
        spawn_level(
            &mut commands,
            clamped + 1,
            level,
            config,
            upgrades,
            garrison,
            director,
            stats,
            powerups,
        );
        clamp_visible_squad_for_platform(garrison);
        next_state.set(MatchState::Title);
        return;
    }

    // Explicit WARM-UP button on Title launches the 45s interactive playable Stage 0 tutorial!
    if queue.start_tutorial {
        queue.start_tutorial = false;
        repo_open.0 = false;
        showcase.dismiss();
        juice.reset();
        for entity in &cleanup_q {
            commands.entity(entity).despawn();
        }
        spawn_tutorial_stage(
            &mut commands,
            config,
            upgrades,
            garrison,
            director,
            stats,
            powerups,
            tutorial,
        );
        clamp_visible_squad_for_platform(garrison);
        next_state.set(MatchState::Playing);
        return;
    }

    // Start playing from the Title screen when tapping PLAY or pressing Enter/Space!
    // On a player's very first run (!profile.intro_seen), launches the 45s interactive Warm-Up
    // automatically so anyone can learn by playing in seconds (with a 1-tap SKIP button)!
    let start_hotkey = !name_input.editing
        && (keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space));
    if *state.get() == MatchState::Title
        && !repo_open.0
        && !intro_open.0
        && !wheel.open
        && (queue.start_match || start_hotkey)
    {
        queue.start_match = false;
        last_run.0 = None;
        juice.reset();
        for entity in &cleanup_q {
            commands.entity(entity).despawn();
        }
        if !profile.intro_seen {
            spawn_tutorial_stage(
                &mut commands,
                config,
                upgrades,
                garrison,
                director,
                stats,
                powerups,
                tutorial,
            );
            clamp_visible_squad_for_platform(garrison);
            next_state.set(MatchState::Playing);
            return;
        }
        let clamped = profile
            .current_stage
            .min(catalog.levels.len().saturating_sub(1));
        endless.reset_campaign(clamped + 1);
        let level = catalog.stage(clamped);
        spawn_level(
            &mut commands,
            clamped + 1,
            level,
            config,
            upgrades,
            garrison,
            director,
            stats,
            powerups,
        );
        clamp_visible_squad_for_platform(garrison);
        next_state.set(MatchState::Playing);
        return;
    }
    queue.start_match = false;

    let toggle_repo_key = !name_input.editing && keys.just_pressed(KeyCode::Tab);
    if toggle_repo_key || queue.toggle_repository {
        queue.toggle_repository = false;
        repo_open.0 = !repo_open.0;
        if !repo_open.0 {
            active_tab.0 = RepoTab::Upgrades;
        }
        if repo_open.0 && *state.get() == MatchState::Playing {
            next_state.set(MatchState::Paused);
        } else if !repo_open.0 && *state.get() == MatchState::Paused {
            next_state.set(MatchState::Playing);
        }
    }

    // Check Endless / Daily / Module Draft transitions first.
    let mut spawn_endless_now = false;
    if queue.start_endless {
        queue.start_endless = false;
        let run_seed = season
            .date_key()
            .wrapping_mul(0x9E37_79B9)
            .wrapping_add(profile.total_commits as u64 + stats.enemies_defeated as u64 + 17);
        endless.start_run(run_seed, false);
        spawn_endless_now = true;
    } else if queue.start_daily {
        queue.start_daily = false;
        endless.start_run(season.date_key(), true);
        spawn_endless_now = true;
    } else if let Some(choice_idx) = queue.pick_draft_module.take()
        && endless.active
    {
        let _ = endless.accept_draft_choice(choice_idx);
        endless.depth = endless.depth.saturating_add(1);
        endless.refresh_stage_shields();
        spawn_endless_now = true;
    }

    let restart_hotkey = !name_input.editing
        && keys.just_pressed(KeyCode::KeyR)
        && !matches!(*state.get(), MatchState::Playing | MatchState::Title);
    if queue.restart_current || restart_hotkey {
        queue.restart_current = false;
        if endless.active {
            let daily = endless.daily_mode;
            let new_seed = if daily {
                season.date_key()
            } else {
                endless.seed.wrapping_add(1)
            };
            endless.start_run(new_seed, daily);
            spawn_endless_now = true;
        } else {
            queue.load_stage = Some(profile.current_stage);
        }
    }

    if spawn_endless_now {
        repo_open.0 = false;
        active_tab.0 = RepoTab::Upgrades;
        for entity in &cleanup_q {
            commands.entity(entity).despawn();
        }
        let stage_1based = 15 + endless.depth as usize;
        let generated = generate_endless_stage(
            stage_1based,
            endless.seed,
            endless.daily_mode,
            season.season,
        );
        endless.biome = generated.biome;
        endless.mutators = generated.mutators;
        endless.refresh_stage_shields();
        spawn_level(
            &mut commands,
            stage_1based,
            &generated.level,
            config,
            upgrades,
            garrison,
            director,
            stats,
            powerups,
        );
        clamp_visible_squad_for_platform(garrison);
        next_state.set(MatchState::Playing);
        return;
    }

    if let Some(stage_idx) = queue.load_stage.take() {
        let clamped = stage_idx.min(catalog.levels.len().saturating_sub(1));
        profile.current_stage = clamped;
        save_profile(&profile);
        repo_open.0 = false;
        active_tab.0 = RepoTab::Upgrades;
        endless.reset_campaign(clamped + 1);

        for entity in &cleanup_q {
            commands.entity(entity).despawn();
        }
        let level = catalog.stage(clamped);
        spawn_level(
            &mut commands,
            clamped + 1,
            level,
            config,
            upgrades,
            garrison,
            director,
            stats,
            powerups,
        );
        clamp_visible_squad_for_platform(garrison);
        next_state.set(MatchState::Playing);
    }
}

/// Shared entrypoint invoked by Desktop (Linux/Windows), Web (WASM WebGPU/WebGL2), and Android.
pub fn build_app() -> App {
    let mut app = App::new();
    let settings = save::load_profile().settings;

    app.set_error_handler(bevy::ecs::error::warn)
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "TuxFighter".to_string(),
                        present_mode: settings.frame_rate_mode.to_present_mode(),
                        #[cfg(target_arch = "wasm32")]
                        canvas: Some("#tuxfighter-canvas".to_string()),
                        #[cfg(target_os = "ios")]
                        mode: bevy::window::WindowMode::BorderlessFullscreen(
                            bevy::window::MonitorSelection::Primary,
                        ),
                        #[cfg(target_os = "ios")]
                        prefers_status_bar_hidden: true,
                        #[cfg(target_os = "ios")]
                        preferred_screen_edges_deferring_system_gestures:
                            bevy::window::ScreenEdge::All,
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
