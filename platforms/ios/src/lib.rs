use std::ffi::{CStr, CString, c_char};

use tuxfighter_app::audio::{PlatformHapticSink, register_platform_haptic_sink};
use tuxfighter_app::i18n::set_platform_locale_hint;
use tuxfighter_app::save::set_platform_save_dir;
use tuxfighter_app::settings::{
    FoldPosture, FoldableBridgeUpdate, PlatformTextInputResult, PlatformTextInputSink, SafeInsets,
    push_foldable_bridge_update, push_platform_text_input_result,
    register_platform_text_input_sink,
};

struct IosHapticSink {
    callback: extern "C" fn(u32, u8),
}

impl PlatformHapticSink for IosHapticSink {
    fn vibrate(&self, duration_ms: u32, amplitude: u8) {
        (self.callback)(duration_ms, amplitude);
    }
}

struct IosTextInputSink {
    callback: extern "C" fn(*const c_char, u32, bool),
}

impl PlatformTextInputSink for IosTextInputSink {
    fn open_player_name_prompt(&self, current_name: &str, max_len: usize, is_de: bool) {
        let cname = CString::new(current_name.replace('\0', "")).unwrap_or_default();
        (self.callback)(cname.as_ptr(), max_len.min(u32::MAX as usize) as u32, is_de);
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

/// Registers the UIKit callback used to present the native player-name keyboard prompt.
#[unsafe(no_mangle)]
pub extern "C" fn tuxfighter_ios_register_text_input_callback(
    cb: Option<extern "C" fn(*const c_char, u32, bool)>,
) {
    if let Some(callback) = cb {
        register_platform_text_input_sink(IosTextInputSink { callback });
    }
}

/// Delivers the result from iOS's native `UIAlertController` player-name prompt into Bevy.
///
/// # Safety
/// `name_utf8` must be either null or a valid null-terminated UTF-8 C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tuxfighter_ios_submit_player_name(
    submitted: bool,
    name_utf8: *const c_char,
) {
    if submitted {
        let value = if !name_utf8.is_null() {
            // SAFETY: caller guarantees valid null-terminated C string when non-null.
            unsafe { CStr::from_ptr(name_utf8) }
                .to_str()
                .unwrap_or_default()
                .to_string()
        } else {
            String::new()
        };
        push_platform_text_input_result(PlatformTextInputResult::Submitted(value));
    } else {
        push_platform_text_input_result(PlatformTextInputResult::Cancelled);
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
