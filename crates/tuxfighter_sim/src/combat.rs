use bevy::prelude::*;
use rand::Rng;

use crate::components::{
    CaptureRelay, DefenderSentinel, DefenseGarrison, EnemyBase, MatchState, MatchStats, SimConfig,
    SimFeedback, SimPosition, SimVelocity, SwarmUnit, Team, UnitKind,
};
use crate::cve::escalate_dirty_wrap;
use crate::endless::{EndlessRunState, StageMutator};
use crate::gates::SimRng;
use crate::heroes::HeroLoadout;
use crate::seasons::ActiveSeason;
use crate::spatial_hash::SpatialHashGrid;

/// Resolves opposing team clashes, Capture Relays, Defender Sentinel interceptions & buildup,
/// Enemy Base damage, TCP UAF echoes, and Win/Lose.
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
    mut garrison: ResMut<DefenseGarrison>,
    mut units_q: Query<(Entity, &mut SwarmUnit, &mut SimPosition)>,
    mut defenders_q: Query<
        (Entity, &mut DefenderSentinel, &SimPosition),
        (
            Without<SwarmUnit>,
            Without<CaptureRelay>,
            Without<EnemyBase>,
        ),
    >,
    mut relays_q: Query<
        (&mut CaptureRelay, &SimPosition),
        (Without<SwarmUnit>, Without<DefenderSentinel>),
    >,
    mut base_q: Query<
        (&mut EnemyBase, &SimPosition),
        (
            Without<SwarmUnit>,
            Without<CaptureRelay>,
            Without<DefenderSentinel>,
        ),
    >,
    mut stats: ResMut<MatchStats>,
    mut next_state: ResMut<NextState<MatchState>>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = time.delta_secs();
    stats.elapsed_secs += dt;
    stats.advisory_timer = (stats.advisory_timer - dt).max(0.0);

    // Tick Defender Sentinel animation timers.
    for (_, mut def, _) in &mut defenders_q {
        def.lunge_timer = (def.lunge_timer - dt).max(0.0);
        def.deploy_timer = (def.deploy_timer - dt).max(0.0);
        def.hit_timer = (def.hit_timer - dt).max(0.0);
    }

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
    //    periodically spawn bonus Mini-Tux reinforcements and also deploy a Defender Sentinel!
    let mut relay_reinforcements: Vec<Vec2> = Vec::new();
    let mut pending_defender_spawns: usize = 0;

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
                pending_defender_spawns += 1;
                stats.last_advisory = Some("RELAY CAPTURED! +1 Tux Defender!".to_string());
                stats.advisory_timer = 2.4;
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

    // 3. Friendly units hitting Enemy Base & Enemy units engaging Defender Sentinels / breaching.
    let mut player_breached = false;
    let mut base_destroyed = false;
    let mut uaf_echo_spawns: Vec<Vec2> = Vec::new();
    let defense_line_z = config.player_z - 2.05;

    let mut damaged_base = false;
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
        } else if pos.current.y >= defense_line_z {
            // Find the nearest standing Defender Sentinel to intercept the breaching enemy!
            let mut best_defender: Option<(Entity, f32)> = None;
            for (def_entity, def, def_pos) in &defenders_q {
                if def.hp <= 0.0 {
                    continue;
                }
                let dx = (def_pos.current.x - pos.current.x).abs();
                if best_defender.is_none_or(|(_, best_dx)| dx < best_dx) {
                    best_defender = Some((def_entity, dx));
                }
            }

            if let Some((def_entity, _)) = best_defender {
                if let Ok((_, mut def, def_pos)) = defenders_q.get_mut(def_entity) {
                    let is_heavy = matches!(
                        unit.kind,
                        UnitKind::BloatwareCube
                            | UnitKind::Root2ShellElite
                            | UnitKind::DirtyWrapRoot
                    );
                    let shield_dmg = if is_heavy { 2.0 } else { 1.0 };
                    def.hp -= shield_dmg;
                    def.lunge_timer = 0.30;
                    def.lunge_target = pos.current;
                    def.hit_timer = 0.28;

                    let defender_fell = def.hp <= 0.0;
                    feedback.write(SimFeedback::DefenderClash {
                        defender_pos: def_pos.current,
                        enemy_pos: pos.current,
                        defender_fell,
                    });

                    if is_heavy && unit.hp > 95.0 {
                        // Heavy elite survives first defender clash weakened & knocked back.
                        unit.hp -= 95.0;
                        pos.current.y -= 2.4;
                        pos.previous.y = pos.current.y;
                    } else {
                        // Standard/weakened enemy is stopped cold by the Defender!
                        unit.hp = 0.0;
                    }
                }
            } else if pos.current.y >= config.player_z {
                // Zero defenders remain and an enemy reached the undefended Launcher!
                player_breached = true;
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

    // Despawn fallen Defender Sentinels and track remaining occupied slots.
    let mut occupied = vec![false; garrison.max_slots];
    let mut alive_defenders = 0_usize;
    for (def_entity, def, _) in &defenders_q {
        if def.hp <= 0.0 {
            commands.entity(def_entity).despawn();
        } else {
            alive_defenders += 1;
            if def.slot_index < occupied.len() {
                occupied[def.slot_index] = true;
            }
        }
    }

    // 4. Despawn defeated units, charge Defender reinforcements, and spawn TCP UAF echoes.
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
                garrison.reinforce_progress = garrison.reinforce_progress.saturating_add(1);
                if matches!(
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
        }
    }

    // Build up fresh Defender Sentinels whenever reinforcement meter fills!
    while garrison.reinforce_progress >= garrison.reinforce_threshold {
        garrison.reinforce_progress -= garrison.reinforce_threshold;
        pending_defender_spawns += 1;
    }
    for _ in 0..pending_defender_spawns {
        if alive_defenders >= garrison.max_slots {
            break;
        }
        if let Some(slot) = DefenseGarrison::pick_open_slot(&occupied, garrison.max_slots) {
            occupied[slot] = true;
            alive_defenders += 1;
            let def_pos = DefenseGarrison::slot_position(slot, garrison.max_slots, &config);
            commands.spawn((DefenderSentinel::new(slot, true), SimPosition::new(def_pos)));
            feedback.write(SimFeedback::DefenderDeployed { pos: def_pos });
        }
    }
    garrison.active_count = alive_defenders;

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
