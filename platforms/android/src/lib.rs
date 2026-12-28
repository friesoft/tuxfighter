use bevy::prelude::bevy_main;

#[bevy_main]
fn main() {
    #[cfg(target_os = "android")]
    {
        let default_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            default_hook(info);
            // Terminate cleanly on panic so Android never reuses a poisoned process on relaunch.
            std::process::abort();
        }));
    }
    tuxfighter_app::run_app();
}

#[cfg(target_os = "android")]
mod android_bridge {
    use jni::objects::{GlobalRef, JObject, JString, JValue};
    use jni::{JNIEnv, JavaVM};
    use tuxfighter_app::achievements::{
        PlatformAchievementSink, register_platform_achievement_sink,
    };
    use tuxfighter_app::audio::{PlatformHapticSink, register_platform_haptic_sink};
    use tuxfighter_app::i18n::set_platform_locale_hint;
    use tuxfighter_app::save::set_platform_save_dir;

    struct AndroidHapticSink {
        vm: JavaVM,
        activity: GlobalRef,
    }

    impl PlatformHapticSink for AndroidHapticSink {
        fn vibrate(&self, duration_ms: u32, amplitude: u8) {
            let Ok(mut env) = self.vm.attach_current_thread() else {
                return;
            };
            let _ = env.call_method(
                self.activity.as_obj(),
                "onRustTriggerHaptic",
                "(II)V",
                &[
                    JValue::Int(duration_ms.min(120) as i32),
                    JValue::Int(amplitude as i32),
                ],
            );
        }
    }

    struct AndroidPlayGamesSink {
        vm: JavaVM,
        activity: GlobalRef,
    }

    impl PlatformAchievementSink for AndroidPlayGamesSink {
        fn is_available(&self) -> bool {
            let Ok(mut env) = self.vm.attach_current_thread() else {
                return false;
            };
            env.call_method(
                self.activity.as_obj(),
                "onRustIsPlayGamesAvailable",
                "()Z",
                &[],
            )
            .and_then(|v| v.z())
            .unwrap_or(false)
        }

        fn unlock(&self, play_games_key: &str) {
            let Ok(mut env) = self.vm.attach_current_thread() else {
                return;
            };
            let Ok(jkey) = env.new_string(play_games_key) else {
                return;
            };
            let _ = env.call_method(
                self.activity.as_obj(),
                "onRustUnlockAchievement",
                "(Ljava/lang/String;)V",
                &[JValue::Object(&jkey)],
            );
        }

        fn increment(&self, play_games_key: &str, delta: u32) {
            let Ok(mut env) = self.vm.attach_current_thread() else {
                return;
            };
            let Ok(jkey) = env.new_string(play_games_key) else {
                return;
            };
            let _ = env.call_method(
                self.activity.as_obj(),
                "onRustIncrementAchievement",
                "(Ljava/lang/String;I)V",
                &[
                    JValue::Object(&jkey),
                    JValue::Int(delta.min(i32::MAX as u32) as i32),
                ],
            );
        }

        fn show_native_ui(&self) {
            let Ok(mut env) = self.vm.attach_current_thread() else {
                return;
            };
            let _ = env.call_method(
                self.activity.as_obj(),
                "onRustShowAchievementsUi",
                "()V",
                &[],
            );
        }
    }

    /// Registers the `MainActivity` JNI reference so Rust can sync achievements to Google Play
    /// Games Services v2, trigger native haptics, open Play Games trophies, and detect locale.
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_org_friesoft_tuxfighter_MainActivity_nativeRegisterActivityBridge(
        mut env: JNIEnv,
        activity: JObject,
        locale_language: JString,
        save_dir: JString,
    ) {
        if let Ok(lang) = env.get_string(&locale_language) {
            set_platform_locale_hint(lang.into());
        }
        if let Ok(dir) = env.get_string(&save_dir) {
            set_platform_save_dir(dir.into());
        }
        if let (Ok(vm), Ok(global_activity)) = (env.get_java_vm(), env.new_global_ref(activity)) {
            if let Ok(vm2) = env.get_java_vm() {
                register_platform_haptic_sink(AndroidHapticSink {
                    vm: vm2,
                    activity: global_activity.clone(),
                });
            }
            if let Ok(vm3) = env.get_java_vm() {
                let back_sink = AndroidBackSink {
                    vm: vm3,
                    activity: global_activity.clone(),
                };
                tuxfighter_app::settings::register_platform_back_sink(back_sink);
            }
            if let Ok(vm4) = env.get_java_vm() {
                tuxfighter_app::settings::register_platform_text_input_sink(AndroidTextInputSink {
                    vm: vm4,
                    activity: global_activity.clone(),
                });
            }
            register_platform_achievement_sink(AndroidPlayGamesSink {
                vm,
                activity: global_activity,
            });
        }
    }

    struct AndroidBackSink {
        vm: JavaVM,
        activity: GlobalRef,
    }

    impl tuxfighter_app::settings::PlatformBackSink for AndroidBackSink {
        fn set_back_handled_in_app(&self, handled: bool) {
            let Ok(mut env) = self.vm.attach_current_thread() else {
                return;
            };
            let _ = env.call_method(
                self.activity.as_obj(),
                "onRustSetBackHandledInApp",
                "(Z)V",
                &[JValue::Bool(u8::from(handled))],
            );
        }
    }

    struct AndroidTextInputSink {
        vm: JavaVM,
        activity: GlobalRef,
    }

    impl tuxfighter_app::settings::PlatformTextInputSink for AndroidTextInputSink {
        fn open_player_name_prompt(&self, current_name: &str, max_len: usize, is_de: bool) {
            let Ok(mut env) = self.vm.attach_current_thread() else {
                return;
            };
            let Ok(jname) = env.new_string(current_name) else {
                return;
            };
            let _ = env.call_method(
                self.activity.as_obj(),
                "onRustOpenPlayerNamePrompt",
                "(Ljava/lang/String;IZ)V",
                &[
                    JValue::Object(&jname),
                    JValue::Int(max_len.min(i32::MAX as usize) as i32),
                    JValue::Bool(u8::from(is_de)),
                ],
            );
        }
    }
}

/// JNI callback invoked by `org.friesoft.tuxfighter.MainActivity` whenever Jetpack WindowManager
/// reports a fold/unfold posture change, hinge rect, or display cutout inset change.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_friesoft_tuxfighter_MainActivity_nativeUpdateFoldableLayout(
    _env: jni::JNIEnv,
    _class: jni::objects::JClass,
    posture_code: jni::sys::jint,
    has_hinge: jni::sys::jboolean,
    hinge_x0: jni::sys::jfloat,
    hinge_y0: jni::sys::jfloat,
    hinge_x1: jni::sys::jfloat,
    hinge_y1: jni::sys::jfloat,
    inset_top: jni::sys::jfloat,
    inset_bottom: jni::sys::jfloat,
    inset_left: jni::sys::jfloat,
    inset_right: jni::sys::jfloat,
) {
    use tuxfighter_app::settings::{
        FoldPosture, FoldableBridgeUpdate, SafeInsets, push_foldable_bridge_update,
    };

    let posture = match posture_code {
        1 => FoldPosture::Tabletop,
        2 => FoldPosture::Book,
        _ => FoldPosture::Flat,
    };
    let hinge_rect_norm = if has_hinge != 0 {
        Some([hinge_x0, hinge_y0, hinge_x1, hinge_y1])
    } else {
        None
    };

    push_foldable_bridge_update(FoldableBridgeUpdate {
        posture,
        hinge_rect_norm,
        safe_insets: SafeInsets {
            top: inset_top.max(0.0),
            bottom: inset_bottom.max(0.0),
            left: inset_left.max(0.0),
            right: inset_right.max(0.0),
        },
    });
}

/// JNI callback streaming Android Predictive Back gesture progress (`0.0..=1.0`) and swipe edge.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_friesoft_tuxfighter_MainActivity_nativeUpdateBackGestureProgress(
    _env: jni::JNIEnv,
    _class: jni::objects::JClass,
    progress: jni::sys::jfloat,
    swipe_edge: jni::sys::jint,
) {
    tuxfighter_app::settings::set_back_gesture_progress(progress, swipe_edge);
}

/// JNI callback invoked by `org.friesoft.tuxfighter.MainActivity`'s `OnBackPressedCallback`.
/// Returns `1` (true) when TuxFighter handles Back internally (closing modals/menus or pausing),
/// or `0` (false) on the root Title screen so Android exits the app naturally.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_friesoft_tuxfighter_MainActivity_nativeOnBackPressed(
    _env: jni::JNIEnv,
    _class: jni::objects::JClass,
) -> jni::sys::jboolean {
    use tuxfighter_app::settings::{is_at_root_title, push_platform_back_pressed};

    if is_at_root_title() {
        0
    } else {
        push_platform_back_pressed();
        1
    }
}

/// JNI callback delivering the result from Android's native player-name `AlertDialog`.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_friesoft_tuxfighter_MainActivity_nativeOnPlayerNameResult(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    submitted: jni::sys::jboolean,
    name: jni::objects::JString,
) {
    use tuxfighter_app::settings::{PlatformTextInputResult, push_platform_text_input_result};

    if submitted != 0 {
        let value = env.get_string(&name).map(String::from).unwrap_or_default();
        push_platform_text_input_result(PlatformTextInputResult::Submitted(value));
    } else {
        push_platform_text_input_result(PlatformTextInputResult::Cancelled);
    }
}
