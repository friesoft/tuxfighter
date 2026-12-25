use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use tuxfighter_sim::components::{BossKind, UnitKind};
use tuxfighter_sim::seasons::SeasonId;

use super::assets::{
    BattleRenderAssets, EnemyLimb, RotatingOrnament, TuxFlipper, TuxFoot, UnitHpFillVisual,
};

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

/// Sculpted iconic 3D Cute Tux penguin: plump pear-shaped dark torso with tail tuft, wide glossy
/// white front-and-side belly, round head with big close-set vertical white oval Tux eyes + glossy
/// pupils + catchlights, wide sculpted golden-orange upper/lower bill, animated flapping flippers,
/// and huge iconic bright-orange webbed penguin feet!
pub(crate) fn spawn_cute_tux_parts(
    parent: &mut ChildSpawnerCommands,
    assets: &BattleRenderAssets,
    offset: Vec3,
    scale: f32,
    hardened: bool,
    season: SeasonId,
    anim_phase: f32,
) {
    // Grounded contact shadow disc so Tux stays crisply anchored even on Low/Medium mobile quality.
    parent.spawn((
        NotShadowCaster,
        Mesh3d(assets.shadow_disc_mesh.clone()),
        MeshMaterial3d(assets.mat_contact_shadow.clone()),
        Transform::from_translation(offset + Vec3::new(0.0, -0.34, 0.0) * scale)
            .with_scale(Vec3::splat(scale)),
    ));
    // Plump pear-shaped black penguin body.
    parent.spawn((
        Mesh3d(assets.unit_body_mesh.clone()),
        MeshMaterial3d(assets.mat_tux_dark.clone()),
        Transform::from_translation(offset + Vec3::new(0.0, -0.02, 0.02) * scale)
            .with_scale(Vec3::new(1.08, 1.14, 0.98) * scale),
    ));
    // Stylized Hero Scarf collar (unlockable colors earned via Stage Stars!).
    parent.spawn((
        Mesh3d(assets.halo_torus_mesh.clone()),
        MeshMaterial3d(assets.mat_tux_scarf.clone()),
        Transform::from_translation(offset + Vec3::new(0.0, 0.24, -0.01) * scale)
            .with_scale(Vec3::new(0.60, 0.85, 0.58) * scale),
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

/// Shared 3D model builder for all Enemy & Stage Boss archetypes (used both on the live 3D
/// battlefield and on the rotating 3D Enemy Showroom turntable!).
pub(crate) fn spawn_enemy_model_parts(
    parent: &mut ChildSpawnerCommands,
    assets: &BattleRenderAssets,
    kind: UnitKind,
    anim_phase: f32,
    include_hp_bar: bool,
) {
    match kind {
        UnitKind::Root2ShellElite => {
            parent.spawn((
                Mesh3d(assets.unit_body_mesh.clone()),
                MeshMaterial3d(assets.mat_monolith.clone()),
                Transform::from_xyz(0.0, 0.14, 0.0).with_scale(Vec3::new(0.95, 1.48, 0.90)),
            ));
            parent.spawn((
                Mesh3d(assets.unit_head_mesh.clone()),
                MeshMaterial3d(assets.mat_tux_dark.clone()),
                Transform::from_xyz(0.0, 0.56, -0.04).with_scale(Vec3::new(1.12, 1.15, 1.10)),
            ));
            for side in [-1.0_f32, 1.0] {
                parent.spawn((
                    Mesh3d(assets.unit_eye_mesh.clone()),
                    MeshMaterial3d(assets.mat_enemy_root2shell.clone()),
                    Transform::from_xyz(side * 0.11, 0.58, -0.28)
                        .with_scale(Vec3::new(1.35, 0.72, 0.95)),
                ));
                parent.spawn((
                    Mesh3d(assets.hat_cone_mesh.clone()),
                    MeshMaterial3d(assets.mat_enemy_root2shell.clone()),
                    Transform::from_xyz(side * 0.62, 0.34, 0.08)
                        .with_rotation(Quat::from_rotation_z(-side * 0.78))
                        .with_scale(Vec3::new(0.68, 1.65, 0.55)),
                ));
            }
            parent.spawn((
                NotShadowCaster,
                RotatingOrnament { speed: 3.8 },
                Mesh3d(assets.halo_torus_mesh.clone()),
                MeshMaterial3d(assets.mat_enemy_root2shell.clone()),
                Transform::from_xyz(0.0, 0.18, 0.0)
                    .with_rotation(Quat::from_rotation_x(0.55))
                    .with_scale(Vec3::splat(1.38)),
            ));
        }
        UnitKind::DirtyWrapUnpriv | UnitKind::DirtyWrapRoot => {
            parent.spawn((
                Mesh3d(assets.enemy_sphere_mesh.clone()),
                MeshMaterial3d(assets.mat_enemy_dirty_wrap.clone()),
                Transform::from_xyz(0.0, 0.14, 0.0).with_scale(Vec3::new(1.02, 0.95, 1.02)),
            ));
            parent.spawn((
                Mesh3d(assets.halo_torus_mesh.clone()),
                MeshMaterial3d(assets.mat_monolith.clone()),
                Transform::from_xyz(0.0, 0.02, 0.0).with_scale(Vec3::splat(0.92)),
            ));
            parent.spawn((
                Mesh3d(assets.unit_eye_mesh.clone()),
                MeshMaterial3d(assets.mat_tux_dark.clone()),
                Transform::from_xyz(0.0, 0.22, -0.34).with_scale(Vec3::new(2.2, 1.35, 0.85)),
            ));
            parent.spawn((
                Mesh3d(assets.unit_pupil_mesh.clone()),
                MeshMaterial3d(assets.mat_enemy_visor.clone()),
                Transform::from_xyz(0.0, 0.22, -0.39).with_scale(Vec3::splat(1.85)),
            ));
            for side in [-1.0_f32, 1.0] {
                parent.spawn((
                    EnemyLimb {
                        side,
                        base_z: 0.0,
                        phase: anim_phase,
                    },
                    Mesh3d(assets.unit_flipper_mesh.clone()),
                    MeshMaterial3d(assets.mat_monolith.clone()),
                    Transform::from_xyz(side * 0.26, -0.24, 0.0)
                        .with_rotation(Quat::from_rotation_z(side * 0.22))
                        .with_scale(Vec3::splat(1.05)),
                ));
                if kind == UnitKind::DirtyWrapRoot {
                    parent.spawn((
                        Mesh3d(assets.hat_cone_mesh.clone()),
                        MeshMaterial3d(assets.mat_monolith.clone()),
                        Transform::from_xyz(side * 0.44, 0.42, 0.0)
                            .with_rotation(Quat::from_rotation_z(-side * 0.48))
                            .with_scale(Vec3::new(0.65, 1.15, 0.65)),
                    ));
                }
            }
            if kind == UnitKind::DirtyWrapRoot {
                parent.spawn((
                    NotShadowCaster,
                    RotatingOrnament { speed: 2.6 },
                    Mesh3d(assets.halo_torus_mesh.clone()),
                    MeshMaterial3d(assets.mat_hardened_halo.clone()),
                    Transform::from_xyz(0.0, 0.66, 0.0).with_scale(Vec3::splat(0.88)),
                ));
            }
        }
        UnitKind::UafEcho => {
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
            parent.spawn((
                Mesh3d(assets.unit_body_mesh.clone()),
                MeshMaterial3d(assets.mat_enemy_lock.clone()),
                Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::new(1.18, 1.08, 0.96)),
            ));
            parent.spawn((
                Mesh3d(assets.halo_torus_mesh.clone()),
                MeshMaterial3d(assets.mat_hardened_halo.clone()),
                Transform::from_xyz(0.0, -0.02, 0.0).with_scale(Vec3::splat(0.98)),
            ));
            parent.spawn((
                Mesh3d(assets.enemy_shackle_mesh.clone()),
                MeshMaterial3d(assets.mat_gate_frame.clone()),
                Transform::from_xyz(0.0, 0.56, 0.0)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::splat(1.18)),
            ));
            parent.spawn((
                Mesh3d(assets.enemy_visor_mesh.clone()),
                MeshMaterial3d(assets.mat_tux_dark.clone()),
                Transform::from_xyz(0.0, 0.16, -0.32).with_scale(Vec3::new(0.88, 1.15, 0.65)),
            ));
            parent.spawn((
                Mesh3d(assets.unit_eye_mesh.clone()),
                MeshMaterial3d(assets.mat_enemy_visor.clone()),
                Transform::from_xyz(0.0, 0.17, -0.39).with_scale(Vec3::new(1.25, 1.65, 0.85)),
            ));
            for side in [-1.0_f32, 1.0] {
                parent.spawn((
                    Mesh3d(assets.unit_flipper_mesh.clone()),
                    MeshMaterial3d(assets.mat_gate_frame.clone()),
                    Transform::from_xyz(side * 0.46, 0.10, -0.06)
                        .with_rotation(Quat::from_rotation_z(side * 0.42))
                        .with_scale(Vec3::new(1.25, 1.15, 1.15)),
                ));
                parent.spawn((
                    EnemyLimb {
                        side,
                        base_z: 0.0,
                        phase: anim_phase,
                    },
                    Mesh3d(assets.unit_flipper_mesh.clone()),
                    MeshMaterial3d(assets.mat_monolith.clone()),
                    Transform::from_xyz(side * 0.21, -0.32, 0.0)
                        .with_scale(Vec3::new(1.18, 1.12, 1.18)),
                ));
            }
        }
        UnitKind::KernelOgre => {
            parent.spawn((
                Mesh3d(assets.unit_body_mesh.clone()),
                MeshMaterial3d(assets.mat_monolith.clone()),
                Transform::from_xyz(0.0, 0.20, 0.0).with_scale(Vec3::new(1.52, 1.48, 1.24)),
            ));
            parent.spawn((
                Mesh3d(assets.enemy_sphere_mesh.clone()),
                MeshMaterial3d(assets.mat_monolith_core.clone()),
                Transform::from_xyz(0.0, 0.18, -0.38).with_scale(Vec3::new(0.55, 0.55, 0.35)),
            ));
            parent.spawn((
                Mesh3d(assets.unit_head_mesh.clone()),
                MeshMaterial3d(assets.mat_tux_dark.clone()),
                Transform::from_xyz(0.0, 0.72, -0.06).with_scale(Vec3::new(1.38, 1.18, 1.22)),
            ));
            for side in [-1.0_f32, 1.0] {
                parent.spawn((
                    Mesh3d(assets.unit_eye_mesh.clone()),
                    MeshMaterial3d(assets.mat_enemy_visor.clone()),
                    Transform::from_xyz(side * 0.15, 0.74, -0.36)
                        .with_rotation(Quat::from_rotation_z(-side * 0.25))
                        .with_scale(Vec3::new(1.65, 0.75, 0.90)),
                ));
                parent.spawn((
                    Mesh3d(assets.hat_cone_mesh.clone()),
                    MeshMaterial3d(assets.mat_enemy_drone.clone()),
                    Transform::from_xyz(side * 0.36, 1.08, -0.04)
                        .with_rotation(Quat::from_rotation_z(-side * 0.42))
                        .with_scale(Vec3::new(0.68, 1.18, 0.68)),
                ));
                parent.spawn((
                    Mesh3d(assets.enemy_sphere_mesh.clone()),
                    MeshMaterial3d(assets.mat_enemy_drone.clone()),
                    Transform::from_xyz(side * 0.66, 0.48, 0.0)
                        .with_scale(Vec3::new(0.88, 0.78, 0.92)),
                ));
                parent.spawn((
                    Mesh3d(assets.unit_flipper_mesh.clone()),
                    MeshMaterial3d(assets.mat_gate_frame.clone()),
                    Transform::from_xyz(side * 0.72, 0.22, -0.28)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(1.35, 1.45, 1.35)),
                ));
                parent.spawn((
                    EnemyLimb {
                        side,
                        base_z: 0.0,
                        phase: anim_phase,
                    },
                    Mesh3d(assets.unit_flipper_mesh.clone()),
                    MeshMaterial3d(assets.mat_monolith.clone()),
                    Transform::from_xyz(side * 0.32, -0.38, 0.0)
                        .with_scale(Vec3::new(1.55, 1.45, 1.55)),
                ));
            }
            if include_hp_bar {
                parent.spawn((
                    NotShadowCaster,
                    Mesh3d(assets.unit_hp_bg_mesh.clone()),
                    MeshMaterial3d(assets.mat_hp_bg.clone()),
                    Transform::from_xyz(0.0, 1.52, 0.0),
                ));
                parent.spawn((
                    NotShadowCaster,
                    UnitHpFillVisual { half_width: 0.71 },
                    Mesh3d(assets.unit_hp_fill_mesh.clone()),
                    MeshMaterial3d(assets.mat_hp_fill.clone()),
                    Transform::from_xyz(0.0, 1.52, -0.03),
                ));
            }
        }
        UnitKind::Boss(boss_kind) => {
            match boss_kind {
                BossKind::SpiderMech => {
                    parent.spawn((
                        Mesh3d(assets.enemy_sphere_mesh.clone()),
                        MeshMaterial3d(assets.mat_monolith.clone()),
                        Transform::from_xyz(0.0, 0.32, 0.0).with_scale(Vec3::new(2.15, 1.15, 1.95)),
                    ));
                    parent.spawn((
                        Mesh3d(assets.enemy_sphere_mesh.clone()),
                        MeshMaterial3d(assets.mat_enemy_drone.clone()),
                        Transform::from_xyz(0.0, 0.72, -0.05)
                            .with_scale(Vec3::new(1.42, 1.05, 1.32)),
                    ));
                    parent.spawn((
                        Mesh3d(assets.unit_eye_mesh.clone()),
                        MeshMaterial3d(assets.mat_monolith_core.clone()),
                        Transform::from_xyz(0.0, 0.70, -0.52).with_scale(Vec3::new(3.6, 2.2, 1.6)),
                    ));
                    for sx in [-1.0_f32, 1.0] {
                        for sz in [-0.45_f32, 0.45] {
                            parent.spawn((
                                EnemyLimb {
                                    side: sx * sz.signum(),
                                    base_z: sz,
                                    phase: anim_phase,
                                },
                                Mesh3d(assets.unit_flipper_mesh.clone()),
                                MeshMaterial3d(assets.mat_enemy_drone.clone()),
                                Transform::from_xyz(sx * 0.84, -0.02, sz)
                                    .with_rotation(Quat::from_rotation_z(-sx * 0.62))
                                    .with_scale(Vec3::new(1.55, 2.15, 1.55)),
                            ));
                        }
                        parent.spawn((
                            Mesh3d(assets.unit_flipper_mesh.clone()),
                            MeshMaterial3d(assets.mat_gate_frame.clone()),
                            Transform::from_xyz(sx * 0.86, 0.58, -0.28)
                                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                                .with_scale(Vec3::new(1.75, 1.85, 1.75)),
                        ));
                    }
                    parent.spawn((
                        NotShadowCaster,
                        RotatingOrnament { speed: 2.6 },
                        Mesh3d(assets.crate_ring_mesh.clone()),
                        MeshMaterial3d(assets.mat_enemy_visor.clone()),
                        Transform::from_xyz(0.0, 1.14, 0.0).with_scale(Vec3::splat(0.78)),
                    ));
                }
                BossKind::DrmTitan => {
                    parent.spawn((
                        Mesh3d(assets.unit_body_mesh.clone()),
                        MeshMaterial3d(assets.mat_enemy_lock.clone()),
                        Transform::from_xyz(0.0, 0.32, 0.0).with_scale(Vec3::new(2.15, 1.92, 1.65)),
                    ));
                    parent.spawn((
                        RotatingOrnament { speed: 1.5 },
                        Mesh3d(assets.enemy_shackle_mesh.clone()),
                        MeshMaterial3d(assets.mat_gate_frame.clone()),
                        Transform::from_xyz(0.0, 1.12, 0.0)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::splat(2.15)),
                    ));
                    parent.spawn((
                        Mesh3d(assets.enemy_sphere_mesh.clone()),
                        MeshMaterial3d(assets.mat_monolith_core.clone()),
                        Transform::from_xyz(0.0, 0.36, -0.46).with_scale(Vec3::splat(0.78)),
                    ));
                    for side in [-1.0_f32, 1.0] {
                        parent.spawn((
                            Mesh3d(assets.enemy_sphere_mesh.clone()),
                            MeshMaterial3d(assets.mat_hardened_halo.clone()),
                            Transform::from_xyz(side * 0.94, 0.24, -0.22)
                                .with_scale(Vec3::new(0.85, 0.95, 1.05)),
                        ));
                        parent.spawn((
                            EnemyLimb {
                                side,
                                base_z: 0.0,
                                phase: anim_phase,
                            },
                            Mesh3d(assets.unit_flipper_mesh.clone()),
                            MeshMaterial3d(assets.mat_monolith.clone()),
                            Transform::from_xyz(side * 0.38, -0.34, 0.0)
                                .with_scale(Vec3::splat(1.6)),
                        ));
                    }
                }
                BossKind::Root2ShellOverlord => {
                    parent.spawn((
                        Mesh3d(assets.unit_body_mesh.clone()),
                        MeshMaterial3d(assets.mat_monolith.clone()),
                        Transform::from_xyz(0.0, 0.36, 0.0).with_scale(Vec3::new(1.55, 2.05, 1.35)),
                    ));
                    parent.spawn((
                        Mesh3d(assets.enemy_visor_mesh.clone()),
                        MeshMaterial3d(assets.mat_enemy_root2shell.clone()),
                        Transform::from_xyz(0.0, 0.72, -0.46)
                            .with_scale(Vec3::new(1.60, 1.55, 0.95)),
                    ));
                    for side in [-1.0_f32, 1.0] {
                        parent.spawn((
                            Mesh3d(assets.hat_cone_mesh.clone()),
                            MeshMaterial3d(assets.mat_enemy_root2shell.clone()),
                            Transform::from_xyz(side * 1.02, 0.64, 0.08)
                                .with_rotation(Quat::from_rotation_z(-side * 0.88))
                                .with_scale(Vec3::new(0.95, 2.40, 0.65)),
                        ));
                        parent.spawn((
                            Mesh3d(assets.hat_cone_mesh.clone()),
                            MeshMaterial3d(assets.mat_enemy_visor.clone()),
                            Transform::from_xyz(side * 0.64, 0.14, -0.18)
                                .with_rotation(Quat::from_rotation_z(-side * 0.45))
                                .with_scale(Vec3::new(0.58, 1.48, 0.58)),
                        ));
                    }
                    parent.spawn((
                        NotShadowCaster,
                        RotatingOrnament { speed: 3.2 },
                        Mesh3d(assets.crate_ring_mesh.clone()),
                        MeshMaterial3d(assets.mat_enemy_root2shell.clone()),
                        Transform::from_xyz(0.0, 0.45, 0.0)
                            .with_rotation(Quat::from_rotation_x(0.55))
                            .with_scale(Vec3::splat(1.28)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        RotatingOrnament { speed: -2.4 },
                        Mesh3d(assets.crate_ring_mesh.clone()),
                        MeshMaterial3d(assets.mat_enemy_visor.clone()),
                        Transform::from_xyz(0.0, 0.45, 0.0)
                            .with_rotation(Quat::from_rotation_z(0.65))
                            .with_scale(Vec3::splat(1.10)),
                    ));
                }
            }
            if include_hp_bar {
                parent.spawn((
                    NotShadowCaster,
                    Mesh3d(assets.unit_hp_bg_mesh.clone()),
                    MeshMaterial3d(assets.mat_hp_bg.clone()),
                    Transform::from_xyz(0.0, 1.76, 0.0).with_scale(Vec3::new(1.45, 1.35, 1.0)),
                ));
                parent.spawn((
                    NotShadowCaster,
                    UnitHpFillVisual { half_width: 1.03 },
                    Mesh3d(assets.unit_hp_fill_mesh.clone()),
                    MeshMaterial3d(assets.mat_hp_fill.clone()),
                    Transform::from_xyz(0.0, 1.76, -0.04).with_scale(Vec3::new(1.45, 1.35, 1.0)),
                ));
            }
        }
        UnitKind::BloatwareCube => {
            parent.spawn((
                Mesh3d(assets.unit_body_mesh.clone()),
                MeshMaterial3d(assets.mat_monolith.clone()),
                Transform::from_xyz(0.0, 0.14, 0.0).with_scale(Vec3::new(1.38, 1.24, 1.18)),
            ));
            parent.spawn((
                Mesh3d(assets.unit_head_mesh.clone()),
                MeshMaterial3d(assets.mat_enemy_drone.clone()),
                Transform::from_xyz(0.0, 0.56, -0.05).with_scale(Vec3::new(1.15, 0.78, 1.05)),
            ));
            parent.spawn((
                Mesh3d(assets.enemy_visor_mesh.clone()),
                MeshMaterial3d(assets.mat_enemy_visor.clone()),
                Transform::from_xyz(0.0, 0.56, -0.34).with_scale(Vec3::new(0.95, 0.72, 0.65)),
            ));
            parent.spawn((
                Mesh3d(assets.enemy_visor_mesh.clone()),
                MeshMaterial3d(assets.mat_monolith_core.clone()),
                Transform::from_xyz(0.0, 0.12, -0.40).with_scale(Vec3::new(0.88, 1.15, 0.62)),
            ));
            for side in [-1.0_f32, 1.0] {
                parent.spawn((
                    RotatingOrnament { speed: side * 5.2 },
                    Mesh3d(assets.halo_torus_mesh.clone()),
                    MeshMaterial3d(assets.mat_gate_frame.clone()),
                    Transform::from_xyz(side * 0.54, 0.34, 0.0)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::splat(0.55)),
                ));
                parent.spawn((
                    EnemyLimb {
                        side,
                        base_z: 0.0,
                        phase: anim_phase,
                    },
                    Mesh3d(assets.unit_flipper_mesh.clone()),
                    MeshMaterial3d(assets.mat_monolith.clone()),
                    Transform::from_xyz(side * 0.25, -0.34, 0.0)
                        .with_scale(Vec3::new(1.28, 1.18, 1.28)),
                ));
            }
        }
        _ => {
            parent.spawn((
                Mesh3d(assets.enemy_sphere_mesh.clone()),
                MeshMaterial3d(assets.mat_enemy_drone.clone()),
                Transform::from_xyz(0.0, 0.14, 0.0).with_scale(Vec3::new(0.98, 0.76, 1.24)),
            ));
            parent.spawn((
                Mesh3d(assets.unit_eye_mesh.clone()),
                MeshMaterial3d(assets.mat_gate_frame.clone()),
                Transform::from_xyz(0.0, 0.16, -0.42).with_scale(Vec3::new(2.25, 2.05, 0.95)),
            ));
            parent.spawn((
                Mesh3d(assets.unit_pupil_mesh.clone()),
                MeshMaterial3d(assets.mat_enemy_visor.clone()),
                Transform::from_xyz(0.0, 0.16, -0.47).with_scale(Vec3::splat(2.45)),
            ));
            for side in [-1.0_f32, 1.0] {
                parent.spawn((
                    Mesh3d(assets.unit_flipper_mesh.clone()),
                    MeshMaterial3d(assets.mat_monolith.clone()),
                    Transform::from_xyz(side * 0.44, 0.12, 0.04)
                        .with_rotation(Quat::from_rotation_z(side * 1.18))
                        .with_scale(Vec3::new(0.95, 1.55, 1.35)),
                ));
                parent.spawn((
                    Mesh3d(assets.unit_pupil_mesh.clone()),
                    MeshMaterial3d(assets.mat_enemy_visor.clone()),
                    Transform::from_xyz(side * 0.56, 0.10, 0.12).with_scale(Vec3::splat(1.75)),
                ));
            }
            parent.spawn((
                NotShadowCaster,
                RotatingOrnament { speed: 12.0 },
                Mesh3d(assets.enemy_visor_mesh.clone()),
                MeshMaterial3d(assets.mat_gate_frame.clone()),
                Transform::from_xyz(0.0, 0.48, 0.0).with_scale(Vec3::new(1.45, 0.25, 0.35)),
            ));
        }
    }
}
