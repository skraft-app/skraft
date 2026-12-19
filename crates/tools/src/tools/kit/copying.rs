//! What the copy tools (docs/tools/copy-array.md) share around their handle: what is picked and
//! aimed at, the copies made — kept for the value typed after them, which makes them again
//! (docs/tools/interaction.md#the-previous-tool) —, the mirror's key.
//! Each tool keeps where its copies go and how it shows them.

use skraft_i18n::t;
use skraft_model::Operation;

use crate::infer::Inference;
use crate::tools::kit::again::{Made, keep_made};
use crate::tools::kit::handle::{MIRROR, Memo, Target};
use crate::tools::kit::pick::Picker;
use crate::tools::{Command, Cursor, Cx, Key, OptionValue, ToolInput};
use crate::vcb::Repeat;

/// A copy tool's picking and its copies made, `L` what it keeps of them.
#[derive(Clone)]
pub(in crate::tools) struct Copying<L> {
    pub picker: Picker,
    memo: Memo,
    pub snap: Option<Inference>,
    /// The copies made: the tool is then the previous one, a value typed after them making them
    /// again.
    pub done: Option<Made<L>>,
    /// There was something to copy at the last input (for the hints).
    pub aimed: bool,
}

impl<L> Default for Copying<L> {
    fn default() -> Self {
        Copying { picker: Picker::default(), memo: Memo::default(), snap: None, done: None, aimed: false }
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

    /// Shift released: the selection made is taken.
    pub fn shift_released(&mut self, cx: &Cx<'_>) {
        self.picker.shift_released(cx);
    }

    /// The target at this input.
    pub fn aim(&mut self, cx: &Cx<'_>) -> Option<Target> {
        let target = self.target(cx);
        self.aimed = target.is_some();
        target
    }

    /// An input while nothing is aimed at: it picks.
    pub fn pick(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.picker.input(input, cx).0
    }

    /// The copies made by `op`, `step` kept for a value typed after them (OCL lets them go: the
    /// next tool picks something else).
    pub fn made(&mut self, step: L, op: Operation) -> Vec<Command> {
        self.picker.drop();
        self.snap = None;
        keep_made(vec![Command::Apply(op), Command::Select(Vec::new())], Some(step), &mut self.done)
    }

    /// Everything let go: nothing aimed at any more, no longer busy (a quick tool then hands
    /// back).
    pub fn forget(&mut self) {
        self.picker.drop();
        self.snap = None;
        self.aimed = false;
    }

    pub fn leave(&mut self) {
        self.snap = None;
        self.picker.leave();
    }

    pub fn busy(&self) -> bool {
        self.aimed || self.picker.busy()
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

/// A copy tool as the previous tool (docs/tools/interaction.md#the-previous-tool): a value typed
/// after its copies makes them again, in their place — its `retype` from the step kept in
/// `self.replaying` (its `Last`, what it keeps of them) — through the shared
/// [`Replays`](crate::tools::kit::again::Replays).
macro_rules! copying_replays {
    ($tool:ty) => {
        impl crate::tools::kit::again::Replays for $tool {
            type Step = Last;
            fn made(&mut self) -> &mut Option<crate::tools::kit::again::Made<Last>> {
                &mut self.base.done
            }
            fn resume(&mut self, step: &Last) {
                self.replaying = Some(step.clone());
            }
            fn settle(&mut self) {
                self.replaying = None;
            }
            fn play(&mut self, input: &crate::tools::ToolInput, cx: &crate::tools::Cx<'_>) -> Vec<crate::tools::Command> {
                match input {
                    crate::tools::ToolInput::Value(v) => self.retype(cx, v),
                    _ => Vec::new(),
                }
            }
        }
    };
}
pub(in crate::tools) use copying_replays;

/// The copies a count asks for.
pub(in crate::tools) fn count(r: Repeat) -> u32 {
    match r {
        Repeat::Times(n) | Repeat::Divide(n) => n,
    }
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
