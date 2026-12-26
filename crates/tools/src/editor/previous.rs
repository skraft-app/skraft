//! The previous tool (docs/tools/interaction.md#the-previous-tool, OCL's
//! `previous_action_handler`): a tool whose operation is done is kept as it is — its context,
//! what it did — while a new one of its kind starts (`Command::Restart`), or while the creation
//! tool a quick tool handed back to waits (docs/tools/quick-tools.md). What is typed while the
//! active tool is at its first step, taking no value of its own, goes to it first: it does its operation again with the value
//! (`Command::Replace`, one undo step). Let go when the active tool starts something, on Esc, an
//! undo or a redo, another tool chosen — or when the selection or the history is no longer the
//! one it left (another step done; a name given in the creation's own step follows it).

use glam::DVec3;
use skraft_model::{EntityPath, GuidePath, Id};

use super::{Editor, NoticeKind};
use crate::tools::{Command, Tool, ToolInput, ToolKind};
use crate::vcb;

/// The tool done before the active one, and the selection it left.
pub(super) struct Previous {
    tool: Box<dyn Tool>,
    /// The history's revision and the selection once its operation was done; `None` while it is
    /// computed.
    left: Option<(u64, Selected)>,
    /// Its operation is the history's last step (not undone by a value back where it started):
    /// a value typed is played on the document before it.
    own: bool,
}

type Selected = (Vec<Id>, Vec<EntityPath>, Vec<GuidePath>);

impl Editor {
    /// `tool`, done, kept as the previous one.
    pub(super) fn keep_previous(&mut self, tool: Box<dyn Tool>) {
        self.previous = Some(Previous { tool, left: None, own: true });
        self.settle_previous();
    }

    /// The active tool's operation done: it is kept as the previous one, a new one of its kind
    /// started in its place — unless a quick tool, which hands back instead (and is kept so).
    pub(super) fn restart_tool(&mut self) {
        if self.quick_on_top() {
            return;
        }
        let fresh = self.hovered_fresh(self.tool.restarted());
        let done = std::mem::replace(&mut self.tool, fresh);
        self.keep_previous(done);
    }

    /// `tool` [`Editor::fresh`], where the cursor is at once: what it takes (the selection
    /// kept) shows before it moves.
    fn hovered_fresh(&self, tool: Box<dyn Tool>) -> Box<dyn Tool> {
        let mut fresh = self.fresh(tool);
        if let Some(px) = self.last_hover {
            let cx = self.cx_for(&*fresh);
            fresh.input(&ToolInput::Hover { px }, &cx);
        }
        fresh
    }

    /// The selection the previous tool leaves, once its operation is no longer computed.
    pub(super) fn settle_previous(&mut self) {
        if self.pending.is_some() {
            return;
        }
        let selected = (self.selection.clone(), self.deep.clone(), self.deep_guides.clone());
        let revision = self.history.revision();
        if let Some(p) = self.previous.as_mut().filter(|p| p.left.is_none()) {
            p.left = Some((revision, selected));
        }
    }

    /// The history's state the previous tool left changed in place (`before` → `now`, a name
    /// joining the creation's step): still its own.
    pub(super) fn follow_previous(&mut self, before: u64, now: u64) {
        if let Some((revision, _)) = self.previous.as_mut().and_then(|p| p.left.as_mut())
            && *revision == before
        {
            *revision = now;
        }
    }

    /// The previous tool, if what is typed goes to it now: the active tool at its first step,
    /// the selection the one it left.
    fn previous_taking(&self) -> Option<&dyn Tool> {
        // The active tool's own value at its first step first (Cuboid's distances from a corner).
        if self.tool.vcb().is_some() {
            return None;
        }
        let p = self.previous.as_ref()?;
        let (revision, (selection, deep, guides)) = p.left.as_ref()?;
        let same =
            *revision == self.history.revision() && *selection == self.selection && *deep == self.deep && *guides == self.deep_guides;
        (same && !self.tool.under_way()).then_some(&*p.tool)
    }

    /// `text` typed for the previous tool, if it takes it now: read for what it takes, then
    /// given to it (its operation done again). `false`: the active tool reads it — also what the
    /// previous tool does not read (`5x` for the shapes' offset, its options').
    pub(super) fn type_previous(&mut self, text: &str) -> bool {
        let Some(spec) = self.previous_taking().and_then(|t| t.vcb()) else { return false };
        let Ok(value) = vcb::read(&spec, text, &self.document().settings().units, &self.axes_transform()) else { return false };
        let Some(Previous { mut tool, own, .. }) = self.previous.take() else { return false };
        // Played where its operation started: on the document before its step, which it
        // replaces (its parts as they were: a part sliced is a module after).
        let doc = self.history.previous().filter(|_| own).unwrap_or(self.history.document());
        let cx = self.cx_on(&*tool, doc);
        let commands = tool.input(&ToolInput::Value(value), &cx);
        let own = match () {
            _ if commands.iter().any(|c| matches!(c, Command::Apply(_) | Command::Replace { .. })) => true,
            _ if commands.iter().any(|c| matches!(c, Command::Revert(_))) => false,
            _ => own,
        };
        let renewed = (self.tool.kind() == tool.kind() && !self.tool.under_way()).then(|| tool.restarted());
        // Kept aside while its own commands run: what they do on their way (the parts made
        // selected as they land, then let go; the active tool hovered meanwhile) does not let it go.
        for c in commands {
            self.run(c);
        }
        // The active tool, its own kind at its first step, started again from the previous one
        // once what it did is done (the selection as it leaves it): what it keeps across
        // operations is the value typed now (Slice's planes spread, Trim's last distance,
        // Stretch's measures, the copies' counts).
        if let Some(tool) = renewed {
            self.tool = self.hovered_fresh(tool);
        }
        // What it leaves noted once all its commands ran.
        self.previous = Some(Previous { tool, left: None, own });
        self.settle_previous();
        true
    }

    /// `text`, read by neither the previous tool nor the active one: why the previous tool
    /// refuses it, if it takes what is typed now.
    pub(super) fn previous_refuses(&mut self, text: &str) {
        let Some(spec) = self.previous_taking().and_then(|t| t.vcb()) else { return };
        if let Err(message) = vcb::read(&spec, text, &self.document().settings().units, &self.axes_transform()) {
            self.notify(NoticeKind::Error, message, None);
        }
    }

    /// The measurements box of the previous tool, while it takes what is typed.
    pub(super) fn previous_vcb(&self) -> Option<vcb::Vcb> {
        self.previous_taking().and_then(|t| t.vcb())
    }

    /// What the previous tool says it takes, while it takes what is typed.
    pub(super) fn previous_status(&self) -> Option<String> {
        self.previous_taking().map(|t| t.status(&self.cx_for(t))).filter(|s| !s.is_empty())
    }

    /// Where the previous tool's operation done again is, while the kernel computes it: the
    /// turning arc drawn there ([`Editor::preview`]), the view kept moving ([`Editor::tick`]).
    pub(super) fn redoing_at(&self) -> Option<DVec3> {
        let p = self.previous.as_ref()?;
        self.pending.as_ref().filter(|j| j.replaces)?;
        p.tool.working_at(&self.cx_for(&*p.tool))
    }

    /// The previous tool kept, if any (docs/tools/interaction.md#the-previous-tool).
    pub fn previous_tool(&self) -> Option<ToolKind> {
        self.previous.as_ref().map(|p| p.tool.kind())
    }
}
