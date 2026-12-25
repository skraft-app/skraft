//! The editor's part of « Effiler » (docs/tools/taper.md): the steepest taper sought for the
//! faces previewed or the node selected refused, said in the option bar, the status bar, the
//! entity info and a failure's toast; a preview kept when only its measure changes.

use skraft_i18n::t;
use skraft_model::kernel::names::NodeRefusal;
use skraft_model::{Id, Operation};

use super::{Editor, Notice, NoticeKind};
use crate::tools::{self, OptionValue, ToolKind};

impl Editor {
    /// Seeks the steepest taper when what it depends on changes (docs/tools/taper.md): of the
    /// faces the tool previews, whatever its slope, for the option bar to show it before it is
    /// reached; else of the taper node selected, refused, for the entity info.
    pub(super) fn update_taper_limit(&mut self) {
        let op = self.blend_asked.as_ref().map(|w| w.op.clone()).or_else(|| self.refused_taper());
        let asked = op.as_ref().and_then(limit_key).map(|op| (op, self.history.revision()));
        if asked == self.limit_asked {
            return;
        }
        if let Some(j) = self.limit_job.take() {
            self.kernel.cancel(j);
        }
        self.limit = None;
        if let Some((op, _)) = &asked
            && let Ok(job) = self.document().steepest_job(op)
        {
            let id = self.job_id();
            self.kernel.submit(id, job);
            self.limit_job = Some(id);
        }
        self.limit_asked = asked;
    }

    /// The steepest taper of the faces previewed, found: the option bar shows it, the status
    /// bar says it while the preview is too steep.
    pub(super) fn limit_done(&mut self, result: skraft_model::kernel::JobResult) {
        self.limit = steepest_of(result);
        self.say_limit();
    }

    /// The preview too steep, its limit known: said in the status bar.
    pub(super) fn say_limit(&mut self) {
        if let (true, Some(l)) = (self.blend_too_steep, self.limit) {
            self.blend_note = Some(skraft_model::blend_refusal(&l.refusal()));
        }
    }

    /// The steepest value the tool's option `key` takes for what it previews, once known: a
    /// taper's angle, or its inset (docs/tools/taper.md).
    pub fn tool_option_limit(&self, key: &str) -> Option<OptionValue> {
        let previewed = self.blend_asked.is_some() && self.tool.kind() == ToolKind::Taper;
        let l = self.limit.filter(|_| previewed && self.limit_asked.is_some())?;
        match key {
            tools::taper::ANGLE_OPTION => Some(OptionValue::Angle(l.angle)),
            tools::taper::INSET_OPTION => Some(OptionValue::Length(l.inset)),
            _ => None,
        }
    }

    /// The operation `op` failed with `e`: a taper too steep has its steepest angle sought, for
    /// its toast to say when found ([`Editor::steepest_failed_done`]).
    pub(super) fn seek_steepest(&mut self, op: &Operation, e: &skraft_model::Error) {
        if !matches!(e, skraft_model::Error::Blend(NodeRefusal::TooSteep { angle: None, .. })) {
            return;
        }
        if let Some((j, ..)) = self.steepest_failed.take() {
            self.kernel.cancel(j);
        }
        if let Ok(job) = self.document().steepest_job(op) {
            let id = self.job_id();
            self.kernel.submit(id, job);
            self.steepest_failed = Some((id, t!("notice.op_failed", op = op.label()), e.to_string()));
        }
    }

    /// The steepest angle of a taper failed, found: its toast says it instead.
    pub(super) fn steepest_failed_done(&mut self, title: String, said: String, result: skraft_model::kernel::JobResult) {
        if let Some(l) = steepest_of(result) {
            let detail = skraft_model::blend_refusal(&l.refusal());
            self.push_notice(Notice {
                kind: NoticeKind::Error,
                title,
                detail: Some(detail),
                action: None,
                also: None,
                replaces: Some(said),
            });
        }
    }
}

/// The steepest taper a [`skraft_model::kernel::Task::Steepest`] found, if it did.
fn steepest_of(result: skraft_model::kernel::JobResult) -> Option<skraft_model::kernel::names::TaperLimit> {
    match result.ok()?.pop()? {
        skraft_model::kernel::Output::Steepest(angle) => angle,
        _ => None,
    }
}

impl Editor {
    /// The taper node selected alone in the open part, refused as too steep (a stretch made
    /// its faces longer: docs/tools/taper.md): the change of it that keeps it as it is.
    fn refused_taper(&self) -> Option<Operation> {
        let [id] = self.selection() else { return None };
        let target = self.open_part_path()?;
        let (_, p, _) = self.document().resolve_container(&target).ok()?;
        if !matches!(p.refusal_of(*id), Some(NodeRefusal::TooSteep { .. })) {
            return None;
        }
        let b = p.child(*id)?;
        let op = p.body(b.body)?.op()?.taper()?;
        let (angle, inset, scope) = (op.angle, op.inset, self.part_scope());
        Some(Operation::SetTaper { target, occurrence: *id, angle, inset, pull: None, picks: Vec::new(), scope })
    }

    /// The steepest taper the taper node `id` selected, refused, builds at, once known: what
    /// the entity info offers to take (docs/tools/taper.md).
    pub fn node_limit(&self, id: Id) -> Option<skraft_model::kernel::names::TaperLimit> {
        match (&self.blend_asked, &self.limit_asked) {
            (None, Some((Operation::SetTaper { occurrence, picks, .. }, _))) if *occurrence == id && picks.is_empty() => self.limit,
            _ => None,
        }
    }
}

/// The shape `op` makes, whichever occurrences it goes to and whatever measure it keeps: a taper's inset dropped, its angle (the
/// shape's, the tool keeps it so) to a billionth of a degree.
pub(super) fn shape_of(op: &Operation) -> Operation {
    let mut op = op.clone();
    if let Operation::Blend { scope, .. } | Operation::Taper { scope, .. } = &mut op {
        *scope = skraft_model::Scope::All;
    }
    if let Operation::Taper { angle, inset, .. } | Operation::SetTaper { angle, inset, .. } = &mut op {
        *inset = None;
        *angle = (*angle * 1e9).round() / 1e9;
    }
    op
}

/// What the steepest taper of `op` depends on ([`Operation::Taper`], [`Operation::SetTaper`]):
/// its faces and the way it leans, neither its slope nor its scope — the operation with an angle
/// of its sign.
fn limit_key(op: &Operation) -> Option<Operation> {
    let mut op = op.clone();
    let (Operation::Taper { angle, inset, .. } | Operation::SetTaper { angle, inset, .. }) = &mut op else { return None };
    *angle = inset.unwrap_or(*angle).signum();
    *inset = None;
    if let Operation::Taper { scope, .. } = &mut op {
        *scope = skraft_model::Scope::All;
    }
    Some(op)
}
