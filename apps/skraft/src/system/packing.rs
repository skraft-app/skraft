//! The cutting solvers in a web worker (docs/model/packing.md#in-skraft): the browser's way of
//! computing a cutting diagram off the interface's thread, as a thread does on desktop.
//!
//! A diagram goes to `packing-worker.js` (which runs the `skraft-packing-worker` wasm) as a
//! problem's name and MessagePack bytes; the answer comes back the same way and waits for
//! [`Packer::take`]. The worker is started at the first diagram, solves one at a time, and is
//! terminated when the diagram it computes is given up ([`Packer::stop`]) or when it fails: the
//! next diagram starts another.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

/// The worker's script, next to `index.html`.
const SCRIPT: &str = "./packing-worker.js";

/// An answer: its diagram's id, the solver's bytes or why there are none.
pub(crate) type Answer = (u32, Result<Vec<u8>, String>);

type Listener<T> = Closure<dyn FnMut(T)>;

/// A worker and its listeners, which live as long as it does.
struct Running {
    worker: web_sys::Worker,
    _on_message: Listener<web_sys::MessageEvent>,
    _on_error: Listener<web_sys::ErrorEvent>,
}

/// A document's cutting solver on the web.
#[derive(Default)]
pub(crate) struct Packer {
    running: Option<Running>,
    inbox: Rc<RefCell<Vec<Answer>>>,
    /// The worker failed: it is dropped at the next [`Packer::take`].
    broken: Rc<RefCell<Option<String>>>,
    /// The diagrams sent to the worker and not answered yet.
    sent: Vec<u32>,
    next: u32,
}

fn field(data: &JsValue, name: &str) -> Option<JsValue> {
    js_sys::Reflect::get(data, &name.into()).ok().filter(|v| !v.is_undefined())
}

impl Packer {
    fn start(&mut self, ctx: &egui::Context) -> Result<(), String> {
        if self.running.is_some() {
            return Ok(());
        }
        let opts = web_sys::WorkerOptions::new();
        opts.set_type(web_sys::WorkerType::Module);
        let worker = web_sys::Worker::new_with_options(SCRIPT, &opts).map_err(|e| format!("{e:?}"))?;
        let (inbox, broken, wake) = (self.inbox.clone(), self.broken.clone(), ctx.clone());
        let on_message = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |e: web_sys::MessageEvent| {
            let data = e.data();
            let Some(id) = field(&data, "id").and_then(|v| v.as_f64()) else { return };
            let answer = match (field(&data, "bytes"), field(&data, "failed")) {
                (Some(bytes), _) => Ok(js_sys::Uint8Array::new(&bytes).to_vec()),
                (None, failed) => {
                    let why = failed.and_then(|f| f.as_string()).unwrap_or_default();
                    // A trap leaves the worker's wasm unusable: another one for the next diagram.
                    *broken.borrow_mut() = Some(why.clone());
                    Err(why)
                }
            };
            inbox.borrow_mut().push((id as u32, answer));
            wake.request_repaint();
        });
        let (broken, wake) = (self.broken.clone(), ctx.clone());
        let on_error = Closure::<dyn FnMut(web_sys::ErrorEvent)>::new(move |e: web_sys::ErrorEvent| {
            log::error!("packing worker: {}", e.message());
            *broken.borrow_mut() = Some(e.message());
            wake.request_repaint();
        });
        worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        worker.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        self.running = Some(Running { worker, _on_message: on_message, _on_error: on_error });
        Ok(())
    }

    /// Sends the instance of problem `name` (`bytes`, MessagePack) to be solved: its id, which
    /// its answer comes back with; a repaint comes with the answer.
    pub fn solve(&mut self, ctx: &egui::Context, name: &str, bytes: &[u8]) -> u32 {
        let id = self.next;
        self.next = self.next.wrapping_add(1);
        let posted = self.start(ctx).and_then(|()| {
            let Some(running) = &self.running else { return Err(String::new()) };
            let buffer = js_sys::Uint8Array::from(bytes).buffer();
            let msg = js_sys::Object::new();
            let _ = js_sys::Reflect::set(&msg, &"id".into(), &JsValue::from_f64(id as f64));
            let _ = js_sys::Reflect::set(&msg, &"problem".into(), &name.into());
            let _ = js_sys::Reflect::set(&msg, &"bytes".into(), &buffer);
            running.worker.post_message_with_transfer(&msg, &js_sys::Array::of1(&buffer)).map_err(|e| format!("{e:?}"))
        });
        self.sent.push(id);
        if let Err(why) = posted {
            self.inbox.borrow_mut().push((id, Err(why)));
            ctx.request_repaint();
        }
        id
    }

    /// Gives up the diagrams sent: the worker, which cannot be interrupted, is terminated.
    pub fn stop(&mut self) {
        if !self.sent.is_empty() {
            self.terminate();
        }
    }

    fn terminate(&mut self) {
        if let Some(running) = self.running.take() {
            running.worker.terminate();
        }
        self.sent.clear();
        self.broken.borrow_mut().take();
    }

    /// The answers come since the last call. A worker that failed is dropped, and the diagrams
    /// it still had fail with it.
    pub fn take(&mut self) -> Vec<Answer> {
        let mut answers = std::mem::take(&mut *self.inbox.borrow_mut());
        answers.retain(|(id, _)| self.sent.contains(id));
        self.sent.retain(|id| !answers.iter().any(|(a, _)| a == id));
        let broken = self.broken.borrow().clone();
        if let Some(why) = broken {
            answers.extend(self.sent.iter().map(|&id| (id, Err(why.clone()))));
            self.terminate();
        }
        answers
    }
}

impl Drop for Packer {
    fn drop(&mut self) {
        if let Some(running) = self.running.take() {
            running.worker.terminate();
        }
    }
}
