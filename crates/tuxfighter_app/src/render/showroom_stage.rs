use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use tuxfighter_sim::components::{
    MatchStats, ShowcaseKind, ShowcasePause, SwarmUnit, Team, UnitKind, WeaponKind,
};

use super::animations::GltfScenePending;
use super::assets::{BattleRenderAssets, RotatingOrnament};
use super::gltf_assets::GltfModelLibrary;
use crate::ui::ShowroomMode;

#[derive(Component)]
pub struct ShowroomStageRoot;

#[derive(Component)]
pub struct ShowroomModelRoot;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StageDisplay {
    Enemy(UnitKind, bool),
    Weapon(WeaponKind),
}

/// Records newly spawned enemies into `SaveProfile::encountered_enemies` AND `MatchStats::stage_enemies`,
/// and manages the unified live 3D Showroom turntable stage at `Vec3::new(62.0, 0.0, 0.0)` for both
/// the Enemy Bestiary / Post-Stage Single-Enemy inspection and the live Weapon/Boss Showcase Popup!
#[allow(clippy::too_many_arguments)]
pub fn sync_enemy_showroom_stage(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    assets: Res<BattleRenderAssets>,
    gltf_lib: Res<GltfModelLibrary>,
    showcase: Res<ShowcasePause>,
    mut stats: ResMut<MatchStats>,
    mut profile: ResMut<crate::save::SaveProfile>,
    mut showroom: ResMut<crate::ui::ShowroomModal>,
    new_enemies_q: Query<&SwarmUnit, Added<SwarmUnit>>,
    mut stage_q: Query<&mut Visibility, With<ShowroomStageRoot>>,
    mut model_q: Query<(Entity, &mut Transform, Option<&Children>), With<ShowroomModelRoot>>,
    mut last_displayed: Local<Option<StageDisplay>>,
) {
    // 1. Automatically discover every Enemy & Stage Boss globally AND for the current stage mini showroom!
    let mut newly_recorded = false;
    for unit in &new_enemies_q {
        if unit.team == Team::Enemy {
            if !stats.stage_enemies.contains(&unit.kind) {
                stats.stage_enemies.push(unit.kind);
            }
            if profile.record_enemy_encounter(unit.kind) {
                newly_recorded = true;
            }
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

    let stage_active = showroom.open || showcase.active;
    if let Ok(mut vis) = stage_q.single_mut() {
        *vis = if stage_active {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    if !stage_active {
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
        } else if showroom.auto_spin || showcase.active {
            showroom.yaw += dt * 0.68;
        }
    }
    showroom.pitch = showroom.pitch.clamp(-0.21, 0.38);

    let desired = if showcase.active {
        match showcase.kind {
            Some(ShowcaseKind::Weapon(w)) => StageDisplay::Weapon(w),
            Some(ShowcaseKind::Boss(b)) => StageDisplay::Enemy(UnitKind::Boss(b), true),
            None => StageDisplay::Enemy(UnitKind::TelemetryDrone, true),
        }
    } else {
        match showroom.mode {
            ShowroomMode::WeaponShowcase(w) => StageDisplay::Weapon(w),
            ShowroomMode::SingleEnemy(kind) => StageDisplay::Enemy(kind, true),
            ShowroomMode::Bestiary => {
                let idx = showroom
                    .selected_index
                    .min(crate::save::SHOWROOM_ENEMIES.len().saturating_sub(1));
                let kind = crate::save::SHOWROOM_ENEMIES[idx];
                let unlocked = profile.has_encountered_enemy(kind);
                StageDisplay::Enemy(kind, unlocked)
            }
        }
    };

    if let Ok((model_entity, mut tf, children)) = model_q.single_mut() {
        let (target_scale, base_yaw, y_offset) = match desired {
            StageDisplay::Weapon(w) => {
                let winfo = crate::save::weapon_showroom_info(w);
                (winfo.showroom_scale, 0.35, 0.25)
            }
            StageDisplay::Enemy(kind, unlocked) => {
                let info = crate::save::enemy_showroom_info(kind);
                (
                    if unlocked { info.showroom_scale } else { 1.15 },
                    std::f32::consts::PI,
                    0.02,
                )
            }
        };
        tf.translation.y = y_offset;
        tf.rotation =
            Quat::from_rotation_y(base_yaw + showroom.yaw) * Quat::from_rotation_x(showroom.pitch);
        tf.scale = Vec3::splat(target_scale);

        if *last_displayed != Some(desired) {
            *last_displayed = Some(desired);
            if let Some(kids) = children {
                for child in kids.iter() {
                    commands.entity(child).despawn();
                }
            }
            commands
                .entity(model_entity)
                .with_children(|p| match desired {
                    StageDisplay::Weapon(w) => {
                        p.spawn((
                            GltfScenePending {
                                gltf: gltf_lib.weapon_handle(w),
                                scale: Vec3::ONE,
                                offset: Vec3::ZERO,
                                initial_clip: "Idle",
                                initial_speed: 1.0,
                            },
                            Transform::default(),
                            Visibility::default(),
                        ));
                    }
                    StageDisplay::Enemy(kind, true) => {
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
                    }
                    StageDisplay::Enemy(_, false) => {
                        p.spawn((
                            Mesh3d(assets.enemy_sphere_mesh.clone()),
                            MeshMaterial3d(assets.mat_tux_dark.clone()),
                            Transform::from_xyz(0.0, 0.85, 0.0)
                                .with_scale(Vec3::new(1.1, 1.35, 1.1)),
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
