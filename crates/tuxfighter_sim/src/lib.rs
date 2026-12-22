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

use crate::components::{MatchState, MatchStats, PlayerInputState, SimConfig, SimFeedback};
use crate::gates::SimRng;
use crate::heroes::HeroLoadout;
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
            .init_resource::<PlayerInputState>()
            .init_resource::<HeroLoadout>()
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
        EnemyBase, Gate, GateKind, HeroId, PlayerLauncher, PowerUpCrate, PowerUpKind, SimPosition,
        SimVelocity, SwarmUnit, Team, UnitKind,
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
    fn gate_multiplication_is_idempotent_and_merges_past_cap() {
        let mut app = test_app();
        app.world_mut()
            .resource_mut::<SimConfig>()
            .max_units_per_team = 2;

        // Spawn a x3 gate at y = 0 and a single friendly Tux right inside it.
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

        // Cap is 2 entities, so 1 source + 1 clone + 1 merged overflow = total strength 3!
        assert_eq!(units.len(), 2);
        let total_strength: u16 = units.iter().map(|u| u.strength).sum();
        assert_eq!(total_strength, 3);
    }

    #[test]
    fn root2shell_hijacks_unhardened_but_respects_livepatch_shield() {
        let mut app = test_app();

        // Spawn Root2Shell elite ready to fire its RCE pulse immediately.
        let mut elite = SwarmUnit::spawn_stats(Team::Enemy, UnitKind::Root2ShellElite, false, 0.0);
        elite.special_cooldown = 0.0;
        app.world_mut().spawn((
            elite,
            SimPosition::new(Vec2::new(0.0, 0.0)),
            SimVelocity(Vec2::ZERO),
        ));

        // Spawn one unhardened Tux and one Livepatch-hardened Tux nearby.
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
            Team::Enemy,
            "Unhardened Tux should be hijacked by Root2Shell"
        );
        assert_eq!(
            app.world().get::<SwarmUnit>(hardened).unwrap().team,
            Team::Friendly,
            "Hardened Tux must resist Root2Shell RCE hijack"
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
    fn stage_spawns_and_destroying_base_triggers_victory() {
        let mut app = test_app();
        let level = LevelDef::stage_one();
        let config = app.world().resource::<SimConfig>().clone();
        let mut stats = MatchStats::default();
        let mut powerups = ActivePowerUps::default();
        spawn_level(
            &mut app.world_mut().commands(),
            &level,
            &config,
            &mut stats,
            &mut powerups,
        );
        app.world_mut().flush();

        // Lower base HP and place a friendly Champion right at the base.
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
