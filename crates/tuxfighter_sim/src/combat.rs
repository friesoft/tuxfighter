use bevy::prelude::*;
use rand::Rng;

use crate::components::{
    CaptureRelay, EnemyBase, MatchState, MatchStats, SimConfig, SimFeedback, SimPosition,
    SimVelocity, SwarmUnit, Team, UnitKind,
};
use crate::cve::escalate_dirty_wrap;
use crate::endless::{EndlessRunState, StageMutator};
use crate::gates::SimRng;
use crate::heroes::HeroLoadout;
use crate::seasons::ActiveSeason;
use crate::spatial_hash::SpatialHashGrid;

/// Resolves opposing team clashes, Capture Relays, Enemy Base damage, TCP UAF echoes, and Win/Lose.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn resolve_combat_and_victory(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    loadout: Res<HeroLoadout>,
    endless: Res<EndlessRunState>,
    season: Res<ActiveSeason>,
    grid: Res<SpatialHashGrid>,
    mut rng: ResMut<SimRng>,
    mut units_q: Query<(Entity, &mut SwarmUnit, &SimPosition)>,
    mut relays_q: Query<(&mut CaptureRelay, &SimPosition), Without<SwarmUnit>>,
    mut base_q: Query<(&mut EnemyBase, &SimPosition), (Without<SwarmUnit>, Without<CaptureRelay>)>,
    mut stats: ResMut<MatchStats>,
    mut next_state: ResMut<NextState<MatchState>>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = time.delta_secs();
    stats.elapsed_secs += dt;
    stats.advisory_timer = (stats.advisory_timer - dt).max(0.0);

    let mods = loadout.modifiers();
    let relay_spawn_interval = if endless.has_mutator(StageMutator::RelayRush) {
        1.55
    } else {
        2.8
    };

    // 1. Pairwise damage via spatial hash.
    let mut damages: Vec<(Entity, f32, bool)> = Vec::new();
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
                    damages.push((other, dealt, memory_safe_hit));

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

    for entity in escalate_targets {
        if let Ok((_, mut unit, _)) = units_q.get_mut(entity) {
            escalate_dirty_wrap(&mut unit);
        }
    }

    let mut memory_safe_killed: Vec<Entity> = Vec::new();
    for (target, dmg, safe_hit) in damages {
        if let Ok((_, mut unit, _)) = units_q.get_mut(target) {
            unit.hp -= dmg;
            if safe_hit && unit.hp <= 0.0 {
                memory_safe_killed.push(target);
            }
        }
    }

    // 2. Intermediate Capture Relays: enemy relays take damage from friendly units; captured relays
    //    periodically spawn bonus Mini-Tux reinforcements!
    let mut relay_reinforcements: Vec<Vec2> = Vec::new();
    let friendly_count = units_q
        .iter()
        .filter(|(_, u, _)| u.team == Team::Friendly)
        .count();
    let friendly_strength_total: u32 = units_q
        .iter()
        .filter(|(_, u, _)| u.team == Team::Friendly)
        .map(|(_, u, _)| u.strength as u32)
        .sum();
    stats.peak_friendly_swarm = stats
        .peak_friendly_swarm
        .max(friendly_strength_total.max(friendly_count as u32));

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
                relay.spawn_timer = 1.0;
                stats.relays_captured += 1;
                stats.commits_earned += 35;
                stats.last_advisory =
                    Some("RELAY CAPTURED! Spawning Tux Reinforcements!".to_string());
                stats.advisory_timer = 2.6;
                feedback.write(SimFeedback::RelayCaptured {
                    pos: relay_pos.current,
                });
            }
        } else {
            relay.spawn_timer -= dt;
            if relay.spawn_timer <= 0.0 {
                relay.spawn_timer = relay_spawn_interval;
                if friendly_count + relay_reinforcements.len() < config.max_units_per_team {
                    relay_reinforcements.push(relay_pos.current + Vec2::new(0.0, -0.9));
                }
            }
        }
    }

    for pos in relay_reinforcements {
        let u = SwarmUnit::spawn_stats(
            Team::Friendly,
            loadout.swarm_unit_kind(),
            mods.spawn_hardened,
            rng.0.random_range(0.0..std::f32::consts::TAU),
        );
        let speed = u.speed;
        commands.spawn((
            u,
            SimPosition::new(pos),
            SimVelocity(Vec2::new(0.0, -speed)),
        ));
        stats.friendly_spawned += 1;
    }

    // 3. Friendly units hitting Enemy Base & Enemy units breaching player defense line.
    let mut player_breached = false;
    let mut base_destroyed = false;
    let mut uaf_echo_spawns: Vec<Vec2> = Vec::new();

    if let Ok((mut base, base_pos)) = base_q.single_mut() {
        let mut damaged_base = false;

        for (_entity, mut unit, pos) in &mut units_q {
            if unit.hp <= 0.0 {
                continue;
            }
            if unit.team == Team::Friendly {
                let reach = base.radius + unit.radius + 0.25;
                if pos.current.distance_squared(base_pos.current) <= reach * reach
                    || pos.current.y <= config.enemy_base_z + 0.6
                {
                    let burst = if matches!(unit.kind, UnitKind::Champion(_)) {
                        unit.effective_dps() * 1.6
                    } else {
                        unit.effective_dps() * 0.9
                    };
                    base.hp = (base.hp - burst).max(0.0);
                    damaged_base = true;
                    if !matches!(unit.kind, UnitKind::Champion(_)) {
                        unit.hp = 0.0;
                    } else {
                        unit.hp -= 55.0 * dt;
                    }
                }
            } else if pos.current.y >= config.player_z {
                player_breached = true;
            }
        }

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

    // 4. Despawn defeated units and track rewards + CVE-2026-98432 UAF echo spawns.
    let cve_commit_mult = endless.cve_commit_mult();
    for (entity, unit, pos) in &units_q {
        if unit.hp <= 0.0 {
            feedback.write(SimFeedback::UnitDefeated {
                pos: pos.current,
                team: unit.team,
            });
            if unit.team == Team::Enemy {
                stats.enemies_defeated += 1;
                stats.commits_earned += 2;
                if matches!(
                    unit.kind,
                    UnitKind::Root2ShellElite | UnitKind::DirtyWrapRoot
                ) {
                    stats.cves_neutralized += 1;
                    stats.commits_earned += 25 * cve_commit_mult;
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
        }
    }

    for echo_pos in uaf_echo_spawns {
        let echo = SwarmUnit::spawn_stats(
            Team::Enemy,
            UnitKind::UafEcho,
            false,
            rng.0.random_range(0.0..std::f32::consts::TAU),
        );
        commands.spawn((
            echo,
            SimPosition::new(echo_pos),
            SimVelocity(Vec2::new(0.0, 6.0)),
        ));
    }

    if base_destroyed {
        let raw_bonus = 100 + (stats.level_index as u32) * 20;
        let mult = season.modifiers().commits_mult * endless.commits_mult();
        stats.commits_earned += (raw_bonus as f32 * mult).round() as u32;
        next_state.set(MatchState::Victory);
    } else if player_breached {
        next_state.set(MatchState::KernelPanic);
    }
}
