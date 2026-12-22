use bevy::prelude::*;

use crate::components::{
    LaneObstacle, MatchStats, PlayerInputState, PlayerLauncher, SimConfig, SimPosition,
    SimVelocity, SwarmUnit, Team,
};
use crate::heroes::HeroLoadout;
use crate::powerups::ActivePowerUps;
use crate::spatial_hash::SpatialHashGrid;

/// Moves the player's Cute Hero launcher and fires streams of friendly units while held.
#[allow(clippy::too_many_arguments)]
pub fn update_launcher(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    input: Res<PlayerInputState>,
    config: Res<SimConfig>,
    loadout: Res<HeroLoadout>,
    powerups: Res<ActivePowerUps>,
    mut launcher_q: Query<&mut PlayerLauncher>,
    units_q: Query<&SwarmUnit>,
    mut stats: ResMut<MatchStats>,
) {
    let dt = time.delta_secs();
    let Ok(mut launcher) = launcher_q.single_mut() else {
        return;
    };

    launcher.previous_x = launcher.x;
    launcher.recoil = (launcher.recoil - dt * 5.0).max(0.0);

    let max_x = config.lane_half_width - 0.9;
    if let Some(target_x) = input.pointer_target_x {
        let clamped = target_x.clamp(-max_x, max_x);
        let max_step = launcher.move_speed * 2.2 * dt;
        let delta = (clamped - launcher.x).clamp(-max_step, max_step);
        launcher.x = (launcher.x + delta).clamp(-max_x, max_x);
    } else if input.move_axis.abs() > 0.01 {
        launcher.x = (launcher.x + input.move_axis * launcher.move_speed * dt).clamp(-max_x, max_x);
    }

    launcher.fire_cooldown = (launcher.fire_cooldown - dt).max(0.0);
    if !input.firing || launcher.fire_cooldown > 0.0 {
        return;
    }

    let mods = loadout.modifiers();
    let effective_rate =
        launcher.base_fire_rate * mods.fire_rate_mult * powerups.fire_rate_multiplier();
    launcher.fire_cooldown = 1.0 / effective_rate.max(0.5);
    launcher.recoil = 0.45;
    launcher.ultimate_charge =
        (launcher.ultimate_charge + 3.2 * mods.charge_mult).min(launcher.ultimate_max);

    let friendly_count = units_q.iter().filter(|u| u.team == Team::Friendly).count();

    let offsets: &[f32] = if powerups.is_twin_stream() {
        &[-0.75, 0.75]
    } else {
        &[0.0]
    };

    let unit_kind = loadout.swarm_unit_kind();
    for (idx, &ox) in offsets.iter().enumerate() {
        if friendly_count + idx >= config.max_units_per_team {
            break;
        }
        let mut unit = SwarmUnit::spawn_stats(
            Team::Friendly,
            unit_kind,
            mods.spawn_hardened,
            (stats.friendly_spawned as f32 * 0.73) % std::f32::consts::TAU,
        );
        unit.speed *= mods.speed_mult;
        if powerups.is_giant_swarm() {
            unit.max_hp *= 1.35;
            unit.hp *= 1.35;
        }
        let speed = unit.speed;
        let spawn_x = (launcher.x + ox).clamp(-max_x, max_x);
        let spawn_pos = Vec2::new(spawn_x, config.player_z - 1.05);
        commands.spawn((
            unit,
            SimPosition::new(spawn_pos),
            SimVelocity(Vec2::new(0.0, -speed)),
        ));
        stats.friendly_spawned += 1;
    }
}

/// Oscillates sliding `iptables` firewall obstacles inside the lane.
pub fn update_obstacles(
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    mut obstacles_q: Query<(&LaneObstacle, &mut SimPosition)>,
) {
    let elapsed = time.elapsed_secs();
    for (obs, mut pos) in &mut obstacles_q {
        pos.snapshot();
        if obs.sway_amplitude > 0.0 {
            let max_x = (config.lane_half_width - obs.half_extents.x - 0.1).max(0.0);
            pos.current.x = (obs.origin_x
                + (elapsed * obs.sway_speed + obs.phase).sin() * obs.sway_amplitude)
                .clamp(-max_x, max_x);
        }
    }
}

/// Rebuilds the spatial hash grid and integrates crowd movement, soft separation, and obstacle collisions.
pub fn step_crowd_physics(
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    powerups: Res<ActivePowerUps>,
    mut grid: ResMut<SpatialHashGrid>,
    obstacles_q: Query<(&LaneObstacle, &SimPosition), Without<SwarmUnit>>,
    mut units_q: Query<(Entity, &SwarmUnit, &mut SimPosition, &mut SimVelocity)>,
) {
    let dt = time.delta_secs();
    let frozen_enemies = powerups.is_enemies_frozen();

    // Snapshot previous positions and populate spatial hash.
    grid.clear();
    let mut snapshot: Vec<(Entity, Vec2, Team, f32)> = Vec::with_capacity(units_q.iter().len());
    for (entity, unit, mut pos, _) in &mut units_q {
        pos.snapshot();
        grid.insert(entity, pos.current);
        snapshot.push((entity, pos.current, unit.team, unit.radius));
    }

    // Build quick lookup map via Entity index slice or HashMap-free direct query via get().
    // Compute soft separation vectors from the 3x3 spatial hash neighborhood.
    let mut sep_forces: Vec<(Entity, Vec2)> = Vec::with_capacity(snapshot.len());
    for &(entity, my_pos, my_team, my_radius) in &snapshot {
        let mut push = Vec2::ZERO;
        grid.query_neighbors(my_pos, |other| {
            if other == entity {
                return;
            }
            if let Ok((_, other_unit, other_pos, _)) = units_q.get(other) {
                let delta = my_pos - other_pos.current;
                let dist_sq = delta.length_squared();
                let min_dist = (my_radius + other_unit.radius) * 0.96;
                if dist_sq < min_dist * min_dist && dist_sq > 1e-6 {
                    let dist = dist_sq.sqrt();
                    let overlap = min_dist - dist;
                    let weight = if other_unit.team == my_team { 5.2 } else { 2.4 };
                    push += (delta / dist) * overlap * weight;
                }
            }
        });
        sep_forces.push((entity, push));
    }

    let obstacles: Vec<(Vec2, Vec2)> = obstacles_q
        .iter()
        .map(|(obs, pos)| (pos.current, obs.half_extents))
        .collect();

    for (entity, sep) in sep_forces {
        let Ok((_, unit, mut pos, mut vel)) = units_q.get_mut(entity) else {
            continue;
        };

        let forward_y = if unit.team == Team::Friendly {
            -unit.speed
        } else if frozen_enemies {
            0.0
        } else {
            unit.speed
        };

        // Slight inward pull toward center near enemy base so swarms converge on the monolith.
        let funnel_x = if unit.team == Team::Friendly && pos.current.y < config.enemy_base_z + 5.5 {
            -pos.current.x * 1.1
        } else {
            0.0
        };

        let desired_vel = Vec2::new(funnel_x + sep.x, forward_y + sep.y);
        vel.0 = vel.0.lerp(desired_vel, (dt * 10.0).min(1.0));
        pos.current += vel.0 * dt;

        // Analytical circle-vs-AABB resolution against lane obstacles.
        for &(obs_center, half) in &obstacles {
            let closest = Vec2::new(
                pos.current
                    .x
                    .clamp(obs_center.x - half.x, obs_center.x + half.x),
                pos.current
                    .y
                    .clamp(obs_center.y - half.y, obs_center.y + half.y),
            );
            let diff = pos.current - closest;
            let dist_sq = diff.length_squared();
            if dist_sq < unit.radius * unit.radius {
                if dist_sq > 1e-6 {
                    let dist = dist_sq.sqrt();
                    pos.current += (diff / dist) * (unit.radius - dist);
                } else {
                    // Push sideways out of obstacle center.
                    let sign = if pos.current.x >= obs_center.x {
                        1.0
                    } else {
                        -1.0
                    };
                    pos.current.x = obs_center.x + sign * (half.x + unit.radius);
                }
            }
        }

        // Clamp within lane walls.
        let limit_x = config.lane_half_width - unit.radius;
        pos.current.x = pos.current.x.clamp(-limit_x, limit_x);
        pos.current.y = pos
            .current
            .y
            .clamp(config.enemy_base_z - 0.5, config.player_z + 1.5);
    }
}
