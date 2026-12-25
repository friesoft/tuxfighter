use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use tuxfighter_sim::components::{ImpactJuice, SimFeedback, Team};
use tuxfighter_sim::seasons::{ActiveSeason, SeasonId};

use super::popups::{FloatingPopup, spawn_floating_popup};
use super::{CameraShake, VfxAssets, VfxParticle, spawn_burst, spawn_ring};
use crate::settings::AppSettings;

#[allow(clippy::too_many_arguments)]
pub fn spawn_feedback_vfx(
    mut commands: Commands,
    time: Res<Time>,
    season: Res<ActiveSeason>,
    settings: Res<AppSettings>,
    mut assets: ResMut<VfxAssets>,
    mut shake: ResMut<CameraShake>,
    mut juice: ResMut<ImpactJuice>,
    mut feedback: MessageReader<SimFeedback>,
    existing_particles: Query<(), With<VfxParticle>>,
    existing_popups: Query<(), With<FloatingPopup>>,
) {
    let mut budget = 170_usize.saturating_sub(existing_particles.iter().len());
    let mut popup_budget = 10_usize.saturating_sub(existing_popups.iter().len());
    let shake_mult = settings.screen_shake.clamp(0.0, 1.0);
    let new_year_fireworks = season.season == SeasonId::NewYear;

    for ev in feedback.read() {
        match ev {
            SimFeedback::ProjectileHit { pos, positive } => {
                let mat = if *positive {
                    assets.mat_cyan.clone()
                } else {
                    assets.mat_gold.clone()
                };
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    mat,
                    *pos,
                    2,
                    4.2,
                    &mut budget,
                );
            }
            SimFeedback::GateTriggered {
                pos,
                label,
                positive,
            } => {
                let popup_col = if *positive {
                    Color::srgb(0.42, 0.96, 1.0)
                } else {
                    Color::srgb(1.0, 0.36, 0.42)
                };
                spawn_floating_popup(&mut commands, *pos, label, popup_col, &mut popup_budget);
                let mat = if *positive {
                    if new_year_fireworks {
                        assets.mat_gold.clone()
                    } else {
                        assets.mat_cyan.clone()
                    }
                } else {
                    assets.mat_red.clone()
                };
                // Expanding vanish ring when the gate is applied & disappears!
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    mat.clone(),
                    *pos,
                    0.42,
                    3.8,
                    0.9,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    mat,
                    *pos,
                    if new_year_fireworks && *positive {
                        10
                    } else {
                        8
                    },
                    if new_year_fireworks { 6.8 } else { 5.8 },
                    &mut budget,
                );
            }
            SimFeedback::PowerUpActivated { pos, .. } => {
                // Juicy crate shatter + rising golden shockwave ring when the crate vanishes!
                shake.add_trauma(0.30 * shake_mult);
                spawn_floating_popup(
                    &mut commands,
                    *pos,
                    "POWER-UP!",
                    Color::srgb(1.0, 0.88, 0.30),
                    &mut popup_budget,
                );
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    0.55,
                    3.2,
                    2.6,
                );
                spawn_burst(
                    &mut commands,
                    &assets.shard_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    12,
                    7.8,
                    &mut budget,
                );
            }
            SimFeedback::ShieldActivated { pos } => {
                shake.add_trauma(0.18 * shake_mult);
                spawn_floating_popup(
                    &mut commands,
                    *pos,
                    "SHIELD!",
                    Color::srgb(0.35, 0.96, 1.0),
                    &mut popup_budget,
                );
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_cyan.clone(),
                    *pos,
                    0.55,
                    4.8,
                    1.6,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_cyan.clone(),
                    *pos,
                    14,
                    7.2,
                    &mut budget,
                );
            }
            SimFeedback::WeaponEquipped { pos, .. } => {
                shake.add_trauma(0.24 * shake_mult);
                spawn_floating_popup(
                    &mut commands,
                    *pos,
                    "NEW WEAPON!",
                    Color::srgb(0.45, 0.98, 1.0),
                    &mut popup_budget,
                );
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_cyan.clone(),
                    *pos,
                    0.48,
                    3.4,
                    2.0,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    10,
                    6.8,
                    &mut budget,
                );
            }
            SimFeedback::PowerDownHit { pos, .. } => {
                shake.add_trauma(0.42 * shake_mult);
                spawn_floating_popup(
                    &mut commands,
                    *pos,
                    "TRAP!",
                    Color::srgb(1.0, 0.30, 0.50),
                    &mut popup_budget,
                );
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_magenta.clone(),
                    *pos,
                    0.50,
                    3.6,
                    1.2,
                );
                spawn_burst(
                    &mut commands,
                    &assets.shard_mesh,
                    assets.mat_red.clone(),
                    *pos,
                    12,
                    7.2,
                    &mut budget,
                );
            }
            SimFeedback::BossSpawned { .. } => {
                shake.add_trauma(0.75);
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_red.clone(),
                    Vec2::new(0.0, -14.0),
                    0.85,
                    7.2,
                    1.6,
                );
                spawn_burst(
                    &mut commands,
                    &assets.shard_mesh,
                    assets.mat_magenta.clone(),
                    Vec2::new(0.0, -14.0),
                    18,
                    9.5,
                    &mut budget,
                );
            }
            SimFeedback::RelayCaptured { pos } | SimFeedback::CveNeutralized { pos } => {
                shake.add_trauma(0.32);
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_cyan.clone(),
                    *pos,
                    0.48,
                    3.5,
                    1.2,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    12,
                    7.2,
                    &mut budget,
                );
            }
            SimFeedback::DefenderClash {
                defender_pos,
                enemy_pos,
                defender_fell,
            } => {
                let mid = (*defender_pos + *enemy_pos) * 0.5;
                if *defender_fell {
                    // Dramatic shield-shatter shockwave & tumbling debris when a Defender falls!
                    shake.add_trauma(0.45);
                    spawn_ring(
                        &mut commands,
                        &assets.ring_mesh,
                        assets.mat_red.clone(),
                        mid,
                        0.45,
                        3.6,
                        0.6,
                    );
                    spawn_burst(
                        &mut commands,
                        &assets.shard_mesh,
                        assets.mat_cyan.clone(),
                        mid,
                        10,
                        7.4,
                        &mut budget,
                    );
                } else {
                    // Crisp cyan shield-block impact ring & sparks!
                    shake.add_trauma(0.22);
                    spawn_ring(
                        &mut commands,
                        &assets.ring_mesh,
                        assets.mat_cyan.clone(),
                        mid,
                        0.34,
                        2.4,
                        0.4,
                    );
                    spawn_burst(
                        &mut commands,
                        &assets.spark_mesh,
                        assets.mat_cyan.clone(),
                        mid,
                        7,
                        5.8,
                        &mut budget,
                    );
                }
            }
            SimFeedback::DefenderDeployed { pos } => {
                // Heroic cyan landing shockwave + gold celebration sparks when a new Defender drops in!
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_cyan.clone(),
                    *pos,
                    0.46,
                    2.6,
                    0.3,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    8,
                    5.4,
                    &mut budget,
                );
            }
            SimFeedback::TeamUpUnleashed { .. } => {
                shake.add_trauma(0.55);
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_gold.clone(),
                    Vec2::new(0.0, 8.0),
                    0.60,
                    6.0,
                    1.0,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_gold.clone(),
                    Vec2::new(0.0, 8.0),
                    if new_year_fireworks { 22 } else { 16 },
                    9.2,
                    &mut budget,
                );
            }
            SimFeedback::CveAdvisory { .. } => {
                shake.add_trauma(0.28);
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_magenta.clone(),
                    Vec2::new(0.0, -10.0),
                    10,
                    6.8,
                    &mut budget,
                );
            }
            SimFeedback::UnitDefeated { pos, team } => {
                let (mesh, mat) = if *team == Team::Enemy {
                    (&assets.shard_mesh, assets.mat_red.clone())
                } else {
                    (&assets.spark_mesh, assets.mat_cyan.clone())
                };
                spawn_burst(&mut commands, mesh, mat, *pos, 3, 4.8, &mut budget);
            }
            SimFeedback::BarrelExploded { pos, radius } => {
                shake.add_trauma(0.55);
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_red.clone(),
                    *pos,
                    0.55,
                    radius * 1.45,
                    0.5,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    18,
                    9.5,
                    &mut budget,
                );
                spawn_burst(
                    &mut commands,
                    &assets.shard_mesh,
                    assets.mat_red.clone(),
                    *pos,
                    12,
                    8.2,
                    &mut budget,
                );
                spawn_floating_popup(
                    &mut commands,
                    *pos,
                    "BOOM!",
                    Color::srgb(1.0, 0.56, 0.16),
                    &mut popup_budget,
                );
            }
            SimFeedback::LootBugCaught { pos, commits } => {
                shake.add_trauma(0.38);
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    0.58,
                    4.6,
                    0.5,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    22,
                    9.8,
                    &mut budget,
                );
                spawn_floating_popup(
                    &mut commands,
                    *pos,
                    &format!("+{commits}c WEAPON UP!"),
                    Color::srgb(1.0, 0.88, 0.24),
                    &mut popup_budget,
                );
            }
            SimFeedback::OverdriveTriggered => {
                shake.add_trauma(0.45);
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_gold.clone(),
                    Vec2::new(0.0, 10.0),
                    0.65,
                    6.8,
                    0.8,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_cyan.clone(),
                    Vec2::new(0.0, 10.0),
                    20,
                    9.2,
                    &mut budget,
                );
                spawn_floating_popup(
                    &mut commands,
                    Vec2::new(0.0, 8.5),
                    "OVERDRIVE FEVER!",
                    Color::srgb(1.0, 0.84, 0.22),
                    &mut popup_budget,
                );
            }
            SimFeedback::BossShieldBroken { pos } => {
                shake.add_trauma(0.50);
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_cyan.clone(),
                    *pos,
                    0.55,
                    5.4,
                    0.6,
                );
                spawn_floating_popup(
                    &mut commands,
                    *pos,
                    "SHIELD BROKEN! +160",
                    Color::srgb(0.36, 0.96, 1.0),
                    &mut popup_budget,
                );
            }
            SimFeedback::GateUpgraded { pos, label } => {
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    6,
                    5.2,
                    &mut budget,
                );
                spawn_floating_popup(
                    &mut commands,
                    *pos,
                    label,
                    Color::srgb(0.48, 1.0, 0.62),
                    &mut popup_budget,
                );
            }
            SimFeedback::PerkPicked { .. } => {
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_gold.clone(),
                    Vec2::new(0.0, 10.5),
                    0.55,
                    5.0,
                    0.6,
                );
            }
            SimFeedback::ObstacleDestroyed { pos, half_extents } => {
                // Dramatic armored wall shatter explosion + punchy 30ms hitstop + BREACH! popup!
                shake.add_trauma(0.52 * shake_mult);
                juice.hitstop_timer = juice.hitstop_timer.max(0.030);
                spawn_floating_popup(
                    &mut commands,
                    *pos,
                    "BREACH! +1 TUX",
                    Color::srgb(1.0, 0.88, 0.28),
                    &mut popup_budget,
                );
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    0.58,
                    (half_extents.x * 2.8).max(3.8),
                    0.8,
                );
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_red.clone(),
                    *pos,
                    0.42,
                    (half_extents.x * 2.0).max(2.6),
                    1.6,
                );
                spawn_burst(
                    &mut commands,
                    &assets.shard_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    16,
                    8.8,
                    &mut budget,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_red.clone(),
                    *pos,
                    8,
                    6.4,
                    &mut budget,
                );
            }
            SimFeedback::BossDefeatedSlowMo { pos } => {
                // Dramatic Boss-kill slow-mo celebration + golden explosion!
                shake.add_trauma(0.85 * shake_mult);
                juice.victory_slowmo_timer = 0.95;
                spawn_floating_popup(
                    &mut commands,
                    *pos,
                    "BOSS CLEARED!",
                    Color::srgb(0.45, 1.0, 0.65),
                    &mut popup_budget,
                );
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    0.85,
                    8.5,
                    1.8,
                );
                spawn_burst(
                    &mut commands,
                    &assets.shard_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    22,
                    10.5,
                    &mut budget,
                );
            }
            SimFeedback::BaseDamaged { .. } => {
                shake.add_trauma(0.11 * shake_mult);
            }
            SimFeedback::UnitFired { pos } => {
                if budget >= 1 {
                    spawn_burst(
                        &mut commands,
                        &assets.spark_mesh,
                        assets.mat_cyan.clone(),
                        *pos,
                        1,
                        2.6,
                        &mut budget,
                    );
                }
            }
        }
    }

    // Seasonal ambient 3D atmosphere (snowflakes, fireworks, blossom motes, Halloween embers, confetti).
    if season.season == SeasonId::None || budget < 6 {
        return;
    }
    assets.seasonal_timer -= time.delta_secs();
    if assets.seasonal_timer > 0.0 {
        return;
    }
    assets.seasonal_seq = assets.seasonal_seq.wrapping_add(1);
    let seq = assets.seasonal_seq as f32;
    let rx = ((seq * 1.73).sin()) * 7.2;
    let rz = ((seq * 2.31).cos()) * 14.0;

    match season.season {
        SeasonId::Christmas => {
            assets.seasonal_timer = 0.09;
            budget = budget.saturating_sub(1);
            commands.spawn((
                VfxParticle {
                    velocity: Vec3::new((seq * 0.7).sin() * 0.8, -2.4, 1.4),
                    spin: Vec3::ZERO,
                    gravity: 0.0,
                    lifetime: 3.4,
                    max_lifetime: 3.4,
                },
                NotShadowCaster,
                Mesh3d(assets.spark_mesh.clone()),
                MeshMaterial3d(assets.mat_snow.clone()),
                Transform::from_xyz(rx, 9.5, rz).with_scale(Vec3::splat(0.65)),
            ));
        }
        SeasonId::NewYear => {
            assets.seasonal_timer = 1.15;
            let mat = match assets.seasonal_seq % 3 {
                0 => assets.mat_gold.clone(),
                1 => assets.mat_cyan.clone(),
                _ => assets.mat_magenta.clone(),
            };
            spawn_burst(
                &mut commands,
                &assets.spark_mesh,
                mat,
                Vec2::new(rx * 0.8, -12.0 + (seq * 1.1).sin() * 4.0),
                10,
                5.8,
                &mut budget,
            );
        }
        SeasonId::Easter | SeasonId::KernelDay => {
            assets.seasonal_timer = 0.16;
            let mat = if assets.seasonal_seq.is_multiple_of(2) {
                assets.mat_gold.clone()
            } else {
                assets.mat_cyan.clone()
            };
            commands.spawn((
                VfxParticle {
                    velocity: Vec3::new((seq * 1.3).sin() * 1.1, -1.7, 1.2),
                    spin: Vec3::ZERO,
                    gravity: 0.0,
                    lifetime: 2.6,
                    max_lifetime: 2.6,
                },
                NotShadowCaster,
                Mesh3d(assets.spark_mesh.clone()),
                MeshMaterial3d(mat),
                Transform::from_xyz(rx, 8.5, rz).with_scale(Vec3::splat(0.65)),
            ));
        }
        SeasonId::Halloween => {
            assets.seasonal_timer = 0.14;
            let mat = if assets.seasonal_seq.is_multiple_of(2) {
                assets.mat_magenta.clone()
            } else {
                assets.mat_gold.clone()
            };
            commands.spawn((
                VfxParticle {
                    velocity: Vec3::new((seq * 1.1).sin() * 0.7, 1.8, 0.8),
                    spin: Vec3::ZERO,
                    gravity: 0.0,
                    lifetime: 2.2,
                    max_lifetime: 2.2,
                },
                NotShadowCaster,
                Mesh3d(assets.spark_mesh.clone()),
                MeshMaterial3d(mat),
                Transform::from_xyz(rx, 0.4, rz).with_scale(Vec3::splat(0.65)),
            ));
        }
        SeasonId::None => {}
    }
    let _ = budget;
}
