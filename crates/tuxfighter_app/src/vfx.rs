use bevy::prelude::*;
use tuxfighter_sim::components::{SimFeedback, Team};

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
}

#[derive(Component)]
pub struct VfxParticle {
    pub velocity: Vec3,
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
    };
    commands.insert_resource(assets);
}

pub fn spawn_feedback_vfx(
    mut commands: Commands,
    assets: Res<VfxAssets>,
    mut shake: ResMut<CameraShake>,
    mut feedback: MessageReader<SimFeedback>,
    existing_particles: Query<(), With<VfxParticle>>,
) {
    let mut budget = 140_usize.saturating_sub(existing_particles.iter().len());

    for ev in feedback.read() {
        match ev {
            SimFeedback::GateTriggered { pos, positive, .. } => {
                let mat = if *positive {
                    assets.mat_cyan.clone()
                } else {
                    assets.mat_red.clone()
                };
                spawn_burst(
                    &mut commands,
                    &assets.spark_mesh,
                    mat,
                    *pos,
                    4,
                    4.5,
                    &mut budget,
                );
            }
            SimFeedback::PowerUpActivated { pos, .. } | SimFeedback::RelayCaptured { pos } => {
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
                    16,
                    9.0,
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
                lifetime: 0.42,
                max_lifetime: 0.42,
            },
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
        p.velocity.y -= 11.5 * dt;
        tf.translation += p.velocity * dt;
        let frac = (p.lifetime / p.max_lifetime).clamp(0.0, 1.0);
        tf.scale = Vec3::splat(frac);
    }
}
