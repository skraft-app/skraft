//! The kernel in a web worker (docs/model/kernel.md): the browser's [`KernelService`].
//!
//! Jobs go to `kernel-worker.js` (which runs the `skraft-kernel-worker` wasm) as
//! MessagePack bytes in a transferred `ArrayBuffer`; results come back the same way and wait
//! in [`WebKernel::poll`]. The worker runs them one at a time, in order.
//!
//! A kernel panic aborts the worker's wasm: its `{ panic }` message, then `{ id, crashed }`,
//! come back. That job fails, the worker is replaced and the jobs it still had are sent to the
//! new one. If the kernel cannot load at all (`{ fatal }`), every job fails from then on.
//!
//! A job reports its progress as `{ id, progress }`. A job cancelled fails at once
//! ([`Error::Cancelled`]); the worker, which cannot be interrupted, is replaced at the next
//! poll and given the jobs left.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::{Rc, Weak};

use skraft_i18n::t;
use skraft_model::kernel::{Error, Job, JobId, JobResult, KernelService, Progress, decode, encode};
use wasm_bindgen::prelude::*;

use super::web_worker::{WebWorker, field};

/// The worker's script, next to `index.html`.
const SCRIPT: &str = "./kernel-worker.js";

pub struct WebKernel {
    inner: Rc<RefCell<Inner>>,
}

struct Inner {
    worker: Option<WebWorker>,
    /// The previous worker, terminated, and its listeners: a crash is handled inside its
    /// `on_message`, which must not be dropped while it runs. Dropped at the next replacement.
    retired: Option<WebWorker>,
    /// Jobs sent and not answered, as sent (to send again to a new worker).
    in_flight: BTreeMap<JobId, Vec<u8>>,
    ready: Vec<(JobId, JobResult)>,
    /// The latest progress of the jobs in flight.
    progress: HashMap<JobId, Progress>,
    /// A job was cancelled: the worker is replaced at the next poll.
    restart: bool,
    /// What the last panic said (it comes just before the crash it explains).
    panic: Option<String>,
    /// Why the kernel is unavailable for good.
    dead: Option<String>,
    wake: Rc<dyn Fn()>,
}

impl WebKernel {
    /// `wake` is called when a result is ready (e.g. to repaint).
    pub fn new(wake: Rc<dyn Fn()>) -> Self {
        let inner = Rc::new(RefCell::new(Inner {
            worker: None,
            retired: None,
            in_flight: BTreeMap::new(),
            ready: Vec::new(),
            progress: HashMap::new(),
            restart: false,
            panic: None,
            dead: None,
            wake,
        }));
        spawn(&inner);
        WebKernel { inner }
    }
}

impl KernelService for WebKernel {
    fn submit(&mut self, id: JobId, job: Job) {
        let mut inner = self.inner.borrow_mut();
        if let Some(why) = &inner.dead {
            let why = why.clone();
            inner.ready.push((id, Err(Error::Crashed(why))));
            return;
        }
        match encode(&job) {
            Ok(bytes) => {
                inner.post(id, &bytes);
                inner.in_flight.insert(id, bytes);
            }
            Err(e) => inner.ready.push((id, Err(Error::Crashed(t!("error.worker.send", error = e))))),
        }
    }

    fn poll(&mut self) -> Vec<(JobId, JobResult)> {
        let restart = std::mem::take(&mut self.inner.borrow_mut().restart);
        if restart {
            respawn(&self.inner);
        }
        std::mem::take(&mut self.inner.borrow_mut().ready)
    }

    fn progress(&mut self) -> Vec<(JobId, Progress)> {
        self.inner.borrow_mut().progress.drain().collect()
    }

    fn cancel(&mut self, id: JobId) {
        let mut inner = self.inner.borrow_mut();
        if inner.in_flight.remove(&id).is_some() {
            inner.progress.remove(&id);
            inner.ready.push((id, Err(Error::Cancelled)));
            inner.restart = true;
        }
    }
}

impl Drop for WebKernel {
    fn drop(&mut self) {
        if let Some(w) = self.inner.borrow_mut().worker.take() {
            w.terminate();
        }
    }
}

impl Inner {
    /// Sends a job: a copy of its bytes, whose buffer is transferred.
    fn post(&self, id: JobId, bytes: &[u8]) {
        let Some(worker) = &self.worker else { return };
        if let Err(e) = worker.post(&[("id", JsValue::from_f64(id as f64))], bytes) {
            log::error!("kernel worker: post failed: {e:?}");
        }
    }

    /// Every job in flight fails with `why`.
    fn fail_all(&mut self, why: &str) {
        for id in std::mem::take(&mut self.in_flight).into_keys() {
            self.ready.push((id, Err(Error::Crashed(why.to_owned()))));
        }
    }
}

/// Starts a worker (again), listening to it.
fn spawn(inner: &Rc<RefCell<Inner>>) {
    let weak = Rc::downgrade(inner);
    let on_message = move |data: JsValue| on_message(&weak, data);
    let weak = Rc::downgrade(inner);
    let on_error = move |message: String| {
        // The script itself failed (not found, not a module…): no kernel.
        let Some(inner) = weak.upgrade() else { return };
        let why = t!("error.worker.failed", error = message);
        let wake = {
            let mut i = inner.borrow_mut();
            i.fail_all(&why);
            i.dead = Some(why);
            i.wake.clone()
        };
        wake();
    };
    match WebWorker::start(SCRIPT, true, on_message, on_error) {
        Ok(worker) => inner.borrow_mut().worker = Some(worker),
        Err(e) => {
            let mut i = inner.borrow_mut();
            let why = t!("error.worker.start", error = format!("{e:?}"));
            i.fail_all(&why);
            i.dead = Some(why);
        }
    }
}

fn on_message(weak: &Weak<RefCell<Inner>>, data: JsValue) {
    let Some(inner) = weak.upgrade() else { return };
    let get = |k: &str| field(&data, k);
    let mut respawn = false;
    {
        let mut i = inner.borrow_mut();
        if let Some(p) = get("panic") {
            i.panic = p.as_string();
            return;
        }
        if let Some(f) = get("fatal") {
            let why = t!("error.worker.load", error = f.as_string().unwrap_or_default());
            log::error!("{why}");
            i.fail_all(&why);
            i.dead = Some(why);
        } else if let Some(id) = get("id").and_then(|v| v.as_f64()).map(|v| v as JobId) {
            if let Some(p) = get("progress") {
                if i.in_flight.contains_key(&id)
                    && let Ok(p) = decode::<Progress>(&js_sys::Uint8Array::new(&p).to_vec())
                {
                    i.progress.insert(id, p);
                    let wake = i.wake.clone();
                    drop(i);
                    wake();
                }
                return;
            }
            if i.in_flight.remove(&id).is_none() {
                return;
            }
            i.progress.remove(&id);
            let result = if let Some(bytes) = get("bytes") {
                let bytes = js_sys::Uint8Array::new(&bytes).to_vec();
                decode::<JobResult>(&bytes).unwrap_or_else(|e| Err(Error::Crashed(t!("error.worker.unreadable_reply", error = e))))
            } else {
                let crashed = get("crashed").and_then(|v| v.as_string()).unwrap_or_default();
                let why = i.panic.take().unwrap_or(crashed);
                log::error!("kernel worker crashed on job {id}: {why}");
                respawn = true;
                Err(Error::Crashed(why))
            };
            i.ready.push((id, result));
        } else {
            return;
        }
    }
    if respawn {
        // The trapped wasm may be in any state: a new worker takes over what was left.
        self::respawn(&inner);
    }
    let wake = inner.borrow().wake.clone();
    wake();
}

/// A new worker in place of the one running, given the jobs in flight again.
fn respawn(inner: &Rc<RefCell<Inner>>) {
    let old = inner.borrow_mut().worker.take();
    if let Some(w) = &old {
        w.terminate();
    }
    // Kept: this may run inside its `on_message`.
    inner.borrow_mut().retired = old;
    spawn(inner);
    let i = inner.borrow();
    for (id, bytes) in &i.in_flight {
        i.post(*id, bytes);
    }
}
