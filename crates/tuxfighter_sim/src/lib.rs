pub mod achievements;
pub mod combat;
pub mod components;
pub mod crowd;
pub mod cve;
pub mod endless;
pub mod gates;
pub mod heroes;
pub mod level;
pub mod powerups;
pub mod seasons;
pub mod spatial_hash;
pub mod tutorial;
pub mod waves;

use bevy::prelude::*;

use crate::components::{
    DefenseGarrison, ImpactJuice, MatchState, MatchStats, PlayerInputState, RepositoryUpgrades,
    RunPerks, ShowcasePause, SimConfig, SimFeedback, TutorialState, WaveDirector, WavePerkDraft,
};
use crate::endless::EndlessRunState;
use crate::gates::SimRng;
use crate::heroes::HeroLoadout;
use crate::level::CampaignCatalog;
use crate::powerups::ActivePowerUps;
use crate::seasons::ActiveSeason;
use crate::spatial_hash::SpatialHashGrid;

fn showcase_and_draft_not_active(
    showcase: Res<ShowcasePause>,
    perk_draft: Res<WavePerkDraft>,
) -> bool {
    !showcase.active && !perk_draft.active
}

/// Headless simulation plugin. Can be tested with `MinimalPlugins` without any window or GPU.
pub struct TuxFighterSimPlugin;

impl Plugin for TuxFighterSimPlugin {
    fn build(&self, app: &mut App) {
        let config = SimConfig::default();
        let fixed_hz = config.fixed_hz;

        app.init_state::<MatchState>()
            .insert_resource(config)
            .insert_resource(Time::<Fixed>::from_hz(fixed_hz))
            .init_resource::<CampaignCatalog>()
            .init_resource::<ActiveSeason>()
            .init_resource::<EndlessRunState>()
            .init_resource::<PlayerInputState>()
            .init_resource::<HeroLoadout>()
            .init_resource::<RepositoryUpgrades>()
            .init_resource::<ActivePowerUps>()
            .init_resource::<DefenseGarrison>()
            .init_resource::<WaveDirector>()
            .init_resource::<ShowcasePause>()
            .init_resource::<RunPerks>()
            .init_resource::<WavePerkDraft>()
            .init_resource::<TutorialState>()
            .init_resource::<ImpactJuice>()
            .init_resource::<SpatialHashGrid>()
            .init_resource::<SimRng>()
            .init_resource::<MatchStats>()
            .add_message::<SimFeedback>()
            .add_systems(
                FixedUpdate,
                (
                    powerups::tick_powerups,
                    crowd::update_launcher,
                    heroes::handle_ultimate_trigger,
                    tutorial::run_tutorial_director,
                    gates::update_gates,
                    crowd::update_obstacles,
                    crowd::update_arena_hazards_and_drones,
                    waves::spawn_enemy_waves,
                    waves::tick_boss_hazard_zones,
                    crowd::step_crowd_physics,
                    gates::process_gate_crossings,
                    powerups::resolve_powerup_crates,
                    powerups::resolve_weapon_and_cursed_crates,
                    cve::run_cve_behaviors,
                    combat::resolve_barrels_bugs_and_bombs,
                    combat::resolve_combat_and_victory,
                )
                    .chain()
                    .run_if(in_state(MatchState::Playing))
                    .run_if(showcase_and_draft_not_active),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{
        BossModifier, CaptureRelay, CronGear, CursedCrate, EnemyBase, Gate, GateKind, HeroId,
        LauncherKind, PlayerLauncher, PowerDownKind, PowerUpCrate, PowerUpKind, Projectile,
        SimPosition, SimVelocity, SpeedPad, SwarmUnit, Team, UnitKind, WeaponCrate, WeaponKind,
    };
    use crate::heroes::TeamUpKind;
    use crate::level::{LevelDef, spawn_level};

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            TuxFighterSimPlugin,
        ));
        app.world_mut()
            .resource_mut::<NextState<MatchState>>()
            .set(MatchState::Playing);
        app.update();
        app
    }

    fn step_fixed(app: &mut App) {
        app.world_mut()
            .resource_mut::<Time<Fixed>>()
            .advance_by(std::time::Duration::from_secs_f64(1.0 / 60.0));
        app.world_mut().run_schedule(FixedUpdate);
    }

    #[test]
    fn all_ten_campaign_levels_and_ron_registries_parse_cleanly() {
        let catalog = CampaignCatalog::load_embedded().expect("embedded RON assets should parse");
        assert_eq!(catalog.levels.len(), 10);
        assert_eq!(catalog.heroes.len(), 6);
        assert_eq!(catalog.teamups.len(), 5);
        assert!(catalog.cves.len() >= 7);
        assert_eq!(catalog.stage(7).boss_modifier, BossModifier::HeartbleedLeak);
        assert_eq!(
            catalog.stage(8).boss_modifier,
            BossModifier::Log4ShellShockwave
        );
        assert_eq!(
            catalog.stage(9).boss_modifier,
            BossModifier::MultiCveCitadel
        );
    }

    #[test]
    fn gate_multiplication_is_idempotent_and_merges_past_cap() {
        let mut app = test_app();
        app.world_mut()
            .resource_mut::<SimConfig>()
            .max_units_per_team = 2;

        app.world_mut().spawn((
            Gate {
                id: 0,
                kind: GateKind::Multiply(3),
                half_width: 3.0,
                depth: 1.0,
                origin_x: 0.0,
                sway_amplitude: 0.0,
                sway_speed: 0.0,
                phase: 0.0,
                scroll_speed: 0.0,
                hit_accumulator: 0.0,
                row_group: 0,
                repainted_timer: 0.0,
                pulse_timer: 0.0,
                trigger_count: 0,
            },
            SimPosition::new(Vec2::new(0.0, 0.0)),
        ));
        app.world_mut().spawn((
            SwarmUnit::spawn_stats(Team::Friendly, UnitKind::MiniTux, false, 0.0),
            SimPosition::new(Vec2::new(0.0, 0.0)),
            SimVelocity(Vec2::new(0.0, -5.0)),
        ));

        step_fixed(&mut app);
        step_fixed(&mut app);

        let mut q = app.world_mut().query::<&SwarmUnit>();
        let units: Vec<&SwarmUnit> = q
            .iter(app.world())
            .filter(|u| u.team == Team::Friendly)
            .collect();

        assert_eq!(units.len(), 2);
        let total_strength: u16 = units.iter().map(|u| u.strength).sum();
        assert_eq!(total_strength, 3);
    }

    #[test]
    fn root2shell_hijacks_unhardened_but_respects_livepatch_shield() {
        let mut app = test_app();

        let mut elite = SwarmUnit::spawn_stats(Team::Enemy, UnitKind::Root2ShellElite, false, 0.0);
        elite.special_cooldown = 0.0;
        app.world_mut().spawn((
            elite,
            SimPosition::new(Vec2::new(0.0, 0.0)),
            SimVelocity(Vec2::ZERO),
        ));

        let unhardened = app
            .world_mut()
            .spawn((
                SwarmUnit::spawn_stats(Team::Friendly, UnitKind::MiniTux, false, 0.0),
                SimPosition::new(Vec2::new(1.0, 0.0)),
                SimVelocity(Vec2::ZERO),
            ))
            .id();
        let hardened = app
            .world_mut()
            .spawn((
                SwarmUnit::spawn_stats(Team::Friendly, UnitKind::MiniTux, true, 0.0),
                SimPosition::new(Vec2::new(-1.0, 0.0)),
                SimVelocity(Vec2::ZERO),
            ))
            .id();

        step_fixed(&mut app);

        assert_eq!(
            app.world().get::<SwarmUnit>(unhardened).unwrap().team,
            Team::Enemy
        );
        assert_eq!(
            app.world().get::<SwarmUnit>(hardened).unwrap().team,
            Team::Friendly
        );
    }

    #[test]
    fn dirty_wrap_escalates_on_gate_crossing() {
        let mut app = test_app();
        app.world_mut().spawn((
            Gate {
                id: 1,
                kind: GateKind::Multiply(2),
                half_width: 3.0,
                depth: 1.0,
                origin_x: 0.0,
                sway_amplitude: 0.0,
                sway_speed: 0.0,
                phase: 0.0,
                scroll_speed: 0.0,
                hit_accumulator: 0.0,
                row_group: 0,
                repainted_timer: 0.0,
                pulse_timer: 0.0,
                trigger_count: 0,
            },
            SimPosition::new(Vec2::new(0.0, 0.0)),
        ));
        let dw = app
            .world_mut()
            .spawn((
                SwarmUnit::spawn_stats(Team::Enemy, UnitKind::DirtyWrapUnpriv, false, 0.0),
                SimPosition::new(Vec2::new(0.0, 0.0)),
                SimVelocity(Vec2::ZERO),
            ))
            .id();

        step_fixed(&mut app);

        assert_eq!(
            app.world().get::<SwarmUnit>(dw).unwrap().kind,
            UnitKind::DirtyWrapRoot
        );
    }

    #[test]
    fn teamup_open_canvas_repaints_red_gates_and_rust_in_kernel_hardens() {
        assert_eq!(
            TeamUpKind::for_pair(HeroId::CuteTux, Some(HeroId::Ferris)),
            Some(TeamUpKind::RustInTheKernel)
        );
        assert_eq!(
            TeamUpKind::for_pair(HeroId::CuteTux, Some(HeroId::Wilber)),
            Some(TeamUpKind::OpenCanvas)
        );

        let mut app = test_app();
        app.world_mut().insert_resource(HeroLoadout {
            primary: HeroId::CuteTux,
            partner: Some(HeroId::Wilber),
            unlocked_heroes: vec![HeroId::CuteTux, HeroId::Wilber],
        });
        let mut launcher = PlayerLauncher::default();
        launcher.ultimate_charge = launcher.ultimate_max;
        app.world_mut().spawn(launcher);
        let red_gate = app
            .world_mut()
            .spawn((
                Gate {
                    id: 2,
                    kind: GateKind::Subtract(5),
                    half_width: 2.0,
                    depth: 0.6,
                    origin_x: 0.0,
                    sway_amplitude: 0.0,
                    sway_speed: 0.0,
                    phase: 0.0,
                    scroll_speed: 0.0,
                    hit_accumulator: 0.0,
                    row_group: 0,
                    repainted_timer: 0.0,
                    pulse_timer: 0.0,
                    trigger_count: 0,
                },
                SimPosition::new(Vec2::new(0.0, 0.0)),
            ))
            .id();

        app.world_mut()
            .resource_mut::<PlayerInputState>()
            .trigger_ultimate = true;
        step_fixed(&mut app);

        assert!(app.world().get::<Gate>(red_gate).unwrap().repainted_timer > 4.0);
    }

    #[test]
    fn powerup_crate_activates_twin_stream_and_level_roundtrips_ron() {
        let level = LevelDef::stage_one();
        let ron_str = ron::to_string(&level).expect("serialize level");
        let parsed = LevelDef::parse_ron(&ron_str).expect("parse level");
        assert_eq!(parsed.name, level.name);
        assert_eq!(parsed.gates.len(), level.gates.len());

        let mut app = test_app();
        let crate_ent = app
            .world_mut()
            .spawn((
                PowerUpCrate {
                    kind: PowerUpKind::TeeTwinStream,
                    hp: 55.0,
                    max_hp: 55.0,
                    radius: 1.0,
                },
                SimPosition::new(Vec2::new(0.0, 0.0)),
            ))
            .id();
        app.world_mut().spawn((
            SwarmUnit::spawn_stats(Team::Friendly, UnitKind::MiniTux, false, 0.0),
            SimPosition::new(Vec2::new(0.0, 0.0)),
            SimVelocity(Vec2::ZERO),
        ));

        step_fixed(&mut app);
        assert!(app.world().resource::<ActivePowerUps>().is_twin_stream());
        assert!(
            app.world().get_entity(crate_ent).is_err(),
            "Power-up crate must vanish immediately when collected"
        );
    }

    #[test]
    fn capture_relay_flips_friendly_and_spawns_reinforcements() {
        let mut app = test_app();
        let relay = app
            .world_mut()
            .spawn((
                CaptureRelay {
                    owner: Team::Enemy,
                    hp: 1.0,
                    max_hp: 100.0,
                    radius: 1.2,
                    spawn_timer: 1.0,
                },
                SimPosition::new(Vec2::new(0.0, 0.0)),
            ))
            .id();
        app.world_mut().spawn((
            SwarmUnit::spawn_stats(
                Team::Friendly,
                UnitKind::Champion(HeroId::CuteTux),
                true,
                0.0,
            ),
            SimPosition::new(Vec2::new(0.0, 0.0)),
            SimVelocity(Vec2::ZERO),
        ));

        step_fixed(&mut app);
        assert_eq!(
            app.world().get::<CaptureRelay>(relay).unwrap().owner,
            Team::Friendly
        );
        assert_eq!(app.world().resource::<MatchStats>().relays_captured, 1);
    }

    #[test]
    fn speed_pad_boosts_unit_and_cron_gear_deflects() {
        let mut app = test_app();
        app.world_mut().spawn((
            SpeedPad {
                half_extents: Vec2::new(2.0, 2.0),
                boost_mult: 1.5,
            },
            SimPosition::new(Vec2::new(0.0, 0.0)),
        ));
        app.world_mut().spawn((
            CronGear {
                radius: 1.5,
                spin_speed: 3.0,
                angle: 0.0,
            },
            SimPosition::new(Vec2::new(4.0, 0.0)),
        ));
        let u_pad = app
            .world_mut()
            .spawn((
                SwarmUnit::spawn_stats(Team::Friendly, UnitKind::MiniTux, false, 0.0),
                SimPosition::new(Vec2::new(0.0, 0.0)),
                SimVelocity(Vec2::ZERO),
            ))
            .id();
        let u_gear = app
            .world_mut()
            .spawn((
                SwarmUnit::spawn_stats(Team::Friendly, UnitKind::MiniTux, false, 0.0),
                SimPosition::new(Vec2::new(4.2, 0.0)),
                SimVelocity(Vec2::ZERO),
            ))
            .id();

        step_fixed(&mut app);
        assert!(
            app.world()
                .get::<SwarmUnit>(u_pad)
                .unwrap()
                .speed_boost_timer
                > 1.0
        );
        let gear_pos = app.world().get::<SimPosition>(u_gear).unwrap().current;
        assert!(gear_pos.distance(Vec2::new(4.0, 0.0)) >= 1.8);
    }

    #[test]
    fn nix_launcher_fires_three_unit_volley_and_boss_modifiers_trigger() {
        let mut app = test_app();
        app.world_mut()
            .resource_mut::<RepositoryUpgrades>()
            .selected_launcher = LauncherKind::NixLauncher;
        app.world_mut().spawn(PlayerLauncher::default());
        app.world_mut().resource_mut::<PlayerInputState>().firing = true;
        app.world_mut().spawn((
            EnemyBase {
                name: "Test Citadel".to_string(),
                hp: 5000.0,
                max_hp: 5000.0,
                radius: 2.2,
                spawn_timer: 99.0,
                spawn_interval: 99.0,
                wave_size: 1,
                cve_timer: 99.0,
                cve_interval: 99.0,
                regresshion_timer: 99.0,
                regresshion_interval: 99.0,
                boss_modifier: BossModifier::HeartbleedLeak,
                boss_timer: 0.0,
            },
            SimPosition::new(Vec2::new(0.0, -16.0)),
        ));

        step_fixed(&mut app);
        assert_eq!(app.world().resource::<MatchStats>().friendly_spawned, 3);

        let mut q = app.world_mut().query::<&SwarmUnit>();
        let leaked_enemies = q
            .iter(app.world())
            .filter(|u| u.team == Team::Enemy)
            .count();
        assert_eq!(leaked_enemies, 4);
    }

    #[test]
    fn default_state_is_title_screen_and_does_not_auto_play() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            TuxFighterSimPlugin,
        ));
        app.update();
        assert_eq!(
            *app.world().resource::<State<MatchState>>().get(),
            MatchState::Title,
            "Game must open on Title screen instead of starting immediately"
        );
    }

    #[test]
    fn stage_spawns_multi_wave_director_and_defeating_mobile_boss_triggers_victory() {
        let mut app = test_app();
        let level = LevelDef::stage_one();
        let config = app.world().resource::<SimConfig>().clone();
        let upgrades = RepositoryUpgrades::default();
        let mut garrison = DefenseGarrison::default();
        let mut director = WaveDirector::default();
        let mut stats = MatchStats::default();
        let mut powerups = ActivePowerUps::default();
        spawn_level(
            &mut app.world_mut().commands(),
            1,
            &level,
            &config,
            &upgrades,
            &mut garrison,
            &mut director,
            &mut stats,
            &mut powerups,
        );
        app.world_mut().insert_resource(garrison);
        app.world_mut().insert_resource(director);
        app.world_mut().insert_resource(stats);
        app.world_mut().insert_resource(powerups);
        app.world_mut().flush();

        // Confirm static EnemyBase pillar is gone and multi-wave director has >= 6 waves!
        let mut base_q = app.world_mut().query::<&EnemyBase>();
        assert_eq!(base_q.iter(app.world()).count(), 0);
        assert!(app.world().resource::<WaveDirector>().total_waves >= 6);

        // Fast-forward to the final wave boundary to spawn the mobile 3D Boss!
        {
            let mut dir = app.world_mut().resource_mut::<WaveDirector>();
            dir.current_wave = dir.total_waves;
            dir.wave_elapsed = dir.wave_duration;
        }
        step_fixed(&mut app);
        assert!(app.world().resource::<WaveDirector>().boss_spawned);

        // Defeat the Boss (and any escorts) -> triggers MatchState::Victory!
        let mut uq = app.world_mut().query::<&mut SwarmUnit>();
        let mut boss_found = false;
        for mut unit in uq.iter_mut(app.world_mut()) {
            if unit.team == Team::Enemy {
                if matches!(unit.kind, UnitKind::Boss(_)) {
                    boss_found = true;
                }
                unit.hp = 0.0;
            }
        }
        assert!(boss_found, "Final wave must spawn a mobile 3D Boss unit");

        step_fixed(&mut app);
        app.update();

        assert_eq!(
            *app.world().resource::<State<MatchState>>().get(),
            MatchState::Victory
        );
    }

    #[test]
    fn midrun_weapon_crate_and_cursed_powerdown_crate_behave_correctly() {
        let mut app = test_app();
        let config = app.world().resource::<SimConfig>().clone();
        app.world_mut().spawn(PlayerLauncher::default());
        app.world_mut()
            .resource_mut::<DefenseGarrison>()
            .active_count = 6;

        // Touching a WeaponCrate equips the weapon and vanishes the crate.
        let wc = app
            .world_mut()
            .spawn((
                WeaponCrate {
                    kind: WeaponKind::GccRailgun,
                    hp: 26.0,
                    max_hp: 26.0,
                    radius: 0.85,
                },
                SimPosition::new(Vec2::new(0.0, config.player_z - 0.85)),
            ))
            .id();
        step_fixed(&mut app);
        assert_eq!(
            app.world().resource::<DefenseGarrison>().weapon,
            WeaponKind::GccRailgun
        );
        assert!(app.world().get_entity(wc).is_err());

        // Touching a CursedCrate (DowngradeWeapon) downgrades GccRailgun -> GrepTriSpread!
        let cc = app
            .world_mut()
            .spawn((
                CursedCrate {
                    kind: PowerDownKind::DowngradeWeapon,
                    hp: 48.0,
                    max_hp: 48.0,
                    radius: 0.85,
                },
                SimPosition::new(Vec2::new(0.0, config.player_z - 0.85)),
            ))
            .id();
        step_fixed(&mut app);
        assert_eq!(
            app.world().resource::<DefenseGarrison>().weapon,
            WeaponKind::GrepTriSpread
        );
        assert!(app.world().get_entity(cc).is_err());

        // Touching a MemoryLeak cursed crate slows fire rate via ActivePowerUps!
        app.world_mut().spawn((
            CursedCrate {
                kind: PowerDownKind::MemoryLeak,
                hp: 48.0,
                max_hp: 48.0,
                radius: 0.85,
            },
            SimPosition::new(Vec2::new(0.0, config.player_z - 0.85)),
        ));
        step_fixed(&mut app);
        assert!(app.world().resource::<ActivePowerUps>().memory_leak_secs > 5.0);
        assert!(
            app.world()
                .resource::<ActivePowerUps>()
                .fire_rate_multiplier()
                < 0.7
        );
    }

    #[test]
    fn piercing_railgun_and_explosive_plasma_splash_damage() {
        let mut app = test_app();

        // 1. Piercing gcc -O3 rail slug punches through front enemy AND hits rear enemy!
        let front = app
            .world_mut()
            .spawn((
                SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, 0.0),
                SimPosition::new(Vec2::new(-3.0, 2.0)),
                SimVelocity(Vec2::ZERO),
            ))
            .id();
        let rear = app
            .world_mut()
            .spawn((
                SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, 0.0),
                SimPosition::new(Vec2::new(-3.0, 0.5)),
                SimVelocity(Vec2::ZERO),
            ))
            .id();
        let start_hp = app.world().get::<SwarmUnit>(front).unwrap().hp;
        app.world_mut().spawn((
            Projectile {
                weapon: WeaponKind::GccRailgun,
                damage: 40.0,
                radius: 0.35,
                speed: 42.0,
                hardened: false,
                memory_safe: false,
                giant: false,
                ferris_bolt: false,
                pierce_left: 2,
                splash_radius: 0.0,
                hit_entities: Vec::new(),
                lifetime: 1.0,
                from_teamup: false,
                bounces_left: 0,
                cryo: false,
                chain_lightning: false,
                overdrive_rainbow: false,
            },
            SimPosition::new(Vec2::new(-3.0, 2.5)),
            SimVelocity(Vec2::new(0.0, -42.0)),
        ));
        for _ in 0..4 {
            step_fixed(&mut app);
        }
        assert!(app.world().get::<SwarmUnit>(front).unwrap().hp < start_hp);
        assert!(app.world().get::<SwarmUnit>(rear).unwrap().hp < start_hp);

        // 2. Explosive rm -rf plasma orb splashes nearby bystander enemy!
        let direct = app
            .world_mut()
            .spawn((
                SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, 0.0),
                SimPosition::new(Vec2::new(3.0, 2.0)),
                SimVelocity(Vec2::ZERO),
            ))
            .id();
        let bystander = app
            .world_mut()
            .spawn((
                SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, 0.0),
                SimPosition::new(Vec2::new(4.6, 2.0)),
                SimVelocity(Vec2::ZERO),
            ))
            .id();
        app.world_mut().spawn((
            Projectile {
                weapon: WeaponKind::RmRfPlasma,
                damage: 60.0,
                radius: 0.48,
                speed: 26.0,
                hardened: false,
                memory_safe: false,
                giant: false,
                ferris_bolt: false,
                pierce_left: 0,
                splash_radius: 2.55,
                hit_entities: Vec::new(),
                lifetime: 1.0,
                from_teamup: false,
                bounces_left: 0,
                cryo: false,
                chain_lightning: false,
                overdrive_rainbow: false,
            },
            SimPosition::new(Vec2::new(3.0, 2.4)),
            SimVelocity(Vec2::new(0.0, -26.0)),
        ));
        step_fixed(&mut app);
        assert!(app.world().get::<SwarmUnit>(direct).unwrap().hp < start_hp);
        assert!(
            app.world().get::<SwarmUnit>(bystander).unwrap().hp < start_hp,
            "rm -rf Plasma Cannon must deal AoE splash damage to nearby enemies"
        );
    }

    #[test]
    fn solid_wall_blocks_shots_and_can_be_destroyed_and_showcase_pauses_sim() {
        use crate::components::{LaneObstacle, ShowcaseKind};

        let mut app = test_app();
        let wall = app
            .world_mut()
            .spawn((
                LaneObstacle {
                    half_extents: Vec2::new(1.4, 0.5),
                    origin_x: 0.0,
                    sway_amplitude: 0.0,
                    sway_speed: 0.0,
                    phase: 0.0,
                    hp: 50.0,
                    max_hp: 50.0,
                    hit_timer: 0.0,
                },
                SimPosition::new(Vec2::new(0.0, 2.0)),
            ))
            .id();
        let shielded_enemy = app
            .world_mut()
            .spawn((
                SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, 0.0),
                SimPosition::new(Vec2::new(0.0, 0.5)),
                SimVelocity(Vec2::ZERO),
            ))
            .id();
        let enemy_start_hp = app.world().get::<SwarmUnit>(shielded_enemy).unwrap().hp;

        // First bolt (30 dmg) is BLOCKED by the solid wall — enemy behind it takes 0 damage!
        app.world_mut().spawn((
            Projectile {
                weapon: WeaponKind::ShPeaShooter,
                damage: 30.0,
                radius: 0.28,
                speed: 32.0,
                hardened: false,
                memory_safe: false,
                giant: false,
                ferris_bolt: false,
                pierce_left: 0,
                splash_radius: 0.0,
                hit_entities: Vec::new(),
                lifetime: 1.0,
                from_teamup: false,
                bounces_left: 0,
                cryo: false,
                chain_lightning: false,
                overdrive_rainbow: false,
            },
            SimPosition::new(Vec2::new(0.0, 2.6)),
            SimVelocity(Vec2::new(0.0, -32.0)),
        ));
        step_fixed(&mut app);
        assert_eq!(app.world().get::<LaneObstacle>(wall).unwrap().hp, 20.0);
        assert_eq!(
            app.world().get::<SwarmUnit>(shielded_enemy).unwrap().hp,
            enemy_start_hp,
            "Solid wall must block shots from hitting enemies behind it"
        );

        // Second bolt (30 dmg) destroys the wall completely!
        app.world_mut().spawn((
            Projectile {
                weapon: WeaponKind::ShPeaShooter,
                damage: 30.0,
                radius: 0.28,
                speed: 32.0,
                hardened: false,
                memory_safe: false,
                giant: false,
                ferris_bolt: false,
                pierce_left: 0,
                splash_radius: 0.0,
                hit_entities: Vec::new(),
                lifetime: 1.0,
                from_teamup: false,
                bounces_left: 0,
                cryo: false,
                chain_lightning: false,
                overdrive_rainbow: false,
            },
            SimPosition::new(Vec2::new(0.0, 2.6)),
            SimVelocity(Vec2::new(0.0, -32.0)),
        ));
        step_fixed(&mut app);
        assert!(
            app.world().get_entity(wall).is_err(),
            "Destroyed solid wall must despawn"
        );

        // ShowcasePause freezes FixedUpdate elapsed time until dismissed.
        let before_elapsed = app.world().resource::<MatchStats>().elapsed_secs;
        app.world_mut()
            .resource_mut::<ShowcasePause>()
            .trigger(ShowcaseKind::Weapon(WeaponKind::RmRfPlasma), 5.0);
        step_fixed(&mut app);
        assert_eq!(
            app.world().resource::<MatchStats>().elapsed_secs,
            before_elapsed,
            "ShowcasePause must freeze wave simulation"
        );
    }

    #[test]
    fn defenders_intercept_breaching_enemies_and_prevent_instant_loss() {
        let mut app = test_app();
        let config = app.world().resource::<SimConfig>().clone();
        app.world_mut().spawn(PlayerLauncher::default());
        app.world_mut()
            .resource_mut::<DefenseGarrison>()
            .active_count = 3;

        // First breaching heavy enemy takes down 2 Tuxes from the unified squad instead of instant KernelPanic!
        app.world_mut().spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::BloatwareCube, false, 0.0),
            SimPosition::new(Vec2::new(0.0, config.player_z - 0.8)),
            SimVelocity(Vec2::new(0.0, 4.0)),
        ));

        step_fixed(&mut app);
        app.update();

        assert_eq!(
            *app.world().resource::<State<MatchState>>().get(),
            MatchState::Playing,
            "Unified Tux Squad must absorb clash and shrink instead of instant KernelPanic"
        );
        assert_eq!(app.world().resource::<DefenseGarrison>().active_count, 1);

        // When the last Tux in the squad is taken down (0 remaining), KernelPanic triggers!
        app.world_mut().spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::TelemetryDrone, false, 0.0),
            SimPosition::new(Vec2::new(0.0, config.player_z - 0.8)),
            SimVelocity(Vec2::new(0.0, 4.0)),
        ));
        step_fixed(&mut app);
        app.update();

        assert_eq!(app.world().resource::<DefenseGarrison>().active_count, 0);
        assert_eq!(
            *app.world().resource::<State<MatchState>>().get(),
            MatchState::KernelPanic
        );
    }

    #[test]
    fn scrolling_gate_multiplies_squad_and_vanishes_and_bolts_hit_enemies() {
        let mut app = test_app();
        let config = app.world().resource::<SimConfig>().clone();
        app.world_mut().spawn(PlayerLauncher::default());
        app.world_mut()
            .resource_mut::<DefenseGarrison>()
            .active_count = 4;

        let gate_x2 = app
            .world_mut()
            .spawn((
                Gate {
                    id: 10,
                    kind: GateKind::Multiply(2),
                    half_width: 2.5,
                    depth: 0.8,
                    origin_x: 0.0,
                    sway_amplitude: 0.0,
                    sway_speed: 0.0,
                    phase: 0.0,
                    scroll_speed: 2.5,
                    hit_accumulator: 0.0,
                    row_group: 7,
                    repainted_timer: 0.0,
                    pulse_timer: 0.0,
                    trigger_count: 0,
                },
                SimPosition::new(Vec2::new(0.0, config.player_z - 0.85)),
            ))
            .id();
        let sibling_gate = app
            .world_mut()
            .spawn((
                Gate {
                    id: 11,
                    kind: GateKind::Subtract(3),
                    half_width: 2.5,
                    depth: 0.8,
                    origin_x: 4.5,
                    sway_amplitude: 0.0,
                    sway_speed: 0.0,
                    phase: 0.0,
                    scroll_speed: 2.5,
                    hit_accumulator: 0.0,
                    row_group: 7,
                    repainted_timer: 0.0,
                    pulse_timer: 0.0,
                    trigger_count: 0,
                },
                SimPosition::new(Vec2::new(4.5, config.player_z - 0.85)),
            ))
            .id();

        let enemy = app
            .world_mut()
            .spawn((
                SwarmUnit::spawn_stats(Team::Enemy, UnitKind::TelemetryDrone, false, 0.0),
                SimPosition::new(Vec2::new(-4.0, 2.0)),
                SimVelocity(Vec2::ZERO),
            ))
            .id();
        let start_hp = app.world().get::<SwarmUnit>(enemy).unwrap().hp;
        app.world_mut().spawn((
            Projectile {
                weapon: WeaponKind::ShPeaShooter,
                damage: 25.0,
                radius: 0.3,
                speed: 32.0,
                hardened: false,
                memory_safe: false,
                giant: false,
                ferris_bolt: false,
                pierce_left: 0,
                splash_radius: 0.0,
                hit_entities: Vec::new(),
                lifetime: 1.0,
                from_teamup: false,
                bounces_left: 0,
                cryo: false,
                chain_lightning: false,
                overdrive_rainbow: false,
            },
            SimPosition::new(Vec2::new(-4.0, 2.3)),
            SimVelocity(Vec2::new(0.0, -32.0)),
        ));

        step_fixed(&mut app);

        assert_eq!(
            app.world().resource::<DefenseGarrison>().active_count,
            8,
            "x2 gate must double the unified Tux Squad from 4 -> 8"
        );
        assert!(
            app.world().get_entity(gate_x2).is_err(),
            "Applied x2 gate must vanish immediately"
        );
        assert!(
            app.world().get_entity(sibling_gate).is_err(),
            "Paired sibling gate in the same choice row must vanish cleanly"
        );
        let after_hp = app
            .world()
            .get::<SwarmUnit>(enemy)
            .map(|u| u.hp)
            .unwrap_or(0.0);
        assert!(
            after_hp < start_hp,
            "Swept plasma munition bolt must reliably damage enemies anywhere in the lane"
        );
    }

    #[test]
    fn seasonal_calendar_and_gregorian_easter_computus_are_exact() {
        use crate::seasons::{SeasonId, easter_sunday, ymd_from_unix_secs};

        assert_eq!(easter_sunday(2024), (3, 31));
        assert_eq!(easter_sunday(2025), (4, 20));
        assert_eq!(easter_sunday(2026), (4, 5));
        assert_eq!(easter_sunday(2027), (3, 28));
        assert_eq!(easter_sunday(2028), (4, 16));

        assert_eq!(SeasonId::for_date(2026, 12, 24), SeasonId::Christmas);
        assert_eq!(SeasonId::for_date(2026, 12, 31), SeasonId::NewYear);
        assert_eq!(SeasonId::for_date(2027, 1, 2), SeasonId::NewYear);
        assert_eq!(SeasonId::for_date(2026, 4, 5), SeasonId::Easter);
        assert_eq!(SeasonId::for_date(2026, 3, 29), SeasonId::Easter);
        assert_eq!(SeasonId::for_date(2026, 8, 25), SeasonId::KernelDay);
        assert_eq!(SeasonId::for_date(2026, 10, 31), SeasonId::Halloween);
        assert_eq!(SeasonId::for_date(2026, 6, 15), SeasonId::None);

        // 2026-12-22T00:00:00Z = 1797897600
        assert_eq!(ymd_from_unix_secs(1_797_897_600), (2026, 12, 22));
    }

    #[test]
    fn endless_generator_scales_deterministically_and_drafts_kernel_modules() {
        use crate::endless::{ArenaBiome, EndlessRunState, KernelModule, generate_endless_stage};
        use crate::seasons::SeasonId;

        let s11_a = generate_endless_stage(11, 20261222, true, SeasonId::None);
        let s11_b = generate_endless_stage(11, 20261222, true, SeasonId::None);
        assert_eq!(s11_a.level.name, s11_b.level.name);
        assert_eq!(s11_a.mutators, s11_b.mutators);
        assert!(!s11_a.is_milestone_boss);
        assert_eq!(s11_a.biome, ArenaBiome::KernelForge);

        let s15 = generate_endless_stage(15, 20261222, false, SeasonId::Easter);
        assert!(s15.is_milestone_boss);
        assert_eq!(s15.level.boss_modifier, BossModifier::MultiCveCitadel);
        assert!(s15.level.base_hp > s11_a.level.base_hp);
        // Easter spawns an extra Golden Egg Power-Up crate!
        assert_eq!(s15.level.crates.len(), 3);

        let mut run = EndlessRunState::default();
        run.start_run(42, false);
        let picks = run.roll_module_draft();
        assert_ne!(picks[0], picks[1]);
        assert_ne!(picks[1], picks[2]);
        let picked = run.accept_draft_choice(1).expect("should accept draft");
        assert_eq!(picked, picks[1]);
        assert!(run.pending_draft.is_none());
        assert_eq!(run.loaded_modules.len(), 1);

        // Verify eBPF Auto-Patch absorbs a Root2Shell hijack in simulation.
        let mut app = test_app();
        {
            let mut er = app.world_mut().resource_mut::<EndlessRunState>();
            er.start_run(7, false);
            er.loaded_modules.push(KernelModule::EbpfShield);
            er.refresh_stage_shields();
            assert_eq!(er.ebpf_shields_remaining, 2);
        }
        let mut elite = SwarmUnit::spawn_stats(Team::Enemy, UnitKind::Root2ShellElite, false, 0.0);
        elite.special_cooldown = 0.0;
        app.world_mut()
            .spawn((elite, SimPosition::new(Vec2::ZERO), SimVelocity(Vec2::ZERO)));
        let tux = app
            .world_mut()
            .spawn((
                SwarmUnit::spawn_stats(Team::Friendly, UnitKind::MiniTux, false, 0.0),
                SimPosition::new(Vec2::new(1.0, 0.0)),
                SimVelocity(Vec2::ZERO),
            ))
            .id();

        step_fixed(&mut app);
        assert_eq!(
            app.world().get::<SwarmUnit>(tux).unwrap().team,
            Team::Friendly
        );
        assert_eq!(
            app.world()
                .resource::<EndlessRunState>()
                .ebpf_shields_remaining,
            1
        );
        assert_eq!(app.world().resource::<MatchStats>().root2shell_hijacks, 0);
    }

    #[test]
    fn achievements_track_one_shot_incremental_and_distinct_teamups() {
        use crate::achievements::{AchievementId, AchievementProgress};

        let mut progress = AchievementProgress::default();
        let u1 = progress.unlock(AchievementId::FirstBoot).unwrap();
        assert!(u1.newly_unlocked);
        // Second unlock is idempotent.
        assert!(progress.unlock(AchievementId::FirstBoot).is_none());

        let inc1 = progress
            .increment(AchievementId::Root2ShellSurvivor, 4)
            .unwrap();
        assert!(!inc1.newly_unlocked);
        assert_eq!(progress.count(AchievementId::Root2ShellSurvivor), 4);

        let inc2 = progress
            .increment(AchievementId::Root2ShellSurvivor, 8)
            .unwrap();
        assert!(inc2.newly_unlocked);
        assert_eq!(inc2.delta_applied, 6);
        assert!(progress.is_unlocked(AchievementId::Root2ShellSurvivor));

        assert!(
            progress
                .record_teamup(TeamUpKind::RustInTheKernel)
                .is_some()
        );
        assert!(
            progress
                .record_teamup(TeamUpKind::RustInTheKernel)
                .is_none()
        );
        assert!(progress.record_teamup(TeamUpKind::OpenCanvas).is_some());
        let dream = progress
            .record_teamup(TeamUpKind::GoroutineForkBomb)
            .unwrap();
        assert!(dream.newly_unlocked);
        assert!(progress.is_unlocked(AchievementId::DreamTeam));
    }

    #[test]
    fn stage1_onboarding_editor_distro_and_firewall_breach_work() {
        use crate::components::{DistroKind, EditorPath, LaneObstacle, Projectile, WeaponKind};

        // 1. Editor Path & Distro multipliers.
        let mut up = RepositoryUpgrades::default();
        assert_eq!(up.editor_path, EditorPath::Nano);
        assert_eq!(up.active_distro, DistroKind::Ubuntu);
        assert_eq!(up.starting_defenders(), 6); // 4 base + 2 Nano bonus

        up.editor_path = EditorPath::Vim;
        up.active_distro = DistroKind::Arch;
        assert!(up.unit_hp_mult() > 1.20);
        assert_eq!(up.extra_pierce(), 1);
        assert!(up.fire_rate_mult() >= 1.19);

        up.editor_path = EditorPath::Emacs;
        up.active_distro = DistroKind::NixOs;
        assert!(up.powerup_duration_mult() >= 1.34);
        assert!(up.charge_rate_mult() >= 1.24);
        assert_eq!(up.bonus_gate_tux(), 1);

        up.active_distro = DistroKind::Debian;
        assert!(up.debuff_duration_mult() <= 0.66);

        // 2. Stage 1 gentle onboarding + Firewall Breach AoE!
        let mut app = test_app();
        {
            let catalog = app.world().resource::<CampaignCatalog>().clone();
            let config = app.world().resource::<SimConfig>().clone();
            let upgrades = RepositoryUpgrades::default();
            let mut garrison = DefenseGarrison::default();
            let mut director = WaveDirector::default();
            let mut stats = MatchStats::default();
            let mut powerups = ActivePowerUps::default();
            let mut world_cmds = app.world_mut().commands();
            spawn_level(
                &mut world_cmds,
                1,
                catalog.stage(0),
                &config,
                &upgrades,
                &mut garrison,
                &mut director,
                &mut stats,
                &mut powerups,
            );
            assert!(
                director.enemy_hp_scale < 0.75,
                "Stage 1 enemy HP scale should be gentle for onboarding"
            );
            assert_eq!(director.wave_size, 3);
        }

        // 3. Firewall Breach AoE on clean test_app(): destroying a solid wall blasts nearby enemies,
        //    awards +35 Commits, and reinforces +1 Tux!
        let mut app = test_app();
        app.world_mut().spawn(PlayerLauncher::default());
        app.world_mut()
            .resource_mut::<DefenseGarrison>()
            .active_count = 4;

        let before_tux = app.world().resource::<DefenseGarrison>().active_count;
        let before_commits = app.world().resource::<MatchStats>().commits_earned;
        let wall = app
            .world_mut()
            .spawn((
                LaneObstacle {
                    half_extents: Vec2::new(1.5, 0.5),
                    origin_x: 0.0,
                    sway_amplitude: 0.0,
                    sway_speed: 0.0,
                    phase: 0.0,
                    hp: 5.0,
                    max_hp: 100.0,
                    hit_timer: 0.0,
                },
                SimPosition::new(Vec2::new(0.0, 2.0)),
            ))
            .id();
        let enemy = app
            .world_mut()
            .spawn((
                SwarmUnit::spawn_stats(Team::Enemy, UnitKind::BloatwareCube, false, 0.0),
                SimPosition::new(Vec2::new(0.5, 0.5)),
                SimVelocity(Vec2::ZERO),
            ))
            .id();
        let enemy_hp_before = app.world().get::<SwarmUnit>(enemy).unwrap().hp;
        app.world_mut().spawn((
            Projectile {
                weapon: WeaponKind::ShPeaShooter,
                damage: 25.0,
                radius: 0.35,
                speed: 32.0,
                hardened: false,
                memory_safe: false,
                giant: false,
                ferris_bolt: false,
                pierce_left: 0,
                splash_radius: 0.0,
                hit_entities: Vec::new(),
                lifetime: 1.0,
                from_teamup: false,
                bounces_left: 0,
                cryo: false,
                chain_lightning: false,
                overdrive_rainbow: false,
            },
            SimPosition::new(Vec2::new(0.0, 2.5)),
            SimVelocity(Vec2::new(0.0, -32.0)),
        ));

        step_fixed(&mut app);

        assert!(
            app.world().get_entity(wall).is_err(),
            "Destroyed solid wall should despawn"
        );
        // Enemy within Firewall Breach radius (3.6) should either be killed or heavily damaged!
        if let Ok(ent) = app.world().get_entity(enemy)
            && let Some(u) = ent.get::<SwarmUnit>()
        {
            assert!(
                u.hp < enemy_hp_before,
                "Firewall Breach AoE should damage enemies behind the destroyed wall"
            );
        }
        assert!(
            app.world().resource::<DefenseGarrison>().active_count > before_tux,
            "Firewall Breach should reinforce +1 Tux"
        );
        assert!(
            app.world().resource::<MatchStats>().commits_earned >= before_commits + 35,
            "Firewall Breach should award +35 Commits"
        );
    }

    #[test]
    fn difficulty_modes_and_playable_tutorial_progress_cleanly() {
        use crate::components::DifficultyMode;
        use crate::tutorial::spawn_tutorial_stage;

        // 1. DifficultyMode multipliers scale monotonically Relaxed < Standard < RootMode.
        let mut up = RepositoryUpgrades {
            difficulty: DifficultyMode::Relaxed,
            ..Default::default()
        };
        assert!(up.enemy_hp_mult() < 0.8);
        assert!(up.enemy_speed_mult() < 0.85);
        assert!(up.debuff_duration_mult() < 0.6);

        up.difficulty = DifficultyMode::RootMode;
        assert!(up.enemy_hp_mult() > 1.25);
        assert!(up.enemy_speed_mult() > 1.15);
        assert!(up.commits_bonus_mult() > 1.3);

        // 2. Stage 0 playable tutorial spawns cleanly and advances through Beat 0 -> Beat 1 on steer.
        let mut app = test_app();
        {
            let config = app.world().resource::<SimConfig>().clone();
            let upgrades = RepositoryUpgrades::default();
            let mut garrison = DefenseGarrison::default();
            let mut director = WaveDirector::default();
            let mut stats = MatchStats::default();
            let mut powerups = ActivePowerUps::default();
            let mut tutorial = TutorialState::default();
            let mut world_cmds = app.world_mut().commands();
            spawn_tutorial_stage(
                &mut world_cmds,
                &config,
                &upgrades,
                &mut garrison,
                &mut director,
                &mut stats,
                &mut powerups,
                &mut tutorial,
            );
            assert!(tutorial.active);
            assert_eq!(tutorial.step, 0);
            *app.world_mut().resource_mut::<DefenseGarrison>() = garrison;
            *app.world_mut().resource_mut::<WaveDirector>() = director;
            *app.world_mut().resource_mut::<MatchStats>() = stats;
            *app.world_mut().resource_mut::<TutorialState>() = tutorial;
        }
        app.world_mut().flush();

        // Steer right for ~0.4s so steered_distance exceeds 3.0 -> advances to Step 1 & spawns +3 Gate!
        app.world_mut().resource_mut::<PlayerInputState>().move_axis = 1.0;
        for _ in 0..30 {
            step_fixed(&mut app);
        }
        assert!(
            app.world().resource::<TutorialState>().step >= 1,
            "Steering Tux in Beat 0 should advance playable tutorial to Beat 1"
        );
    }

    #[test]
    fn teamup_mate_actively_attacks_enemies_and_tracks_damage_stats() {
        let mut app = test_app();
        app.world_mut().spawn((
            PlayerLauncher {
                x: 0.0,
                ultimate_charge: 100.0,
                ultimate_max: 100.0,
                ..Default::default()
            },
            SimPosition::new(Vec2::new(0.0, 12.0)),
        ));
        let enemy = app
            .world_mut()
            .spawn((
                SwarmUnit::spawn_stats(Team::Enemy, UnitKind::BloatwareCube, false, 0.0),
                SimPosition::new(Vec2::new(1.5, 4.0)),
                SimVelocity(Vec2::ZERO),
            ))
            .id();

        // Trigger Team-Up Ultimate (default CuteTux + Ferris duo).
        app.world_mut()
            .resource_mut::<PlayerInputState>()
            .trigger_ultimate = true;
        step_fixed(&mut app);

        assert_eq!(app.world().resource::<MatchStats>().teamup_activations, 1);

        // Step ~1.8s: Ferris mate should hunt the enemy, fire aimed support bolts, animate, and deal damage.
        let mut saw_attack_anim = false;
        for _ in 0..108 {
            step_fixed(&mut app);
            let mut q = app.world_mut().query::<&SwarmUnit>();
            for u in q.iter(app.world()) {
                if u.team == Team::Friendly
                    && matches!(u.kind, UnitKind::Champion(HeroId::Ferris))
                    && u.attack_anim_timer > 0.0
                {
                    saw_attack_anim = true;
                }
            }
        }

        let stats = app.world().resource::<MatchStats>();
        assert!(
            saw_attack_anim,
            "Team-Up mate should visibly trigger attack animations when attacking"
        );
        assert!(
            stats.teamup_damage_dealt >= 20.0,
            "Team-Up mate should deal meaningful support damage (got {})",
            stats.teamup_damage_dealt
        );
        let enemy_hp = app
            .world()
            .get::<SwarmUnit>(enemy)
            .map(|u| u.hp)
            .unwrap_or(0.0);
        assert!(
            enemy_hp < 145.0,
            "Enemy should have taken damage from Team-Up mate (hp={enemy_hp})"
        );
    }

    #[test]
    fn barrels_loot_bug_and_upgrading_gates_work() {
        let mut app = test_app();

        // 1. Explosive Barrel chain reaction blasts nearby enemies & neighboring barrel!
        let enemy = app
            .world_mut()
            .spawn((
                SwarmUnit::spawn_stats(Team::Enemy, UnitKind::BloatwareCube, false, 0.0),
                SimPosition::new(Vec2::new(0.8, 0.0)),
                SimVelocity(Vec2::ZERO),
            ))
            .id();
        app.world_mut().spawn((
            crate::components::ExplosiveBarrel::default(),
            SimPosition::new(Vec2::new(0.0, 0.0)),
        ));
        app.world_mut().spawn((
            Projectile {
                weapon: WeaponKind::RmRfPlasma,
                damage: 60.0,
                radius: 0.4,
                speed: 26.0,
                hardened: false,
                memory_safe: false,
                giant: false,
                ferris_bolt: false,
                pierce_left: 0,
                splash_radius: 0.0,
                hit_entities: Vec::new(),
                lifetime: 1.0,
                from_teamup: false,
                bounces_left: 0,
                cryo: false,
                chain_lightning: false,
                overdrive_rainbow: false,
            },
            SimPosition::new(Vec2::new(0.0, 0.2)),
            SimVelocity(Vec2::new(0.0, -26.0)),
        ));
        step_fixed(&mut app);
        assert!(
            app.world().get::<SwarmUnit>(enemy).is_none(),
            "Explosive barrel blast (220 dmg) should wipe out nearby BloatwareCube (145 hp)"
        );

        // 2. Catching Golden Loot Bug awards bonus Commits and upgrades weapon 1 tier!
        app.world_mut().resource_mut::<DefenseGarrison>().weapon = WeaponKind::PingPistol;
        app.world_mut().spawn((
            crate::components::GoldenLootBug {
                hp: 20.0,
                ..Default::default()
            },
            SimPosition::new(Vec2::new(2.0, 2.0)),
        ));
        app.world_mut().spawn((
            Projectile {
                weapon: WeaponKind::PingPistol,
                damage: 30.0,
                radius: 0.3,
                speed: 32.0,
                hardened: false,
                memory_safe: false,
                giant: false,
                ferris_bolt: false,
                pierce_left: 0,
                splash_radius: 0.0,
                hit_entities: Vec::new(),
                lifetime: 1.0,
                from_teamup: false,
                bounces_left: 0,
                cryo: false,
                chain_lightning: false,
                overdrive_rainbow: false,
            },
            SimPosition::new(Vec2::new(2.0, 2.2)),
            SimVelocity(Vec2::new(0.0, -32.0)),
        ));
        step_fixed(&mut app);
        assert_eq!(
            app.world().resource::<DefenseGarrison>().weapon,
            WeaponKind::ShPeaShooter
        );
        assert!(app.world().resource::<MatchStats>().commits_earned >= 85);

        // 3. Shootable +4 Gate upgrades straight into a x2 Multiplier Gate!
        let gate_ent = app
            .world_mut()
            .spawn((
                Gate {
                    id: 99,
                    row_group: 99,
                    kind: GateKind::Add(4),
                    half_width: 1.5,
                    depth: 0.5,
                    origin_x: -2.0,
                    sway_amplitude: 0.0,
                    sway_speed: 0.0,
                    phase: 0.0,
                    scroll_speed: 0.0,
                    pulse_timer: 0.0,
                    repainted_timer: 0.0,
                    hit_accumulator: 0.0,
                    trigger_count: 0,
                },
                SimPosition::new(Vec2::new(-2.0, 4.0)),
            ))
            .id();
        app.world_mut().spawn((
            Projectile {
                weapon: WeaponKind::ShPeaShooter,
                damage: 35.0,
                radius: 0.3,
                speed: 32.0,
                hardened: false,
                memory_safe: false,
                giant: false,
                ferris_bolt: false,
                pierce_left: 0,
                splash_radius: 0.0,
                hit_entities: Vec::new(),
                lifetime: 1.0,
                from_teamup: false,
                bounces_left: 0,
                cryo: false,
                chain_lightning: false,
                overdrive_rainbow: false,
            },
            SimPosition::new(Vec2::new(-2.0, 4.2)),
            SimVelocity(Vec2::new(0.0, -32.0)),
        ));
        step_fixed(&mut app);
        assert_eq!(
            app.world().get::<Gate>(gate_ent).unwrap().kind,
            GateKind::Multiply(2)
        );
    }
}
