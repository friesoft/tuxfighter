use bevy::prelude::*;
use tuxfighter_sim::components::{
    EnemyBase, Gate, GateKind, HeroId, LaneObstacle, PowerUpCrate, SimConfig, SimPosition,
    SwarmUnit, Team, UnitKind,
};
use tuxfighter_sim::heroes::HeroLoadout;

use crate::interpolation::LauncherVisual;

/// Shared smooth high-segment PBR meshes & materials so hundreds of units batch/instance cleanly
/// on Desktop, WebGPU, and Android without blocky low-poly facets.
#[derive(Resource)]
pub struct BattleRenderAssets {
    pub unit_body_mesh: Handle<Mesh>,
    pub unit_belly_mesh: Handle<Mesh>,
    pub unit_beak_mesh: Handle<Mesh>,
    pub unit_eye_mesh: Handle<Mesh>,
    pub enemy_sphere_mesh: Handle<Mesh>,
    pub enemy_cube_mesh: Handle<Mesh>,
    pub crate_mesh: Handle<Mesh>,
    pub mat_tux_dark: Handle<StandardMaterial>,
    pub mat_tux_belly: Handle<StandardMaterial>,
    pub mat_tux_beak: Handle<StandardMaterial>,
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
    pub mat_monolith: Handle<StandardMaterial>,
    pub mat_monolith_core: Handle<StandardMaterial>,
}

#[derive(Component)]
pub struct BattleSceneVisual;

#[derive(Component)]
pub struct GatePaneVisual;

#[derive(Component)]
pub struct UnitVisualAttached;

#[derive(Component)]
pub struct GateVisualAttached;

#[derive(Component)]
pub struct ObstacleVisualAttached;

#[derive(Component)]
pub struct CrateVisualAttached;

#[derive(Component)]
pub struct BaseVisualAttached;

pub fn setup_render_assets_and_arena(
    mut commands: Commands,
    config: Res<SimConfig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Smooth, high-segment primitives (UV spheres & capsules) for polished stylized PBR 3D!
    let unit_body_mesh = meshes.add(Sphere::new(0.36).mesh().uv(28, 18));
    let unit_belly_mesh = meshes.add(Sphere::new(0.28).mesh().uv(24, 16));
    let unit_beak_mesh = meshes.add(Cone::new(0.11, 0.22).mesh().resolution(20));
    let unit_eye_mesh = meshes.add(Sphere::new(0.06).mesh().uv(16, 12));
    let enemy_sphere_mesh = meshes.add(Sphere::new(0.38).mesh().uv(28, 18));
    let enemy_cube_mesh = meshes.add(
        Capsule3d::new(0.32, 0.42)
            .mesh()
            .latitudes(16)
            .longitudes(24),
    );
    let crate_mesh = meshes.add(Sphere::new(0.68).mesh().uv(28, 20));

    let assets = BattleRenderAssets {
        unit_body_mesh,
        unit_belly_mesh,
        unit_beak_mesh,
        unit_eye_mesh,
        enemy_sphere_mesh,
        enemy_cube_mesh,
        crate_mesh,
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

    // Build sleek smooth PBR battle deck & glowing terminal lane rails.
    let lane_width = config.lane_half_width * 2.0;
    let lane_len = (config.player_z - config.enemy_base_z) + 6.0;
    let lane_center_z = (config.player_z + config.enemy_base_z) * 0.5;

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
    let danger_line_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.30, 0.24),
        emissive: LinearRgba::rgb(2.2, 0.35, 0.25),
        perceptual_roughness: 0.25,
        ..default()
    });

    // Main smooth floor deck.
    commands.spawn((
        BattleSceneVisual,
        Mesh3d(meshes.add(Cuboid::new(lane_width + 0.8, 0.4, lane_len))),
        MeshMaterial3d(deck_mat),
        Transform::from_xyz(0.0, -0.2, lane_center_z),
    ));

    // Left & right glowing cyber-Linux rails.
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

    // Kernel Panic defense line near the bottom of the lane.
    commands.spawn((
        BattleSceneVisual,
        Mesh3d(meshes.add(Cuboid::new(lane_width, 0.06, 0.22))),
        MeshMaterial3d(danger_line_mat),
        Transform::from_xyz(0.0, 0.03, config.player_z - 0.1),
    ));

    // Spawn the Player's Package Manager Launcher with Cute Tux Hero + Partner mascot!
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
            // Smooth rounded launcher chassis.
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
            // Smooth twin-ring barrel pointing up the lane (-Z).
            parent.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.32, 1.15).mesh().resolution(28))),
                MeshMaterial3d(barrel_mat),
                Transform::from_xyz(0.0, 0.18, -0.75)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            ));
            // Cute Tux Hero perched proudly on top of the launcher!
            spawn_cute_tux_parts(parent, &assets, Vec3::new(0.0, 0.88, 0.15), 1.35, true);
            // Cute Partner mascot (Ferris-colored buddy) cheering right beside Tux!
            parent.spawn((
                Mesh3d(assets.unit_body_mesh.clone()),
                MeshMaterial3d(assets.mat_ferris.clone()),
                Transform::from_xyz(0.95, 0.42, 0.35).with_scale(Vec3::new(1.05, 0.78, 0.95)),
            ));
        });

    commands.insert_resource(assets);
}

fn spawn_cute_tux_parts(
    parent: &mut ChildSpawnerCommands,
    assets: &BattleRenderAssets,
    offset: Vec3,
    scale: f32,
    include_scarf: bool,
) {
    // Plump smooth glossy penguin body.
    parent.spawn((
        Mesh3d(assets.unit_body_mesh.clone()),
        MeshMaterial3d(assets.mat_tux_dark.clone()),
        Transform::from_translation(offset).with_scale(Vec3::new(1.0, 1.18, 0.95) * scale),
    ));
    // Soft white belly.
    parent.spawn((
        Mesh3d(assets.unit_belly_mesh.clone()),
        MeshMaterial3d(assets.mat_tux_belly.clone()),
        Transform::from_translation(offset + Vec3::new(0.0, -0.04, -0.14) * scale)
            .with_scale(Vec3::new(0.92, 1.08, 0.78) * scale),
    ));
    // Cute orange beak.
    parent.spawn((
        Mesh3d(assets.unit_beak_mesh.clone()),
        MeshMaterial3d(assets.mat_tux_beak.clone()),
        Transform::from_translation(offset + Vec3::new(0.0, 0.14, -0.34) * scale)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::splat(scale)),
    ));
    // Expressive glossy eyes.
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
}

/// Attaches smooth PBR 3D meshes to newly spawned `SwarmUnit`, `Gate`, `LaneObstacle`,
/// `PowerUpCrate`, and `EnemyBase` entities from `tuxfighter_sim`.
#[allow(clippy::too_many_arguments)]
pub fn attach_sim_visuals(
    mut commands: Commands,
    assets: Res<BattleRenderAssets>,
    loadout: Res<HeroLoadout>,
    mut meshes: ResMut<Assets<Mesh>>,
    new_units: Query<(Entity, &SwarmUnit, &SimPosition), Without<UnitVisualAttached>>,
    new_gates: Query<(Entity, &Gate, &SimPosition), Without<GateVisualAttached>>,
    new_obstacles: Query<(Entity, &LaneObstacle, &SimPosition), Without<ObstacleVisualAttached>>,
    new_crates: Query<(Entity, &PowerUpCrate, &SimPosition), Without<CrateVisualAttached>>,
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
                        spawn_cute_tux_parts(parent, &assets, Vec3::ZERO, 1.0, unit.hardened);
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

/// Keeps gate pane material in sync when *Open Canvas* repaints red gates green or *Plasma Surge*
/// cleanses an *XZ Backdoor* Trojan gate.
pub fn sync_gate_materials(
    assets: Res<BattleRenderAssets>,
    loadout: Res<HeroLoadout>,
    gates_q: Query<(&Gate, &Children)>,
    mut pane_q: Query<&mut MeshMaterial3d<StandardMaterial>, With<GatePaneVisual>>,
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
}
