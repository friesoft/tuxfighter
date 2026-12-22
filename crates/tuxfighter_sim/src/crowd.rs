use bevy::prelude::*;

use crate::components::{
    CronGear, LaneObstacle, MatchStats, PlayerInputState, PlayerLauncher, RepositoryUpgrades,
    SimConfig, SimFeedback, SimPosition, SimVelocity, SpeedPad, SwarmUnit, Team,
};
use crate::endless::{EndlessRunState, KernelModule, StageMutator};
use crate::heroes::HeroLoadout;
use crate::powerups::ActivePowerUps;
use crate::seasons::ActiveSeason;
use crate::spatial_hash::SpatialHashGrid;

/// Moves the player's Cute Hero launcher and fires streams of friendly units while held.
#[allow(clippy::too_many_arguments)]
pub fn update_launcher(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    input: Res<PlayerInputState>,
    config: Res<SimConfig>,
    loadout: Res<HeroLoadout>,
    upgrades: Res<RepositoryUpgrades>,
    powerups: Res<ActivePowerUps>,
    endless: Res<EndlessRunState>,
    season: Res<ActiveSeason>,
    mut launcher_q: Query<&mut PlayerLauncher>,
    units_q: Query<&SwarmUnit>,
    mut stats: ResMut<MatchStats>,
    mut feedback: MessageWriter<SimFeedback>,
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
    let season_mods = season.modifiers();
    let effective_rate = launcher.base_fire_rate
        * upgrades.fire_rate_mult()
        * mods.fire_rate_mult
        * powerups.fire_rate_multiplier()
        * endless.fire_rate_mult();
    launcher.fire_cooldown = 1.0 / effective_rate.max(0.5);
    launcher.recoil = 0.45;
    launcher.ultimate_charge = (launcher.ultimate_charge
        + 3.2 * mods.charge_mult * endless.charge_mult() * season_mods.charge_mult)
        .min(launcher.ultimate_max);

    let friendly_count = units_q.iter().filter(|u| u.team == Team::Friendly).count();

    let base_offsets = upgrades.selected_launcher.volley_offsets();
    let extra_fork = endless.extra_volley_projectiles();
    let mut spawn_offsets: Vec<f32> = Vec::with_capacity(base_offsets.len() * 2 + extra_fork);
    if powerups.is_twin_stream() {
        for &ox in base_offsets {
            spawn_offsets.push(ox - 0.55);
            spawn_offsets.push(ox + 0.55);
        }
    } else {
        spawn_offsets.extend_from_slice(base_offsets);
    }
    for i in 0..extra_fork {
        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
        spawn_offsets.push(sign * (0.48 + (i as f32) * 0.24));
    }

    let unit_kind = loadout.swarm_unit_kind();
    let hp_mult = upgrades.unit_hp_mult() * endless.hp_mult();
    let dps_mult = endless.dps_mult();
    let speed_mult = mods.speed_mult * endless.speed_mult();
    let hot_livepatch = endless.module_count(KernelModule::LivepatchKernel) > 0;
    let mut fired_any = false;

    for (idx, ox) in spawn_offsets.into_iter().enumerate() {
        if friendly_count + idx >= config.max_units_per_team {
            break;
        }
        let hardened = mods.spawn_hardened
            || (hot_livepatch && (stats.friendly_spawned + 1).is_multiple_of(3));
        let mut unit = SwarmUnit::spawn_stats(
            Team::Friendly,
            unit_kind,
            hardened,
            (stats.friendly_spawned as f32 * 0.73) % std::f32::consts::TAU,
        );
        unit.speed *= speed_mult;
        unit.max_hp *= hp_mult;
        unit.hp *= hp_mult;
        unit.dps *= dps_mult;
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
        fired_any = true;
    }

    if fired_any {
        feedback.write(SimFeedback::UnitFired {
            pos: Vec2::new(launcher.x, config.player_z - 1.05),
        });
    }
}

/// Oscillates sliding `iptables` firewall obstacles and spins `cron` gears inside the lane.
pub fn update_obstacles(
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    mut obstacles_q: Query<(&LaneObstacle, &mut SimPosition)>,
    mut gears_q: Query<&mut CronGear>,
) {
    let elapsed = time.elapsed_secs();
    let dt = time.delta_secs();
    for (obs, mut pos) in &mut obstacles_q {
        pos.snapshot();
        if obs.sway_amplitude > 0.0 {
            let max_x = (config.lane_half_width - obs.half_extents.x - 0.1).max(0.0);
            pos.current.x = (obs.origin_x
                + (elapsed * obs.sway_speed + obs.phase).sin() * obs.sway_amplitude)
                .clamp(-max_x, max_x);
        }
    }
    for mut gear in &mut gears_q {
        gear.angle = (gear.angle + gear.spin_speed * dt) % std::f32::consts::TAU;
    }
}

/// Rebuilds the spatial hash grid and integrates crowd movement, soft separation, `-O3` speed pads,
/// rotating `cron` gears, and analytical `iptables` obstacle collisions.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn step_crowd_physics(
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    powerups: Res<ActivePowerUps>,
    endless: Res<EndlessRunState>,
    mut grid: ResMut<SpatialHashGrid>,
    obstacles_q: Query<(&LaneObstacle, &SimPosition), Without<SwarmUnit>>,
    gears_q: Query<(&CronGear, &SimPosition), (Without<SwarmUnit>, Without<LaneObstacle>)>,
    pads_q: Query<
        (&SpeedPad, &SimPosition),
        (Without<SwarmUnit>, Without<LaneObstacle>, Without<CronGear>),
    >,
    mut units_q: Query<(Entity, &mut SwarmUnit, &mut SimPosition, &mut SimVelocity)>,
) {
    let dt = time.delta_secs();
    let frozen_enemies = powerups.is_enemies_frozen();
    let enemy_overclock_mult = if endless.has_mutator(StageMutator::Overclock) {
        1.22
    } else {
        1.0
    };
    let pad_boost_duration = if endless.module_count(KernelModule::ZeroCopyCache) > 0 {
        3.2
    } else {
        1.6
    };

    grid.clear();
    let mut snapshot: Vec<(Entity, Vec2, Team, f32)> = Vec::with_capacity(units_q.iter().len());
    for (entity, mut unit, mut pos, _) in &mut units_q {
        pos.snapshot();
        unit.speed_boost_timer = (unit.speed_boost_timer - dt).max(0.0);
        grid.insert(entity, pos.current);
        snapshot.push((entity, pos.current, unit.team, unit.radius));
    }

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
    let gears: Vec<(Vec2, f32, f32)> = gears_q
        .iter()
        .map(|(g, pos)| (pos.current, g.radius, g.spin_speed))
        .collect();
    let pads: Vec<(Vec2, Vec2, f32)> = pads_q
        .iter()
        .map(|(p, pos)| (pos.current, p.half_extents, p.boost_mult))
        .collect();

    for (entity, sep) in sep_forces {
        let Ok((_, mut unit, mut pos, mut vel)) = units_q.get_mut(entity) else {
            continue;
        };

        // Check `-O3` speed pad overlap for friendly units.
        let mut speed_mult: f32 = if unit.speed_boost_timer > 0.0 {
            1.45
        } else {
            1.0
        };
        if unit.team == Team::Friendly {
            for &(pad_center, pad_half, boost) in &pads {
                if (pos.current.x - pad_center.x).abs() <= pad_half.x
                    && (pos.current.y - pad_center.y).abs() <= pad_half.y
                {
                    unit.speed_boost_timer = pad_boost_duration;
                    speed_mult = speed_mult.max(boost);
                }
            }
        }

        let forward_y = if unit.team == Team::Friendly {
            -unit.speed * speed_mult
        } else if frozen_enemies {
            0.0
        } else {
            unit.speed * enemy_overclock_mult
        };

        let funnel_x = if unit.team == Team::Friendly && pos.current.y < config.enemy_base_z + 5.5 {
            -pos.current.x * 1.1
        } else {
            0.0
        };

        let desired_vel = Vec2::new(funnel_x + sep.x, forward_y + sep.y);
        vel.0 = vel.0.lerp(desired_vel, (dt * 10.0).min(1.0));
        pos.current += vel.0 * dt;

        // Rotating `cron` gear radial + tangential deflection.
        for &(gear_center, gear_r, spin_speed) in &gears {
            let diff = pos.current - gear_center;
            let dist_sq = diff.length_squared();
            let min_r = gear_r + unit.radius;
            if dist_sq < min_r * min_r {
                let normal = if dist_sq > 1e-6 {
                    diff / dist_sq.sqrt()
                } else {
                    Vec2::X
                };
                pos.current = gear_center + normal * min_r;
                let tangent = Vec2::new(-normal.y, normal.x) * spin_speed.signum();
                vel.0 += normal * 3.5 + tangent * 4.5;
            }
        }

        // Analytical circle-vs-AABB resolution against `iptables` obstacles.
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
                    let sign = if pos.current.x >= obs_center.x {
                        1.0
                    } else {
                        -1.0
                    };
                    pos.current.x = obs_center.x + sign * (half.x + unit.radius);
                }
            }
        }

        let limit_x = config.lane_half_width - unit.radius;
        pos.current.x = pos.current.x.clamp(-limit_x, limit_x);
        pos.current.y = pos
            .current
            .y
            .clamp(config.enemy_base_z - 0.5, config.player_z + 1.5);
    }
}
