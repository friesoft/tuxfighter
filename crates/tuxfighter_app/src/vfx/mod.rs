use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use tuxfighter_sim::components::ImpactJuice;

pub mod feedback;
pub mod popups;

pub use feedback::spawn_feedback_vfx;
pub use popups::{FloatingPopup, spawn_floating_popup, tick_floating_popups};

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

pub(crate) fn spawn_ring(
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

pub(crate) fn spawn_burst(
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

/// Boss-defeat slow-motion!
/// Drives real-time `Time<Virtual>` speed modulation for crisp 30ms impact hitstop and dramatic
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
