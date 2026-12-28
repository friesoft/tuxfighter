use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::math::Affine2;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use tuxfighter_sim::components::SimConfig;
use tuxfighter_sim::seasons::ActiveSeason;

use super::animations::GltfScenePending;
use super::gltf_assets::GltfModelLibrary;
use crate::interpolation::LauncherVisual;
use crate::textures::{
    make_arena_deck_mr_map, make_arena_deck_normal_map, make_arena_deck_texture,
    make_biome_terrain_normal_map, make_biome_terrain_texture, make_cobble_town_deck_texture,
    make_contact_shadow_texture, make_crate_texture, make_cryo_deck_texture,
    make_forest_trail_deck_texture, make_gate_curtain_texture, make_hazard_stripe_texture,
    make_natural_terrain_normal_map, make_natural_terrain_texture, make_optical_deck_texture,
    make_snow_street_deck_texture, make_speed_pad_texture, make_warehouse_deck_texture,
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
    pub shadow_disc_mesh: Handle<Mesh>,
    pub bolt_mesh: Handle<Mesh>,
    pub bolt_core_mesh: Handle<Mesh>,
    pub plasma_orb_mesh: Handle<Mesh>,
    pub chevron_blade_mesh: Handle<Mesh>,
    pub minigun_dart_mesh: Handle<Mesh>,
    pub enemy_sphere_mesh: Handle<Mesh>,
    pub enemy_visor_mesh: Handle<Mesh>,
    pub enemy_padlock_mesh: Handle<Mesh>,
    pub enemy_shackle_mesh: Handle<Mesh>,
    pub enemy_cube_mesh: Handle<Mesh>,
    pub crate_box_mesh: Handle<Mesh>,
    pub crate_ring_mesh: Handle<Mesh>,
    pub hazard_disc_mesh: Handle<Mesh>,
    pub unit_hp_bg_mesh: Handle<Mesh>,
    pub unit_hp_fill_mesh: Handle<Mesh>,
    pub unit_cube_mesh: Handle<Mesh>,
    pub unit_quad_mesh: Handle<Mesh>,
    pub mat_deck: Handle<StandardMaterial>,
    pub mat_lower_terrain: Handle<StandardMaterial>,
    pub mat_sky_orb: Handle<StandardMaterial>,
    pub mat_ambient_mote: Handle<StandardMaterial>,
    pub mat_rail: Handle<StandardMaterial>,
    pub mat_pillar_body: Handle<StandardMaterial>,
    pub mat_contact_shadow: Handle<StandardMaterial>,
    pub mat_tux_dark: Handle<StandardMaterial>,
    pub mat_tux_belly: Handle<StandardMaterial>,
    pub mat_tux_beak: Handle<StandardMaterial>,
    pub mat_tux_pupil: Handle<StandardMaterial>,
    pub mat_tux_cheek: Handle<StandardMaterial>,
    pub mat_tux_scarf: Handle<StandardMaterial>,
    pub mat_santa_red: Handle<StandardMaterial>,
    pub mat_bunny_pink: Handle<StandardMaterial>,
    pub mat_witch_purple: Handle<StandardMaterial>,
    pub mat_ferris: Handle<StandardMaterial>,
    pub mat_hardened_halo: Handle<StandardMaterial>,
    pub mat_shield_dome: Handle<StandardMaterial>,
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
    pub deck_tex_default: Handle<Image>,
    pub deck_tex_cryo: Handle<Image>,
    pub deck_tex_optical: Handle<Image>,
    pub deck_tex_snow_street: Handle<Image>,
    pub deck_tex_forest: Handle<Image>,
    pub deck_tex_warehouse: Handle<Image>,
    pub deck_tex_cobble: Handle<Image>,
    pub deck_normal_cyber: Handle<Image>,
    pub deck_mr_cyber: Handle<Image>,
    pub terrain_tex_cyber: Handle<Image>,
    pub terrain_tex_natural: Handle<Image>,
    pub terrain_normal_cyber: Handle<Image>,
    pub terrain_normal_natural: Handle<Image>,
    pub terrain_uv_scale: f32,
    pub deck_scroll_v: f32,
    pub terrain_scroll_v: f32,
    pub speed_scroll_v: f32,
    pub gate_sign_cache: HashMap<String, Handle<StandardMaterial>>,
}

#[derive(Component)]
pub struct BattleSceneVisual;

#[derive(Component)]
pub struct LowerTerrainPlane;

#[derive(Component)]
pub struct LaneNeonRail;

/// Translucent active energy shield dome wrapping the player squad while Shield is triggered.
#[derive(Component)]
pub struct SquadShieldDomeVisual;

/// Vertical-scrolling roadside tower / speed arch that wraps continuously along Z.
#[derive(Component)]
pub struct ScrollingDecor {
    pub speed: f32,
    pub z_min: f32,
    pub z_max: f32,
}

/// Lightweight ambient floating biome particle (snow, embers, spores, fireflies, stardust).
#[derive(Component)]
pub struct AmbientMote {
    pub base_x: f32,
    pub base_y: f32,
    pub phase: f32,
    pub speed: f32,
    pub drift_x: f32,
    pub bob_y: f32,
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

/// Animated mechanical leg/arm mounted on 3D enemy mechs so they stomp & march dynamically!
#[derive(Component)]
pub struct EnemyLimb {
    pub side: f32,
    pub base_z: f32,
    pub phase: f32,
}

/// Floating 3D world-space HP bar fill attached above destructible solid `LaneObstacle` walls.
#[derive(Component)]
pub struct ObstacleHpFillVisual {
    pub half_width: f32,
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
pub struct RelayHaloVisual;

#[derive(Component)]
pub struct RelayHpBarRoot;

#[derive(Component)]
pub struct RelayHpFillVisual {
    pub half_width: f32,
}

#[derive(Component)]
pub struct RelaySignVisual {
    pub cached_key: String,
}

#[derive(Component)]
pub struct OverclockedBoltVisual;

#[derive(Component)]
pub struct BoltOuterGlow;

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

#[derive(Component)]
pub struct BossHazardVisualAttached;

#[derive(Component)]
pub struct ForkBombVisualAttached;

#[derive(Component)]
pub struct ForkBombTargetRing {
    pub owner: Entity,
    pub radius: f32,
}

pub fn setup_render_assets_and_arena(
    mut commands: Commands,
    config: Res<SimConfig>,
    season: Res<ActiveSeason>,
    gltf_lib: Res<GltfModelLibrary>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let deck_tex = images.add(make_arena_deck_texture());
    let deck_tex_cryo = images.add(make_cryo_deck_texture());
    let deck_tex_optical = images.add(make_optical_deck_texture());
    let deck_tex_snow_street = images.add(make_snow_street_deck_texture());
    let deck_tex_forest = images.add(make_forest_trail_deck_texture());
    let deck_tex_warehouse = images.add(make_warehouse_deck_texture());
    let deck_tex_cobble = images.add(make_cobble_town_deck_texture());
    let deck_normal_tex = images.add(make_arena_deck_normal_map());
    let deck_mr_tex = images.add(make_arena_deck_mr_map());
    let terrain_tex = images.add(make_biome_terrain_texture());
    let terrain_tex_natural = images.add(make_natural_terrain_texture());
    let terrain_normal_tex = images.add(make_biome_terrain_normal_map());
    let terrain_normal_natural_tex = images.add(make_natural_terrain_normal_map());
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
        Capsule3d::new(0.115, 0.98)
            .mesh()
            .latitudes(8)
            .longitudes(12),
    );
    let bolt_core_mesh = meshes.add(
        Capsule3d::new(0.062, 0.84)
            .mesh()
            .latitudes(6)
            .longitudes(10),
    );
    let plasma_orb_mesh = meshes.add(Sphere::new(0.28).mesh().uv(20, 14));
    let chevron_blade_mesh = meshes.add(build_chevron_blade_mesh());
    let minigun_dart_mesh = meshes.add(build_minigun_dart_mesh());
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
    let hazard_disc_mesh = meshes.add(Cylinder::new(0.5, 0.04).mesh().resolution(28));
    let unit_hp_bg_mesh = meshes.add(Cuboid::new(1.50, 0.14, 0.06));
    let unit_hp_fill_mesh = meshes.add(Cuboid::new(1.42, 0.10, 0.08));

    let deck_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.28, 0.34, 0.46),
        base_color_texture: Some(deck_tex.clone()),
        normal_map_texture: Some(deck_normal_tex.clone()),
        metallic_roughness_texture: Some(deck_mr_tex.clone()),
        uv_transform: Affine2::from_scale(Vec2::new(1.0, 5.76)),
        metallic: 1.0,
        perceptual_roughness: 1.0,
        ..default()
    });
    let lower_terrain_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.16, 0.28),
        base_color_texture: Some(terrain_tex.clone()),
        normal_map_texture: Some(terrain_normal_tex.clone()),
        emissive: LinearRgba::rgb(0.02, 0.07, 0.12),
        uv_transform: Affine2::from_scale(Vec2::new(6.0, 6.0)),
        metallic: 0.22,
        perceptual_roughness: 0.78,
        reflectance: 0.24,
        ..default()
    });
    let sky_orb_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.65, 0.90, 1.0),
        emissive: LinearRgba::rgb(0.75, 1.4, 2.1),
        unlit: true,
        ..default()
    });
    let ambient_mote_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.72, 0.90, 0.98),
        emissive: LinearRgba::rgb(0.9, 1.5, 2.0),
        unlit: true,
        ..default()
    });
    let rail_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.84, 1.0),
        emissive: LinearRgba::rgb(0.28, 1.15, 1.7),
        metallic: 0.42,
        perceptual_roughness: 0.58,
        reflectance: 0.24,
        ..default()
    });
    let pillar_body_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.17, 0.25),
        metallic: 0.45,
        perceptual_roughness: 0.64,
        reflectance: 0.24,
        ..default()
    });

    let contact_shadow_tex = images.add(make_contact_shadow_texture());
    let shadow_disc_mesh = meshes.add(Plane3d::default().mesh().size(1.15, 1.15));
    let unit_cube_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let unit_quad_mesh = meshes.add(Rectangle::new(1.0, 1.0));
    let mat_contact_shadow = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(contact_shadow_tex),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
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
        shadow_disc_mesh,
        bolt_mesh,
        bolt_core_mesh,
        plasma_orb_mesh,
        chevron_blade_mesh,
        minigun_dart_mesh,
        enemy_sphere_mesh,
        enemy_visor_mesh,
        enemy_padlock_mesh,
        enemy_shackle_mesh,
        enemy_cube_mesh,
        crate_box_mesh,
        crate_ring_mesh,
        hazard_disc_mesh,
        unit_hp_bg_mesh,
        unit_hp_fill_mesh,
        unit_cube_mesh,
        unit_quad_mesh,
        mat_deck: deck_mat.clone(),
        mat_lower_terrain: lower_terrain_mat.clone(),
        mat_sky_orb: sky_orb_mat.clone(),
        mat_ambient_mote: ambient_mote_mat.clone(),
        mat_rail: rail_mat.clone(),
        mat_pillar_body: pillar_body_mat.clone(),
        mat_contact_shadow,
        mat_tux_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.08, 0.10, 0.15),
            perceptual_roughness: 0.64,
            metallic: 0.05,
            reflectance: 0.24,
            ..default()
        }),
        mat_tux_belly: materials.add(StandardMaterial {
            base_color: Color::srgb(0.90, 0.92, 0.95),
            emissive: LinearRgba::BLACK,
            perceptual_roughness: 0.72,
            reflectance: 0.24,
            ..default()
        }),
        mat_tux_beak: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.66, 0.06),
            emissive: LinearRgba::rgb(0.08, 0.04, 0.0),
            perceptual_roughness: 0.60,
            reflectance: 0.24,
            ..default()
        }),
        mat_tux_pupil: materials.add(StandardMaterial {
            base_color: Color::srgb(0.02, 0.03, 0.05),
            perceptual_roughness: 0.42,
            metallic: 0.08,
            reflectance: 0.24,
            ..default()
        }),
        mat_tux_cheek: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.56, 0.68),
            emissive: LinearRgba::rgb(0.08, 0.02, 0.04),
            perceptual_roughness: 0.72,
            reflectance: 0.24,
            ..default()
        }),
        mat_tux_scarf: materials.add(StandardMaterial {
            base_color: Color::srgb(0.24, 0.92, 1.0),
            emissive: LinearRgba::rgb(0.22, 0.90, 1.30),
            perceptual_roughness: 0.66,
            reflectance: 0.24,
            ..default()
        }),
        mat_santa_red: materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.12, 0.18),
            emissive: LinearRgba::rgb(0.14, 0.02, 0.02),
            perceptual_roughness: 0.72,
            reflectance: 0.24,
            ..default()
        }),
        mat_bunny_pink: materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.64, 0.80),
            emissive: LinearRgba::rgb(0.16, 0.06, 0.12),
            perceptual_roughness: 0.72,
            reflectance: 0.24,
            ..default()
        }),
        mat_witch_purple: materials.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.14, 0.68),
            emissive: LinearRgba::rgb(0.28, 0.08, 0.52),
            perceptual_roughness: 0.68,
            reflectance: 0.24,
            ..default()
        }),
        mat_ferris: materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.34, 0.12),
            emissive: LinearRgba::rgb(0.10, 0.02, 0.0),
            perceptual_roughness: 0.62,
            metallic: 0.08,
            reflectance: 0.24,
            ..default()
        }),
        mat_hardened_halo: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.84, 0.22),
            emissive: LinearRgba::rgb(1.4, 1.0, 0.2),
            perceptual_roughness: 0.52,
            metallic: 0.45,
            reflectance: 0.24,
            ..default()
        }),
        mat_shield_dome: materials.add(StandardMaterial {
            base_color: Color::srgba(0.22, 0.80, 1.0, 0.20),
            emissive: LinearRgba::rgb(0.20, 0.95, 1.45),
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            perceptual_roughness: 0.35,
            metallic: 0.08,
            reflectance: 0.24,
            ..default()
        }),
        mat_bolt_cyan: materials.add(StandardMaterial {
            base_color: Color::srgb(0.24, 0.94, 1.0),
            emissive: LinearRgba::rgb(0.55, 1.9, 2.35),
            unlit: true,
            ..default()
        }),
        mat_bolt_gold: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.86, 0.22),
            emissive: LinearRgba::rgb(2.2, 1.6, 0.25),
            unlit: true,
            ..default()
        }),
        mat_bolt_ferris: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.40, 0.12),
            emissive: LinearRgba::rgb(2.2, 0.72, 0.14),
            unlit: true,
            ..default()
        }),
        mat_bolt_ping: materials.add(StandardMaterial {
            base_color: Color::srgb(0.46, 0.86, 1.0),
            emissive: LinearRgba::rgb(0.65, 1.4, 2.2),
            unlit: true,
            ..default()
        }),
        mat_bolt_grep: materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.98, 0.46),
            emissive: LinearRgba::rgb(0.28, 2.1, 0.78),
            unlit: true,
            ..default()
        }),
        mat_bolt_systemd: materials.add(StandardMaterial {
            base_color: Color::srgb(0.80, 0.32, 1.0),
            emissive: LinearRgba::rgb(1.6, 0.52, 2.35),
            unlit: true,
            ..default()
        }),
        mat_bolt_plasma: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.20, 0.54),
            emissive: LinearRgba::rgb(2.35, 0.44, 1.15),
            unlit: true,
            ..default()
        }),
        mat_bolt_core: materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.98, 1.0),
            emissive: LinearRgba::rgb(2.5, 2.45, 2.35),
            unlit: true,
            ..default()
        }),
        mat_enemy_drone: materials.add(StandardMaterial {
            base_color: Color::srgb(0.84, 0.16, 0.24),
            perceptual_roughness: 0.64,
            metallic: 0.30,
            reflectance: 0.24,
            ..default()
        }),
        mat_enemy_visor: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.35, 0.18),
            emissive: LinearRgba::rgb(1.8, 0.42, 0.14),
            perceptual_roughness: 0.50,
            reflectance: 0.24,
            ..default()
        }),
        mat_enemy_lock: materials.add(StandardMaterial {
            base_color: Color::srgb(0.56, 0.16, 0.46),
            perceptual_roughness: 0.62,
            metallic: 0.45,
            reflectance: 0.24,
            ..default()
        }),
        mat_enemy_root2shell: materials.add(StandardMaterial {
            base_color: Color::srgb(0.94, 0.10, 0.56),
            emissive: LinearRgba::rgb(1.85, 0.16, 1.0),
            perceptual_roughness: 0.58,
            metallic: 0.35,
            reflectance: 0.24,
            ..default()
        }),
        mat_enemy_dirty_wrap: materials.add(StandardMaterial {
            base_color: Color::srgb(0.56, 0.94, 0.14),
            emissive: LinearRgba::rgb(0.68, 1.45, 0.10),
            perceptual_roughness: 0.62,
            metallic: 0.25,
            reflectance: 0.24,
            ..default()
        }),
        mat_enemy_uaf: materials.add(StandardMaterial {
            base_color: Color::srgba(0.68, 0.28, 1.0, 0.78),
            emissive: LinearRgba::rgb(0.82, 0.30, 1.6),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.58,
            reflectance: 0.24,
            ..default()
        }),
        mat_gate_positive: materials.add(StandardMaterial {
            base_color: Color::srgba(0.12, 0.78, 1.0, 0.70),
            base_color_texture: Some(gate_curtain_tex.clone()),
            emissive: LinearRgba::rgb(0.18, 0.95, 1.55),
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            perceptual_roughness: 0.55,
            reflectance: 0.24,
            ..default()
        }),
        mat_gate_negative: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.20, 0.26, 0.72),
            base_color_texture: Some(gate_curtain_tex.clone()),
            emissive: LinearRgba::rgb(1.45, 0.18, 0.22),
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            perceptual_roughness: 0.55,
            reflectance: 0.24,
            ..default()
        }),
        mat_gate_livepatch: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.84, 0.18, 0.74),
            base_color_texture: Some(gate_curtain_tex.clone()),
            emissive: LinearRgba::rgb(1.5, 1.05, 0.14),
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            perceptual_roughness: 0.55,
            reflectance: 0.24,
            ..default()
        }),
        mat_gate_trojan: materials.add(StandardMaterial {
            base_color: Color::srgba(0.18, 0.90, 0.52, 0.70),
            base_color_texture: Some(gate_curtain_tex),
            emissive: LinearRgba::rgb(0.24, 1.15, 0.52),
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            perceptual_roughness: 0.55,
            reflectance: 0.24,
            ..default()
        }),
        mat_gate_frame: materials.add(StandardMaterial {
            base_color: Color::srgb(0.70, 0.76, 0.84),
            metallic: 0.48,
            perceptual_roughness: 0.58,
            reflectance: 0.24,
            ..default()
        }),
        mat_obstacle: materials.add(StandardMaterial {
            base_color: Color::srgb(0.86, 0.86, 0.86),
            base_color_texture: Some(hazard_tex),
            emissive: LinearRgba::rgb(0.24, 0.10, 0.02),
            metallic: 0.28,
            perceptual_roughness: 0.68,
            reflectance: 0.24,
            ..default()
        }),
        mat_crate: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.88, 0.68),
            base_color_texture: Some(crate_tex.clone()),
            emissive: LinearRgba::rgb(0.14, 0.72, 0.52),
            metallic: 0.22,
            perceptual_roughness: 0.62,
            reflectance: 0.24,
            ..default()
        }),
        mat_weapon_crate: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.60, 0.96),
            base_color_texture: Some(crate_tex.clone()),
            emissive: LinearRgba::rgb(0.20, 0.70, 1.45),
            metallic: 0.30,
            perceptual_roughness: 0.60,
            reflectance: 0.24,
            ..default()
        }),
        mat_cursed_crate: materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.12, 0.36),
            base_color_texture: Some(crate_tex),
            emissive: LinearRgba::rgb(1.65, 0.12, 0.58),
            metallic: 0.25,
            perceptual_roughness: 0.62,
            reflectance: 0.24,
            ..default()
        }),
        mat_speed_pad: materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.92, 0.96),
            base_color_texture: Some(speed_tex),
            emissive: LinearRgba::rgb(0.14, 1.15, 0.98),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.60,
            reflectance: 0.24,
            ..default()
        }),
        mat_cron_gear: materials.add(StandardMaterial {
            base_color: Color::srgb(0.74, 0.80, 0.88),
            emissive: LinearRgba::rgb(0.18, 0.34, 0.65),
            metallic: 0.50,
            perceptual_roughness: 0.58,
            reflectance: 0.24,
            ..default()
        }),
        mat_relay_enemy: materials.add(StandardMaterial {
            base_color: Color::srgb(0.94, 0.20, 0.32),
            emissive: LinearRgba::rgb(1.55, 0.22, 0.30),
            metallic: 0.25,
            perceptual_roughness: 0.58,
            reflectance: 0.24,
            ..default()
        }),
        mat_relay_friendly: materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.84, 0.98),
            emissive: LinearRgba::rgb(0.24, 1.35, 1.85),
            metallic: 0.25,
            perceptual_roughness: 0.58,
            reflectance: 0.24,
            ..default()
        }),
        mat_monolith: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.16, 0.26),
            metallic: 0.48,
            perceptual_roughness: 0.64,
            reflectance: 0.24,
            ..default()
        }),
        mat_monolith_core: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.18, 0.30),
            emissive: LinearRgba::rgb(4.2, 0.40, 0.65),
            perceptual_roughness: 0.50,
            reflectance: 0.24,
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
        deck_tex_default: deck_tex,
        deck_tex_cryo,
        deck_tex_optical,
        deck_tex_snow_street,
        deck_tex_forest,
        deck_tex_warehouse,
        deck_tex_cobble,
        deck_normal_cyber: deck_normal_tex,
        deck_mr_cyber: deck_mr_tex,
        terrain_tex_cyber: terrain_tex,
        terrain_tex_natural,
        terrain_normal_cyber: terrain_normal_tex,
        terrain_normal_natural: terrain_normal_natural_tex,
        terrain_uv_scale: 6.0,
        deck_scroll_v: 0.0,
        terrain_scroll_v: 0.0,
        speed_scroll_v: 0.0,
        gate_sign_cache: HashMap::new(),
    };

    let shield_dome_mat = assets.mat_shield_dome.clone();
    let lane_width = config.lane_half_width * 2.0;
    let lane_len = 102.0_f32;
    let lane_center_z = -17.0_f32;

    // 1. Continuous under-deck scrolling cyber-highway slab (with tangents for PBR normal mapping,
    //    flush at y = 0.00 so it shines cleanly inside the open-center highway_segment.glb frame!)
    let deck_mesh = Cuboid::new(lane_width + 0.6, 0.42, lane_len)
        .mesh()
        .build()
        .with_generated_tangents()
        .unwrap_or_else(|_| Cuboid::new(lane_width + 0.6, 0.42, lane_len).mesh().build());
    commands.spawn((
        BattleSceneVisual,
        Mesh3d(meshes.add(deck_mesh)),
        MeshMaterial3d(deck_mat),
        Transform::from_xyz(0.0, -0.21, lane_center_z),
    ));
    commands.spawn((
        BattleSceneVisual,
        Mesh3d(meshes.add(Cuboid::new(lane_width + 1.8, 0.85, lane_len + 1.2))),
        MeshMaterial3d(pillar_body_mat.clone()),
        Transform::from_xyz(0.0, -0.86, lane_center_z),
    ));

    // Vast scrolling digital-topography lower world terrain beneath the elevated viaduct.
    let terrain_mesh = Plane3d::default()
        .mesh()
        .size(220.0, 220.0)
        .build()
        .with_generated_tangents()
        .unwrap_or_else(|_| Plane3d::default().mesh().size(220.0, 220.0).build());
    commands.spawn((
        BattleSceneVisual,
        LowerTerrainPlane,
        Mesh3d(meshes.add(terrain_mesh)),
        MeshMaterial3d(lower_terrain_mat),
        Transform::from_xyz(0.0, -7.8, -14.0),
    ));

    // Distant horizon celestial sky orb + atmospheric halo ring.
    commands
        .spawn((
            BattleSceneVisual,
            Transform::from_xyz(0.0, 18.5, -76.0),
            Visibility::default(),
        ))
        .with_children(|cel| {
            cel.spawn((
                NotShadowCaster,
                Mesh3d(meshes.add(Sphere::new(6.8).mesh().uv(28, 18))),
                MeshMaterial3d(sky_orb_mat.clone()),
            ));
            cel.spawn((
                NotShadowCaster,
                RotatingOrnament { speed: 0.14 },
                Mesh3d(
                    meshes.add(
                        Torus::new(9.2, 9.75)
                            .mesh()
                            .minor_resolution(10)
                            .major_resolution(42),
                    ),
                ),
                MeshMaterial3d(rail_mat.clone()),
                Transform::from_rotation(Quat::from_rotation_x(1.18) * Quat::from_rotation_z(0.24)),
            ));
        });

    const IS_PURE_WEBGL2: bool = cfg!(all(
        target_arch = "wasm32",
        feature = "webgl2",
        not(feature = "webgpu")
    ));
    const MOTE_COUNT: usize = if IS_PURE_WEBGL2 { 10 } else { 36 };
    // Lightweight ambient floating biome motes (snow, embers, spores, fireflies, stardust).
    let mote_mesh = meshes.add(Sphere::new(0.11).mesh().uv(8, 6));
    for i in 0..MOTE_COUNT {
        let fi = i as f32;
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let base_x = side * (2.5 + ((fi * 7.13).sin().abs()) * 14.5);
        let base_y = 1.6 + ((fi * 3.71).cos().abs()) * 6.8;
        let z = -34.0 + (i as f32 / MOTE_COUNT as f32) * 56.0;
        let scale = 0.65 + ((fi * 11.3).sin().abs()) * 0.95;
        commands.spawn((
            BattleSceneVisual,
            NotShadowCaster,
            AmbientMote {
                base_x,
                base_y,
                phase: fi * 1.37,
                speed: 2.2 + ((fi * 5.2).sin().abs()) * 3.4,
                drift_x: 0.45 + ((fi * 2.9).cos().abs()) * 0.85,
                bob_y: 0.35 + ((fi * 4.1).sin().abs()) * 0.55,
            },
            Mesh3d(mote_mesh.clone()),
            MeshMaterial3d(ambient_mote_mat.clone()),
            Transform::from_xyz(base_x, base_y, z).with_scale(Vec3::splat(scale)),
        ));
    }

    // Glowing Defender Perimeter line strip right under the Defender Sentinel wall.
    commands.spawn((
        BattleSceneVisual,
        NotShadowCaster,
        Mesh3d(meshes.add(Cuboid::new(lane_width - 0.2, 0.05, 0.22))),
        MeshMaterial3d(rail_mat.clone()),
        Transform::from_xyz(0.0, 0.03, config.player_z - 1.95),
    ));

    // Sleek glowing neon guide rails flanking the viaduct lane edges.
    let rail_mesh = meshes.add(
        Capsule3d::new(0.11, lane_len)
            .mesh()
            .latitudes(10)
            .longitudes(18),
    );
    for side in [-1.0_f32, 1.0] {
        commands.spawn((
            BattleSceneVisual,
            LaneNeonRail,
            Mesh3d(rail_mesh.clone()),
            MeshMaterial3d(rail_mat.clone()),
            Transform::from_xyz(side * (config.lane_half_width + 0.28), 0.38, lane_center_z)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ));
    }

    // 4. Clean Moving Squad Anchor (no ugly flat circle) + Active Shield Dome + Ferris partner!
    commands
        .spawn((
            BattleSceneVisual,
            LauncherVisual,
            Transform::from_xyz(0.0, 0.06, config.player_z - 0.85),
            Visibility::default(),
        ))
        .with_children(|parent| {
            parent.spawn((
                SquadShieldDomeVisual,
                NotShadowCaster,
                Mesh3d(meshes.add(Sphere::new(1.55).mesh().uv(28, 18))),
                MeshMaterial3d(shield_dome_mat),
                Transform::from_xyz(0.0, 0.35, 0.0).with_scale(Vec3::new(1.0, 0.68, 1.0)),
                Visibility::Hidden,
            ));

            // Sculpted, rigged, animated Blender Ferris partner riding alongside your Tux Squad!
            parent.spawn((
                GltfScenePending {
                    gltf: gltf_lib.hero_ferris.clone(),
                    scale: Vec3::splat(0.72),
                    offset: Vec3::ZERO,
                    initial_clip: "Run",
                    initial_speed: 1.15,
                },
                Transform::from_xyz(1.75, 0.02, 0.35)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::PI + 0.35)),
                Visibility::default(),
            ));
        });

    let _ = season;
    commands.insert_resource(assets);
}

#[derive(Component)]
pub struct FunArenaVisualAttached;

#[derive(Component)]
pub struct OrbitDroneVisual(pub usize);

#[derive(Component)]
pub struct TuxLeadAccessory;

#[derive(Resource, Default)]
pub struct SyncedLeadAccessoryState {
    pub hat: crate::save::TuxHatStyle,
    pub commander: bool,
    pub lead_entity: Option<Entity>,
}

fn push_outward_tri(positions: &mut Vec<[f32; 3]>, a: [f32; 3], b: [f32; 3], c: [f32; 3]) {
    let va = Vec3::from_array(a);
    let vb = Vec3::from_array(b);
    let vc = Vec3::from_array(c);
    let centroid = (va + vb + vc) / 3.0;
    let normal = (vb - va).cross(vc - va);
    if normal.dot(centroid) >= 0.0 {
        positions.push(a);
        positions.push(b);
        positions.push(c);
    } else {
        positions.push(a);
        positions.push(c);
        positions.push(b);
    }
}

fn finalize_flat_mesh(positions: Vec<[f32; 3]>) -> Mesh {
    let count = positions.len();
    let uvs = vec![[0.5, 0.5]; count];
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.compute_flat_normals();
    mesh
}

/// Wide swept V-shaped energy boomerang/crescent blade pointing toward `-Z` (`grep 3-Way`).
pub(crate) fn build_chevron_blade_mesh() -> Mesh {
    let nose = [0.0, 0.0, -0.52];
    let notch = [0.0, 0.0, 0.04];
    let top_c = [0.0, 0.10, -0.20];
    let bot_c = [0.0, -0.10, -0.20];
    let l_tip = [-0.62, 0.0, 0.34];
    let l_in = [-0.34, 0.0, 0.32];
    let r_tip = [0.62, 0.0, 0.34];
    let r_in = [0.34, 0.0, 0.32];

    let mut pos = Vec::with_capacity(48);
    // Left wing (top & bottom shells)
    for ridge in [top_c, bot_c] {
        push_outward_tri(&mut pos, ridge, nose, l_tip);
        push_outward_tri(&mut pos, ridge, l_tip, l_in);
        push_outward_tri(&mut pos, ridge, l_in, notch);
        push_outward_tri(&mut pos, ridge, notch, nose);
    }
    // Right wing (top & bottom shells)
    for ridge in [top_c, bot_c] {
        push_outward_tri(&mut pos, ridge, r_tip, nose);
        push_outward_tri(&mut pos, ridge, r_in, r_tip);
        push_outward_tri(&mut pos, ridge, notch, r_in);
        push_outward_tri(&mut pos, ridge, nose, notch);
    }
    finalize_flat_mesh(pos)
}

/// Crisp 4-finned octahedral diamond tracer dart pointing toward `-Z` (`systemd Minigun`).
pub(crate) fn build_minigun_dart_mesh() -> Mesh {
    let nose = [0.0, 0.0, -0.58];
    let tail = [0.0, 0.0, 0.44];
    let z = 0.06;
    let ring: [[f32; 3]; 8] = [
        [0.30, 0.0, z],
        [0.08, 0.08, z],
        [0.0, 0.30, z],
        [-0.08, 0.08, z],
        [-0.30, 0.0, z],
        [-0.08, -0.08, z],
        [0.0, -0.30, z],
        [0.08, -0.08, z],
    ];

    let mut pos = Vec::with_capacity(48);
    for i in 0..8 {
        let a = ring[i];
        let b = ring[(i + 1) % 8];
        push_outward_tri(&mut pos, nose, a, b);
        push_outward_tri(&mut pos, tail, b, a);
    }
    finalize_flat_mesh(pos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_munition_meshes_have_positions_and_normals() {
        for mesh in [build_chevron_blade_mesh(), build_minigun_dart_mesh()] {
            let positions = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .expect("positions present");
            let normals = mesh
                .attribute(Mesh::ATTRIBUTE_NORMAL)
                .expect("normals present");
            assert_eq!(positions.len(), 48);
            assert_eq!(normals.len(), 48);
        }
    }
}
