use bevy::prelude::*;
use tuxfighter_sim::components::{
    CaptureRelay, CronGear, EnemyBase, Gate, GateKind, HeroId, LaneObstacle, PowerUpCrate,
    SimConfig, SimPosition, SpeedPad, SwarmUnit, Team, UnitKind,
};
use tuxfighter_sim::endless::{ArenaBiome, EndlessRunState};
use tuxfighter_sim::heroes::HeroLoadout;
use tuxfighter_sim::seasons::{ActiveSeason, SeasonId};

use crate::camera::MainBattleCamera;
use crate::interpolation::LauncherVisual;

/// Shared smooth high-segment PBR meshes & materials so hundreds of units batch/instance cleanly
/// on Desktop, WebGPU, and Android without blocky low-poly facets.
#[derive(Resource)]
pub struct BattleRenderAssets {
    pub unit_body_mesh: Handle<Mesh>,
    pub unit_belly_mesh: Handle<Mesh>,
    pub unit_beak_mesh: Handle<Mesh>,
    pub unit_eye_mesh: Handle<Mesh>,
    pub hat_cone_mesh: Handle<Mesh>,
    pub bunny_ear_mesh: Handle<Mesh>,
    pub enemy_sphere_mesh: Handle<Mesh>,
    pub enemy_cube_mesh: Handle<Mesh>,
    pub crate_mesh: Handle<Mesh>,
    pub mat_deck: Handle<StandardMaterial>,
    pub mat_rail: Handle<StandardMaterial>,
    pub mat_tux_dark: Handle<StandardMaterial>,
    pub mat_tux_belly: Handle<StandardMaterial>,
    pub mat_tux_beak: Handle<StandardMaterial>,
    pub mat_santa_red: Handle<StandardMaterial>,
    pub mat_bunny_pink: Handle<StandardMaterial>,
    pub mat_witch_purple: Handle<StandardMaterial>,
    pub mat_ferris: Handle<StandardMaterial>,
    pub mat_hardened_halo: Handle<StandardMaterial>,
    pub mat_enemy_drone: Handle<StandardMaterial>,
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
    pub mat_speed_pad: Handle<StandardMaterial>,
    pub mat_cron_gear: Handle<StandardMaterial>,
    pub mat_relay_enemy: Handle<StandardMaterial>,
    pub mat_relay_friendly: Handle<StandardMaterial>,
    pub mat_monolith: Handle<StandardMaterial>,
    pub mat_monolith_core: Handle<StandardMaterial>,
}

#[derive(Component)]
pub struct BattleSceneVisual;

#[derive(Component)]
pub struct LauncherHatAnchor;

#[derive(Component)]
pub struct GatePaneVisual;

#[derive(Component)]
pub struct RelayCoreVisual;

#[derive(Component)]
pub struct UnitVisualAttached;

#[derive(Component)]
pub struct GateVisualAttached;

#[derive(Component)]
pub struct ObstacleVisualAttached;

#[derive(Component)]
pub struct CrateVisualAttached;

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
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let unit_body_mesh = meshes.add(Sphere::new(0.36).mesh().uv(28, 18));
    let unit_belly_mesh = meshes.add(Sphere::new(0.28).mesh().uv(24, 16));
    let unit_beak_mesh = meshes.add(Cone::new(0.11, 0.22).mesh().resolution(20));
    let unit_eye_mesh = meshes.add(Sphere::new(0.06).mesh().uv(16, 12));
    let hat_cone_mesh = meshes.add(Cone::new(0.24, 0.44).mesh().resolution(20));
    let bunny_ear_mesh = meshes.add(
        Capsule3d::new(0.065, 0.30)
            .mesh()
            .latitudes(10)
            .longitudes(16),
    );
    let enemy_sphere_mesh = meshes.add(Sphere::new(0.38).mesh().uv(28, 18));
    let enemy_cube_mesh = meshes.add(
        Capsule3d::new(0.32, 0.42)
            .mesh()
            .latitudes(16)
            .longitudes(24),
    );
    let crate_mesh = meshes.add(Sphere::new(0.68).mesh().uv(28, 20));

    let deck_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.11, 0.14, 0.21),
        metallic: 0.22,
        perceptual_roughness: 0.42,
        ..default()
    });
    let rail_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.78, 0.98),
        emissive: LinearRgba::rgb(0.30, 1.45, 2.2),
        metallic: 0.6,
        perceptual_roughness: 0.2,
        ..default()
    });

    let assets = BattleRenderAssets {
        unit_body_mesh,
        unit_belly_mesh,
        unit_beak_mesh,
        unit_eye_mesh,
        hat_cone_mesh,
        bunny_ear_mesh,
        enemy_sphere_mesh,
        enemy_cube_mesh,
        crate_mesh,
        mat_deck: deck_mat.clone(),
        mat_rail: rail_mat.clone(),
        mat_tux_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.08, 0.10, 0.14),
            perceptual_roughness: 0.28,
            metallic: 0.08,
            ..default()
        }),
        mat_tux_belly: materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.97, 1.0),
            perceptual_roughness: 0.35,
            ..default()
        }),
        mat_tux_beak: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.62, 0.10),
            perceptual_roughness: 0.25,
            ..default()
        }),
        mat_santa_red: materials.add(StandardMaterial {
            base_color: Color::srgb(0.90, 0.12, 0.16),
            emissive: LinearRgba::rgb(0.35, 0.03, 0.04),
            perceptual_roughness: 0.35,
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
            base_color: Color::srgb(0.95, 0.34, 0.14),
            perceptual_roughness: 0.26,
            metallic: 0.15,
            ..default()
        }),
        mat_hardened_halo: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.84, 0.24),
            emissive: LinearRgba::rgb(2.2, 1.6, 0.25),
            perceptual_roughness: 0.2,
            metallic: 0.6,
            ..default()
        }),
        mat_enemy_drone: materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.18, 0.28),
            perceptual_roughness: 0.30,
            metallic: 0.35,
            ..default()
        }),
        mat_enemy_lock: materials.add(StandardMaterial {
            base_color: Color::srgb(0.62, 0.14, 0.42),
            perceptual_roughness: 0.22,
            metallic: 0.65,
            ..default()
        }),
        mat_enemy_root2shell: materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.10, 0.55),
            emissive: LinearRgba::rgb(3.4, 0.25, 1.8),
            perceptual_roughness: 0.18,
            metallic: 0.5,
            ..default()
        }),
        mat_enemy_dirty_wrap: materials.add(StandardMaterial {
            base_color: Color::srgb(0.58, 0.92, 0.12),
            emissive: LinearRgba::rgb(1.2, 2.6, 0.15),
            perceptual_roughness: 0.22,
            metallic: 0.4,
            ..default()
        }),
        mat_enemy_uaf: materials.add(StandardMaterial {
            base_color: Color::srgba(0.65, 0.25, 1.0, 0.78),
            emissive: LinearRgba::rgb(1.4, 0.5, 2.8),
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        mat_gate_positive: materials.add(StandardMaterial {
            base_color: Color::srgba(0.10, 0.72, 1.0, 0.48),
            emissive: LinearRgba::rgb(0.25, 1.65, 2.6),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.1,
            ..default()
        }),
        mat_gate_negative: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.18, 0.22, 0.52),
            emissive: LinearRgba::rgb(2.4, 0.25, 0.3),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.1,
            ..default()
        }),
        mat_gate_livepatch: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.80, 0.16, 0.54),
            emissive: LinearRgba::rgb(2.6, 1.85, 0.2),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.1,
            ..default()
        }),
        mat_gate_trojan: materials.add(StandardMaterial {
            base_color: Color::srgba(0.18, 0.88, 0.46, 0.52),
            emissive: LinearRgba::rgb(0.45, 2.1, 0.9),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.12,
            ..default()
        }),
        mat_gate_frame: materials.add(StandardMaterial {
            base_color: Color::srgb(0.76, 0.82, 0.90),
            metallic: 0.75,
            perceptual_roughness: 0.22,
            ..default()
        }),
        mat_obstacle: materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.42, 0.12),
            emissive: LinearRgba::rgb(1.4, 0.45, 0.08),
            metallic: 0.55,
            perceptual_roughness: 0.28,
            ..default()
        }),
        mat_crate: materials.add(StandardMaterial {
            base_color: Color::srgb(0.20, 0.92, 0.68),
            emissive: LinearRgba::rgb(0.35, 2.2, 1.4),
            metallic: 0.4,
            perceptual_roughness: 0.18,
            ..default()
        }),
        mat_speed_pad: materials.add(StandardMaterial {
            base_color: Color::srgba(0.12, 0.96, 0.82, 0.62),
            emissive: LinearRgba::rgb(0.2, 2.4, 1.9),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.15,
            ..default()
        }),
        mat_cron_gear: materials.add(StandardMaterial {
            base_color: Color::srgb(0.78, 0.84, 0.94),
            emissive: LinearRgba::rgb(0.4, 0.7, 1.2),
            metallic: 0.82,
            perceptual_roughness: 0.2,
            ..default()
        }),
        mat_relay_enemy: materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.20, 0.32),
            emissive: LinearRgba::rgb(2.8, 0.35, 0.5),
            metallic: 0.4,
            perceptual_roughness: 0.2,
            ..default()
        }),
        mat_relay_friendly: materials.add(StandardMaterial {
            base_color: Color::srgb(0.15, 0.85, 1.0),
            emissive: LinearRgba::rgb(0.4, 2.4, 3.4),
            metallic: 0.4,
            perceptual_roughness: 0.18,
            ..default()
        }),
        mat_monolith: materials.add(StandardMaterial {
            base_color: Color::srgb(0.14, 0.13, 0.20),
            metallic: 0.72,
            perceptual_roughness: 0.24,
            ..default()
        }),
        mat_monolith_core: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.15, 0.26),
            emissive: LinearRgba::rgb(3.6, 0.35, 0.55),
            perceptual_roughness: 0.12,
            ..default()
        }),
    };

    let lane_width = config.lane_half_width * 2.0;
    let lane_len = (config.player_z - config.enemy_base_z) + 6.0;
    let lane_center_z = (config.player_z + config.enemy_base_z) * 0.5;

    let danger_line_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.30, 0.24),
        emissive: LinearRgba::rgb(2.2, 0.35, 0.25),
        perceptual_roughness: 0.25,
        ..default()
    });

    commands.spawn((
        BattleSceneVisual,
        Mesh3d(meshes.add(Cuboid::new(lane_width + 0.8, 0.4, lane_len))),
        MeshMaterial3d(deck_mat),
        Transform::from_xyz(0.0, -0.2, lane_center_z),
    ));

    for side in [-1.0_f32, 1.0] {
        commands.spawn((
            BattleSceneVisual,
            Mesh3d(
                meshes.add(
                    Capsule3d::new(0.18, lane_len)
                        .mesh()
                        .latitudes(12)
                        .longitudes(18),
                ),
            ),
            MeshMaterial3d(rail_mat.clone()),
            Transform::from_xyz(side * (config.lane_half_width + 0.25), 0.22, lane_center_z)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ));
    }

    commands.spawn((
        BattleSceneVisual,
        Mesh3d(meshes.add(Cuboid::new(lane_width, 0.06, 0.22))),
        MeshMaterial3d(danger_line_mat),
        Transform::from_xyz(0.0, 0.03, config.player_z - 0.1),
    ));

    let cannon_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.56, 0.96),
        metallic: 0.58,
        perceptual_roughness: 0.22,
        ..default()
    });
    let barrel_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.90, 0.96),
        metallic: 0.82,
        perceptual_roughness: 0.16,
        ..default()
    });

    commands
        .spawn((
            BattleSceneVisual,
            LauncherVisual,
            Transform::from_xyz(0.0, 0.55, config.player_z),
            Visibility::default(),
        ))
        .with_children(|parent| {
            parent.spawn((
                Mesh3d(
                    meshes.add(
                        Capsule3d::new(0.62, 0.55)
                            .mesh()
                            .latitudes(16)
                            .longitudes(24),
                    ),
                ),
                MeshMaterial3d(cannon_mat),
                Transform::from_xyz(0.0, 0.0, 0.15)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.32, 1.15).mesh().resolution(28))),
                MeshMaterial3d(barrel_mat),
                Transform::from_xyz(0.0, 0.18, -0.75)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            ));
            spawn_cute_tux_parts(
                parent,
                &assets,
                Vec3::new(0.0, 0.88, 0.15),
                1.35,
                true,
                SeasonId::None,
            );
            parent
                .spawn((
                    LauncherHatAnchor,
                    Transform::from_translation(Vec3::new(0.0, 0.88, 0.15)),
                    Visibility::default(),
                ))
                .with_children(|hat_parent| {
                    spawn_seasonal_tux_hat(hat_parent, &assets, Vec3::ZERO, 1.35, season.season);
                });
            parent.spawn((
                Mesh3d(assets.unit_body_mesh.clone()),
                MeshMaterial3d(assets.mat_ferris.clone()),
                Transform::from_xyz(0.95, 0.42, 0.35).with_scale(Vec3::new(1.05, 0.78, 0.95)),
            ));
        });

    commands.insert_resource(assets);
}

fn spawn_seasonal_tux_hat(
    parent: &mut ChildSpawnerCommands,
    assets: &BattleRenderAssets,
    offset: Vec3,
    scale: f32,
    season: SeasonId,
) {
    match season {
        SeasonId::Christmas => {
            // Red Santa hat cone + white fur brim + pom-pom!
            parent.spawn((
                Mesh3d(assets.hat_cone_mesh.clone()),
                MeshMaterial3d(assets.mat_santa_red.clone()),
                Transform::from_translation(offset + Vec3::new(0.0, 0.56, 0.02) * scale)
                    .with_rotation(Quat::from_rotation_z(-0.18))
                    .with_scale(Vec3::splat(scale)),
            ));
            parent.spawn((
                Mesh3d(assets.unit_belly_mesh.clone()),
                MeshMaterial3d(assets.mat_tux_belly.clone()),
                Transform::from_translation(offset + Vec3::new(0.0, 0.39, 0.0) * scale)
                    .with_scale(Vec3::new(0.92, 0.24, 0.92) * scale),
            ));
            parent.spawn((
                Mesh3d(assets.unit_eye_mesh.clone()),
                MeshMaterial3d(assets.mat_tux_belly.clone()),
                Transform::from_translation(offset + Vec3::new(0.07, 0.78, 0.02) * scale)
                    .with_scale(Vec3::splat(1.3 * scale)),
            ));
        }
        SeasonId::Easter => {
            // Cute pink & white 3D Bunny Ears!
            for side in [-1.0_f32, 1.0] {
                parent.spawn((
                    Mesh3d(assets.bunny_ear_mesh.clone()),
                    MeshMaterial3d(assets.mat_tux_belly.clone()),
                    Transform::from_translation(offset + Vec3::new(side * 0.14, 0.58, 0.0) * scale)
                        .with_rotation(Quat::from_rotation_z(-side * 0.16))
                        .with_scale(Vec3::splat(scale)),
                ));
                parent.spawn((
                    Mesh3d(assets.bunny_ear_mesh.clone()),
                    MeshMaterial3d(assets.mat_bunny_pink.clone()),
                    Transform::from_translation(
                        offset + Vec3::new(side * 0.14, 0.58, -0.04) * scale,
                    )
                    .with_rotation(Quat::from_rotation_z(-side * 0.16))
                    .with_scale(Vec3::new(0.65, 0.80, 0.65) * scale),
                ));
            }
        }
        SeasonId::NewYear => {
            // Golden New Year party hat + glowing topper!
            parent.spawn((
                Mesh3d(assets.hat_cone_mesh.clone()),
                MeshMaterial3d(assets.mat_hardened_halo.clone()),
                Transform::from_translation(offset + Vec3::new(0.0, 0.56, 0.0) * scale)
                    .with_scale(Vec3::new(0.85, 1.05, 0.85) * scale),
            ));
            parent.spawn((
                Mesh3d(assets.unit_eye_mesh.clone()),
                MeshMaterial3d(assets.mat_tux_belly.clone()),
                Transform::from_translation(offset + Vec3::new(0.0, 0.80, 0.0) * scale)
                    .with_scale(Vec3::splat(1.25 * scale)),
            ));
        }
        SeasonId::Halloween => {
            // Spooky purple Witch Hat + orange brim!
            parent.spawn((
                Mesh3d(assets.hat_cone_mesh.clone()),
                MeshMaterial3d(assets.mat_witch_purple.clone()),
                Transform::from_translation(offset + Vec3::new(0.0, 0.58, 0.0) * scale)
                    .with_scale(Vec3::new(0.95, 1.15, 0.95) * scale),
            ));
            parent.spawn((
                Mesh3d(assets.unit_belly_mesh.clone()),
                MeshMaterial3d(assets.mat_tux_beak.clone()),
                Transform::from_translation(offset + Vec3::new(0.0, 0.39, 0.0) * scale)
                    .with_scale(Vec3::new(1.35, 0.14, 1.35) * scale),
            ));
        }
        SeasonId::KernelDay => {
            // Golden Linux Birthday Crown!
            parent.spawn((
                Mesh3d(assets.unit_belly_mesh.clone()),
                MeshMaterial3d(assets.mat_hardened_halo.clone()),
                Transform::from_translation(offset + Vec3::new(0.0, 0.44, 0.0) * scale)
                    .with_scale(Vec3::new(0.88, 0.34, 0.88) * scale),
            ));
        }
        SeasonId::None => {}
    }
}

fn spawn_cute_tux_parts(
    parent: &mut ChildSpawnerCommands,
    assets: &BattleRenderAssets,
    offset: Vec3,
    scale: f32,
    include_scarf: bool,
    season: SeasonId,
) {
    parent.spawn((
        Mesh3d(assets.unit_body_mesh.clone()),
        MeshMaterial3d(assets.mat_tux_dark.clone()),
        Transform::from_translation(offset).with_scale(Vec3::new(1.0, 1.18, 0.95) * scale),
    ));
    parent.spawn((
        Mesh3d(assets.unit_belly_mesh.clone()),
        MeshMaterial3d(assets.mat_tux_belly.clone()),
        Transform::from_translation(offset + Vec3::new(0.0, -0.04, -0.14) * scale)
            .with_scale(Vec3::new(0.92, 1.08, 0.78) * scale),
    ));
    parent.spawn((
        Mesh3d(assets.unit_beak_mesh.clone()),
        MeshMaterial3d(assets.mat_tux_beak.clone()),
        Transform::from_translation(offset + Vec3::new(0.0, 0.14, -0.34) * scale)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::splat(scale)),
    ));
    for ex in [-0.11_f32, 0.11] {
        parent.spawn((
            Mesh3d(assets.unit_eye_mesh.clone()),
            MeshMaterial3d(assets.mat_tux_belly.clone()),
            Transform::from_translation(offset + Vec3::new(ex, 0.24, -0.28) * scale)
                .with_scale(Vec3::splat(scale)),
        ));
    }
    if include_scarf {
        parent.spawn((
            Mesh3d(assets.unit_belly_mesh.clone()),
            MeshMaterial3d(assets.mat_hardened_halo.clone()),
            Transform::from_translation(offset + Vec3::new(0.0, 0.06, 0.0) * scale)
                .with_scale(Vec3::new(1.18, 0.22, 1.12) * scale),
        ));
    }
    spawn_seasonal_tux_hat(parent, assets, offset, scale, season);
}

/// Attaches smooth PBR 3D meshes to newly spawned simulation entities.
#[allow(clippy::too_many_arguments)]
pub fn attach_sim_visuals(
    mut commands: Commands,
    assets: Res<BattleRenderAssets>,
    loadout: Res<HeroLoadout>,
    season: Res<ActiveSeason>,
    mut meshes: ResMut<Assets<Mesh>>,
    new_units: Query<(Entity, &SwarmUnit, &SimPosition), Without<UnitVisualAttached>>,
    new_gates: Query<(Entity, &Gate, &SimPosition), Without<GateVisualAttached>>,
    new_obstacles: Query<(Entity, &LaneObstacle, &SimPosition), Without<ObstacleVisualAttached>>,
    new_crates: Query<(Entity, &PowerUpCrate, &SimPosition), Without<CrateVisualAttached>>,
    new_gears: Query<(Entity, &CronGear, &SimPosition), Without<GearVisualAttached>>,
    new_pads: Query<(Entity, &SpeedPad, &SimPosition), Without<SpeedPadVisualAttached>>,
    new_relays: Query<(Entity, &CaptureRelay, &SimPosition), Without<RelayVisualAttached>>,
    new_bases: Query<(Entity, &EnemyBase, &SimPosition), Without<BaseVisualAttached>>,
) {
    let reveal_trojans = loadout.modifiers().reveal_trojans;

    for (entity, unit, pos) in &new_units {
        let mut ec = commands.entity(entity);
        ec.insert((
            UnitVisualAttached,
            Transform::from_xyz(pos.current.x, 0.42, pos.current.y),
            Visibility::default(),
        ));

        ec.with_children(|parent| {
            if unit.team == Team::Friendly {
                match unit.kind {
                    UnitKind::MiniFerris => {
                        parent.spawn((
                            Mesh3d(assets.unit_body_mesh.clone()),
                            MeshMaterial3d(assets.mat_ferris.clone()),
                            Transform::from_scale(Vec3::new(1.12, 0.72, 0.96)),
                        ));
                    }
                    UnitKind::Champion(HeroId::Ferris) => {
                        parent.spawn((
                            Mesh3d(assets.unit_body_mesh.clone()),
                            MeshMaterial3d(assets.mat_ferris.clone()),
                            Transform::from_scale(Vec3::new(1.25, 0.82, 1.05)),
                        ));
                    }
                    _ => {
                        spawn_cute_tux_parts(
                            parent,
                            &assets,
                            Vec3::ZERO,
                            1.0,
                            unit.hardened,
                            season.season,
                        );
                    }
                }
            } else {
                let (mesh, mat) = match unit.kind {
                    UnitKind::Root2ShellElite => (
                        assets.enemy_sphere_mesh.clone(),
                        assets.mat_enemy_root2shell.clone(),
                    ),
                    UnitKind::DirtyWrapUnpriv | UnitKind::DirtyWrapRoot => (
                        assets.enemy_sphere_mesh.clone(),
                        assets.mat_enemy_dirty_wrap.clone(),
                    ),
                    UnitKind::UafEcho => (
                        assets.enemy_sphere_mesh.clone(),
                        assets.mat_enemy_uaf.clone(),
                    ),
                    UnitKind::DrmLock | UnitKind::BloatwareCube => (
                        assets.enemy_cube_mesh.clone(),
                        assets.mat_enemy_lock.clone(),
                    ),
                    _ => (
                        assets.enemy_sphere_mesh.clone(),
                        assets.mat_enemy_drone.clone(),
                    ),
                };
                parent.spawn((Mesh3d(mesh), MeshMaterial3d(mat)));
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

        let pane_mesh = meshes.add(Cuboid::new(width, 2.0, 0.14));
        let post_mesh = meshes.add(Cylinder::new(0.14, 2.25).mesh().resolution(20));

        commands
            .entity(entity)
            .insert((
                GateVisualAttached,
                Transform::from_xyz(pos.current.x, 1.05, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((GatePaneVisual, Mesh3d(pane_mesh), MeshMaterial3d(pane_mat)));
                for side in [-1.0_f32, 1.0] {
                    parent.spawn((
                        Mesh3d(post_mesh.clone()),
                        MeshMaterial3d(assets.mat_gate_frame.clone()),
                        Transform::from_xyz(side * gate.half_width, 0.0, 0.0),
                    ));
                }
            });
    }

    for (entity, obs, pos) in &new_obstacles {
        let mesh = meshes.add(Cuboid::new(
            obs.half_extents.x * 2.0,
            1.4,
            obs.half_extents.y * 2.0,
        ));
        commands.entity(entity).insert((
            ObstacleVisualAttached,
            Mesh3d(mesh),
            MeshMaterial3d(assets.mat_obstacle.clone()),
            Transform::from_xyz(pos.current.x, 0.75, pos.current.y),
        ));
    }

    for (entity, _, pos) in &new_crates {
        commands.entity(entity).insert((
            CrateVisualAttached,
            Mesh3d(assets.crate_mesh.clone()),
            MeshMaterial3d(assets.mat_crate.clone()),
            Transform::from_xyz(pos.current.x, 0.85, pos.current.y),
        ));
    }

    for (entity, gear, pos) in &new_gears {
        let hub = meshes.add(Cylinder::new(gear.radius * 0.42, 0.9).mesh().resolution(24));
        let blade = meshes.add(Cuboid::new(gear.radius * 2.0, 0.55, 0.28));
        commands
            .entity(entity)
            .insert((
                GearVisualAttached,
                Transform::from_xyz(pos.current.x, 0.55, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((Mesh3d(hub), MeshMaterial3d(assets.mat_cron_gear.clone())));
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
            Cylinder::new(relay.radius * 0.78, 2.2)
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
                    Transform::from_xyz(0.0, 2.55, 0.0),
                ));
            });
    }

    for (entity, base, pos) in &new_bases {
        let tower_mesh = meshes.add(Cylinder::new(base.radius, 4.4).mesh().resolution(36));
        let core_mesh = meshes.add(Sphere::new(base.radius * 0.62).mesh().uv(28, 20));
        commands
            .entity(entity)
            .insert((
                BaseVisualAttached,
                Transform::from_xyz(pos.current.x, 0.0, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh3d(tower_mesh),
                    MeshMaterial3d(assets.mat_monolith.clone()),
                    Transform::from_xyz(0.0, 2.2, 0.0),
                ));
                parent.spawn((
                    Mesh3d(core_mesh),
                    MeshMaterial3d(assets.mat_monolith_core.clone()),
                    Transform::from_xyz(0.0, 4.7, 0.0),
                ));
            });
    }
}

/// Syncs gate materials (Open Canvas / Plasma Surge) and Capture Relay core glow when captured.
#[allow(clippy::type_complexity)]
pub fn sync_dynamic_materials(
    assets: Res<BattleRenderAssets>,
    loadout: Res<HeroLoadout>,
    gates_q: Query<(&Gate, &Children)>,
    relays_q: Query<(&CaptureRelay, &Children)>,
    mut pane_q: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (With<GatePaneVisual>, Without<RelayCoreVisual>),
    >,
    mut relay_core_q: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (With<RelayCoreVisual>, Without<GatePaneVisual>),
    >,
) {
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

        for child in children.iter() {
            if let Ok(mut mat) = pane_q.get_mut(child)
                && mat.0 != desired
            {
                mat.0 = desired.clone();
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
}

/// Dynamically updates the PBR arena deck, glowing rails, crate colors, camera sky clear color,
/// and launcher Cute Tux hat whenever the active Season or Distro Biome changes.
#[allow(clippy::too_many_arguments)]
pub fn sync_arena_theme(
    mut commands: Commands,
    season: Res<ActiveSeason>,
    endless: Res<EndlessRunState>,
    assets: Res<BattleRenderAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cam_q: Query<&mut Camera, With<MainBattleCamera>>,
    hat_anchor_q: Query<(Entity, Option<&Children>), With<LauncherHatAnchor>>,
) {
    if !season.is_changed() && !endless.is_changed() {
        return;
    }

    let (deck_rgb, rail_rgb, rail_emissive, sky_rgb) = match season.season {
        SeasonId::Christmas => (
            Color::srgb(0.68, 0.78, 0.90),
            Color::srgb(0.95, 0.16, 0.22),
            LinearRgba::rgb(2.2, 0.25, 0.35),
            Color::srgb(0.04, 0.08, 0.16),
        ),
        SeasonId::NewYear => (
            Color::srgb(0.08, 0.09, 0.18),
            Color::srgb(1.0, 0.84, 0.24),
            LinearRgba::rgb(2.8, 2.0, 0.30),
            Color::srgb(0.03, 0.03, 0.10),
        ),
        SeasonId::Easter => (
            Color::srgb(0.20, 0.38, 0.26),
            Color::srgb(1.0, 0.72, 0.86),
            LinearRgba::rgb(1.8, 0.85, 1.35),
            Color::srgb(0.08, 0.14, 0.20),
        ),
        SeasonId::Halloween => (
            Color::srgb(0.13, 0.09, 0.18),
            Color::srgb(1.0, 0.44, 0.10),
            LinearRgba::rgb(2.6, 0.85, 0.12),
            Color::srgb(0.05, 0.02, 0.09),
        ),
        SeasonId::KernelDay => (
            Color::srgb(0.12, 0.16, 0.25),
            Color::srgb(1.0, 0.82, 0.18),
            LinearRgba::rgb(2.4, 1.85, 0.25),
            Color::srgb(0.04, 0.07, 0.14),
        ),
        SeasonId::None => match endless.biome {
            ArenaBiome::KernelForge => (
                Color::srgb(0.11, 0.14, 0.21),
                Color::srgb(0.16, 0.78, 0.98),
                LinearRgba::rgb(0.30, 1.45, 2.2),
                Color::srgb(0.04, 0.06, 0.11),
            ),
            ArenaBiome::ArcticGlacier => (
                Color::srgb(0.18, 0.28, 0.38),
                Color::srgb(0.45, 0.95, 1.0),
                LinearRgba::rgb(0.65, 2.2, 2.8),
                Color::srgb(0.05, 0.10, 0.18),
            ),
            ArenaBiome::NeonWayland => (
                Color::srgb(0.12, 0.09, 0.22),
                Color::srgb(0.92, 0.24, 0.96),
                LinearRgba::rgb(2.4, 0.35, 2.6),
                Color::srgb(0.05, 0.03, 0.12),
            ),
            ArenaBiome::ContainerDock => (
                Color::srgb(0.14, 0.16, 0.18),
                Color::srgb(1.0, 0.62, 0.14),
                LinearRgba::rgb(2.2, 1.15, 0.18),
                Color::srgb(0.05, 0.07, 0.09),
            ),
            ArenaBiome::MainframeCitadel => (
                Color::srgb(0.14, 0.10, 0.14),
                Color::srgb(1.0, 0.22, 0.34),
                LinearRgba::rgb(2.6, 0.30, 0.45),
                Color::srgb(0.07, 0.03, 0.06),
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
                LinearRgba::rgb(2.4, 0.30, 0.35),
            ),
            SeasonId::Easter => (
                Color::srgb(1.0, 0.84, 0.25),
                LinearRgba::rgb(2.8, 2.0, 0.35),
            ),
            SeasonId::Halloween => (
                Color::srgb(1.0, 0.46, 0.10),
                LinearRgba::rgb(2.6, 0.95, 0.12),
            ),
            SeasonId::NewYear | SeasonId::KernelDay => (
                Color::srgb(1.0, 0.85, 0.28),
                LinearRgba::rgb(2.6, 1.9, 0.35),
            ),
            SeasonId::None => (
                Color::srgb(0.20, 0.92, 0.68),
                LinearRgba::rgb(0.35, 2.2, 1.4),
            ),
        };
        mat.base_color = crate_rgb;
        mat.emissive = crate_emissive;
    }
    if let Ok(mut cam) = cam_q.single_mut() {
        cam.clear_color = ClearColorConfig::Custom(sky_rgb);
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
            spawn_seasonal_tux_hat(parent, &assets, Vec3::ZERO, 1.35, season.season);
        });
    }
}
