use bevy::prelude::*;
use bevy::window::PresentMode;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GraphicsQuality {
    Low,
    Medium,
    #[default]
    High,
    Ultra,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FrameRateMode {
    /// Sync to monitor/display native refresh rate (60 / 90 / 120 / 144 / 240 Hz).
    #[default]
    AutoVsync,
    /// Low-latency triple-buffered high-refresh presentation when supported.
    Mailbox,
    /// Uncapped FPS (no VSync) for maximum framerate on Desktop.
    Uncapped,
}

impl FrameRateMode {
    pub fn to_present_mode(self) -> PresentMode {
        match self {
            FrameRateMode::AutoVsync => PresentMode::AutoVsync,
            FrameRateMode::Mailbox => PresentMode::Mailbox,
            FrameRateMode::Uncapped => PresentMode::AutoNoVsync,
        }
    }

    pub fn next(self) -> Self {
        match self {
            FrameRateMode::AutoVsync => FrameRateMode::Mailbox,
            FrameRateMode::Mailbox => FrameRateMode::Uncapped,
            FrameRateMode::Uncapped => FrameRateMode::AutoVsync,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            FrameRateMode::AutoVsync => "VSync (Native Hz)",
            FrameRateMode::Mailbox => "Mailbox (Fast)",
            FrameRateMode::Uncapped => "Uncapped",
        }
    }
}

use tuxfighter_sim::seasons::SeasonPreference;

use crate::i18n::LanguagePreference;

/// Dual-layer terminology setting so non-technical players get instant action clarity by default,
/// while Linux enthusiasts can flip to classic Hacker Mode at any time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TerminologyMode {
    /// Action-first universal labels (`3-Way Laser`, `Pierce Beam`, `Slow Trap`) + fun stories.
    #[default]
    Friendly,
    /// Classic Linux / CLI jargon (`grep 3-Way`, `gcc -O3`, `Swap Lag`, `Livepatch`).
    Hacker,
}

impl TerminologyMode {
    pub fn toggle(self) -> Self {
        match self {
            TerminologyMode::Friendly => TerminologyMode::Hacker,
            TerminologyMode::Hacker => TerminologyMode::Friendly,
        }
    }

    pub fn display_name(self, is_de: bool) -> &'static str {
        match (self, is_de) {
            (TerminologyMode::Friendly, true) => "Einsteiger (Klar)",
            (TerminologyMode::Friendly, false) => "Friendly (Clear)",
            (TerminologyMode::Hacker, true) => "Hacker (Linux CLI)",
            (TerminologyMode::Hacker, false) => "Hacker (Linux CLI)",
        }
    }
}

fn default_screen_shake() -> f32 {
    1.0
}

fn default_true() -> bool {
    true
}

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub quality: GraphicsQuality,
    pub frame_rate_mode: FrameRateMode,
    pub master_volume: f32,
    #[serde(default)]
    pub season_preference: SeasonPreference,
    #[serde(default)]
    pub language: LanguagePreference,
    #[serde(default)]
    pub show_fps: bool,
    #[serde(default)]
    pub terminology: TerminologyMode,
    #[serde(default = "default_screen_shake")]
    pub screen_shake: f32,
    #[serde(default = "default_true")]
    pub music_enabled: bool,
    #[serde(default = "default_true")]
    pub haptics_enabled: bool,
    #[serde(default)]
    pub dev_mode: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            #[cfg(all(target_arch = "wasm32", feature = "webgl2", not(feature = "webgpu")))]
            quality: GraphicsQuality::Medium,
            #[cfg(not(all(target_arch = "wasm32", feature = "webgl2", not(feature = "webgpu"))))]
            quality: GraphicsQuality::High,
            frame_rate_mode: FrameRateMode::AutoVsync,
            master_volume: 0.8,
            season_preference: SeasonPreference::Auto,
            language: LanguagePreference::Auto,
            show_fps: false,
            terminology: TerminologyMode::Friendly,
            screen_shake: 1.0,
            music_enabled: true,
            haptics_enabled: true,
            dev_mode: false,
        }
    }
}

/// Returns the current calendar `(year, month, day)` on Native (SystemTime) and Web (JS Date).
#[cfg(target_arch = "wasm32")]
pub fn current_calendar_ymd() -> (i32, u32, u32) {
    let now = js_sys::Date::new_0();
    (
        now.get_full_year() as i32,
        now.get_month() + 1,
        now.get_date(),
    )
}

#[cfg(not(target_arch = "wasm32"))]
pub fn current_calendar_ymd() -> (i32, u32, u32) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(1_797_897_600);
    tuxfighter_sim::seasons::ymd_from_unix_secs(secs)
}

/// Returns a human-readable `(timestamp, unix_secs)` pair for match history & ranking entries.
#[cfg(target_arch = "wasm32")]
pub fn current_timestamp_ymd_hm() -> (String, i64) {
    let now = js_sys::Date::new_0();
    let y = now.get_full_year() as i32;
    let m = now.get_month() + 1;
    let d = now.get_date();
    let h = now.get_hours();
    let min = now.get_minutes();
    let unix_secs = (now.get_time() / 1000.0) as i64;
    (format!("{y:04}-{m:02}-{d:02} {h:02}:{min:02}"), unix_secs)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn current_timestamp_ymd_hm() -> (String, i64) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(1_797_897_600);
    let (y, m, d) = tuxfighter_sim::seasons::ymd_from_unix_secs(secs);
    let hour = (secs.rem_euclid(86_400) / 3600) as u32;
    let min = (secs.rem_euclid(3600) / 60) as u32;
    (format!("{y:04}-{m:02}-{d:02} {hour:02}:{min:02} UTC"), secs)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FoldPosture {
    #[default]
    Flat,
    /// Horizontal crease in half-opened tabletop/flex posture (battlefield top, controls bottom).
    Tabletop,
    /// Vertical crease in half-opened book posture (avoid interactive UI across center hinge).
    Book,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SafeInsets {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

/// Live display geometry updated from window resize events AND Android Jetpack WindowManager JNI.
#[derive(Resource, Debug, Clone)]
pub struct DisplayLayoutInfo {
    pub width: f32,
    pub height: f32,
    pub aspect: f32,
    pub posture: FoldPosture,
    /// Normalized hinge rect `[x0, y0, x1, y1]` in `[0.0, 1.0]` viewport coords if present.
    pub hinge_rect_norm: Option<[f32; 4]>,
    pub safe_insets: SafeInsets,
}

impl Default for DisplayLayoutInfo {
    fn default() -> Self {
        Self {
            width: 1280.0,
            height: 720.0,
            aspect: 1280.0 / 720.0,
            posture: FoldPosture::Flat,
            hinge_rect_norm: None,
            safe_insets: SafeInsets::default(),
        }
    }
}

impl DisplayLayoutInfo {
    pub fn is_landscape(&self) -> bool {
        self.aspect >= 1.15
    }

    pub fn is_square_unfolded(&self) -> bool {
        self.aspect > 0.78 && self.aspect < 1.15
    }
}

/// Thread-safe inbox allowing Android's Kotlin `WindowInfoTracker` JNI bridge to push foldable
/// hinge/posture/inset updates into Bevy without restarting `GameActivity`.
#[derive(Debug, Clone, Default)]
pub struct FoldableBridgeUpdate {
    pub posture: FoldPosture,
    pub hinge_rect_norm: Option<[f32; 4]>,
    pub safe_insets: SafeInsets,
}

static FOLDABLE_BRIDGE: OnceLock<Mutex<Option<FoldableBridgeUpdate>>> = OnceLock::new();

pub fn push_foldable_bridge_update(update: FoldableBridgeUpdate) {
    let lock = FOLDABLE_BRIDGE.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = lock.lock() {
        *guard = Some(update);
    }
}

pub fn sync_foldable_bridge(mut layout: ResMut<DisplayLayoutInfo>) {
    let Some(lock) = FOLDABLE_BRIDGE.get() else {
        return;
    };
    if let Ok(mut guard) = lock.lock()
        && let Some(update) = guard.take()
    {
        layout.posture = update.posture;
        layout.hinge_rect_norm = update.hinge_rect_norm;
        layout.safe_insets = update.safe_insets;
    }
}

pub trait PlatformBackSink: Send + Sync {
    fn set_back_handled_in_app(&self, handled: bool);
}

static BACK_SINK: OnceLock<Box<dyn PlatformBackSink>> = OnceLock::new();
static BACK_SINK_SYNCED: AtomicBool = AtomicBool::new(false);
static PLATFORM_BACK_PRESSED: AtomicBool = AtomicBool::new(false);
static AT_ROOT_TITLE: AtomicBool = AtomicBool::new(true);
static BACK_GESTURE_PROGRESS_BITS: AtomicU32 = AtomicU32::new(0);
static BACK_GESTURE_EDGE: AtomicI32 = AtomicI32::new(0);

pub fn register_platform_back_sink(sink: impl PlatformBackSink + 'static) {
    sink.set_back_handled_in_app(!is_at_root_title());
    let _ = BACK_SINK.set(Box::new(sink));
    BACK_SINK_SYNCED.store(true, Ordering::Release);
}

pub fn push_platform_back_pressed() {
    PLATFORM_BACK_PRESSED.store(true, Ordering::Release);
}

pub fn take_platform_back_pressed() -> bool {
    PLATFORM_BACK_PRESSED.swap(false, Ordering::AcqRel)
}

pub fn set_at_root_title(at_root: bool) {
    let prev = AT_ROOT_TITLE.swap(at_root, Ordering::AcqRel);
    let need_sync = !BACK_SINK_SYNCED.swap(true, Ordering::AcqRel);
    if (prev != at_root || need_sync)
        && let Some(sink) = BACK_SINK.get()
    {
        sink.set_back_handled_in_app(!at_root);
    }
}

pub fn is_at_root_title() -> bool {
    AT_ROOT_TITLE.load(Ordering::Acquire)
}

pub fn set_back_gesture_progress(progress: f32, swipe_edge: i32) {
    BACK_GESTURE_PROGRESS_BITS.store(progress.clamp(0.0, 1.0).to_bits(), Ordering::Release);
    BACK_GESTURE_EDGE.store(swipe_edge, Ordering::Release);
}

pub fn get_back_gesture_progress() -> (f32, i32) {
    let bits = BACK_GESTURE_PROGRESS_BITS.load(Ordering::Acquire);
    let edge = BACK_GESTURE_EDGE.load(Ordering::Acquire);
    (f32::from_bits(bits), edge)
}

/// Applies `AppSettings::frame_rate_mode` to the primary window when changed.
pub fn apply_present_mode(settings: Res<AppSettings>, mut windows: Query<&mut Window>) {
    if !settings.is_changed() {
        return;
    }
    let desired = settings.frame_rate_mode.to_present_mode();
    for mut window in &mut windows {
        if window.present_mode != desired {
            window.present_mode = desired;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlatformTextInputResult {
    Submitted(String),
    Cancelled,
}

pub trait PlatformTextInputSink: Send + Sync + 'static {
    fn open_player_name_prompt(&self, current_name: &str, max_len: usize, is_de: bool);
}

static TEXT_INPUT_SINK: OnceLock<Box<dyn PlatformTextInputSink>> = OnceLock::new();
static TEXT_INPUT_RESULT: OnceLock<Mutex<Option<PlatformTextInputResult>>> = OnceLock::new();

pub fn register_platform_text_input_sink(sink: impl PlatformTextInputSink) {
    let _ = TEXT_INPUT_SINK.set(Box::new(sink));
}

pub fn push_platform_text_input_result(result: PlatformTextInputResult) {
    let slot = TEXT_INPUT_RESULT.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = slot.lock() {
        *guard = Some(result);
    }
}

/// Returns `true` when this platform opens its own native/DOM prompt (Android `AlertDialog`,
/// iOS `UIAlertController`, or web `<dialog>`) instead of relying on Bevy's inline `Ime` events.
pub fn has_platform_text_input_prompt() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsValue;
        if let Some(window) = web_sys::window()
            && let Ok(prop) =
                js_sys::Reflect::get(&window, &JsValue::from_str("__tuxfighterOpenNameDialog"))
            && prop.is_function()
        {
            return true;
        }
    }
    TEXT_INPUT_SINK.get().is_some()
}

/// Triggers the platform-native text-input prompt (web `<dialog>`, Android `AlertDialog`,
/// or iOS `UIAlertController`) and returns `true` if a platform prompt was invoked.
pub fn request_platform_player_name_prompt(
    current_name: &str,
    max_len: usize,
    is_de: bool,
) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::{JsCast, JsValue};
        if let Some(window) = web_sys::window()
            && let Ok(prop) =
                js_sys::Reflect::get(&window, &JsValue::from_str("__tuxfighterOpenNameDialog"))
            && let Ok(func) = prop.dyn_into::<js_sys::Function>()
        {
            let _ = func.call3(
                &JsValue::NULL,
                &JsValue::from_str(current_name),
                &JsValue::from_f64(max_len as f64),
                &JsValue::from_bool(is_de),
            );
            return true;
        }
    }
    if let Some(sink) = TEXT_INPUT_SINK.get() {
        sink.open_player_name_prompt(current_name, max_len, is_de);
        return true;
    }
    false
}

/// Polls any completed player-name submission/cancellation from the native or web prompt.
pub fn take_platform_text_input_result() -> Option<PlatformTextInputResult> {
    if let Some(slot) = TEXT_INPUT_RESULT.get()
        && let Ok(mut guard) = slot.lock()
        && let Some(res) = guard.take()
    {
        return Some(res);
    }

    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsValue;
        if let Some(window) = web_sys::window() {
            let key = JsValue::from_str("__tuxfighterNameResult");
            if let Ok(val) = js_sys::Reflect::get(&window, &key)
                && !val.is_null()
                && !val.is_undefined()
            {
                let _ = js_sys::Reflect::set(&window, &key, &JsValue::NULL);
                let submitted = js_sys::Reflect::get(&val, &JsValue::from_str("submitted"))
                    .ok()
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                if submitted {
                    let value = js_sys::Reflect::get(&val, &JsValue::from_str("value"))
                        .ok()
                        .and_then(|v| v.as_string())
                        .unwrap_or_default();
                    return Some(PlatformTextInputResult::Submitted(value));
                }
                return Some(PlatformTextInputResult::Cancelled);
            }
        }
    }

    None
}

/// Publishes the active player-name field rect (CSS px) to `platforms/web/index.html` so a
/// trusted DOM `touchend`/`click` can open `<dialog>` synchronously on iOS Safari.
pub fn sync_web_name_field_hitbox(rect: Option<(f32, f32, f32, f32, &str, usize, bool)>) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsValue;
        let Some(window) = web_sys::window() else {
            return;
        };
        let key = JsValue::from_str("__tuxfighterNameField");
        if let Some((x, y, w, h, value, max_len, is_de)) = rect {
            let obj = js_sys::Object::new();
            let _ =
                js_sys::Reflect::set(&obj, &JsValue::from_str("x"), &JsValue::from_f64(x as f64));
            let _ =
                js_sys::Reflect::set(&obj, &JsValue::from_str("y"), &JsValue::from_f64(y as f64));
            let _ =
                js_sys::Reflect::set(&obj, &JsValue::from_str("w"), &JsValue::from_f64(w as f64));
            let _ =
                js_sys::Reflect::set(&obj, &JsValue::from_str("h"), &JsValue::from_f64(h as f64));
            let _ =
                js_sys::Reflect::set(&obj, &JsValue::from_str("value"), &JsValue::from_str(value));
            let _ = js_sys::Reflect::set(
                &obj,
                &JsValue::from_str("maxLen"),
                &JsValue::from_f64(max_len as f64),
            );
            let _ =
                js_sys::Reflect::set(&obj, &JsValue::from_str("isDe"), &JsValue::from_bool(is_de));
            let _ = js_sys::Reflect::set(&window, &key, &obj);
        } else {
            let _ = js_sys::Reflect::set(&window, &key, &JsValue::NULL);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = rect;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_input_result_round_trips_submitted_and_cancelled() {
        let _ = take_platform_text_input_result();
        push_platform_text_input_result(PlatformTextInputResult::Submitted("TuxFan".to_string()));
        assert_eq!(
            take_platform_text_input_result(),
            Some(PlatformTextInputResult::Submitted("TuxFan".to_string()))
        );
        assert_eq!(take_platform_text_input_result(), None);

        push_platform_text_input_result(PlatformTextInputResult::Cancelled);
        assert_eq!(
            take_platform_text_input_result(),
            Some(PlatformTextInputResult::Cancelled)
        );
        assert_eq!(take_platform_text_input_result(), None);
    }
}
