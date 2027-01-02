//! What a measuring tool takes that is no selection, faces or edges: a click takes what it aims
//! at, Shift adds it or takes it off, a drag takes what it passes over (docs/tools/measure-size.md).

use glam::DVec2;

use super::super::{Cx, ToolInput};
use super::sweep::swept;
use crate::measured::Measured;

/// Something taken one by one, or several at a click.
pub(in crate::tools) trait Aimed: Clone + PartialEq {
    /// What a click at `px` takes, or a drag passing there (`sweeping`).
    fn at(cx: &Cx<'_>, px: DVec2, sweeping: bool) -> Vec<Self>;
    /// It in the world, while its solid is there and as it was.
    fn piece(&self, cx: &Cx<'_>) -> Option<Measured>;
}

/// What is taken, and the gesture taking it.
pub(in crate::tools) struct Taking<T> {
    /// What a click would take.
    pub hover: Vec<T>,
    pub taken: Vec<T>,
    drag: Option<Sweep<T>>,
}

/// A drag over them.
struct Sweep<T> {
    /// What was taken before it, left as it was by Esc.
    before: Vec<T>,
    last: DVec2,
    /// Does it take them off? None while it met none: with Shift, the first met says it, taken
    /// already or not.
    off: Option<bool>,
}

impl<T> Default for Taking<T> {
    fn default() -> Self {
        Taking { hover: Vec::new(), taken: Vec::new(), drag: None }
    }
}

impl<T: Aimed> Taking<T> {
    pub fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) {
        self.taken.retain(|t| t.piece(cx).is_some());
        match input {
            ToolInput::Hover { px } => self.hover = if self.drag.is_none() { T::at(cx, *px, false) } else { Vec::new() },
            ToolInput::DragStart { px, mods } => {
                self.hover.clear();
                self.drag = Some(Sweep { before: self.taken.clone(), last: *px, off: (!mods.toggle).then_some(false) });
                if !mods.toggle {
                    self.taken.clear();
                }
                // What it is pressed on.
                self.sweep_to(*px, cx);
            }
            ToolInput::Drag { px } => self.sweep_to(*px, cx),
            ToolInput::DragEnd { px, .. } => {
                self.sweep_to(*px, cx);
                self.drag = None;
            }
            ToolInput::Click { px, mods } => {
                self.hover = T::at(cx, *px, false);
                let aimed = self.hover.clone();
                if !mods.toggle {
                    self.taken = aimed;
                } else {
                    // Beside, it leaves what is taken.
                    let off = self.has(&aimed);
                    self.turn(aimed, off);
                }
            }
            _ => {}
        }
    }

    /// Is all of `aimed` taken?
    fn has(&self, aimed: &[T]) -> bool {
        aimed.iter().all(|t| self.taken.contains(t))
    }

    fn turn(&mut self, aimed: Vec<T>, off: bool) {
        if off {
            self.taken.retain(|t| !aimed.contains(t));
        } else {
            for t in aimed {
                if !self.taken.contains(&t) {
                    self.taken.push(t);
                }
            }
        }
    }

    /// The drag goes on up to `to`.
    fn sweep_to(&mut self, to: DVec2, cx: &Cx<'_>) {
        let Some(Sweep { last, mut off, .. }) = self.drag else { return };
        for at in swept(last, to) {
            let aimed = T::at(cx, at, true);
            if !aimed.is_empty() {
                let off = *off.get_or_insert_with(|| self.has(&aimed));
                self.turn(aimed, off);
            }
        }
        if let Some(d) = &mut self.drag {
            (d.last, d.off) = (to, off);
        }
    }

    pub fn pieces(&self, cx: &Cx<'_>) -> Vec<Measured> {
        self.taken.iter().filter_map(|t| t.piece(cx)).collect()
    }

    /// What the cursor is over and is not taken yet.
    pub fn hovered(&self) -> impl Iterator<Item = &T> {
        self.hover.iter().filter(|h| !self.taken.contains(h))
    }

    pub fn sweeping(&self) -> bool {
        self.drag.is_some()
    }

    pub fn busy(&self) -> bool {
        self.sweeping() || !self.taken.is_empty()
    }

    /// Drops the drag under way, what was taken before it back. Was there one?
    pub fn drop_drag(&mut self) -> bool {
        let Some(drag) = self.drag.take() else { return false };
        self.taken = drag.before;
        true
    }
}
