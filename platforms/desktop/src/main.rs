use bevy::ecs::system::NonSendMarker;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

const WINDOW_ICON_PNG: &[u8] =
    include_bytes!("../../linux/flatpak/icons/128x128/org.friesoft.tuxfighter.png");

fn set_desktop_window_icon(
    windows: Query<Entity, With<PrimaryWindow>>,
    _non_send: NonSendMarker,
    mut applied: Local<bool>,
) {
    if *applied {
        return;
    }
    let Ok(window_entity) = windows.single() else {
        return;
    };

    let Ok(decoded) = image::load_from_memory(WINDOW_ICON_PNG) else {
        *applied = true;
        return;
    };
    let rgba = decoded.into_rgba8();
    let (width, height) = rgba.dimensions();
    let Ok(icon) = winit::window::Icon::from_rgba(rgba.into_raw(), width, height) else {
        *applied = true;
        return;
    };

    let updated = bevy::winit::WINIT_WINDOWS.with_borrow(|winit_windows| {
        if let Some(winit_win) = winit_windows.get_window(window_entity) {
            winit_win.set_window_icon(Some(icon));
            true
        } else {
            false
        }
    });
    if updated {
        *applied = true;
    }
}

fn main() {
    let mut app = tuxfighter_app::build_app();
    app.add_systems(Update, set_desktop_window_icon);
    app.run();
}
