use std::ffi::{CStr, c_char};

use tuxfighter_app::audio::{PlatformHapticSink, register_platform_haptic_sink};
use tuxfighter_app::i18n::set_platform_locale_hint;
use tuxfighter_app::save::set_platform_save_dir;
use tuxfighter_app::settings::{
    FoldPosture, FoldableBridgeUpdate, SafeInsets, push_foldable_bridge_update,
};

struct IosHapticSink {
    callback: extern "C" fn(u32, u8),
}

impl PlatformHapticSink for IosHapticSink {
    fn vibrate(&self, duration_ms: u32, amplitude: u8) {
        (self.callback)(duration_ms, amplitude);
    }
}

/// Initializes platform locale, Application Support save directory, and optional haptic callback.
///
/// # Safety
/// `locale_utf8` and `save_dir_utf8` must be either null or valid null-terminated UTF-8 C strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tuxfighter_ios_init(
    locale_utf8: *const c_char,
    save_dir_utf8: *const c_char,
    haptic_cb: Option<extern "C" fn(u32, u8)>,
) {
    if !locale_utf8.is_null() {
        // SAFETY: caller guarantees valid null-terminated C string when non-null.
        if let Ok(lang) = unsafe { CStr::from_ptr(locale_utf8) }.to_str()
            && !lang.is_empty()
        {
            set_platform_locale_hint(lang.to_string());
        }
    }
    if !save_dir_utf8.is_null() {
        // SAFETY: caller guarantees valid null-terminated C string when non-null.
        if let Ok(dir) = unsafe { CStr::from_ptr(save_dir_utf8) }.to_str()
            && !dir.is_empty()
        {
            set_platform_save_dir(dir.to_string());
        }
    }
    if let Some(callback) = haptic_cb {
        register_platform_haptic_sink(IosHapticSink { callback });
    }
}

/// Pushes iOS/iPadOS `UIWindow.safeAreaInsets` into Bevy's adaptive HUD layout.
#[unsafe(no_mangle)]
pub extern "C" fn tuxfighter_ios_update_safe_insets(top: f32, bottom: f32, left: f32, right: f32) {
    push_foldable_bridge_update(FoldableBridgeUpdate {
        posture: FoldPosture::Flat,
        hinge_rect_norm: None,
        safe_insets: SafeInsets {
            top: top.max(0.0),
            bottom: bottom.max(0.0),
            left: left.max(0.0),
            right: right.max(0.0),
        },
    });
}

/// Launches the shared Bevy 3D TuxFighter application on iOS/iPadOS via Metal.
#[unsafe(no_mangle)]
pub extern "C" fn tuxfighter_ios_main() {
    #[cfg(target_os = "ios")]
    {
        let default_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            default_hook(info);
            // Terminate cleanly on panic so iOS never leaves a poisoned process in memory.
            std::process::abort();
        }));
    }
    tuxfighter_app::run_app();
}
