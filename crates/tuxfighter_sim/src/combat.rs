use bevy::prelude::*;
use rand::Rng;

use crate::components::{
    CaptureRelay, DefenderSentinel, DefenseGarrison, EnemyBase, ExplosiveBarrel, Gate, GateKind,
    GoldenLootBug, LaneObstacle, MatchState, MatchStats, PlayerLauncher, Projectile, RollingBomb,
    RunPerkKind, RunPerks, SimConfig, SimFeedback, SimPosition, SimVelocity, SwarmUnit, Team,
    UnitKind, WaveDirector, WeaponKind,
};
use crate::cve::escalate_dirty_wrap;
use crate::endless::{EndlessRunState, StageMutator};
use crate::gates::SimRng;
use crate::heroes::HeroLoadout;
use crate::powerups::ActivePowerUps;
use crate::seasons::ActiveSeason;
use crate::spatial_hash::SpatialHashGrid;

/// Continuous swept segment-to-circle intersection test so fast plasma bolts NEVER tunnel through
/// or fail to hit an enemy regardless of framerate or lane position.
fn segment_circle_hit(p0: Vec2, p1: Vec2, center: Vec2, radius: f32) -> bool {
    let seg = p1 - p0;
    let len_sq = seg.length_squared();
    let closest = if len_sq < 1e-6 {
        p0
    } else {
        let t = ((center - p0).dot(seg) / len_sq).clamp(0.0, 1.0);
        p0 + seg * t
    };
    closest.distance_squared(center) <= radius * radius
}

/// Swept segment-vs-AABB hit test so solid armored `LaneObstacle` walls reliably block shots.
fn segment_aabb_hit(p0: Vec2, p1: Vec2, center: Vec2, half: Vec2, pad: f32) -> bool {
    let min = center - half - Vec2::splat(pad);
    let max = center + half + Vec2::splat(pad);
    let d = p1 - p0;
    let mut tmin = 0.0_f32;
    let mut tmax = 1.0_f32;
    for (p, dir, lo, hi) in [(p0.x, d.x, min.x, max.x), (p0.y, d.y, min.y, max.y)] {
        if dir.abs() < 1e-6 {
            if p < lo || p > hi {
                return false;
            }
        } else {
            let inv = 1.0 / dir;
            let mut t1 = (lo - p) * inv;
            let mut t2 = (hi - p) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return false;
            }
        }
    }
    true
}

/// Resolves projectile hits on Explosive Red Barrels (chain-reaction explosions!), Golden Loot Bug
/// chases, and Boss Rolling Bombs (shootable or dodgeable!).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn resolve_barrels_bugs_and_bombs(
    mut commands: Commands,
    config: Res<SimConfig>,
    mut garrison: ResMut<DefenseGarrison>,
    mut stats: ResMut<MatchStats>,
    launcher_q: Query<&PlayerLauncher>,
    projectiles_q: Query<(Entity, &Projectile, &SimPosition)>,
    mut barrels_q: Query<
        (Entity, &mut ExplosiveBarrel, &SimPosition),
        (
            Without<Projectile>,
            Without<GoldenLootBug>,
            Without<RollingBomb>,
            Without<SwarmUnit>,
        ),
    >,
    mut bugs_q: Query<
        (Entity, &mut GoldenLootBug, &SimPosition),
        (
            Without<Projectile>,
            Without<ExplosiveBarrel>,
            Without<RollingBomb>,
            Without<SwarmUnit>,
        ),
    >,
    mut bombs_q: Query<
        (Entity, &mut RollingBomb, &SimPosition),
        (
            Without<Projectile>,
            Without<ExplosiveBarrel>,
            Without<GoldenLootBug>,
            Without<SwarmUnit>,
        ),
    >,
    mut units_q: Query<
        (&mut SwarmUnit, &SimPosition),
        (
            Without<Projectile>,
            Without<ExplosiveBarrel>,
            Without<GoldenLootBug>,
            Without<RollingBomb>,
        ),
    >,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let mut exploded_barrels: Vec<(Entity, Vec2, f32)> = Vec::new();
    let mut consumed_bolts: Vec<Entity> = Vec::new();

    for (bolt_ent, bolt, bpos) in &projectiles_q {
        let p0 = bpos.previous;
        let p1 = bpos.current;
        let mut hit = false;

        // 1. Explosive Red Barrels
        for (ent, mut barrel, pos) in &mut barrels_q {
            if barrel.hp <= 0.0 {
                continue;
            }
            if segment_circle_hit(p0, p1, pos.current, barrel.radius + bolt.radius + 0.25) {
                barrel.hp -= bolt.damage;
                barrel.hit_timer = 0.14;
                feedback.write(SimFeedback::ProjectileHit {
                    pos: pos.current,
                    positive: false,
                });
                if barrel.hp <= 0.0 {
                    exploded_barrels.push((ent, pos.current, barrel.blast_radius));
                }
                hit = true;
                break;
            }
        }

        // 2. Golden Loot Bug
        if !hit {
            for (ent, mut bug, pos) in &mut bugs_q {
                if bug.hp <= 0.0 {
                    continue;
                }
                if segment_circle_hit(p0, p1, pos.current, bug.radius + bolt.radius + 0.30) {
                    bug.hp -= bolt.damage;
                    bug.hit_timer = 0.12;
                    feedback.write(SimFeedback::ProjectileHit {
                        pos: pos.current,
                        positive: true,
                    });
                    if bug.hp <= 0.0 {
                        let bonus = 85 * stats.flow_mult().min(2);
                        stats.commits_earned += bonus;
                        // Upgrade weapon 1 tier if below top tier!
                        garrison.weapon = match garrison.weapon {
                            WeaponKind::PingPistol => WeaponKind::ShPeaShooter,
                            WeaponKind::ShPeaShooter => WeaponKind::GrepTriSpread,
                            WeaponKind::GrepTriSpread => WeaponKind::GccRailgun,
                            WeaponKind::GccRailgun => WeaponKind::SystemdMinigun,
                            WeaponKind::SystemdMinigun | WeaponKind::RmRfPlasma => {
                                WeaponKind::RmRfPlasma
                            }
                        };
                        stats.last_advisory = Some(format!(
                            "GOLDEN BUG CAUGHT! +{bonus}c & {}!",
                            garrison.weapon.hud_label()
                        ));
                        stats.advisory_timer = 3.2;
                        feedback.write(SimFeedback::LootBugCaught {
                            pos: pos.current,
                            commits: bonus,
                        });
                        commands.entity(ent).despawn();
                    }
                    hit = true;
                    break;
                }
            }
        }

        // 3. Shootable Boss Rolling Bombs
        if !hit {
            for (ent, mut bomb, pos) in &mut bombs_q {
                if bomb.hp <= 0.0 {
                    continue;
                }
                if segment_circle_hit(p0, p1, pos.current, bomb.radius + bolt.radius + 0.25) {
                    bomb.hp -= bolt.damage;
                    feedback.write(SimFeedback::ProjectileHit {
                        pos: pos.current,
                        positive: true,
                    });
                    if bomb.hp <= 0.0 {
                        stats.commits_earned += 15;
                        feedback.write(SimFeedback::BarrelExploded {
                            pos: pos.current,
                            radius: 2.2,
                        });
                        commands.entity(ent).despawn();
                    }
                    hit = true;
                    break;
                }
            }
        }

        if hit {
            consumed_bolts.push(bolt_ent);
        }
    }

    for bolt_ent in consumed_bolts {
        commands.entity(bolt_ent).despawn();
    }

    // Chain-reaction Barrel Explosions!
    let mut chain_queue = exploded_barrels;
    let mut processed = 0_usize;
    while processed < chain_queue.len() {
        let (barrel_ent, blast_pos, blast_radius) = chain_queue[processed];
        processed += 1;
        let r_sq = blast_radius * blast_radius;

        for (mut unit, upos) in &mut units_q {
            if unit.team == Team::Enemy
                && unit.hp > 0.0
                && upos.current.distance_squared(blast_pos) <= r_sq
            {
                unit.hp -= 220.0;
            }
        }
        // Trigger neighboring barrels in blast radius for epic chain reactions!
        for (other_ent, mut other_barrel, opos) in &mut barrels_q {
            if other_ent != barrel_ent
                && other_barrel.hp > 0.0
                && opos.current.distance_squared(blast_pos) <= r_sq
            {
                other_barrel.hp = 0.0;
                chain_queue.push((other_ent, opos.current, other_barrel.blast_radius));
            }
        }

        stats.commits_earned += 25;
        feedback.write(SimFeedback::BarrelExploded {
            pos: blast_pos,
            radius: blast_radius,
        });
        commands.entity(barrel_ent).despawn();
    }

    // Rolling Bomb vs Tux Squad collision
    let squad_center = launcher_q
        .single()
        .ok()
        .map(|l| Vec2::new(l.x, config.player_z - 0.85))
        .unwrap_or(Vec2::new(0.0, config.player_z - 0.85));
    let squad_r = garrison.squad_collision_radius();
    for (ent, bomb, pos) in &bombs_q {
        if bomb.hp <= 0.0 {
            continue;
        }
        let hit_r = squad_r + bomb.radius;
        if pos.current.distance_squared(squad_center) <= hit_r * hit_r {
            if garrison.active_count > 0 {
                let loss = if garrison.hardened_timer > 0.0 { 1 } else { 2 };
                garrison.active_count = garrison.active_count.saturating_sub(loss).max(1);
                stats.flow_streak = 0;
                feedback.write(SimFeedback::DefenderClash {
                    defender_pos: squad_center,
                    enemy_pos: pos.current,
                    defender_fell: true,
                });
            }
            feedback.write(SimFeedback::BarrelExploded {
                pos: pos.current,
                radius: 2.5,
            });
            commands.entity(ent).despawn();
        }
    }
}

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
    launcher_q: Query<&PlayerLauncher>,
    mut projectiles_q: Query<(Entity, &mut Projectile, &SimPosition, &mut SimVelocity)>,
    mut units_q: Query<
        (Entity, &mut SwarmUnit, &mut SimPosition),
        (Without<Projectile>, Without<LaneObstacle>),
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
    let mut destroyed_walls: Vec<(Entity, Vec2, Vec2)> = Vec::new();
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
                    destroyed_walls.push((obs_ent, opos.current, obs.half_extents));
                }
                consumed = true;
                break;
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
                    let mut effective_dmg = bolt.damage;
                    if matches!(unit.kind, UnitKind::Boss(_)) && director.boss_shield_hp > 0.0 {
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
                    }

                    let applied = unit.hp.min(effective_dmg).max(0.0);
                    unit.hp -= effective_dmg;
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
                        arc_unit.hp -= bolt.damage * 0.60;
                        if bolt.cryo {
                            arc_unit.chill_timer = arc_unit.chill_timer.max(1.8);
                        }
                        feedback.write(SimFeedback::ProjectileHit {
                            pos: arc_pos,
                            positive: true,
                        });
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
                            let applied = other_unit.hp.min(splash_dmg).max(0.0);
                            other_unit.hp -= splash_dmg;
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
                        gate.hit_accumulator += bolt.damage;
                        gate.pulse_timer = 0.22;
                        if gate.hit_accumulator >= 30.0 {
                            gate.hit_accumulator -= 30.0;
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

    for (obs_ent, pos, half_extents) in destroyed_walls {
        stats.commits_earned += 35;
        if garrison.active_count > 0 && garrison.active_count < garrison.max_slots {
            garrison.active_count += 1;
            feedback.write(SimFeedback::DefenderDeployed { pos });
        }
        // Tactical Firewall Breach shockwave blasts enemies hiding behind the solid wall!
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
        stats.advisory_timer = 2.4;
        feedback.write(SimFeedback::ObstacleDestroyed { pos, half_extents });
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
                    },
                    SimPosition::new(bolt_pos),
                    SimVelocity(dir * bolt_speed),
                ));
                unit.attack_anim_timer = 0.32;
                unit.special_cooldown = 0.58;
                feedback.write(SimFeedback::UnitFired { pos: bolt_pos });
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

    // 3. Intermediate Capture Relays: capturing adds +3 Tuxes to the unified Squad and periodically
    //    reinforces +1 Tux!
    for (mut relay, relay_pos) in &mut relays_q {
        if relay.owner == Team::Enemy {
            for (_, mut unit, pos) in &mut units_q {
                if unit.team != Team::Friendly || unit.hp <= 0.0 {
                    continue;
                }
                let reach = relay.radius + unit.radius + 0.25;
                if pos.current.distance_squared(relay_pos.current) <= reach * reach {
                    relay.hp -= unit.effective_dps() * dt * 2.4;
                    unit.hp -= 12.0 * dt;
                }
            }
            if relay.hp <= 0.0 {
                relay.owner = Team::Friendly;
                relay.hp = relay.max_hp;
                relay.spawn_timer = relay_spawn_interval;
                stats.relays_captured += 1;
                stats.commits_earned += 35;
                garrison.active_count = (garrison.active_count + 3).min(garrison.max_slots);
                stats.last_advisory = Some("RELAY CAPTURED! +3 Tuxes joined Squad!".to_string());
                stats.advisory_timer = 2.4;
                feedback.write(SimFeedback::RelayCaptured {
                    pos: relay_pos.current,
                });
            }
        } else {
            relay.spawn_timer -= dt;
            if relay.spawn_timer <= 0.0 {
                relay.spawn_timer = relay_spawn_interval;
                if garrison.active_count < garrison.max_slots {
                    garrison.active_count += 1;
                    feedback.write(SimFeedback::DefenderDeployed {
                        pos: relay_pos.current,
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
                        UnitKind::KernelOgre => 3,
                        UnitKind::BloatwareCube
                        | UnitKind::Root2ShellElite
                        | UnitKind::DirtyWrapRoot => 2,
                        _ => 1,
                    };
                    let loss = if garrison.hardened_timer > 0.0 {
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
            });
            if unit.team == Team::Enemy {
                stats.enemies_defeated += 1;
                stats.flow_streak = stats.flow_streak.saturating_add(1);
                stats.commits_earned += 2 * stats.flow_mult();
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
                } else if matches!(unit.kind, UnitKind::KernelOgre) {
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

    for echo_pos in uaf_echo_spawns {
        alive_enemies += 1;
        let echo = SwarmUnit::spawn_stats(
            Team::Enemy,
            UnitKind::UafEcho,
            false,
            rng.0.random_range(0.0..std::f32::consts::TAU),
        );
        commands.spawn((
            echo,
            SimPosition::new(echo_pos),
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
