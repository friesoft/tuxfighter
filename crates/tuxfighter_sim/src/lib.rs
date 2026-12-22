pub mod combat;
pub mod components;
pub mod crowd;
pub mod cve;
pub mod gates;
pub mod heroes;
pub mod level;
pub mod powerups;
pub mod spatial_hash;
pub mod waves;

use bevy::prelude::*;

use crate::components::{
    MatchState, MatchStats, PlayerInputState, RepositoryUpgrades, SimConfig, SimFeedback,
};
use crate::gates::SimRng;
use crate::heroes::HeroLoadout;
use crate::level::CampaignCatalog;
use crate::powerups::ActivePowerUps;
use crate::spatial_hash::SpatialHashGrid;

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
            .init_resource::<PlayerInputState>()
            .init_resource::<HeroLoadout>()
            .init_resource::<RepositoryUpgrades>()
            .init_resource::<ActivePowerUps>()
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
                    gates::update_gates,
                    crowd::update_obstacles,
                    waves::spawn_enemy_waves,
                    crowd::step_crowd_physics,
                    gates::process_gate_crossings,
                    powerups::resolve_powerup_crates,
                    cve::run_cve_behaviors,
                    combat::resolve_combat_and_victory,
                )
                    .chain()
                    .run_if(in_state(MatchState::Playing)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{
        BossModifier, CaptureRelay, CronGear, EnemyBase, Gate, GateKind, HeroId, LauncherKind,
        PlayerLauncher, PowerUpCrate, PowerUpKind, SimPosition, SimVelocity, SpeedPad, SwarmUnit,
        Team, UnitKind,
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
                repainted_timer: 0.0,
                pulse_timer: 0.0,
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
                repainted_timer: 0.0,
                pulse_timer: 0.0,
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
                    repainted_timer: 0.0,
                    pulse_timer: 0.0,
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
        app.world_mut().spawn((
            PowerUpCrate {
                kind: PowerUpKind::TeeTwinStream,
                hp: 1.0,
                max_hp: 1.0,
                radius: 1.0,
            },
            SimPosition::new(Vec2::new(0.0, 0.0)),
        ));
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
        assert!(app.world().resource::<ActivePowerUps>().is_twin_stream());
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
    fn stage_spawns_and_destroying_base_triggers_victory() {
        let mut app = test_app();
        let level = LevelDef::stage_one();
        let config = app.world().resource::<SimConfig>().clone();
        let mut stats = MatchStats::default();
        let mut powerups = ActivePowerUps::default();
        spawn_level(
            &mut app.world_mut().commands(),
            1,
            &level,
            &config,
            &mut stats,
            &mut powerups,
        );
        app.world_mut().flush();

        let mut bq = app.world_mut().query::<&mut EnemyBase>();
        for mut base in bq.iter_mut(app.world_mut()) {
            base.hp = 10.0;
        }
        app.world_mut().spawn((
            SwarmUnit::spawn_stats(
                Team::Friendly,
                UnitKind::Champion(HeroId::CuteTux),
                true,
                0.0,
            ),
            SimPosition::new(Vec2::new(0.0, config.enemy_base_z)),
            SimVelocity(Vec2::ZERO),
        ));

        step_fixed(&mut app);
        app.update();

        assert_eq!(
            *app.world().resource::<State<MatchState>>().get(),
            MatchState::Victory
        );
    }
}
