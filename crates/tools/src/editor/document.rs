//! The document side of the editor: operations started, run by the kernel, finished or
//! abandoned; undo, redo, opening a file; the scene kept in step (docs/model/kernel.md).

use glam::{DAffine3, DVec3};
use skraft_i18n::t;
use skraft_model::kernel::{Error as KernelError, Job, JobId, Output, Quality, Task};
use web_time::Instant;

use super::journal::{Event, JobKind, Step};
use skraft_model::{Applied, Document, EntityPath, ExportFormat, History, ImportError, Operation, Outcome, Prepared, Primitive};

use super::{Editor, NoticeKind};

/// What follows an operation applied.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum After {
    Nothing,
    /// What the operation before it left it ([`Outcome::then`]): done in that one's undo step.
    InStep,
    /// Select what it created, if anything.
    Select,
    /// Gather what it created; the whole gathered is selected once the queue is empty.
    Collect,
    /// A batch at parent modules (« Dégrouper » under « Pièces », docs/tools/selection.md):
    /// what it created and is still there selected by its paths.
    SelectDeep,
    /// A paste done in place: select what it made, then carry it from this point (world) at
    /// the cursor (docs/tools/copy-paste.md).
    Carry(DVec3),
    /// Nothing selected once it lands (a tool picking again, docs/tools/selection.md): the selection kept
    /// until then, its ghost held while the kernel computes.
    LetGo,
    /// A drawing tool's: nothing selected, the quick tools' card offered on what it made
    /// (docs/tools/quick-tools.md); a new part's name asked (`Some(true)`) or offered by a toast
    /// (`Some(false)`, docs/tools/quick-tools.md).
    Card {
        ask_name: Option<bool>,
    },
    /// Select what it created, and offer to name it by a toast: the module or the composition of
    /// bodies just made (docs/tools/quick-tools.md#naming-what-was-just-made).
    SelectNamed,
    /// One operation of « Rendre unique »: what it gave its own definition gathered, offered to
    /// be named once the queue is empty (docs/tools/quick-tools.md#naming-what-was-just-made).
    Unique,
}

/// A job of [`Editor::crash_kernel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Probe {
    /// Panics on purpose.
    Crash,
    /// Sent right behind it: must come through anyway.
    Next,
}

/// The operation the kernel is working on.
pub(super) struct Pending {
    pub(super) job: JobId,
    pub(super) op: Operation,
    pub(super) after: After,
    /// It replaces the last step (`Command::Replace`): computed on the state before it, the
    /// document shown unchanged until it lands.
    pub(super) replaces: bool,
    /// The job sent (kept for the journal: a failure's repro) and when.
    pub(super) sent: Job,
    /// What its first pass hands its second (the slabs and panels it took from those previewed,
    /// the tasks it recorded).
    pub(super) first: skraft_model::FirstPass,
    pub(super) at: Instant,
    /// Who asked for it: the journal notes its outcome as theirs.
    pub(super) origin: super::journal::Origin,
}

/// The file offered for what is named `name`.
pub(crate) fn file_name(name: &str, extension: &str) -> String {
    format!("{}.{extension}", skraft_kernel::as_file_name(name))
}

impl Editor {
    // ---- document ------------------------------------------------------------------------------

    /// Applies `op`, or starts it if it needs the kernel: `Ok(None)`, the result comes with a
    /// later [`Editor::poll`]. On failure the status bar says why and nothing changes.
    pub fn apply(&mut self, op: Operation) -> Result<Option<Outcome>, String> {
        self.start(op, After::Nothing, false)
    }

    /// Applies `op` as [`Editor::apply`], followed by `after`; `replaces`: in place of the last
    /// step (`Command::Replace`, docs/tools/interaction.md#the-previous-tool), computed on the
    /// state before it while the document shown stays as it is.
    pub(super) fn start(&mut self, op: Operation, after: After, replaces: bool) -> Result<Option<Outcome>, String> {
        if self.pending.is_some() {
            let msg = t!("status.busy");
            self.notify(NoticeKind::Warning, msg.clone(), None);
            return Err(msg);
        }
        match self.base(replaces).prepare(&op) {
            Err(e) => Err(self.failed(op, after, e.to_string())),
            Ok(Prepared::Done(applied)) => {
                let outcome = self.finish(op, *applied, after, replaces);
                // What it left to the operation following it, started now as the kernel's are.
                if matches!(self.queue.front(), Some((_, After::InStep))) {
                    self.pump();
                }
                Ok(Some(outcome))
            }
            Ok(Prepared::Kernel(job, first)) => {
                let id = self.job_id();
                self.pending = Some(Pending {
                    job: id,
                    op,
                    after,
                    replaces,
                    sent: job.clone(),
                    first,
                    at: Instant::now(),
                    origin: self.journal.origin().clone(),
                });
                self.last = None;
                self.kernel.submit(id, job);
                // A kernel run inline has answered already.
                self.poll();
                match &self.pending {
                    Some(p) if p.job == id => Ok(None),
                    _ => self.last.take().map_or(Ok(None), |r| r.map(Some)),
                }
            }
        }
    }

    /// The document an operation is computed on: the current one, or the one before the last
    /// step for one replacing it (`Command::Replace` checked there is one).
    fn base(&self, replaces: bool) -> &Document {
        match self.history.previous() {
            Some(before) if replaces => before,
            _ => self.document(),
        }
    }

    pub(super) fn job_id(&mut self) -> JobId {
        self.next_job += 1;
        self.next_job
    }

    /// Records `applied` (`op` done) in the history — in place of the last step, `replaces` —
    /// and follows up.
    pub(super) fn finish(&mut self, op: Operation, applied: Applied, after: After, replaces: bool) -> Outcome {
        let Applied { document, mut outcome, displays } = applied;
        let then = outcome.then.take();
        let name_again = self.name_again.take();
        let carried = matches!(after, After::Carry(_)).then(|| op.clone());
        // A part made in another module (« Dessiner dans », docs/tools/draw-options.md): its path there.
        let made_in = match &op {
            Operation::At { parent, op, .. } if matches!(**op, Operation::AddPrimitive { .. } | Operation::DrawPrimitive { .. }) => {
                Some(parent.clone())
            }
            _ => None,
        };
        // « Grouper » under « Pièces »: what it made selected by its path.
        let deep_parent = match (&op, after) {
            (Operation::At { parent, .. }, After::SelectNamed) => Some(parent.clone()),
            _ => None,
        };
        let batch_parents: Vec<Vec<skraft_model::Id>> = match (&op, after) {
            (Operation::Batch(ops), After::SelectDeep) => ops
                .iter()
                .filter_map(|o| match o {
                    Operation::At { parent, .. } => Some(parent.clone()),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        };
        let named = match after {
            After::SelectNamed | After::Unique => super::naming::made_to_name(self.document(), &document, &op, &outcome),
            _ => Vec::new(),
        };
        let label = self.op_label(&op);
        let links_before = self.link_status.clone();
        self.unfinished = then.is_some().then(|| self.unfinished.take().unwrap_or_else(|| self.history.mark()));
        let in_step = match after {
            After::InStep => self.history.amend(document.clone()),
            _ => replaces && self.history.replace_last(document.clone(), op.clone()),
        };
        if !in_step {
            self.history.push(document, op);
        }
        // What it left to the operation following it, in its step: first in line.
        if let Some(then) = then {
            self.queue.push_front((then, After::InStep));
        }
        self.journal.log(Event::Applied { op: label, revision: self.history.revision() });
        for w in &outcome.welds {
            self.journal.log(Event::Welded { part: w.part.0, body: w.body.0, reference: w.reference.0, distance: w.distance });
        }
        for (solid, display) in displays {
            if let Err(e) = &display {
                self.notify(NoticeKind::Error, t!("notice.display_failed"), Some(e.clone()));
                let job = Job { inputs: vec![solid.clone()], tasks: vec![Task::Display { solid: 0, quality: Quality::Final }] };
                self.journal.fail(None, job, e.clone());
            }
            self.scene.insert(&solid, display);
        }
        // A paste carried at the cursor says it once, put down (docs/tools/copy-paste.md).
        if let Some(w) = outcome.warning.clone().filter(|_| !matches!(after, After::Carry(_))) {
            self.notify(NoticeKind::Warning, w.to_string(), None);
        }
        match after {
            After::SelectNamed if let Some(parent) = &deep_parent => {
                self.select_paths(outcome.created.iter().map(|id| EntityPath::new(parent.clone(), *id)).collect());
            }
            After::Select | After::SelectNamed | After::Carry(_) if !outcome.created.is_empty() => {
                self.set_selection(outcome.created.clone())
            }
            // Machinings made in an open part: selected while they are shown.
            After::Select | After::SelectNamed | After::Carry(_) if !outcome.body_occurrences.is_empty() => {
                self.set_selection(if self.showing_machinings() { outcome.body_occurrences.clone() } else { Vec::new() });
            }
            After::Collect => self.collected.extend(outcome.created.iter().copied()),
            After::SelectDeep => {
                let doc = self.document();
                let holds = |parent: &[skraft_model::Id], id| {
                    doc.context_of(parent).and_then(|c| doc.module(c)).is_ok_and(|a| a.child(id).is_some())
                };
                let paths: Vec<EntityPath> = outcome
                    .created
                    .iter()
                    .filter_map(|&id| batch_parents.iter().find(|p| holds(p, id)).map(|p| EntityPath::new(p.clone(), id)))
                    .collect();
                self.select_paths(paths);
            }
            After::LetGo => self.clear_selection(),
            _ => {}
        }
        self.overlap_tell = true;
        self.after_change();
        // A module it emptied goes with it (docs/model/data-model.md#components-parts-and-modules).
        self.drop_empty_modules(true);
        self.offer_links(&links_before, &outcome);
        match after {
            After::SelectNamed => self.offer_renaming(&named),
            After::Unique => self.made_unique.extend(named),
            _ => {}
        }
        if let After::Card { ask_name } = after {
            self.offer_card(&outcome, made_in.as_deref());
            if let Some(ask) = ask_name {
                self.offer_naming(&outcome, made_in.as_deref(), ask);
            }
            if let Some(name) = name_again {
                self.give_name_again(&outcome, made_in.as_deref(), &name);
            }
        }
        if let (After::Carry(from), Some(op)) = (after, carried) {
            self.carry(from, op);
        }
        self.follow_cursor();
        outcome
    }

    /// `op`, which needs no kernel, within the last step (`History::amend`). False, nothing done,
    /// while the kernel works or without a step to join.
    pub(super) fn ride(&mut self, op: &Operation) -> bool {
        if self.pending.is_some() {
            return false;
        }
        let Ok(Prepared::Done(applied)) = self.document().prepare(op) else { return false };
        let before = self.history.revision();
        if !self.history.amend(applied.document) {
            return false;
        }
        self.journal.log(Event::Applied { op: op.label(), revision: self.history.revision() });
        // The quick tools' card belongs to the step's state: still it.
        if let Some(card) = &mut self.card {
            card.follow(before, self.history.revision());
        }
        // So does the drawing tool done, kept to make it again (`editor/previous.rs`).
        self.follow_previous(before, self.history.revision());
        self.after_change();
        true
    }

    /// `op`, which needs no kernel, done to the current document as what follows from it alone
    /// (`History::complete`): what waits on its state (a name asked, a paste carried) still does.
    pub fn complete(&mut self, op: &Operation) {
        if let Ok(Prepared::Done(applied)) = self.document().prepare(op) {
            self.history.complete(applied.document);
            self.after_change();
        }
    }

    /// Takes away the empty modules, all but the active context (docs/model/data-model.md#components-parts-and-modules):
    /// within the last step when it is the one that emptied them (`within_last`: the step just
    /// made; else when the document before it had none such), otherwise as a step of its own —
    /// a module emptied from inside goes once left.
    pub(super) fn drop_empty_modules(&mut self, within_last: bool) {
        if self.pending.is_some() {
            return;
        }
        let keep = self.context_definition();
        let Some(op) = self.document().dropping_empty_modules(keep) else { return };
        let amend = within_last || self.history.previous().is_some_and(|d| d.dropping_empty_modules(keep).is_none());
        if amend && self.ride(&op) {
            return;
        }
        let _ = self.start(op, After::Nothing, false);
    }

    /// Once nothing is under way any more, the tool follows the cursor where it is now (a
    /// shape tool back at its first step shows its plane there).
    fn follow_cursor(&mut self) {
        if !self.busy() {
            self.rehover();
        }
    }

    /// Says why `op` failed (a step it was to replace stays). Returns the message.
    pub(super) fn fail(&mut self, op: &Operation, why: String) -> String {
        let label = self.op_label(op);
        self.journal.log(Event::Failed { op: label.clone(), error: why.clone() });
        let msg = t!("status.op_failed", op = label, error = why);
        self.name_again = None;
        self.notify(NoticeKind::Error, t!("notice.op_failed", op = label), Some(why));
        self.follow_cursor();
        msg
    }

    /// `op`, followed by `after`, failed: [`Editor::fail`]. The one following another
    /// ([`After::InStep`]) takes that one's step back, and it is that one said to have failed.
    fn failed(&mut self, op: Operation, after: After, why: String) -> String {
        let op = self.take_step_back(after).unwrap_or(op);
        self.fail(&op, why)
    }

    /// The operation following another, in its step ([`After::InStep`]), will not land: that step
    /// taken back whole — half done, its machinings would be off their links for good
    /// (docs/decisions/0092-an-operation-s-second-pass-checks-its-calls.md). The operation of the
    /// step; none, nothing done, for another `after`.
    fn take_step_back(&mut self, after: After) -> Option<Operation> {
        let mark = self.unfinished.take_if(|_| after == After::InStep)?;
        let op = self.history.undo_op().cloned();
        self.go_back(|h| {
            h.take_back(mark);
            true
        });
        op
    }

    /// Takes in what the kernel finished: the pending operation, meshes. Call every frame;
    /// returns whether anything came.
    pub fn poll(&mut self) -> bool {
        // The model stays chosen only while nothing else is, at its level.
        if !self.at_model_level_with_nothing_selected() {
            self.model_selected = false;
        }
        // The component chosen in the library, only while nothing else is and it is there.
        if self.chosen.is_some()
            && ((self.anything_selected() && self.carry.is_none())
                || self.open_part.is_some()
                || self.chosen.is_some_and(|c| self.document().component(c).is_err()))
        {
            self.chosen = None;
        }
        self.settle_chosen_material();
        // The taper node selected, refused: its limit sought (docs/tools/taper.md).
        self.update_taper_limit();
        // The part selected, whose card says its volume.
        self.update_measures();
        // How far the file being read is (the load's window shows it).
        let mut moved = false;
        for (id, p) in self.kernel.progress() {
            if let Some(load) = &mut self.load
                && load.reading == Some(id)
            {
                load.view.reading = Some(p);
                moved = true;
            }
        }
        // The display tiers the view asks for, once it stands still (docs/decisions/0088).
        moved |= self.refine_display();
        let results = self.kernel.poll();
        if results.is_empty() {
            return moved;
        }
        let mut meshed = false;
        for (id, result) in results {
            if let Some(name) = self.importing.remove(&id) {
                self.imported(&name, result);
            } else if let Some(export) = self.flat_exports.remove(&id) {
                self.message = None;
                let result = super::projected(result);
                self.write_flat(export, result.as_ref().map_err(String::as_str));
            } else if let Some(asked) = self.flat_parts.take_asked(id) {
                // Given up on, not refused: asked again while it is still wanted.
                if !matches!(result, Err(KernelError::Cancelled)) {
                    self.flat_parts.answered(asked, super::projected(result));
                }
            } else if let Some(asked) = &mut self.file_parts
                && let Some(k) = asked.take_asked(id)
            {
                asked.answered(k, super::projected(result));
                self.ask_file_parts();
            } else if let Some(name) = self.exporting.remove(&id) {
                self.exported(name, result);
            } else if self.imprint_ask.as_ref().is_some_and(|a| a.job == id) {
                self.imprint_answered(result);
            } else if self.overlap_ask.as_ref().is_some_and(|a| a.job == id) {
                self.overlaps_answered(result);
            } else if let Some(probe) = self.probes.remove(&id) {
                self.probe_report.push(match (probe, &result) {
                    (Probe::Crash, Err(e)) => t!("status.debug.crashed", error = e),
                    (Probe::Crash, Ok(_)) => t!("status.debug.not_crashed"),
                    (Probe::Next, Ok(_)) => t!("status.debug.next_done"),
                    (Probe::Next, Err(e)) => t!("status.debug.next_failed", error = e),
                });
                self.message = Some(self.probe_report.join(" — "));
                if self.probes.is_empty() {
                    self.probe_report.clear();
                }
            } else if let Some((solid, quality)) = self.meshing.remove(&id) {
                if let Some(load) = &mut self.load
                    && load.meshes.remove(&id)
                {
                    match quality {
                        Quality::Preview => load.view.previews.0 += 1,
                        Quality::Final => load.view.finals.0 += 1,
                        Quality::Tier(_) => {}
                    }
                }
                if matches!(result, Err(KernelError::Cancelled)) {
                    continue;
                }
                let display = match result {
                    Ok(mut outputs) => match outputs.pop() {
                        Some(Output::Display(d)) => d,
                        _ => Err(t!("status.unexpected_reply")),
                    },
                    Err(e) => Err(e.to_string()),
                };
                // A display tier: kept for when the view shows it (a refused one stays unasked).
                if let Quality::Tier(k) = quality {
                    self.scene.insert_tier(&solid, k, display);
                    continue;
                }
                if let Err(e) = &display {
                    let job = Job { inputs: vec![solid.clone()], tasks: vec![Task::Display { solid: 0, quality }] };
                    self.journal.log(Event::Job { what: JobKind::Mesh, ms: 0.0, error: Some(e.clone()) });
                    self.journal.fail(None, job, e.clone());
                }
                if quality == Quality::Final
                    && let Err(e) = &display
                {
                    self.notify(NoticeKind::Error, t!("notice.display_failed"), Some(e.clone()));
                }
                self.scene.insert_at(&solid, display, quality);
                meshed = true;
            } else if self.pending.as_ref().is_some_and(|p| p.job == id) {
                let Some(p) = self.pending.take() else { continue };
                // Its outcome is whoever asked for it's, whatever this frame's origin.
                let now = self.journal.origin().clone();
                self.journal.set_origin(p.origin.clone());
                self.journal_job(&p, &result);
                let applied = result.map_err(Into::into).and_then(|outputs| self.base(p.replaces).commit(&p.op, outputs, p.first.clone()));
                self.last = Some(match applied {
                    Ok(a) => Ok(self.finish(p.op, a, p.after, p.replaces)),
                    Err(e) => {
                        self.seek_steepest(&p.op, &e);
                        Err(self.failed(p.op, p.after, e.to_string()))
                    }
                });
                // The operations queued after it (a batch) are theirs too.
                self.pump();
                self.journal.set_origin(now);
                // A stretch held while computed is done: the part is drawn as it now is.
                self.held = None;
                self.held_generator = None;
                self.update_preview_mesh();
                self.update_blend_preview();
                self.update_slab_preview();
            } else if self.slab_job == Some(id) {
                self.slab_job = None;
                if let Some(asked) = self.slab_asked.clone() {
                    self.slab_done(asked, result);
                }
            } else if let Some((_, tasks)) = self.panel_job.take_if(|(j, _)| *j == id) {
                self.panel_done(tasks, result);
            } else if self.measures_done(id, &result) {
                self.update_measures();
            } else if self.projection_job.take_if(|(j, _)| *j == id).is_some() {
                self.projection_done(result);
            } else if self.blend_job == Some(id) {
                self.blend_job = None;
                self.blend_done(result);
                // An Enter waiting for it: taken now, or refused with it.
                if let Some(mods) = self.enter_waits.take() {
                    self.inside(|e| e.input_tool(crate::tools::ToolInput::Key { key: crate::tools::Key::Enter, mods }));
                }
            } else if self.limit_job == Some(id) {
                self.limit_job = None;
                self.limit_done(result);
            } else if let Some((_, title, said)) = self.steepest_failed.take_if(|(j, ..)| *j == id) {
                self.steepest_failed_done(title, said, result);
            } else if self.node_raw_job == Some(id) {
                self.node_raw_job = None;
                self.node_raw_done(result);
            }
            // Anything else was abandoned: dropped.
        }
        if meshed {
            // The document the same: only what draws the meshes changes.
            self.scene.refresh_meshes();
            self.request_meshes();
        }
        // A display tier come is drawn now, the next asked.
        self.refine_display();
        self.settle_load();
        self.settle_previous();
        true
    }

    /// Notes an operation's job back in the journal: its time, its error; a failure (an error,
    /// or bodies of a recipe skipped) with the job, to run again.
    fn journal_job(&mut self, p: &Pending, result: &skraft_model::kernel::JobResult) {
        let ms = p.at.elapsed().as_secs_f64() * 1000.0;
        let error = match result {
            Err(KernelError::Cancelled) => None,
            Err(e) => Some(e.to_string()),
            Ok(outputs) => {
                let failed: Vec<u32> = outputs
                    .iter()
                    .flat_map(|o| match o {
                        Output::Recipe { failed, .. } => failed.clone(),
                        _ => Vec::new(),
                    })
                    .collect();
                (!failed.is_empty()).then(|| format!("recipe: the bodies {failed:?} failed (skipped)"))
            }
        };
        self.journal.log(Event::Job { what: JobKind::Operation, ms, error: error.clone() });
        if let Some(e) = error {
            self.journal.fail(Some(p.op.clone()), p.sent.clone(), e);
        }
    }

    /// Starts the queued operations, one at a time; once all are done, selects what they
    /// gathered.
    pub(super) fn pump(&mut self) {
        while self.pending.is_none() {
            let Some((op, after)) = self.queue.pop_front() else { break };
            let _ = self.start(op, after, false);
        }
        if !self.busy() && !self.collected.is_empty() {
            let collected = std::mem::take(&mut self.collected);
            self.set_selection(collected);
        }
        if !self.busy() && !self.made_unique.is_empty() {
            self.offer_unique_naming();
        }
    }

    /// Esc while the kernel works: its result will be dropped, the queue too.
    pub(super) fn abandon(&mut self) {
        let Some(p) = self.pending.take() else { return };
        // Stopped: no need to compute what nobody waits for.
        self.kernel.cancel(p.job);
        self.held = None;
        self.held_generator = None;
        self.update_preview_mesh();
        self.queue.clear();
        self.collected.clear();
        self.made_unique.clear();
        self.name_again = None;
        let op = self.take_step_back(p.after).unwrap_or(p.op);
        self.notify(NoticeKind::Info, t!("notice.abandoned", op = op.label()), None);
    }

    /// The debug menu: makes the kernel panic on purpose, a job queued right behind, to check that a
    /// crash is recovered from (docs/model/kernel.md): natively the panic is caught; in
    /// the browser the worker is replaced and the job behind sent to the new one. The status
    /// bar says how both went.
    pub fn crash_kernel(&mut self) {
        let crash = self.job_id();
        self.probes.insert(crash, Probe::Crash);
        self.kernel.submit(crash, Job { inputs: Vec::new(), tasks: vec![Task::Panic { message: t!("status.debug.crash_message") }] });
        let next = self.job_id();
        self.probes.insert(next, Probe::Next);
        let sphere = Primitive::Sphere { center: DVec3::ZERO, radius: 10.0 };
        self.kernel
            .submit(next, Job { inputs: Vec::new(), tasks: vec![Task::Primitive { primitive: sphere, placement: DAffine3::IDENTITY }] });
        self.message = Some(skraft_i18n::ellipsis(t!("status.debug.crash_asked")));
        // A kernel run inline has answered already.
        self.poll();
    }

    /// Imports a file (`name`, its `bytes`) into the active context: a SketchUp file (`.skp`,
    /// docs/io/skp-import.md), else a STEP file (docs/io/step-import.md). The kernel reads
    /// it, then its content is inserted as one occurrence, selected — one step to undo. The
    /// rest of the editor stays usable meanwhile.
    pub fn import(&mut self, name: String, bytes: Vec<u8>) {
        let id = self.job_id();
        self.message = Some(skraft_i18n::ellipsis(t!("status.importing", file = name)));
        // A load of its own (none under way: the app's window keeps another from starting).
        if self.load.is_none() {
            self.begin_load(super::LoadKind::Import { name: name.clone() });
        }
        if let Some(load) = &mut self.load {
            load.reading = Some(id);
            load.view.reading = Some(skraft_model::kernel::Progress::Reading);
        }
        let skp = std::path::Path::new(&name).extension().is_some_and(|e| e.eq_ignore_ascii_case("skp"));
        let task = if skp { Task::ImportSkp { bytes } } else { Task::ImportStep { bytes } };
        self.importing.insert(id, name);
        self.kernel.submit(id, Job { inputs: Vec::new(), tasks: vec![task] });
        // A kernel run inline has answered already.
        self.poll();
    }

    /// What an export of the selection writes (docs/io/export.md): the parts and
    /// modules selected at any depth (« Pièces »), else the occurrences selected in the
    /// context, else — bodies selected in a part open — that part, whole.
    pub fn export_selection(&self) -> Vec<EntityPath> {
        if !self.deep.is_empty() {
            return self.deep.clone();
        }
        if let Some(part) = self.open_part {
            return if self.selection.is_empty() { Vec::new() } else { vec![EntityPath::new(self.context.clone(), part)] };
        }
        let doc = self.document();
        let Ok(context) = doc.module(self.context_definition()) else { return Vec::new() };
        self.selection.iter().filter(|id| context.child(**id).is_some()).map(|id| EntityPath::new(self.context.clone(), *id)).collect()
    }

    /// The export of the selection (`selection`), else of the whole model named `model`, as
    /// `format` (docs/io/export.md); none when it holds no solid.
    pub fn export_plan(&self, selection: bool, model: &str, format: ExportFormat) -> Option<skraft_model::ExportPlan> {
        let paths = if selection { self.export_selection() } else { Vec::new() };
        if selection && paths.is_empty() {
            return None;
        }
        self.document().export(&paths, model, format)
    }

    /// Writes the selection (`selection`), else the whole model named `model`, as a `format`
    /// file (docs/io/export.md), by the kernel; the app takes the bytes
    /// ([`Editor::take_exported`]).
    pub fn export(&mut self, selection: bool, model: &str, format: ExportFormat) {
        let Some(plan) = self.export_plan(selection, model, format) else {
            self.notify(NoticeKind::Error, t!("notice.export_empty"), None);
            return;
        };
        let name = file_name(&plan.name, format.extension());
        let id = self.job_id();
        self.message = Some(skraft_i18n::ellipsis(t!("status.exporting", file = name)));
        self.exporting.insert(id, name);
        self.kernel.submit(id, plan.job);
        // A kernel run inline has answered already.
        self.poll();
    }

    /// The kernel wrote the file `name`, or why not.
    fn exported(&mut self, name: String, result: skraft_model::kernel::JobResult) {
        self.message = None;
        match result.map(|mut o| o.pop()) {
            Ok(Some(Output::StepFile(text))) => self.exported.push_back((name, text.into_bytes())),
            Ok(Some(Output::MeshFile(bytes))) => self.exported.push_back((name, bytes)),
            Ok(Some(Output::SkpFile { bytes, notes })) => {
                // What the release chosen could not hold, said (skpwright's notes, in English).
                if !notes.is_empty() {
                    self.notify(NoticeKind::Warning, t!("notice.export_notes", file = name), Some(notes.join("\n")));
                }
                self.exported.push_back((name, bytes));
            }
            Ok(_) => self.notify(NoticeKind::Error, t!("notice.export_failed", file = name), Some(t!("status.unexpected_reply"))),
            Err(e) => self.notify(NoticeKind::Error, t!("notice.export_failed", file = name), Some(e.to_string())),
        }
    }

    /// A file the kernel wrote, to save where the user says: its name and bytes.
    pub fn take_exported(&mut self) -> Option<(String, Vec<u8>)> {
        self.exported.pop_front()
    }

    /// Is a file being written?
    pub fn is_exporting(&self) -> bool {
        !self.exporting.is_empty() || !self.flat_exports.is_empty() || self.file_parts.as_ref().is_some_and(|f| f.under_way())
    }

    /// Is a file being read?
    pub fn is_importing(&self) -> bool {
        !self.importing.is_empty()
    }

    /// The kernel read the file `name`: its content inserted, or why not.
    fn imported(&mut self, name: &str, result: skraft_model::kernel::JobResult) {
        // « Lecture de … » done: what came of it is a toast.
        self.message = None;
        if let Some(load) = &mut self.load {
            load.reading = None;
            load.view.reading = None;
        }
        let read = match result {
            Ok(mut outputs) => outputs.pop().map_or(Err(ImportError::Unexpected), |o| Document::from_import(&o, name)),
            Err(e) => {
                self.notify(NoticeKind::Error, t!("notice.import_failed", file = name), Some(e.to_string()));
                return;
            }
        };
        let (fragment, imported) = match read {
            Ok(r) => r,
            Err(ImportError::Empty(imported)) => {
                let excluded = imported.excluded();
                let detail = (excluded > 0).then(|| skraft_i18n::tp!("notice.import_excluded", excluded));
                self.notify(NoticeKind::Error, t!("notice.import_empty", file = name), detail);
                return;
            }
            Err(e) => {
                let why = match e {
                    ImportError::Failed(e) => e.to_string(),
                    _ => t!("status.unexpected_reply"),
                };
                self.notify(NoticeKind::Error, t!("notice.import_failed", file = name), Some(why));
                return;
            }
        };
        let (parts, excluded, hidden) = (imported.parts(), imported.excluded(), imported.hidden());
        let context = self.document().context_of(&self.context).unwrap_or(self.document().root());
        let op = Operation::Insert { context, fragment: std::sync::Arc::new(fragment), transform: DAffine3::IDENTITY };
        self.queue.push_back((op, After::Select));
        let before = self.history.revision();
        self.pump();
        // Done at once (no kernel call): a cancelled load undoes it.
        if let Some(load) = &mut self.load
            && self.history.revision() != before
        {
            load.inserted = true;
        }
        if !self.busy() {
            self.zoom_extents();
        }
        // What comes hidden, under the success: it is in the model, not in sight.
        let detail = (hidden > 0).then(|| skraft_i18n::tp!("notice.imported_hidden", hidden));
        self.notify(NoticeKind::Success, skraft_i18n::tp!("notice.imported", parts, file = name), detail);
        // What was left out, a warning of its own: under the success it went unseen.
        if excluded > 0 {
            self.notify(
                NoticeKind::Warning,
                skraft_i18n::tp!("notice.import_excluded", excluded),
                Some(t!("notice.import_excluded_detail")),
            );
        }
    }

    /// Are meshes asked of the kernel still on their way (or meshes missing, not asked yet), or
    /// the shapes a cutting diagram draws?
    pub fn meshing(&self) -> bool {
        !self.meshing.is_empty()
            || self.scene.has_missing()
            || self.node_raw_job.is_some()
            || self.imprint_ask.is_some()
            || self.overlap_ask.is_some()
            || self.flat_parts.under_way()
    }

    /// Is an operation or a preview computed, or a document's meshes? What only refines the
    /// display is not asked meanwhile: the kernel takes them first (the web's worker runs its jobs
    /// one at a time, in order).
    pub(super) fn kernel_wanted(&self) -> bool {
        self.busy() || self.previewing() || self.load.is_some()
    }

    /// Draws the display tiers the view asks for that the scene has, and asks the kernel for
    /// the others (docs/decisions/0088-display-meshes-refined-by-the-view.md). Whether a part
    /// changed tier.
    fn refine_display(&mut self) -> bool {
        let held = self.kernel_wanted();
        let in_flight =
            if held { crate::display_lod::MAX_JOBS } else { self.meshing.values().filter(|(_, q)| matches!(q, Quality::Tier(_))).count() };
        let mut asks = Vec::new();
        let lod = self.display_lod.get_mut();
        if !lod.enabled {
            // Off: the parts refined go back to their reference.
            let keys: Vec<skraft_model::Id> = self.scene.definition_meshes().map(|d| d.definition).collect();
            return keys.into_iter().fold(false, |changed, k| self.scene.show_tier(k, 0) | changed);
        }
        let changed = lod.refine(&mut self.scene, in_flight, &mut asks);
        for (solid, k) in asks {
            let id = self.job_id();
            let quality = Quality::Tier(k);
            self.meshing.insert(id, (solid.clone(), quality));
            self.kernel.submit(id, Job { inputs: vec![solid], tasks: vec![Task::Display { solid: 0, quality }] });
        }
        changed
    }

    /// Asks the kernel for the meshes the scene lacks, one job per solid. During a load, a
    /// preview of each first (all the previews asked before the final meshes: the kernel takes
    /// them in that order), counted in the load.
    pub(super) fn request_meshes(&mut self) {
        let missing = self.scene.take_missing();
        if missing.is_empty() {
            return;
        }
        let qualities: &[Quality] = if self.load.is_some() { &[Quality::Preview, Quality::Final] } else { &[Quality::Final] };
        for &quality in qualities {
            for solid in &missing {
                let id = self.job_id();
                self.meshing.insert(id, (solid.clone(), quality));
                if let Some(load) = &mut self.load {
                    load.meshes.insert(id);
                    match quality {
                        Quality::Preview => load.view.previews.1 += 1,
                        Quality::Final => load.view.finals.1 += 1,
                        Quality::Tier(_) => {}
                    }
                }
                self.kernel.submit(id, Job { inputs: vec![solid.clone()], tasks: vec![Task::Display { solid: 0, quality }] });
            }
        }
        // A kernel run inline has answered already.
        self.poll();
    }

    pub fn undo(&mut self) {
        if self.busy() {
            return;
        }
        self.note(Event::Undo, Some(Step::Undo));
        // A paste carried: undoing gives it up.
        if self.carrying() {
            self.settle_carry(true);
            return;
        }
        // The generator open's changes pending: given up first, the history untouched
        // (docs/model/generators.md#in-the-editor); its tool started again on it as it is.
        if self.generator_pending() {
            self.settle_generator_edit(true);
            let kind = self.tool.kind();
            self.inside(|e| e.switch_tool(kind));
            self.update_slab_preview();
            return;
        }
        self.go_back(History::undo);
    }

    /// The history taken back by `back` (whether it was): the tool at its first step, what
    /// follows the document following it.
    fn go_back(&mut self, back: impl FnOnce(&mut History) -> bool) {
        self.tool.reset();
        self.previous = None;
        self.clear_locks();
        if back(&mut self.history) {
            self.after_change();
            self.settle_generator_edit(true);
        }
    }

    /// Is there something to undo: a step of the history, or the generator open's changes
    /// pending?
    pub fn can_undo(&self) -> bool {
        self.generator_pending() || self.history.can_undo()
    }

    pub fn redo(&mut self) {
        if self.busy() {
            return;
        }
        self.note(Event::Redo, Some(Step::Redo));
        if self.carrying() {
            self.settle_carry(true);
            return;
        }
        self.tool.reset();
        self.previous = None;
        self.clear_locks();
        if self.history.redo() {
            self.after_change();
            self.settle_generator_edit(true);
        }
    }

    /// What the undo history holds besides the current document, estimated
    /// (docs/model/undo.md#memory-cap): the states' own B-reps and the meshes the scene keeps
    /// for them. Weighs the pairs of states new since the last call, the meshes they hold being
    /// in by then.
    pub fn history_bytes(&mut self) -> u64 {
        let scene = &self.scene;
        self.history.weigh(&|s| scene.solid_bytes(s));
        self.history.held_bytes()
    }

    /// Forgets the states of the history farthest from the current one until `bytes` are freed
    /// (as weighed), or only the last step to undo is left; the meshes of their solids go with
    /// them. Nothing while an operation computes: an array replacing a copy may bring the copy
    /// back by a redo. What was freed.
    pub fn forget_history(&mut self, bytes: u64) -> u64 {
        if self.busy() {
            return 0;
        }
        self.history_bytes();
        let (mut freed, mut steps) = (0, 0);
        while freed < bytes
            && let Some(f) = self.history.forget()
        {
            freed += f;
            steps += 1;
        }
        if steps > 0 {
            self.journal.log(Event::Forgotten { steps, bytes: freed });
            self.scene.prune();
        }
        freed
    }

    /// Replaces the document (a file opened).
    pub fn open(&mut self, doc: Document) {
        self.history = History::new(doc);
        self.has_hidden.set(None);
        // What the kernel was doing for the previous document is dropped when it comes.
        self.pending = None;
        self.unfinished = None;
        self.importing.clear();
        self.exporting.clear();
        self.flat_exports.clear();
        self.forget_projections();
        self.flat_parts = Default::default();
        self.drop_file_parts();
        self.queue.clear();
        self.collected.clear();
        self.made_unique.clear();
        self.context.clear();
        self.open_part = None;
        self.open_composition.clear();
        self.clear_selection();
        self.tool.reset();
        self.after_change();
        self.zoom_extents();
        self.views.clear();
    }

    /// Keeps the context, the open part and the selection valid, and the scene in step.
    pub(super) fn after_change(&mut self) {
        // The parts seen flat may have changed: only the one shown stays, until asked again.
        let shown = self.projection_asked.as_ref();
        self.projections.retain(|k| Some(&k.asked) == shown);
        self.flat_parts.keep_those_of(self.history.document());
        self.forget_measures();
        self.link_status = self.history.document().link_status();
        self.link_map = self.history.document().link_map();
        self.check_overlaps();
        let doc = self.history.document();
        while !self.context.is_empty() && doc.context_of(&self.context).is_err() {
            self.context.pop();
            self.open_part = None;
            self.open_composition.clear();
        }
        let ctx = doc.context_of(&self.context).unwrap_or(doc.root());
        let open = self.open_part.and_then(|id| doc.resolve_part(&EntityPath::new(self.context.clone(), id)).ok());
        if open.is_none() {
            self.open_part = None;
        }
        // A composition open no longer there (undone, ungrouped): closed, up to what still is.
        while !self.open_composition.is_empty() && self.open_part_path().is_none_or(|p| doc.resolve_container(&p).is_err()) {
            self.open_composition.pop();
        }
        if self.open_part.is_none() {
            self.open_composition.clear();
        }
        // The guides of the active context stay selected while they are shown.
        let guide_component = match &open {
            Some((part, _, _)) => *part,
            None => ctx,
        };
        let guides_shown = doc.settings().display.guides;
        let guide = |id: &skraft_model::Id| guides_shown && doc.component(guide_component).is_ok_and(|c| c.guide(*id).is_some());
        match open {
            // An open part: its machinings while shown, and its guides — those of what is open in
            // it (a composition, a generator's source, docs/decisions/0078).
            Some((_, p, _)) => {
                let open = self.open_part_path().and_then(|o| doc.resolve_container(&o).ok()).map(|(_, c, _)| c);
                let held = |id: &skraft_model::Id| open.as_ref().map_or(p.child(*id).is_some(), |c| c.child(*id).is_some());
                self.selection.retain(|id| held(id) || guide(id));
            }
            None => {
                if let Ok(a) = doc.module(ctx)
                    && !self.selection.is_empty()
                {
                    // By the module's index: the selection and the module can hold tens
                    // of thousands.
                    self.selection.retain(|id| a.child(*id).is_some() || guide(id));
                }
            }
        }
        // What is selected at any depth (docs/tools/selection.md: parts, or a module chosen in the tree
        // drop-up) that is still there, under the context and no part open.
        let context = &self.context;
        let closed = self.open_part.is_none();
        self.deep.retain(|p| closed && p.occurrences.starts_with(context) && doc.resolve(p).is_ok());
        let shown = doc.settings().display.guides;
        self.deep_guides.retain(|g| closed && shown && g.occurrences.starts_with(context) && doc.resolve_guide(g).is_ok());
        // The generator open no longer there left; else its source where its part made is now.
        self.settle_generator_edit(false);
        self.sync_scene();
    }
}

/// Keeps what the undo histories of `editors` hold together under `budget` bytes
/// (docs/model/undo.md#memory-cap): forgets the states of the first ones first — the caller
/// orders them, the documents shown least recently first. Each keeps its last step to undo; an
/// editor computing an operation is left alone this time. The bytes the histories hold after.
pub fn cap_histories(editors: &mut [&mut Editor], budget: u64) -> u64 {
    let mut held: u64 = editors.iter_mut().map(|e| e.history_bytes()).sum();
    for e in editors.iter_mut() {
        if held <= budget {
            break;
        }
        held -= e.forget_history(held - budget).min(held);
    }
    held
}
