//! What Move and Rotate carry (docs/tools/selection.md): taken from their picker at the first
//! click, left out of the inferences while it moves (unless copying: the original stays in
//! place), then moved or copied: what was done kept for a value typed after it
//! (docs/tools/interaction.md#the-previous-tool).

use skraft_model::{EntityPath, GuidePath, Id};

use super::again::{Made, keep_made, made_again};
use super::pick::Picker;
use crate::scene::Owner;
use crate::tools::{Command, Cx, Motion, MotionStep};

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

    /// This carried by `motion`, applied, and what was done kept in `done` for a value typed
    /// after it (`sense`: the sense the cursor turned in): moved, the selection kept (taken
    /// again, the next click starts again); copied (`copy`), the selection let go, the tool
    /// picking again (OCL's restart). The tool then restarts (`Command::Restart`), kept as the
    /// previous one.
    pub(in crate::tools) fn applied(
        self,
        cx: &Cx<'_>,
        copy: bool,
        motion: Motion,
        sense: f64,
        done: &mut Option<Made<MotionStep>>,
    ) -> Vec<Command> {
        let Carried { entities, paths, guides } = self;
        let moved = if paths.is_empty() && guides.is_empty() { cx.moved() } else { cx.moved_deep(&paths, &guides) };
        let step = MotionStep { moved, entities, motion, copy, repeat: None, sense };
        let mut out = vec![Command::Apply(step.operation())];
        if copy {
            out.push(Command::Select(Vec::new()));
        }
        keep_made(out, Some(step), done)
    }
}

/// The move or turn `done` done again as the step `again` reads from it (a value typed after
/// it, docs/tools/interaction.md#the-previous-tool; none: not taken, kept as it is): its
/// operation in place of the one applied, one undo step ([`made_again`]).
pub(in crate::tools) fn done_again(
    done: &mut Option<Made<MotionStep>>,
    again: impl FnOnce(&MotionStep) -> Option<MotionStep>,
) -> Vec<Command> {
    let Some(before) = done.take() else { return Vec::new() };
    let Some(step) = again(&before.step) else {
        *done = Some(before);
        return Vec::new();
    };
    let out = keep_made(vec![Command::Apply(step.operation())], Some(step), done);
    made_again(out, before, done)
}
