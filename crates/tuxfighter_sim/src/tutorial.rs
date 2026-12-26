use bevy::prelude::*;

use crate::components::{
    DefenderSentinel, DefenseGarrison, Gate, GateKind, LaneObstacle, MatchStats, PlayerLauncher,
    RepositoryUpgrades, SimConfig, SimPosition, SimVelocity, SwarmUnit, Team, TutorialState,
    UnitKind, WaveDirector, WeaponCrate, WeaponKind,
};
use crate::powerups::ActivePowerUps;

/// Spawns the bright, zero-stress Stage 0 playable warm-up lane ("First Boot").
#[allow(clippy::too_many_arguments)]
pub fn spawn_tutorial_stage(
    commands: &mut Commands,
    config: &SimConfig,
    upgrades: &RepositoryUpgrades,
    garrison: &mut DefenseGarrison,
    director: &mut WaveDirector,
    stats: &mut MatchStats,
    powerups: &mut ActivePowerUps,
    tutorial: &mut TutorialState,
) {
    *stats = MatchStats {
        level_index: 0,
        stage_name: "First Boot — Warm-Up".to_string(),
        ..Default::default()
    };
    *powerups = ActivePowerUps::default();
    *director = WaveDirector {
        active: false,
        stage_index: 0,
        current_wave: 1,
        total_waves: 1,
        ..Default::default()
    };

    let start_count = 3_usize.max(upgrades.starting_defenders().min(4));
    *garrison = DefenseGarrison {
        active_count: start_count,
        weapon: WeaponKind::ShPeaShooter,
        reinforce_threshold: 999,
        supply_drop_timer: 999.0,
        weapon_drop_timer: 999.0,
        cursed_drop_timer: 999.0,
        gate_wave_timer: 999.0,
        ..Default::default()
    };

    commands.spawn(PlayerLauncher::default());
    for slot in 0..start_count {
        let pos = DefenseGarrison::slot_position(slot, start_count, config);
        commands.spawn((
            DefenderSentinel::new(slot, false),
            SimPosition::new(pos),
            SimVelocity(Vec2::ZERO),
        ));
    }

    tutorial.start();
}

/// Steps the 4-beat interactive Stage 0 tutorial (~30-45s total):
/// 0: Steer Tux -> 1: Blue +3 Gate -> 2: 3-Way Weapon Crate -> 3: Smash Wall -> 4: Mission Ready!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn run_tutorial_director(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    mut tutorial: ResMut<TutorialState>,
    garrison: Res<DefenseGarrison>,
    launcher_q: Query<&PlayerLauncher>,
    gates_q: Query<Entity, With<Gate>>,
    weapons_q: Query<Entity, With<WeaponCrate>>,
    obstacles_q: Query<Entity, With<LaneObstacle>>,
) {
    if !tutorial.active || tutorial.completed {
        return;
    }

    let dt = time.delta_secs();
    tutorial.step_timer += dt;

    match tutorial.step {
        // Beat 0: Steer left/right.
        0 => {
            if let Ok(launcher) = launcher_q.single() {
                tutorial.steered_distance += (launcher.x - launcher.previous_x).abs();
            }
            if tutorial.steered_distance >= 3.0 || tutorial.step_timer >= 6.0 {
                tutorial.step = 1;
                tutorial.step_timer = 0.0;
                tutorial.spawned_for_step = false;
            }
        }
        // Beat 1: Catch a big glowing blue +3 Gate!
        1 => {
            if !tutorial.spawned_for_step {
                tutorial.spawned_for_step = true;
                commands.spawn((
                    Gate {
                        id: 201,
                        kind: GateKind::Add(3),
                        half_width: 2.2,
                        depth: 0.78,
                        origin_x: 0.0,
                        sway_amplitude: 0.0,
                        sway_speed: 0.0,
                        phase: 0.0,
                        scroll_speed: 2.6,
                        hit_accumulator: 0.0,
                        row_group: 9001,
                        repainted_timer: 0.0,
                        pulse_timer: 0.0,
                        trigger_count: 0,
                    },
                    SimPosition::new(Vec2::new(0.0, -3.5)),
                ));
            }
            let gate_gone = gates_q.is_empty();
            if garrison.active_count >= 5 || (gate_gone && tutorial.step_timer > 1.2) {
                tutorial.step = 2;
                tutorial.step_timer = 0.0;
                tutorial.spawned_for_step = false;
            }
        }
        // Beat 2: Grab a glowing blue 3-Way Weapon Crate!
        2 => {
            if !tutorial.spawned_for_step {
                tutorial.spawned_for_step = true;
                commands.spawn((
                    WeaponCrate {
                        kind: WeaponKind::GrepTriSpread,
                        hp: 32.0,
                        max_hp: 32.0,
                        radius: 1.05,
                    },
                    SimPosition::new(Vec2::new(1.2, -4.2)),
                ));
            }
            let crate_gone = weapons_q.is_empty();
            if garrison.weapon == WeaponKind::GrepTriSpread
                || (crate_gone && tutorial.step_timer > 1.2)
                || tutorial.step_timer >= 9.0
            {
                tutorial.step = 3;
                tutorial.step_timer = 0.0;
                tutorial.spawned_for_step = false;
            }
        }
        // Beat 3: Blast a cracked solid Shield Wall to trigger Firewall Breach on 3 bots!
        3 => {
            if !tutorial.spawned_for_step {
                tutorial.spawned_for_step = true;
                commands.spawn((
                    LaneObstacle {
                        kind: crate::components::ObstacleKind::FirewallBarricade,
                        half_extents: Vec2::new(2.0, 0.55),
                        origin_x: 0.0,
                        sway_amplitude: 0.0,
                        sway_speed: 0.0,
                        phase: 0.0,
                        hp: 55.0,
                        max_hp: 55.0,
                        hit_timer: 0.0,
                    },
                    SimPosition::new(Vec2::new(0.0, 0.5)),
                ));
                for dx in [-1.4_f32, 0.0, 1.4] {
                    let mut drone =
                        SwarmUnit::spawn_stats(Team::Enemy, UnitKind::TelemetryDrone, false, 0.0);
                    drone.hp = 32.0;
                    drone.max_hp = 32.0;
                    drone.speed = 0.9;
                    commands.spawn((
                        drone,
                        SimPosition::new(Vec2::new(dx, -1.6)),
                        SimVelocity(Vec2::new(0.0, 0.9)),
                    ));
                }
            }
            if (obstacles_q.is_empty() && tutorial.step_timer > 0.6)
                || tutorial.step_timer >= 11.0
                || config.player_z < 0.0
            {
                tutorial.step = 4;
                tutorial.step_timer = 0.0;
            }
        }
        // Beat 4: Mission Ready celebration -> auto-advance to Stage 1!
        _ => {
            if tutorial.step_timer >= 1.7 {
                tutorial.completed = true;
            }
        }
    }
}
