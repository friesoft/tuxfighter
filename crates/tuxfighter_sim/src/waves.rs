use bevy::prelude::*;
use rand::Rng;

use crate::components::{
    EnemyBase, MatchStats, SimConfig, SimFeedback, SimPosition, SimVelocity, SwarmUnit, Team,
    UnitKind,
};
use crate::gates::SimRng;
use crate::powerups::ActivePowerUps;

/// Spawns regular enemy waves, CVE elites (Root2Shell / Dirty Wrap), and regreSSHion surge waves.
#[allow(clippy::too_many_arguments)]
pub fn spawn_enemy_waves(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    powerups: Res<ActivePowerUps>,
    mut rng: ResMut<SimRng>,
    mut base_q: Query<(&mut EnemyBase, &SimPosition)>,
    units_q: Query<&SwarmUnit>,
    mut stats: ResMut<MatchStats>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    if powerups.is_enemies_frozen() {
        return;
    }

    let dt = time.delta_secs();
    let Ok((mut base, base_pos)) = base_q.single_mut() else {
        return;
    };

    let mut enemy_count = units_q.iter().filter(|u| u.team == Team::Enemy).count();

    base.spawn_timer -= dt;
    if base.spawn_timer <= 0.0 {
        base.spawn_timer = base.spawn_interval;
        for _ in 0..base.wave_size {
            if enemy_count >= config.max_units_per_team {
                break;
            }
            enemy_count += 1;
            let roll: f32 = rng.0.random();
            let kind = if roll < 0.55 {
                UnitKind::TelemetryDrone
            } else if roll < 0.85 {
                UnitKind::DrmLock
            } else {
                UnitKind::BloatwareCube
            };
            spawn_enemy_unit(&mut commands, base_pos.current, kind, &config, &mut rng.0);
        }
    }

    // Periodic CVE elite spawn (Root2Shell or Dirty Wrap).
    base.cve_timer -= dt;
    if base.cve_timer <= 0.0 {
        base.cve_timer = base.cve_interval;
        if enemy_count < config.max_units_per_team {
            let spawn_root2shell = rng.0.random_bool(0.5);
            let (kind, cve_id, headline) = if spawn_root2shell {
                (
                    UnitKind::Root2ShellElite,
                    "CVE-2025-55182",
                    "[CVSS 10.0] Root2Shell Elite Incoming!".to_string(),
                )
            } else {
                (
                    UnitKind::DirtyWrapUnpriv,
                    "CVE-2026-145930",
                    "[ADVISORY] Dirty Wrap uid=1000 Spotted!".to_string(),
                )
            };
            spawn_enemy_unit(&mut commands, base_pos.current, kind, &config, &mut rng.0);
            stats.last_advisory = Some(headline.clone());
            stats.advisory_timer = 3.2;
            feedback.write(SimFeedback::CveAdvisory {
                cve_id: cve_id.to_string(),
                headline,
            });
        }
    }

    // regreSSHion (CVE-2024-6387) SIGALRM surge wave.
    base.regresshion_timer -= dt;
    if base.regresshion_timer <= 0.0 {
        base.regresshion_timer = base.regresshion_interval;
        let surge_count = (base.wave_size + 4).min(12);
        for _ in 0..surge_count {
            if enemy_count >= config.max_units_per_team {
                break;
            }
            enemy_count += 1;
            spawn_enemy_unit(
                &mut commands,
                base_pos.current,
                UnitKind::TelemetryDrone,
                &config,
                &mut rng.0,
            );
        }
        let headline = "[SIGALRM] regreSSHion Surge Wave!".to_string();
        stats.last_advisory = Some(headline.clone());
        stats.advisory_timer = 2.8;
        feedback.write(SimFeedback::CveAdvisory {
            cve_id: "CVE-2024-6387".to_string(),
            headline,
        });
    }
}

fn spawn_enemy_unit(
    commands: &mut Commands,
    base_pos: Vec2,
    kind: UnitKind,
    config: &SimConfig,
    rng: &mut rand_chacha::ChaCha8Rng,
) {
    let unit = SwarmUnit::spawn_stats(
        Team::Enemy,
        kind,
        false,
        rng.random_range(0.0..std::f32::consts::TAU),
    );
    let offset_x = rng.random_range(-2.6..2.6);
    let pos = Vec2::new(
        (base_pos.x + offset_x).clamp(
            -config.lane_half_width + unit.radius,
            config.lane_half_width - unit.radius,
        ),
        base_pos.y + 1.5 + rng.random_range(0.0..0.7),
    );
    let speed = unit.speed;
    commands.spawn((
        unit,
        SimPosition::new(pos),
        SimVelocity(Vec2::new(0.0, speed)),
    ));
}
