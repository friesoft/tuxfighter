use std::collections::HashMap;

use bevy::light::NotShadowCaster;
use bevy::math::Affine2;
use bevy::prelude::*;
use tuxfighter_sim::components::{
    BossKind, CaptureRelay, CronGear, CursedCrate, DefenderSentinel, DefenseGarrison, EnemyBase,
    Gate, GateKind, HeroId, LaneObstacle, MatchState, PowerUpCrate, Projectile, SimConfig,
    SimPosition, SpeedPad, SwarmUnit, Team, UnitKind, WeaponCrate, WeaponKind,
};
use tuxfighter_sim::endless::{ArenaBiome, EndlessRunState};
use tuxfighter_sim::heroes::HeroLoadout;
use tuxfighter_sim::seasons::{ActiveSeason, SeasonId};

use crate::camera::MainBattleCamera;
use crate::interpolation::LauncherVisual;
use crate::textures::{
    make_arena_deck_texture, make_crate_texture, make_gate_banner_texture,
    make_gate_curtain_texture, make_hazard_stripe_texture, make_speed_pad_texture,
};

/// Shared smooth high-segment PBR meshes, procedural textures, and materials so hundreds of units
/// batch/instance cleanly across Linux, Windows, WebGPU, and Android at 60-240+ FPS.
#[derive(Resource)]
pub struct BattleRenderAssets {
    pub unit_body_mesh: Handle<Mesh>,
    pub unit_head_mesh: Handle<Mesh>,
    pub unit_belly_mesh: Handle<Mesh>,
    pub unit_beak_mesh: Handle<Mesh>,
    pub unit_eye_mesh: Handle<Mesh>,
    pub unit_pupil_mesh: Handle<Mesh>,
    pub unit_flipper_mesh: Handle<Mesh>,
    pub unit_foot_mesh: Handle<Mesh>,
    pub halo_torus_mesh: Handle<Mesh>,
    pub hat_cone_mesh: Handle<Mesh>,
    pub bunny_ear_mesh: Handle<Mesh>,
    pub bolt_mesh: Handle<Mesh>,
    pub bolt_core_mesh: Handle<Mesh>,
    pub plasma_orb_mesh: Handle<Mesh>,
    pub enemy_sphere_mesh: Handle<Mesh>,
    pub enemy_visor_mesh: Handle<Mesh>,
    pub enemy_padlock_mesh: Handle<Mesh>,
    pub enemy_shackle_mesh: Handle<Mesh>,
    pub enemy_cube_mesh: Handle<Mesh>,
    pub crate_box_mesh: Handle<Mesh>,
    pub crate_ring_mesh: Handle<Mesh>,
    pub unit_hp_bg_mesh: Handle<Mesh>,
    pub unit_hp_fill_mesh: Handle<Mesh>,
    pub mat_deck: Handle<StandardMaterial>,
    pub mat_rail: Handle<StandardMaterial>,
    pub mat_pillar_body: Handle<StandardMaterial>,
    pub mat_tux_dark: Handle<StandardMaterial>,
    pub mat_tux_belly: Handle<StandardMaterial>,
    pub mat_tux_beak: Handle<StandardMaterial>,
    pub mat_tux_pupil: Handle<StandardMaterial>,
    pub mat_tux_cheek: Handle<StandardMaterial>,
    pub mat_santa_red: Handle<StandardMaterial>,
    pub mat_bunny_pink: Handle<StandardMaterial>,
    pub mat_witch_purple: Handle<StandardMaterial>,
    pub mat_ferris: Handle<StandardMaterial>,
    pub mat_hardened_halo: Handle<StandardMaterial>,
    pub mat_bolt_cyan: Handle<StandardMaterial>,
    pub mat_bolt_gold: Handle<StandardMaterial>,
    pub mat_bolt_ferris: Handle<StandardMaterial>,
    pub mat_bolt_ping: Handle<StandardMaterial>,
    pub mat_bolt_grep: Handle<StandardMaterial>,
    pub mat_bolt_systemd: Handle<StandardMaterial>,
    pub mat_bolt_plasma: Handle<StandardMaterial>,
    pub mat_bolt_core: Handle<StandardMaterial>,
    pub mat_enemy_drone: Handle<StandardMaterial>,
    pub mat_enemy_visor: Handle<StandardMaterial>,
    pub mat_enemy_lock: Handle<StandardMaterial>,
    pub mat_enemy_root2shell: Handle<StandardMaterial>,
    pub mat_enemy_dirty_wrap: Handle<StandardMaterial>,
    pub mat_enemy_uaf: Handle<StandardMaterial>,
    pub mat_gate_positive: Handle<StandardMaterial>,
    pub mat_gate_negative: Handle<StandardMaterial>,
    pub mat_gate_livepatch: Handle<StandardMaterial>,
    pub mat_gate_trojan: Handle<StandardMaterial>,
    pub mat_gate_frame: Handle<StandardMaterial>,
    pub mat_obstacle: Handle<StandardMaterial>,
    pub mat_crate: Handle<StandardMaterial>,
    pub mat_weapon_crate: Handle<StandardMaterial>,
    pub mat_cursed_crate: Handle<StandardMaterial>,
    pub mat_speed_pad: Handle<StandardMaterial>,
    pub mat_cron_gear: Handle<StandardMaterial>,
    pub mat_relay_enemy: Handle<StandardMaterial>,
    pub mat_relay_friendly: Handle<StandardMaterial>,
    pub mat_monolith: Handle<StandardMaterial>,
    pub mat_monolith_core: Handle<StandardMaterial>,
    pub mat_hp_bg: Handle<StandardMaterial>,
    pub mat_hp_fill: Handle<StandardMaterial>,
    pub deck_scroll_v: f32,
    pub gate_sign_cache: HashMap<String, Handle<StandardMaterial>>,
}

#[derive(Component)]
pub struct BattleSceneVisual;

/// Vertical-scrolling roadside tower / speed arch that wraps continuously along Z.
#[derive(Component)]
pub struct ScrollingDecor {
    pub speed: f32,
    pub z_min: f32,
    pub z_max: f32,
}

/// Animated penguin flipper mounted on Cute Tux units, Commander, and Defenders.
#[derive(Component)]
pub struct TuxFlipper {
    pub side: f32,
    pub base_y: f32,
    pub phase: f32,
}

/// Animated webbed penguin foot mounted on Cute Tux units, Commander, and Defenders.
#[derive(Component)]
pub struct TuxFoot {
    pub side: f32,
    pub base_z: f32,
    pub phase: f32,
}

/// Marker on the Hero Commander Tux mounted on the Launcher.
#[derive(Component)]
pub struct LauncherCommanderVisual;

/// Springy squash-and-stretch pop-in animation for newly spawned units.
#[derive(Component)]
pub struct SpawnPopAnim {
    pub age: f32,
    pub duration: f32,
}

#[derive(Component)]
pub struct LauncherHatAnchor;

#[derive(Component)]
pub struct GatePaneVisual;

#[derive(Component)]
pub struct GateSignVisual {
    pub cached_key: String,
}

#[derive(Component)]
pub struct MonolithHpFillVisual;

/// Floating 3D world-space HP bar fill attached above heavy `KernelOgre` juggernauts & `Boss`es.
#[derive(Component)]
pub struct UnitHpFillVisual {
    pub half_width: f32,
}

#[derive(Component)]
pub struct RotatingOrnament {
    pub speed: f32,
}

#[derive(Component)]
pub struct RelayCoreVisual;

#[derive(Component)]
pub struct DefenderShieldVisual;

#[derive(Component)]
pub struct DefenderVisualAttached;

#[derive(Component)]
pub struct ProjectileVisualAttached;

#[derive(Component)]
pub struct UnitVisualAttached;

#[derive(Component)]
pub struct GateVisualAttached;

#[derive(Component)]
pub struct ObstacleVisualAttached;

#[derive(Component)]
pub struct CrateVisualAttached;

#[derive(Component)]
pub struct WeaponCrateVisualAttached;

#[derive(Component)]
pub struct CursedCrateVisualAttached;

#[derive(Component)]
pub struct GearVisualAttached;

#[derive(Component)]
pub struct SpeedPadVisualAttached;

#[derive(Component)]
pub struct RelayVisualAttached;

#[derive(Component)]
pub struct BaseVisualAttached;

pub fn setup_render_assets_and_arena(
    mut commands: Commands,
    config: Res<SimConfig>,
    season: Res<ActiveSeason>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let deck_tex = images.add(make_arena_deck_texture());
    let hazard_tex = images.add(make_hazard_stripe_texture());
    let speed_tex = images.add(make_speed_pad_texture());
    let crate_tex = images.add(make_crate_texture());
    let gate_curtain_tex = images.add(make_gate_curtain_texture());

    // Smooth sculpted primitive meshes shared across all units for high-FPS instancing.
    let unit_body_mesh = meshes.add(Sphere::new(0.36).mesh().uv(28, 18));
    let unit_head_mesh = meshes.add(Sphere::new(0.28).mesh().uv(24, 16));
    let unit_belly_mesh = meshes.add(Sphere::new(0.29).mesh().uv(24, 16));
    let unit_beak_mesh = meshes.add(Sphere::new(0.11).mesh().uv(18, 12));
    let unit_eye_mesh = meshes.add(Sphere::new(0.068).mesh().uv(16, 12));
    let unit_pupil_mesh = meshes.add(Sphere::new(0.036).mesh().uv(12, 10));
    let unit_flipper_mesh = meshes.add(
        Capsule3d::new(0.075, 0.22)
            .mesh()
            .latitudes(10)
            .longitudes(16),
    );
    let unit_foot_mesh = meshes.add(Sphere::new(0.11).mesh().uv(14, 10));
    let halo_torus_mesh = meshes.add(
        Torus::new(0.42, 0.48)
            .mesh()
            .minor_resolution(14)
            .major_resolution(28),
    );
    let hat_cone_mesh = meshes.add(Cone::new(0.24, 0.44).mesh().resolution(20));
    let bunny_ear_mesh = meshes.add(
        Capsule3d::new(0.065, 0.30)
            .mesh()
            .latitudes(10)
            .longitudes(16),
    );
    let bolt_mesh = meshes.add(
        Capsule3d::new(0.11, 0.72)
            .mesh()
            .latitudes(8)
            .longitudes(14),
    );
    let bolt_core_mesh = meshes.add(
        Capsule3d::new(0.055, 0.56)
            .mesh()
            .latitudes(6)
            .longitudes(10),
    );
    let plasma_orb_mesh = meshes.add(Sphere::new(0.28).mesh().uv(20, 14));
    let enemy_sphere_mesh = meshes.add(Sphere::new(0.38).mesh().uv(28, 18));
    let enemy_visor_mesh = meshes.add(Cuboid::new(0.56, 0.14, 0.24));
    let enemy_padlock_mesh = meshes.add(Cuboid::new(0.62, 0.56, 0.38));
    let enemy_shackle_mesh = meshes.add(
        Torus::new(0.18, 0.25)
            .mesh()
            .minor_resolution(12)
            .major_resolution(24),
    );
    let enemy_cube_mesh = meshes.add(Cuboid::new(0.76, 0.72, 0.76));
    let crate_box_mesh = meshes.add(Cuboid::new(1.08, 1.08, 1.08));
    let crate_ring_mesh = meshes.add(
        Torus::new(0.78, 0.85)
            .mesh()
            .minor_resolution(12)
            .major_resolution(28),
    );
    let unit_hp_bg_mesh = meshes.add(Cuboid::new(1.50, 0.14, 0.06));
    let unit_hp_fill_mesh = meshes.add(Cuboid::new(1.42, 0.10, 0.08));

    let deck_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.28, 0.34, 0.46),
        base_color_texture: Some(deck_tex),
        uv_transform: Affine2::from_scale(Vec2::new(1.0, 2.6)),
        metallic: 0.22,
        perceptual_roughness: 0.44,
        ..default()
    });
    let rail_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.84, 1.0),
        emissive: LinearRgba::rgb(0.45, 2.0, 3.0),
        metallic: 0.65,
        perceptual_roughness: 0.18,
        ..default()
    });
    let pillar_body_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.17, 0.25),
        metallic: 0.68,
        perceptual_roughness: 0.32,
        ..default()
    });

    let assets = BattleRenderAssets {
        unit_body_mesh,
        unit_head_mesh,
        unit_belly_mesh,
        unit_beak_mesh,
        unit_eye_mesh,
        unit_pupil_mesh,
        unit_flipper_mesh,
        unit_foot_mesh,
        halo_torus_mesh,
        hat_cone_mesh,
        bunny_ear_mesh,
        bolt_mesh,
        bolt_core_mesh,
        plasma_orb_mesh,
        enemy_sphere_mesh,
        enemy_visor_mesh,
        enemy_padlock_mesh,
        enemy_shackle_mesh,
        enemy_cube_mesh,
        crate_box_mesh,
        crate_ring_mesh,
        unit_hp_bg_mesh,
        unit_hp_fill_mesh,
        mat_deck: deck_mat.clone(),
        mat_rail: rail_mat.clone(),
        mat_pillar_body: pillar_body_mat.clone(),
        mat_tux_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.08, 0.10, 0.15),
            perceptual_roughness: 0.22,
            metallic: 0.08,
            ..default()
        }),
        mat_tux_belly: materials.add(StandardMaterial {
            base_color: Color::srgb(0.99, 0.995, 1.0),
            emissive: LinearRgba::rgb(0.10, 0.11, 0.12),
            perceptual_roughness: 0.28,
            ..default()
        }),
        mat_tux_beak: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.68, 0.06),
            emissive: LinearRgba::rgb(0.42, 0.22, 0.0),
            perceptual_roughness: 0.20,
            ..default()
        }),
        mat_tux_pupil: materials.add(StandardMaterial {
            base_color: Color::srgb(0.02, 0.03, 0.05),
            perceptual_roughness: 0.06,
            metallic: 0.12,
            ..default()
        }),
        mat_tux_cheek: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.56, 0.68),
            emissive: LinearRgba::rgb(0.32, 0.08, 0.14),
            perceptual_roughness: 0.45,
            ..default()
        }),
        mat_santa_red: materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.12, 0.18),
            emissive: LinearRgba::rgb(0.35, 0.03, 0.04),
            perceptual_roughness: 0.34,
            ..default()
        }),
        mat_bunny_pink: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.68, 0.84),
            emissive: LinearRgba::rgb(0.45, 0.18, 0.30),
            perceptual_roughness: 0.32,
            ..default()
        }),
        mat_witch_purple: materials.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.14, 0.68),
            emissive: LinearRgba::rgb(0.60, 0.15, 1.10),
            perceptual_roughness: 0.30,
            ..default()
        }),
        mat_ferris: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.36, 0.14),
            emissive: LinearRgba::rgb(0.22, 0.05, 0.01),
            perceptual_roughness: 0.22,
            metallic: 0.12,
            ..default()
        }),
        mat_hardened_halo: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.86, 0.24),
            emissive: LinearRgba::rgb(2.6, 1.9, 0.3),
            perceptual_roughness: 0.18,
            metallic: 0.7,
            ..default()
        }),
        mat_bolt_cyan: materials.add(StandardMaterial {
            base_color: Color::srgb(0.25, 0.92, 1.0),
            emissive: LinearRgba::rgb(1.2, 4.2, 5.5),
            unlit: true,
            ..default()
        }),
        mat_bolt_gold: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.88, 0.32),
            emissive: LinearRgba::rgb(4.6, 3.2, 0.6),
            unlit: true,
            ..default()
        }),
        mat_bolt_ferris: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.45, 0.18),
            emissive: LinearRgba::rgb(4.6, 1.5, 0.3),
            unlit: true,
            ..default()
        }),
        mat_bolt_ping: materials.add(StandardMaterial {
            base_color: Color::srgb(0.62, 0.82, 1.0),
            emissive: LinearRgba::rgb(1.4, 2.2, 3.8),
            unlit: true,
            ..default()
        }),
        mat_bolt_grep: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 1.0, 0.56),
            emissive: LinearRgba::rgb(0.6, 4.4, 1.8),
            unlit: true,
            ..default()
        }),
        mat_bolt_systemd: materials.add(StandardMaterial {
            base_color: Color::srgb(0.76, 0.36, 1.0),
            emissive: LinearRgba::rgb(3.2, 1.1, 5.2),
            unlit: true,
            ..default()
        }),
        mat_bolt_plasma: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.24, 0.52),
            emissive: LinearRgba::rgb(5.5, 1.1, 2.4),
            unlit: true,
            ..default()
        }),
        mat_bolt_core: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            emissive: LinearRgba::rgb(5.0, 5.0, 5.0),
            unlit: true,
            ..default()
        }),
        mat_enemy_drone: materials.add(StandardMaterial {
            base_color: Color::srgb(0.84, 0.16, 0.24),
            perceptual_roughness: 0.26,
            metallic: 0.48,
            ..default()
        }),
        mat_enemy_visor: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.35, 0.18),
            emissive: LinearRgba::rgb(3.6, 0.75, 0.25),
            perceptual_roughness: 0.12,
            ..default()
        }),
        mat_enemy_lock: materials.add(StandardMaterial {
            base_color: Color::srgb(0.56, 0.16, 0.46),
            perceptual_roughness: 0.22,
            metallic: 0.72,
            ..default()
        }),
        mat_enemy_root2shell: materials.add(StandardMaterial {
            base_color: Color::srgb(0.94, 0.10, 0.56),
            emissive: LinearRgba::rgb(3.6, 0.25, 1.9),
            perceptual_roughness: 0.18,
            metallic: 0.55,
            ..default()
        }),
        mat_enemy_dirty_wrap: materials.add(StandardMaterial {
            base_color: Color::srgb(0.56, 0.94, 0.14),
            emissive: LinearRgba::rgb(1.3, 2.8, 0.18),
            perceptual_roughness: 0.22,
            metallic: 0.4,
            ..default()
        }),
        mat_enemy_uaf: materials.add(StandardMaterial {
            base_color: Color::srgba(0.68, 0.28, 1.0, 0.78),
            emissive: LinearRgba::rgb(1.6, 0.55, 3.0),
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        mat_gate_positive: materials.add(StandardMaterial {
            base_color: Color::srgba(0.12, 0.78, 1.0, 0.72),
            base_color_texture: Some(gate_curtain_tex.clone()),
            emissive: LinearRgba::rgb(0.32, 1.85, 2.9),
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            perceptual_roughness: 0.1,
            ..default()
        }),
        mat_gate_negative: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.20, 0.26, 0.74),
            base_color_texture: Some(gate_curtain_tex.clone()),
            emissive: LinearRgba::rgb(2.7, 0.30, 0.36),
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            perceptual_roughness: 0.1,
            ..default()
        }),
        mat_gate_livepatch: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.84, 0.18, 0.76),
            base_color_texture: Some(gate_curtain_tex.clone()),
            emissive: LinearRgba::rgb(2.8, 2.0, 0.24),
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            perceptual_roughness: 0.1,
            ..default()
        }),
        mat_gate_trojan: materials.add(StandardMaterial {
            base_color: Color::srgba(0.18, 0.90, 0.52, 0.72),
            base_color_texture: Some(gate_curtain_tex),
            emissive: LinearRgba::rgb(0.45, 2.2, 0.95),
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            perceptual_roughness: 0.12,
            ..default()
        }),
        mat_gate_frame: materials.add(StandardMaterial {
            base_color: Color::srgb(0.84, 0.89, 0.96),
            metallic: 0.82,
            perceptual_roughness: 0.18,
            ..default()
        }),
        mat_obstacle: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(hazard_tex),
            emissive: LinearRgba::rgb(0.45, 0.18, 0.04),
            metallic: 0.45,
            perceptual_roughness: 0.28,
            ..default()
        }),
        mat_crate: materials.add(StandardMaterial {
            base_color: Color::srgb(0.24, 0.94, 0.72),
            base_color_texture: Some(crate_tex.clone()),
            emissive: LinearRgba::rgb(0.25, 1.35, 0.95),
            metallic: 0.35,
            perceptual_roughness: 0.22,
            ..default()
        }),
        mat_weapon_crate: materials.add(StandardMaterial {
            base_color: Color::srgb(0.24, 0.64, 1.0),
            base_color_texture: Some(crate_tex.clone()),
            emissive: LinearRgba::rgb(0.35, 1.25, 2.8),
            metallic: 0.48,
            perceptual_roughness: 0.20,
            ..default()
        }),
        mat_cursed_crate: materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.12, 0.38),
            base_color_texture: Some(crate_tex),
            emissive: LinearRgba::rgb(3.2, 0.20, 1.1),
            metallic: 0.40,
            perceptual_roughness: 0.24,
            ..default()
        }),
        mat_speed_pad: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(speed_tex),
            emissive: LinearRgba::rgb(0.22, 2.3, 1.9),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.15,
            ..default()
        }),
        mat_cron_gear: materials.add(StandardMaterial {
            base_color: Color::srgb(0.82, 0.88, 0.96),
            emissive: LinearRgba::rgb(0.35, 0.65, 1.2),
            metallic: 0.86,
            perceptual_roughness: 0.18,
            ..default()
        }),
        mat_relay_enemy: materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.22, 0.34),
            emissive: LinearRgba::rgb(3.0, 0.38, 0.52),
            metallic: 0.4,
            perceptual_roughness: 0.18,
            ..default()
        }),
        mat_relay_friendly: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.88, 1.0),
            emissive: LinearRgba::rgb(0.45, 2.6, 3.6),
            metallic: 0.4,
            perceptual_roughness: 0.16,
            ..default()
        }),
        mat_monolith: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.16, 0.26),
            metallic: 0.76,
            perceptual_roughness: 0.24,
            ..default()
        }),
        mat_monolith_core: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.18, 0.30),
            emissive: LinearRgba::rgb(4.2, 0.40, 0.65),
            perceptual_roughness: 0.10,
            ..default()
        }),
        mat_hp_bg: materials.add(StandardMaterial {
            base_color: Color::srgb(0.08, 0.10, 0.16),
            unlit: true,
            ..default()
        }),
        mat_hp_fill: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.26, 0.34),
            emissive: LinearRgba::rgb(2.6, 0.4, 0.5),
            unlit: true,
            ..default()
        }),
        deck_scroll_v: 0.0,
        gate_sign_cache: HashMap::new(),
    };

    let lane_width = config.lane_half_width * 2.0;
    let lane_len = (config.player_z - config.enemy_base_z) + 12.0;
    let lane_center_z = (config.player_z + config.enemy_base_z) * 0.5;

    // 1. Seamlessly scrolling vertical cyber-highway deck + architectural beveled under-chassis.
    commands.spawn((
        BattleSceneVisual,
        Mesh3d(meshes.add(Cuboid::new(lane_width + 0.6, 0.42, lane_len))),
        MeshMaterial3d(deck_mat),
        Transform::from_xyz(0.0, -0.21, lane_center_z),
    ));
    commands.spawn((
        BattleSceneVisual,
        Mesh3d(meshes.add(Cuboid::new(lane_width + 2.6, 0.85, lane_len + 1.8))),
        MeshMaterial3d(pillar_body_mat.clone()),
        Transform::from_xyz(0.0, -0.82, lane_center_z),
    ));

    // Glowing Defender Perimeter line strip right under the Defender Sentinel wall.
    commands.spawn((
        BattleSceneVisual,
        NotShadowCaster,
        Mesh3d(meshes.add(Cuboid::new(lane_width - 0.2, 0.05, 0.22))),
        MeshMaterial3d(rail_mat.clone()),
        Transform::from_xyz(0.0, 0.03, config.player_z - 1.95),
    ));

    // 2. Stepped metallic side curbs + glowing neon guide rails.
    let curb_mesh = meshes.add(Cuboid::new(0.65, 0.48, lane_len + 0.4));
    let rail_mesh = meshes.add(
        Capsule3d::new(0.14, lane_len)
            .mesh()
            .latitudes(10)
            .longitudes(18),
    );
    for side in [-1.0_f32, 1.0] {
        commands.spawn((
            BattleSceneVisual,
            Mesh3d(curb_mesh.clone()),
            MeshMaterial3d(pillar_body_mat.clone()),
            Transform::from_xyz(side * (config.lane_half_width + 0.42), 0.12, lane_center_z),
        ));
        commands.spawn((
            BattleSceneVisual,
            Mesh3d(rail_mesh.clone()),
            MeshMaterial3d(rail_mat.clone()),
            Transform::from_xyz(side * (config.lane_half_width + 0.30), 0.42, lane_center_z)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ));
    }

    // 3. Vertical-Scrolling Flanking Data-Center Server Towers + Light Pylons!
    // Continuously scroll from far horizon (-32) past the player (+22) for dynamic vertical-scroller motion.
    let tower_mesh = meshes.add(Cuboid::new(2.2, 7.6, 2.4));
    let strip_mesh = meshes.add(Cuboid::new(0.18, 6.2, 0.28));
    let pylon_mesh = meshes.add(Cuboid::new(0.32, 2.2, 0.32));
    for i in 0..6 {
        let z = -32.0 + (i as f32) * 9.0;
        for side in [-1.0_f32, 1.0] {
            let tx = side * (config.lane_half_width + 3.15);
            commands
                .spawn((
                    BattleSceneVisual,
                    ScrollingDecor {
                        speed: 7.2,
                        z_min: -32.0,
                        z_max: 22.0,
                    },
                    Transform::from_xyz(tx, 2.4, z),
                    Visibility::default(),
                ))
                .with_children(|tower| {
                    tower.spawn((
                        Mesh3d(tower_mesh.clone()),
                        MeshMaterial3d(pillar_body_mat.clone()),
                    ));
                    tower.spawn((
                        Mesh3d(strip_mesh.clone()),
                        MeshMaterial3d(rail_mat.clone()),
                        Transform::from_xyz(-side * 1.12, 0.15, 0.0),
                    ));
                    // Roadside glowing speed marker pylon closer to the lane rail.
                    tower.spawn((
                        NotShadowCaster,
                        Mesh3d(pylon_mesh.clone()),
                        MeshMaterial3d(rail_mat.clone()),
                        Transform::from_xyz(-side * 2.15, -1.2, 2.2),
                    ));
                });
        }
    }

    // Distant framing arch behind the Enemy Monolith.
    commands.spawn((
        BattleSceneVisual,
        Mesh3d(meshes.add(Cuboid::new(lane_width + 6.4, 0.75, 0.95))),
        MeshMaterial3d(pillar_body_mat.clone()),
        Transform::from_xyz(0.0, 6.4, config.enemy_base_z - 2.2),
    ));
    commands.spawn((
        BattleSceneVisual,
        Mesh3d(meshes.add(Cuboid::new(lane_width + 4.8, 0.18, 0.24))),
        MeshMaterial3d(rail_mat.clone()),
        Transform::from_xyz(0.0, 5.95, config.enemy_base_z - 1.75),
    ));

    // 4. Sleek Moving Squad Formation Halo Ring + Sidecar Cute Ferris riding alongside your Tux Squad!
    commands
        .spawn((
            BattleSceneVisual,
            LauncherVisual,
            Transform::from_xyz(0.0, 0.06, config.player_z - 0.85),
            Visibility::default(),
        ))
        .with_children(|parent| {
            parent.spawn((
                NotShadowCaster,
                Mesh3d(
                    meshes.add(
                        Torus::new(1.38, 1.48)
                            .mesh()
                            .minor_resolution(10)
                            .major_resolution(36),
                    ),
                ),
                MeshMaterial3d(rail_mat),
                Transform::from_xyz(0.0, 0.02, 0.0),
            ));

            // Cute Ferris partner riding alongside your Tux Squad!
            parent
                .spawn((
                    Transform::from_xyz(1.75, 0.44, 0.35)
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::PI + 0.35)),
                    Visibility::default(),
                ))
                .with_children(|sidecar| {
                    spawn_cute_ferris_parts(sidecar, &assets, Vec3::ZERO, 0.96);
                });
        });

    let _ = season;
    commands.insert_resource(assets);
}

fn spawn_seasonal_tux_hat(
    parent: &mut ChildSpawnerCommands,
    assets: &BattleRenderAssets,
    offset: Vec3,
    scale: f32,
    season: SeasonId,
) {
    let head_top = offset + Vec3::new(0.0, 0.42, 0.0) * scale;
    match season {
        SeasonId::Christmas => {
            parent.spawn((
                Mesh3d(assets.hat_cone_mesh.clone()),
                MeshMaterial3d(assets.mat_santa_red.clone()),
                Transform::from_translation(head_top + Vec3::new(0.02, 0.35, 0.04) * scale)
                    .with_rotation(Quat::from_rotation_z(-0.22))
                    .with_scale(Vec3::splat(0.68 * scale)),
            ));
            parent.spawn((
                Mesh3d(assets.unit_belly_mesh.clone()),
                MeshMaterial3d(assets.mat_tux_belly.clone()),
                Transform::from_translation(head_top + Vec3::new(0.0, 0.24, 0.02) * scale)
                    .with_scale(Vec3::new(0.66, 0.16, 0.66) * scale),
            ));
            parent.spawn((
                Mesh3d(assets.unit_eye_mesh.clone()),
                MeshMaterial3d(assets.mat_tux_belly.clone()),
                Transform::from_translation(head_top + Vec3::new(0.09, 0.51, 0.04) * scale)
                    .with_scale(Vec3::splat(0.95 * scale)),
            ));
        }
        SeasonId::Easter => {
            for side in [-1.0_f32, 1.0] {
                parent.spawn((
                    Mesh3d(assets.bunny_ear_mesh.clone()),
                    MeshMaterial3d(assets.mat_tux_belly.clone()),
                    Transform::from_translation(
                        head_top + Vec3::new(side * 0.13, 0.44, 0.0) * scale,
                    )
                    .with_rotation(Quat::from_rotation_z(-side * 0.16))
                    .with_scale(Vec3::splat(scale)),
                ));
                parent.spawn((
                    Mesh3d(assets.bunny_ear_mesh.clone()),
                    MeshMaterial3d(assets.mat_bunny_pink.clone()),
                    Transform::from_translation(
                        head_top + Vec3::new(side * 0.13, 0.44, -0.04) * scale,
                    )
                    .with_rotation(Quat::from_rotation_z(-side * 0.16))
                    .with_scale(Vec3::new(0.65, 0.80, 0.65) * scale),
                ));
            }
        }
        SeasonId::NewYear => {
            parent.spawn((
                Mesh3d(assets.hat_cone_mesh.clone()),
                MeshMaterial3d(assets.mat_hardened_halo.clone()),
                Transform::from_translation(head_top + Vec3::new(0.0, 0.45, 0.0) * scale)
                    .with_scale(Vec3::new(0.80, 1.0, 0.80) * scale),
            ));
            parent.spawn((
                Mesh3d(assets.unit_eye_mesh.clone()),
                MeshMaterial3d(assets.mat_tux_belly.clone()),
                Transform::from_translation(head_top + Vec3::new(0.0, 0.68, 0.0) * scale)
                    .with_scale(Vec3::splat(1.2 * scale)),
            ));
        }
        SeasonId::Halloween => {
            parent.spawn((
                Mesh3d(assets.hat_cone_mesh.clone()),
                MeshMaterial3d(assets.mat_witch_purple.clone()),
                Transform::from_translation(head_top + Vec3::new(0.0, 0.46, 0.0) * scale)
                    .with_scale(Vec3::new(0.90, 1.10, 0.90) * scale),
            ));
            parent.spawn((
                Mesh3d(assets.unit_belly_mesh.clone()),
                MeshMaterial3d(assets.mat_tux_beak.clone()),
                Transform::from_translation(head_top + Vec3::new(0.0, 0.27, 0.0) * scale)
                    .with_scale(Vec3::new(1.25, 0.12, 1.25) * scale),
            ));
        }
        SeasonId::KernelDay => {
            parent.spawn((
                Mesh3d(assets.unit_belly_mesh.clone()),
                MeshMaterial3d(assets.mat_hardened_halo.clone()),
                Transform::from_translation(head_top + Vec3::new(0.0, 0.30, 0.0) * scale)
                    .with_scale(Vec3::new(0.82, 0.30, 0.82) * scale),
            ));
        }
        SeasonId::None => {}
    }
}

/// Sculpted iconic 3D Cute Tux penguin: plump pear-shaped dark torso with tail tuft, wide glossy
/// white front-and-side belly, round head with big close-set vertical white oval Tux eyes + glossy
/// pupils + catchlights, wide sculpted golden-orange upper/lower bill, animated flapping flippers,
/// and huge iconic bright-orange webbed penguin feet!
fn spawn_cute_tux_parts(
    parent: &mut ChildSpawnerCommands,
    assets: &BattleRenderAssets,
    offset: Vec3,
    scale: f32,
    hardened: bool,
    season: SeasonId,
    anim_phase: f32,
) {
    // Plump pear-shaped black penguin body.
    parent.spawn((
        Mesh3d(assets.unit_body_mesh.clone()),
        MeshMaterial3d(assets.mat_tux_dark.clone()),
        Transform::from_translation(offset + Vec3::new(0.0, -0.02, 0.02) * scale)
            .with_scale(Vec3::new(1.08, 1.14, 0.98) * scale),
    ));
    // Cute little black penguin tail tuft sticking out the back (+Z) so Tux reads cleanly from behind too!
    parent.spawn((
        Mesh3d(assets.unit_beak_mesh.clone()),
        MeshMaterial3d(assets.mat_tux_dark.clone()),
        Transform::from_translation(offset + Vec3::new(0.0, -0.22, 0.34) * scale)
            .with_rotation(Quat::from_rotation_x(-0.35))
            .with_scale(Vec3::new(1.25, 0.72, 1.55) * scale),
    ));
    // Oversized cute round penguin head.
    parent.spawn((
        Mesh3d(assets.unit_head_mesh.clone()),
        MeshMaterial3d(assets.mat_tux_dark.clone()),
        Transform::from_translation(offset + Vec3::new(0.0, 0.42, -0.02) * scale)
            .with_scale(Vec3::new(1.08, 1.02, 1.04) * scale),
    ));
    // Wide bright glossy white Tux belly wrapping across the front and curving around the sides!
    parent.spawn((
        Mesh3d(assets.unit_belly_mesh.clone()),
        MeshMaterial3d(assets.mat_tux_belly.clone()),
        Transform::from_translation(offset + Vec3::new(0.0, -0.04, -0.14) * scale)
            .with_scale(Vec3::new(1.06, 1.10, 0.86) * scale),
    ));
    // Iconic WIDE golden-orange penguin bill (broad upper bill + smiling lower bill).
    parent.spawn((
        Mesh3d(assets.unit_beak_mesh.clone()),
        MeshMaterial3d(assets.mat_tux_beak.clone()),
        Transform::from_translation(offset + Vec3::new(0.0, 0.37, -0.32) * scale)
            .with_scale(Vec3::new(1.68, 0.56, 1.50) * scale),
    ));
    parent.spawn((
        Mesh3d(assets.unit_beak_mesh.clone()),
        MeshMaterial3d(assets.mat_tux_beak.clone()),
        Transform::from_translation(offset + Vec3::new(0.0, 0.31, -0.29) * scale)
            .with_scale(Vec3::new(1.26, 0.44, 1.18) * scale),
    ));
    // Iconic Larry Ewing Tux vertical oval white eyes + large glossy black pupils + catchlights!
    for side in [-1.0_f32, 1.0] {
        parent.spawn((
            Mesh3d(assets.unit_eye_mesh.clone()),
            MeshMaterial3d(assets.mat_tux_belly.clone()),
            Transform::from_translation(offset + Vec3::new(side * 0.095, 0.49, -0.25) * scale)
                .with_scale(Vec3::new(1.08, 1.48, 0.82) * scale),
        ));
        parent.spawn((
            Mesh3d(assets.unit_pupil_mesh.clone()),
            MeshMaterial3d(assets.mat_tux_pupil.clone()),
            Transform::from_translation(offset + Vec3::new(side * 0.088, 0.48, -0.302) * scale)
                .with_scale(Vec3::new(1.15, 1.32, 0.90) * scale),
        ));
        parent.spawn((
            Mesh3d(assets.unit_pupil_mesh.clone()),
            MeshMaterial3d(assets.mat_tux_belly.clone()),
            Transform::from_translation(offset + Vec3::new(side * 0.105, 0.51, -0.324) * scale)
                .with_scale(Vec3::splat(0.42 * scale)),
        ));
        // Rosy blush cheek!
        parent.spawn((
            Mesh3d(assets.unit_pupil_mesh.clone()),
            MeshMaterial3d(assets.mat_tux_cheek.clone()),
            Transform::from_translation(offset + Vec3::new(side * 0.19, 0.38, -0.22) * scale)
                .with_scale(Vec3::new(1.30, 0.72, 0.65) * scale),
        ));
        // Animated broad glossy black penguin flipper!
        let flipper_y = offset.y + 0.06 * scale;
        parent.spawn((
            TuxFlipper {
                side,
                base_y: flipper_y,
                phase: anim_phase,
            },
            Mesh3d(assets.unit_flipper_mesh.clone()),
            MeshMaterial3d(assets.mat_tux_dark.clone()),
            Transform::from_translation(offset + Vec3::new(side * 0.41, 0.06, 0.0) * scale)
                .with_rotation(Quat::from_rotation_z(side * 0.56))
                .with_scale(Vec3::new(1.15, 1.18, 0.78) * scale),
        ));
        // Animated HUGE iconic bright-orange webbed Tux penguin foot!
        let foot_z = offset.z - 0.14 * scale;
        parent.spawn((
            TuxFoot {
                side,
                base_z: foot_z,
                phase: anim_phase,
            },
            Mesh3d(assets.unit_foot_mesh.clone()),
            MeshMaterial3d(assets.mat_tux_beak.clone()),
            Transform::from_translation(offset + Vec3::new(side * 0.21, -0.37, -0.14) * scale)
                .with_rotation(Quat::from_rotation_y(-side * 0.26))
                .with_scale(Vec3::new(1.48, 0.42, 1.92) * scale),
        ));
    }

    if hardened {
        parent.spawn((
            NotShadowCaster,
            Mesh3d(assets.halo_torus_mesh.clone()),
            MeshMaterial3d(assets.mat_hardened_halo.clone()),
            Transform::from_translation(offset + Vec3::new(0.0, 0.04, 0.0) * scale)
                .with_scale(Vec3::splat(scale)),
        ));
    }
    spawn_seasonal_tux_hat(parent, assets, offset, scale, season);
}

/// Sculpted cute 3D Ferris crab with glossy rounded shell, raised stalked eyes, and twin pincers.
fn spawn_cute_ferris_parts(
    parent: &mut ChildSpawnerCommands,
    assets: &BattleRenderAssets,
    offset: Vec3,
    scale: f32,
) {
    parent.spawn((
        Mesh3d(assets.unit_body_mesh.clone()),
        MeshMaterial3d(assets.mat_ferris.clone()),
        Transform::from_translation(offset).with_scale(Vec3::new(1.24, 0.72, 1.02) * scale),
    ));
    for side in [-1.0_f32, 1.0] {
        // Raised crab eyes + dark glossy pupils.
        parent.spawn((
            Mesh3d(assets.unit_eye_mesh.clone()),
            MeshMaterial3d(assets.mat_tux_belly.clone()),
            Transform::from_translation(offset + Vec3::new(side * 0.16, 0.24, -0.22) * scale)
                .with_scale(Vec3::splat(1.08 * scale)),
        ));
        parent.spawn((
            Mesh3d(assets.unit_pupil_mesh.clone()),
            MeshMaterial3d(assets.mat_tux_pupil.clone()),
            Transform::from_translation(offset + Vec3::new(side * 0.16, 0.24, -0.28) * scale)
                .with_scale(Vec3::splat(1.05 * scale)),
        ));
        // Twin cute front pincer claws!
        parent.spawn((
            Mesh3d(assets.unit_foot_mesh.clone()),
            MeshMaterial3d(assets.mat_ferris.clone()),
            Transform::from_translation(offset + Vec3::new(side * 0.42, 0.02, -0.28) * scale)
                .with_rotation(Quat::from_rotation_y(side * 0.45))
                .with_scale(Vec3::new(1.15, 0.85, 1.55) * scale),
        ));
    }
}

fn gate_banner_spec(gate: &Gate, reveal_trojans: bool) -> (String, [u8; 4], [u8; 4]) {
    let repainted = gate.repainted_timer > 0.0;
    let label = gate.kind.label(repainted);
    let compact = label
        .replace("| fork ", "")
        .replace("--jobs ", "")
        .replace("rm -rf ", "")
        .replace("OOM ", "")
        .replace("| xz ", "XZ ");

    if repainted {
        return (compact, [70, 230, 255, 255], [10, 36, 58, 245]);
    }
    match gate.kind {
        GateKind::Multiply(_) | GateKind::Add(_) => {
            (compact, [56, 212, 255, 255], [10, 32, 56, 245])
        }
        GateKind::Subtract(_) | GateKind::Divide(_) => {
            (compact, [255, 72, 90, 255], [56, 12, 22, 245])
        }
        GateKind::Livepatch => (compact, [255, 214, 64, 255], [54, 40, 10, 245]),
        GateKind::TrojanXz { cleansed, .. } => {
            if cleansed {
                (compact, [72, 245, 168, 255], [10, 46, 36, 245])
            } else if reveal_trojans {
                (compact, [255, 72, 90, 255], [56, 12, 22, 245])
            } else {
                (compact, [68, 232, 138, 255], [12, 42, 30, 245])
            }
        }
    }
}

fn get_or_create_gate_sign_material(
    assets: &mut BattleRenderAssets,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
    label: &str,
    accent: [u8; 4],
    bg: [u8; 4],
) -> (String, Handle<StandardMaterial>) {
    let cache_key = format!(
        "{label}|{:02x}{:02x}{:02x}",
        accent[0], accent[1], accent[2]
    );
    if let Some(existing) = assets.gate_sign_cache.get(&cache_key) {
        return (cache_key, existing.clone());
    }
    let tex = images.add(make_gate_banner_texture(label, accent, bg));
    let mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(tex),
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    assets
        .gate_sign_cache
        .insert(cache_key.clone(), mat.clone());
    (cache_key, mat)
}

/// Attaches sculpted smooth PBR 3D meshes, readable 3D gate signs, and fortress HP bars to newly
/// spawned simulation entities.
#[allow(clippy::too_many_arguments)]
pub fn attach_sim_visuals(
    mut commands: Commands,
    mut assets: ResMut<BattleRenderAssets>,
    loadout: Res<HeroLoadout>,
    season: Res<ActiveSeason>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    new_units: Query<(Entity, &SwarmUnit, &SimPosition), Without<UnitVisualAttached>>,
    new_gates: Query<(Entity, &Gate, &SimPosition), Without<GateVisualAttached>>,
    new_obstacles: Query<(Entity, &LaneObstacle, &SimPosition), Without<ObstacleVisualAttached>>,
    new_crates: Query<(Entity, &PowerUpCrate, &SimPosition), Without<CrateVisualAttached>>,
    new_gears: Query<(Entity, &CronGear, &SimPosition), Without<GearVisualAttached>>,
    new_pads: Query<(Entity, &SpeedPad, &SimPosition), Without<SpeedPadVisualAttached>>,
    new_relays: Query<(Entity, &CaptureRelay, &SimPosition), Without<RelayVisualAttached>>,
    new_bases: Query<(Entity, &EnemyBase, &SimPosition), Without<BaseVisualAttached>>,
    new_defenders: Query<
        (Entity, &DefenderSentinel, &SimPosition),
        Without<DefenderVisualAttached>,
    >,
) {
    let reveal_trojans = loadout.modifiers().reveal_trojans;

    for (entity, unit, pos) in &new_units {
        let mut ec = commands.entity(entity);
        ec.insert((
            UnitVisualAttached,
            SpawnPopAnim {
                age: 0.0,
                duration: 0.24,
            },
            Transform::from_xyz(pos.current.x, 0.42, pos.current.y),
            Visibility::default(),
        ));

        ec.with_children(|parent| {
            if unit.team == Team::Friendly {
                match unit.kind {
                    UnitKind::MiniFerris | UnitKind::Champion(HeroId::Ferris) => {
                        spawn_cute_ferris_parts(parent, &assets, Vec3::ZERO, 1.0);
                        if unit.hardened {
                            parent.spawn((
                                NotShadowCaster,
                                Mesh3d(assets.halo_torus_mesh.clone()),
                                MeshMaterial3d(assets.mat_hardened_halo.clone()),
                                Transform::from_xyz(0.0, 0.04, 0.0),
                            ));
                        }
                    }
                    _ => {
                        spawn_cute_tux_parts(
                            parent,
                            &assets,
                            Vec3::ZERO,
                            1.0,
                            unit.hardened,
                            season.season,
                            unit.anim_phase,
                        );
                    }
                }
            } else {
                match unit.kind {
                    UnitKind::Root2ShellElite => {
                        // Tall obsidian-magenta Cyber-Terminal Wraith with floating blade-wings & glitch ring.
                        parent.spawn((
                            Mesh3d(assets.enemy_cube_mesh.clone()),
                            MeshMaterial3d(assets.mat_monolith.clone()),
                            Transform::from_xyz(0.0, 0.16, 0.0)
                                .with_scale(Vec3::new(0.82, 1.35, 0.78)),
                        ));
                        parent.spawn((
                            Mesh3d(assets.enemy_visor_mesh.clone()),
                            MeshMaterial3d(assets.mat_enemy_root2shell.clone()),
                            Transform::from_xyz(0.0, 0.32, -0.34)
                                .with_scale(Vec3::new(1.15, 1.25, 0.9)),
                        ));
                        for side in [-1.0_f32, 1.0] {
                            parent.spawn((
                                Mesh3d(assets.hat_cone_mesh.clone()),
                                MeshMaterial3d(assets.mat_enemy_root2shell.clone()),
                                Transform::from_xyz(side * 0.56, 0.28, 0.05)
                                    .with_rotation(Quat::from_rotation_z(-side * 0.65))
                                    .with_scale(Vec3::new(0.65, 1.45, 0.55)),
                            ));
                        }
                        parent.spawn((
                            NotShadowCaster,
                            RotatingOrnament { speed: 3.4 },
                            Mesh3d(assets.halo_torus_mesh.clone()),
                            MeshMaterial3d(assets.mat_enemy_visor.clone()),
                            Transform::from_xyz(0.0, 0.14, 0.0)
                                .with_rotation(Quat::from_rotation_x(0.65))
                                .with_scale(Vec3::splat(1.32)),
                        ));
                    }
                    UnitKind::DirtyWrapUnpriv | UnitKind::DirtyWrapRoot => {
                        // Toxic-lime armored Bio-Bot with visor & legs (gains obsidian pauldrons on uid=0).
                        parent.spawn((
                            Mesh3d(assets.enemy_padlock_mesh.clone()),
                            MeshMaterial3d(assets.mat_enemy_dirty_wrap.clone()),
                            Transform::from_xyz(0.0, 0.08, 0.0)
                                .with_scale(Vec3::new(0.92, 0.95, 1.05)),
                        ));
                        parent.spawn((
                            Mesh3d(assets.enemy_visor_mesh.clone()),
                            MeshMaterial3d(assets.mat_monolith.clone()),
                            Transform::from_xyz(0.0, 0.18, -0.22).with_scale(Vec3::splat(0.85)),
                        ));
                        for side in [-1.0_f32, 1.0] {
                            parent.spawn((
                                Mesh3d(assets.unit_flipper_mesh.clone()),
                                MeshMaterial3d(assets.mat_monolith.clone()),
                                Transform::from_xyz(side * 0.22, -0.26, 0.0)
                                    .with_scale(Vec3::splat(0.95)),
                            ));
                            if unit.kind == UnitKind::DirtyWrapRoot {
                                parent.spawn((
                                    Mesh3d(assets.enemy_cube_mesh.clone()),
                                    MeshMaterial3d(assets.mat_monolith.clone()),
                                    Transform::from_xyz(side * 0.42, 0.26, 0.0)
                                        .with_scale(Vec3::new(0.36, 0.48, 0.45)),
                                ));
                            }
                        }
                    }
                    UnitKind::UafEcho => {
                        // Floating translucent violet Glitch Crystal.
                        parent.spawn((
                            NotShadowCaster,
                            Mesh3d(assets.hat_cone_mesh.clone()),
                            MeshMaterial3d(assets.mat_enemy_uaf.clone()),
                            Transform::from_xyz(0.0, 0.22, 0.0).with_scale(Vec3::splat(1.2)),
                        ));
                        parent.spawn((
                            NotShadowCaster,
                            Mesh3d(assets.hat_cone_mesh.clone()),
                            MeshMaterial3d(assets.mat_enemy_uaf.clone()),
                            Transform::from_xyz(0.0, -0.18, 0.0)
                                .with_rotation(Quat::from_rotation_x(std::f32::consts::PI))
                                .with_scale(Vec3::splat(1.2)),
                        ));
                    }
                    UnitKind::DrmLock => {
                        // Sculpted Padlock Golem: armored padlock body, chrome shackle, neon keyhole & legs.
                        parent.spawn((
                            Mesh3d(assets.enemy_padlock_mesh.clone()),
                            MeshMaterial3d(assets.mat_enemy_lock.clone()),
                            Transform::from_xyz(0.0, 0.06, 0.0),
                        ));
                        parent.spawn((
                            Mesh3d(assets.enemy_shackle_mesh.clone()),
                            MeshMaterial3d(assets.mat_gate_frame.clone()),
                            Transform::from_xyz(0.0, 0.38, 0.0)
                                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                        ));
                        parent.spawn((
                            Mesh3d(assets.unit_pupil_mesh.clone()),
                            MeshMaterial3d(assets.mat_enemy_visor.clone()),
                            Transform::from_xyz(0.0, 0.08, -0.22).with_scale(Vec3::splat(2.1)),
                        ));
                        for side in [-1.0_f32, 1.0] {
                            parent.spawn((
                                Mesh3d(assets.unit_flipper_mesh.clone()),
                                MeshMaterial3d(assets.mat_monolith.clone()),
                                Transform::from_xyz(side * 0.18, -0.28, 0.0)
                                    .with_scale(Vec3::splat(0.9)),
                            ));
                        }
                    }
                    UnitKind::KernelOgre => {
                        // Towering Heavy Cyber-Juggernaut Brute with horned obsidian helmet,
                        // glowing crimson furnace core, twin shoulder cannons & floating 3D HP bar!
                        parent.spawn((
                            Mesh3d(assets.enemy_cube_mesh.clone()),
                            MeshMaterial3d(assets.mat_monolith.clone()),
                            Transform::from_xyz(0.0, 0.22, 0.0)
                                .with_scale(Vec3::new(1.22, 1.38, 1.05)),
                        ));
                        parent.spawn((
                            Mesh3d(assets.enemy_visor_mesh.clone()),
                            MeshMaterial3d(assets.mat_monolith_core.clone()),
                            Transform::from_xyz(0.0, 0.42, -0.40)
                                .with_scale(Vec3::new(1.28, 1.15, 0.85)),
                        ));
                        parent.spawn((
                            Mesh3d(assets.enemy_visor_mesh.clone()),
                            MeshMaterial3d(assets.mat_enemy_visor.clone()),
                            Transform::from_xyz(0.0, 0.08, -0.40)
                                .with_scale(Vec3::new(0.95, 1.45, 0.72)),
                        ));
                        for side in [-1.0_f32, 1.0] {
                            // Huge crimson battle horns!
                            parent.spawn((
                                Mesh3d(assets.hat_cone_mesh.clone()),
                                MeshMaterial3d(assets.mat_enemy_drone.clone()),
                                Transform::from_xyz(side * 0.36, 0.86, -0.05)
                                    .with_rotation(Quat::from_rotation_z(-side * 0.35))
                                    .with_scale(Vec3::new(0.68, 1.05, 0.68)),
                            ));
                            // Twin heavy armored pauldrons & cannons!
                            parent.spawn((
                                Mesh3d(assets.enemy_padlock_mesh.clone()),
                                MeshMaterial3d(assets.mat_enemy_drone.clone()),
                                Transform::from_xyz(side * 0.62, 0.38, -0.08)
                                    .with_scale(Vec3::new(0.58, 0.72, 0.92)),
                            ));
                            parent.spawn((
                                Mesh3d(assets.unit_flipper_mesh.clone()),
                                MeshMaterial3d(assets.mat_monolith.clone()),
                                Transform::from_xyz(side * 0.28, -0.34, 0.0)
                                    .with_scale(Vec3::splat(1.32)),
                            ));
                        }
                        // Floating 3D world-space HP bar above KernelOgre!
                        parent.spawn((
                            NotShadowCaster,
                            Mesh3d(assets.unit_hp_bg_mesh.clone()),
                            MeshMaterial3d(assets.mat_hp_bg.clone()),
                            Transform::from_xyz(0.0, 1.38, 0.0),
                        ));
                        parent.spawn((
                            NotShadowCaster,
                            UnitHpFillVisual { half_width: 0.71 },
                            Mesh3d(assets.unit_hp_fill_mesh.clone()),
                            MeshMaterial3d(assets.mat_hp_fill.clone()),
                            Transform::from_xyz(0.0, 1.38, -0.03),
                        ));
                    }
                    UnitKind::Boss(boss_kind) => {
                        match boss_kind {
                            BossKind::SpiderMech => {
                                // 4-legged Crimson Dreadnought Spider-Mech with wide armored turret,
                                // blazing cyclops cannon visor, twin missile pods & spinning radar crown!
                                parent.spawn((
                                    Mesh3d(assets.enemy_cube_mesh.clone()),
                                    MeshMaterial3d(assets.mat_monolith.clone()),
                                    Transform::from_xyz(0.0, 0.30, 0.0)
                                        .with_scale(Vec3::new(1.55, 0.85, 1.32)),
                                ));
                                parent.spawn((
                                    Mesh3d(assets.enemy_sphere_mesh.clone()),
                                    MeshMaterial3d(assets.mat_enemy_drone.clone()),
                                    Transform::from_xyz(0.0, 0.68, -0.05)
                                        .with_scale(Vec3::new(1.25, 0.92, 1.15)),
                                ));
                                parent.spawn((
                                    Mesh3d(assets.enemy_visor_mesh.clone()),
                                    MeshMaterial3d(assets.mat_monolith_core.clone()),
                                    Transform::from_xyz(0.0, 0.66, -0.46)
                                        .with_scale(Vec3::new(1.42, 1.45, 0.90)),
                                ));
                                // 4 heavy spider-walker legs!
                                for sx in [-1.0_f32, 1.0] {
                                    for sz in [-0.45_f32, 0.45] {
                                        parent.spawn((
                                            Mesh3d(assets.unit_flipper_mesh.clone()),
                                            MeshMaterial3d(assets.mat_enemy_drone.clone()),
                                            Transform::from_xyz(sx * 0.78, -0.04, sz)
                                                .with_rotation(Quat::from_rotation_z(-sx * 0.62))
                                                .with_scale(Vec3::new(1.45, 2.05, 1.45)),
                                        ));
                                    }
                                    // Twin side missile pods.
                                    parent.spawn((
                                        Mesh3d(assets.enemy_padlock_mesh.clone()),
                                        MeshMaterial3d(assets.mat_enemy_lock.clone()),
                                        Transform::from_xyz(sx * 0.82, 0.56, -0.15)
                                            .with_scale(Vec3::new(0.55, 0.65, 0.95)),
                                    ));
                                }
                                parent.spawn((
                                    NotShadowCaster,
                                    RotatingOrnament { speed: 2.6 },
                                    Mesh3d(assets.crate_ring_mesh.clone()),
                                    MeshMaterial3d(assets.mat_enemy_visor.clone()),
                                    Transform::from_xyz(0.0, 1.08, 0.0)
                                        .with_scale(Vec3::splat(0.75)),
                                ));
                            }
                            BossKind::DrmTitan => {
                                // Towering Armored Padlock Colossus with chrome shackle crown,
                                // glowing crimson keyhole furnace & twin crushing gauntlets!
                                parent.spawn((
                                    Mesh3d(assets.enemy_padlock_mesh.clone()),
                                    MeshMaterial3d(assets.mat_enemy_lock.clone()),
                                    Transform::from_xyz(0.0, 0.28, 0.0)
                                        .with_scale(Vec3::new(1.82, 1.72, 1.55)),
                                ));
                                parent.spawn((
                                    RotatingOrnament { speed: 1.5 },
                                    Mesh3d(assets.enemy_shackle_mesh.clone()),
                                    MeshMaterial3d(assets.mat_gate_frame.clone()),
                                    Transform::from_xyz(0.0, 1.05, 0.0)
                                        .with_rotation(Quat::from_rotation_x(
                                            std::f32::consts::FRAC_PI_2,
                                        ))
                                        .with_scale(Vec3::splat(2.05)),
                                ));
                                parent.spawn((
                                    Mesh3d(assets.enemy_sphere_mesh.clone()),
                                    MeshMaterial3d(assets.mat_monolith_core.clone()),
                                    Transform::from_xyz(0.0, 0.34, -0.34)
                                        .with_scale(Vec3::splat(0.76)),
                                ));
                                for side in [-1.0_f32, 1.0] {
                                    parent.spawn((
                                        Mesh3d(assets.enemy_cube_mesh.clone()),
                                        MeshMaterial3d(assets.mat_hardened_halo.clone()),
                                        Transform::from_xyz(side * 0.88, 0.18, -0.22)
                                            .with_scale(Vec3::new(0.55, 0.72, 0.82)),
                                    ));
                                    parent.spawn((
                                        Mesh3d(assets.unit_flipper_mesh.clone()),
                                        MeshMaterial3d(assets.mat_monolith.clone()),
                                        Transform::from_xyz(side * 0.36, -0.32, 0.0)
                                            .with_scale(Vec3::splat(1.5)),
                                    ));
                                }
                            }
                            BossKind::Root2ShellOverlord => {
                                // Winged Obsidian-Magenta Glitch Overlord with massive cyber wings,
                                // blazing terminal visor & dual counter-rotating orbital glitch rings!
                                parent.spawn((
                                    Mesh3d(assets.enemy_cube_mesh.clone()),
                                    MeshMaterial3d(assets.mat_monolith.clone()),
                                    Transform::from_xyz(0.0, 0.36, 0.0)
                                        .with_scale(Vec3::new(1.15, 1.75, 1.05)),
                                ));
                                parent.spawn((
                                    Mesh3d(assets.enemy_visor_mesh.clone()),
                                    MeshMaterial3d(assets.mat_enemy_root2shell.clone()),
                                    Transform::from_xyz(0.0, 0.62, -0.44)
                                        .with_scale(Vec3::new(1.60, 1.65, 0.95)),
                                ));
                                for side in [-1.0_f32, 1.0] {
                                    parent.spawn((
                                        Mesh3d(assets.hat_cone_mesh.clone()),
                                        MeshMaterial3d(assets.mat_enemy_root2shell.clone()),
                                        Transform::from_xyz(side * 0.98, 0.62, 0.08)
                                            .with_rotation(Quat::from_rotation_z(-side * 0.88))
                                            .with_scale(Vec3::new(0.92, 2.35, 0.65)),
                                    ));
                                    parent.spawn((
                                        Mesh3d(assets.hat_cone_mesh.clone()),
                                        MeshMaterial3d(assets.mat_enemy_visor.clone()),
                                        Transform::from_xyz(side * 0.62, 0.14, -0.18)
                                            .with_rotation(Quat::from_rotation_z(-side * 0.45))
                                            .with_scale(Vec3::new(0.55, 1.45, 0.55)),
                                    ));
                                }
                                parent.spawn((
                                    NotShadowCaster,
                                    RotatingOrnament { speed: 3.2 },
                                    Mesh3d(assets.crate_ring_mesh.clone()),
                                    MeshMaterial3d(assets.mat_enemy_root2shell.clone()),
                                    Transform::from_xyz(0.0, 0.45, 0.0)
                                        .with_rotation(Quat::from_rotation_x(0.55))
                                        .with_scale(Vec3::splat(1.25)),
                                ));
                                parent.spawn((
                                    NotShadowCaster,
                                    RotatingOrnament { speed: -2.4 },
                                    Mesh3d(assets.crate_ring_mesh.clone()),
                                    MeshMaterial3d(assets.mat_enemy_visor.clone()),
                                    Transform::from_xyz(0.0, 0.45, 0.0)
                                        .with_rotation(Quat::from_rotation_z(0.65))
                                        .with_scale(Vec3::splat(1.08)),
                                ));
                            }
                        }
                        // Floating 3D world-space Boss Health Bar above the Boss!
                        parent.spawn((
                            NotShadowCaster,
                            Mesh3d(assets.unit_hp_bg_mesh.clone()),
                            MeshMaterial3d(assets.mat_hp_bg.clone()),
                            Transform::from_xyz(0.0, 1.72, 0.0)
                                .with_scale(Vec3::new(1.45, 1.35, 1.0)),
                        ));
                        parent.spawn((
                            NotShadowCaster,
                            UnitHpFillVisual { half_width: 1.03 },
                            Mesh3d(assets.unit_hp_fill_mesh.clone()),
                            MeshMaterial3d(assets.mat_hp_fill.clone()),
                            Transform::from_xyz(0.0, 1.72, -0.04)
                                .with_scale(Vec3::new(1.45, 1.35, 1.0)),
                        ));
                    }
                    UnitKind::BloatwareCube => {
                        // Heavy Server-Rack Mech Brute with twin glowing LED vent bars & shoulder armor.
                        parent.spawn((
                            Mesh3d(assets.enemy_cube_mesh.clone()),
                            MeshMaterial3d(assets.mat_monolith.clone()),
                            Transform::from_xyz(0.0, 0.10, 0.0)
                                .with_scale(Vec3::new(1.05, 1.15, 0.92)),
                        ));
                        for vy in [-0.04_f32, 0.22] {
                            parent.spawn((
                                Mesh3d(assets.enemy_visor_mesh.clone()),
                                MeshMaterial3d(assets.mat_enemy_visor.clone()),
                                Transform::from_xyz(0.0, vy, -0.34)
                                    .with_scale(Vec3::new(1.12, 0.65, 0.65)),
                            ));
                        }
                        for side in [-1.0_f32, 1.0] {
                            parent.spawn((
                                Mesh3d(assets.enemy_padlock_mesh.clone()),
                                MeshMaterial3d(assets.mat_enemy_lock.clone()),
                                Transform::from_xyz(side * 0.48, 0.28, 0.0)
                                    .with_scale(Vec3::new(0.42, 0.55, 0.68)),
                            ));
                            parent.spawn((
                                Mesh3d(assets.unit_flipper_mesh.clone()),
                                MeshMaterial3d(assets.mat_monolith.clone()),
                                Transform::from_xyz(side * 0.22, -0.34, 0.0)
                                    .with_scale(Vec3::splat(1.1)),
                            ));
                        }
                    }
                    _ => {
                        // Angular Crimson Telemetry Spy-Drone with swept thruster wings, glowing cyclops visor & radar mast!
                        parent.spawn((
                            Mesh3d(assets.enemy_padlock_mesh.clone()),
                            MeshMaterial3d(assets.mat_monolith.clone()),
                            Transform::from_xyz(0.0, 0.06, 0.0)
                                .with_scale(Vec3::new(0.86, 0.68, 1.12)),
                        ));
                        parent.spawn((
                            Mesh3d(assets.enemy_visor_mesh.clone()),
                            MeshMaterial3d(assets.mat_enemy_visor.clone()),
                            Transform::from_xyz(0.0, 0.10, -0.24)
                                .with_scale(Vec3::new(0.95, 0.85, 0.75)),
                        ));
                        for side in [-1.0_f32, 1.0] {
                            parent.spawn((
                                Mesh3d(assets.enemy_visor_mesh.clone()),
                                MeshMaterial3d(assets.mat_enemy_drone.clone()),
                                Transform::from_xyz(side * 0.36, 0.06, 0.06)
                                    .with_rotation(Quat::from_rotation_z(-side * 0.28))
                                    .with_scale(Vec3::new(0.55, 0.65, 1.35)),
                            ));
                        }
                        parent.spawn((
                            Mesh3d(assets.hat_cone_mesh.clone()),
                            MeshMaterial3d(assets.mat_enemy_drone.clone()),
                            Transform::from_xyz(0.0, 0.34, 0.08)
                                .with_scale(Vec3::new(0.35, 0.55, 0.35)),
                        ));
                    }
                }
            }
        });
    }

    for (entity, gate, pos) in &new_gates {
        let width = gate.half_width * 2.0;
        let pane_mat = match gate.kind {
            GateKind::Multiply(_) | GateKind::Add(_) => assets.mat_gate_positive.clone(),
            GateKind::Subtract(_) | GateKind::Divide(_) => assets.mat_gate_negative.clone(),
            GateKind::Livepatch => assets.mat_gate_livepatch.clone(),
            GateKind::TrojanXz { cleansed, .. } => {
                if cleansed {
                    assets.mat_gate_positive.clone()
                } else if reveal_trojans {
                    assets.mat_gate_negative.clone()
                } else {
                    assets.mat_gate_trojan.clone()
                }
            }
        };

        let (label, accent, bg) = gate_banner_spec(gate, reveal_trojans);
        let (sign_key, sign_mat) = get_or_create_gate_sign_material(
            &mut assets,
            &mut images,
            &mut materials,
            &label,
            accent,
            bg,
        );

        let pane_mesh = meshes.add(Cuboid::new(width, 2.0, 0.10));
        let post_mesh = meshes.add(Cylinder::new(0.15, 2.35).mesh().resolution(20));
        let cap_mesh = meshes.add(Sphere::new(0.22).mesh().uv(16, 12));
        let sign_w = (width * 0.94).clamp(2.4, 4.6);
        let sign_mesh = meshes.add(Rectangle::new(sign_w, sign_w * 0.32));

        commands
            .entity(entity)
            .insert((
                GateVisualAttached,
                Transform::from_xyz(pos.current.x, 1.05, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    NotShadowCaster,
                    GatePaneVisual,
                    Mesh3d(pane_mesh),
                    MeshMaterial3d(pane_mat.clone()),
                ));
                // Crisp high-contrast overhead signboard tilted toward the player camera!
                parent.spawn((
                    NotShadowCaster,
                    GateSignVisual {
                        cached_key: sign_key,
                    },
                    Mesh3d(sign_mesh),
                    MeshMaterial3d(sign_mat),
                    Transform::from_xyz(0.0, 1.38, 0.12)
                        .with_rotation(Quat::from_rotation_x(-0.34)),
                ));
                for side in [-1.0_f32, 1.0] {
                    parent.spawn((
                        Mesh3d(post_mesh.clone()),
                        MeshMaterial3d(assets.mat_gate_frame.clone()),
                        Transform::from_xyz(side * gate.half_width, 0.0, 0.0),
                    ));
                    parent.spawn((
                        Mesh3d(cap_mesh.clone()),
                        MeshMaterial3d(pane_mat.clone()),
                        Transform::from_xyz(side * gate.half_width, 1.24, 0.0),
                    ));
                }
            });
    }

    for (entity, obs, pos) in &new_obstacles {
        let mesh = meshes.add(Cuboid::new(
            obs.half_extents.x * 2.0,
            1.35,
            obs.half_extents.y * 2.0,
        ));
        commands.entity(entity).insert((
            ObstacleVisualAttached,
            Mesh3d(mesh),
            MeshMaterial3d(assets.mat_obstacle.clone()),
            Transform::from_xyz(pos.current.x, 0.70, pos.current.y),
        ));
    }

    for (entity, _, pos) in &new_crates {
        commands
            .entity(entity)
            .insert((
                CrateVisualAttached,
                Transform::from_xyz(pos.current.x, 0.85, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh3d(assets.crate_box_mesh.clone()),
                    MeshMaterial3d(assets.mat_crate.clone()),
                ));
                parent.spawn((
                    RotatingOrnament { speed: -2.2 },
                    Mesh3d(assets.crate_ring_mesh.clone()),
                    MeshMaterial3d(assets.mat_hardened_halo.clone()),
                    Transform::from_rotation(Quat::from_rotation_x(0.55)),
                ));
            });
    }

    for (entity, gear, pos) in &new_gears {
        let hub = meshes.add(
            Cylinder::new(gear.radius * 0.44, 0.85)
                .mesh()
                .resolution(24),
        );
        let ring = meshes.add(
            Torus::new(gear.radius * 0.56, gear.radius * 0.72)
                .mesh()
                .minor_resolution(12)
                .major_resolution(28),
        );
        let blade = meshes.add(Cuboid::new(gear.radius * 2.05, 0.48, 0.28));
        commands
            .entity(entity)
            .insert((
                GearVisualAttached,
                Transform::from_xyz(pos.current.x, 0.50, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((Mesh3d(hub), MeshMaterial3d(assets.mat_cron_gear.clone())));
                parent.spawn((Mesh3d(ring), MeshMaterial3d(assets.mat_rail.clone())));
                parent.spawn((
                    Mesh3d(blade.clone()),
                    MeshMaterial3d(assets.mat_cron_gear.clone()),
                ));
                parent.spawn((
                    Mesh3d(blade),
                    MeshMaterial3d(assets.mat_cron_gear.clone()),
                    Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
                ));
            });
    }

    for (entity, pad, pos) in &new_pads {
        let strip = meshes.add(Cuboid::new(
            pad.half_extents.x * 2.0,
            0.05,
            pad.half_extents.y * 2.0,
        ));
        commands.entity(entity).insert((
            SpeedPadVisualAttached,
            Mesh3d(strip),
            MeshMaterial3d(assets.mat_speed_pad.clone()),
            Transform::from_xyz(pos.current.x, 0.04, pos.current.y),
        ));
    }

    for (entity, relay, pos) in &new_relays {
        let tower = meshes.add(
            Cylinder::new(relay.radius * 0.76, 2.2)
                .mesh()
                .resolution(28),
        );
        let orb = meshes.add(Sphere::new(relay.radius * 0.52).mesh().uv(24, 16));
        let core_mat = if relay.owner == Team::Friendly {
            assets.mat_relay_friendly.clone()
        } else {
            assets.mat_relay_enemy.clone()
        };
        commands
            .entity(entity)
            .insert((
                RelayVisualAttached,
                Transform::from_xyz(pos.current.x, 0.0, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh3d(tower),
                    MeshMaterial3d(assets.mat_monolith.clone()),
                    Transform::from_xyz(0.0, 1.1, 0.0),
                ));
                parent.spawn((
                    RelayCoreVisual,
                    Mesh3d(orb),
                    MeshMaterial3d(core_mat),
                    Transform::from_xyz(0.0, 2.6, 0.0),
                ));
            });
    }

    for (entity, base, pos) in &new_bases {
        let plinth_mesh = meshes.add(Cylinder::new(base.radius * 1.24, 1.1).mesh().resolution(32));
        let tower_mesh = meshes.add(Cylinder::new(base.radius * 0.94, 4.4).mesh().resolution(32));
        let fin_mesh = meshes.add(Cuboid::new(0.42, 3.8, base.radius * 2.45));
        let core_mesh = meshes.add(Sphere::new(base.radius * 0.58).mesh().uv(28, 20));
        let ring_mesh = meshes.add(
            Torus::new(base.radius * 0.92, base.radius * 1.04)
                .mesh()
                .minor_resolution(14)
                .major_resolution(36),
        );
        let hp_bg_mesh = meshes.add(Cuboid::new(4.8, 0.34, 0.10));
        let hp_fill_mesh = meshes.add(Cuboid::new(4.64, 0.24, 0.14));

        commands
            .entity(entity)
            .insert((
                BaseVisualAttached,
                Transform::from_xyz(pos.current.x, 0.0, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh3d(plinth_mesh),
                    MeshMaterial3d(assets.mat_pillar_body.clone()),
                    Transform::from_xyz(0.0, 0.55, 0.0),
                ));
                parent.spawn((
                    Mesh3d(tower_mesh),
                    MeshMaterial3d(assets.mat_monolith.clone()),
                    Transform::from_xyz(0.0, 2.3, 0.0),
                ));
                parent.spawn((
                    Mesh3d(fin_mesh.clone()),
                    MeshMaterial3d(assets.mat_monolith.clone()),
                    Transform::from_xyz(0.0, 2.1, 0.0),
                ));
                parent.spawn((
                    Mesh3d(fin_mesh),
                    MeshMaterial3d(assets.mat_monolith.clone()),
                    Transform::from_xyz(0.0, 2.1, 0.0)
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
                ));
                parent.spawn((
                    Mesh3d(core_mesh),
                    MeshMaterial3d(assets.mat_monolith_core.clone()),
                    Transform::from_xyz(0.0, 4.85, 0.0),
                ));
                parent.spawn((
                    RotatingOrnament { speed: 1.4 },
                    Mesh3d(ring_mesh),
                    MeshMaterial3d(assets.mat_monolith_core.clone()),
                    Transform::from_xyz(0.0, 4.85, 0.0).with_rotation(Quat::from_rotation_x(0.45)),
                ));
                // Floating 3D world-space Monolith Health Bar!
                parent.spawn((
                    Mesh3d(hp_bg_mesh),
                    MeshMaterial3d(assets.mat_hp_bg.clone()),
                    Transform::from_xyz(0.0, 6.75, 0.5),
                ));
                parent.spawn((
                    MonolithHpFillVisual,
                    Mesh3d(hp_fill_mesh),
                    MeshMaterial3d(assets.mat_hp_fill.clone()),
                    Transform::from_xyz(0.0, 6.75, 0.54),
                ));
            });
    }

    // Unified Cute Tux Squad members marching together at the bottom firing plasma bolts!
    for (entity, defender, pos) in &new_defenders {
        let phase = (defender.slot_index as f32) * 1.15;
        let start_y = if defender.deploy_timer > 0.0 {
            3.6
        } else {
            0.48
        };
        commands
            .entity(entity)
            .insert((
                DefenderVisualAttached,
                Transform::from_xyz(pos.current.x, start_y, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                // Cute Tux turned 3/4 so players clearly see the adorable eyes, orange beak, white belly & feet!
                parent
                    .spawn((
                        Transform::from_rotation(Quat::from_rotation_y(
                            std::f32::consts::PI * 0.78,
                        )),
                        Visibility::default(),
                    ))
                    .with_children(|tux_p| {
                        spawn_cute_tux_parts(
                            tux_p,
                            &assets,
                            Vec3::ZERO,
                            1.08,
                            false,
                            season.season,
                            phase,
                        );
                    });
                // Golden Livepatch Halo ring (only visible when Livepatch Shield is active!).
                parent.spawn((
                    DefenderShieldVisual,
                    NotShadowCaster,
                    Mesh3d(assets.halo_torus_mesh.clone()),
                    MeshMaterial3d(assets.mat_hardened_halo.clone()),
                    Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::splat(1.15)),
                    Visibility::Hidden,
                ));
            });
    }
}

/// Attaches distinct glowing 3D projectiles for each mid-run weapon (`ping`, `sh`, `grep 3-Way`,
/// `gcc -O3 Railgun`, `systemd Minigun`, and explosive `rm -rf` Plasma Cannon)!
pub fn attach_projectile_visuals(
    mut commands: Commands,
    assets: Res<BattleRenderAssets>,
    new_bolts: Query<(Entity, &Projectile, &SimPosition), Without<ProjectileVisualAttached>>,
) {
    for (entity, bolt, pos) in &new_bolts {
        let outer_mat = match bolt.weapon {
            WeaponKind::PingPistol => assets.mat_bolt_ping.clone(),
            WeaponKind::GrepTriSpread => assets.mat_bolt_grep.clone(),
            WeaponKind::GccRailgun => assets.mat_bolt_gold.clone(),
            WeaponKind::SystemdMinigun => assets.mat_bolt_systemd.clone(),
            WeaponKind::RmRfPlasma => assets.mat_bolt_plasma.clone(),
            WeaponKind::ShPeaShooter => {
                if bolt.hardened {
                    assets.mat_bolt_gold.clone()
                } else if bolt.ferris_bolt {
                    assets.mat_bolt_ferris.clone()
                } else {
                    assets.mat_bolt_cyan.clone()
                }
            }
        };
        let is_plasma_orb = bolt.weapon == WeaponKind::RmRfPlasma;
        commands
            .entity(entity)
            .insert((
                ProjectileVisualAttached,
                Transform::from_xyz(pos.current.x, 0.88, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                if is_plasma_orb {
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.plasma_orb_mesh.clone()),
                        MeshMaterial3d(outer_mat),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.unit_beak_mesh.clone()),
                        MeshMaterial3d(assets.mat_bolt_core.clone()),
                        Transform::from_scale(Vec3::splat(1.3)),
                    ));
                } else {
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.bolt_mesh.clone()),
                        MeshMaterial3d(outer_mat),
                        Transform::from_rotation(Quat::from_rotation_x(
                            std::f32::consts::FRAC_PI_2,
                        )),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.bolt_core_mesh.clone()),
                        MeshMaterial3d(assets.mat_bolt_core.clone()),
                        Transform::from_rotation(Quat::from_rotation_x(
                            std::f32::consts::FRAC_PI_2,
                        )),
                    ));
                }
            });
    }
}

/// Attaches distinct 3D Weapon Crates & Cursed Power-Down Crates with crisp floating 3D signboards
/// so players can instantly read whether a drop is a strong weapon, weak pistol, or dangerous curse!
#[allow(clippy::too_many_arguments)]
pub fn attach_pickup_visuals(
    mut commands: Commands,
    mut assets: ResMut<BattleRenderAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    new_weapons: Query<(Entity, &WeaponCrate, &SimPosition), Without<WeaponCrateVisualAttached>>,
    new_cursed: Query<(Entity, &CursedCrate, &SimPosition), Without<CursedCrateVisualAttached>>,
) {
    let sign_mesh = if !new_weapons.is_empty() || !new_cursed.is_empty() {
        Some(meshes.add(Rectangle::new(2.75, 0.88)))
    } else {
        None
    };

    for (entity, wc, pos) in &new_weapons {
        let (accent, bg) = match wc.kind {
            WeaponKind::PingPistol => ([150, 200, 255, 255], [18, 28, 48, 245]),
            WeaponKind::GrepTriSpread => ([72, 255, 152, 255], [12, 46, 30, 245]),
            WeaponKind::GccRailgun => ([255, 224, 82, 255], [52, 38, 10, 245]),
            WeaponKind::SystemdMinigun => ([208, 130, 255, 255], [40, 14, 58, 245]),
            WeaponKind::RmRfPlasma => ([255, 96, 168, 255], [58, 10, 32, 245]),
            WeaponKind::ShPeaShooter => ([72, 224, 255, 255], [10, 34, 56, 245]),
        };
        let (_, sign_mat) = get_or_create_gate_sign_material(
            &mut assets,
            &mut images,
            &mut materials,
            wc.kind.sign_label(),
            accent,
            bg,
        );
        let ring_mat = match wc.kind {
            WeaponKind::RmRfPlasma => assets.mat_bolt_plasma.clone(),
            WeaponKind::SystemdMinigun => assets.mat_bolt_systemd.clone(),
            WeaponKind::GccRailgun => assets.mat_hardened_halo.clone(),
            WeaponKind::GrepTriSpread => assets.mat_bolt_grep.clone(),
            _ => assets.mat_rail.clone(),
        };
        commands
            .entity(entity)
            .insert((
                WeaponCrateVisualAttached,
                Transform::from_xyz(pos.current.x, 0.90, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    RotatingOrnament { speed: 1.9 },
                    Mesh3d(assets.crate_box_mesh.clone()),
                    MeshMaterial3d(assets.mat_weapon_crate.clone()),
                ));
                parent.spawn((
                    RotatingOrnament { speed: -2.8 },
                    Mesh3d(assets.crate_ring_mesh.clone()),
                    MeshMaterial3d(ring_mat),
                    Transform::from_rotation(Quat::from_rotation_x(0.55)),
                ));
                if let Some(ref sm) = sign_mesh {
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(sm.clone()),
                        MeshMaterial3d(sign_mat),
                        Transform::from_xyz(0.0, 1.48, 0.12)
                            .with_rotation(Quat::from_rotation_x(-0.36)),
                    ));
                }
            });
    }

    for (entity, cc, pos) in &new_cursed {
        let (_, sign_mat) = get_or_create_gate_sign_material(
            &mut assets,
            &mut images,
            &mut materials,
            cc.kind.sign_label(),
            [255, 76, 112, 255],
            [64, 8, 22, 248],
        );
        commands
            .entity(entity)
            .insert((
                CursedCrateVisualAttached,
                Transform::from_xyz(pos.current.x, 0.90, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    RotatingOrnament { speed: -2.6 },
                    Mesh3d(assets.crate_box_mesh.clone()),
                    MeshMaterial3d(assets.mat_cursed_crate.clone()),
                ));
                parent.spawn((
                    RotatingOrnament { speed: 3.4 },
                    Mesh3d(assets.crate_ring_mesh.clone()),
                    MeshMaterial3d(assets.mat_enemy_root2shell.clone()),
                    Transform::from_rotation(Quat::from_rotation_z(0.65)),
                ));
                if let Some(ref sm) = sign_mesh {
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(sm.clone()),
                        MeshMaterial3d(sign_mat),
                        Transform::from_xyz(0.0, 1.48, 0.12)
                            .with_rotation(Quat::from_rotation_x(-0.36)),
                    ));
                }
            });
    }
}

/// Continuously updates floating 3D world-space health bars above heavy `KernelOgre`s and `Boss`es.
pub fn sync_unit_hp_bars(
    units_q: Query<(&SwarmUnit, &Children)>,
    mut hp_q: Query<(&UnitHpFillVisual, &mut Transform)>,
) {
    for (unit, children) in &units_q {
        if !matches!(unit.kind, UnitKind::KernelOgre | UnitKind::Boss(_)) {
            continue;
        }
        let frac = (unit.hp / unit.max_hp.max(1.0)).clamp(0.0, 1.0);
        let base_scale_x = if matches!(unit.kind, UnitKind::Boss(_)) {
            1.45
        } else {
            1.0
        };
        for child in children.iter() {
            if let Ok((bar, mut tf)) = hp_q.get_mut(child) {
                tf.scale.x = (base_scale_x * frac).max(0.001);
                tf.translation.x = bar.half_width * (1.0 - frac);
            }
        }
    }
}

/// Continuously scrolls the vertical cyber-highway deck UVs and flanking data-center towers/pylons
/// whenever playing (and gently cruises on the live 3D Title screen)!
pub fn animate_scrolling_world(
    time: Res<Time>,
    state: Res<State<MatchState>>,
    mut assets: ResMut<BattleRenderAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut decor_q: Query<(&ScrollingDecor, &mut Transform)>,
) {
    let speed_mult = match *state.get() {
        MatchState::Playing => 1.0,
        MatchState::Title => 0.32,
        _ => return,
    };
    let dt = time.delta_secs() * speed_mult;

    // Scroll highway floor texture smoothly toward the player (+Z / -V in texture space).
    assets.deck_scroll_v = (assets.deck_scroll_v + dt * 0.56).rem_euclid(1.0);
    if let Some(mut mat) = materials.get_mut(&assets.mat_deck) {
        mat.uv_transform = Affine2::from_translation(Vec2::new(0.0, -assets.deck_scroll_v))
            * Affine2::from_scale(Vec2::new(1.0, 2.6));
    }

    // Scroll roadside server racks & light pylons smoothly down the lane and wrap cleanly.
    for (decor, mut tf) in &mut decor_q {
        tf.translation.z += decor.speed * dt;
        if tf.translation.z > decor.z_max {
            let span = decor.z_max - decor.z_min;
            tf.translation.z -= span;
        }
    }
}

/// Syncs gate curtains + overhead 3D text signs (updating live when shot/upgraded or repainted),
/// Capture Relay cores, Squad Livepatch Halos, rotating ornaments, and Monolith HP bar.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_dynamic_materials(
    time: Res<Time>,
    mut assets: ResMut<BattleRenderAssets>,
    loadout: Res<HeroLoadout>,
    garrison: Res<DefenseGarrison>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    gates_q: Query<(&Gate, &Children)>,
    relays_q: Query<(&CaptureRelay, &Children)>,
    base_q: Query<&EnemyBase>,
    mut pane_q: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (
            With<GatePaneVisual>,
            Without<RelayCoreVisual>,
            Without<GateSignVisual>,
        ),
    >,
    mut sign_q: Query<
        (&mut GateSignVisual, &mut MeshMaterial3d<StandardMaterial>),
        (Without<GatePaneVisual>, Without<RelayCoreVisual>),
    >,
    mut relay_core_q: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (
            With<RelayCoreVisual>,
            Without<GatePaneVisual>,
            Without<GateSignVisual>,
        ),
    >,
    mut halo_vis_q: Query<&mut Visibility, With<DefenderShieldVisual>>,
    mut hp_fill_q: Query<&mut Transform, (With<MonolithHpFillVisual>, Without<RotatingOrnament>)>,
    mut rot_q: Query<(&RotatingOrnament, &mut Transform), Without<MonolithHpFillVisual>>,
) {
    let dt = time.delta_secs();
    for (rot, mut tf) in &mut rot_q {
        tf.rotate_y(rot.speed * dt);
    }

    if let Ok(base) = base_q.single()
        && let Ok(mut tf) = hp_fill_q.single_mut()
    {
        let frac = (base.hp / base.max_hp.max(1.0)).clamp(0.0, 1.0);
        tf.scale.x = frac.max(0.001);
        tf.translation.x = -2.32 * (1.0 - frac);
    }

    let reveal_trojans = loadout.modifiers().reveal_trojans;
    for (gate, children) in &gates_q {
        let desired = if gate.repainted_timer > 0.0 {
            assets.mat_gate_positive.clone()
        } else {
            match gate.kind {
                GateKind::Multiply(_) | GateKind::Add(_) => assets.mat_gate_positive.clone(),
                GateKind::Subtract(_) | GateKind::Divide(_) => assets.mat_gate_negative.clone(),
                GateKind::Livepatch => assets.mat_gate_livepatch.clone(),
                GateKind::TrojanXz { cleansed, .. } => {
                    if cleansed {
                        assets.mat_gate_positive.clone()
                    } else if reveal_trojans {
                        assets.mat_gate_negative.clone()
                    } else {
                        assets.mat_gate_trojan.clone()
                    }
                }
            }
        };

        let (label, accent, bg) = gate_banner_spec(gate, reveal_trojans);
        let expected_key = format!(
            "{label}|{:02x}{:02x}{:02x}",
            accent[0], accent[1], accent[2]
        );

        for child in children.iter() {
            if let Ok(mut mat) = pane_q.get_mut(child)
                && mat.0 != desired
            {
                mat.0 = desired.clone();
            }
            if let Ok((mut sign, mut mat)) = sign_q.get_mut(child)
                && sign.cached_key != expected_key
            {
                let (new_key, new_mat) = get_or_create_gate_sign_material(
                    &mut assets,
                    &mut images,
                    &mut materials,
                    &label,
                    accent,
                    bg,
                );
                sign.cached_key = new_key;
                mat.0 = new_mat;
            }
        }
    }

    for (relay, children) in &relays_q {
        let desired = if relay.owner == Team::Friendly {
            assets.mat_relay_friendly.clone()
        } else {
            assets.mat_relay_enemy.clone()
        };
        for child in children.iter() {
            if let Ok(mut mat) = relay_core_q.get_mut(child)
                && mat.0 != desired
            {
                mat.0 = desired.clone();
            }
        }
    }

    let show_halos = if garrison.hardened_timer > 0.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut vis in &mut halo_vis_q {
        if *vis != show_halos {
            *vis = show_halos;
        }
    }
}

/// Dynamically updates the textured PBR arena deck tint, glowing rails, crate colors, camera sky,
/// atmospheric distance fog, and launcher Cute Tux hat whenever Season or Distro Biome changes.
#[allow(clippy::too_many_arguments)]
pub fn sync_arena_theme(
    mut commands: Commands,
    season: Res<ActiveSeason>,
    endless: Res<EndlessRunState>,
    assets: Res<BattleRenderAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cam_q: Query<(&mut Camera, &mut DistanceFog), With<MainBattleCamera>>,
    hat_anchor_q: Query<(Entity, Option<&Children>), With<LauncherHatAnchor>>,
) {
    if !season.is_changed() && !endless.is_changed() {
        return;
    }

    let (deck_rgb, rail_rgb, rail_emissive, sky_rgb) = match season.season {
        SeasonId::Christmas => (
            Color::srgb(0.84, 0.90, 0.98),
            Color::srgb(0.95, 0.16, 0.22),
            LinearRgba::rgb(2.4, 0.25, 0.35),
            Color::srgb(0.05, 0.10, 0.20),
        ),
        SeasonId::NewYear => (
            Color::srgb(0.24, 0.26, 0.42),
            Color::srgb(1.0, 0.84, 0.24),
            LinearRgba::rgb(3.0, 2.2, 0.32),
            Color::srgb(0.04, 0.05, 0.14),
        ),
        SeasonId::Easter => (
            Color::srgb(0.46, 0.68, 0.52),
            Color::srgb(1.0, 0.72, 0.86),
            LinearRgba::rgb(2.0, 0.95, 1.45),
            Color::srgb(0.10, 0.18, 0.26),
        ),
        SeasonId::Halloween => (
            Color::srgb(0.32, 0.22, 0.42),
            Color::srgb(1.0, 0.44, 0.10),
            LinearRgba::rgb(2.8, 0.95, 0.12),
            Color::srgb(0.07, 0.03, 0.12),
        ),
        SeasonId::KernelDay => (
            Color::srgb(0.30, 0.38, 0.52),
            Color::srgb(1.0, 0.82, 0.18),
            LinearRgba::rgb(2.6, 1.95, 0.28),
            Color::srgb(0.05, 0.09, 0.18),
        ),
        SeasonId::None => match endless.biome {
            ArenaBiome::KernelForge => (
                Color::srgb(0.30, 0.36, 0.48),
                Color::srgb(0.18, 0.84, 1.0),
                LinearRgba::rgb(0.45, 2.0, 3.0),
                Color::srgb(0.05, 0.08, 0.16),
            ),
            ArenaBiome::ArcticGlacier => (
                Color::srgb(0.46, 0.62, 0.76),
                Color::srgb(0.48, 0.96, 1.0),
                LinearRgba::rgb(0.75, 2.4, 3.2),
                Color::srgb(0.06, 0.13, 0.22),
            ),
            ArenaBiome::NeonWayland => (
                Color::srgb(0.30, 0.22, 0.46),
                Color::srgb(0.94, 0.26, 0.98),
                LinearRgba::rgb(2.6, 0.40, 2.8),
                Color::srgb(0.06, 0.04, 0.15),
            ),
            ArenaBiome::ContainerDock => (
                Color::srgb(0.34, 0.38, 0.42),
                Color::srgb(1.0, 0.64, 0.16),
                LinearRgba::rgb(2.4, 1.25, 0.20),
                Color::srgb(0.06, 0.08, 0.11),
            ),
            ArenaBiome::MainframeCitadel => (
                Color::srgb(0.34, 0.24, 0.32),
                Color::srgb(1.0, 0.24, 0.36),
                LinearRgba::rgb(2.8, 0.35, 0.48),
                Color::srgb(0.08, 0.04, 0.08),
            ),
        },
    };

    if let Some(mut mat) = materials.get_mut(&assets.mat_deck) {
        mat.base_color = deck_rgb;
    }
    if let Some(mut mat) = materials.get_mut(&assets.mat_rail) {
        mat.base_color = rail_rgb;
        mat.emissive = rail_emissive;
    }
    if let Some(mut mat) = materials.get_mut(&assets.mat_crate) {
        let (crate_rgb, crate_emissive) = match season.season {
            SeasonId::Christmas => (
                Color::srgb(0.95, 0.16, 0.22),
                LinearRgba::rgb(2.0, 0.25, 0.30),
            ),
            SeasonId::Easter => (
                Color::srgb(1.0, 0.84, 0.25),
                LinearRgba::rgb(2.2, 1.6, 0.28),
            ),
            SeasonId::Halloween => (
                Color::srgb(1.0, 0.46, 0.10),
                LinearRgba::rgb(2.2, 0.80, 0.10),
            ),
            SeasonId::NewYear | SeasonId::KernelDay => (
                Color::srgb(1.0, 0.85, 0.28),
                LinearRgba::rgb(2.2, 1.6, 0.28),
            ),
            SeasonId::None => (
                Color::srgb(0.24, 0.94, 0.72),
                LinearRgba::rgb(0.25, 1.35, 0.95),
            ),
        };
        mat.base_color = crate_rgb;
        mat.emissive = crate_emissive;
    }
    if let Ok((mut cam, mut fog)) = cam_q.single_mut() {
        cam.clear_color = ClearColorConfig::Custom(sky_rgb);
        fog.color = sky_rgb;
    }

    if season.is_changed()
        && let Ok((anchor, children)) = hat_anchor_q.single()
    {
        if let Some(children) = children {
            for child in children.iter() {
                commands.entity(child).despawn();
            }
        }
        commands.entity(anchor).with_children(|parent| {
            spawn_seasonal_tux_hat(parent, &assets, Vec3::ZERO, 1.48, season.season);
        });
    }
}
