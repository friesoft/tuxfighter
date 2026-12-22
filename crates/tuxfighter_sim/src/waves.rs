use bevy::prelude::*;
use rand::Rng;

use crate::components::{
    BossModifier, EnemyBase, MatchStats, SimConfig, SimFeedback, SimPosition, SimVelocity,
    SwarmUnit, Team, UnitKind,
};
use crate::gates::SimRng;
use crate::powerups::ActivePowerUps;

/// Spawns regular enemy waves, CVE elites (Root2Shell / Dirty Wrap), regreSSHion surge waves,
/// and Boss Modifiers (Heartbleed side memory-buffer leaks & Log4Shell `${jndi}` shockwaves).
#[allow(clippy::too_many_arguments)]
pub fn spawn_enemy_waves(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    powerups: Res<ActivePowerUps>,
    mut rng: ResMut<SimRng>,
    mut base_q: Query<(&mut EnemyBase, &SimPosition)>,
    mut units_q: Query<(&mut SwarmUnit, &mut SimPosition), Without<EnemyBase>>,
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

    let mut enemy_count = units_q
        .iter()
        .filter(|(u, _)| u.team == Team::Enemy)
        .count();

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

    // Boss modifiers (Heartbleed / Log4Shell / MultiCveCitadel).
    if base.boss_modifier != BossModifier::None {
        base.boss_timer -= dt;
        if base.boss_timer <= 0.0 {
            base.boss_timer = 10.5;
            let trigger_heartbleed = matches!(
                base.boss_modifier,
                BossModifier::HeartbleedLeak | BossModifier::MultiCveCitadel
            );
            let trigger_log4shell = matches!(
                base.boss_modifier,
                BossModifier::Log4ShellShockwave | BossModifier::MultiCveCitadel
            );

            if trigger_heartbleed {
                for side in [-1.0_f32, 1.0] {
                    for i in 0..2 {
                        if enemy_count >= config.max_units_per_team {
                            break;
                        }
                        enemy_count += 1;
                        let leak_pos =
                            Vec2::new(side * (config.lane_half_width - 0.6), -4.0 + i as f32 * 1.4);
                        let u = SwarmUnit::spawn_stats(
                            Team::Enemy,
                            UnitKind::TelemetryDrone,
                            false,
                            rng.0.random_range(0.0..std::f32::consts::TAU),
                        );
                        let speed = u.speed;
                        commands.spawn((
                            u,
                            SimPosition::new(leak_pos),
                            SimVelocity(Vec2::new(-side * 1.2, speed)),
                        ));
                    }
                }
                let headline = "[CVE-2014-0160] Heartbleed Memory Buffer Leak!".to_string();
                stats.last_advisory = Some(headline.clone());
                stats.advisory_timer = 2.8;
                feedback.write(SimFeedback::CveAdvisory {
                    cve_id: "CVE-2014-0160".to_string(),
                    headline,
                });
            }

            if trigger_log4shell {
                for (mut unit, mut pos) in &mut units_q {
                    if unit.team == Team::Friendly
                        && !unit.hardened
                        && !matches!(unit.kind, UnitKind::Champion(_))
                    {
                        unit.hp -= 8.0;
                        pos.current.y = (pos.current.y + 2.4).min(config.player_z - 1.2);
                    }
                }
                let headline = "[CVE-2021-44228] Log4Shell ${jndi} Shockwave!".to_string();
                stats.last_advisory = Some(headline.clone());
                stats.advisory_timer = 2.8;
                feedback.write(SimFeedback::CveAdvisory {
                    cve_id: "CVE-2021-44228".to_string(),
                    headline,
                });
            }
        }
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
