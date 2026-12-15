//! Skraft, the application: egui panels around a viewport drawn by `skraft-render`,
//! driven by the `skraft-tools` editor. Native and web (docs/ui/interface.md).

mod app;
mod commands;
mod dialogs;
mod docs;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod guide_coverage;
mod kit;
mod prefs;
mod presets;
pub mod system;
mod window;
mod workspaces;

pub use app::SkraftApp;

/// The app's repository: its sources, releases and issues.
pub(crate) const REPOSITORY: &str = "https://github.com/skraft-app/skraft";

/// The bar is the window's title bar: on the macOS desktop (docs/ui/title-bar.md).
pub(crate) const INTEGRATED_TITLEBAR: bool = cfg!(all(target_os = "macos", not(target_arch = "wasm32")));

/// Only the app moves the window (macOS desktop): AppKit would move it from any drag in the top
/// of the window, where its hidden title bar still is — over the file tabs, which are dragged
/// along the bar to reorder them (docs/ui/file-tabs.md). The bar's empty space, and a
/// tab dragged up or down, still move it: `ViewportCommand::StartDrag` (AppKit's
/// `performWindowDragWithEvent:`) works on a window that is not movable by the user.
#[cfg(all(target_os = "macos", not(target_arch = "wasm32")))]
pub(crate) fn app_drags_window(cc: &eframe::CreationContext<'_>) {
    use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
    let Ok(handle) = cc.window_handle() else { return };
    let RawWindowHandle::AppKit(h) = handle.as_raw() else { return };
    // SAFETY: the handle's `ns_view` is the window's live content view, used on the main thread
    // (the app is being created there) while the handle is borrowed.
    let view: &objc2_app_kit::NSView = unsafe { h.ns_view.cast().as_ref() };
    if let Some(window) = view.window() {
        window.setMovable(false);
    }
}

/// The desktop window. On macOS the app draws its own bar ([`titlebar`]) instead of the system's:
/// the content extends to the window's top edge, and only the three window buttons remain.
#[cfg(not(target_arch = "wasm32"))]
pub fn native_options() -> eframe::NativeOptions {
    let mut viewport =
        egui::ViewportBuilder::default().with_title("Skraft").with_inner_size([1280.0, 800.0]).with_min_inner_size([640.0, 400.0]);
    // A phone's compact arrangement tried on the desktop (docs/ui/touch.md): a phone's size.
    if crate::window::form::Probe::read().forced_compact() {
        viewport = viewport.with_inner_size([390.0, 844.0]).with_min_inner_size([320.0, 320.0]);
    }
    // The app icon (window, taskbar, macOS Dock), rendered from assets/app-icon.svg.
    match eframe::icon_data::from_png_bytes(include_bytes!("../assets/app-icon.png")) {
        Ok(icon) => viewport = viewport.with_icon(std::sync::Arc::new(icon)),
        Err(error) => log::warn!("app icon: {error}"),
    }
    if INTEGRATED_TITLEBAR {
        viewport = viewport.with_fullsize_content_view(true).with_titlebar_shown(false).with_title_shown(false);
    }
    eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: wgpu_options(),
        // A launch on preferences of its own opens at its size, not where the user's window was:
        // eframe's storage (the window's place) beside its preferences, and never written.
        persist_window: crate::prefs::own_file().is_none(),
        persistence_path: crate::prefs::own_file().map(|p| p.with_extension("eframe.ron")),
        ..Default::default()
    }
}

/// egui's wgpu setup, the device also asked for the optional features the viewport uses
/// where the adapter has them ([`skraft_render::OPTIONAL_FEATURES`]), and on OpenGL for the
/// adapter's own limits (docs/render/display.md#desktop).
fn wgpu_options() -> egui_wgpu::WgpuConfiguration {
    let mut options = egui_wgpu::WgpuConfiguration::default();
    if let egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_setup {
        // On Windows, Direct3D 12 only: wgpu would take Vulkan where the driver has it, and
        // Intel's Vulkan driver (igvk64.dll) crashes the app at launch. `WGPU_BACKEND` (vulkan,
        // dx12, gl…) still chooses another.
        if cfg!(windows) && wgpu::Backends::from_env().is_none() {
            setup.instance_descriptor.backends = wgpu::Backends::DX12;
        }
        let base = setup.device_descriptor.clone();
        setup.device_descriptor = std::sync::Arc::new(move |adapter| {
            let mut descriptor = base(adapter);
            descriptor.required_features |= adapter.features() & skraft_render::OPTIONAL_FEATURES;
            // egui asks WebGL2's limits of an OpenGL adapter, which have no storage buffers:
            // the renderer could not draw even where the driver has them (OpenGL 4.3).
            if adapter.get_info().backend == wgpu::Backend::Gl {
                descriptor.required_limits = adapter.limits();
            }
            descriptor
        });
    }
    options
}

/// Web entry point: starts the app on the `<canvas id="skraft">`.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    use wasm_bindgen::JsCast;
    console_error_panic_hook::set_once();
    eframe::WebLogger::init(log::LevelFilter::Info).ok();
    // The texts and the context of the page's overlay when the app dies, ready from now on: the
    // system's language until the preferences are read.
    system::language::apply(None);
    system::web_crash::set_context(None);
    wasm_bindgen_futures::spawn_local(async {
        let canvas = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("skraft"))
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .expect("no <canvas id=\"skraft\">");
        // WebGPU only, no WebGL (docs/render/display.md#web): without it, a message in place
        // of the app, in the system's language (applied above: the preferences are not read).
        let support = webgpu_support().await;
        if !matches!(support, WebGpuSupport::Ready) {
            let text = if matches!(support, WebGpuSupport::Missing) {
                log::error!("Skraft needs WebGPU: navigator.gpu is missing");
                skraft_i18n::t!("error.web.webgpu").to_string()
            } else {
                log::error!("Skraft needs WebGPU: navigator.gpu gives no adapter");
                let text = skraft_i18n::t!("error.web.adapter");
                if is_chrome() { format!("{text} {}", skraft_i18n::t!("error.web.adapter_chrome")) } else { text.to_string() }
            };
            show_failure(&canvas, &text);
            return;
        }
        let options = eframe::WebOptions { wgpu_options: wgpu_options(), ..Default::default() };
        let runner = eframe::WebRunner::new();
        // After eframe's panic hook, which `new` installs: the page shows that the app died.
        system::web_crash::install();
        let result = runner.start(canvas.clone(), options, Box::new(|cc| Ok(Box::new(SkraftApp::new(cc))))).await;
        if let Err(e) = result {
            log::error!("Skraft failed to start: {e:?}");
            system::language::apply(None);
            show_failure(&canvas, &skraft_i18n::t!("error.web.start", error = format!("{e:?}")));
        }
    });
}

/// What the browser offers of WebGPU.
#[cfg(target_arch = "wasm32")]
enum WebGpuSupport {
    Ready,
    /// No `navigator.gpu`: an old browser, or WebGPU turned off.
    Missing,
    /// `navigator.gpu` but no adapter: the browser blocks this device's GPU (Chrome on a
    /// Samsung Exynos, for one).
    NoAdapter,
}

/// Whether the browser offers WebGPU and an adapter for it. The adapter is asked as wgpu's own
/// check asks it (`requestAdapter()`, no options): where it gets none, wgpu drops its WebGPU
/// backend and fails with words about backends that would mislead.
#[cfg(target_arch = "wasm32")]
async fn webgpu_support() -> WebGpuSupport {
    use wasm_bindgen::JsCast;
    let Some(window) = web_sys::window() else { return WebGpuSupport::Missing };
    let Some(gpu) = js_sys::Reflect::get(&window, &"navigator".into())
        .and_then(|navigator| js_sys::Reflect::get(&navigator, &"gpu".into()))
        .ok()
        .filter(|gpu| !gpu.is_undefined() && !gpu.is_null())
    else {
        return WebGpuSupport::Missing;
    };
    let promise = js_sys::Reflect::get(&gpu, &"requestAdapter".into())
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
        .and_then(|request| request.call0(&gpu).ok())
        .and_then(|p| p.dyn_into::<js_sys::Promise>().ok());
    let Some(promise) = promise else { return WebGpuSupport::NoAdapter };
    match wasm_bindgen_futures::JsFuture::from(promise).await {
        Ok(adapter) if !adapter.is_undefined() && !adapter.is_null() => WebGpuSupport::Ready,
        _ => WebGpuSupport::NoAdapter,
    }
}

/// Whether the browser is Chrome or one built on it that keeps `chrome://flags` and its
/// « Unsafe WebGPU Support » (Edge, Opera redirect it): where a blocked GPU can be forced on.
/// Not Samsung Internet, whose flags have no such setting; not Chrome on iOS (`CriOS`), WebKit.
#[cfg(target_arch = "wasm32")]
fn is_chrome() -> bool {
    let agent = web_sys::window().and_then(|w| w.navigator().user_agent().ok()).unwrap_or_default();
    agent.contains("Chrome/") && !agent.contains("SamsungBrowser/")
}

/// `text` on the page's loading screen, failed (`skraftFailed`, web/index.html:
/// docs/ui/loading.md); a page without it gets it in place of the app's canvas.
#[cfg(target_arch = "wasm32")]
fn show_failure(canvas: &web_sys::HtmlCanvasElement, text: &str) {
    use wasm_bindgen::JsCast;
    if let Some(failed) = web_sys::window()
        .and_then(|w| js_sys::Reflect::get(&w, &"skraftFailed".into()).ok())
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
    {
        let _ = failed.call1(&wasm_bindgen::JsValue::NULL, &text.into());
        return;
    }
    let (Some(document), Some(parent)) = (canvas.owner_document(), canvas.parent_node()) else { return };
    let Ok(message) = document.create_element("div") else { return };
    message.set_text_content(Some(text));
    let _ = message.set_attribute(
        "style",
        "position: fixed; inset: 0; display: flex; align-items: center; justify-content: center; \
         padding: 24px; box-sizing: border-box; text-align: center; \
         font: 16px/1.5 system-ui, sans-serif; color: #2b2f33;",
    );
    let _ = parent.replace_child(&message, canvas);
}
