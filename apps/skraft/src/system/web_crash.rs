//! What the web app shows when it dies (docs/ui/loading.md#when-the-app-dies). A panic of
//! the interface's wasm aborts it: eframe's own hook (`eframe::WebRunner`) unhooks the page's
//! events and the canvas stays frozen, the message in the console only. The browser can also
//! take the GPU away (a driver reset, its memory exhausted): the canvas freezes without any
//! panic. In both cases the page itself still runs, so it lays its overlay over the canvas
//! (`skraftCrashed` in `web/index.html`, plain HTML: egui is gone), with the texts and the
//! report's context the app handed it beforehand — nothing is looked up once it has died.

use std::sync::atomic::{AtomicU64, Ordering};

use wasm_bindgen::{JsCast, JsValue};

use skraft_i18n::t;

/// Hands the page what happened: `kind` (`panic`, `gpu`), the message and the call stack.
fn tell(kind: &str, message: &str, stack: &str) {
    let Some(window) = web_sys::window() else { return };
    let Some(crashed) = js_sys::Reflect::get(&window, &"skraftCrashed".into()).ok().and_then(|f| f.dyn_into::<js_sys::Function>().ok())
    else {
        return;
    };
    let _ = crashed.call3(&JsValue::NULL, &kind.into(), &message.into(), &stack.into());
}

/// Chains a hook to the panics', after eframe's (installed by `WebRunner::new`): the page shows
/// its overlay.
pub fn install() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        previous(info);
        let stack = js_sys::Reflect::get(&js_sys::Error::new(""), &"stack".into()).ok().and_then(|s| s.as_string()).unwrap_or_default();
        // Cleaned, as it may be posted (`system::report`).
        let cleaned = crate::system::report::cleaned;
        tell("panic", &cleaned(&info.to_string()), &cleaned(&stack));
    }));
}

/// Hands the page the overlay's texts, in the language just set (`system::language::apply`).
pub fn set_texts() {
    let texts = js_sys::Object::new();
    for (key, text) in [
        ("title", t!("crash.web.title")),
        ("message", t!("crash.web.message")),
        ("gpu_title", t!("crash.web.gpu_title")),
        ("gpu_message", t!("crash.web.gpu_message")),
        ("memory_title", t!("crash.web.memory_title")),
        ("memory_message", t!("crash.web.memory_message")),
        ("reload_light", t!("crash.web.reload_light")),
        ("reload_light_hint", t!("crash.web.reload_light_hint")),
        ("then_saved", t!("crash.web.then_saved")),
        ("then_reload", t!("crash.web.then_reload")),
        ("then_lost", t!("crash.web.then_lost")),
        ("details", t!("crash.web.details")),
        ("copy", t!("crash.web.copy")),
        ("copied", t!("crash.web.copied")),
        ("report", t!("crash.web.report")),
        ("report_hint", t!("crash.web.report_hint")),
        ("reload", t!("crash.web.reload")),
        ("issue_title", t!("crash.web.issue_title", error = "%{error}")),
        ("issue_intro", t!("crash.web.issue_intro")),
        ("issue_public", t!("crash.web.issue_public")),
        ("issue_cut", t!("crash.web.issue_cut")),
    ] {
        let _ = js_sys::Reflect::set(&texts, &key.into(), &JsValue::from_str(&text));
    }
    if let Some(window) = web_sys::window() {
        let _ = js_sys::Reflect::set(&window, &"skraftCrashTexts".into(), &texts);
    }
}

/// Hands the page what a report says of this app: its version (and build, a dev build's), the
/// backend it draws with, where an issue is opened and how long its address may be. The GPU's description is the page's to read
/// (`GPUAdapter.info`): wgpu leaves its own empty in a browser.
pub fn set_context(gpu: Option<&wgpu::AdapterInfo>) {
    let mut version = env!("CARGO_PKG_VERSION").to_owned();
    if let Some(b) = crate::system::identity::build() {
        version = format!("{version} ({} {}{})", b.branch, b.commit, if b.dirty { ", dirty" } else { "" });
    }
    let context = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&context, &"version".into(), &version.into());
    let _ = js_sys::Reflect::set(&context, &"issues".into(), &format!("{}/issues/new", crate::REPOSITORY).into());
    let _ = js_sys::Reflect::set(&context, &"maxIssueUrl".into(), &(crate::system::report::MAX_ISSUE_URL as f64).into());
    if let Some(info) = gpu {
        let _ = js_sys::Reflect::set(&context, &"backend".into(), &format!("{:?}", info.backend).into());
    }
    if let Some(window) = web_sys::window() {
        let _ = js_sys::Reflect::set(&window, &"skraftCrashContext".into(), &context);
    }
}

/// The GPU memory the app held at its last frame (`Renderer::gpu_memory` and the pictures
/// kept), for the report of a GPU out of memory.
static GPU_BYTES: AtomicU64 = AtomicU64::new(0);

/// Notes the GPU memory the app holds now.
pub fn note_gpu_bytes(bytes: u64) {
    GPU_BYTES.store(bytes, Ordering::Relaxed);
}

/// Watches the device the app draws with: lost (not destroyed by the app), or out of memory —
/// an allocation refused leaves its resource invalid and the picture frozen, without a panic
/// nor a loss: the browser would only log « Uncaptured WebGPU error » —, the page shows its
/// overlay. The other errors the device reports are logged.
pub fn watch_gpu(state: &egui_wgpu::RenderState) {
    set_context(Some(&state.adapter.get_info()));
    state.device.on_uncaptured_error(std::sync::Arc::new(|error: wgpu::Error| match error {
        wgpu::Error::OutOfMemory { .. } => {
            let held = GPU_BYTES.load(Ordering::Relaxed) as f64 / f64::from(1u32 << 20);
            log::error!("WebGPU out of memory, Skraft holding {held:.1} MiB");
            tell("gpu_memory", &format!("{error} (Skraft held {held:.1} MiB)"), "");
        }
        other => log::error!("WebGPU error: {other}"),
    }));
    state.device.set_device_lost_callback(|reason, message| {
        if reason == wgpu::DeviceLostReason::Unknown {
            log::error!("WebGPU device lost: {message}");
            tell("gpu", &message, "");
        }
    });
}
