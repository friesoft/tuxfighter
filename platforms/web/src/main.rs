#[cfg(all(target_arch = "wasm32", feature = "webgpu", feature = "webgl2"))]
compile_error!(
    "tuxfighter_web features `webgpu` and `webgl2` are mutually exclusive in Bevy 0.20; build each bundle separately."
);

#[cfg(target_arch = "wasm32")]
fn mark_web_renderer_ready() {
    if let Some(window) = web_sys::window()
        && let Some(doc) = window.document()
    {
        if let Some(badge) = doc.get_element_by_id("backend-badge") {
            let label = if cfg!(feature = "webgpu") {
                "Renderer: WebGPU"
            } else {
                "Renderer: WebGL2"
            };
            badge.set_text_content(Some(label));
        }
        if let Some(loading) = doc.get_element_by_id("loading-overlay") {
            let _ = loading.set_attribute("hidden", "");
        }
    }
}

fn main() {
    #[cfg(target_arch = "wasm32")]
    {
        console_error_panic_hook::set_once();
        mark_web_renderer_ready();
    }

    tuxfighter_app::run_app();
}
