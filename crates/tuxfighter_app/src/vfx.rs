use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use tuxfighter_sim::components::{SimFeedback, Team};
use tuxfighter_sim::seasons::{ActiveSeason, SeasonId};

#[derive(Resource, Default)]
pub struct CameraShake {
    pub trauma: f32,
}

impl CameraShake {
    pub fn add_trauma(&mut self, amount: f32) {
        self.trauma = (self.trauma + amount).min(1.0);
    }
}

#[derive(Resource)]
pub struct VfxAssets {
    pub spark_mesh: Handle<Mesh>,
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
    pub gravity: f32,
    pub lifetime: f32,
    pub max_lifetime: f32,
}

pub fn setup_vfx_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let assets = VfxAssets {
        spark_mesh: meshes.add(Sphere::new(0.16).mesh().uv(14, 10)),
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

pub fn spawn_feedback_vfx(
    mut commands: Commands,
    time: Res<Time>,
    season: Res<ActiveSeason>,
    mut assets: ResMut<VfxAssets>,
    mut shake: ResMut<CameraShake>,
    mut feedback: MessageReader<SimFeedback>,
    existing_particles: Query<(), With<VfxParticle>>,
) {
    let mut budget = 160_usize.saturating_sub(existing_particles.iter().len());
    let new_year_fireworks = season.season == SeasonId::NewYear;

    for ev in feedback.read() {
        match ev {
            SimFeedback::GateTriggered { pos, positive, .. } => {
                let mat = if *positive {
                    if new_year_fireworks {
                        assets.mat_gold.clone()
                    } else {
                        assets.mat_cyan.clone()
                    }
                } else {
                    assets.mat_red.clone()
                };
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    mat,
                    *pos,
                    if new_year_fireworks && *positive {
                        8
                    } else {
                        4
                    },
                    if new_year_fireworks { 6.2 } else { 4.5 },
                    &mut budget,
                );
            }
            SimFeedback::PowerUpActivated { pos, .. }
            | SimFeedback::RelayCaptured { pos }
            | SimFeedback::CveNeutralized { pos } => {
                shake.add_trauma(0.32);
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
            SimFeedback::TeamUpUnleashed { .. } => {
                shake.add_trauma(0.55);
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    assets.mat_gold.clone(),
                    Vec2::new(0.0, 8.0),
                    if new_year_fireworks { 24 } else { 16 },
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
                let mat = if *team == Team::Enemy {
                    assets.mat_red.clone()
                } else {
                    assets.mat_cyan.clone()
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
            SimFeedback::BaseDamaged { .. } => {
                shake.add_trauma(0.10);
            }
            SimFeedback::UnitFired { .. } => {}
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
                    velocity: Vec3::new((seq * 0.7).sin() * 0.8, -2.4, 0.4),
                    gravity: 0.0,
                    lifetime: 3.4,
                    max_lifetime: 3.4,
                },
                NotShadowCaster,
                Mesh3d(assets.spark_mesh.clone()),
                MeshMaterial3d(assets.mat_snow.clone()),
                Transform::from_xyz(rx, 9.5, rz).with_scale(Vec3::splat(0.7)),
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
                    velocity: Vec3::new((seq * 1.3).sin() * 1.1, -1.7, (seq * 0.9).cos() * 0.6),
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
                    velocity: Vec3::new((seq * 1.1).sin() * 0.7, 1.8, 0.0),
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
            3.2 + (i % 3) as f32 * 1.1,
            angle.sin() * speed,
        );
        commands.spawn((
            VfxParticle {
                velocity: vel,
                gravity: 11.5,
                lifetime: 0.42,
                max_lifetime: 0.42,
            },
            NotShadowCaster,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(pos.x, 0.75, pos.y),
        ));
    }
}

pub fn tick_vfx_and_shake(
    mut commands: Commands,
    time: Res<Time>,
    mut shake: ResMut<CameraShake>,
    mut particles_q: Query<(Entity, &mut VfxParticle, &mut Transform)>,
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
        let frac = (p.lifetime / p.max_lifetime).clamp(0.0, 1.0);
        tf.scale = Vec3::splat(frac);
    }
}
