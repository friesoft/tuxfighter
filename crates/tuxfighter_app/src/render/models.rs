use bevy::prelude::*;
use tuxfighter_sim::seasons::SeasonId;

use super::assets::BattleRenderAssets;

pub(crate) fn spawn_seasonal_tux_hat(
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

/// Sculpted cute 3D Ferris crab with glossy rounded shell, raised stalked eyes, and twin pincers.
pub(crate) fn spawn_cute_ferris_parts(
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
