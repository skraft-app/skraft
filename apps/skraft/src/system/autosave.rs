//! Where the modified documents are saved automatically (docs/io/autosave.md): a folder per
//! running app, its session, held by a lock while the app lives — a file lock in the local
//! data folder on the desktop, a Web Lock over a folder of the page's private file system
//! (OPFS, `web/store.js`) in the browser. A document is a `.skraft` file, `doc-<id>.skraft`,
//! and what it was, `doc-<id>.json` (its path, its name, when); `crash.txt` the report of the
//! crash that ended the app, when one did. A folder whose lock nobody holds is an app gone
//! without closing its documents: its files are offered back at the next launch, with that
//! report.
//!
//! Writing never blocks the interface: a thread of its own on the desktop, the page's promises
//! on the web, both in the order asked.

use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::docs::DocId;

/// What a document saved automatically was: the file it was opened from or saved to, its tab's
/// name, when it was written (seconds since 1970).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Meta {
    pub path: Option<String>,
    pub name: String,
    pub saved: u64,
}

/// A document an app gone left: its session, what it was, its file, the report of the crash
/// that ended that app (none: closed without its documents saved, a page left).
pub struct Recovered {
    pub session: String,
    pub meta: Meta,
    pub bytes: Vec<u8>,
    pub crash: Option<String>,
}

/// The crash report's file in a session.
const CRASH: &str = "crash.txt";

/// The documents the apps gone left, once looked for: none while the search runs (the web).
pub type Found = Arc<Mutex<Option<Vec<Recovered>>>>;

/// Now, in seconds since 1970.
pub fn now() -> u64 {
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn file_name(slot: DocId) -> String {
    format!("doc-{slot}.skraft")
}

fn meta_name(slot: DocId) -> String {
    format!("doc-{slot}.json")
}

/// The documents of a session's files (`name`, bytes): each `.skraft` with its `.json`, if
/// readable; a file without one is named after itself.
fn recovered(session: &str, files: Vec<(String, Vec<u8>)>) -> Vec<Recovered> {
    let mut metas = std::collections::HashMap::new();
    let mut docs = Vec::new();
    let mut crash = None;
    for (name, bytes) in files {
        if name == CRASH {
            // Cleaned again: a report kept by an older version, or by the web page (a trap,
            // the GPU lost) as it was.
            crash = Some(crate::system::report::cleaned(&String::from_utf8_lossy(&bytes)));
        } else if let Some(stem) = name.strip_suffix(".json") {
            if let Ok(meta) = serde_json::from_slice::<Meta>(&bytes) {
                metas.insert(stem.to_owned(), meta);
            }
        } else if let Some(stem) = name.strip_suffix(".skraft") {
            docs.push((stem.to_owned(), bytes));
        }
    }
    docs.into_iter()
        .map(|(stem, bytes)| {
            let meta = metas.remove(&stem).unwrap_or_else(|| Meta { path: None, name: stem.clone(), saved: 0 });
            Recovered { session: session.to_owned(), meta, bytes, crash: crash.clone() }
        })
        .collect()
}

#[cfg(not(target_arch = "wasm32"))]
pub use desktop::{Store, keep_crash};
#[cfg(target_arch = "wasm32")]
pub use web::Store;

#[cfg(not(target_arch = "wasm32"))]
mod desktop {
    use std::fs::File;
    use std::path::{Path, PathBuf};
    use std::sync::mpsc;

    use super::*;

    /// The sessions' folder: in the local data folder, or beside preferences of its own
    /// (`SKRAFT_PREFERENCES`: a launch apart, a developer's, a test's).
    fn root() -> Option<PathBuf> {
        match crate::prefs::own_file() {
            Some(own) => Some(own.with_extension("autosave")),
            None => Some(dirs::data_local_dir()?.join("Skraft").join("autosave")),
        }
    }

    const LOCK: &str = "lock";

    /// This app's session folder, for its crash report (`system::crash`).
    static SESSION: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

    /// Keeps `report`, the crash ending the app, in its session: how many documents it saved
    /// automatically, which the next launch offers back with it.
    pub fn keep_crash(report: &str) -> usize {
        let Some(dir) = SESSION.get() else { return 0 };
        let _ = write_whole(&dir.join(CRASH), report.as_bytes());
        std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".skraft")).count()
    }

    enum Op {
        Write { slot: DocId, bytes: Vec<u8>, meta: Meta },
        Remove { slot: DocId },
    }

    /// This app's session: its folder, held by its lock, and the thread writing there.
    pub struct Store {
        dir: PathBuf,
        lock: Option<File>,
        ops: Option<mpsc::Sender<Op>>,
        writer: Option<std::thread::JoinHandle<()>>,
    }

    /// Writes `bytes` to `path` whole or not at all: a file beside, renamed.
    fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        let part = path.with_extension("part");
        std::fs::write(&part, bytes)?;
        std::fs::rename(&part, path)
    }

    impl Store {
        /// A session of its own, its folder made and held; none when it cannot be.
        pub fn start() -> Option<Store> {
            let millis = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
            let dir = root()?.join(format!("{millis}-{}", std::process::id()));
            let held = std::fs::create_dir_all(&dir).and_then(|()| {
                let lock = File::create(dir.join(LOCK))?;
                lock.try_lock().map_err(std::io::Error::other)?;
                Ok(lock)
            });
            let lock = match held {
                Ok(lock) => lock,
                Err(e) => {
                    log::warn!("no autosave in {}: {e}", dir.display());
                    return None;
                }
            };
            let _ = SESSION.set(dir.clone());
            let (ops, queue) = mpsc::channel::<Op>();
            let at = dir.clone();
            let writer = std::thread::Builder::new()
                .name("autosave".into())
                .spawn(move || {
                    for op in queue {
                        let done = match op {
                            Op::Write { slot, bytes, meta } => write_whole(&at.join(file_name(slot)), &bytes)
                                .and_then(|()| write_whole(&at.join(meta_name(slot)), &serde_json::to_vec(&meta).unwrap_or_default())),
                            Op::Remove { slot } => {
                                let _ = std::fs::remove_file(at.join(meta_name(slot)));
                                match std::fs::remove_file(at.join(file_name(slot))) {
                                    Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
                                    _ => Ok(()),
                                }
                            }
                        };
                        if let Err(e) = done {
                            log::warn!("autosave in {}: {e}", at.display());
                        }
                    }
                })
                .ok()?;
            Some(Store { dir, lock: Some(lock), ops: Some(ops), writer: Some(writer) })
        }

        /// Saves document `slot`'s file, as `meta` says it was.
        pub fn write(&self, slot: DocId, bytes: Vec<u8>, meta: Meta) {
            if let Some(ops) = &self.ops {
                let _ = ops.send(Op::Write { slot, bytes, meta });
            }
        }

        /// Forgets document `slot`.
        pub fn remove(&self, slot: DocId) {
            if let Some(ops) = &self.ops {
                let _ = ops.send(Op::Remove { slot });
            }
        }

        /// The documents the sessions nobody holds left, into `found` (at once). A session
        /// held while it is read is not another app's to take: its lock is kept until read.
        pub fn find_orphans(&self, found: &Found, _ctx: &egui::Context) {
            let mut out = Vec::new();
            if let Some(Ok(entries)) = root().map(std::fs::read_dir) {
                for dir in entries.flatten().map(|e| e.path()).filter(|p| p.is_dir() && *p != self.dir) {
                    let lock = File::open(dir.join(LOCK));
                    if lock.as_ref().is_ok_and(|l| l.try_lock().is_err()) {
                        continue;
                    }
                    let session = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    let files = std::fs::read_dir(&dir)
                        .into_iter()
                        .flatten()
                        .flatten()
                        .filter_map(|e| Some((e.file_name().into_string().ok()?, std::fs::read(e.path()).ok()?)))
                        .collect();
                    let docs = recovered(&session, files);
                    if docs.is_empty() {
                        drop(lock);
                        let _ = std::fs::remove_dir_all(&dir);
                    }
                    out.extend(docs);
                }
            }
            if let Ok(mut f) = found.lock() {
                *f = Some(out);
            }
        }

        /// Deletes the sessions `sessions` (nobody's).
        pub fn discard(&self, sessions: &[String]) {
            let Some(root) = root() else { return };
            for s in sessions.iter().filter(|s| !s.is_empty() && !s.contains(['/', '\\', '.'])) {
                let _ = std::fs::remove_dir_all(root.join(s));
            }
        }
    }

    impl Store {
        /// The app quits, its documents answered for: its session goes, once written what was
        /// asked. Not on a drop: a panic unwinding drops the app, whose documents are then the
        /// ones to keep.
        pub fn close(mut self) {
            self.ops = None;
            if let Some(w) = self.writer.take() {
                let _ = w.join();
            }
            // The lock released first (Windows cannot remove a file open).
            self.lock = None;
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::{JsCast, JsValue};

    use super::*;

    /// The page's store (`window.skraftStore`, web/store.js).
    fn store() -> Option<JsValue> {
        let window = web_sys::window()?;
        js_sys::Reflect::get(&window, &"skraftStore".into()).ok().filter(|s| !s.is_undefined() && !s.is_null())
    }

    /// Calls the store's `method` with `args`: its promise.
    fn call(method: &str, args: &[JsValue]) -> Option<js_sys::Promise> {
        let store = store()?;
        let f = js_sys::Reflect::get(&store, &method.into()).ok()?.dyn_into::<js_sys::Function>().ok()?;
        let args: js_sys::Array = args.iter().collect();
        let out = f.apply(&store, &args).ok()?;
        // Never rejected: its failures are the page's to log (web/store.js).
        out.dyn_into::<js_sys::Promise>().ok()
    }

    /// This page's session: the name of its folder, held by its Web Lock.
    pub struct Store {
        session: String,
    }

    impl Store {
        /// A session of its own, held; none in a browser without what it needs.
        pub fn start() -> Option<Store> {
            let available = store()
                .and_then(|s| js_sys::Reflect::get(&s, &"available".into()).ok())
                .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
                .and_then(|f| f.call0(&JsValue::NULL).ok())
                .is_some_and(|v| v.as_bool() == Some(true));
            if !available {
                log::warn!("no autosave: this browser lacks OPFS or Web Locks");
                return None;
            }
            let session = format!("{}-{}", js_sys::Date::now() as u64, (js_sys::Math::random() * 1e9) as u64);
            let _held = call("hold", &[session.as_str().into()])?;
            Some(Store { session })
        }

        pub fn write(&self, slot: DocId, bytes: Vec<u8>, meta: Meta) {
            let session: JsValue = self.session.as_str().into();
            let meta = serde_json::to_vec(&meta).unwrap_or_default();
            call("write", &[session.clone(), file_name(slot).into(), js_sys::Uint8Array::from(&bytes[..]).into()]);
            call("write", &[session, meta_name(slot).into(), js_sys::Uint8Array::from(&meta[..]).into()]);
        }

        pub fn remove(&self, slot: DocId) {
            let names: js_sys::Array = [file_name(slot), meta_name(slot)].iter().map(|n| JsValue::from(n.as_str())).collect();
            call("remove", &[self.session.as_str().into(), names.into()]);
        }

        /// The documents the sessions nobody holds left, into `found` once read; a frame asked
        /// then. The sessions left empty go.
        pub fn find_orphans(&self, found: &Found, ctx: &egui::Context) {
            let Some(promise) = call("orphans", &[self.session.as_str().into()]) else { return };
            let (found, ctx) = (found.clone(), ctx.clone());
            wasm_bindgen_futures::spawn_local(async move {
                let mut out = Vec::new();
                let mut empty = Vec::new();
                if let Ok(sessions) = wasm_bindgen_futures::JsFuture::from(promise).await {
                    for s in js_sys::Array::from(&sessions).iter() {
                        let get = |o: &JsValue, k: &str| js_sys::Reflect::get(o, &k.into()).unwrap_or(JsValue::UNDEFINED);
                        let session = get(&s, "session").as_string().unwrap_or_default();
                        let files = js_sys::Array::from(&get(&s, "files"))
                            .iter()
                            .filter_map(|f| Some((get(&f, "name").as_string()?, js_sys::Uint8Array::new(&get(&f, "bytes")).to_vec())))
                            .collect();
                        let docs = recovered(&session, files);
                        if docs.is_empty() {
                            empty.push(session);
                        }
                        out.extend(docs);
                    }
                }
                if !empty.is_empty() {
                    discard(&empty);
                }
                if let Ok(mut f) = found.lock() {
                    *f = Some(out);
                }
                ctx.request_repaint();
            });
        }

        pub fn discard(&self, sessions: &[String]) {
            discard(sessions);
        }

        /// Nothing to do: the page's lock goes with it, its files with the documents closed.
        #[allow(dead_code)]
        pub fn close(self) {}
    }

    fn discard(sessions: &[String]) {
        let list: js_sys::Array = sessions.iter().map(|s| JsValue::from(s.as_str())).collect();
        call("discard", &[list.into()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_s_files_pair_a_document_with_what_it_was() {
        let meta = Meta { path: Some("/a/b.skraft".into()), name: "b.skraft".into(), saved: 7 };
        let files = vec![
            ("doc-3.json".to_owned(), serde_json::to_vec(&meta).unwrap()),
            ("doc-3.skraft".to_owned(), vec![1, 2]),
            ("doc-4.skraft".to_owned(), vec![3]),
            ("doc-5.json".to_owned(), b"{".to_vec()),
            ("lock".to_owned(), Vec::new()),
            ("crash.txt".to_owned(), b"panic: boom".to_vec()),
        ];
        let mut docs = recovered("s", files);
        docs.sort_by(|a, b| a.meta.name.cmp(&b.meta.name));
        assert_eq!(docs.len(), 2);
        assert_eq!(
            (docs[0].meta.path.as_deref(), docs[0].bytes.as_slice(), docs[0].session.as_str()),
            (Some("/a/b.skraft"), &[1u8, 2][..], "s")
        );
        assert_eq!((docs[1].meta.name.as_str(), docs[1].meta.path.as_deref()), ("doc-4", None));
        assert!(docs.iter().all(|d| d.crash.as_deref() == Some("panic: boom")));
    }
}
