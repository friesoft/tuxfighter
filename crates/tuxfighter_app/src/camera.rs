use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResized};
use tuxfighter_sim::components::SimConfig;

use crate::settings::{AppSettings, DisplayLayoutInfo, FoldPosture, GraphicsQuality};
use crate::vfx::CameraShake;

#[derive(Component)]
pub struct MainBattleCamera;

#[derive(Component)]
pub struct KeyDirectionalLight;

#[derive(Resource, Default)]
pub struct BaseCameraPose {
    pub eye: Vec3,
    pub target: Vec3,
}

pub fn spawn_battle_camera(mut commands: Commands) {
    let eye = Vec3::new(0.0, 26.0, 27.0);
    let target = Vec3::new(0.0, 0.0, -0.5);
    commands.insert_resource(BaseCameraPose { eye, target });

    // Bright studio ambient fill so Tux's dark feathers, metallic armor, and colors look vivid
    // on Android mobile GPUs, WebGPU, and Desktop alike.
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.84, 0.90, 1.0),
        brightness: 420.0,
        ..default()
    });

    let initial_sky = Color::srgb(0.05, 0.08, 0.16);
    commands.spawn((
        MainBattleCamera,
        Camera3d::default(),
        Camera {
            clear_color: ClearColorConfig::Custom(initial_sky),
            ..default()
        },
        DistanceFog {
            color: initial_sky,
            falloff: FogFalloff::Linear {
                start: 38.0,
                end: 94.0,
            },
            ..default()
        },
        Bloom {
            intensity: 0.22,
            ..Bloom::NATURAL
        },
        Projection::Perspective(PerspectiveProjection {
            fov: 44.0_f32.to_radians(),
            near: 0.2,
            far: 200.0,
            ..default()
        }),
        Transform::from_translation(eye).looking_at(target, Vec3::Y),
    ));

    // Warm sunlit key light casting soft shadows along the arena lane.
    commands.spawn((
        KeyDirectionalLight,
        DirectionalLight {
            color: Color::srgb(1.0, 0.97, 0.92),
            illuminance: 16_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(14.0, 32.0, 20.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Cool cyan left-front rim fill to sculpt Cute Tux silhouettes & metallic highlights.
    commands.spawn((
        PointLight {
            color: Color::srgb(0.32, 0.80, 1.0),
            intensity: 900_000.0,
            range: 65.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-12.0, 14.0, 10.0),
    ));

    // Warm magenta-crimson backlight behind the Enemy Monolith for strong dramatic contrast.
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.36, 0.48),
            intensity: 800_000.0,
            range: 65.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(10.0, 12.0, -18.0),
    ));
}

/// Applies scalable Graphics Quality Presets (shadows & bloom intensity) cleanly at runtime.
pub fn apply_graphics_quality(
    settings: Res<AppSettings>,
    mut light_q: Query<&mut DirectionalLight, With<KeyDirectionalLight>>,
    mut bloom_q: Query<&mut Bloom, With<MainBattleCamera>>,
) {
    if !settings.is_changed() {
        return;
    }
    let (shadows, bloom_intensity) = match settings.quality {
        GraphicsQuality::Low => (false, 0.0),
        GraphicsQuality::Medium => (false, 0.12),
        GraphicsQuality::High => (true, 0.18),
        GraphicsQuality::Ultra => (true, 0.26),
    };
    if let Ok(mut light) = light_q.single_mut() {
        light.shadow_maps_enabled = shadows;
    }
    if let Ok(mut bloom) = bloom_q.single_mut() {
        bloom.intensity = bloom_intensity;
    }
}

/// Continuously adapts camera distance and framing across portrait phones, narrow foldable cover
/// screens (21:9), unfolded square displays (1:1 / 6:5), landscape desktop/tablets, and
/// half-opened tabletop posture, then applies subtle damped camera shake.
#[allow(clippy::too_many_arguments)]
pub fn update_adaptive_camera(
    time: Res<Time>,
    config: Res<SimConfig>,
    shake: Res<CameraShake>,
    mut base_pose: ResMut<BaseCameraPose>,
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

    let Ok((mut transform, projection)) = cam_q.single_mut() else {
        return;
    };

    if dirty {
        let fov_y = match projection {
            Projection::Perspective(p) => p.fov,
            _ => 44.0_f32.to_radians(),
        };

        let aspect = layout.aspect.clamp(0.35, 3.5);
        let tan_half_y = (fov_y * 0.5).tan();
        let tan_half_x = tan_half_y * aspect;

        let needed_half_width = config.lane_half_width + 1.85;
        let lane_depth = (config.player_z - config.enemy_base_z) + 8.0;

        let dist_for_width = needed_half_width / tan_half_x;
        let dist_for_depth = (lane_depth * 0.49) / tan_half_y;
        let dist = dist_for_width.max(dist_for_depth).clamp(26.0, 66.0);

        let pitch_deg: f32 = if aspect < 0.75 {
            55.0
        } else if aspect < 1.15 {
            52.0
        } else {
            48.0
        };
        let pitch = pitch_deg.to_radians();

        let target_z = match layout.posture {
            FoldPosture::Tabletop => 2.8,
            _ => 0.2,
        };
        let target = Vec3::new(0.0, 0.0, target_z);
        let eye = Vec3::new(0.0, dist * pitch.sin(), target_z + dist * pitch.cos());
        base_pose.eye = eye;
        base_pose.target = target;
    }

    // Apply subtle trauma-squared camera shake on top of the adaptive base pose.
    let t = time.elapsed_secs();
    let mag = shake.trauma * shake.trauma * 0.45;
    let offset = Vec3::new((t * 47.0).sin() * mag, (t * 53.0).cos() * mag * 0.6, 0.0);
    *transform = Transform::from_translation(base_pose.eye + offset)
        .looking_at(base_pose.target + offset * 0.5, Vec3::Y);
}
