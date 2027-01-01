//! The modified documents saved automatically, and offered back after an app gone without
//! closing them (docs/io/autosave.md). Their files: `system::autosave`.

use std::collections::HashMap;

use super::*;
use crate::kit::widgets::ModalBox;
use crate::system::autosave::{Found, Meta, Recovered, Store};

/// How long a document stays unchanged before it is saved: a burst of changes writes it once.
pub(super) const AFTER: f64 = 3.0;

#[derive(Default)]
pub(super) struct Autosave {
    /// This app's session; none where it cannot be (no OPFS, a folder not writable).
    store: Option<Store>,
    /// The history revision each document was last written at.
    written: HashMap<DocId, u64>,
    /// The revision each document was last seen at, and since when (egui's time).
    seen: HashMap<DocId, (u64, f64)>,
    /// What the apps gone left, once looked for.
    found: Found,
    /// Asked about: « Récupérer » or « Ignorer ».
    asking: Option<Vec<Recovered>>,
}

impl Autosave {
    /// This app's session, and the search for what the apps gone left.
    pub(super) fn start(ctx: &egui::Context) -> Self {
        let store = Store::start();
        let found = Found::default();
        if let Some(s) = &store {
            s.find_orphans(&found, ctx);
        }
        Self { store, found, ..Self::default() }
    }

    /// Waits for the documents to be written, the app about to end.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn finish(&mut self) {
        if let Some(s) = &mut self.store {
            s.finish();
        }
    }

    /// The app quits, its documents answered for: its session goes.
    pub(super) fn close(&mut self) {
        if let Some(s) = self.store.take() {
            s.close();
        }
    }
}

/// What a crash report says died: the message of its `panic:` (`trap:`, `gpu:` on the web),
/// cut.
fn crash_summary(report: &str) -> String {
    let mut lines = report.lines().skip_while(|l| !["panic:", "trap:", "gpu:"].iter().any(|k| l.starts_with(k)));
    let first = lines.next().unwrap_or_default();
    // Its kind is the report's, not the user's.
    let mut out = first.split_once(": ").map_or(first, |(_, rest)| rest).to_owned();
    // The web's panic: « panicked at file:line:column: », the message on the next line; the
    // place stays in the report.
    if out.ends_with(':')
        && let Some(next) = lines.next()
    {
        out = next.to_owned();
    }
    match out.char_indices().nth(200) {
        Some((at, _)) => format!("{}…", &out[..at]),
        None => out,
    }
}

/// A GitHub issue prefilled with `report` (cleaned when read), for the user to complete and
/// send; its whole report goes to the clipboard (`system::report::issue_url`).
fn issue_url(report: &str) -> String {
    let title = t!("recovery.issue_title", error = crash_summary(report).chars().take(80).collect::<String>());
    crate::system::report::issue_url(
        &format!("{}/issues/new", crate::REPOSITORY),
        &title,
        &t!("recovery.issue_public"),
        &t!("recovery.issue_intro"),
        report,
        &t!("recovery.issue_cut"),
    )
}

/// A document as listed: its file's name; one never saved, its tab's name as a file's
/// (« Sans titre.skraft »).
fn shown_name(meta: &Meta) -> String {
    let extension = format!(".{}", crate::system::file::EXTENSION);
    if meta.path.is_none() && !meta.name.ends_with(&extension) { format!("{}{extension}", meta.name) } else { meta.name.clone() }
}

/// The time since `saved` (seconds since 1970), as said in a list: « il y a 5 min ».
fn ago(saved: u64) -> String {
    use crate::system::dates::Span;
    match crate::system::dates::span(crate::system::dates::now().saturating_sub(saved)) {
        Span::Seconds(_) => t!("recovery.just_now"),
        Span::Minutes(n) => t!("recovery.minutes_ago", n = n),
        Span::Hours(n) => t!("recovery.hours_ago", n = n),
        Span::Days(n) => t!("recovery.days_ago", n = n),
    }
}

impl SkraftApp {
    /// Each frame: the modified documents unchanged for `after` seconds ([`AFTER`]), nothing computing, written;
    /// the others' files dropped (saved, unmodified again, closed). A frame is asked for when
    /// the next one is due.
    pub(super) fn autosave_documents(&mut self, ctx: &egui::Context, after: f64) {
        let Autosave { store: Some(store), written, seen, .. } = &mut self.autosave else { return };
        let now = ctx.input(|i| i.time);
        let open: Vec<DocId> = self.docs.iter().map(|d| d.id).collect();
        written.retain(|id, _| {
            let keep = open.contains(id);
            if !keep {
                store.remove(*id);
            }
            keep
        });
        seen.retain(|id, _| open.contains(id));
        for d in self.docs.iter() {
            if !d.modified() {
                if written.remove(&d.id).is_some() {
                    store.remove(d.id);
                }
                seen.remove(&d.id);
                continue;
            }
            let revision = d.editor.history().revision();
            if written.get(&d.id) == Some(&revision) {
                continue;
            }
            let since = seen.entry(d.id).or_insert((revision, now));
            if since.0 != revision {
                *since = (revision, now);
            }
            let wait = after - (now - since.1);
            if wait > 0.0 || d.editor.busy() || d.editor.is_importing() {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait.max(0.5)));
                continue;
            }
            let view = Self::file_view_of(d);
            match d.editor.document().to_file_pictured(&view, d.thumbnail.as_deref()) {
                Ok(bytes) => {
                    let meta = Meta { path: d.path.clone(), name: d.name(), saved: crate::system::dates::now() };
                    store.write(d.id, bytes, meta);
                }
                Err(e) => log::warn!("autosave of {}: {e}", d.name()),
            }
            written.insert(d.id, revision);
        }
    }

    /// « Récupérer le travail non enregistré », once the apps gone are found to have left
    /// documents: Récupérer opens them, modified; Ignorer deletes them; a click beside the
    /// box leaves them for the next launch.
    pub(super) fn recovery_prompt(&mut self, ctx: &egui::Context) {
        if self.autosave.asking.is_none() {
            let found = self.autosave.found.lock().ok().and_then(|mut f| f.take());
            match found {
                Some(docs) if !docs.is_empty() => self.autosave.asking = Some(docs),
                _ => return,
            }
        }
        let Some(docs) = &self.autosave.asking else { return };
        // The crash that left them, if one did: its cause first, part of the explanation; the
        // report sent from the foot (docs/io/autosave.md).
        let crash = docs.iter().find_map(|r| r.crash.clone());
        let mut chosen = None;
        let modal = ModalBox::question(egui::Id::unique("recovery_prompt"), 420.0, t!("recovery.title")).show(ctx, |m| {
            m.body(|ui| {
                match &crash {
                    Some(report) => {
                        ui.label(t!("recovery.crashed"));
                        ui.weak(crash_summary(report));
                        ui.add_space(8.0);
                        ui.label(t!("recovery.unsaved"));
                    }
                    None => {
                        ui.label(t!("recovery.closed"));
                    }
                }
                for r in docs {
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        ui.label(crate::kit::style::bold(ui, shown_name(&r.meta)));
                        if r.meta.saved > 0 {
                            ui.weak(ago(r.meta.saved));
                        }
                    });
                }
                ui.add_space(8.0);
                ui.label(t!("recovery.ask"));
            });
            m.foot(|ui| {
                if let Some(report) = &crash {
                    let send = crate::kit::widgets::TextButton::new(t!("recovery.report")).show(ui);
                    if send.on_hover_text(t!("recovery.report_hint")).clicked() {
                        ui.ctx().copy_text(report.clone());
                        crate::system::open::url(ui.ctx(), issue_url(report));
                    }
                }
                match crate::kit::widgets::confirm_buttons(ui, "recovery", t!("recovery.recover"), true, t!("recovery.ignore")) {
                    Some(crate::kit::widgets::Confirm::Ok) => chosen = Some(true),
                    Some(crate::kit::widgets::Confirm::Cancel) => chosen = Some(false),
                    None => {}
                }
            });
        });
        if ui_key(ctx, egui::Key::Enter) {
            chosen = chosen.or(Some(true));
        }
        let later = modal.cancelled() && chosen.is_none();
        let Some(recover) = chosen else {
            if later {
                self.autosave.asking = None;
            }
            return;
        };
        let Some(docs) = self.autosave.asking.take() else { return };
        let mut sessions: Vec<String> = docs.iter().map(|r| r.session.clone()).collect();
        sessions.sort();
        sessions.dedup();
        if recover {
            for r in docs {
                self.recover(r);
            }
        }
        if let Some(store) = &self.autosave.store {
            store.discard(&sessions);
        }
    }

    /// Opens `r` modified, in place of its file's tab if that one is unmodified, and saves it at
    /// once in this app's session: the one it came from goes.
    fn recover(&mut self, r: Recovered) {
        let doc = match Document::from_file(&r.bytes) {
            Ok(doc) => doc,
            Err(e) => {
                self.toasts.push(Note::error(t!("toast.open_failed", file = r.meta.name), e.to_string()));
                return;
            }
        };
        if let Some(i) = r.meta.path.as_deref().and_then(|p| self.docs.find_path(p))
            && self.docs.get(i).is_some_and(|d| !d.modified())
        {
            self.close_now(i);
        }
        let before: Vec<DocId> = self.docs.iter().map(|d| d.id).collect();
        let source = match &r.meta.path {
            Some(path) => Source::File(path.clone()),
            // The name it came with, out of a ZIP archive.
            None if file::is_skraft(&r.meta.name) => Source::Named(r.meta.name.clone()),
            None => Source::New,
        };
        self.open_document(doc, source, &Document::file_view(&r.bytes));
        let Some(d) = self.docs.iter_mut().find(|d| !before.contains(&d.id)) else { return };
        d.thumbnail = Document::file_thumbnail(std::io::Cursor::new(&r.bytes)).map(Into::into);
        // Modified: a revision its history never reaches.
        d.saved_at = u64::MAX;
        let (id, revision) = (d.id, d.editor.history().revision());
        if let Some(store) = &self.autosave.store {
            store.write(id, r.bytes, Meta { saved: crate::system::dates::now(), ..r.meta });
            self.autosave.written.insert(id, revision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crash_is_summed_up_by_its_message() {
        let desktop = "Skraft 0.0.16 (macos-aarch64) — 2026-12-15\npanic: boom\nat a.rs:1:2\n\nbacktrace:\n…";
        assert_eq!(crash_summary(desktop), "boom");
        let web = "Skraft 0.0.16\n2026-12-15T10:13:27Z\nMozilla\nGPU: apple\n\npanic: panicked at a.rs:1:2:\nboom\n\nError\n    at …";
        assert_eq!(crash_summary(web), "boom");
        assert_eq!(crash_summary("gpu: Device lost"), "Device lost");
    }
}
