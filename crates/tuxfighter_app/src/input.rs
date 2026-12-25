use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use tuxfighter_sim::components::{HeroId, MatchState, PlayerInputState, SimConfig};
use tuxfighter_sim::heroes::HeroLoadout;

use crate::camera::MainBattleCamera;
use crate::settings::AppSettings;

/// Maps mouse drag, multi-touch drag (viewport-normalized onto XZ lane plane so foldables & DPI
/// changes stay 1:1 accurate), keyboard, and gamepad into `PlayerInputState`.
#[allow(clippy::too_many_arguments)]
pub fn gather_player_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    gamepads: Query<&Gamepad>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    cam_q: Query<(&Camera, &GlobalTransform), With<MainBattleCamera>>,
    config: Res<SimConfig>,
    mut input: ResMut<PlayerInputState>,
    mut settings: ResMut<AppSettings>,
    mut loadout: ResMut<HeroLoadout>,
    state: Res<State<MatchState>>,
    mut next_state: ResMut<NextState<MatchState>>,
) {
    // Quick keyboard shortcuts for testing/ergonomics on Desktop & Web.
    if keys.just_pressed(KeyCode::KeyF) {
        settings.frame_rate_mode = settings.frame_rate_mode.next();
    }

    let mut gamepad_pause = false;
    let mut gamepad_axis = 0.0_f32;
    let mut gamepad_ultimate = false;
    let mut gamepad_shield = false;
    let mut gamepad_fire = false;
    for gp in &gamepads {
        if gp.just_pressed(GamepadButton::Start) {
            gamepad_pause = true;
        }
        if let Some(lx) = gp.get(GamepadAxis::LeftStickX)
            && lx.abs() > 0.16
        {
            gamepad_axis = lx.clamp(-1.0, 1.0);
        }
        if gp.pressed(GamepadButton::DPadLeft) {
            gamepad_axis = -1.0;
        } else if gp.pressed(GamepadButton::DPadRight) {
            gamepad_axis = 1.0;
        }
        if gp.just_pressed(GamepadButton::RightTrigger)
            || gp.just_pressed(GamepadButton::West)
            || gp.just_pressed(GamepadButton::North)
        {
            gamepad_ultimate = true;
        }
        if gp.just_pressed(GamepadButton::LeftTrigger) {
            gamepad_shield = true;
        }
        if gp.pressed(GamepadButton::South) || gp.pressed(GamepadButton::RightTrigger2) {
            gamepad_fire = true;
        }
    }

    if keys.just_pressed(KeyCode::KeyP) || gamepad_pause {
        match *state.get() {
            MatchState::Playing => next_state.set(MatchState::Paused),
            MatchState::Paused => next_state.set(MatchState::Playing),
            _ => {}
        }
    }

    // Cycle Primary Hero (`H`) or Partner Team-Up (`T`) on the fly!
    if keys.just_pressed(KeyCode::KeyH) {
        let idx = HeroId::ALL
            .iter()
            .position(|&h| h == loadout.primary)
            .unwrap_or(0);
        let next = HeroId::ALL[(idx + 1) % HeroId::ALL.len()];
        loadout.primary = next;
        if loadout.partner == Some(next) {
            loadout.partner = Some(HeroId::ALL[(idx + 2) % HeroId::ALL.len()]);
        }
    }
    if keys.just_pressed(KeyCode::KeyT) {
        let current = loadout.partner.unwrap_or(HeroId::CuteTux);
        let idx = HeroId::ALL.iter().position(|&h| h == current).unwrap_or(0);
        let mut next = HeroId::ALL[(idx + 1) % HeroId::ALL.len()];
        if next == loadout.primary {
            next = HeroId::ALL[(idx + 2) % HeroId::ALL.len()];
        }
        loadout.partner = Some(next);
    }

    // Horizontal keyboard + analog gamepad axis.
    let mut axis = gamepad_axis;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        axis -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        axis += 1.0;
    }
    input.move_axis = axis.clamp(-1.0, 1.0);

    let is_playing = *state.get() == MatchState::Playing;

    // Viewport-normalized pointer/touch projection onto the Y=0 battle plane.
    // Ignore single-touch steering/firing while two fingers are performing a pinch zoom!
    let mut pointer_screen_pos: Option<Vec2> = None;
    let mut pointer_firing = false;

    if is_playing {
        let touch_count = touches.iter().count();
        if touch_count == 1
            && let Some(touch) = touches.iter().next()
        {
            pointer_screen_pos = Some(touch.position());
            pointer_firing = true;
        } else if touch_count == 0
            && mouse_buttons.pressed(MouseButton::Left)
            && let Ok(window) = window_q.single()
            && let Some(cursor) = window.cursor_position()
        {
            pointer_screen_pos = Some(cursor);
            pointer_firing = true;
        }
    }

    input.pointer_target_x = None;
    if let Some(screen_pos) = pointer_screen_pos
        && let Ok((camera, cam_transform)) = cam_q.single()
        && let Ok(ray) = camera.viewport_to_world(cam_transform, screen_pos)
        && ray.direction.y.abs() > 1e-4
    {
        let t = -ray.origin.y / ray.direction.y;
        if t > 0.0 {
            let world_hit = ray.origin + ray.direction * t;
            let limit = config.lane_half_width - 0.55;
            input.pointer_target_x = Some(world_hit.x.clamp(-limit, limit));
        }
    }

    input.firing = is_playing && (pointer_firing || keys.pressed(KeyCode::Space) || gamepad_fire);

    if is_playing
        && (keys.just_pressed(KeyCode::KeyE)
            || keys.just_pressed(KeyCode::ShiftLeft)
            || gamepad_ultimate)
    {
        input.trigger_ultimate = true;
    }

    if is_playing && (keys.just_pressed(KeyCode::KeyQ) || gamepad_shield) {
        input.trigger_shield = true;
    }
}

/// Handles two-finger pinch-to-zoom (touch) and mouse-wheel zoom inside both the 3D Showroom
/// (`0.55x..1.65x`) and active gameplay (`0.76x..1.18x`).
#[allow(clippy::too_many_arguments)]
pub fn handle_pinch_and_wheel_zoom(
    touches: Res<Touches>,
    mut wheel_events: MessageReader<bevy::input::mouse::MouseWheel>,
    state: Res<State<MatchState>>,
    repo_open: Res<crate::ui::RepositoryMenuOpen>,
    intro_open: Res<crate::ui::IntroModalOpen>,
    wheel_modal: Res<crate::ui::DistroWheelModal>,
    mut showroom: ResMut<crate::ui::ShowroomModal>,
    mut base_pose: ResMut<crate::camera::BaseCameraPose>,
    mut prev_pinch_dist: Local<Option<f32>>,
) {
    let modal_blocks_battle = repo_open.0 || intro_open.0 || wheel_modal.open;
    let is_playing = *state.get() == MatchState::Playing && !modal_blocks_battle;

    // 1. Two-finger pinch gesture on touch screens.
    let mut active_touches = touches.iter();
    let pinch_ratio = match (active_touches.next(), active_touches.next()) {
        (Some(t0), Some(t1)) => {
            let dist = t0.position().distance(t1.position());
            let ratio = prev_pinch_dist
                .filter(|p| *p > 12.0 && dist > 12.0)
                .map(|p| p / dist);
            *prev_pinch_dist = Some(dist);
            ratio
        }
        _ => {
            *prev_pinch_dist = None;
            None
        }
    };

    if let Some(ratio) = pinch_ratio {
        if showroom.open {
            showroom.zoom = (showroom.zoom * ratio).clamp(0.55, 1.65);
        } else if is_playing {
            base_pose.battle_zoom = (base_pose.battle_zoom * ratio).clamp(0.76, 1.18);
        }
    }

    // 2. Mouse wheel zoom (ignore when a scrollable modal drawer is open).
    let mut wheel_delta = 0.0_f32;
    for ev in wheel_events.read() {
        wheel_delta += match ev.unit {
            bevy::input::mouse::MouseScrollUnit::Line => ev.y * 0.08,
            bevy::input::mouse::MouseScrollUnit::Pixel => ev.y * 0.002,
        };
    }

    if wheel_delta.abs() > 1e-4 {
        let factor = (1.0 - wheel_delta).clamp(0.78, 1.28);
        if showroom.open {
            showroom.zoom = (showroom.zoom * factor).clamp(0.55, 1.65);
        } else if is_playing {
            base_pose.battle_zoom = (base_pose.battle_zoom * factor).clamp(0.76, 1.18);
        }
    }
}
