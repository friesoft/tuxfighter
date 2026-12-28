use bevy::prelude::*;

use crate::components::{
    CronGear, DefenderSentinel, DefenseGarrison, ExplosiveBarrel, GoldenLootBug, LaneObstacle,
    MatchStats, PlayerInputState, PlayerLauncher, Projectile, RepositoryUpgrades, RollingBomb,
    RunPerkKind, RunPerks, SimConfig, SimFeedback, SimPosition, SimVelocity, SpeedPad, SwarmUnit,
    Team,
};
use crate::endless::{EndlessRunState, KernelModule, StageMutator};
use crate::heroes::HeroLoadout;
use crate::powerups::ActivePowerUps;
use crate::seasons::ActiveSeason;
use crate::spatial_hash::SpatialHashGrid;

/// Logarithmic diminishing-returns DPS scaling so large squads feel rewarding without melting bosses.
pub fn squad_dps_multiplier(active_count: usize) -> f32 {
    1.0 + (active_count.max(1) as f32).ln() * 0.55
}

/// Moves the unified Cute Tux Squad left/right across the vertical scrolling highway, keeps the
/// visible Tux Squad formation smoothly packed around `launcher.x`, and auto-fires glowing plasma
/// munition bolts (`Projectile`) straight up the lane.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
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
    mut perks: ResMut<RunPerks>,
    mut garrison: ResMut<DefenseGarrison>,
    mut launcher_q: Query<&mut PlayerLauncher>,
    mut squad_q: Query<(Entity, &mut DefenderSentinel, &mut SimPosition)>,
    existing_bolts_q: Query<(), With<Projectile>>,
    mut stats: ResMut<MatchStats>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = time.delta_secs();
    garrison.hardened_timer = (garrison.hardened_timer - dt).max(0.0);

    let Ok(mut launcher) = launcher_q.single_mut() else {
        return;
    };

    launcher.previous_x = launcher.x;
    launcher.recoil = (launcher.recoil - dt * 6.0).max(0.0);

    let max_x = (config.lane_half_width - 0.55).max(2.0);
    let move_mult = powerups.move_speed_multiplier();
    if let Some(target_x) = input.pointer_target_x {
        let clamped = target_x.clamp(-max_x, max_x);
        let max_step = launcher.move_speed * move_mult * 2.5 * dt;
        let delta = (clamped - launcher.x).clamp(-max_step, max_step);
        launcher.x = (launcher.x + delta).clamp(-max_x, max_x);
    } else if input.move_axis.abs() > 0.01 {
        launcher.x = (launcher.x + input.move_axis * launcher.move_speed * move_mult * dt)
            .clamp(-max_x, max_x);
    }

    // Keep the visible 3D Tux Squad entities synced to `garrison.active_count` (up to 24 visible)
    // and smoothly marching in formation around `(launcher.x, config.player_z - 0.85)`!
    let target_visible = garrison.active_count.min(garrison.max_visible_squad);
    let mut existing: Vec<(Entity, usize)> =
        squad_q.iter().map(|(e, d, _)| (e, d.slot_index)).collect();
    existing.sort_by_key(|&(_, slot)| slot);

    if existing.len() > target_visible {
        for &(ent, _) in existing.iter().skip(target_visible) {
            commands.entity(ent).despawn();
        }
    } else if existing.len() < target_visible {
        let mut occupied = vec![false; garrison.max_visible_squad];
        for &(_, slot) in &existing {
            if slot < occupied.len() {
                occupied[slot] = true;
            }
        }
        let needed = target_visible - existing.len();
        for _ in 0..needed {
            if let Some(slot) =
                DefenseGarrison::pick_open_slot(&occupied, garrison.max_visible_squad)
            {
                occupied[slot] = true;
                let off = DefenseGarrison::formation_offset(slot, target_visible);
                let px = (launcher.x + off.x).clamp(
                    -(config.lane_half_width - 0.6),
                    config.lane_half_width - 0.6,
                );
                let pz = config.player_z - 0.85 + off.y;
                commands.spawn((
                    DefenderSentinel::new(slot, true),
                    SimPosition::new(Vec2::new(px, pz)),
                ));
            }
        }
    }

    // Smoothly move every Tux Squad member with the player's steered squad center,
    // using a subtle rank-lagged follow curve so rear ranks trail organically.
    let active_vis = target_visible.max(1);
    for (_, mut member, mut pos) in &mut squad_q {
        pos.snapshot();
        member.deploy_timer = (member.deploy_timer - dt).max(0.0);
        member.lunge_timer = (member.lunge_timer - dt).max(0.0);
        member.hit_timer = (member.hit_timer - dt).max(0.0);
        member.fire_recoil = (member.fire_recoil - dt * 5.5).max(0.0);

        let slot = member.slot_index % active_vis;
        let off = DefenseGarrison::formation_offset(slot, active_vis);
        let desired = Vec2::new(
            (launcher.x + off.x).clamp(
                -(config.lane_half_width - 0.55),
                config.lane_half_width - 0.55,
            ),
            config.player_z - 0.85 + off.y,
        );
        let follow_rate = (16.5 - (slot as f32) * 0.30).clamp(9.0, 16.5);
        pos.current = pos.current.lerp(desired, (dt * follow_rate).min(1.0));
    }

    stats.peak_friendly_swarm = stats.peak_friendly_swarm.max(garrison.active_count as u32);

    // Auto-fire weapon bolts continuously while playing (>= 1 Tux alive)!
    launcher.fire_cooldown = (launcher.fire_cooldown - dt).max(0.0);
    if garrison.active_count == 0 || launcher.fire_cooldown > 0.0 {
        return;
    }

    let weapon = garrison.weapon;
    let mods = loadout.modifiers();
    let season_mods = season.modifiers();
    let effective_rate = launcher.base_fire_rate
        * 0.78
        * weapon.fire_rate_mult()
        * upgrades.fire_rate_mult()
        * mods.fire_rate_mult
        * powerups.fire_rate_multiplier()
        * perks.fire_rate_mult()
        * endless.fire_rate_mult();
    launcher.fire_cooldown = 1.0 / effective_rate.max(0.6);
    launcher.recoil = 0.35;
    launcher.ultimate_charge = (launcher.ultimate_charge
        + 2.2
            * mods.charge_mult
            * upgrades.charge_rate_mult()
            * endless.charge_mult()
            * season_mods.charge_mult
            * perks.ultimate_charge_mult())
    .min(launcher.ultimate_max);

    // Compute parallel bolt stream offsets from launcher + squad size + active power-ups.
    let base_offsets = upgrades.selected_launcher.volley_offsets();
    let extra_fork = endless.extra_volley_projectiles();
    let squad_bonus_streams = if garrison.active_count >= 24 {
        2
    } else if garrison.active_count >= 12 {
        1
    } else {
        0
    };

    let mut spawn_offsets: Vec<(f32, f32)> =
        Vec::with_capacity(base_offsets.len() + extra_fork + 3);
    for &ox in base_offsets {
        spawn_offsets.push((ox, 1.0));
    }
    if powerups.is_twin_stream() {
        spawn_offsets.push((0.58, 0.70));
    }
    for i in 0..(extra_fork + squad_bonus_streams) {
        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
        spawn_offsets.push((sign * (0.62 + (i as f32) * 0.28), 0.85));
    }

    // Bolt damage scales with equipped mid-run WeaponKind, diminishing-returns squad size, and RunPerks!
    perks.shot_counter = perks.shot_counter.wrapping_add(1);
    let crit_stacks = perks.count(RunPerkKind::ExplosiveCrits);
    let is_explosive_crit = crit_stacks > 0 && perks.shot_counter.is_multiple_of(4);
    let bounces_left = (perks.count(RunPerkKind::RicochetShots) as u8).min(3);
    let cryo = perks.count(RunPerkKind::CryoRounds) > 0;
    let chain_lightning = perks.count(RunPerkKind::ChainLightning) > 0;
    let overdrive_rainbow = powerups.is_overdrive();

    let squad_dmg_mult = squad_dps_multiplier(garrison.active_count);
    let giant = powerups.is_giant_swarm() || perks.count(RunPerkKind::GiantTuxSquad) > 0;
    let bolt_damage = 11.0
        * weapon.damage_mult()
        * squad_dmg_mult
        * upgrades.unit_hp_mult()
        * perks.damage_mult()
        * endless.dps_mult()
        * if giant { 1.25 } else { 1.0 }
        * if is_explosive_crit {
            1.40 + (crit_stacks as f32 - 1.0) * 0.20
        } else {
            1.0
        };
    let bolt_speed = match weapon {
        crate::components::WeaponKind::GccRailgun => 42.0,
        crate::components::WeaponKind::RmRfPlasma => 26.0,
        _ => 32.0,
    } * mods.speed_mult.clamp(0.9, 1.35)
        * upgrades.bolt_speed_mult()
        * perks.bolt_speed_mult();
    let bolt_radius = match weapon {
        crate::components::WeaponKind::RmRfPlasma => 0.48,
        crate::components::WeaponKind::GccRailgun => 0.34,
        crate::components::WeaponKind::PingPistol => 0.22,
        _ => 0.28,
    } * if giant { 1.26 } else { 1.0 };
    let hot_livepatch = endless.module_count(KernelModule::LivepatchKernel) > 0;
    let hardened = mods.spawn_hardened
        || garrison.hardened_timer > 0.0
        || (hot_livepatch && (stats.friendly_spawned + 1).is_multiple_of(3));
    let ferris_bolt = matches!(loadout.primary, crate::components::HeroId::Ferris);
    let spread_vxs = weapon.spread_vx();
    let pierce_left = weapon.pierce_count() + upgrades.extra_pierce() + perks.extra_pierce();
    let mut splash_radius = weapon.splash_radius();
    if is_explosive_crit {
        splash_radius = splash_radius.max(2.45);
    }

    let mut squad_members: Vec<(Entity, usize, Vec2)> = squad_q
        .iter()
        .map(|(ent, member, pos)| (ent, member.slot_index, pos.current))
        .collect();
    squad_members.sort_by_key(|&(_, slot, _)| slot);

    let active_bolts = existing_bolts_q.iter().len();
    let (active_spread, spread_dmg_mult): (&[f32], f32) = if active_bolts >= 44 {
        (&[0.0], spread_vxs.len().max(1) as f32)
    } else {
        (spread_vxs, 1.0)
    };

    let mut fired_any = false;
    if !squad_members.is_empty() {
        let total_dmg_weight: f32 = spawn_offsets.iter().map(|(_, m)| *m).sum();
        let mut visual_streams = if squad_members.len() >= 12 {
            spawn_offsets.len().max(3)
        } else if squad_members.len() >= 3 {
            spawn_offsets.len().max(2)
        } else {
            spawn_offsets.len()
        };
        if active_bolts >= 44 {
            visual_streams = 1;
        } else if active_bolts >= 28 {
            visual_streams = visual_streams.min(2);
        }
        let split_dmg_scale = (total_dmg_weight / visual_streams.max(1) as f32) * spread_dmg_mult;
        let stride = (squad_members.len() / visual_streams.max(1)).max(1);
        let mut fired_positions: Vec<Vec2> = Vec::with_capacity(visual_streams.min(4));

        for stream_idx in 0..visual_streams {
            let shooter_idx =
                (perks.shot_counter as usize + stream_idx * stride) % squad_members.len();
            let (shooter_ent, _, shooter_pos) = squad_members[shooter_idx];
            let spawn_x = shooter_pos.x.clamp(
                -(config.lane_half_width - 0.35),
                config.lane_half_width - 0.35,
            );
            let spawn_pos = Vec2::new(spawn_x, shooter_pos.y - 0.65);
            if let Ok((_, mut member, _)) = squad_q.get_mut(shooter_ent) {
                member.fire_recoil = 0.24;
            }
            for &vx in active_spread {
                commands.spawn((
                    Projectile {
                        weapon,
                        damage: bolt_damage * split_dmg_scale,
                        radius: bolt_radius,
                        speed: bolt_speed,
                        hardened,
                        memory_safe: mods.memory_safe || ferris_bolt,
                        giant,
                        ferris_bolt,
                        pierce_left,
                        splash_radius,
                        hit_entities: Vec::new(),
                        lifetime: 1.5,
                        from_teamup: false,
                        bounces_left,
                        cryo,
                        chain_lightning,
                        overdrive_rainbow,
                        overclocked: false,
                    },
                    SimPosition::new(spawn_pos),
                    SimVelocity(Vec2::new(vx, -bolt_speed)),
                ));
                stats.friendly_spawned += 1;
                fired_any = true;
            }
            if fired_positions.len() < 4 {
                fired_positions.push(spawn_pos);
            }
        }
        if fired_any {
            for pos in fired_positions {
                feedback.write(SimFeedback::UnitFired { pos, weapon });
            }
        }
    } else {
        let total_dmg_weight: f32 = spawn_offsets.iter().map(|(_, m)| *m).sum();
        let active_offsets: Vec<(f32, f32)> = if active_bolts >= 44 {
            vec![(0.0, total_dmg_weight)]
        } else if active_bolts >= 28 && spawn_offsets.len() > 2 {
            let half = total_dmg_weight * 0.5;
            vec![(-0.35, half), (0.35, half)]
        } else {
            spawn_offsets
        };
        for (ox, stream_dmg_mult) in active_offsets {
            let spawn_x = (launcher.x + ox).clamp(
                -(config.lane_half_width - 0.4),
                config.lane_half_width - 0.4,
            );
            let spawn_pos = Vec2::new(spawn_x, config.player_z - 1.55);
            for &vx in active_spread {
                commands.spawn((
                    Projectile {
                        weapon,
                        damage: bolt_damage * stream_dmg_mult * spread_dmg_mult,
                        radius: bolt_radius,
                        speed: bolt_speed,
                        hardened,
                        memory_safe: mods.memory_safe || ferris_bolt,
                        giant,
                        ferris_bolt,
                        pierce_left,
                        splash_radius,
                        hit_entities: Vec::new(),
                        lifetime: 1.5,
                        from_teamup: false,
                        bounces_left,
                        cryo,
                        chain_lightning,
                        overdrive_rainbow,
                        overclocked: false,
                    },
                    SimPosition::new(spawn_pos),
                    SimVelocity(Vec2::new(vx, -bolt_speed)),
                ));
                stats.friendly_spawned += 1;
                fired_any = true;
            }
        }
        if fired_any {
            feedback.write(SimFeedback::UnitFired {
                pos: Vec2::new(launcher.x, config.player_z - 1.55),
                weapon,
            });
        }
    }
}

/// Oscillates sliding `iptables` firewall obstacles and spins `cron` gears inside the lane.
pub fn update_obstacles(
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    mut obstacles_q: Query<(&mut LaneObstacle, &mut SimPosition)>,
    mut gears_q: Query<&mut CronGear>,
) {
    let elapsed = time.elapsed_secs();
    let dt = time.delta_secs();
    for (mut obs, mut pos) in &mut obstacles_q {
        pos.snapshot();
        obs.hit_timer = (obs.hit_timer - dt).max(0.0);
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

/// Scrolls Explosive Barrels, zig-zags the Golden Loot Bug, rolls Boss Bombs, and ticks Orbiting
/// Mini-Drone zaps for the `OrbitDrones` perk!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_arena_hazards_and_drones(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    mut perks: ResMut<RunPerks>,
    launcher_q: Query<&PlayerLauncher>,
    mut barrels_q: Query<
        (Entity, &mut ExplosiveBarrel, &mut SimPosition),
        (
            Without<GoldenLootBug>,
            Without<RollingBomb>,
            Without<SwarmUnit>,
        ),
    >,
    mut bugs_q: Query<
        (Entity, &mut GoldenLootBug, &mut SimPosition),
        (
            Without<ExplosiveBarrel>,
            Without<RollingBomb>,
            Without<SwarmUnit>,
        ),
    >,
    mut bombs_q: Query<
        (Entity, &RollingBomb, &mut SimPosition),
        (
            Without<ExplosiveBarrel>,
            Without<GoldenLootBug>,
            Without<SwarmUnit>,
        ),
    >,
    mut units_q: Query<
        (&mut SwarmUnit, &SimPosition),
        (
            Without<ExplosiveBarrel>,
            Without<GoldenLootBug>,
            Without<RollingBomb>,
        ),
    >,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = time.delta_secs();
    let max_x = config.lane_half_width - 0.9;

    for (ent, mut barrel, mut pos) in &mut barrels_q {
        pos.snapshot();
        barrel.hit_timer = (barrel.hit_timer - dt).max(0.0);
        pos.current.y += 1.65 * dt;
        if pos.current.y > config.player_z + 2.0 {
            commands.entity(ent).despawn();
        }
    }

    for (ent, mut bug, mut pos) in &mut bugs_q {
        pos.snapshot();
        bug.hit_timer = (bug.hit_timer - dt).max(0.0);
        bug.ttl -= dt;
        pos.current.x += bug.dir_x * 4.8 * dt;
        if pos.current.x.abs() >= max_x {
            pos.current.x = pos.current.x.clamp(-max_x, max_x);
            bug.dir_x = -bug.dir_x;
        }
        pos.current.y += 1.25 * dt;
        if bug.ttl <= 0.0 || pos.current.y > config.player_z + 1.5 {
            commands.entity(ent).despawn();
        }
    }

    for (ent, bomb, mut pos) in &mut bombs_q {
        pos.snapshot();
        pos.current.y += bomb.speed * dt;
        if pos.current.y > config.player_z + 2.5 {
            commands.entity(ent).despawn();
        }
    }

    let drone_count = perks.drone_count();
    if drone_count > 0 {
        perks.orbit_angle = (perks.orbit_angle + dt * 3.1) % std::f32::consts::TAU;
        perks.drone_zap_timer -= dt;
        if perks.drone_zap_timer <= 0.0 {
            perks.drone_zap_timer = 0.62;
            let squad_pos = launcher_q
                .single()
                .map(|l| Vec2::new(l.x, config.player_z - 0.9))
                .unwrap_or(Vec2::new(0.0, config.player_z - 0.9));
            let mut zapped = 0_usize;
            for (mut unit, upos) in &mut units_q {
                if unit.team != Team::Enemy || unit.hp <= 0.0 {
                    continue;
                }
                if upos.current.distance_squared(squad_pos) <= 12.5 * 12.5 {
                    unit.hp -= 16.0;
                    feedback.write(SimFeedback::ProjectileHit {
                        pos: upos.current,
                        positive: true,
                    });
                    zapped += 1;
                    if zapped >= drone_count.min(3) {
                        break;
                    }
                }
            }
        }
    }
}

/// Advances plasma munition bolts (`Projectile`) and steps enemy + champion crowd movement,
/// separation, speed pads, rotating `cron` gears, and `iptables` obstacles.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn step_crowd_physics(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    upgrades: Res<RepositoryUpgrades>,
    powerups: Res<ActivePowerUps>,
    endless: Res<EndlessRunState>,
    mut grid: ResMut<SpatialHashGrid>,
    launcher_q: Query<&PlayerLauncher>,
    obstacles_q: Query<(&LaneObstacle, &SimPosition), (Without<SwarmUnit>, Without<Projectile>)>,
    gears_q: Query<
        (&CronGear, &SimPosition),
        (
            Without<SwarmUnit>,
            Without<LaneObstacle>,
            Without<Projectile>,
        ),
    >,
    pads_q: Query<
        (&SpeedPad, &SimPosition),
        (
            Without<SwarmUnit>,
            Without<LaneObstacle>,
            Without<CronGear>,
            Without<Projectile>,
        ),
    >,
    mut projectiles_q: Query<
        (Entity, &mut Projectile, &mut SimPosition, &mut SimVelocity),
        Without<SwarmUnit>,
    >,
    mut units_q: Query<(Entity, &mut SwarmUnit, &mut SimPosition, &mut SimVelocity)>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = time.delta_secs();
    let player_x = launcher_q.single().map(|l| l.x).unwrap_or(0.0);

    let pads: Vec<(Vec2, Vec2, f32)> = pads_q
        .iter()
        .map(|(p, pos)| (pos.current, p.half_extents, p.boost_mult))
        .collect();

    // 1. Advance plasma munition bolts cleanly up the lane (-Z) & overclock shots crossing `-O3` arrow pads!
    for (ent, mut bolt, mut pos, mut vel) in &mut projectiles_q {
        pos.snapshot();
        pos.current += vel.0 * dt;
        if !bolt.overclocked {
            for &(pad_center, pad_half, boost) in &pads {
                if (pos.current.x - pad_center.x).abs() <= pad_half.x + 0.25
                    && (pos.current.y - pad_center.y).abs() <= pad_half.y + 0.35
                {
                    bolt.overclocked = true;
                    vel.0 *= boost.clamp(1.40, 1.75);
                    bolt.speed = vel.0.length();
                    bolt.damage *= 1.50;
                    bolt.pierce_left = bolt.pierce_left.saturating_add(1);
                    bolt.overdrive_rainbow = true;
                    bolt.radius *= 1.18;
                    feedback.write(SimFeedback::BoltOverclocked { pos: pos.current });
                    break;
                }
            }
        }
        bolt.lifetime -= dt;
        if bolt.lifetime <= 0.0 || pos.current.y < config.enemy_base_z - 3.5 {
            commands.entity(ent).despawn();
        }
    }

    let frozen_enemies = powerups.is_enemies_frozen();
    let enemy_overclock_mult = (if endless.has_mutator(StageMutator::Overclock) {
        1.22
    } else {
        1.0
    }) * upgrades.enemy_speed_mult();
    let pad_boost_duration = if endless.module_count(KernelModule::ZeroCopyCache) > 0 {
        3.2
    } else {
        1.6
    };

    grid.clear();
    let mut snapshot: Vec<(Entity, Vec2, Team, f32)> = Vec::with_capacity(units_q.iter().len());
    let mut enemy_positions: Vec<Vec2> = Vec::new();
    for (entity, mut unit, mut pos, _) in &mut units_q {
        pos.snapshot();
        unit.speed_boost_timer = (unit.speed_boost_timer - dt).max(0.0);
        unit.attack_anim_timer = (unit.attack_anim_timer - dt).max(0.0);
        unit.chill_timer = (unit.chill_timer - dt).max(0.0);
        unit.hit_flash_timer = (unit.hit_flash_timer - dt).max(0.0);
        if unit.lifetime > 0.0 {
            unit.lifetime -= dt;
            if unit.lifetime <= 0.0 {
                unit.hp = 0.0;
            }
        }
        grid.insert(entity, pos.current);
        snapshot.push((entity, pos.current, unit.team, unit.radius));
        if unit.team == Team::Enemy && unit.hp > 0.0 {
            enemy_positions.push(pos.current);
        }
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

    for (entity, sep) in sep_forces {
        let Ok((_, mut unit, mut pos, mut vel)) = units_q.get_mut(entity) else {
            continue;
        };

        let mut speed_mult: f32 = if unit.speed_boost_timer > 0.0 {
            1.45
        } else {
            1.0
        };
        if unit.team == Team::Enemy && unit.chill_timer > 0.0 {
            speed_mult *= 0.50;
        }
        if unit.team == Team::Friendly {
            for &(pad_center, pad_half, boost) in &pads {
                if (pos.current.x - pad_center.x).abs() <= pad_half.x
                    && (pos.current.y - pad_center.y).abs() <= pad_half.y
                {
                    unit.speed_boost_timer = pad_boost_duration;
                    speed_mult = speed_mult.max(boost);
                }
            }
        } else {
            for &(pad_center, pad_half, _) in &pads {
                if (pos.current.x - pad_center.x).abs() <= pad_half.x
                    && (pos.current.y - pad_center.y).abs() <= pad_half.y
                {
                    speed_mult *= 0.55;
                    break;
                }
            }
        }

        let is_boss = matches!(unit.kind, crate::components::UnitKind::Boss(_));
        let is_friendly_champ = unit.team == Team::Friendly
            && matches!(unit.kind, crate::components::UnitKind::Champion(_));
        let elapsed = time.elapsed_secs();

        let (forward_y, steer_x) = if is_friendly_champ {
            // Active Team-Up Mate: hunts the closest threat in the lane and holds an aggressive
            // skirmish distance instead of blindly sprinting off the end of the arena!
            let nearest_enemy = enemy_positions.iter().copied().min_by(|a, b| {
                a.distance_squared(pos.current)
                    .total_cmp(&b.distance_squared(pos.current))
            });
            if let Some(target) = nearest_enemy {
                let desired_y =
                    (target.y + 4.2).clamp(config.enemy_base_z + 3.0, config.player_z - 2.6);
                let dy = (desired_y - pos.current.y).clamp(-1.0, 1.0) * unit.speed * speed_mult;
                let dx = ((target.x - pos.current.x) * 2.4).clamp(-unit.speed, unit.speed);
                (dy, dx)
            } else {
                // Patrol smoothly across the mid-lane waiting for the next enemy wave!
                let patrol_x =
                    (elapsed * 1.45 + unit.anim_phase).sin() * (config.lane_half_width - 1.8);
                let patrol_y = config.player_z - 6.0;
                let dy = (patrol_y - pos.current.y).clamp(-1.0, 1.0) * unit.speed * 0.85;
                let dx = ((patrol_x - pos.current.x) * 2.0).clamp(-unit.speed, unit.speed);
                (dy, dx)
            }
        } else {
            let freeze_mult = if frozen_enemies { 0.45 } else { 1.0 };
            let fy = if unit.team == Team::Friendly {
                -unit.speed * speed_mult
            } else if is_boss {
                // Mobile Boss cruises down to upper-mid lane then steadily pressures closer!
                if pos.current.y < -3.5 {
                    unit.speed * 2.1 * speed_mult * freeze_mult
                } else if pos.current.y < 3.5 {
                    unit.speed * 0.45 * speed_mult * freeze_mult
                } else {
                    unit.speed * 0.85 * speed_mult * freeze_mult
                }
            } else {
                unit.speed * enemy_overclock_mult * speed_mult * freeze_mult
            };

            // Friendly units funnel up-lane; mobile Bosses strafe dramatically across the lane;
            // approaching regular enemies gently steer toward the player's Tux Squad.
            let sx = if unit.team == Team::Friendly && pos.current.y < config.enemy_base_z + 5.5 {
                -pos.current.x * 1.1
            } else if is_boss {
                let target_x = (elapsed * 0.95).sin() * (config.lane_half_width - 2.3);
                (target_x - pos.current.x) * 2.1 * freeze_mult
            } else if unit.team == Team::Enemy && pos.current.y > config.player_z - 9.5 {
                (player_x - pos.current.x).clamp(-2.8, 2.8) * 0.65 * freeze_mult
            } else {
                0.0
            };
            (fy, sx)
        };

        let sep_weight = if is_boss { 0.15 } else { 1.0 };
        let desired = Vec2::new(
            steer_x + sep.x * sep_weight,
            forward_y + sep.y * 0.45 * sep_weight,
        );
        vel.0 = vel.0.lerp(desired, 0.35);
        pos.current += vel.0 * dt;

        // Analytical push-out from `iptables` obstacles (mobile Bosses stride right past small barriers).
        if !is_boss {
            for &(obs_center, obs_half) in &obstacles {
                let rel = pos.current - obs_center;
                let dx = obs_half.x + unit.radius - rel.x.abs();
                let dy = obs_half.y + unit.radius - rel.y.abs();
                if dx > 0.0 && dy > 0.0 {
                    if dx < dy {
                        pos.current.x += if rel.x >= 0.0 { dx } else { -dx };
                    } else {
                        pos.current.y += if rel.y >= 0.0 { dy } else { -dy };
                    }
                }
            }

            // Radial & tangential deflection from rotating `cron` gears.
            for &(gear_center, gear_r, spin) in &gears {
                let rel = pos.current - gear_center;
                let dist = rel.length();
                let min_d = gear_r + unit.radius + 0.1;
                if dist < min_d && dist > 1e-4 {
                    let n = rel / dist;
                    pos.current = gear_center + n * min_d;
                    let tangent = Vec2::new(-n.y, n.x) * spin.signum();
                    pos.current += tangent * 2.8 * dt;
                }
            }
        }

        // Clamp strictly within shootable lane boundaries so NO enemy can ever hug beyond fire range!
        let max_x = (config.lane_half_width - unit.radius - 0.85).max(1.2);
        pos.current.x = pos.current.x.clamp(-max_x, max_x);
        pos.current.y = pos
            .current
            .y
            .clamp(config.enemy_base_z - 0.5, config.player_z + 1.5);
    }
}
