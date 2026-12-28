use bevy::prelude::*;
use rand::Rng;

use super::{segment_aabb_hit, segment_circle_hit};
use crate::components::{
    CaptureRelay, DefenderSentinel, DefenseGarrison, EnemyBase, Gate, GateKind, LaneObstacle,
    MatchState, MatchStats, PlayerLauncher, Projectile, RunPerkKind, RunPerks, SimConfig,
    SimFeedback, SimPosition, SimVelocity, SwarmUnit, Team, UnitKind, WaveDirector,
};
use crate::cve::escalate_dirty_wrap;
use crate::endless::{EndlessRunState, StageMutator};
use crate::gates::SimRng;
use crate::heroes::HeroLoadout;
use crate::powerups::ActivePowerUps;
use crate::seasons::ActiveSeason;
use crate::spatial_hash::SpatialHashGrid;

#[derive(bevy::ecs::system::SystemParam)]
pub struct CombatRes<'w> {
    time: Res<'w, Time<Fixed>>,
    config: Res<'w, SimConfig>,
    loadout: Res<'w, HeroLoadout>,
    upgrades: Res<'w, crate::components::RepositoryUpgrades>,
    endless: Res<'w, EndlessRunState>,
    season: Res<'w, ActiveSeason>,
    grid: Res<'w, SpatialHashGrid>,
    rng: ResMut<'w, SimRng>,
    garrison: ResMut<'w, DefenseGarrison>,
    director: ResMut<'w, WaveDirector>,
    perks: ResMut<'w, RunPerks>,
    powerups: ResMut<'w, ActivePowerUps>,
    stats: ResMut<'w, MatchStats>,
    next_state: ResMut<'w, NextState<MatchState>>,
}

/// Resolves swept plasma bolt hits (including solid destructible walls, piercing `gcc -O3` rail
/// slugs, Ricochet bouncing shots, Cryo slowing, Chain Lightning, explosive `rm -rf` splash shells),
/// Champion clashes, Squad takedowns, Overdrive Fever, and Victory/Loss.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn resolve_combat_and_victory(
    mut commands: Commands,
    mut res: CombatRes,
    mut launcher_q: Query<&mut PlayerLauncher>,
    mut projectiles_q: Query<(Entity, &mut Projectile, &SimPosition, &mut SimVelocity)>,
    mut units_q: Query<
        (Entity, &mut SwarmUnit, &mut SimPosition),
        (
            Without<Projectile>,
            Without<LaneObstacle>,
            Without<crate::components::CivilianCar>,
        ),
    >,
    mut obstacles_q: Query<
        (Entity, &mut LaneObstacle, &SimPosition),
        (
            Without<SwarmUnit>,
            Without<Projectile>,
            Without<DefenderSentinel>,
            Without<CaptureRelay>,
            Without<EnemyBase>,
            Without<Gate>,
            Without<crate::components::CivilianCar>,
        ),
    >,
    mut cars_q: Query<
        (&mut crate::components::CivilianCar, &SimPosition),
        (
            Without<SwarmUnit>,
            Without<Projectile>,
            Without<LaneObstacle>,
            Without<DefenderSentinel>,
            Without<CaptureRelay>,
            Without<EnemyBase>,
            Without<Gate>,
        ),
    >,
    mut squad_q: Query<
        (&mut DefenderSentinel, &SimPosition),
        (
            Without<SwarmUnit>,
            Without<Projectile>,
            Without<CaptureRelay>,
            Without<EnemyBase>,
            Without<Gate>,
            Without<LaneObstacle>,
        ),
    >,
    mut gates_q: Query<
        (&mut Gate, &SimPosition),
        (
            Without<SwarmUnit>,
            Without<Projectile>,
            Without<DefenderSentinel>,
            Without<CaptureRelay>,
            Without<EnemyBase>,
            Without<LaneObstacle>,
        ),
    >,
    mut relays_q: Query<
        (&mut CaptureRelay, &SimPosition),
        (
            Without<SwarmUnit>,
            Without<Projectile>,
            Without<DefenderSentinel>,
            Without<Gate>,
            Without<LaneObstacle>,
        ),
    >,
    mut base_q: Query<
        (&mut EnemyBase, &SimPosition),
        (
            Without<SwarmUnit>,
            Without<Projectile>,
            Without<CaptureRelay>,
            Without<DefenderSentinel>,
            Without<Gate>,
            Without<LaneObstacle>,
        ),
    >,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = res.time.delta_secs();
    let config = &res.config;
    let loadout = &res.loadout;
    let endless = &res.endless;
    let season = &res.season;
    let grid = &res.grid;
    let rng = &mut res.rng;
    let garrison = &mut res.garrison;
    let director = &mut res.director;
    let perks = &mut res.perks;
    let powerups = &mut res.powerups;
    let stats = &mut res.stats;
    let next_state = &mut res.next_state;

    stats.elapsed_secs += dt;
    stats.advisory_timer = (stats.advisory_timer - dt).max(0.0);

    let mods = loadout.modifiers();
    let relay_spawn_interval = if endless.has_mutator(StageMutator::RelayRush) {
        3.5
    } else {
        5.5
    };

    // 1. Swept Plasma Munition Bolt collisions -> Solid Destructible Walls, Enemies (Boss Shield,
    //    Cryo, Chain Lightning, Ricochet, Pierce & Splash), Relays, Gates, & Legacy Base!
    let mut memory_safe_killed: Vec<Entity> = Vec::new();
    let mut destroyed_walls: Vec<(Entity, Vec2, Vec2, crate::components::ObstacleKind)> =
        Vec::new();
    let mut damaged_base = false;

    for (bolt_ent, mut bolt, bolt_pos, mut bolt_vel) in &mut projectiles_q {
        let p0 = bolt_pos.previous;
        let p1 = bolt_pos.current;
        let mut consumed = false;

        // 1.0 Check SOLID destructible `LaneObstacle` barricades FIRST — they BLOCK shots until destroyed!
        for (obs_ent, mut obs, opos) in &mut obstacles_q {
            if obs.hp <= 0.0 {
                continue;
            }
            if segment_aabb_hit(p0, p1, opos.current, obs.half_extents, bolt.radius) {
                obs.hp = (obs.hp - bolt.damage).max(0.0);
                obs.hit_timer = 0.14;
                feedback.write(SimFeedback::ProjectileHit {
                    pos: Vec2::new(p1.x, opos.current.y + obs.half_extents.y),
                    positive: false,
                });
                if obs.hp <= 0.0 {
                    destroyed_walls.push((obs_ent, opos.current, obs.half_extents, obs.kind));
                }
                consumed = true;
                break;
            }
        }

        // 1.0b Check active in-lane `CivilianCar` — protects enemies behind it until rescued/sidelined!
        if !consumed {
            for (mut car, cpos) in &mut cars_q {
                if car.rescuing {
                    continue;
                }
                if segment_aabb_hit(p0, p1, cpos.current, car.half_extents, bolt.radius) {
                    car.blocked_shots = car.blocked_shots.saturating_add(1);
                    car.hit_flash = 0.14;
                    feedback.write(SimFeedback::ProjectileHit {
                        pos: Vec2::new(p1.x, cpos.current.y + car.half_extents.y),
                        positive: false,
                    });
                    consumed = true;
                    break;
                }
            }
        }

        // 1a. Check ALL Enemy units with generous swept collision (skip already-pierced/bounced enemies!).
        if !consumed {
            let mut best_enemy: Option<(Entity, f32, Vec2)> = None;
            for (enemy_ent, unit, epos) in &units_q {
                if unit.team != Team::Enemy
                    || unit.hp <= 0.0
                    || bolt.hit_entities.contains(&enemy_ent)
                {
                    continue;
                }
                let hit_r = unit.radius + bolt.radius + 0.28;
                if segment_circle_hit(p0, p1, epos.current, hit_r) {
                    let d_sq = p0.distance_squared(epos.current);
                    if best_enemy.is_none_or(|(_, bd, _)| d_sq < bd) {
                        best_enemy = Some((enemy_ent, d_sq, epos.current));
                    }
                }
            }
            if let Some((enemy_ent, _, hit_pos)) = best_enemy {
                if let Ok((_, mut unit, _)) = units_q.get_mut(enemy_ent) {
                    let trait_mult = unit.kind.weapon_damage_multiplier(
                        bolt.weapon,
                        bolt.memory_safe,
                        bolt.cryo,
                    );
                    let mut effective_dmg = bolt.damage * trait_mult;
                    let mut armor_shattered = false;
                    let applied = if matches!(unit.kind, UnitKind::Boss(_))
                        && director.boss_shield_hp > 0.0
                    {
                        let shield_hit = bolt.damage * 0.65;
                        director.boss_shield_hp = (director.boss_shield_hp - shield_hit).max(0.0);
                        effective_dmg = bolt.damage * 0.35;
                        if director.boss_shield_hp <= 0.0 {
                            effective_dmg += 160.0;
                            stats.last_advisory =
                                Some("BOSS SHIELD SHATTERED! +160 STAGGER DMG!".to_string());
                            stats.advisory_timer = 2.6;
                            feedback.write(SimFeedback::BossShieldBroken { pos: hit_pos });
                        }
                        let a = unit.hp.min(effective_dmg).max(0.0);
                        unit.hp -= effective_dmg;
                        a
                    } else {
                        let (a, shattered) = unit.apply_incoming_damage(
                            effective_dmg,
                            bolt.weapon,
                            bolt.overclocked,
                            false,
                        );
                        armor_shattered = shattered;
                        a
                    };

                    unit.last_hit_weapon = Some(bolt.weapon);
                    unit.hit_flash_timer = 0.12;
                    if armor_shattered {
                        feedback.write(SimFeedback::ProjectileHit {
                            pos: hit_pos,
                            positive: true,
                        });
                    }
                    if bolt.cryo {
                        unit.chill_timer = unit.chill_timer.max(2.6);
                    }
                    if bolt.from_teamup {
                        stats.teamup_damage_dealt += applied;
                        if applied > 0.0 && unit.hp <= 0.0 {
                            stats.teamup_kills += 1;
                        }
                    }
                    if bolt.memory_safe && unit.hp <= 0.0 {
                        memory_safe_killed.push(enemy_ent);
                    }
                }

                // Chain Lightning (`Tesla Arc` perk): arc 60% damage to the nearest adjacent foe!
                if bolt.chain_lightning {
                    let mut arc_target: Option<(Entity, f32, Vec2)> = None;
                    for (other_ent, other_unit, other_pos) in &units_q {
                        if other_ent == enemy_ent
                            || other_unit.team != Team::Enemy
                            || other_unit.hp <= 0.0
                        {
                            continue;
                        }
                        let d_sq = other_pos.current.distance_squared(hit_pos);
                        if d_sq <= 4.4 * 4.4 && arc_target.is_none_or(|(_, bd, _)| d_sq < bd) {
                            arc_target = Some((other_ent, d_sq, other_pos.current));
                        }
                    }
                    if let Some((arc_ent, _, arc_pos)) = arc_target
                        && let Ok((_, mut arc_unit, _)) = units_q.get_mut(arc_ent)
                    {
                        let (_, shattered) = arc_unit.apply_incoming_damage(
                            bolt.damage * 0.60,
                            bolt.weapon,
                            bolt.overclocked,
                            true,
                        );
                        arc_unit.last_hit_weapon = Some(bolt.weapon);
                        arc_unit.hit_flash_timer = 0.12;
                        if bolt.cryo {
                            arc_unit.chill_timer = arc_unit.chill_timer.max(1.8);
                        }
                        feedback.write(SimFeedback::ProjectileHit {
                            pos: arc_pos,
                            positive: true,
                        });
                        let _ = shattered;
                    }
                }

                // Explosive `rm -rf` Plasma Cannon / `ExplosiveCrits` AoE splash damage!
                if bolt.splash_radius > 0.0 {
                    let r_sq = bolt.splash_radius * bolt.splash_radius;
                    let splash_dmg = bolt.damage * 0.65;
                    for (other_ent, mut other_unit, other_pos) in &mut units_q {
                        if other_ent == enemy_ent
                            || other_unit.team != Team::Enemy
                            || other_unit.hp <= 0.0
                        {
                            continue;
                        }
                        if other_pos.current.distance_squared(hit_pos) <= r_sq {
                            let (applied, shattered) = other_unit.apply_incoming_damage(
                                splash_dmg,
                                bolt.weapon,
                                bolt.overclocked,
                                true,
                            );
                            if shattered {
                                feedback.write(SimFeedback::ProjectileHit {
                                    pos: other_pos.current,
                                    positive: true,
                                });
                            }
                            other_unit.last_hit_weapon = Some(bolt.weapon);
                            other_unit.hit_flash_timer = 0.12;
                            if bolt.cryo {
                                other_unit.chill_timer = other_unit.chill_timer.max(2.0);
                            }
                            if bolt.from_teamup {
                                stats.teamup_damage_dealt += applied;
                                if applied > 0.0 && other_unit.hp <= 0.0 {
                                    stats.teamup_kills += 1;
                                }
                            }
                            if bolt.memory_safe && other_unit.hp <= 0.0 {
                                memory_safe_killed.push(other_ent);
                            }
                        }
                    }
                }

                feedback.write(SimFeedback::ProjectileHit {
                    pos: hit_pos,
                    positive: false,
                });

                if bolt.pierce_left > 0 {
                    bolt.pierce_left -= 1;
                    bolt.hit_entities.push(enemy_ent);
                    bolt.damage *= 0.85;
                } else if bolt.bounces_left > 0 {
                    bolt.bounces_left -= 1;
                    bolt.hit_entities.push(enemy_ent);
                    bolt.damage *= 0.82;
                    let mut next_target: Option<(f32, Vec2)> = None;
                    for (other_ent, other_unit, other_pos) in &units_q {
                        if other_unit.team != Team::Enemy
                            || other_unit.hp <= 0.0
                            || bolt.hit_entities.contains(&other_ent)
                        {
                            continue;
                        }
                        let d_sq = other_pos.current.distance_squared(hit_pos);
                        if d_sq <= 9.0 * 9.0 && next_target.is_none_or(|(bd, _)| d_sq < bd) {
                            next_target = Some((d_sq, other_pos.current));
                        }
                    }
                    if let Some((_, target_pos)) = next_target {
                        let dir = (target_pos - hit_pos).normalize_or_zero();
                        if dir.length_squared() > 0.1 {
                            bolt_vel.0 = dir * bolt.speed;
                            bolt.lifetime = bolt.lifetime.max(0.65);
                        } else {
                            consumed = true;
                        }
                    } else {
                        consumed = true;
                    }
                } else {
                    consumed = true;
                }
            }
        }

        // 1b. Check enemy Capture Relays.
        if !consumed {
            for (mut relay, rpos) in &mut relays_q {
                if relay.owner != Team::Enemy {
                    continue;
                }
                if segment_circle_hit(p0, p1, rpos.current, relay.radius + bolt.radius + 0.2) {
                    relay.hp -= bolt.damage * 1.4;
                    relay.hit_timer = 0.14;
                    feedback.write(SimFeedback::ProjectileHit {
                        pos: rpos.current,
                        positive: true,
                    });
                    consumed = true;
                    break;
                }
            }
        }

        // 1c. Shootable Upgrading Gates! Focusing fire levels gates up (- -> +1..+4 -> x2 -> x3!)
        //     with rising pitch chimes & floating upgrade popups!
        if !consumed {
            for (mut gate, gpos) in &mut gates_q {
                let in_x = (p1.x - gpos.current.x).abs() <= gate.half_width;
                let crossed_z =
                    p0.y >= gpos.current.y - gate.depth && p1.y <= gpos.current.y + gate.depth;
                if in_x && crossed_z {
                    let upgradeable = matches!(
                        gate.kind,
                        GateKind::Subtract(_)
                            | GateKind::Divide(_)
                            | GateKind::Add(_)
                            | GateKind::Multiply(2)
                            | GateKind::TrojanXz {
                                cleansed: false,
                                ..
                            }
                    );
                    if upgradeable {
                        let base_req = match gate.kind {
                            GateKind::Divide(_) | GateKind::Subtract(_) => 95.0,
                            GateKind::TrojanXz { .. } => 125.0,
                            GateKind::Add(n) if n < 4 => 120.0,
                            GateKind::Add(_) => 210.0,
                            GateKind::Multiply(2) => 360.0,
                            _ => 240.0,
                        };
                        let squad_scale =
                            crate::crowd::squad_dps_multiplier(garrison.active_count).max(1.0);
                        let weapon_scale = 1.0 + (garrison.weapon.tier() as f32) * 0.20;
                        let req = base_req * squad_scale * weapon_scale;
                        let gain = bolt.damage.min(req * 0.38);
                        gate.hit_accumulator += gain;
                        gate.pulse_timer = 0.22;
                        if gate.hit_accumulator >= req {
                            gate.hit_accumulator = 0.0;
                            let mut upgraded_label: Option<String> = None;
                            match gate.kind {
                                GateKind::Divide(_) => {
                                    gate.kind = GateKind::Subtract(2);
                                    upgraded_label = Some("-2!".to_string());
                                }
                                GateKind::Subtract(n) if n > 1 => {
                                    let next = n - 1;
                                    gate.kind = GateKind::Subtract(next);
                                    upgraded_label = Some(format!("-{next}!"));
                                }
                                GateKind::Subtract(_) => {
                                    gate.kind = GateKind::Add(1);
                                    upgraded_label = Some("+1!".to_string());
                                }
                                GateKind::Add(4) => {
                                    gate.kind = GateKind::Multiply(2);
                                    upgraded_label = Some("x2 UP!".to_string());
                                }
                                GateKind::Add(n) if n < 10 => {
                                    let next = n + 1;
                                    gate.kind = GateKind::Add(next);
                                    upgraded_label = Some(format!("+{next}!"));
                                }
                                GateKind::Multiply(2) => {
                                    gate.kind = GateKind::Multiply(3);
                                    upgraded_label = Some("x3 MAX!".to_string());
                                }
                                GateKind::TrojanXz {
                                    disguised_mult,
                                    cleansed: false,
                                } => {
                                    gate.kind = GateKind::TrojanXz {
                                        disguised_mult,
                                        cleansed: true,
                                    };
                                    stats.cves_neutralized += 1;
                                    upgraded_label = Some("CLEANSED!".to_string());
                                    feedback
                                        .write(SimFeedback::CveNeutralized { pos: gpos.current });
                                }
                                _ => {}
                            }
                            if let Some(label) = upgraded_label {
                                feedback.write(SimFeedback::GateUpgraded {
                                    pos: gpos.current,
                                    label,
                                });
                            }
                        }
                        feedback.write(SimFeedback::ProjectileHit {
                            pos: Vec2::new(p1.x, gpos.current.y),
                            positive: true,
                        });
                        consumed = true;
                        break;
                    }
                }
            }
        }

        // 1d. Legacy EnemyBase collision (for standalone tests).
        if !consumed
            && let Ok((mut base, bpos)) = base_q.single_mut()
            && segment_circle_hit(p0, p1, bpos.current, base.radius + bolt.radius + 0.35)
        {
            base.hp = (base.hp - bolt.damage * 0.72).max(0.0);
            damaged_base = true;
            feedback.write(SimFeedback::ProjectileHit {
                pos: Vec2::new(p1.x, bpos.current.y + base.radius * 0.6),
                positive: false,
            });
            consumed = true;
        }

        if consumed {
            commands.entity(bolt_ent).despawn();
        }
    }

    for (obs_ent, pos, half_extents, kind) in destroyed_walls {
        use crate::components::ObstacleKind;
        match kind {
            ObstacleKind::FirewallBarricade => {
                stats.commits_earned += 35;
                if garrison.active_count > 0 && garrison.active_count < garrison.max_slots {
                    garrison.active_count += 1;
                    feedback.write(SimFeedback::DefenderDeployed { pos });
                }
                for (_, mut unit, upos) in &mut units_q {
                    if unit.team == Team::Enemy
                        && unit.hp > 0.0
                        && upos.current.distance_squared(pos) <= 3.6 * 3.6
                    {
                        unit.hp -= 95.0;
                    }
                }
                stats.last_advisory =
                    Some("FIREWALL BREACHED! Shockwave +1 Tux & +35 Commits!".to_string());
            }
            ObstacleKind::CryoCoolerRack => {
                stats.commits_earned += 40;
                if garrison.active_count > 0 && garrison.active_count < garrison.max_slots {
                    garrison.active_count += 1;
                    feedback.write(SimFeedback::DefenderDeployed { pos });
                }
                for (_, mut unit, upos) in &mut units_q {
                    if unit.team == Team::Enemy
                        && unit.hp > 0.0
                        && upos.current.distance_squared(pos) <= 5.2 * 5.2
                    {
                        unit.hp -= 75.0;
                        unit.chill_timer = unit.chill_timer.max(4.5);
                    }
                }
                stats.last_advisory =
                    Some("CRYO RACK RUPTURED! Enemies chilled 4.5s & +1 Tux!".to_string());
            }
            ObstacleKind::LaserPrismWall => {
                stats.commits_earned += 45;
                if garrison.active_count > 0 && garrison.active_count < garrison.max_slots {
                    garrison.active_count += 1;
                    feedback.write(SimFeedback::DefenderDeployed { pos });
                }
                let mut targets: Vec<(Entity, f32)> = units_q
                    .iter()
                    .filter(|(_, u, p)| {
                        u.team == Team::Enemy
                            && u.hp > 0.0
                            && p.current.distance_squared(pos) <= 6.5 * 6.5
                    })
                    .map(|(e, _, p)| (e, p.current.distance_squared(pos)))
                    .collect();
                targets.sort_by(|a, b| a.1.total_cmp(&b.1));
                for (te, _) in targets.into_iter().take(4) {
                    if let Ok((_, mut unit, _)) = units_q.get_mut(te) {
                        unit.hp -= 110.0;
                    }
                }
                stats.last_advisory =
                    Some("LASER PRISM SHATTERED! Chain arc hits 4 foes!".to_string());
            }
            ObstacleKind::ContainerBulkhead => {
                stats.commits_earned += 65;
                let add = 2.min(garrison.max_slots.saturating_sub(garrison.active_count));
                if garrison.active_count > 0 && add > 0 {
                    garrison.active_count += add;
                    feedback.write(SimFeedback::DefenderDeployed { pos });
                }
                for (_, mut unit, upos) in &mut units_q {
                    if unit.team == Team::Enemy
                        && unit.hp > 0.0
                        && upos.current.distance_squared(pos) <= 3.8 * 3.8
                    {
                        unit.hp -= 85.0;
                    }
                }
                stats.last_advisory = Some("CONTAINER CRACKED! +2 Tux & +65 Commits!".to_string());
            }
            ObstacleKind::QuantumCipherPylon => {
                stats.commits_earned += 50;
                garrison.hardened_timer = garrison.hardened_timer.max(2.5);
                if garrison.active_count > 0 && garrison.active_count < garrison.max_slots {
                    garrison.active_count += 1;
                    feedback.write(SimFeedback::DefenderDeployed { pos });
                }
                for (_, mut unit, upos) in &mut units_q {
                    if unit.team == Team::Enemy
                        && unit.hp > 0.0
                        && upos.current.distance_squared(pos) <= 4.0 * 4.0
                    {
                        unit.hp -= 85.0;
                    }
                }
                stats.last_advisory =
                    Some("QUANTUM PYLON UNLOCKED! +2.5s Hardened Shield!".to_string());
            }
        }
        stats.advisory_timer = 2.4;
        feedback.write(SimFeedback::ObstacleDestroyed {
            pos,
            half_extents,
            kind,
        });
        commands.entity(obs_ent).despawn();
    }

    // 2. Active Team-Up Champion ranged support attacks + pairwise melee combat.
    //    Team-Up Mates visibly hop, lunge, and fire aimed support bolts at nearby enemies
    //    (balanced support DPS so they noticeably help without rendering the player obsolete).
    let enemy_targets: Vec<Vec2> = units_q
        .iter()
        .filter(|(_, u, _)| u.team == Team::Enemy && u.hp > 0.0)
        .map(|(_, _, p)| p.current)
        .collect();

    for (_, mut unit, pos) in &mut units_q {
        if unit.team != Team::Friendly || unit.hp <= 0.0 {
            continue;
        }
        let UnitKind::Champion(hero) = unit.kind else {
            continue;
        };
        unit.special_cooldown -= dt;
        if unit.special_cooldown <= 0.0
            && let Some(target_pos) = enemy_targets.iter().copied().min_by(|a, b| {
                a.distance_squared(pos.current)
                    .total_cmp(&b.distance_squared(pos.current))
            })
        {
            let delta = target_pos - pos.current;
            let dist_sq = delta.length_squared();
            if dist_sq <= 16.5 * 16.5 && dist_sq > 0.01 {
                let dir = delta / dist_sq.sqrt();
                let bolt_speed = 21.0;
                let bolt_pos = pos.current + dir * 0.85;
                let ferris_bolt = matches!(
                    hero,
                    crate::components::HeroId::Ferris | crate::components::HeroId::Beastie
                );
                let weapon = match hero {
                    crate::components::HeroId::Ferris | crate::components::HeroId::Beastie => {
                        crate::components::WeaponKind::GccRailgun
                    }
                    crate::components::HeroId::Gopher | crate::components::HeroId::Konqi => {
                        crate::components::WeaponKind::GrepTriSpread
                    }
                    _ => crate::components::WeaponKind::ShPeaShooter,
                };
                commands.spawn((
                    Projectile {
                        weapon,
                        damage: 22.0,
                        radius: 0.30,
                        speed: bolt_speed,
                        hardened: true,
                        memory_safe: mods.memory_safe || ferris_bolt,
                        giant: false,
                        ferris_bolt,
                        pierce_left: 0,
                        splash_radius: 0.0,
                        hit_entities: Vec::new(),
                        lifetime: 1.2,
                        from_teamup: true,
                        bounces_left: 0,
                        cryo: false,
                        chain_lightning: false,
                        overdrive_rainbow: false,
                        overclocked: false,
                    },
                    SimPosition::new(bolt_pos),
                    SimVelocity(dir * bolt_speed),
                ));
                unit.attack_anim_timer = 0.32;
                unit.special_cooldown = 0.58;
                feedback.write(SimFeedback::UnitFired {
                    pos: bolt_pos,
                    weapon,
                });
            }
        }
    }

    let mut damages: Vec<(Entity, f32, bool, bool)> = Vec::new();
    let mut champ_melee_attackers: Vec<Entity> = Vec::new();
    let mut escalate_targets: Vec<Entity> = Vec::new();

    for (entity, unit, pos) in &units_q {
        grid.query_neighbors(pos.current, |other| {
            if other == entity {
                return;
            }
            if let Ok((_, other_unit, other_pos)) = units_q.get(other) {
                if other_unit.team == unit.team {
                    return;
                }
                let reach = unit.radius + other_unit.radius + 0.16;
                if pos.current.distance_squared(other_pos.current) <= reach * reach {
                    let dealt = unit.effective_dps() * dt;
                    let memory_safe_hit =
                        mods.memory_safe || matches!(unit.kind, UnitKind::MiniFerris);
                    let from_teamup =
                        unit.team == Team::Friendly && matches!(unit.kind, UnitKind::Champion(_));
                    damages.push((other, dealt, memory_safe_hit, from_teamup));
                    if from_teamup {
                        champ_melee_attackers.push(entity);
                    }

                    if unit.kind == UnitKind::DirtyWrapUnpriv
                        && other_unit.team == Team::Friendly
                        && !other_unit.hardened
                    {
                        escalate_targets.push(entity);
                    }
                }
            }
        });
    }

    for attacker in champ_melee_attackers {
        if let Ok((_, mut unit, _)) = units_q.get_mut(attacker) {
            unit.attack_anim_timer = unit.attack_anim_timer.max(0.28);
        }
    }

    for entity in escalate_targets {
        if let Ok((_, mut unit, _)) = units_q.get_mut(entity) {
            escalate_dirty_wrap(&mut unit);
        }
    }

    for (target, dmg, safe_hit, from_teamup) in damages {
        if let Ok((_, mut unit, _)) = units_q.get_mut(target) {
            let applied = unit.hp.min(dmg).max(0.0);
            unit.hp -= dmg;
            if from_teamup && unit.team == Team::Enemy {
                stats.teamup_damage_dealt += applied;
                if applied > 0.0 && unit.hp <= 0.0 {
                    stats.teamup_kills += 1;
                }
            }
            if safe_hit && unit.hp <= 0.0 {
                memory_safe_killed.push(target);
            }
        }
    }

    // 3. Intermediate Capture Relays: capturing converts them into friendly Auto-Laser Turrets that
    //    fire piercing overclocked bolts at enemies and periodically reinforce (+1 Tux) or drop
    //    bonus Coins + Ultimate charge when the squad is already at max capacity (99)!
    let relay_fire_interval = if endless.has_mutator(StageMutator::RelayRush) {
        0.48
    } else {
        0.68
    };
    for (mut relay, relay_pos) in &mut relays_q {
        relay.hit_timer = (relay.hit_timer - dt).max(0.0);
        if relay.owner == Team::Enemy {
            for (_, mut unit, pos) in &mut units_q {
                if unit.team != Team::Friendly || unit.hp <= 0.0 {
                    continue;
                }
                let reach = relay.radius + unit.radius + 0.25;
                if pos.current.distance_squared(relay_pos.current) <= reach * reach {
                    relay.hp -= unit.effective_dps() * dt * 2.4;
                    relay.hit_timer = 0.14;
                    unit.hp -= 12.0 * dt;
                }
            }
            if relay.hp <= 0.0 {
                relay.owner = Team::Friendly;
                relay.hp = relay.max_hp;
                relay.spawn_timer = relay_spawn_interval;
                relay.fire_timer = 0.35;
                relay.hit_timer = 0.25;
                stats.relays_captured += 1;

                let room = garrison.max_slots.saturating_sub(garrison.active_count);
                let added = 3_usize.min(room);
                let overflow = 3 - added;
                garrison.active_count += added;
                stats.commits_earned += 35 + (overflow as u32) * 15;
                if overflow > 0
                    && let Ok(mut launcher) = launcher_q.single_mut()
                {
                    launcher.ultimate_charge = (launcher.ultimate_charge + (overflow as f32) * 6.0)
                        .min(launcher.ultimate_max);
                }

                stats.last_advisory = Some("TURRET CAPTURED! Auto-Laser Online!".to_string());
                stats.advisory_timer = 2.4;
                feedback.write(SimFeedback::RelayCaptured {
                    pos: relay_pos.current,
                });
            }
        } else {
            relay.fire_timer -= dt;
            if relay.fire_timer <= 0.0 {
                relay.fire_timer = relay_fire_interval;
                let max_range_sq = 24.0 * 24.0;
                let mut best_target: Option<(f32, f32, Vec2)> = None;
                for (_, unit, epos) in &units_q {
                    if unit.team != Team::Enemy || unit.hp <= 0.0 {
                        continue;
                    }
                    let d_sq = epos.current.distance_squared(relay_pos.current);
                    if d_sq > max_range_sq {
                        continue;
                    }
                    let better = best_target.is_none_or(|(best_y, best_d_sq, _)| {
                        epos.current.y > best_y + 0.5
                            || ((epos.current.y - best_y).abs() <= 0.5 && d_sq < best_d_sq)
                    });
                    if better {
                        best_target = Some((epos.current.y, d_sq, epos.current));
                    }
                }
                if let Some((_, _, target_pos)) = best_target {
                    let dir = (target_pos - relay_pos.current).normalize_or_zero();
                    if dir.length_squared() > 0.1 {
                        let speed = 44.0;
                        commands.spawn((
                            Projectile {
                                weapon: crate::components::WeaponKind::GccRailgun,
                                damage: 26.0 * (1.0 + stats.level_index as f32 * 0.10),
                                radius: 0.34,
                                speed,
                                hardened: true,
                                memory_safe: false,
                                giant: false,
                                ferris_bolt: false,
                                pierce_left: 1,
                                splash_radius: 0.0,
                                hit_entities: Vec::new(),
                                lifetime: 1.2,
                                from_teamup: false,
                                bounces_left: 0,
                                cryo: false,
                                chain_lightning: false,
                                overdrive_rainbow: true,
                                overclocked: true,
                            },
                            SimPosition::new(relay_pos.current + dir * 0.85),
                            SimVelocity(dir * speed),
                        ));
                        relay.hit_timer = 0.16;
                        feedback.write(SimFeedback::RelayTurretFired {
                            from: relay_pos.current,
                            to: target_pos,
                        });
                    }
                }
            }

            relay.spawn_timer -= dt;
            if relay.spawn_timer <= 0.0 {
                relay.spawn_timer = relay_spawn_interval;
                if garrison.active_count < garrison.max_slots {
                    garrison.active_count += 1;
                    relay.hit_timer = 0.20;
                    feedback.write(SimFeedback::DefenderDeployed {
                        pos: relay_pos.current,
                    });
                } else {
                    let bonus_commits = 15_u32;
                    stats.commits_earned = stats.commits_earned.saturating_add(bonus_commits);
                    if let Ok(mut launcher) = launcher_q.single_mut() {
                        launcher.ultimate_charge =
                            (launcher.ultimate_charge + 8.0).min(launcher.ultimate_max);
                    }
                    relay.hit_timer = 0.22;
                    feedback.write(SimFeedback::RelaySupplyDrop {
                        pos: relay_pos.current,
                        commits: bonus_commits,
                    });
                }
            }
        }
    }

    // 4. Friendly Champions hitting Legacy Base & Enemies/Bosses colliding with the Unified Tux Squad!
    let mut player_breached = false;
    let mut base_destroyed = false;
    let mut uaf_echo_spawns: Vec<Vec2> = Vec::new();

    let squad_center = launcher_q
        .single()
        .ok()
        .map(|l| Vec2::new(l.x, config.player_z - 0.85))
        .unwrap_or(Vec2::new(0.0, config.player_z - 0.85));
    let squad_hit_r = garrison.squad_collision_radius();
    let base_info = base_q.single().ok().map(|(b, p)| (b.radius, p.current));

    for (_entity, mut unit, mut pos) in &mut units_q {
        if unit.hp <= 0.0 {
            continue;
        }
        if unit.team == Team::Friendly {
            if let Some((base_radius, base_pos)) = base_info {
                let reach = base_radius + unit.radius + 0.25;
                if pos.current.distance_squared(base_pos) <= reach * reach
                    || pos.current.y <= config.enemy_base_z + 0.6
                {
                    let burst = if matches!(unit.kind, UnitKind::Champion(_)) {
                        unit.effective_dps() * 1.6
                    } else {
                        unit.effective_dps() * 0.9
                    };
                    if let Ok((mut base, _)) = base_q.single_mut() {
                        base.hp = (base.hp - burst).max(0.0);
                    }
                    damaged_base = true;
                    if !matches!(unit.kind, UnitKind::Champion(_)) {
                        unit.hp = 0.0;
                    } else {
                        unit.hp -= 55.0 * dt;
                    }
                }
            }
        } else {
            // Enemy approaching / colliding with the player's Unified Tux Squad!
            let hit_squad = pos.current.distance_squared(squad_center)
                <= (squad_hit_r + unit.radius + 0.30).powi(2);
            let crossed_line = pos.current.y >= config.player_z - 0.2;

            if hit_squad || crossed_line {
                if garrison.active_count > 0 {
                    let is_boss = matches!(unit.kind, UnitKind::Boss(_));
                    let raw_loss: usize = match unit.kind {
                        UnitKind::Boss(_) => 4,
                        UnitKind::KernelOgre | UnitKind::BufferOverflowRam => 3,
                        UnitKind::BloatwareCube
                        | UnitKind::Root2ShellElite
                        | UnitKind::DirtyWrapRoot
                        | UnitKind::RansomwareWarden
                        | UnitKind::CryptoMinerRig
                        | UnitKind::BotnetHiveNode => 2,
                        _ => 1,
                    };
                    if unit.kind.is_shield_breaker()
                        && (garrison.shield_active_timer > 0.0 || garrison.hardened_timer > 0.0)
                    {
                        garrison.shield_active_timer =
                            (garrison.shield_active_timer - 2.5).max(0.0);
                        garrison.hardened_timer = (garrison.hardened_timer - 2.5).max(0.0);
                        stats.last_advisory = Some("SHIELD BREAKER HIT!".to_string());
                        stats.advisory_timer = 1.6;
                    }
                    let loss = if garrison.is_shield_active() {
                        0
                    } else if garrison.hardened_timer > 0.0 {
                        if raw_loss > 1 {
                            raw_loss.div_ceil(2)
                        } else if rng.0.random_bool(0.5) {
                            0
                        } else {
                            1
                        }
                    } else {
                        raw_loss
                    };

                    garrison.active_count = garrison.active_count.saturating_sub(loss);
                    if is_boss {
                        // Mobile Boss slams the squad, takes counter-damage, and rebounds up-lane!
                        unit.hp = (unit.hp - 120.0).max(0.0);
                        pos.current.y = (pos.current.y - 3.6).max(config.enemy_base_z + 2.0);
                    } else {
                        unit.hp = 0.0;
                    }

                    // Trigger lunge & hit-recoil animations on nearby Tux Squad members!
                    for (mut member, mpos) in &mut squad_q {
                        if mpos.current.distance_squared(pos.current) <= 6.25 {
                            member.lunge_timer = 0.26;
                            member.lunge_target = pos.current;
                            member.hit_timer = 0.25;
                        }
                    }

                    feedback.write(SimFeedback::DefenderClash {
                        defender_pos: squad_center,
                        enemy_pos: pos.current,
                        defender_fell: loss > 0,
                    });

                    if garrison.active_count == 0 {
                        player_breached = true;
                    }
                } else if pos.current.y >= config.player_z {
                    player_breached = true;
                }
            }
        }
    }

    if let Ok((base, _)) = base_q.single() {
        if damaged_base {
            feedback.write(SimFeedback::BaseDamaged {
                remaining_hp: base.hp,
                max_hp: base.max_hp,
            });
        }
        if base.hp <= 0.0 {
            base_destroyed = true;
        }
    }

    // 5. Despawn defeated units, track Boss HP/defeat, charge reinforcements, and spawn TCP UAF echoes.
    let cve_commit_mult = endless.cve_commit_mult();
    let mut alive_enemies = 0_usize;
    let mut boss_alive_hp: Option<(f32, f32)> = None;

    for (entity, unit, pos) in &units_q {
        if unit.hp <= 0.0 {
            feedback.write(SimFeedback::UnitDefeated {
                pos: pos.current,
                team: unit.team,
                kind: unit.kind,
                weapon: unit.last_hit_weapon,
            });
            if unit.team == Team::Enemy {
                stats.enemies_defeated += 1;
                stats.flow_streak = stats.flow_streak.saturating_add(1);
                let level_commit_mult = 1.0 + 0.15 * (unit.level.saturating_sub(1) as f32);
                let base_kill_commits = (2 * stats.flow_mult()) as f32;
                stats.commits_earned +=
                    (base_kill_commits * perks.commit_bonus_mult() * level_commit_mult).round()
                        as u32;
                garrison.reinforce_progress = garrison.reinforce_progress.saturating_add(1);

                // Vampire Shield perk: every 6 kills adds +1 Tux & 4s golden shield!
                if perks.count(RunPerkKind::VampireShield) > 0 {
                    perks.vampire_kill_counter += 1;
                    if perks.vampire_kill_counter >= 6 {
                        perks.vampire_kill_counter = 0;
                        garrison.hardened_timer = garrison.hardened_timer.max(4.0);
                        if garrison.active_count > 0 && garrison.active_count < garrison.max_slots {
                            garrison.active_count += 1;
                            feedback.write(SimFeedback::DefenderDeployed { pos: squad_center });
                        }
                    }
                }

                // OVERDRIVE FEVER mode when Flow Streak hits 20 (then +25 each time)!
                if stats.flow_streak >= perks.next_overdrive_streak.max(20) {
                    perks.next_overdrive_streak = stats.flow_streak + 25;
                    powerups.overdrive_secs = powerups.overdrive_secs.max(6.0);
                    stats.last_advisory =
                        Some("OVERDRIVE FEVER! 1.6x RAPID RAINBOW FIRE!".to_string());
                    stats.advisory_timer = 3.2;
                    feedback.write(SimFeedback::OverdriveTriggered);
                }
                if matches!(unit.kind, UnitKind::Boss(_)) {
                    director.boss_defeated = true;
                    director.boss_hp = 0.0;
                    stats.commits_earned += 120;
                    stats.last_advisory =
                        Some("BOSS DEFEATED! Clear remaining hostiles!".to_string());
                    stats.advisory_timer = 3.0;
                    feedback.write(SimFeedback::CveNeutralized { pos: pos.current });
                    feedback.write(SimFeedback::BossDefeatedSlowMo { pos: pos.current });
                } else if matches!(
                    unit.kind,
                    UnitKind::KernelOgre
                        | UnitKind::BufferOverflowRam
                        | UnitKind::RansomwareWarden
                        | UnitKind::BotnetHiveNode
                        | UnitKind::CryptoMinerRig
                ) {
                    stats.commits_earned += 14;
                    garrison.reinforce_progress = garrison.reinforce_progress.saturating_add(3);
                } else if matches!(
                    unit.kind,
                    UnitKind::Root2ShellElite | UnitKind::DirtyWrapRoot
                ) {
                    stats.cves_neutralized += 1;
                    stats.commits_earned += 25 * cve_commit_mult;
                    garrison.reinforce_progress = garrison.reinforce_progress.saturating_add(3);
                    feedback.write(SimFeedback::CveNeutralized { pos: pos.current });
                }
                if unit.kind == UnitKind::ForkBombImp
                    && unit.last_hit_weapon != Some(crate::components::WeaponKind::RmRfPlasma)
                    && unit.chill_timer <= 0.0
                {
                    uaf_echo_spawns.push(Vec2::new(pos.current.x - 0.75, pos.current.y));
                    uaf_echo_spawns.push(Vec2::new(pos.current.x + 0.75, pos.current.y));
                }
                if matches!(unit.kind, UnitKind::DrmLock | UnitKind::BloatwareCube)
                    && !memory_safe_killed.contains(&entity)
                    && rng.0.random_bool(0.18)
                {
                    uaf_echo_spawns.push(pos.current);
                }
            }
            commands.entity(entity).despawn();
        } else if unit.team == Team::Enemy {
            alive_enemies += 1;
            if matches!(unit.kind, UnitKind::Boss(_)) {
                boss_alive_hp = Some((unit.hp, unit.max_hp));
            }
        }
    }

    if let Some((bhp, bmax)) = boss_alive_hp {
        director.boss_hp = bhp;
        director.boss_max_hp = bmax.max(1.0);
    }

    // Defeating enemies steadily reinforces your unified Tux Squad (+1 Tux per threshold)!
    while garrison.reinforce_progress >= garrison.reinforce_threshold {
        garrison.reinforce_progress -= garrison.reinforce_threshold;
        if garrison.active_count > 0 && garrison.active_count < garrison.max_slots {
            garrison.active_count += 1;
            feedback.write(SimFeedback::DefenderDeployed { pos: squad_center });
        }
    }

    let max_enemies = config.max_units_per_team;
    for echo_pos in uaf_echo_spawns {
        if alive_enemies >= max_enemies {
            break;
        }
        alive_enemies += 1;
        let echo = SwarmUnit::spawn_stats(
            Team::Enemy,
            UnitKind::UafEcho,
            false,
            rng.0.random_range(0.0..std::f32::consts::TAU),
        );
        let clamped_x = echo_pos
            .x
            .clamp(-config.lane_half_width + 0.6, config.lane_half_width - 0.6);
        commands.spawn((
            echo,
            SimPosition::new(Vec2::new(clamped_x, echo_pos.y)),
            SimVelocity(Vec2::new(0.0, 5.6)),
        ));
    }

    let wave_boss_victory =
        director.active && director.boss_spawned && director.boss_defeated && alive_enemies == 0;

    if wave_boss_victory || base_destroyed {
        let raw_bonus = 120 + (stats.level_index as u32) * 25;
        let mult = season.modifiers().commits_mult
            * endless.commits_mult()
            * res.upgrades.commits_bonus_mult();
        stats.commits_earned += (raw_bonus as f32 * mult).round() as u32;
        // 3-Star Stage Rating: ★ Cleared, ★★ Healthy Squad (>= 6 Tuxes), ★★★ Zero Power-Downs Hit!
        let mut stars = 1_u8;
        if garrison.active_count >= 6 {
            stars += 1;
            if stats.powerdowns_hit == 0 {
                stars += 1;
            }
        }
        stats.stars_earned = stars;
        next_state.set(MatchState::Victory);
    } else if player_breached {
        next_state.set(MatchState::KernelPanic);
    }
}
