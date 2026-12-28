use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use tuxfighter_sim::components::{
    BossKind, EnemyAttackKind, ImpactJuice, SimFeedback, Team, UnitKind, WeaponKind,
};
use tuxfighter_sim::seasons::{ActiveSeason, SeasonId};

use super::popups::{FloatingPopup, spawn_floating_popup};
use super::{
    CameraShake, DeathFlashOrb, ParticleStyle, ShockwaveRing, VfxAssets, VfxParticle, spawn_burst,
    spawn_flash_orb, spawn_particles, spawn_ring,
};
use crate::settings::{AppSettings, GraphicsQuality};

const IS_PURE_WEBGL2: bool = cfg!(all(
    target_arch = "wasm32",
    feature = "webgl2",
    not(feature = "webgpu")
));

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
    existing_rings: Query<(), With<ShockwaveRing>>,
    existing_flashes: Query<(), With<DeathFlashOrb>>,
    existing_popups: Query<(), With<FloatingPopup>>,
) {
    let low_budget = IS_PURE_WEBGL2 || settings.quality == GraphicsQuality::Low;
    let (particle_cap, flash_cap, ring_cap, popup_cap) = if low_budget {
        (64_usize, 8_usize, 6_usize, 5_usize)
    } else {
        (180_usize, 24_usize, 14_usize, 10_usize)
    };
    let mut budget = particle_cap.saturating_sub(existing_particles.iter().len());
    let mut flash_budget = flash_cap.saturating_sub(existing_flashes.iter().len());
    let mut ring_budget = ring_cap.saturating_sub(existing_rings.iter().len());
    let mut popup_budget = popup_cap.saturating_sub(existing_popups.iter().len());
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
                    &mut ring_budget,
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
                    &mut ring_budget,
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
                    &mut ring_budget,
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
                    &mut ring_budget,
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
                    &mut ring_budget,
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
                    &mut ring_budget,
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
            SimFeedback::RelayCaptured { pos } => {
                shake.add_trauma(0.36);
                spawn_floating_popup(
                    &mut commands,
                    *pos,
                    "TURRET ONLINE!",
                    Color::srgb(0.35, 0.96, 1.0),
                    &mut popup_budget,
                );
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_cyan.clone(),
                    *pos,
                    0.50,
                    4.4,
                    1.2,
                    &mut ring_budget,
                );
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    0.36,
                    3.2,
                    2.2,
                    &mut ring_budget,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    14,
                    7.6,
                    &mut budget,
                );
            }
            SimFeedback::CveNeutralized { pos } => {
                shake.add_trauma(0.32);
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_cyan.clone(),
                    *pos,
                    0.48,
                    3.5,
                    1.2,
                    &mut ring_budget,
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
                        &mut ring_budget,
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
                        &mut ring_budget,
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
                spawn_floating_popup(
                    &mut commands,
                    *pos,
                    "+1 TUX",
                    Color::srgb(0.42, 0.96, 1.0),
                    &mut popup_budget,
                );
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_cyan.clone(),
                    *pos,
                    0.46,
                    2.6,
                    0.3,
                    &mut ring_budget,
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
                    &mut ring_budget,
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
            SimFeedback::UnitDefeated {
                pos,
                team,
                kind,
                weapon,
            } => {
                if *team == Team::Friendly {
                    spawn_particles(
                        &mut commands,
                        &assets.spark_mesh,
                        assets.mat_cyan.clone(),
                        *pos,
                        ParticleStyle {
                            count: 4,
                            speed: 4.8,
                            lift: 3.2,
                            gravity: 11.0,
                            lifetime: 0.36,
                            ..Default::default()
                        },
                        &mut budget,
                    );
                } else {
                    let tier_scale: f32 = match kind {
                        UnitKind::Boss(_) => 2.1,
                        UnitKind::KernelOgre
                        | UnitKind::Root2ShellElite
                        | UnitKind::DirtyWrapRoot
                        | UnitKind::CompiledTank
                        | UnitKind::BufferOverflowRam
                        | UnitKind::RansomwareWarden
                        | UnitKind::BotnetHiveNode
                        | UnitKind::CryptoMinerRig => 1.35,
                        _ => 1.0,
                    };
                    let is_heavy = tier_scale > 1.2;
                    let is_boss = matches!(kind, UnitKind::Boss(_));

                    // 1. Enemy-type signature destroy animation!
                    match kind {
                        // Mechanical Breakdown: bouncing dark metal plates + fire sparks + rising smoke
                        UnitKind::TelemetryDrone
                        | UnitKind::CryptoMinerRig
                        | UnitKind::BotnetHiveNode
                        | UnitKind::Boss(BossKind::SpiderMech) => {
                            spawn_particles(
                                &mut commands,
                                &assets.plate_mesh,
                                assets.mat_dark_metal.clone(),
                                *pos,
                                ParticleStyle {
                                    count: if is_boss { 14 } else { 4 },
                                    speed: 5.8 * tier_scale.min(1.5),
                                    lift: 4.6,
                                    gravity: 18.0,
                                    bounce: 0.42,
                                    lifetime: 0.65,
                                    base_scale: Vec3::splat(if is_boss { 1.3 } else { 0.85 }),
                                    ..Default::default()
                                },
                                &mut budget,
                            );
                            spawn_particles(
                                &mut commands,
                                &assets.spark_mesh,
                                assets.mat_orange_fire.clone(),
                                *pos,
                                ParticleStyle {
                                    count: if is_boss { 12 } else { 4 },
                                    speed: 6.4,
                                    lift: 3.6,
                                    gravity: 10.0,
                                    lifetime: 0.34,
                                    base_scale: Vec3::splat(0.85),
                                    ..Default::default()
                                },
                                &mut budget,
                            );
                            spawn_particles(
                                &mut commands,
                                &assets.splat_mesh,
                                assets.mat_smoke.clone(),
                                *pos,
                                ParticleStyle {
                                    count: if is_boss { 6 } else { 2 },
                                    speed: 1.8,
                                    lift: 2.8,
                                    gravity: -2.2,
                                    drag: 1.8,
                                    lifetime: 0.72,
                                    base_scale: Vec3::splat(if is_boss { 1.8 } else { 1.0 }),
                                    grow_as_fading: true,
                                    y_offset: 0.9,
                                    ..Default::default()
                                },
                                &mut budget,
                            );
                        }
                        // Armor Shatter: heavy bouncing red/gold armor chunks + shockwave ring
                        UnitKind::DrmLock
                        | UnitKind::BloatwareCube
                        | UnitKind::CompiledTank
                        | UnitKind::RansomwareWarden
                        | UnitKind::BufferOverflowRam
                        | UnitKind::Boss(BossKind::DrmTitan | BossKind::CloudHydra) => {
                            spawn_particles(
                                &mut commands,
                                &assets.shard_mesh,
                                assets.mat_red.clone(),
                                *pos,
                                ParticleStyle {
                                    count: if is_boss { 14 } else { 5 },
                                    speed: 6.2 * tier_scale.min(1.4),
                                    lift: 5.0,
                                    gravity: 20.0,
                                    bounce: 0.48,
                                    lifetime: 0.62,
                                    base_scale: Vec3::splat(if is_boss { 1.35 } else { 0.9 }),
                                    ..Default::default()
                                },
                                &mut budget,
                            );
                            spawn_particles(
                                &mut commands,
                                &assets.plate_mesh,
                                assets.mat_gold.clone(),
                                *pos,
                                ParticleStyle {
                                    count: if is_boss { 8 } else { 2 },
                                    speed: 5.2,
                                    lift: 4.4,
                                    gravity: 19.0,
                                    bounce: 0.44,
                                    lifetime: 0.56,
                                    base_scale: Vec3::splat(0.82),
                                    ..Default::default()
                                },
                                &mut budget,
                            );
                            if is_heavy {
                                spawn_ring(
                                    &mut commands,
                                    &assets.ring_mesh,
                                    assets.mat_gold.clone(),
                                    *pos,
                                    0.42,
                                    2.8 * tier_scale,
                                    0.35,
                                    &mut ring_budget,
                                );
                            }
                        }
                        // Toxic Slime Splat: acid-green bouncing droplets + vapor puff + puddle ring
                        UnitKind::KernelOgre
                        | UnitKind::DirtyWrapRoot
                        | UnitKind::DirtyWrapUnpriv
                        | UnitKind::ForkBombImp
                        | UnitKind::DnsPoisonSpore => {
                            spawn_particles(
                                &mut commands,
                                &assets.splat_mesh,
                                assets.mat_acid_green.clone(),
                                *pos,
                                ParticleStyle {
                                    count: if is_heavy { 9 } else { 5 },
                                    speed: 5.4,
                                    lift: 4.8,
                                    gravity: 17.5,
                                    bounce: 0.35,
                                    lifetime: 0.58,
                                    base_scale: Vec3::new(1.1, 0.78, 1.1) * tier_scale.min(1.4),
                                    ..Default::default()
                                },
                                &mut budget,
                            );
                            spawn_ring(
                                &mut commands,
                                &assets.ring_mesh,
                                assets.mat_acid_green.clone(),
                                *pos,
                                0.38,
                                1.9 * tier_scale,
                                0.05,
                                &mut ring_budget,
                            );
                            spawn_particles(
                                &mut commands,
                                &assets.spark_mesh,
                                assets.mat_smoke.clone(),
                                *pos,
                                ParticleStyle {
                                    count: if is_heavy { 3 } else { 1 },
                                    speed: 1.6,
                                    lift: 2.6,
                                    gravity: -1.8,
                                    drag: 2.0,
                                    lifetime: 0.58,
                                    base_scale: Vec3::splat(1.1),
                                    grow_as_fading: true,
                                    ..Default::default()
                                },
                                &mut budget,
                            );
                        }
                        // Digital Glitch Dissolve: drifting violet/magenta stretched voxel shards
                        // (Root2ShellElite, UafEcho, ZeroDaySpecter, PacketSiphonLeech, KernelVortex, Root2ShellOverlord)
                        _ => {
                            spawn_particles(
                                &mut commands,
                                &assets.shard_mesh,
                                assets.mat_violet.clone(),
                                *pos,
                                ParticleStyle {
                                    count: if is_boss { 14 } else { 5 },
                                    speed: 4.4,
                                    lift: 3.4,
                                    gravity: 3.5,
                                    drag: 3.0,
                                    lifetime: 0.55,
                                    base_scale: Vec3::new(0.62, 1.85, 0.62),
                                    ..Default::default()
                                },
                                &mut budget,
                            );
                            spawn_particles(
                                &mut commands,
                                &assets.shard_mesh,
                                assets.mat_magenta.clone(),
                                *pos,
                                ParticleStyle {
                                    count: if is_boss { 8 } else { 2 },
                                    speed: 5.2,
                                    lift: 4.2,
                                    gravity: 2.8,
                                    drag: 2.6,
                                    lifetime: 0.44,
                                    base_scale: Vec3::new(0.45, 1.35, 0.45),
                                    ..Default::default()
                                },
                                &mut budget,
                            );
                            if is_heavy {
                                spawn_ring(
                                    &mut commands,
                                    &assets.ring_mesh,
                                    assets.mat_magenta.clone(),
                                    *pos,
                                    0.44,
                                    2.6 * tier_scale,
                                    0.9,
                                    &mut ring_budget,
                                );
                            }
                        }
                    }

                    // 2. Weapon-specific kill finisher layered cleanly on top!
                    match weapon {
                        Some(WeaponKind::RmRfPlasma) => {
                            spawn_flash_orb(
                                &mut commands,
                                &assets.flash_orb_mesh,
                                assets.mat_orange_fire.clone(),
                                Vec3::new(pos.x, 0.85, pos.y),
                                0.22,
                                0.55,
                                1.65 * tier_scale.min(1.5),
                                &mut flash_budget,
                            );
                            spawn_ring(
                                &mut commands,
                                &assets.ring_mesh,
                                assets.mat_orange_fire.clone(),
                                *pos,
                                0.34,
                                2.3 * tier_scale.min(1.5),
                                0.4,
                                &mut ring_budget,
                            );
                            shake.add_trauma((0.06 * tier_scale) * shake_mult);
                        }
                        Some(WeaponKind::GccRailgun) => {
                            spawn_flash_orb(
                                &mut commands,
                                &assets.flash_orb_mesh,
                                assets.mat_white_flash.clone(),
                                Vec3::new(pos.x, 0.88, pos.y),
                                0.14,
                                0.45,
                                1.15 * tier_scale.min(1.4),
                                &mut flash_budget,
                            );
                            spawn_particles(
                                &mut commands,
                                &assets.beam_mesh,
                                assets.mat_gold.clone(),
                                *pos,
                                ParticleStyle {
                                    count: 2,
                                    speed: 0.8,
                                    lift: 8.5,
                                    gravity: 0.0,
                                    drag: 2.0,
                                    lifetime: 0.24,
                                    base_scale: Vec3::new(1.1, 2.2, 1.1),
                                    y_offset: 1.0,
                                    ..Default::default()
                                },
                                &mut budget,
                            );
                        }
                        Some(WeaponKind::GrepTriSpread) => {
                            spawn_particles(
                                &mut commands,
                                &assets.spark_mesh,
                                assets.mat_cyan.clone(),
                                *pos,
                                ParticleStyle {
                                    count: 3,
                                    speed: 7.2,
                                    lift: 2.8,
                                    gravity: 9.0,
                                    lifetime: 0.28,
                                    base_scale: Vec3::splat(0.75),
                                    ..Default::default()
                                },
                                &mut budget,
                            );
                        }
                        Some(WeaponKind::SystemdMinigun) => {
                            spawn_flash_orb(
                                &mut commands,
                                &assets.flash_orb_mesh,
                                assets.mat_gold.clone(),
                                Vec3::new(pos.x, 0.82, pos.y),
                                0.09,
                                0.28,
                                0.68,
                                &mut flash_budget,
                            );
                        }
                        Some(WeaponKind::PingPistol) => {
                            spawn_ring(
                                &mut commands,
                                &assets.ring_mesh,
                                assets.mat_cyan.clone(),
                                *pos,
                                0.28,
                                1.45,
                                0.3,
                                &mut ring_budget,
                            );
                        }
                        _ => {
                            spawn_flash_orb(
                                &mut commands,
                                &assets.flash_orb_mesh,
                                assets.mat_white_flash.clone(),
                                Vec3::new(pos.x, 0.82, pos.y),
                                0.10,
                                0.25,
                                0.62,
                                &mut flash_budget,
                            );
                        }
                    }

                    if is_heavy {
                        shake.add_trauma(0.14 * shake_mult);
                    }
                }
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
                    &mut ring_budget,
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
                    &mut ring_budget,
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
                    &mut ring_budget,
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
                    &mut ring_budget,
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
                    &mut ring_budget,
                );
            }
            SimFeedback::ObstacleDestroyed {
                pos,
                half_extents,
                kind,
            } => {
                use tuxfighter_sim::components::ObstacleKind;
                shake.add_trauma(0.52 * shake_mult);
                juice.hitstop_timer = juice.hitstop_timer.max(0.030);
                let (label, pop_col, outer_mat, inner_mat, shard_mat) = match kind {
                    ObstacleKind::FirewallBarricade => (
                        "BREACH! +1 TUX",
                        Color::srgb(1.0, 0.88, 0.28),
                        assets.mat_gold.clone(),
                        assets.mat_red.clone(),
                        assets.mat_gold.clone(),
                    ),
                    ObstacleKind::CryoCoolerRack => (
                        "CRYO RUPTURE!",
                        Color::srgb(0.45, 0.96, 1.0),
                        assets.mat_cyan.clone(),
                        assets.mat_snow.clone(),
                        assets.mat_cyan.clone(),
                    ),
                    ObstacleKind::LaserPrismWall => (
                        "PRISM CHAIN!",
                        Color::srgb(1.0, 0.45, 0.96),
                        assets.mat_magenta.clone(),
                        assets.mat_violet.clone(),
                        assets.mat_magenta.clone(),
                    ),
                    ObstacleKind::ContainerBulkhead => (
                        "CRACKED! +2 TUX",
                        Color::srgb(1.0, 0.84, 0.24),
                        assets.mat_gold.clone(),
                        assets.mat_orange_fire.clone(),
                        assets.mat_gold.clone(),
                    ),
                    ObstacleKind::QuantumCipherPylon => (
                        "CIPHER SHIELD!",
                        Color::srgb(0.45, 1.0, 0.82),
                        assets.mat_violet.clone(),
                        assets.mat_cyan.clone(),
                        assets.mat_cyan.clone(),
                    ),
                };
                spawn_floating_popup(&mut commands, *pos, label, pop_col, &mut popup_budget);
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    outer_mat,
                    *pos,
                    0.58,
                    (half_extents.x * 2.8).max(3.8),
                    0.8,
                    &mut ring_budget,
                );
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    inner_mat.clone(),
                    *pos,
                    0.42,
                    (half_extents.x * 2.0).max(2.6),
                    1.6,
                    &mut ring_budget,
                );
                spawn_burst(
                    &mut commands,
                    &assets.shard_mesh,
                    shard_mat,
                    *pos,
                    16,
                    8.8,
                    &mut budget,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    inner_mat,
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
                    &mut ring_budget,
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
            SimFeedback::UnitFired { pos, weapon } => {
                let (flash_mat, end_s) = match weapon {
                    WeaponKind::GccRailgun => (assets.mat_gold.clone(), 0.72),
                    WeaponKind::RmRfPlasma => (assets.mat_orange_fire.clone(), 0.85),
                    WeaponKind::GrepTriSpread => (assets.mat_cyan.clone(), 0.56),
                    WeaponKind::SystemdMinigun => (assets.mat_gold.clone(), 0.52),
                    WeaponKind::PingPistol => (assets.mat_cyan.clone(), 0.44),
                    WeaponKind::ShPeaShooter => (assets.mat_white_flash.clone(), 0.42),
                };
                if !low_budget || flash_budget > 4 {
                    spawn_flash_orb(
                        &mut commands,
                        &assets.flash_orb_mesh,
                        flash_mat.clone(),
                        Vec3::new(pos.x, 0.88, pos.y),
                        0.08,
                        0.18,
                        end_s,
                        &mut flash_budget,
                    );
                }
                if budget >= 1 {
                    spawn_particles(
                        &mut commands,
                        &assets.spark_mesh,
                        flash_mat,
                        *pos,
                        ParticleStyle {
                            count: 1,
                            speed: 2.2,
                            lift: 1.5,
                            gravity: 8.0,
                            lifetime: 0.16,
                            base_scale: Vec3::splat(0.55),
                            y_offset: 0.88,
                            ..Default::default()
                        },
                        &mut budget,
                    );
                }
            }
            SimFeedback::EnemyFired { pos, kind } => {
                let (mat, end_s) = match kind {
                    EnemyAttackKind::DroneLaser => (assets.mat_orange_fire.clone(), 0.68),
                    EnemyAttackKind::GlitchSpear => (assets.mat_magenta.clone(), 0.74),
                    EnemyAttackKind::BossPlasma => (assets.mat_red.clone(), 1.15),
                    EnemyAttackKind::ShieldBreaker => (assets.mat_gold.clone(), 0.92),
                };
                spawn_flash_orb(
                    &mut commands,
                    &assets.flash_orb_mesh,
                    mat.clone(),
                    Vec3::new(pos.x, 1.02, pos.y),
                    0.14,
                    0.26,
                    end_s,
                    &mut flash_budget,
                );
                let n = 3_usize.min(budget);
                budget -= n;
                for i in 0..n {
                    let spread_x = (i as f32 - 1.0) * 1.9;
                    commands.spawn((
                        VfxParticle {
                            velocity: Vec3::new(spread_x, 1.4, 5.2),
                            spin: Vec3::new(4.0, 5.0, 0.0),
                            gravity: 6.0,
                            bounce: 0.0,
                            drag: 1.2,
                            base_scale: Vec3::splat(0.58),
                            grow_as_fading: false,
                            lifetime: 0.20,
                            max_lifetime: 0.20,
                        },
                        NotShadowCaster,
                        Mesh3d(assets.spark_mesh.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_xyz(pos.x, 1.0, pos.y + 0.25).with_scale(Vec3::splat(0.58)),
                    ));
                }
            }
            SimFeedback::ForkBombDetonated {
                pos,
                radius,
                secondary,
            } => {
                let scale_mult = if *secondary { 0.85 } else { 1.35 };
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    if *secondary {
                        assets.mat_cyan.clone()
                    } else {
                        assets.mat_orange_fire.clone()
                    },
                    *pos,
                    0.50,
                    radius * scale_mult,
                    0.45,
                    &mut ring_budget,
                );
                spawn_flash_orb(
                    &mut commands,
                    &assets.flash_orb_mesh,
                    if *secondary {
                        assets.mat_cyan.clone()
                    } else {
                        assets.mat_orange_fire.clone()
                    },
                    Vec3::new(pos.x, 0.85, pos.y),
                    0.18,
                    0.52,
                    if *secondary { 1.15 } else { 1.85 },
                    &mut flash_budget,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_orange_fire.clone(),
                    *pos,
                    if *secondary { 6 } else { 14 },
                    if *secondary { 6.4 } else { 9.2 },
                    &mut budget,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_cyan.clone(),
                    *pos,
                    if *secondary { 6 } else { 10 },
                    if *secondary { 5.8 } else { 8.4 },
                    &mut budget,
                );
                if !secondary {
                    shake.add_trauma(0.42 * shake_mult);
                    spawn_floating_popup(
                        &mut commands,
                        *pos,
                        "FORK BOMB!",
                        Color::srgb(1.0, 0.62, 0.18),
                        &mut popup_budget,
                    );
                }
            }
            SimFeedback::BoltOverclocked { pos } => {
                if !low_budget || flash_budget > 4 {
                    spawn_flash_orb(
                        &mut commands,
                        &assets.flash_orb_mesh,
                        assets.mat_cyan.clone(),
                        Vec3::new(pos.x, 0.88, pos.y),
                        0.10,
                        0.25,
                        0.70,
                        &mut flash_budget,
                    );
                }
                let spark_count = if low_budget { 1 } else { 3 };
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    spark_count,
                    5.4,
                    &mut budget,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_cyan.clone(),
                    *pos,
                    spark_count,
                    4.8,
                    &mut budget,
                );
            }
            SimFeedback::RelayTurretFired { from, .. } => {
                spawn_flash_orb(
                    &mut commands,
                    &assets.flash_orb_mesh,
                    assets.mat_cyan.clone(),
                    Vec3::new(from.x, 2.6, from.y),
                    0.12,
                    0.28,
                    0.78,
                    &mut flash_budget,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_cyan.clone(),
                    *from,
                    4,
                    5.2,
                    &mut budget,
                );
            }
            SimFeedback::RelaySupplyDrop { pos, commits } => {
                spawn_floating_popup(
                    &mut commands,
                    *pos,
                    &format!("+{commits}c +ULT"),
                    Color::srgb(1.0, 0.88, 0.30),
                    &mut popup_budget,
                );
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    0.48,
                    3.2,
                    1.6,
                    &mut ring_budget,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    8,
                    6.2,
                    &mut budget,
                );
            }
            SimFeedback::CivilianCarRescued {
                pos,
                passengers,
                commits,
            } => {
                shake.add_trauma(0.18 * shake_mult);
                spawn_floating_popup(
                    &mut commands,
                    *pos,
                    &format!("RESCUED x{passengers} +{commits}c"),
                    Color::srgb(0.32, 1.0, 0.64),
                    &mut popup_budget,
                );
                spawn_ring(
                    &mut commands,
                    &assets.ring_mesh,
                    assets.mat_cyan.clone(),
                    *pos,
                    0.55,
                    4.2,
                    1.2,
                    &mut ring_budget,
                );
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_gold.clone(),
                    *pos,
                    12,
                    7.0,
                    &mut budget,
                );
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
                    bounce: 0.0,
                    drag: 0.0,
                    base_scale: Vec3::splat(0.65),
                    grow_as_fading: false,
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
                    bounce: 0.0,
                    drag: 0.0,
                    base_scale: Vec3::splat(0.65),
                    grow_as_fading: false,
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
                    bounce: 0.0,
                    drag: 0.0,
                    base_scale: Vec3::splat(0.65),
                    grow_as_fading: false,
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
