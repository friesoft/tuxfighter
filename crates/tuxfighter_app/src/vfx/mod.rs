use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use tuxfighter_sim::components::{
    EnemyAttackKind, EnemyProjectile, ImpactJuice, Projectile, SimPosition, WeaponKind,
};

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
    pub plate_mesh: Handle<Mesh>,
    pub splat_mesh: Handle<Mesh>,
    pub beam_mesh: Handle<Mesh>,
    pub flash_orb_mesh: Handle<Mesh>,
    pub mat_cyan: Handle<StandardMaterial>,
    pub mat_gold: Handle<StandardMaterial>,
    pub mat_red: Handle<StandardMaterial>,
    pub mat_magenta: Handle<StandardMaterial>,
    pub mat_snow: Handle<StandardMaterial>,
    pub mat_acid_green: Handle<StandardMaterial>,
    pub mat_violet: Handle<StandardMaterial>,
    pub mat_orange_fire: Handle<StandardMaterial>,
    pub mat_dark_metal: Handle<StandardMaterial>,
    pub mat_white_flash: Handle<StandardMaterial>,
    pub mat_smoke: Handle<StandardMaterial>,
    pub seasonal_timer: f32,
    pub seasonal_seq: u32,
    pub trail_timer: f32,
    pub trail_seq: u32,
}

#[derive(Component)]
pub struct VfxParticle {
    pub velocity: Vec3,
    pub spin: Vec3,
    pub gravity: f32,
    pub bounce: f32,
    pub drag: f32,
    pub base_scale: Vec3,
    pub grow_as_fading: bool,
    pub lifetime: f32,
    pub max_lifetime: f32,
}

/// Brief high-luminance expanding flash sphere for muzzle flashes and weapon kills.
#[derive(Component)]
pub struct DeathFlashOrb {
    pub age: f32,
    pub max_age: f32,
    pub start_scale: f32,
    pub end_scale: f32,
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
        spark_mesh: meshes.add(Sphere::new(0.16).mesh().uv(8, 6)),
        shard_mesh: meshes.add(Cuboid::new(0.24, 0.24, 0.24)),
        ring_mesh: meshes.add(
            Torus::new(0.75, 0.92)
                .mesh()
                .minor_resolution(8)
                .major_resolution(20),
        ),
        plate_mesh: meshes.add(Cuboid::new(0.38, 0.08, 0.28)),
        splat_mesh: meshes.add(Sphere::new(0.19).mesh().uv(8, 6)),
        beam_mesh: meshes.add(Cylinder::new(0.06, 0.95).mesh().resolution(8)),
        flash_orb_mesh: meshes.add(Sphere::new(0.32).mesh().uv(10, 8)),
        mat_cyan: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.86, 1.0),
            emissive: LinearRgba::rgb(0.65, 1.75, 2.3),
            unlit: true,
            ..default()
        }),
        mat_gold: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.82, 0.22),
            emissive: LinearRgba::rgb(2.0, 1.35, 0.22),
            unlit: true,
            ..default()
        }),
        mat_red: materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.22, 0.28),
            emissive: LinearRgba::rgb(2.1, 0.26, 0.28),
            unlit: true,
            ..default()
        }),
        mat_magenta: materials.add(StandardMaterial {
            base_color: Color::srgb(0.94, 0.20, 0.76),
            emissive: LinearRgba::rgb(2.1, 0.24, 1.45),
            unlit: true,
            ..default()
        }),
        mat_snow: materials.add(StandardMaterial {
            base_color: Color::srgb(0.84, 0.89, 0.94),
            emissive: LinearRgba::rgb(0.35, 0.42, 0.52),
            unlit: true,
            ..default()
        }),
        mat_acid_green: materials.add(StandardMaterial {
            base_color: Color::srgb(0.30, 0.96, 0.22),
            emissive: LinearRgba::rgb(0.5, 2.1, 0.28),
            unlit: true,
            ..default()
        }),
        mat_violet: materials.add(StandardMaterial {
            base_color: Color::srgb(0.66, 0.22, 1.0),
            emissive: LinearRgba::rgb(1.2, 0.30, 2.3),
            unlit: true,
            ..default()
        }),
        mat_orange_fire: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.46, 0.10),
            emissive: LinearRgba::rgb(2.4, 0.90, 0.14),
            unlit: true,
            ..default()
        }),
        mat_dark_metal: materials.add(StandardMaterial {
            base_color: Color::srgb(0.20, 0.22, 0.28),
            metallic: 0.82,
            perceptual_roughness: 0.32,
            ..default()
        }),
        mat_white_flash: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.96, 0.94),
            emissive: LinearRgba::rgb(2.5, 2.35, 2.05),
            unlit: true,
            ..default()
        }),
        mat_smoke: materials.add(StandardMaterial {
            base_color: Color::srgb(0.28, 0.30, 0.36),
            perceptual_roughness: 0.95,
            ..default()
        }),
        seasonal_timer: 0.0,
        seasonal_seq: 0,
        trail_timer: 0.0,
        trail_seq: 0,
    };
    commands.insert_resource(assets);
}

#[derive(Clone, Copy)]
pub(crate) struct ParticleStyle {
    pub count: usize,
    pub speed: f32,
    pub lift: f32,
    pub gravity: f32,
    pub bounce: f32,
    pub drag: f32,
    pub lifetime: f32,
    pub base_scale: Vec3,
    pub grow_as_fading: bool,
    pub y_offset: f32,
}

impl Default for ParticleStyle {
    fn default() -> Self {
        Self {
            count: 6,
            speed: 5.5,
            lift: 3.5,
            gravity: 12.0,
            bounce: 0.0,
            drag: 0.0,
            lifetime: 0.48,
            base_scale: Vec3::ONE,
            grow_as_fading: false,
            y_offset: 0.78,
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_ring(
    commands: &mut Commands,
    mesh: &Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    pos: Vec2,
    max_age: f32,
    max_scale: f32,
    rise_speed: f32,
    budget: &mut usize,
) {
    if *budget == 0 {
        return;
    }
    *budget -= 1;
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

#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_flash_orb(
    commands: &mut Commands,
    mesh: &Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    pos: Vec3,
    max_age: f32,
    start_scale: f32,
    end_scale: f32,
    budget: &mut usize,
) {
    if *budget == 0 {
        return;
    }
    *budget -= 1;
    commands.spawn((
        DeathFlashOrb {
            age: 0.0,
            max_age,
            start_scale,
            end_scale,
        },
        NotShadowCaster,
        Mesh3d(mesh.clone()),
        MeshMaterial3d(mat),
        Transform::from_translation(pos).with_scale(Vec3::splat(start_scale)),
    ));
}

pub(crate) fn spawn_particles(
    commands: &mut Commands,
    mesh: &Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    pos: Vec2,
    style: ParticleStyle,
    budget: &mut usize,
) {
    let n = style.count.min(*budget);
    *budget -= n;
    for i in 0..n {
        let angle =
            (i as f32 / n.max(1) as f32) * std::f32::consts::TAU + (pos.x * 1.7 + pos.y * 0.9);
        let speed_var = style.speed * (0.72 + ((i * 7 + 3) % 5) as f32 * 0.14);
        let vel = Vec3::new(
            angle.cos() * speed_var,
            style.lift + (i % 3) as f32 * 1.15,
            angle.sin() * speed_var,
        );
        let spin = Vec3::new(
            (i as f32 * 3.1).sin() * 10.0,
            (i as f32 * 2.3).cos() * 10.0,
            7.5,
        );
        commands.spawn((
            VfxParticle {
                velocity: vel,
                spin,
                gravity: style.gravity,
                bounce: style.bounce,
                drag: style.drag,
                base_scale: style.base_scale,
                grow_as_fading: style.grow_as_fading,
                lifetime: style.lifetime,
                max_lifetime: style.lifetime,
            },
            NotShadowCaster,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(pos.x, style.y_offset, pos.y).with_scale(style.base_scale),
        ));
    }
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
    spawn_particles(
        commands,
        mesh,
        mat,
        pos,
        ParticleStyle {
            count,
            speed,
            ..Default::default()
        },
        budget,
    );
}

#[allow(clippy::type_complexity)]
pub fn tick_vfx_and_shake(
    mut commands: Commands,
    time: Res<Time>,
    mut shake: ResMut<CameraShake>,
    mut particles_q: Query<
        (Entity, &mut VfxParticle, &mut Transform),
        (Without<ShockwaveRing>, Without<DeathFlashOrb>),
    >,
    mut rings_q: Query<
        (Entity, &mut ShockwaveRing, &mut Transform),
        (Without<VfxParticle>, Without<DeathFlashOrb>),
    >,
    mut flashes_q: Query<
        (Entity, &mut DeathFlashOrb, &mut Transform),
        (Without<VfxParticle>, Without<ShockwaveRing>),
    >,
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
        if p.drag > 0.0 {
            let damp = (1.0 - p.drag * dt).max(0.0);
            p.velocity.x *= damp;
            p.velocity.z *= damp;
        }
        tf.translation += p.velocity * dt;
        if p.bounce > 0.0 && tf.translation.y < 0.08 && p.velocity.y < 0.0 {
            tf.translation.y = 0.08;
            p.velocity.y = -p.velocity.y * p.bounce;
            p.velocity.x *= 0.76;
            p.velocity.z *= 0.76;
        }
        if p.spin != Vec3::ZERO {
            tf.rotate_x(p.spin.x * dt);
            tf.rotate_y(p.spin.y * dt);
            tf.rotate_z(p.spin.z * dt);
        }
        let frac = (p.lifetime / p.max_lifetime).clamp(0.0, 1.0);
        if p.grow_as_fading {
            let puff = 0.65 + (1.0 - frac) * 1.45;
            tf.scale = p.base_scale * puff * (frac * 1.8).min(1.0);
        } else {
            tf.scale = p.base_scale * frac;
        }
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

    for (entity, mut flash, mut tf) in &mut flashes_q {
        flash.age += dt;
        if flash.age >= flash.max_age {
            commands.entity(entity).despawn();
            continue;
        }
        let frac = (flash.age / flash.max_age).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - frac).powi(2);
        let s = flash.start_scale + (flash.end_scale - flash.start_scale) * ease;
        let shrink = (1.0 - (frac - 0.55).max(0.0) / 0.45).max(0.08);
        tf.scale = Vec3::splat(s * shrink);
    }
}

/// Emits crisp, strictly budgeted glowing trails behind enemy counter-fire and heavy player shots.
pub fn emit_projectile_trails(
    mut commands: Commands,
    time: Res<Time>,
    mut assets: ResMut<VfxAssets>,
    existing_particles: Query<(), With<VfxParticle>>,
    enemy_bolts_q: Query<(&EnemyProjectile, &SimPosition)>,
    heavy_bolts_q: Query<(&Projectile, &SimPosition)>,
) {
    const IS_PURE_WEBGL2: bool = cfg!(all(
        target_arch = "wasm32",
        feature = "webgl2",
        not(feature = "webgpu")
    ));
    assets.trail_timer -= time.delta_secs();
    if assets.trail_timer > 0.0 {
        return;
    }
    assets.trail_timer = if IS_PURE_WEBGL2 { 0.09 } else { 0.045 };

    let trail_cap = if IS_PURE_WEBGL2 { 45_usize } else { 190_usize };
    let mut budget = trail_cap.saturating_sub(existing_particles.iter().len());
    if budget == 0 {
        return;
    }

    for (ebolt, pos) in &enemy_bolts_q {
        if budget == 0 {
            return;
        }
        let (mat, scale) = match ebolt.attack_kind {
            EnemyAttackKind::DroneLaser => (assets.mat_orange_fire.clone(), Vec3::splat(0.55)),
            EnemyAttackKind::GlitchSpear => {
                (assets.mat_magenta.clone(), Vec3::new(0.42, 0.42, 0.9))
            }
            EnemyAttackKind::BossPlasma => (assets.mat_red.clone(), Vec3::splat(0.82)),
            EnemyAttackKind::ShieldBreaker => {
                (assets.mat_gold.clone(), Vec3::new(0.56, 0.56, 1.05))
            }
        };
        budget -= 1;
        commands.spawn((
            VfxParticle {
                velocity: Vec3::new(0.0, 0.35, -0.8),
                spin: Vec3::new(3.0, 4.0, 0.0),
                gravity: 0.0,
                bounce: 0.0,
                drag: 2.0,
                base_scale: scale,
                grow_as_fading: false,
                lifetime: 0.19,
                max_lifetime: 0.19,
            },
            NotShadowCaster,
            Mesh3d(assets.spark_mesh.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(pos.current.x, 0.90, pos.current.y - 0.25).with_scale(scale),
        ));
    }

    assets.trail_seq = assets.trail_seq.wrapping_add(1);
    if !assets.trail_seq.is_multiple_of(2) {
        return;
    }
    for (idx, (bolt, pos)) in heavy_bolts_q.iter().enumerate() {
        if budget == 0 {
            return;
        }
        let (mat, scale) = if bolt.overclocked {
            if IS_PURE_WEBGL2 && !idx.is_multiple_of(2) {
                continue;
            }
            (assets.mat_gold.clone(), Vec3::new(0.42, 0.42, 1.15))
        } else {
            match bolt.weapon {
                WeaponKind::RmRfPlasma => (assets.mat_orange_fire.clone(), Vec3::splat(0.62)),
                WeaponKind::GccRailgun => (assets.mat_gold.clone(), Vec3::new(0.36, 0.36, 1.05)),
                _ => continue,
            }
        };
        budget -= 1;
        commands.spawn((
            VfxParticle {
                velocity: Vec3::new(0.0, 0.25, 1.1),
                spin: Vec3::ZERO,
                gravity: 0.0,
                bounce: 0.0,
                drag: 2.2,
                base_scale: scale,
                grow_as_fading: false,
                lifetime: 0.16,
                max_lifetime: 0.16,
            },
            NotShadowCaster,
            Mesh3d(assets.spark_mesh.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(pos.current.x, 0.86, pos.current.y + 0.22).with_scale(scale),
        ));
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
