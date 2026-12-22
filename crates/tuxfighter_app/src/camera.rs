use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResized};
use tuxfighter_sim::components::SimConfig;

use crate::settings::{DisplayLayoutInfo, FoldPosture};

#[derive(Component)]
pub struct MainBattleCamera;

pub fn spawn_battle_camera(mut commands: Commands) {
    commands.spawn((
        MainBattleCamera,
        Camera3d::default(),
        Camera {
            clear_color: ClearColorConfig::Custom(Color::srgb(0.04, 0.06, 0.11)),
            ..default()
        },
        Bloom {
            intensity: 0.18,
            ..Bloom::NATURAL
        },
        Projection::Perspective(PerspectiveProjection {
            fov: 44.0_f32.to_radians(),
            near: 0.2,
            far: 200.0,
            ..default()
        }),
        Transform::from_xyz(0.0, 26.0, 27.0).looking_at(Vec3::new(0.0, 0.0, -0.5), Vec3::Y),
    ));

    // Smooth PBR 3-point lighting (key directional light + cool fill + warm rim).
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.98, 0.94),
            illuminance: 12_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(12.0, 28.0, 18.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        PointLight {
            color: Color::srgb(0.28, 0.72, 1.0),
            intensity: 600_000.0,
            range: 55.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-12.0, 12.0, 6.0),
    ));

    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.45, 0.30),
            intensity: 450_000.0,
            range: 55.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(10.0, 10.0, -16.0),
    ));
}

/// Continuously adapts camera distance and framing across portrait phones, narrow foldable cover
/// screens (21:9), unfolded square displays (1:1 / 6:5), landscape desktop/tablets, and
/// half-opened tabletop posture without ever clipping the lane edges.
pub fn update_adaptive_camera(
    config: Res<SimConfig>,
    mut layout: ResMut<DisplayLayoutInfo>,
    mut resize_events: MessageReader<WindowResized>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    mut cam_q: Query<(&mut Transform, &Projection), With<MainBattleCamera>>,
) {
    let mut dirty = layout.is_changed();
    for ev in resize_events.read() {
        if ev.width > 1.0 && ev.height > 1.0 {
            layout.width = ev.width;
            layout.height = ev.height;
            layout.aspect = ev.width / ev.height;
            dirty = true;
        }
    }

    if !dirty && let Ok(window) = window_q.single() {
        let w = window.width().max(1.0);
        let h = window.height().max(1.0);
        if (w - layout.width).abs() > 1.0 || (h - layout.height).abs() > 1.0 {
            layout.width = w;
            layout.height = h;
            layout.aspect = w / h;
            dirty = true;
        }
    }

    if !dirty {
        return;
    }

    let Ok((mut transform, projection)) = cam_q.single_mut() else {
        return;
    };
    let fov_y = match projection {
        Projection::Perspective(p) => p.fov,
        _ => 44.0_f32.to_radians(),
    };

    let aspect = layout.aspect.clamp(0.35, 3.5);
    let tan_half_y = (fov_y * 0.5).tan();
    let tan_half_x = tan_half_y * aspect;

    // Require full lane width + margin AND full battle depth to fit comfortably.
    let needed_half_width = config.lane_half_width + 1.45;
    let lane_depth = (config.player_z - config.enemy_base_z) + 5.5;

    let dist_for_width = needed_half_width / tan_half_x;
    let dist_for_depth = (lane_depth * 0.44) / tan_half_y;
    let dist = dist_for_width.max(dist_for_depth).clamp(24.0, 62.0);

    // Slightly steeper pitch in narrow portrait/cover screens; sleek angled view in landscape.
    let pitch_deg: f32 = if aspect < 0.75 {
        56.0
    } else if aspect < 1.15 {
        53.0
    } else {
        49.0
    };
    let pitch = pitch_deg.to_radians();

    // In foldable Tabletop (half-opened horizontal crease) posture, shift focus slightly downward
    // so the action sits cleanly in the upper screen half above the hinge!
    let target_z = match layout.posture {
        FoldPosture::Tabletop => 2.5,
        _ => -0.8,
    };
    let target = Vec3::new(0.0, 0.0, target_z);
    let eye = Vec3::new(0.0, dist * pitch.sin(), target_z + dist * pitch.cos());

    *transform = Transform::from_translation(eye).looking_at(target, Vec3::Y);
}
