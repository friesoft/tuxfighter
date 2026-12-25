use bevy::prelude::*;
use bevy::text::FontSize;

use crate::camera::MainBattleCamera;

/// Crisp, throttled world-to-screen floating combat popup (`+3!`, `BREACH!`, `NEW WEAPON!`).
#[derive(Component)]
pub struct FloatingPopup {
    pub world_pos: Vec3,
    pub age: f32,
    pub max_age: f32,
}

pub fn spawn_floating_popup(
    commands: &mut Commands,
    pos: Vec2,
    label: &str,
    color: Color,
    budget: &mut usize,
) {
    if *budget == 0 {
        return;
    }
    *budget -= 1;
    commands.spawn((
        FloatingPopup {
            world_pos: Vec3::new(pos.x, 2.2, pos.y),
            age: 0.0,
            max_age: 0.92,
        },
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(-200.0),
            top: Val::Px(-200.0),
            ..default()
        },
        Text::new(label.to_string()),
        TextFont {
            font_size: FontSize::Px(19.0),
            ..default()
        },
        TextColor(color),
    ));
}

/// Projects world-space `FloatingPopup` callouts onto the screen, floating smoothly upward and
/// fading out cleanly without cluttering the viewport.
pub fn tick_floating_popups(
    mut commands: Commands,
    time: Res<Time<Real>>,
    cam_q: Query<(&Camera, &GlobalTransform), With<MainBattleCamera>>,
    mut popups_q: Query<(Entity, &mut FloatingPopup, &mut Node, &mut TextColor)>,
) {
    let dt = time.delta_secs();
    let cam = cam_q.single().ok();
    for (ent, mut popup, mut node, mut color) in &mut popups_q {
        popup.age += dt;
        if popup.age >= popup.max_age {
            commands.entity(ent).despawn();
            continue;
        }
        popup.world_pos.y += dt * 2.1;
        let alpha = (1.0 - (popup.age / popup.max_age).powf(1.8)).clamp(0.0, 1.0);
        color.0.set_alpha(alpha);
        if let Some((camera, cam_gtf)) = cam
            && let Ok(vp) = camera.world_to_viewport(cam_gtf, popup.world_pos)
        {
            node.left = Val::Px(vp.x - 42.0);
            node.top = Val::Px(vp.y - 12.0);
        }
    }
}
