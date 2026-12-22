use bevy::prelude::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::components::{
    Gate, GateKind, MatchStats, SimConfig, SimFeedback, SimPosition, SimVelocity, SwarmUnit, Team,
    UnitKind,
};
use crate::endless::{EndlessRunState, StageMutator};

#[derive(Resource)]
pub struct SimRng(pub ChaCha8Rng);

impl Default for SimRng {
    fn default() -> Self {
        Self(ChaCha8Rng::seed_from_u64(0x705_705_001))
    }
}

/// Oscillates moving gates and decays repaint/pulse timers.
pub fn update_gates(
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    mut gates_q: Query<(&mut Gate, &mut SimPosition)>,
) {
    let elapsed = time.elapsed_secs();
    let dt = time.delta_secs();
    for (mut gate, mut pos) in &mut gates_q {
        pos.snapshot();
        if gate.sway_amplitude > 0.0 {
            let max_x = (config.lane_half_width - gate.half_width - 0.25).max(0.0);
            let target_x = gate.origin_x
                + (elapsed * gate.sway_speed + gate.phase).sin() * gate.sway_amplitude;
            pos.current.x = target_x.clamp(-max_x, max_x);
        }
        gate.repainted_timer = (gate.repainted_timer - dt).max(0.0);
        gate.pulse_timer = (gate.pulse_timer - dt).max(0.0);
    }
}

/// Processes friendly units crossing multiplier, additive, hazard, Livepatch, and Trojan XZ gates.
/// Guarantees each unit triggers a given gate at most once via its `passed_gates` bitmask, and
/// merges excess spawns when the active entity cap is reached so high-FPS performance stays locked.
#[allow(clippy::too_many_arguments)]
pub fn process_gate_crossings(
    mut commands: Commands,
    config: Res<SimConfig>,
    mut endless: ResMut<EndlessRunState>,
    mut rng: ResMut<SimRng>,
    mut gates_q: Query<(&mut Gate, &SimPosition)>,
    mut units_q: Query<(Entity, &mut SwarmUnit, &SimPosition)>,
    mut stats: ResMut<MatchStats>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let mut friendly_count = units_q
        .iter()
        .filter(|(_, u, _)| u.team == Team::Friendly)
        .count();
    let bonus_clones = endless.bonus_gate_clones();
    let mirror_gates = endless.has_mutator(StageMutator::MirrorGates);

    let mut pending_spawns: Vec<(SwarmUnit, Vec2, Vec2)> = Vec::new();
    let mut despawns: Vec<Entity> = Vec::new();

    for (mut gate, gate_pos) in &mut gates_q {
        let gate_bit = 1_u64.checked_shl(gate.id as u32).unwrap_or(0);
        if gate_bit == 0 {
            continue;
        }
        let repainted = gate.repainted_timer > 0.0;

        for (entity, mut unit, unit_pos) in &mut units_q {
            if unit.team != Team::Friendly || (unit.passed_gates & gate_bit) != 0 {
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
                    feedback.write(SimFeedback::GateTriggered {
                        pos: gate_pos.current,
                        label: effective_kind.label(repainted),
                        positive: true,
                    });
                }
                GateKind::Add(add_n) if add_n > 0 => {
                    // Add gates grant bonus clones for the triggering unit (scaled cleanly).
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
                    feedback.write(SimFeedback::GateTriggered {
                        pos: gate_pos.current,
                        label: effective_kind.label(repainted),
                        positive: true,
                    });
                }
                GateKind::Subtract(sub_n) if sub_n > 0 => {
                    if !matches!(unit.kind, UnitKind::Champion(_)) {
                        if unit.strength > sub_n {
                            unit.strength -= sub_n;
                        } else {
                            despawns.push(entity);
                        }
                    }
                    feedback.write(SimFeedback::GateTriggered {
                        pos: gate_pos.current,
                        label: effective_kind.label(false),
                        positive: false,
                    });
                }
                GateKind::Divide(div_n) if div_n > 1 => {
                    if !matches!(unit.kind, UnitKind::Champion(_)) {
                        if unit.strength >= div_n {
                            unit.strength /= div_n;
                        } else if rng.0.random_range(0..div_n) != 0 {
                            despawns.push(entity);
                        }
                    }
                    feedback.write(SimFeedback::GateTriggered {
                        pos: gate_pos.current,
                        label: effective_kind.label(false),
                        positive: false,
                    });
                }
                GateKind::Livepatch => {
                    unit.hardened = true;
                    feedback.write(SimFeedback::GateTriggered {
                        pos: gate_pos.current,
                        label: "LIVEPATCHED!".to_string(),
                        positive: true,
                    });
                }
                GateKind::TrojanXz {
                    disguised_mult,
                    cleansed,
                } => {
                    if cleansed || unit.hardened {
                        let extras = disguised_mult.saturating_sub(1) as usize + bonus_clones;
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
                    } else if endless.ebpf_shields_remaining > 0 {
                        endless.ebpf_shields_remaining -= 1;
                        gate.kind = GateKind::TrojanXz {
                            disguised_mult,
                            cleansed: true,
                        };
                        stats.cves_neutralized += 1;
                        stats.last_advisory =
                            Some("eBPF Auto-Patch cleansed XZ Backdoor gate!".to_string());
                        stats.advisory_timer = 2.6;
                        feedback.write(SimFeedback::CveNeutralized {
                            pos: gate_pos.current,
                        });
                    } else {
                        // Spawn a disguised Backdoor enemy behind the player's unit!
                        let backdoor = SwarmUnit::spawn_stats(
                            Team::Enemy,
                            UnitKind::TelemetryDrone,
                            false,
                            rng.0.random_range(0.0..std::f32::consts::TAU),
                        );
                        pending_spawns.push((
                            backdoor,
                            unit_pos.current + Vec2::new(rng.0.random_range(-0.6..0.6), 1.0),
                            Vec2::new(0.0, 5.0),
                        ));
                        stats.last_advisory = Some(
                            "XZ Backdoor (CVE-2024-3094) triggered! Cleanse or use Livepatch!"
                                .to_string(),
                        );
                        stats.advisory_timer = 2.8;
                        feedback.write(SimFeedback::CveAdvisory {
                            cve_id: "CVE-2024-3094".to_string(),
                            headline: "XZ Backdoor gate spawned enemy agent!".to_string(),
                        });
                    }
                }
                _ => {}
            }

            if mirror_gates && gate.trigger_count.is_multiple_of(8) {
                gate.kind = match gate.kind {
                    GateKind::Multiply(n) => GateKind::Divide(n.clamp(2, 3)),
                    GateKind::Divide(n) => GateKind::Multiply(n.clamp(2, 3)),
                    GateKind::Add(n) => GateKind::Subtract(n.clamp(1, 4)),
                    GateKind::Subtract(n) => GateKind::Add(n.clamp(2, 5)),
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
    origin: Vec2,
    extras: usize,
    config: &SimConfig,
    friendly_count: &mut usize,
    rng: &mut ChaCha8Rng,
    pending_spawns: &mut Vec<(SwarmUnit, Vec2, Vec2)>,
    stats: &mut MatchStats,
) {
    let mut overflow_strength: u16 = 0;

    for _ in 0..extras {
        if *friendly_count < config.max_units_per_team {
            *friendly_count += 1;
            stats.friendly_spawned += 1;
            let mut copy = source.clone();
            copy.anim_phase = rng.random_range(0.0..std::f32::consts::TAU);
            let jitter = Vec2::new(rng.random_range(-0.55..0.55), rng.random_range(-0.25..0.25));
            let spawn_pos = Vec2::new(
                (origin.x + jitter.x).clamp(
                    -config.lane_half_width + copy.radius,
                    config.lane_half_width - copy.radius,
                ),
                origin.y + jitter.y,
            );
            pending_spawns.push((copy, spawn_pos, Vec2::new(0.0, -source.speed)));
        } else {
            overflow_strength = overflow_strength.saturating_add(source.strength);
        }
    }

    if overflow_strength > 0 {
        source.merge_power(overflow_strength);
    }
}
