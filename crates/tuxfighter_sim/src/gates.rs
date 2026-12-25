use bevy::prelude::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::components::{
    DefenseGarrison, Gate, GateKind, MatchStats, PlayerLauncher, SimConfig, SimFeedback,
    SimPosition, SimVelocity, SwarmUnit, Team, UnitKind,
};
use crate::endless::{EndlessRunState, StageMutator};

#[derive(Resource)]
pub struct SimRng(pub ChaCha8Rng);

impl Default for SimRng {
    fn default() -> Self {
        Self(ChaCha8Rng::seed_from_u64(0x705_705_001))
    }
}

/// Scrolls gates downward along the vertical highway (+Z), oscillates swaying gates, despawns
/// gates that scroll past the bottom, and spawns fresh rhythmic scrolling gate pairs!
#[allow(clippy::too_many_arguments)]
pub fn update_gates(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    mut garrison: ResMut<DefenseGarrison>,
    mut rng: ResMut<SimRng>,
    launcher_q: Query<&PlayerLauncher>,
    mut gates_q: Query<(Entity, &mut Gate, &mut SimPosition)>,
) {
    let elapsed = time.elapsed_secs();
    let dt = time.delta_secs();
    let mut active_scrolling = 0_usize;

    for (entity, mut gate, mut pos) in &mut gates_q {
        pos.snapshot();
        if gate.scroll_speed > 0.0 {
            pos.current.y += gate.scroll_speed * dt;
            if pos.current.y > config.player_z + 2.8 {
                commands.entity(entity).despawn();
                continue;
            }
            active_scrolling += 1;
        }
        if gate.sway_amplitude > 0.0 {
            let max_x = (config.lane_half_width - gate.half_width - 0.25).max(0.0);
            let target_x = gate.origin_x
                + (elapsed * gate.sway_speed + gate.phase).sin() * gate.sway_amplitude;
            pos.current.x = target_x.clamp(-max_x, max_x);
        }
        gate.repainted_timer = (gate.repainted_timer - dt).max(0.0);
        gate.pulse_timer = (gate.pulse_timer - dt).max(0.0);
    }

    // Spawn well-spaced scrolling gate choice pairs during active battles (no clutter!).
    if launcher_q.is_empty() {
        return;
    }
    garrison.gate_wave_timer -= dt;
    if garrison.gate_wave_timer <= 0.0 {
        garrison.gate_wave_timer = 12.0;
        if active_scrolling < 2 {
            garrison.gate_wave_seq = garrison.gate_wave_seq.wrapping_add(1);
            let seq = garrison.gate_wave_seq;
            let row_group = (seq as u16).max(1);
            let z = config.enemy_base_z + 2.0;
            let flip = rng.0.random_bool(0.5);
            let left_x = if flip { -3.35 } else { 3.35 };
            let right_x = -left_x;

            let good_kind = match seq % 4 {
                0 => GateKind::Multiply(2),
                1 => GateKind::Add(2),
                2 => GateKind::Livepatch,
                _ => GateKind::Add(3),
            };
            let risky_kind = match seq % 4 {
                0 => GateKind::Subtract(4),
                1 => GateKind::TrojanXz {
                    disguised_mult: 2,
                    cleansed: false,
                },
                2 => GateKind::Divide(2),
                _ => GateKind::Subtract(5),
            };

            let id_a = ((seq * 2) % 60) as u8;
            let id_b = ((seq * 2 + 1) % 60) as u8;
            commands.spawn((
                Gate {
                    id: id_a,
                    kind: good_kind,
                    half_width: 2.55,
                    depth: 0.78,
                    origin_x: left_x,
                    sway_amplitude: 0.0,
                    sway_speed: 0.0,
                    phase: 0.0,
                    scroll_speed: 2.65,
                    hit_accumulator: 0.0,
                    row_group,
                    repainted_timer: 0.0,
                    pulse_timer: 0.0,
                    trigger_count: 0,
                },
                SimPosition::new(Vec2::new(left_x, z)),
            ));
            commands.spawn((
                Gate {
                    id: id_b,
                    kind: risky_kind,
                    half_width: 2.55,
                    depth: 0.78,
                    origin_x: right_x,
                    sway_amplitude: 0.0,
                    sway_speed: 0.0,
                    phase: 0.0,
                    scroll_speed: 2.65,
                    hit_accumulator: 0.0,
                    row_group,
                    repainted_timer: 0.0,
                    pulse_timer: 0.0,
                    trigger_count: 0,
                },
                SimPosition::new(Vec2::new(right_x, z)),
            ));
        }
    }
}

/// Applies scrolling gates (`x2`, `+N`, `-N`, `/2`, `LIVEPATCH`, `XZ x3?`) ONCE when touched by
/// the player's unified Tux Squad and **IMMEDIATELY VANISHES** the gate (and its paired choice row)!
/// Also preserves legacy friendly `SwarmUnit` gate crossing for unit tests and Hero Champions.
#[allow(clippy::too_many_arguments)]
pub fn process_gate_crossings(
    mut commands: Commands,
    config: Res<SimConfig>,
    upgrades: Res<crate::components::RepositoryUpgrades>,
    mut endless: ResMut<EndlessRunState>,
    mut garrison: ResMut<DefenseGarrison>,
    mut rng: ResMut<SimRng>,
    launcher_q: Query<&PlayerLauncher>,
    mut gates_q: Query<(Entity, &mut Gate, &SimPosition)>,
    mut units_q: Query<(Entity, &mut SwarmUnit, &SimPosition)>,
    mut stats: ResMut<MatchStats>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let bonus_clones = endless.bonus_gate_clones() + upgrades.bonus_gate_tux();
    let mirror_gates = endless.has_mutator(StageMutator::MirrorGates);

    // 1. Unified Tux Squad touching a scrolling gate -> apply ONCE & VANISH the gate!
    let mut vanished_entities: Vec<Entity> = Vec::new();
    let mut vanished_groups: Vec<u16> = Vec::new();
    let mut ambush_spawns: Vec<Vec2> = Vec::new();

    if let Ok(launcher) = launcher_q.single()
        && garrison.active_count > 0
    {
        let squad_z = config.player_z - 0.85;
        let squad_r = garrison.squad_collision_radius().min(2.0);

        for (gate_entity, mut gate, gate_pos) in &mut gates_q {
            if vanished_entities.contains(&gate_entity)
                || (gate.row_group > 0 && vanished_groups.contains(&gate.row_group))
            {
                continue;
            }

            let in_x = (launcher.x - gate_pos.current.x).abs() <= gate.half_width + squad_r * 0.45;
            let in_z = (gate_pos.current.y - squad_z).abs() <= gate.depth + 0.65;
            if !(in_x && in_z) {
                continue;
            }

            let repainted = gate.repainted_timer > 0.0;
            let effective_kind = if repainted {
                match gate.kind {
                    GateKind::Subtract(n) => GateKind::Add(n),
                    GateKind::Divide(n) => GateKind::Multiply(n),
                    other => other,
                }
            } else {
                gate.kind
            };

            let mut positive = true;
            let label = effective_kind.label(repainted);

            match effective_kind {
                GateKind::Multiply(mult) if mult > 1 => {
                    let next = (garrison.active_count.saturating_mul(mult as usize) + bonus_clones)
                        .min(garrison.max_slots);
                    garrison.active_count = next.max(1);
                    feedback.write(SimFeedback::DefenderDeployed {
                        pos: Vec2::new(launcher.x, squad_z),
                    });
                }
                GateKind::Add(add_n) if add_n > 0 => {
                    let next = (garrison.active_count + add_n as usize + bonus_clones)
                        .min(garrison.max_slots);
                    garrison.active_count = next.max(1);
                    feedback.write(SimFeedback::DefenderDeployed {
                        pos: Vec2::new(launcher.x, squad_z),
                    });
                }
                GateKind::Subtract(sub_n) if sub_n > 0 => {
                    if !garrison.is_shield_active() {
                        positive = false;
                        let loss = if garrison.hardened_timer > 0.0 {
                            (sub_n as usize).div_ceil(2)
                        } else {
                            sub_n as usize
                        };
                        garrison.active_count = garrison.active_count.saturating_sub(loss).max(1);
                    }
                }
                GateKind::Divide(div_n) if div_n > 1 => {
                    if !garrison.is_shield_active() {
                        positive = false;
                        garrison.active_count = (garrison.active_count / (div_n as usize)).max(1);
                    }
                }
                GateKind::Livepatch => {
                    garrison.hardened_timer = garrison
                        .hardened_timer
                        .max(10.0 * upgrades.shield_duration_mult());
                    garrison.active_count = (garrison.active_count + 1).min(garrison.max_slots);
                    stats.last_advisory = Some("LIVEPATCH ACTIVE! Squad Shielded!".to_string());
                    stats.advisory_timer = 2.2;
                }
                GateKind::TrojanXz {
                    disguised_mult,
                    cleansed,
                } => {
                    if cleansed || garrison.hardened_timer > 0.0 || garrison.is_shield_active() {
                        let next = (garrison
                            .active_count
                            .saturating_mul(disguised_mult.max(2) as usize)
                            + bonus_clones)
                            .min(garrison.max_slots);
                        garrison.active_count = next.max(1);
                        feedback.write(SimFeedback::DefenderDeployed {
                            pos: Vec2::new(launcher.x, squad_z),
                        });
                    } else if endless.ebpf_shields_remaining > 0 {
                        endless.ebpf_shields_remaining -= 1;
                        stats.cves_neutralized += 1;
                        let next = (garrison.active_count + disguised_mult as usize)
                            .min(garrison.max_slots);
                        garrison.active_count = next;
                        stats.last_advisory =
                            Some("eBPF Auto-Patch cleansed XZ Backdoor gate!".to_string());
                        stats.advisory_timer = 2.4;
                        feedback.write(SimFeedback::CveNeutralized {
                            pos: gate_pos.current,
                        });
                    } else {
                        positive = false;
                        garrison.active_count = garrison.active_count.saturating_sub(2).max(1);
                        ambush_spawns.push(gate_pos.current + Vec2::new(0.0, -3.2));
                        let headline =
                            "XZ Backdoor (CVE-2024-3094)! Shoot XZ gates to cleanse!".to_string();
                        stats.last_advisory = Some(headline.clone());
                        stats.advisory_timer = 2.6;
                        feedback.write(SimFeedback::CveAdvisory {
                            cve_id: "CVE-2024-3094".to_string(),
                            headline,
                        });
                    }
                }
                _ => {}
            }

            gate.trigger_count = gate.trigger_count.saturating_add(1);
            feedback.write(SimFeedback::GateTriggered {
                pos: gate_pos.current,
                label,
                positive,
            });
            vanished_entities.push(gate_entity);
            if gate.row_group > 0 {
                vanished_groups.push(gate.row_group);
            }
        }
    }

    // Despawn applied gates AND any paired choice sibling in the same row_group!
    for (gate_entity, gate, _) in &gates_q {
        if vanished_entities.contains(&gate_entity)
            || (gate.row_group > 0 && vanished_groups.contains(&gate.row_group))
        {
            commands.entity(gate_entity).despawn();
        }
    }

    for ambush_pos in ambush_spawns {
        for dx in [-1.0_f32, 0.0, 1.0] {
            let e = SwarmUnit::spawn_stats(
                Team::Enemy,
                UnitKind::TelemetryDrone,
                false,
                rng.0.random_range(0.0..std::f32::consts::TAU),
            );
            let spd = e.speed;
            commands.spawn((
                e,
                SimPosition::new(Vec2::new(
                    (ambush_pos.x + dx)
                        .clamp(-config.lane_half_width + 0.6, config.lane_half_width - 0.6),
                    ambush_pos.y,
                )),
                SimVelocity(Vec2::new(0.0, spd)),
            ));
        }
    }

    // 2. Legacy SwarmUnit gate crossings (for Hero Champions and headless unit tests).
    let mut friendly_count = units_q
        .iter()
        .filter(|(_, u, _)| u.team == Team::Friendly)
        .count();
    let mut pending_spawns: Vec<(SwarmUnit, Vec2, Vec2)> = Vec::new();
    let mut despawns: Vec<Entity> = Vec::new();

    for (gate_entity, mut gate, gate_pos) in &mut gates_q {
        if vanished_entities.contains(&gate_entity)
            || (gate.row_group > 0 && vanished_groups.contains(&gate.row_group))
        {
            continue;
        }
        let gate_bit = 1_u64.checked_shl(gate.id as u32).unwrap_or(0);
        if gate_bit == 0 {
            continue;
        }
        let repainted = gate.repainted_timer > 0.0;

        for (entity, mut unit, unit_pos) in &mut units_q {
            if unit.team != Team::Friendly || (unit.passed_gates & gate_bit) != 0 {
                continue;
            }
            if matches!(unit.kind, UnitKind::Champion(_)) {
                // Champions charge straight through without consuming the player's choice gate.
                continue;
            }

            let in_x = (unit_pos.current.x - gate_pos.current.x).abs() <= gate.half_width;
            let crossed_y = (unit_pos.current.y - gate_pos.current.y).abs() <= gate.depth;
            if !(in_x && crossed_y) {
                continue;
            }

            unit.passed_gates |= gate_bit;
            gate.pulse_timer = 0.18;
            gate.trigger_count = gate.trigger_count.saturating_add(1);

            let effective_kind = if repainted {
                match gate.kind {
                    GateKind::Subtract(n) => GateKind::Add(n),
                    GateKind::Divide(n) => GateKind::Multiply(n),
                    other => other,
                }
            } else {
                gate.kind
            };

            match effective_kind {
                GateKind::Multiply(mult) if mult > 1 => {
                    let extras = (mult - 1) as usize + bonus_clones;
                    spawn_or_merge_copies(
                        &mut unit,
                        unit_pos.current,
                        extras,
                        &config,
                        &mut friendly_count,
                        &mut rng.0,
                        &mut pending_spawns,
                        &mut stats,
                    );
                }
                GateKind::Add(add_n) if add_n > 0 => {
                    let extras = (add_n.min(8) as usize) + bonus_clones;
                    spawn_or_merge_copies(
                        &mut unit,
                        unit_pos.current,
                        extras,
                        &config,
                        &mut friendly_count,
                        &mut rng.0,
                        &mut pending_spawns,
                        &mut stats,
                    );
                }
                GateKind::Subtract(sub_n) if sub_n > 0 => {
                    if unit.strength > sub_n {
                        unit.strength -= sub_n;
                    } else {
                        despawns.push(entity);
                    }
                }
                GateKind::Divide(div_n) if div_n > 1 => {
                    if unit.strength >= div_n {
                        unit.strength /= div_n;
                    } else if rng.0.random_range(0..div_n) != 0 {
                        despawns.push(entity);
                    }
                }
                GateKind::Livepatch => {
                    unit.hardened = true;
                }
                _ => {}
            }

            if mirror_gates && gate.trigger_count.is_multiple_of(8) {
                gate.kind = match gate.kind {
                    GateKind::Multiply(n) => GateKind::Divide(n.min(2)),
                    GateKind::Divide(n) => GateKind::Multiply(n.min(2)),
                    GateKind::Add(n) => GateKind::Subtract(n.min(3)),
                    GateKind::Subtract(n) => GateKind::Add(n.min(4)),
                    other => other,
                };
            }
        }
    }

    for entity in despawns {
        commands.entity(entity).despawn();
    }
    for (unit, pos, vel) in pending_spawns {
        commands.spawn((unit, SimPosition::new(pos), SimVelocity(vel)));
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_or_merge_copies(
    source: &mut SwarmUnit,
    pos: Vec2,
    extras: usize,
    config: &SimConfig,
    friendly_count: &mut usize,
    rng: &mut ChaCha8Rng,
    pending_spawns: &mut Vec<(SwarmUnit, Vec2, Vec2)>,
    stats: &mut MatchStats,
) {
    for _ in 0..extras {
        if *friendly_count < config.max_units_per_team {
            *friendly_count += 1;
            let mut clone = source.clone();
            clone.strength = 1;
            clone.anim_phase = rng.random_range(0.0..std::f32::consts::TAU);
            let jitter = Vec2::new(rng.random_range(-0.55..0.55), rng.random_range(-0.35..0.35));
            let spawn_pos = Vec2::new(
                (pos.x + jitter.x).clamp(
                    -config.lane_half_width + clone.radius,
                    config.lane_half_width - clone.radius,
                ),
                pos.y + jitter.y,
            );
            let speed = clone.speed;
            pending_spawns.push((clone, spawn_pos, Vec2::new(0.0, -speed)));
            stats.friendly_spawned += 1;
        } else {
            source.strength = source.strength.saturating_add(1);
            source.max_hp += 6.0;
            source.hp = (source.hp + 6.0).min(source.max_hp);
        }
    }
}
