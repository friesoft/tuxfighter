use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use tuxfighter_sim::components::{
    HeroId, MatchState, PlayerInputState, ShowcasePause, SimConfig, WavePerkDraft,
};
use tuxfighter_sim::heroes::HeroLoadout;

use crate::camera::MainBattleCamera;
use crate::settings::AppSettings;
use crate::ui::{
    DistroWheelModal, IntroModalOpen, RepositoryMenuOpen, ShowroomEnemyStrip, ShowroomInfoCard,
    ShowroomModal, StageMiniShowroomStrip, StageMiniWeaponsStrip,
};

#[derive(bevy::ecs::system::SystemParam)]
pub struct InputModalGuards<'w> {
    time: Res<'w, Time>,
    showcase: Res<'w, ShowcasePause>,
    perk_draft: Res<'w, WavePerkDraft>,
    repo_open: Res<'w, RepositoryMenuOpen>,
    intro_open: Res<'w, IntroModalOpen>,
    wheel_modal: Res<'w, DistroWheelModal>,
    showroom: Res<'w, ShowroomModal>,
    name_input: Res<'w, crate::ui::NameInputState>,
}

impl<'w> InputModalGuards<'w> {
    fn any_open(&self) -> bool {
        self.showcase.active
            || self.perk_draft.active
            || self.repo_open.0
            || self.intro_open.0
            || self.wheel_modal.open
            || self.showroom.open
            || self.name_input.editing
    }
}

/// Maps mouse drag, multi-touch drag (viewport-normalized onto XZ lane plane so foldables & DPI
/// changes stay 1:1 accurate), quick-tap / right-click Fork-Bomb throwing, keyboard, and gamepad
/// into `PlayerInputState`.
#[allow(clippy::too_many_arguments)]
pub fn gather_player_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    gamepads: Query<&Gamepad>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    cam_q: Query<(&Camera, &GlobalTransform), With<MainBattleCamera>>,
    config: Res<SimConfig>,
    guards: InputModalGuards,
    mut input: ResMut<PlayerInputState>,
    mut settings: ResMut<AppSettings>,
    mut loadout: ResMut<HeroLoadout>,
    state: Res<State<MatchState>>,
    mut next_state: ResMut<NextState<MatchState>>,
    mut tap_start: Local<Option<(Vec2, f32)>>,
    mut post_modal_grace: Local<f32>,
) {
    let editing_name = guards.name_input.editing;

    // Quick keyboard shortcuts for testing/ergonomics on Desktop & Web.
    if !editing_name && keys.just_pressed(KeyCode::KeyF) {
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

    if (!editing_name && keys.just_pressed(KeyCode::KeyP)) || gamepad_pause {
        match *state.get() {
            MatchState::Playing => next_state.set(MatchState::Paused),
            MatchState::Paused => next_state.set(MatchState::Playing),
            _ => {}
        }
    }

    // Cycle Primary Hero (`H`) or Partner Team-Up (`T`) on the fly!
    if !editing_name && keys.just_pressed(KeyCode::KeyH) {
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
    if !editing_name && keys.just_pressed(KeyCode::KeyT) {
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
    if !editing_name {
        if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
            axis -= 1.0;
        }
        if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
            axis += 1.0;
        }
    }
    input.move_axis = axis.clamp(-1.0, 1.0);

    let is_playing = *state.get() == MatchState::Playing;
    let modal_open = guards.any_open();
    if modal_open {
        *post_modal_grace = 0.28;
    } else if *post_modal_grace > 0.0 {
        *post_modal_grace = (*post_modal_grace - guards.time.delta_secs()).max(0.0);
    }
    let active_gameplay = is_playing && !modal_open;
    let bomb_tap_allowed = active_gameplay && *post_modal_grace <= 0.0;
    let now = guards.time.elapsed_secs();

    // Helper: project screen pixel onto Y=0 battle plane if outside top/bottom HUD bars.
    let project_bomb_target = |screen_pos: Vec2| -> Option<Vec2> {
        let window = window_q.single().ok()?;
        if screen_pos.y <= 72.0 || screen_pos.y >= window.height() - 96.0 {
            return None;
        }
        let (camera, cam_transform) = cam_q.single().ok()?;
        let ray = camera.viewport_to_world(cam_transform, screen_pos).ok()?;
        if ray.direction.y.abs() <= 1e-4 {
            return None;
        }
        let t = -ray.origin.y / ray.direction.y;
        if t <= 0.0 {
            return None;
        }
        let world_hit = ray.origin + ray.direction * t;
        if world_hit.z >= config.player_z - 2.4 {
            return None;
        }
        Some(Vec2::new(world_hit.x, world_hit.z))
    };

    // Viewport-normalized pointer/touch projection onto the Y=0 battle plane.
    // Ignore single-touch steering/firing while two fingers are performing a pinch zoom!
    let mut pointer_screen_pos: Option<Vec2> = None;
    let mut pointer_firing = false;
    let touch_count = touches.iter().count();

    if active_gameplay {
        if touch_count >= 2 || !bomb_tap_allowed {
            *tap_start = None;
        } else if touch_count == 1
            && let Some(touch) = touches.iter().next()
        {
            let pos = touch.position();
            pointer_screen_pos = Some(pos);
            pointer_firing = true;
            if tap_start.is_none() {
                *tap_start = Some((pos, now));
            }
        } else if touch_count == 0 {
            if let Some(released) = touches.iter_just_released().next() {
                if let Some((start_pos, start_time)) = tap_start.take() {
                    let end_pos = released.position();
                    if now - start_time < 0.24
                        && end_pos.distance(start_pos) < 18.0
                        && let Some(target) = project_bomb_target(end_pos)
                    {
                        input.throw_bomb_target = Some(target);
                    }
                }
            } else if mouse_buttons.just_pressed(MouseButton::Left)
                && let Ok(window) = window_q.single()
                && let Some(cursor) = window.cursor_position()
            {
                *tap_start = Some((cursor, now));
            } else if mouse_buttons.just_released(MouseButton::Left)
                && let Some((start_pos, start_time)) = tap_start.take()
                && let Ok(window) = window_q.single()
                && let Some(cursor) = window.cursor_position()
                && now - start_time < 0.24
                && cursor.distance(start_pos) < 18.0
                && let Some(target) = project_bomb_target(cursor)
            {
                input.throw_bomb_target = Some(target);
            }

            if mouse_buttons.pressed(MouseButton::Left)
                && let Ok(window) = window_q.single()
                && let Some(cursor) = window.cursor_position()
            {
                pointer_screen_pos = Some(cursor);
                pointer_firing = true;
            }
        }

        // Right-click throws a tactical Fork-Bomb directly at the cursor position!
        if bomb_tap_allowed
            && mouse_buttons.just_pressed(MouseButton::Right)
            && let Ok(window) = window_q.single()
            && let Some(cursor) = window.cursor_position()
            && let Some(target) = project_bomb_target(cursor)
        {
            input.throw_bomb_target = Some(target);
        }
    } else {
        *tap_start = None;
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

    input.firing =
        active_gameplay && (pointer_firing || keys.pressed(KeyCode::Space) || gamepad_fire);

    if active_gameplay
        && (keys.just_pressed(KeyCode::KeyE)
            || keys.just_pressed(KeyCode::ShiftLeft)
            || gamepad_ultimate)
    {
        input.trigger_ultimate = true;
    }

    if active_gameplay && (keys.just_pressed(KeyCode::KeyQ) || gamepad_shield) {
        input.trigger_shield = true;
    }

    if active_gameplay
        && (keys.just_pressed(KeyCode::KeyR)
            || keys.just_pressed(KeyCode::KeyW)
            || keys.just_pressed(KeyCode::ArrowUp))
    {
        input.throw_bomb_auto = true;
    }

    if active_gameplay && keys.just_pressed(KeyCode::KeyC) {
        input.rescue_car = true;
    }
}

/// Handles two-finger pinch-to-zoom (touch), mouse-wheel zoom inside both the 3D Showroom
/// (`0.55x..1.65x`) and active gameplay (`0.76x..1.18x`), AND hover-aware mouse-wheel scrolling
/// for the Showroom enemy bar, post-stage mini showroom strip, and Showroom info card!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn handle_pinch_and_wheel_zoom(
    touches: Res<Touches>,
    mut wheel_events: MessageReader<bevy::input::mouse::MouseWheel>,
    state: Res<State<MatchState>>,
    showcase: Res<ShowcasePause>,
    perk_draft: Res<WavePerkDraft>,
    repo_open: Res<RepositoryMenuOpen>,
    intro_open: Res<IntroModalOpen>,
    wheel_modal: Res<DistroWheelModal>,
    mut showroom: ResMut<ShowroomModal>,
    mut base_pose: ResMut<crate::camera::BaseCameraPose>,
    mut enemy_strip_q: Query<
        (
            &mut ScrollPosition,
            &ComputedNode,
            &bevy::picking::hover::Hovered,
        ),
        (
            With<ShowroomEnemyStrip>,
            Without<StageMiniShowroomStrip>,
            Without<StageMiniWeaponsStrip>,
            Without<ShowroomInfoCard>,
        ),
    >,
    mut mini_strip_q: Query<
        (
            &mut ScrollPosition,
            &ComputedNode,
            &bevy::picking::hover::Hovered,
        ),
        (
            With<StageMiniShowroomStrip>,
            Without<ShowroomEnemyStrip>,
            Without<StageMiniWeaponsStrip>,
            Without<ShowroomInfoCard>,
        ),
    >,
    mut mini_weapons_strip_q: Query<
        (
            &mut ScrollPosition,
            &ComputedNode,
            &bevy::picking::hover::Hovered,
        ),
        (
            With<StageMiniWeaponsStrip>,
            Without<ShowroomEnemyStrip>,
            Without<StageMiniShowroomStrip>,
            Without<ShowroomInfoCard>,
        ),
    >,
    mut info_card_q: Query<
        (
            &mut ScrollPosition,
            &ComputedNode,
            &bevy::picking::hover::Hovered,
        ),
        (
            With<ShowroomInfoCard>,
            Without<ShowroomEnemyStrip>,
            Without<StageMiniShowroomStrip>,
            Without<StageMiniWeaponsStrip>,
        ),
    >,
    mut prev_pinch_dist: Local<Option<f32>>,
) {
    let modal_blocks_battle =
        repo_open.0 || intro_open.0 || wheel_modal.open || showcase.active || perk_draft.active;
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

    // 2. Collect mouse wheel deltas (scroll hovered horizontal strips / info card before zooming).
    let mut wheel_x = 0.0_f32;
    let mut wheel_y = 0.0_f32;
    let mut zoom_delta = 0.0_f32;
    for ev in wheel_events.read() {
        let px_scale = match ev.unit {
            bevy::input::mouse::MouseScrollUnit::Line => 36.0,
            bevy::input::mouse::MouseScrollUnit::Pixel => 1.0,
        };
        wheel_x += ev.x * px_scale;
        wheel_y += ev.y * px_scale;
        zoom_delta += match ev.unit {
            bevy::input::mouse::MouseScrollUnit::Line => ev.y * 0.08,
            bevy::input::mouse::MouseScrollUnit::Pixel => ev.y * 0.002,
        };
    }

    if wheel_x.abs() > 1e-4 || wheel_y.abs() > 1e-4 {
        let horiz = if wheel_x.abs() > 1e-4 {
            -wheel_x
        } else {
            -wheel_y
        };
        if let Ok((mut sp, computed, hovered)) = enemy_strip_q.single_mut()
            && hovered.get()
        {
            let max_x = ((computed.content_size.x - computed.size.x)
                * computed.inverse_scale_factor)
                .max(0.0);
            sp.x = (sp.x + horiz).clamp(0.0, max_x);
            return;
        }
        if let Ok((mut sp, computed, hovered)) = mini_strip_q.single_mut()
            && hovered.get()
        {
            let max_x = ((computed.content_size.x - computed.size.x)
                * computed.inverse_scale_factor)
                .max(0.0);
            sp.x = (sp.x + horiz).clamp(0.0, max_x);
            return;
        }
        if let Ok((mut sp, computed, hovered)) = mini_weapons_strip_q.single_mut()
            && hovered.get()
        {
            let max_x = ((computed.content_size.x - computed.size.x)
                * computed.inverse_scale_factor)
                .max(0.0);
            sp.x = (sp.x + horiz).clamp(0.0, max_x);
            return;
        }
        if let Ok((mut sp, computed, hovered)) = info_card_q.single_mut()
            && hovered.get()
        {
            let max_y = ((computed.content_size.y - computed.size.y)
                * computed.inverse_scale_factor)
                .max(0.0);
            sp.y = (sp.y - wheel_y).clamp(0.0, max_y);
            return;
        }
    }

    if zoom_delta.abs() > 1e-4 {
        let factor = (1.0 - zoom_delta).clamp(0.78, 1.28);
        if showroom.open {
            showroom.zoom = (showroom.zoom * factor).clamp(0.55, 1.65);
        } else if is_playing {
            base_pose.battle_zoom = (base_pose.battle_zoom * factor).clamp(0.76, 1.18);
        }
    }
}
