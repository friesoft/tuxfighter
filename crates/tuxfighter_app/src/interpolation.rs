use bevy::prelude::*;
use tuxfighter_sim::components::{
    CronGear, EnemyBase, Gate, LaneObstacle, PlayerLauncher, PowerUpCrate, SimConfig, SimPosition,
    SwarmUnit, Team, UnitKind,
};
use tuxfighter_sim::powerups::ActivePowerUps;

/// Marker on visual root entities synchronized with `PlayerLauncher`.
#[derive(Component)]
pub struct LauncherVisual;

/// Smoothly interpolates simulation transforms every render frame (60 / 90 / 120 / 144 / 240+ FPS)
/// using `Time<Fixed>::overstep_fraction()` so motion has zero micro-stutter at any refresh rate.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn interpolate_battle_transforms(
    fixed_time: Res<Time<Fixed>>,
    real_time: Res<Time>,
    config: Res<SimConfig>,
    powerups: Res<ActivePowerUps>,
    launcher_q: Query<&PlayerLauncher>,
    mut launcher_vis_q: Query<
        &mut Transform,
        (
            With<LauncherVisual>,
            Without<SwarmUnit>,
            Without<Gate>,
            Without<LaneObstacle>,
            Without<PowerUpCrate>,
            Without<EnemyBase>,
            Without<CronGear>,
        ),
    >,
    mut units_q: Query<(&SwarmUnit, &SimPosition, &mut Transform)>,
    mut gates_q: Query<
        (&Gate, &SimPosition, &mut Transform),
        (Without<SwarmUnit>, Without<LaneObstacle>, Without<CronGear>),
    >,
    mut obs_q: Query<
        (&SimPosition, &mut Transform),
        (With<LaneObstacle>, Without<SwarmUnit>, Without<CronGear>),
    >,
    mut gears_q: Query<
        (&CronGear, &SimPosition, &mut Transform),
        (Without<SwarmUnit>, Without<Gate>, Without<LaneObstacle>),
    >,
    mut crates_q: Query<
        (&SimPosition, &mut Transform),
        (
            With<PowerUpCrate>,
            Without<SwarmUnit>,
            Without<Gate>,
            Without<LaneObstacle>,
            Without<CronGear>,
        ),
    >,
) {
    let alpha = fixed_time.overstep_fraction();
    let elapsed = real_time.elapsed_secs();

    if let Ok(launcher) = launcher_q.single()
        && let Ok(mut tf) = launcher_vis_q.single_mut()
    {
        let x = launcher.previous_x + (launcher.x - launcher.previous_x) * alpha;
        let bob = (elapsed * 4.5).sin() * 0.05;
        tf.translation = Vec3::new(x, 0.55 + bob, config.player_z + launcher.recoil * 0.35);
        let scale_z = 1.0 - launcher.recoil * 0.14;
        let scale_xy = 1.0 + launcher.recoil * 0.08;
        tf.scale = Vec3::new(scale_xy, scale_xy, scale_z);
    }

    let giant_mult = if powerups.is_giant_swarm() { 1.28 } else { 1.0 };
    for (unit, sim_pos, mut tf) in &mut units_q {
        let p = sim_pos.interpolated(alpha);
        let hop_speed = unit.speed * 2.1;
        let hop = (elapsed * hop_speed + unit.anim_phase).sin().abs() * 0.16;
        let waddle_roll = (elapsed * hop_speed + unit.anim_phase).cos() * 0.12;

        let strength_scale = 1.0 + ((unit.strength.saturating_sub(1)) as f32 * 0.08).min(0.65);
        let team_boost = if unit.team == Team::Friendly {
            giant_mult
        } else {
            1.0
        };
        let base_scale = match unit.kind {
            UnitKind::Champion(_) => 2.15,
            UnitKind::Root2ShellElite | UnitKind::DirtyWrapRoot => 1.65,
            UnitKind::CompiledTank | UnitKind::BloatwareCube => 1.28,
            UnitKind::DirtyWrapUnpriv | UnitKind::UafEcho => 0.78,
            _ => 1.0,
        };
        let s = base_scale * strength_scale * team_boost;

        tf.translation = Vec3::new(p.x, 0.42 * s + hop, p.y);
        let yaw = if unit.team == Team::Friendly {
            0.0
        } else {
            std::f32::consts::PI
        };
        tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(waddle_roll);
        tf.scale = Vec3::splat(s);
    }

    for (gate, sim_pos, mut tf) in &mut gates_q {
        let p = sim_pos.interpolated(alpha);
        let pulse = 1.0 + gate.pulse_timer * 0.45;
        tf.translation = Vec3::new(p.x, 1.05, p.y);
        tf.scale = Vec3::new(1.0, pulse, 1.0);
    }

    for (sim_pos, mut tf) in &mut obs_q {
        let p = sim_pos.interpolated(alpha);
        tf.translation = Vec3::new(p.x, 0.75, p.y);
    }

    for (gear, sim_pos, mut tf) in &mut gears_q {
        tf.translation = Vec3::new(sim_pos.current.x, 0.55, sim_pos.current.y);
        tf.rotation = Quat::from_rotation_y(elapsed * gear.spin_speed);
    }

    for (sim_pos, mut tf) in &mut crates_q {
        let p = sim_pos.interpolated(alpha);
        tf.translation = Vec3::new(p.x, 0.85 + (elapsed * 3.0 + p.x).sin() * 0.14, p.y);
        tf.rotation = Quat::from_rotation_y(elapsed * 1.6);
    }
}
