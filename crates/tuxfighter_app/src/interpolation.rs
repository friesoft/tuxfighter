use bevy::prelude::*;
use tuxfighter_sim::components::{
    CronGear, DefenderSentinel, EnemyBase, Gate, LaneObstacle, MatchState, PlayerLauncher,
    PowerUpCrate, SimConfig, SimPosition, SwarmUnit, Team, UnitKind,
};
use tuxfighter_sim::powerups::ActivePowerUps;

use crate::render::{LauncherCommanderVisual, SpawnPopAnim, TuxFlipper, TuxFoot};

/// Marker on visual root entities synchronized with `PlayerLauncher`.
#[derive(Component)]
pub struct LauncherVisual;

/// Smoothly interpolates simulation transforms and drives rich procedural 3D animations
/// every render frame (60 / 90 / 120 / 144 / 240+ FPS) using `Time<Fixed>::overstep_fraction()`.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn interpolate_battle_transforms(
    fixed_time: Res<Time<Fixed>>,
    real_time: Res<Time>,
    state: Res<State<MatchState>>,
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
            Without<DefenderSentinel>,
            Without<LauncherCommanderVisual>,
        ),
    >,
    mut commander_q: Query<
        &mut Transform,
        (
            With<LauncherCommanderVisual>,
            Without<LauncherVisual>,
            Without<SwarmUnit>,
            Without<Gate>,
            Without<LaneObstacle>,
            Without<PowerUpCrate>,
            Without<EnemyBase>,
            Without<CronGear>,
            Without<DefenderSentinel>,
        ),
    >,
    mut units_q: Query<(
        &SwarmUnit,
        &SimPosition,
        &mut Transform,
        Option<&mut SpawnPopAnim>,
    )>,
    mut defenders_q: Query<
        (&DefenderSentinel, &SimPosition, &mut Transform),
        (
            Without<SwarmUnit>,
            Without<Gate>,
            Without<LaneObstacle>,
            Without<PowerUpCrate>,
            Without<CronGear>,
            Without<LauncherVisual>,
            Without<LauncherCommanderVisual>,
        ),
    >,
    mut gates_q: Query<
        (&Gate, &SimPosition, &mut Transform),
        (
            Without<SwarmUnit>,
            Without<LaneObstacle>,
            Without<CronGear>,
            Without<DefenderSentinel>,
        ),
    >,
    mut obs_q: Query<
        (&SimPosition, &mut Transform),
        (
            With<LaneObstacle>,
            Without<SwarmUnit>,
            Without<CronGear>,
            Without<DefenderSentinel>,
        ),
    >,
    mut gears_q: Query<
        (&CronGear, &SimPosition, &mut Transform),
        (
            Without<SwarmUnit>,
            Without<Gate>,
            Without<LaneObstacle>,
            Without<DefenderSentinel>,
        ),
    >,
    mut crates_q: Query<
        (&SimPosition, &mut Transform),
        (
            With<PowerUpCrate>,
            Without<SwarmUnit>,
            Without<Gate>,
            Without<LaneObstacle>,
            Without<CronGear>,
            Without<DefenderSentinel>,
        ),
    >,
) {
    let alpha = fixed_time.overstep_fraction();
    let elapsed = real_time.elapsed_secs();
    let dt = real_time.delta_secs();
    let is_victory = *state.get() == MatchState::Victory;

    if let Ok(launcher) = launcher_q.single()
        && let Ok(mut tf) = launcher_vis_q.single_mut()
    {
        let x = launcher.previous_x + (launcher.x - launcher.previous_x) * alpha;
        let vx = (launcher.x - launcher.previous_x) * 4.5;
        let bank_roll = (-vx * 0.14).clamp(-0.24, 0.24);
        let bob = (elapsed * 4.5).sin() * 0.05;
        tf.translation = Vec3::new(x, 0.55 + bob, config.player_z + launcher.recoil * 0.35);
        tf.rotation = Quat::from_rotation_z(bank_roll);
        let scale_z = 1.0 - launcher.recoil * 0.14;
        let scale_xy = 1.0 + launcher.recoil * 0.08;
        tf.scale = Vec3::new(scale_xy, scale_xy, scale_z);

        // Animate Commander Cute Tux riding the Launcher (cheerful hop, firing tilt, victory dance!).
        if let Ok(mut ctf) = commander_q.single_mut() {
            if is_victory {
                let jump = (elapsed * 7.5).sin().abs() * 0.65;
                ctf.translation = Vec3::new(0.0, 1.05 + jump, 0.22);
                ctf.rotation = Quat::from_rotation_y(std::f32::consts::PI + elapsed * 4.2);
            } else {
                let cheer_bob = (elapsed * 6.0).sin().abs() * 0.07;
                let glance = (elapsed * 2.1).sin() * 0.16;
                ctf.translation = Vec3::new(0.0, 1.05 + cheer_bob, 0.22 + launcher.recoil * 0.08);
                ctf.rotation = Quat::from_rotation_y(std::f32::consts::PI - 0.32 + glance)
                    * Quat::from_rotation_x(-launcher.recoil * 0.18);
            }
        }
    }

    let giant_mult = if powerups.is_giant_swarm() { 1.28 } else { 1.0 };
    for (unit, sim_pos, mut tf, pop_opt) in &mut units_q {
        let p = sim_pos.interpolated(alpha);
        let hop_speed = unit.speed * 2.3;
        let stride = elapsed * hop_speed + unit.anim_phase;
        let hop = stride.sin().abs() * 0.18;
        let waddle_roll = stride.cos() * 0.16;
        // Lively penguin waddle yaw lets players catch flashes of Tux's bright orange bill & white belly!
        let waddle_yaw = if unit.team == Team::Friendly {
            stride.cos() * 0.34
        } else {
            0.0
        };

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
            _ => 1.04,
        };

        // Springy squash-and-stretch pop-in animation when newly fired or cloned through a gate!
        let mut pop_vec = Vec3::ONE;
        if let Some(mut pop) = pop_opt
            && pop.age < pop.duration
        {
            pop.age = (pop.age + dt).min(pop.duration);
            let t = (pop.age / pop.duration).clamp(0.0, 1.0);
            // Smooth elastic overshoot curve (0.2 -> 1.18 -> 1.0).
            let ease =
                1.0 - (1.0 - t).powi(3) + (t * std::f32::consts::PI).sin() * 0.22 * (1.0 - t);
            let squash = 1.0 + (t * std::f32::consts::TAU).sin() * 0.14 * (1.0 - t);
            pop_vec = Vec3::new(ease * squash, ease / squash.max(0.5), ease * squash);
        }

        let s = base_scale * strength_scale * team_boost;
        tf.translation = Vec3::new(p.x, 0.44 * s + hop, p.y);
        let yaw = if unit.team == Team::Friendly {
            waddle_yaw
        } else {
            std::f32::consts::PI
        };
        tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(waddle_roll);
        tf.scale = pop_vec * s;
    }

    // Animate Frontline Defender Tux Sentinels: sky drop-in bounce, guard bob, intercept lunge, recoil!
    for (defender, sim_pos, mut tf) in &mut defenders_q {
        let base_pos = sim_pos.current;
        let phase = (defender.slot_index as f32) * 1.15;

        // 1. Sky drop-in bounce when newly deployed onto the defense line.
        let (drop_y, squash_y, squash_xz) = if defender.deploy_timer > 0.0 {
            let frac = (defender.deploy_timer / 0.55).clamp(0.0, 1.0);
            if frac > 0.35 {
                let fall = ((frac - 0.35) / 0.65).powi(2);
                (fall * 3.8, 1.0 + fall * 0.25, 1.0 - fall * 0.14)
            } else {
                // Landing squash & rebound!
                let rebound = (frac / 0.35 * std::f32::consts::PI).sin();
                (0.0, 1.0 - rebound * 0.26, 1.0 + rebound * 0.22)
            }
        } else {
            (0.0, 1.0, 1.0)
        };

        // 2. Intercept lunge dash toward breaching enemy.
        let lunge_offset = if defender.lunge_timer > 0.0 {
            let frac = (defender.lunge_timer / 0.30).clamp(0.0, 1.0);
            let punch = (frac * std::f32::consts::PI).sin();
            let dir = (defender.lunge_target - base_pos).clamp_length_max(1.8);
            Vec3::new(dir.x * punch * 0.72, punch * 0.35, dir.y * punch * 0.72)
        } else {
            Vec3::ZERO
        };

        // 3. Shield-clash hit shake.
        let shake_x = if defender.hit_timer > 0.0 {
            (elapsed * 65.0 + phase).sin() * 0.16 * (defender.hit_timer / 0.28)
        } else {
            0.0
        };

        let guard_bob = (elapsed * 4.2 + phase).sin().abs() * 0.08;
        let scan_yaw = (elapsed * 1.9 + phase).sin() * 0.18;

        tf.translation = Vec3::new(
            base_pos.x + lunge_offset.x + shake_x,
            0.48 + guard_bob + drop_y + lunge_offset.y,
            base_pos.y + lunge_offset.z,
        );
        tf.rotation = Quat::from_rotation_y(scan_yaw);
        tf.scale = Vec3::new(squash_xz, squash_y, squash_xz);
    }

    for (gate, sim_pos, mut tf) in &mut gates_q {
        let p = sim_pos.interpolated(alpha);
        let pulse = 1.0 + gate.pulse_timer * 0.55;
        let width_pop = 1.0 + gate.pulse_timer * 0.12;
        tf.translation = Vec3::new(p.x, 1.05, p.y);
        tf.scale = Vec3::new(width_pop, pulse, 1.0);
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
        let bob = (elapsed * 3.6 + p.x).sin() * 0.16;
        let pulse = 1.0 + (elapsed * 5.0 + p.x).sin() * 0.05;
        tf.translation = Vec3::new(p.x, 0.88 + bob, p.y);
        tf.rotation = Quat::from_rotation_y(elapsed * 2.1);
        tf.scale = Vec3::splat(pulse);
    }
}

/// Animates every Cute Tux's flapping flippers and alternating kicking webbed penguin feet!
pub fn animate_character_limbs(
    time: Res<Time>,
    mut flippers_q: Query<(&TuxFlipper, &mut Transform), Without<TuxFoot>>,
    mut feet_q: Query<(&TuxFoot, &mut Transform), Without<TuxFlipper>>,
) {
    let t = time.elapsed_secs();
    for (flipper, mut tf) in &mut flippers_q {
        let flap = (t * 11.5 + flipper.phase).sin() * 0.36;
        tf.rotation = Quat::from_rotation_z(flipper.side * (0.56 + flap))
            * Quat::from_rotation_x(flap * 0.35);
        tf.translation.y = flipper.base_y + flap.abs() * 0.03;
    }
    for (foot, mut tf) in &mut feet_q {
        let kick = (t * 12.5
            + foot.phase
            + if foot.side > 0.0 {
                std::f32::consts::PI
            } else {
                0.0
            })
        .sin();
        tf.translation.z = foot.base_z + kick * 0.06;
        tf.rotation = Quat::from_rotation_y(-foot.side * 0.26) * Quat::from_rotation_x(kick * 0.28);
    }
}
