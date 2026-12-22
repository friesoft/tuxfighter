use bevy::prelude::bevy_main;

#[bevy_main]
fn main() {
    tuxfighter_app::run_app();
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
