use bevy::prelude::*;

use super::segment_circle_hit;
use crate::components::{
    DefenseGarrison, ExplosiveBarrel, GoldenLootBug, MatchStats, PlayerLauncher, Projectile,
    RollingBomb, SimConfig, SimFeedback, SimPosition, SwarmUnit, Team, WeaponKind,
};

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
                        if !stats.stage_weapons.contains(&garrison.weapon) {
                            stats.stage_weapons.push(garrison.weapon);
                        }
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
                unit.hp -= 340.0;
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
                if garrison.is_shield_active() {
                    feedback.write(SimFeedback::DefenderClash {
                        defender_pos: squad_center,
                        enemy_pos: pos.current,
                        defender_fell: false,
                    });
                } else {
                    let loss = if garrison.hardened_timer > 0.0 { 1 } else { 2 };
                    garrison.active_count = garrison.active_count.saturating_sub(loss).max(1);
                    stats.flow_streak = 0;
                    feedback.write(SimFeedback::DefenderClash {
                        defender_pos: squad_center,
                        enemy_pos: pos.current,
                        defender_fell: true,
                    });
                }
            }
            feedback.write(SimFeedback::BarrelExploded {
                pos: pos.current,
                radius: 2.5,
            });
            commands.entity(ent).despawn();
        }
    }
}
