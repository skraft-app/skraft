//! What the copy tools (docs/tools/copy-array.md) share around their handle: what is picked and
//! aimed at, the copies last made and the value typed that makes them again, the mirror's key.
//! Each tool keeps where its copies go and how it shows them.

use skraft_i18n::t;
use skraft_model::Operation;

use crate::infer::Inference;
use crate::tools::kit::handle::{MIRROR, Memo, Target};
use crate::tools::kit::pick::Picker;
use crate::tools::{Command, Cursor, Cx, Key, OptionValue, ToolInput};
use crate::vcb::Repeat;

/// A copy tool's picking and its last copies, `L` what it keeps of them.
#[derive(Clone)]
pub(in crate::tools) struct Copying<L> {
    pub picker: Picker,
    memo: Memo,
    pub snap: Option<Inference>,
    /// The copies just made: a value typed then makes them again.
    pub last: Option<L>,
    /// There was something to copy at the last input (for the hints).
    pub aimed: bool,
}

impl<L> Default for Copying<L> {
    fn default() -> Self {
        Copying { picker: Picker::default(), memo: Memo::default(), snap: None, last: None, aimed: false }
    }
}

impl<L> Copying<L> {
    /// What is copied, once it is taken.
    pub fn target(&self, cx: &Cx<'_>) -> Option<Target> {
        if !self.picker.aims() {
            return None;
        }
        self.memo.target(cx)
    }

    /// Shift released: the selection made is taken, the last copies let go.
    pub fn shift_released(&mut self, cx: &Cx<'_>) {
        if self.picker.shift_released(cx) {
            self.last = None;
        }
    }

    /// The target at this input.
    pub fn aim(&mut self, cx: &Cx<'_>) -> Option<Target> {
        let target = self.target(cx);
        self.aimed = target.is_some();
        target
    }

    /// An input while nothing is aimed at: it picks.
    pub fn pick(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.picker.input_forgetting(input, cx, &mut self.last)
    }

    /// The copies made (OCL lets them go: the next click picks something else).
    pub fn made(&mut self, last: L, op: Operation) -> Vec<Command> {
        self.last = Some(last);
        self.picker.drop();
        self.snap = None;
        vec![Command::Apply(op), Command::Select(Vec::new())]
    }

    /// Everything let go: nothing aimed at any more, no longer busy (a quick tool then hands
    /// back).
    pub fn forget(&mut self) {
        self.picker.drop();
        self.snap = None;
        self.last = None;
        self.aimed = false;
    }

    pub fn leave(&mut self) {
        self.snap = None;
        self.picker.leave();
    }

    pub fn busy(&self) -> bool {
        self.aimed || self.picker.busy() || self.last.is_some()
    }

    /// The cursor: `pick`'s while picking, then `placing`.
    pub fn cursor(&self, cx: &Cx<'_>, pick: Cursor, placing: Cursor) -> Option<Cursor> {
        Some(if self.aimed { placing } else { self.picker.cursor(cx, pick) })
    }
}

/// The methods of [`Tool`](crate::tools::Tool) a copy tool answers from its `base`, a [`Copying`].
macro_rules! copying_tool {
    () => {
        fn busy(&self) -> bool {
            self.base.busy()
        }

        fn picks_first(&self) -> bool {
            true
        }

        /// Nothing aimed at: a click picks what to copy (also once copies are made).
        fn picking(&self) -> bool {
            !self.base.aimed
        }

        fn picks_parts(&self) -> bool {
            true
        }

        fn dropped(&self) -> bool {
            self.base.picker.dropped()
        }
    };
}
pub(in crate::tools) use copying_tool;

/// The [`Tool`] methods the copy tools placing their copies by a point aimed along their handle
/// answer alike — « Copier en ligne », « Copier en grille »; « Distribuer » takes two points —,
/// from their base (`self.base`) and the end aimed at (`self.end`).
macro_rules! handle_copy_tool {
    () => {
        fn copying(&self) -> bool {
            true
        }

        /// While placing (OCL's `STATE_HANDLE`).
        fn takes_counts(&self) -> bool {
            self.base.aimed
        }

        /// Picking, a drag draws a selection rectangle; then, it places where it is released.
        fn drag_clicks(&self) -> DragClicks {
            if self.base.aimed { DragClicks::Release } else { DragClicks::No }
        }

        fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
            crate::tools::kit::handle::options(cx, &[Measure::Outside, Measure::Centered, Measure::Inside], true)
        }

        fn set_option(&mut self, key: &str, _: &OptionValue) {
            // Other axes, another box: the handle starts again from its centre.
            if key == crate::tools::kit::handle::AXES {
                self.end = None;
                self.base.snap = None;
            }
        }

        fn leave(&mut self) {
            self.end = None;
            self.base.leave();
        }

        fn back(&mut self) {
            if self.base.picker.back() {
                return;
            }
            self.base.forget();
            self.end = None;
        }
    };
}
pub(in crate::tools) use handle_copy_tool;

/// The copies a count asks for.
pub(in crate::tools) fn count(r: Repeat) -> u32 {
    match r {
        Repeat::Times(n) | Repeat::Divide(n) => n,
    }
}

/// The copies made again by `op`, which replaces `last` in the history.
pub(in crate::tools) fn redone(last: &mut Operation, op: Operation) -> Vec<Command> {
    let previous = std::mem::replace(last, op.clone());
    vec![Command::Replace { previous: Box::new(previous), op: Box::new(op) }, Command::Select(Vec::new())]
}

/// The copy modifier tapped toggles the mirror (OCL's Alt / Command), which warns when it would
/// make `several` copies.
pub(in crate::tools) fn mirror_key(input: &ToolInput, cx: &Cx<'_>, several: bool) -> Option<Vec<Command>> {
    let ToolInput::Key { key: Key::Copy, .. } = input else { return None };
    let on = !cx.toggle(MIRROR);
    let mut out = vec![Command::SetOption { key: MIRROR, value: OptionValue::Toggle(on) }];
    if on && several {
        out.push(crate::tools::warn(t!("tool.handle.say.mirror_one")));
    }
    Some(out)
}

/// OCL's warning: the mirror makes one copy only.
pub(in crate::tools) fn mirror_warning(cx: &Cx<'_>, several: bool) -> Option<Command> {
    (cx.toggle(MIRROR) && several).then(|| crate::tools::warn(t!("tool.handle.say.mirror_one")))
}
