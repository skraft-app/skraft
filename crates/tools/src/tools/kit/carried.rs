//! What Move and Rotate carry (docs/tools/selection.md): taken from their picker at the first
//! click, left out of the inferences while it moves (unless copying: the original stays in
//! place), then moved or copied, the copy made last kept for a count typed after it.

use skraft_model::{EntityPath, GuidePath, Id};

use super::pick::Picker;
use crate::scene::Owner;
use crate::tools::{Command, Cx, LastCopy, Motion};

/// What a move or a turn carries: the selection taken and, at any depth (« Parts »), its parts
/// and guides.
#[derive(Default)]
pub(in crate::tools) struct Carried {
    pub entities: Vec<Id>,
    pub paths: Vec<EntityPath>,
    pub guides: Vec<GuidePath>,
}

impl Carried {
    /// What `picker` takes now.
    pub(in crate::tools) fn taken(cx: &Cx<'_>, picker: &Picker) -> Carried {
        Carried { entities: picker.selection(cx), paths: picker.deep(cx), guides: picker.deep_guides(cx) }
    }

    /// `entities` alone (a paste carried).
    pub(in crate::tools) fn of(entities: Vec<Id>) -> Carried {
        Carried { entities, ..Default::default() }
    }

    /// Is `o` inferred on while this moves: not when it moves with it, unless copying (`copy`:
    /// the original stays in place)?
    pub(in crate::tools) fn inferred_on(&self, cx: &Cx<'_>, o: &Owner<'_>, copy: bool) -> bool {
        copy || !(cx.is_moving(o, &self.entities) || cx.is_moving_deep(o, &self.paths) || cx.is_moving_guide(o, &self.guides))
    }

    /// This carried by `motion`, applied: moved, the selection kept (taken again, the next click
    /// starts again); copied (`copy`), the copies kept in `last` for a count typed after, the
    /// selection let go, the tool picking again (OCL's restart).
    pub(in crate::tools) fn applied(self, cx: &Cx<'_>, copy: bool, motion: Motion, last: &mut Option<LastCopy>) -> Vec<Command> {
        let Carried { entities, paths, guides } = self;
        let moved = if paths.is_empty() && guides.is_empty() { cx.moved() } else { cx.moved_deep(&paths, &guides) };
        if copy {
            let copied = LastCopy::new(moved, entities, motion);
            let op = copied.op.clone();
            *last = Some(copied);
            return vec![Command::Apply(op), Command::Select(Vec::new())];
        }
        vec![Command::Apply(moved.transform(entities, motion.part(1.0)))]
    }
}
