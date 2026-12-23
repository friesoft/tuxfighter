#[cfg(target_arch = "wasm32")]
async fn probe_webgpu_adapter() -> bool {
    use js_sys::{Function, Promise, Reflect};
    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;
    use wasm_bindgen_futures::JsFuture;

    let Some(window) = web_sys::window() else {
        return false;
    };

    // Allow forcing WebGL2 via `?backend=webgl2` for troubleshooting.
    if let Ok(search) = window.location().search()
        && search.contains("backend=webgl2")
    {
        return false;
    }

    let navigator: JsValue = window.navigator().into();
    let Ok(gpu) = Reflect::get(&navigator, &JsValue::from_str("gpu")) else {
        return false;
    };
    if gpu.is_undefined() || gpu.is_null() {
        return false;
    }

    let Ok(req_fn) = Reflect::get(&gpu, &JsValue::from_str("requestAdapter")) else {
        return false;
    };
    let Ok(req_fn) = req_fn.dyn_into::<Function>() else {
        return false;
    };
    let Ok(promise_val) = req_fn.call0(&gpu) else {
        return false;
    };
    let Ok(promise) = promise_val.dyn_into::<Promise>() else {
        return false;
    };
    let Ok(adapter) = JsFuture::from(promise).await else {
        return false;
    };
    if adapter.is_null() || adapter.is_undefined() {
        return false;
    }

    // Also verify `adapter.requestDevice()` succeeds (catches Linux Flatpak & iOS Safari quirks!).
    let Ok(dev_fn) = Reflect::get(&adapter, &JsValue::from_str("requestDevice")) else {
        return false;
    };
    let Ok(dev_fn) = dev_fn.dyn_into::<Function>() else {
        return false;
    };
    let Ok(dev_promise_val) = dev_fn.call0(&adapter) else {
        return false;
    };
    let Ok(dev_promise) = dev_promise_val.dyn_into::<Promise>() else {
        return false;
    };
    match JsFuture::from(dev_promise).await {
        Ok(device) => !device.is_null() && !device.is_undefined(),
        Err(_) => false,
    }
}

#[cfg(target_arch = "wasm32")]
fn set_page_backend_badge(webgpu: bool) {
    if let Some(window) = web_sys::window()
        && let Some(doc) = window.document()
    {
        if let Some(badge) = doc.get_element_by_id("backend-badge") {
            badge.set_text_content(Some(if webgpu {
                "Renderer: WebGPU"
            } else {
                "Renderer: WebGL2"
            }));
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
        wasm_bindgen_futures::spawn_local(async {
            let has_webgpu = probe_webgpu_adapter().await;
            tuxfighter_app::set_webgpu_available(has_webgpu);
            set_page_backend_badge(has_webgpu);
            tuxfighter_app::run_app();
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    tuxfighter_app::run_app();
}
