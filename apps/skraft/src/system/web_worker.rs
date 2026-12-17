//! What the app's web workers share (the kernel's, docs/model/kernel.md; the cutting solvers',
//! docs/model/packing.md; the images', docs/ui/loading.md): a worker started from its script
//! and listened to, its listeners living as long as it does; messages as plain objects, their
//! bytes in a transferred `ArrayBuffer`.

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

type Listener<T> = Closure<dyn FnMut(T)>;

/// A field of a worker's message; none when it has none.
pub(crate) fn field(data: &JsValue, name: &str) -> Option<JsValue> {
    js_sys::Reflect::get(data, &name.into()).ok().filter(|v| !v.is_undefined())
}

/// A worker and its listeners.
pub(crate) struct WebWorker {
    worker: web_sys::Worker,
    _on_message: Listener<web_sys::MessageEvent>,
    _on_error: Listener<web_sys::ErrorEvent>,
}

impl WebWorker {
    /// Starts the worker of `script` (next to `index.html`; an ES module when `module`):
    /// `on_message` given each message's data, `on_error` the message of an error of the
    /// worker itself (its script not found, not loaded).
    pub(crate) fn start(
        script: &str,
        module: bool,
        on_message: impl FnMut(JsValue) + 'static,
        on_error: impl FnMut(String) + 'static,
    ) -> Result<WebWorker, JsValue> {
        let worker = if module {
            let opts = web_sys::WorkerOptions::new();
            opts.set_type(web_sys::WorkerType::Module);
            web_sys::Worker::new_with_options(script, &opts)?
        } else {
            web_sys::Worker::new(script)?
        };
        let mut on_message = on_message;
        let on_message = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |e: web_sys::MessageEvent| on_message(e.data()));
        let mut on_error = on_error;
        let on_error = Closure::<dyn FnMut(web_sys::ErrorEvent)>::new(move |e: web_sys::ErrorEvent| on_error(e.message()));
        worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        worker.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        Ok(WebWorker { worker, _on_message: on_message, _on_error: on_error })
    }

    /// Posts a message of `fields` and of `bytes` as its `bytes`: a copy, whose buffer is
    /// transferred.
    pub(crate) fn post(&self, fields: &[(&str, JsValue)], bytes: &[u8]) -> Result<(), JsValue> {
        let buffer = js_sys::Uint8Array::from(bytes).buffer();
        let msg = js_sys::Object::new();
        for (name, value) in fields {
            let _ = js_sys::Reflect::set(&msg, &(*name).into(), value);
        }
        let _ = js_sys::Reflect::set(&msg, &"bytes".into(), &buffer);
        self.worker.post_message_with_transfer(&msg, &js_sys::Array::of1(&buffer))
    }

    /// Stops it at once, whatever it is doing; its listeners live on while it is kept.
    pub(crate) fn terminate(&self) {
        self.worker.terminate();
    }
}
