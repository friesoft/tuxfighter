use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use tuxfighter_sim::components::{SwarmUnit, Team, UnitKind};

use super::animations::GltfScenePending;
use super::assets::{BattleRenderAssets, RotatingOrnament};
use super::gltf_assets::GltfModelLibrary;

#[derive(Component)]
pub struct ShowroomStageRoot;

#[derive(Component)]
pub struct ShowroomModelRoot;

/// Records newly spawned enemies into `SaveProfile::encountered_enemies` and manages the live 3D
/// Enemy Showroom turntable stage at `Vec3::new(62.0, 0.0, 0.0)`.
#[allow(clippy::too_many_arguments)]
pub fn sync_enemy_showroom_stage(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    assets: Res<BattleRenderAssets>,
    gltf_lib: Res<GltfModelLibrary>,
    mut profile: ResMut<crate::save::SaveProfile>,
    mut showroom: ResMut<crate::ui::ShowroomModal>,
    new_enemies_q: Query<&SwarmUnit, Added<SwarmUnit>>,
    mut stage_q: Query<&mut Visibility, With<ShowroomStageRoot>>,
    mut model_q: Query<(Entity, &mut Transform, Option<&Children>), With<ShowroomModelRoot>>,
    mut last_displayed: Local<Option<(UnitKind, bool)>>,
) {
    // 1. Automatically discover every Enemy & Stage Boss as soon as the player encounters them!
    let mut newly_recorded = false;
    for unit in &new_enemies_q {
        if unit.team == Team::Enemy && profile.record_enemy_encounter(unit.kind) {
            newly_recorded = true;
        }
    }
    if newly_recorded {
        crate::save::save_profile(&profile);
    }

    // 2. Lazily spawn the glowing 3D Showroom pedestal + studio lighting once off to the side.
    if stage_q.is_empty() {
        let origin = Vec3::new(62.0, 0.0, 0.0);
        commands
            .spawn((
                ShowroomStageRoot,
                Transform::from_translation(origin),
                Visibility::Hidden,
            ))
            .with_children(|stage| {
                stage.spawn((
                    GltfScenePending {
                        gltf: gltf_lib.world_showroom_pedestal.clone(),
                        scale: Vec3::splat(1.15),
                        offset: Vec3::ZERO,
                        initial_clip: "",
                        initial_speed: 1.0,
                    },
                    Transform::default(),
                    Visibility::default(),
                ));
                stage.spawn((
                    NotShadowCaster,
                    RotatingOrnament { speed: 0.9 },
                    Mesh3d(assets.crate_ring_mesh.clone()),
                    MeshMaterial3d(assets.mat_tux_scarf.clone()),
                    Transform::from_xyz(0.0, -0.02, 0.0)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::splat(2.55)),
                ));
                stage.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.96, 0.92),
                        intensity: 720_000.0,
                        range: 28.0,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(2.8, 5.4, 5.2),
                ));
                stage.spawn((
                    PointLight {
                        color: Color::srgb(0.28, 0.84, 1.0),
                        intensity: 500_000.0,
                        range: 24.0,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(-3.8, 3.2, -3.5),
                ));
                stage.spawn((
                    PointLight {
                        color: Color::srgb(0.95, 0.30, 0.86),
                        intensity: 380_000.0,
                        range: 22.0,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(3.4, 2.8, -4.2),
                ));
                stage.spawn((
                    ShowroomModelRoot,
                    Transform::from_xyz(0.0, 0.02, 0.0),
                    Visibility::default(),
                ));
            });
        return;
    }

    if let Ok(mut vis) = stage_q.single_mut() {
        *vis = if showroom.open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    if !showroom.open {
        return;
    }

    let dt = time.delta_secs();
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        showroom.yaw -= dt * 2.2;
        showroom.yaw_velocity = 0.0;
        showroom.auto_spin = false;
    } else if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        showroom.yaw += dt * 2.2;
        showroom.yaw_velocity = 0.0;
        showroom.auto_spin = false;
    } else if !showroom.dragging {
        if showroom.yaw_velocity.abs() > 0.01 {
            showroom.yaw += showroom.yaw_velocity * dt;
            showroom.yaw_velocity *= (-5.5 * dt).exp();
        } else if showroom.auto_spin {
            showroom.yaw += dt * 0.68;
        }
    }
    showroom.pitch = showroom.pitch.clamp(-0.21, 0.38);

    let idx = showroom
        .selected_index
        .min(crate::save::SHOWROOM_ENEMIES.len().saturating_sub(1));
    let kind = crate::save::SHOWROOM_ENEMIES[idx];
    let unlocked = profile.has_encountered_enemy(kind);
    let info = crate::save::enemy_showroom_info(kind);

    if let Ok((model_entity, mut tf, children)) = model_q.single_mut() {
        tf.translation.y = 0.02;
        tf.rotation = Quat::from_rotation_y(std::f32::consts::PI + showroom.yaw)
            * Quat::from_rotation_x(showroom.pitch);
        tf.scale = Vec3::splat(if unlocked { info.showroom_scale } else { 1.15 });

        if *last_displayed != Some((kind, unlocked)) {
            *last_displayed = Some((kind, unlocked));
            if let Some(kids) = children {
                for child in kids.iter() {
                    commands.entity(child).despawn();
                }
            }
            commands.entity(model_entity).with_children(|p| {
                if unlocked {
                    p.spawn((
                        GltfScenePending {
                            gltf: gltf_lib.enemy_handle(kind),
                            scale: Vec3::ONE,
                            offset: Vec3::ZERO,
                            initial_clip: "Move",
                            initial_speed: 1.0,
                        },
                        Transform::default(),
                        Visibility::default(),
                    ));
                } else {
                    p.spawn((
                        Mesh3d(assets.enemy_sphere_mesh.clone()),
                        MeshMaterial3d(assets.mat_tux_dark.clone()),
                        Transform::from_xyz(0.0, 0.85, 0.0).with_scale(Vec3::new(1.1, 1.35, 1.1)),
                    ));
                    p.spawn((
                        NotShadowCaster,
                        RotatingOrnament { speed: 2.2 },
                        Mesh3d(assets.halo_torus_mesh.clone()),
                        MeshMaterial3d(assets.mat_tux_scarf.clone()),
                        Transform::from_xyz(0.0, 0.85, 0.0)
                            .with_rotation(Quat::from_rotation_x(0.65))
                            .with_scale(Vec3::splat(1.35)),
                    ));
                }
            });
        }
    }
}
