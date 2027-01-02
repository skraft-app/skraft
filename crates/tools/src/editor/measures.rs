//! The solids measured in the background (docs/model/kernel.md#measures): those the tool asks
//! for ([`Tool::measured`](crate::tools::Tool::measured)) and the part or module selected, whose
//! card says its volume and its mass. Each measured once, the measures kept with its solid.

use std::sync::Arc;

use glam::DAffine3;
use skraft_model::Id;
use skraft_model::kernel::{Job, JobId, JobResult, Output, Solid, Task};

use super::Editor;
use crate::measured::{Measured, Of};

/// What a component measures, said on its card.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ComponentSize {
    /// None until it is measured.
    pub volume: Option<f64>,
    pub mass: Option<f64>,
    /// Do the materials of all its parts give a density: has it a mass?
    pub weighs: bool,
    /// It holds no part (shown).
    pub empty: bool,
}

/// [`ComponentSize`], and what it is worked out from.
pub(crate) struct Told {
    /// The document's revision, the scene's generation, the component.
    key: (u64, u64, Id),
    pieces: Vec<Measured>,
    size: ComponentSize,
}

/// The job measuring, and what the kernel failed to measure.
#[derive(Default)]
pub(crate) struct Measuring {
    job: Option<(JobId, Vec<Arc<Solid>>, f64)>,
    pub(super) failed: Vec<Arc<Solid>>,
}

impl Measuring {
    /// Since when it measures ([`crate::tools::Cx::now`]'s clock).
    pub(super) fn since(&self) -> Option<f64> {
        self.job.as_ref().map(|j| j.2)
    }
}

fn holds(list: &[Arc<Solid>], s: &Arc<Solid>) -> bool {
    list.iter().any(|o| Arc::ptr_eq(o, s))
}

impl Editor {
    /// The component whose card is shown, when one is selected alone: its volume is said there.
    fn component_told(&self) -> Option<Id> {
        if self.open_part.is_some() {
            return None;
        }
        // Chosen in the library, its card the same.
        if let Some(c) = self.chosen_component() {
            return Some(c);
        }
        let doc = self.document();
        let (context, id) = match (self.deep_selection(), self.selection()) {
            ([], [id]) => (self.context_definition(), *id),
            ([p], []) => (doc.context_of(&p.occurrences).ok()?, p.entity),
            _ => return None,
        };
        Some(doc.module(context).ok()?.child(id)?.component)
    }

    /// What the component `id` measures: a part's solid, or a module's parts, those hidden in it
    /// left out as the parts list leaves them out.
    pub fn component_size(&self, id: Id) -> ComponentSize {
        self.with_told(id, |t| t.size)
    }

    /// `f` of the pieces and the size of the component `id`, kept while the scene stays: asked at
    /// each frame, a module may place thousands of parts.
    fn with_told<T>(&self, id: Id, f: impl Fn(&Told) -> T) -> T {
        let (doc, scene) = (self.document(), self.scene());
        let key = (self.history.revision(), scene.generation(), id);
        let mut kept = self.told.borrow_mut();
        if kept.as_ref().is_none_or(|t| t.key != key) {
            let whole = |part, shape, to_world| Measured { part, shape, to_world, of: Of::Whole };
            let pieces: Vec<Measured> = match doc.part(id) {
                Ok(p) => vec![whole(id, p.shape().clone(), DAffine3::IDENTITY)],
                Err(_) => doc.shown_parts_below(id, usize::MAX).into_iter().map(|p| whole(p.part, p.shape, p.transform)).collect(),
            };
            // An empty part has no box.
            let pieces: Vec<Measured> = pieces.into_iter().filter(|p| scene.box_of(&p.shape).is_some()).collect();
            let empty = pieces.is_empty();
            let weighs = Measured::weigh(&pieces, doc, scene);
            *kept = Some(Told { key, pieces, size: ComponentSize { weighs, empty, ..Default::default() } });
        }
        let t = kept.as_mut().expect("just filled");
        // Not known yet: until the kernel has measured each.
        if t.size.volume.is_none()
            && let Some(s) = Measured::total(&t.pieces, doc, scene)
        {
            (t.size.volume, t.size.mass) = (Some(s.volume), s.mass);
        }
        f(t)
    }

    /// Is something the tool shows being measured? The selected component's card waits without a word.
    pub(super) fn tool_measures(&self) -> bool {
        self.measuring.job.as_ref().is_some_and(|(_, solids, _)| self.tool.measured(&self.cx()).iter().any(|s| holds(solids, s)))
    }

    /// Has the kernel measure what is asked for and not measured yet, one job at a time; the one
    /// running dropped when nothing it measures is asked for any more.
    pub(super) fn update_measures(&mut self) {
        let mut wanted = self.tool.measured(&self.cx());
        // A load goes first: its card waits for the end.
        if let Some(c) = self.component_told().filter(|_| self.loading().is_none()) {
            // Known, nothing to ask for.
            wanted.extend(self.with_told(c, |t| match t.size.volume {
                Some(_) => Vec::new(),
                None => t.pieces.iter().map(|p| p.shape.clone()).collect::<Vec<_>>(),
            }));
        }
        if let Some((job, solids, _)) = &self.measuring.job {
            if wanted.iter().any(|s| holds(solids, s)) {
                return;
            }
            let job = *job;
            self.kernel.cancel(job);
            self.measuring.job = None;
        }
        let mut inputs: Vec<Arc<Solid>> = Vec::new();
        for s in wanted {
            if s.known_measures().is_none() && !holds(&self.measuring.failed, &s) && !holds(&inputs, &s) {
                inputs.push(s);
            }
        }
        if inputs.is_empty() {
            return;
        }
        let tasks = (0..inputs.len() as u32).map(|solid| Task::Measure { solid }).collect();
        let id = self.job_id();
        self.measuring.job = Some((id, inputs.clone(), self.now));
        self.kernel.submit(id, Job { inputs, tasks });
    }

    /// `result`, if `id` is the job measuring: kept with the solids.
    pub(super) fn measures_done(&mut self, id: JobId, result: &JobResult) -> bool {
        let Some((_, solids, _)) = self.measuring.job.take_if(|j| j.0 == id) else { return false };
        for (k, s) in solids.into_iter().enumerate() {
            match result.as_ref().ok().and_then(|o| o.get(k)) {
                Some(Output::Measures(Ok(m))) => s.keep_measures(m.clone()),
                _ => self.measuring.failed.push(s),
            }
        }
        true
    }

    /// Lets go of what could not be measured, the document changed.
    pub(super) fn forget_measures(&mut self) {
        self.measuring.failed.clear();
    }
}
