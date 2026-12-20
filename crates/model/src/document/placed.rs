//! What the scene places: the parts and guides at their world places, the components listed,
//! the parts a change moved — and how each shows.

use std::sync::Arc;

use glam::DAffine3;
use skraft_kernel::Solid;

use crate::{FastMap, FastSet};

use super::{ComponentKind, ComponentOccurrence, Document, EntityPath, Family, Guide, Id, MAX_DEPTH, Source};

/// [`Document::placed_changes`]'s walk: what it compares with, and what it found.
struct ChangesWalk<'a> {
    before: &'a Document,
    touched: &'a [Id],
    /// By component: does it differ from `before`'s, itself or below?
    dirty: FastMap<Id, bool>,
    out: Vec<(PlacedPart, Id, DAffine3)>,
}

/// A part placed in the scene, by [`Document::placed_parts`].
#[derive(Clone, Debug)]
pub struct PlacedPart {
    pub path: EntityPath,
    pub part: Id,
    /// Part to world.
    pub transform: DAffine3,
    pub shape: Arc<Solid>,
    /// The part's material ([`Part::material`]), what is counted.
    pub material: Option<Id>,
    /// The part's finish ([`Part::finish`]).
    pub finish: Option<Id>,
    /// The deepest hidden occurrence of its path, by its index in the path (the occurrence
    /// itself last): none when nothing along it is hidden.
    pub hidden_at: Option<u32>,
}

impl PlacedPart {
    /// What it shows where its faces have nothing of their own ([`Part::shown`]).
    pub fn shown(&self) -> Seen {
        Seen { under: self.material, over: self.finish }
    }
}

/// An occurrence the parts list counts ([`Document::listed`]): a part made, or a component
/// bought.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    pub path: EntityPath,
    pub component: Id,
    /// Placed mirrored in the world: an odd number of mirrors along its path (the sign of its
    /// placement's determinant).
    pub mirrored: bool,
}

/// What a part or a face shows (docs/render/look.md#palette-and-materials): what is under — a
/// covering or a material, else the theme's default — and the finish over it, if any.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Seen {
    pub under: Option<Id>,
    pub over: Option<Id>,
}

impl Seen {
    /// Nothing: the theme's default.
    pub const NONE: Seen = Seen { under: None, over: None };

    pub fn is_none(&self) -> bool {
        *self == Seen::NONE
    }

    /// The item named by `id`, as what is seen: a finish over nothing, else what is under.
    pub fn of(doc: &Document, id: Option<Id>) -> Seen {
        match id.and_then(|m| doc.material(m).ok().map(|x| (m, x.family()))) {
            Some((m, Family::Finish)) => Seen { under: None, over: Some(m) },
            Some((m, _)) => Seen { under: Some(m), over: None },
            None => Seen::NONE,
        }
    }

    /// The item on top: the finish, else what is under.
    pub fn top(&self) -> Option<Id> {
        self.over.or(self.under)
    }

    /// The items it names.
    pub fn ids(&self) -> impl Iterator<Item = Id> {
        self.under.into_iter().chain(self.over)
    }
}

/// A guide placed in the scene, by [`Document::placed_guides`].
#[derive(Clone, Debug)]
pub struct PlacedGuide {
    /// The occurrences from the root to the component holding it (empty: the root's).
    pub path: Vec<Id>,
    pub component: Id,
    /// The component's axes to world.
    pub transform: DAffine3,
    pub guide: Guide,
    /// The deepest hidden occurrence of `path`, by its index there: none when nothing along
    /// it is hidden.
    pub hidden_at: Option<u32>,
}

impl Document {
    /// Every part of the scene, placed: a part of a module with three occurrences appears
    /// three times.
    pub fn placed_parts(&self) -> Vec<PlacedPart> {
        let mut out = Vec::new();
        self.walk(self.root, &mut Vec::new(), DAffine3::IDENTITY, None, &mut out, 0, None);
        out
    }

    /// The parts placed below `module`, in its axes (`transform`: part to module), their
    /// paths from it.
    pub fn parts_below(&self, module: Id) -> Vec<PlacedPart> {
        let mut out = Vec::new();
        self.walk(module, &mut Vec::new(), DAffine3::IDENTITY, None, &mut out, 0, None);
        out
    }

    /// The parts shown below `module`, as [`Document::parts_below`] places them, the first
    /// `max` of them: nothing under a hidden occurrence, which is not gone through. What a
    /// picture of it draws (its thumbnail, docs/ui/components-library.md#thumbnails).
    pub fn shown_parts_below(&self, module: Id, max: usize) -> Vec<PlacedPart> {
        let mut out = Vec::new();
        self.walk(module, &mut Vec::new(), DAffine3::IDENTITY, None, &mut out, 0, Some(max));
        out
    }

    /// What the parts list counts (docs/ui/parts-list.md#rows), in the model's order: each
    /// occurrence of a part made, and of a component bought, part or module, not gone through;
    /// nothing of an existing one. A hidden occurrence is left out, with all it holds, as
    /// OpenCutList leaves out what is hidden.
    pub fn listed(&self) -> Vec<Listed> {
        fn walk(doc: &Document, module: Id, path: &mut Vec<Id>, mirrored: bool, out: &mut Vec<Listed>) {
            let Ok(a) = doc.module(module) else { return };
            if path.len() > MAX_DEPTH {
                return;
            }
            for o in a.occurrences.iter().filter(|o| !o.hidden) {
                let Ok(c) = doc.component(o.component) else { continue };
                let mirrored = mirrored ^ (o.transform.matrix3.determinant() < 0.0);
                match (c.source, &c.kind) {
                    (Source::Existing, _) => {}
                    (Source::Bought, _) | (Source::Made, ComponentKind::Part(_)) => {
                        out.push(Listed { path: EntityPath::new(path.clone(), o.id), component: c.id, mirrored });
                    }
                    (Source::Made, ComponentKind::Module(_)) => {
                        path.push(o.id);
                        walk(doc, c.id, path, mirrored, out);
                        path.pop();
                    }
                }
            }
        }
        let mut out = Vec::new();
        walk(self, self.root, &mut Vec::new(), false, &mut out);
        out
    }

    /// The parts `self` places otherwise than `before` does at the same path — another part,
    /// the same one changed (its component not `before`'s, or one of `touched`), or elsewhere —
    /// as `self` places them, each with what `before` placed there (part and part-to-world).
    /// Paths `before` lacks are left out. What both share (the same components, unchanged down
    /// the tree, placed alike) is skipped whole: a change to a few occurrences of a large model
    /// costs a pass over the modules holding them, not a walk of every placement.
    pub fn placed_changes(&self, before: &Document, touched: &[Id]) -> Vec<(PlacedPart, Id, DAffine3)> {
        let mut walk = ChangesWalk { before, touched, dirty: FastMap::default(), out: Vec::new() };
        let t = DAffine3::IDENTITY;
        self.walk_changes(&mut walk, (self.root, before.root), &mut Vec::new(), (t, t), None, 0);
        walk.out
    }

    /// Does `id` differ from `before`'s, or hold (at any depth) a component that does?
    fn dirty(&self, walk: &mut ChangesWalk<'_>, id: Id, depth: usize) -> bool {
        if let Some(d) = walk.dirty.get(&id) {
            return *d;
        }
        let d = depth > MAX_DEPTH
            || walk.touched.contains(&id)
            || match (self.components.get(&id), walk.before.components.get(&id)) {
                (Some(c), Some(cb)) if Arc::ptr_eq(c, cb) => match &c.kind {
                    ComponentKind::Part(_) => false,
                    ComponentKind::Module(a) => a.occurrences.iter().any(|o| self.dirty(walk, o.component, depth + 1)),
                },
                _ => true,
            };
        walk.dirty.insert(id, d);
        d
    }

    fn walk_changes(
        &self,
        walk: &mut ChangesWalk<'_>,
        (module, was): (Id, Id),
        path: &mut Vec<Id>,
        (t, tb): (DAffine3, DAffine3),
        hidden_at: Option<u32>,
        depth: usize,
    ) {
        let before = walk.before;
        let (Ok(a), Ok(b)) = (self.module(module), before.module(was)) else { return };
        if depth > MAX_DEPTH {
            return;
        }
        // Occurrences keep their order: matched by place, else (some added or removed) by id.
        let mut by_id: Option<FastMap<Id, &ComponentOccurrence>> = None;
        // Placed alike above: an occurrence left as it was is placed alike (no product to
        // work out). Neighbours often share their component: the last one found unchanged.
        let same_above = t == tb;
        let mut unchanged: Option<Id> = None;
        for (i, o) in a.occurrences.iter().enumerate() {
            let ob = match b.occurrences.get(i) {
                Some(ob) if ob.id == o.id => ob,
                _ => match by_id.get_or_insert_with(|| b.occurrences.iter().map(|o| (o.id, o)).collect()).get(&o.id) {
                    Some(ob) => *ob,
                    None => continue,
                },
            };
            let mut clean = |c: Id| {
                if unchanged == Some(c) {
                    return true;
                }
                let clean = !self.dirty(walk, c, depth + 1);
                if clean {
                    unchanged = Some(c);
                }
                clean
            };
            if o.component == ob.component && same_above && o.transform == ob.transform && clean(o.component) {
                continue;
            }
            let (t, tb) = (t * o.transform, tb * ob.transform);
            if o.component == ob.component && t.abs_diff_eq(tb, 1e-9) && clean(o.component) {
                continue;
            }
            let (Ok(c), Ok(cb)) = (self.component(o.component), before.component(ob.component)) else { continue };
            let hidden_at = if o.hidden { Some(depth as u32) } else { hidden_at };
            match (&c.kind, &cb.kind) {
                (ComponentKind::Part(p), ComponentKind::Part(_)) => walk.out.push((
                    PlacedPart {
                        path: EntityPath::new(path.clone(), o.id),
                        part: c.id,
                        transform: t,
                        shape: p.shape().clone(),
                        material: p.material,
                        finish: p.finish,
                        hidden_at,
                    },
                    cb.id,
                    tb,
                )),
                (ComponentKind::Module(_), ComponentKind::Module(_)) => {
                    path.push(o.id);
                    self.walk_changes(walk, (c.id, cb.id), path, (t, tb), hidden_at, depth + 1);
                    path.pop();
                }
                _ => {}
            }
        }
    }

    /// `hidden_at`: the deepest hidden occurrence ([`PlacedPart::hidden_at`]) coming from the
    /// occurrences above. `shown`: only the parts shown, the hidden occurrences not gone
    /// through, until `out` holds that many.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn walk(
        &self,
        module: Id,
        path: &mut Vec<Id>,
        t: DAffine3,
        hidden_at: Option<u32>,
        out: &mut Vec<PlacedPart>,
        depth: usize,
        shown: Option<usize>,
    ) {
        let Ok(a) = self.module(module) else { return };
        if depth > MAX_DEPTH {
            return;
        }
        for o in &a.occurrences {
            if let Some(max) = shown {
                if out.len() >= max {
                    return;
                }
                if o.hidden {
                    continue;
                }
            }
            let Ok(c) = self.component(o.component) else { continue };
            let t = t * o.transform;
            let hidden_at = if o.hidden { Some(depth as u32) } else { hidden_at };
            match &c.kind {
                ComponentKind::Part(p) => out.push(PlacedPart {
                    path: EntityPath::new(path.clone(), o.id),
                    part: c.id,
                    transform: t,
                    shape: p.shape().clone(),
                    material: p.material,
                    finish: p.finish,
                    hidden_at,
                }),
                ComponentKind::Module(_) => {
                    path.push(o.id);
                    self.walk(c.id, path, t, hidden_at, out, depth + 1, shown);
                    path.pop();
                }
            }
        }
    }

    /// Every component's guides as the scene shows them: the root's, then each occurrence's
    /// down the tree, a part's in each of its occurrences.
    pub fn placed_guides(&self) -> Vec<PlacedGuide> {
        self.placed_guides_under(&[])
    }

    /// The guides of the component `occurrences` leads to and of everything under it, placed
    /// as [`Self::placed_guides`] does (its paths from the root): an active context's own
    /// and those below it (docs/tools/tape-measure.md#guides-in-the-document). None when the
    /// path no longer leads anywhere.
    pub fn placed_guides_under(&self, occurrences: &[Id]) -> Vec<PlacedGuide> {
        // Most models have none: no walk of every occurrence for them.
        if self.components.values().all(|c| c.guides.is_empty()) {
            return Vec::new();
        }
        let (mut at, mut t, mut hidden_at) = (self.root, DAffine3::IDENTITY, None);
        for (i, &id) in occurrences.iter().enumerate() {
            let Some(o) = self.module(at).ok().and_then(|m| m.occurrence(id)) else { return Vec::new() };
            if o.hidden {
                hidden_at = Some(i as u32);
            }
            (at, t) = (o.component, t * o.transform);
        }
        let mut out = Vec::new();
        self.walk_guides(at, &mut occurrences.to_vec(), t, hidden_at, &mut out, occurrences.len());
        out
    }

    /// Has the component `occurrences` leads to, or one under it, any guide? Each definition
    /// looked at once, stopping at the first: cheap enough for a command's state, drawn each
    /// frame (« Supprimer les guides », docs/tools/tape-measure.md#guides-in-the-document).
    pub fn has_guides_under(&self, occurrences: &[Id]) -> bool {
        let Ok((start, _)) = self.component_at(occurrences) else { return false };
        let mut seen = FastSet::default();
        let mut stack = vec![start];
        while let Some(id) = stack.pop() {
            let Ok(c) = self.component(id) else { continue };
            if !c.guides.is_empty() {
                return true;
            }
            if let ComponentKind::Module(m) = &c.kind {
                stack.extend(m.occurrences.iter().map(|o| o.component).filter(|&c| seen.insert(c)));
            }
        }
        false
    }

    fn walk_guides(
        &self,
        component: Id,
        path: &mut Vec<Id>,
        t: DAffine3,
        hidden_at: Option<u32>,
        out: &mut Vec<PlacedGuide>,
        depth: usize,
    ) {
        let Ok(c) = self.component(component) else { return };
        if depth > MAX_DEPTH {
            return;
        }
        for g in &c.guides {
            out.push(PlacedGuide { path: path.clone(), component, transform: t, guide: g.clone(), hidden_at });
        }
        if let ComponentKind::Module(a) = &c.kind {
            for o in &a.occurrences {
                path.push(o.id);
                let hidden_at = if o.hidden { Some(depth as u32) } else { hidden_at };
                self.walk_guides(o.component, path, t * o.transform, hidden_at, out, depth + 1);
                path.pop();
            }
        }
    }
}
