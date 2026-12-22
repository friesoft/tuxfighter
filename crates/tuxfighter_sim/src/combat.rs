use bevy::prelude::*;
use rand::Rng;

use crate::components::{
    EnemyBase, MatchState, MatchStats, SimConfig, SimFeedback, SimPosition, SimVelocity, SwarmUnit,
    Team, UnitKind,
};
use crate::cve::escalate_dirty_wrap;
use crate::gates::SimRng;
use crate::heroes::HeroLoadout;
use crate::spatial_hash::SpatialHashGrid;

/// Resolves opposing team clashes, Enemy Base damage, TCP Use-After-Free echoes, and Win/Lose conditions.
#[allow(clippy::too_many_arguments)]
pub fn resolve_combat_and_victory(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    loadout: Res<HeroLoadout>,
    grid: Res<SpatialHashGrid>,
    mut rng: ResMut<SimRng>,
    mut units_q: Query<(Entity, &mut SwarmUnit, &SimPosition)>,
    mut base_q: Query<(&mut EnemyBase, &SimPosition)>,
    mut stats: ResMut<MatchStats>,
    mut next_state: ResMut<NextState<MatchState>>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = time.delta_secs();
    stats.elapsed_secs += dt;
    stats.advisory_timer = (stats.advisory_timer - dt).max(0.0);

    let mods = loadout.modifiers();

    // 1. Collect pairwise damage between nearby opposing units via spatial hash.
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

                    // Dirty Wrap escalates if it clashes with an unhardened friendly unit.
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

    // 2. Check Friendly units hitting Enemy Base and Enemy units breaching the player line.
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
                    // Regular units sacrifice into the monolith on impact; Champions deal sustained hits.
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

    // 3. Despawn defeated units and track rewards + CVE-2026-98432 UAF echo spawns.
    for (entity, unit, pos) in &units_q {
        if unit.hp <= 0.0 {
            if unit.team == Team::Enemy {
                stats.enemies_defeated += 1;
                stats.commits_earned += 2;
                if matches!(
                    unit.kind,
                    UnitKind::Root2ShellElite | UnitKind::DirtyWrapRoot
                ) {
                    stats.cves_neutralized += 1;
                    stats.commits_earned += 25;
                }
                // TCP Use-After-Free (CVE-2026-98432): DrmLock/Bloatware has a small chance
                // to leave a fragile glitch echo unless killed with Rust memory-safety!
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
        stats.commits_earned += 100;
        next_state.set(MatchState::Victory);
    } else if player_breached {
        next_state.set(MatchState::KernelPanic);
    }
}
