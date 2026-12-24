use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::text::FontSize;
use tuxfighter_sim::components::{ImpactJuice, SimFeedback, Team};
use tuxfighter_sim::seasons::{ActiveSeason, SeasonId};

use crate::camera::MainBattleCamera;
use crate::settings::AppSettings;

#[derive(Resource, Default)]
pub struct CameraShake {
    pub trauma: f32,
}

impl CameraShake {
    pub fn add_trauma(&mut self, amount: f32) {
        self.trauma = (self.trauma + amount).min(1.0);
    }
}

/// Crisp, throttled world-to-screen floating combat popup (`+3!`, `BREACH!`, `NEW WEAPON!`).
#[derive(Component)]
pub struct FloatingPopup {
    pub world_pos: Vec3,
    pub age: f32,
    pub max_age: f32,
}

#[derive(Resource)]
pub struct VfxAssets {
    pub spark_mesh: Handle<Mesh>,
    pub shard_mesh: Handle<Mesh>,
    pub ring_mesh: Handle<Mesh>,
    pub mat_cyan: Handle<StandardMaterial>,
    pub mat_gold: Handle<StandardMaterial>,
    pub mat_red: Handle<StandardMaterial>,
    pub mat_magenta: Handle<StandardMaterial>,
    pub mat_snow: Handle<StandardMaterial>,
    pub seasonal_timer: f32,
    pub seasonal_seq: u32,
}

#[derive(Component)]
pub struct VfxParticle {
    pub velocity: Vec3,
    pub spin: Vec3,
    pub gravity: f32,
    pub lifetime: f32,
    pub max_lifetime: f32,
}

/// Expanding horizontal energy shockwave ring for power-up pickups, defender clashes & deploys.
#[derive(Component)]
pub struct ShockwaveRing {
    pub age: f32,
    pub max_age: f32,
    pub max_scale: f32,
    pub rise_speed: f32,
}

pub fn setup_vfx_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let assets = VfxAssets {
        spark_mesh: meshes.add(Sphere::new(0.16).mesh().uv(14, 10)),
        shard_mesh: meshes.add(Cuboid::new(0.24, 0.24, 0.24)),
        ring_mesh: meshes.add(
            Torus::new(0.75, 0.92)
                .mesh()
                .minor_resolution(10)
                .major_resolution(28),
        ),
        mat_cyan: materials.add(StandardMaterial {
            base_color: Color::srgb(0.25, 0.90, 1.0),
            emissive: LinearRgba::rgb(1.2, 3.2, 4.2),
            ..default()
        }),
        mat_gold: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.84, 0.25),
            emissive: LinearRgba::rgb(3.6, 2.5, 0.4),
            ..default()
        }),
        mat_red: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.25, 0.30),
            emissive: LinearRgba::rgb(3.8, 0.45, 0.5),
            ..default()
        }),
        mat_magenta: materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.20, 0.78),
            emissive: LinearRgba::rgb(3.8, 0.4, 2.6),
            ..default()
        }),
        mat_snow: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.98, 1.0),
            emissive: LinearRgba::rgb(0.65, 0.78, 0.95),
            ..default()
        }),
        seasonal_timer: 0.0,
        seasonal_seq: 0,
    };
    commands.insert_resource(assets);
}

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

fn spawn_ring(
    commands: &mut Commands,
    mesh: &Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    pos: Vec2,
    max_age: f32,
    max_scale: f32,
    rise_speed: f32,
) {
    commands.spawn((
        ShockwaveRing {
            age: 0.0,
            max_age,
            max_scale,
            rise_speed,
        },
        NotShadowCaster,
        Mesh3d(mesh.clone()),
        MeshMaterial3d(mat),
        Transform::from_xyz(pos.x, 0.42, pos.y).with_scale(Vec3::splat(0.25)),
    ));
}

fn spawn_burst(
    commands: &mut Commands,
    mesh: &Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    pos: Vec2,
    count: usize,
    speed: f32,
    budget: &mut usize,
) {
    let n = count.min(*budget);
    *budget -= n;
    for i in 0..n {
        let angle = (i as f32 / n.max(1) as f32) * std::f32::consts::TAU;
        let vel = Vec3::new(
            angle.cos() * speed,
            3.5 + (i % 3) as f32 * 1.2,
            angle.sin() * speed,
        );
        let spin = Vec3::new(
            (i as f32 * 3.1).sin() * 8.0,
            (i as f32 * 2.3).cos() * 8.0,
            6.0,
        );
        commands.spawn((
            VfxParticle {
                velocity: vel,
                spin,
                gravity: 12.0,
                lifetime: 0.48,
                max_lifetime: 0.48,
            },
            NotShadowCaster,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(pos.x, 0.78, pos.y),
        ));
    }
}

pub fn tick_vfx_and_shake(
    mut commands: Commands,
    time: Res<Time>,
    mut shake: ResMut<CameraShake>,
    mut particles_q: Query<(Entity, &mut VfxParticle, &mut Transform), Without<ShockwaveRing>>,
    mut rings_q: Query<(Entity, &mut ShockwaveRing, &mut Transform), Without<VfxParticle>>,
) {
    let dt = time.delta_secs();
    shake.trauma = (shake.trauma - dt * 1.8).max(0.0);

    for (entity, mut p, mut tf) in &mut particles_q {
        p.lifetime -= dt;
        if p.lifetime <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        p.velocity.y -= p.gravity * dt;
        tf.translation += p.velocity * dt;
        if p.spin != Vec3::ZERO {
            tf.rotate_x(p.spin.x * dt);
            tf.rotate_y(p.spin.y * dt);
            tf.rotate_z(p.spin.z * dt);
        }
        let frac = (p.lifetime / p.max_lifetime).clamp(0.0, 1.0);
        tf.scale = Vec3::splat(frac);
    }

    for (entity, mut ring, mut tf) in &mut rings_q {
        ring.age += dt;
        if ring.age >= ring.max_age {
            commands.entity(entity).despawn();
            continue;
        }
        let frac = (ring.age / ring.max_age).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - frac).powi(3);
        let s = 0.25 + ease * ring.max_scale;
        let thickness = (1.0 - frac).max(0.05);
        tf.translation.y += ring.rise_speed * dt;
        tf.scale = Vec3::new(s, thickness, s);
    }
}

fn spawn_floating_popup(
    commands: &mut Commands,
    pos: Vec2,
    label: &str,
    color: Color,
    budget: &mut usize,
) {
    if *budget == 0 {
        return;
    }
    *budget -= 1;
    commands.spawn((
        FloatingPopup {
            world_pos: Vec3::new(pos.x, 2.2, pos.y),
            age: 0.0,
            max_age: 0.92,
        },
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(-200.0),
            top: Val::Px(-200.0),
            ..default()
        },
        Text::new(label.to_string()),
        TextFont {
            font_size: FontSize::Px(19.0),
            ..default()
        },
        TextColor(color),
    ));
}

/// Projects world-space `FloatingPopup` callouts onto the screen, floating smoothly upward and
/// fading out cleanly without cluttering the viewport.
pub fn tick_floating_popups(
    mut commands: Commands,
    time: Res<Time<Real>>,
    cam_q: Query<(&Camera, &GlobalTransform), With<MainBattleCamera>>,
    mut popups_q: Query<(Entity, &mut FloatingPopup, &mut Node, &mut TextColor)>,
) {
    let dt = time.delta_secs();
    let cam = cam_q.single().ok();
    for (ent, mut popup, mut node, mut color) in &mut popups_q {
        popup.age += dt;
        if popup.age >= popup.max_age {
            commands.entity(ent).despawn();
            continue;
        }
        popup.world_pos.y += dt * 2.1;
        let alpha = (1.0 - (popup.age / popup.max_age).powf(1.8)).clamp(0.0, 1.0);
        color.0.set_alpha(alpha);
        if let Some((camera, cam_gtf)) = cam
            && let Ok(vp) = camera.world_to_viewport(cam_gtf, popup.world_pos)
        {
            node.left = Val::Px(vp.x - 42.0);
            node.top = Val::Px(vp.y - 12.0);
        }
    }
}

/// Drives real-time `Time<Virtual>` speed modulation for crisp 30ms impact hitstop and dramatic
/// Boss-defeat slow-motion!
pub fn tick_impact_juice(
    real_time: Res<Time<Real>>,
    mut virtual_time: ResMut<Time<Virtual>>,
    mut juice: ResMut<ImpactJuice>,
) {
    let dt = real_time.delta_secs();
    if juice.hitstop_timer > 0.0 {
        juice.hitstop_timer = (juice.hitstop_timer - dt).max(0.0);
        virtual_time.set_relative_speed(0.08);
    } else if juice.victory_slowmo_timer > 0.0 {
        juice.victory_slowmo_timer = (juice.victory_slowmo_timer - dt).max(0.0);
        virtual_time.set_relative_speed(0.32);
    } else if (virtual_time.relative_speed() - 1.0).abs() > 0.01 {
        virtual_time.set_relative_speed(1.0);
    }
}
