use bevy::prelude::*;

use crate::components::{Gate, MatchStats, SimFeedback, SimPosition, SwarmUnit, Team, UnitKind};
use crate::endless::EndlessRunState;
use crate::powerups::ActivePowerUps;

/// Runs CVE elite behaviors:
/// - **Root2Shell / React2Shell (`CVE-2025-55182`)**: Hijacks nearby unhardened friendly units into enemies.
/// - **Dirty Wrap (`CVE-2026-145930`)**: Unprivileged `uid=1000` units escalate to Root `uid=0` brutes on gate crossing.
pub fn run_cve_behaviors(
    time: Res<Time<Fixed>>,
    active_powerups: Res<ActivePowerUps>,
    mut endless: ResMut<EndlessRunState>,
    gates_q: Query<(&Gate, &SimPosition)>,
    mut units_q: Query<(Entity, &mut SwarmUnit, &SimPosition)>,
    mut stats: ResMut<MatchStats>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    if active_powerups.is_enemies_frozen() {
        return;
    }

    let dt = time.delta_secs();

    // 1. Collect Root2Shell RCE hijack pulses.
    let mut hijack_centers: Vec<Vec2> = Vec::new();
    for (_, mut unit, pos) in &mut units_q {
        if unit.team == Team::Enemy && unit.kind == UnitKind::Root2ShellElite {
            unit.special_cooldown -= dt;
            if unit.special_cooldown <= 0.0 {
                unit.special_cooldown = 3.2;
                hijack_centers.push(pos.current);
            }
        }

        // 2. Dirty Wrap escalation when an unprivileged DirtyWrap crosses any gate band.
        if unit.team == Team::Enemy && unit.kind == UnitKind::DirtyWrapUnpriv {
            for (gate, gate_pos) in &gates_q {
                if (pos.current.y - gate_pos.current.y).abs() <= gate.depth
                    && (pos.current.x - gate_pos.current.x).abs() <= gate.half_width
                {
                    escalate_dirty_wrap(&mut unit);
                    let headline = "Dirty Wrap (CVE-2026-145930) escalated to uid=0!".to_string();
                    stats.last_advisory = Some(headline.clone());
                    stats.advisory_timer = 2.5;
                    feedback.write(SimFeedback::CveAdvisory {
                        cve_id: "CVE-2026-145930".to_string(),
                        headline,
                    });
                    break;
                }
            }
        }
    }

    // Apply Root2Shell hijack pulses to unhardened friendly non-champions within radius 2.6.
    if !hijack_centers.is_empty() {
        let has_vulnerable_target = units_q.iter().any(|(_, unit, pos)| {
            unit.team == Team::Friendly
                && !unit.hardened
                && !matches!(unit.kind, UnitKind::Champion(_))
                && hijack_centers
                    .iter()
                    .any(|c| pos.current.distance_squared(*c) <= 2.6 * 2.6)
        });

        if has_vulnerable_target && endless.ebpf_shields_remaining > 0 {
            endless.ebpf_shields_remaining -= 1;
            let headline = format!(
                "eBPF Auto-Patch blocked Root2Shell hijack! ({} charges left)",
                endless.ebpf_shields_remaining
            );
            stats.last_advisory = Some(headline);
            stats.advisory_timer = 2.6;
            feedback.write(SimFeedback::CveNeutralized {
                pos: hijack_centers[0],
            });
            return;
        }

        let mut converted_any = false;
        for (_, mut unit, pos) in &mut units_q {
            if unit.team != Team::Friendly
                || unit.hardened
                || matches!(unit.kind, UnitKind::Champion(_))
            {
                continue;
            }
            if hijack_centers
                .iter()
                .any(|c| pos.current.distance_squared(*c) <= 2.6 * 2.6)
            {
                unit.team = Team::Enemy;
                unit.kind = UnitKind::TelemetryDrone;
                converted_any = true;
            }
        }
        if converted_any {
            stats.root2shell_hijacks += 1;
            let headline =
                "Root2Shell (CVE-2025-55182) hijacked unpatched Tuxes! Use Livepatch!".to_string();
            stats.last_advisory = Some(headline.clone());
            stats.advisory_timer = 3.0;
            feedback.write(SimFeedback::CveAdvisory {
                cve_id: "CVE-2025-55182".to_string(),
                headline,
            });
        }
    }
}

pub fn escalate_dirty_wrap(unit: &mut SwarmUnit) {
    if unit.kind != UnitKind::DirtyWrapUnpriv {
        return;
    }
    let root = SwarmUnit::spawn_stats(Team::Enemy, UnitKind::DirtyWrapRoot, true, unit.anim_phase);
    unit.kind = root.kind;
    unit.hp = root.hp;
    unit.max_hp = root.max_hp;
    unit.dps = root.dps;
    unit.speed = root.speed;
    unit.radius = root.radius;
    unit.hardened = true;
}
