use bevy::light::CascadeShadowConfigBuilder;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResized};
use tuxfighter_sim::components::{PlayerLauncher, SimConfig};

use crate::settings::{AppSettings, DisplayLayoutInfo, FoldPosture, GraphicsQuality};
use crate::vfx::CameraShake;

#[derive(Component)]
pub struct MainBattleCamera;

#[derive(Component)]
pub struct KeyDirectionalLight;

#[derive(Resource)]
pub struct BaseCameraPose {
    pub eye: Vec3,
    pub target: Vec3,
    pub smooth_sway_x: f32,
    pub battle_zoom: f32,
}

impl Default for BaseCameraPose {
    fn default() -> Self {
        Self {
            eye: Vec3::new(0.0, 23.0, 28.5),
            target: Vec3::new(0.0, 0.0, 0.4),
            smooth_sway_x: 0.0,
            battle_zoom: 1.0,
        }
    }
}

const IS_PURE_WEBGL2: bool = cfg!(all(
    target_arch = "wasm32",
    feature = "webgl2",
    not(feature = "webgpu")
));

pub fn spawn_battle_camera(mut commands: Commands) {
    let eye = Vec3::new(0.0, 23.0, 28.5);
    let target = Vec3::new(0.0, 0.0, 0.4);
    commands.insert_resource(BaseCameraPose {
        eye,
        target,
        smooth_sway_x: 0.0,
        battle_zoom: 1.0,
    });

    // Balanced studio ambient fill so normal-mapped armor relief and directional shadows pop
    // vividly on Android mobile GPUs, WebGPU, and Desktop alike. Pure WebGL2 skips PointLights,
    // so boost ambient slightly to maintain crisp silhouette readability.
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.86, 0.92, 1.0),
        brightness: if IS_PURE_WEBGL2 { 560.0 } else { 420.0 },
        ..default()
    });

    let initial_sky = Color::srgb(0.05, 0.08, 0.16);
    let cam_entity = commands
        .spawn((
            MainBattleCamera,
            Camera3d::default(),
            Camera {
                clear_color: ClearColorConfig::Custom(initial_sky),
                ..default()
            },
            DistanceFog {
                color: initial_sky,
                falloff: FogFalloff::Linear {
                    start: 42.0,
                    end: 102.0,
                },
                ..default()
            },
            Projection::Perspective(PerspectiveProjection {
                fov: 43.0_f32.to_radians(),
                near: 0.2,
                far: 240.0,
                ..default()
            }),
            Transform::from_translation(eye).looking_at(target, Vec3::Y),
        ))
        .id();

    #[cfg(not(all(target_arch = "wasm32", feature = "webgl2", not(feature = "webgpu"))))]
    commands.entity(cam_entity).insert(Bloom {
        intensity: 0.04,
        low_frequency_boost: 0.25,
        low_frequency_boost_curvature: 0.5,
        high_pass_frequency: 0.85,
        prefilter: bevy::post_process::bloom::BloomPrefilter {
            threshold: 1.15,
            threshold_softness: 0.25,
        },
        composite_mode: bevy::post_process::bloom::BloomCompositeMode::Additive,
        ..Bloom::NATURAL
    });

    // Pure WebGL2 (Firefox Linux, Chrome Flatpak, iOS Safari): omit HDR Bloom (`Rg11b10Ufloat` /
    // `Rgba16Float`), disable MSAA, and use analytic ACES tonemapping so Apple/Mesa WebGL2 drivers
    // never fail on float framebuffer attachments or 3D LUT textures.
    #[cfg(all(target_arch = "wasm32", feature = "webgl2", not(feature = "webgpu")))]
    commands.entity(cam_entity).insert((
        Msaa::Off,
        bevy::core_pipeline::tonemapping::Tonemapping::AcesFitted,
    ));

    // Warm sunlit key light casting crisp shadows along the vertical viaduct
    // (disabled by default on pure WebGL2 for smooth SwiftShader/Safari/Mesa performance).
    commands.spawn((
        KeyDirectionalLight,
        DirectionalLight {
            color: Color::srgb(1.0, 0.97, 0.92),
            illuminance: 16_500.0,
            shadow_maps_enabled: !IS_PURE_WEBGL2,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: if IS_PURE_WEBGL2 { 1 } else { 2 },
            minimum_distance: 1.0,
            first_cascade_far_bound: 26.0,
            maximum_distance: 78.0,
            overlap_proportion: 0.25,
        }
        .build(),
        Transform::from_xyz(14.0, 32.0, 22.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    if !IS_PURE_WEBGL2 {
        // Cool cyan left-front rim fill to sculpt Cute Tux silhouettes & metallic highlights.
        commands.spawn((
            PointLight {
                color: Color::srgb(0.32, 0.82, 1.0),
                intensity: 950_000.0,
                range: 68.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(-12.0, 14.0, 12.0),
        ));

        // Warm magenta-crimson backlight behind the Enemy Monolith for strong dramatic contrast.
        commands.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.36, 0.48),
                intensity: 620_000.0,
                range: 34.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.0, 9.5, -24.0),
        ));
    }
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
        GraphicsQuality::Medium => (false, 0.025),
        GraphicsQuality::High => (true, 0.04),
        GraphicsQuality::Ultra => (true, 0.06),
    };
    if let Ok(mut light) = light_q.single_mut() {
        light.shadow_maps_enabled = shadows && !IS_PURE_WEBGL2;
    }
    if let Ok(mut bloom) = bloom_q.single_mut() {
        bloom.intensity = bloom_intensity;
    }
}

/// Continuously adapts vertical-scrolling chase camera distance and framing across portrait phones,
/// narrow foldable cover screens (21:9), unfolded square displays (1:1 / 6:5), landscape
/// desktop/tablets, and tabletop posture, adding smooth launcher-follow parallax & camera shake.
#[allow(clippy::too_many_arguments)]
pub fn update_adaptive_camera(
    time: Res<Time>,
    state: Res<State<tuxfighter_sim::components::MatchState>>,
    config: Res<SimConfig>,
    shake: Res<CameraShake>,
    showroom: Res<crate::ui::ShowroomModal>,
    launcher_q: Query<&PlayerLauncher>,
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
            _ => 43.0_f32.to_radians(),
        };

        let aspect = layout.aspect.clamp(0.35, 3.5);
        let tan_half_y = (fov_y * 0.5).tan();
        let tan_half_x = tan_half_y * aspect;

        let needed_half_width = config.lane_half_width + 1.65;
        let lane_depth = (config.player_z - config.enemy_base_z) + 7.5;

        let dist_for_width = needed_half_width / tan_half_x;
        let dist_for_depth = (lane_depth * 0.48) / tan_half_y;
        let dist = dist_for_width.max(dist_for_depth).clamp(25.0, 64.0);

        // Dynamic forward-looking vertical-scroller pitch so Cute Tux & Defenders sit hero-sized
        // in the foreground while the scrolling highway stretches up toward the Monolith!
        let pitch_deg: f32 = if aspect < 0.75 {
            48.0
        } else if aspect < 1.15 {
            46.0
        } else {
            43.0
        };
        let pitch = pitch_deg.to_radians();

        let target_z = match layout.posture {
            FoldPosture::Tabletop => 3.2,
            _ => 0.4,
        };
        let target = Vec3::new(0.0, 0.0, target_z);
        let eye = Vec3::new(0.0, dist * pitch.sin(), target_z + dist * pitch.cos());
        base_pose.eye = eye;
        base_pose.target = target;
    }

    // When the full 3D Showroom is open, frame the glowing turntable pedestal off to the side
    // so the inspected model fills the upper-center viewport cleanly!
    if showroom.open {
        let aspect = layout.aspect.clamp(0.45, 2.4);
        let base_dist = if aspect < 0.85 { 7.4 } else { 5.9 };
        let dist = base_dist * showroom.zoom.clamp(0.55, 1.65);
        let showroom_center = Vec3::new(62.0, 0.0, 0.0);
        let eye = showroom_center + Vec3::new(0.0, 2.35 * showroom.zoom.clamp(0.65, 1.45), dist);
        let target = showroom_center + Vec3::new(0.0, 0.35, 0.0);
        *transform = Transform::from_translation(eye).looking_at(target, Vec3::Y);
        return;
    }

    // Smooth horizontal parallax follow as the player steers Cute Tux across the vertical highway,
    // or a gentle live 3D showcase orbit while on the Title Screen!
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    let desired_sway = if *state.get() == tuxfighter_sim::components::MatchState::Title {
        (t * 0.45).sin() * 2.8
    } else {
        launcher_q.single().map(|l| l.x * 0.16).unwrap_or(0.0)
    };
    base_pose.smooth_sway_x += (desired_sway - base_pose.smooth_sway_x) * (dt * 7.0).min(1.0);

    // Apply pinch/wheel zoom around the battle target, plus subtle trauma-squared camera shake.
    let zoom = if *state.get() == tuxfighter_sim::components::MatchState::Playing {
        base_pose.battle_zoom.clamp(0.76, 1.18)
    } else {
        1.0
    };
    let zoomed_eye = base_pose.target + (base_pose.eye - base_pose.target) * zoom;
    let mag = shake.trauma * shake.trauma * 0.45;
    let shake_offset = Vec3::new((t * 47.0).sin() * mag, (t * 53.0).cos() * mag * 0.6, 0.0);
    let sway_eye = Vec3::new(base_pose.smooth_sway_x, 0.0, 0.0);
    let sway_target = Vec3::new(base_pose.smooth_sway_x * 0.45, 0.0, 0.0);
    *transform = Transform::from_translation(zoomed_eye + sway_eye + shake_offset)
        .looking_at(base_pose.target + sway_target + shake_offset * 0.5, Vec3::Y);
}
