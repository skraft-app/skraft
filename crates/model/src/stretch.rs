//! Stretching a part or a module (docs/tools/stretch.md), after OpenCutList's
//! split and apply workers (`common_stretch_split_worker.rb`, `common_stretch_apply_worker.rb`).
//!
//! The stretch is given in the axes of the component the target occurrence places. Walking
//! down from it, each occurrence is
//! - **moved** when its content lies in sections that move alike: only its placement changes,
//!   its component is not touched; a component locked along the axis (its `Behavior`) is a
//!   block, always moved — with the section holding its origin, even across a cutter;
//! - else **stretched**: a part has its recipe stretched (`stretch_part`), a module has its
//!   occurrences walked in turn — each component in its own axes, the stretch brought there
//!   ([`Stretch::in_frame`]). Its **origin follows its anchor**, the section holding the end of
//!   its extent nearest the origin (OCL's `section_def` of a split container): the occurrence
//!   moves as that section, the content by the rest; every occurrence of the component the walk
//!   does not reach moves as much in its own axes (OCL's back translation of extern instances),
//!   showing the same change.
//!
//! What a component becomes is set by what the stretch does to **each of its pieces** — the
//! move of each vertex, edge and face of its parts, of each occurrence moved whole, of each
//! guide (OCL's md5 of section deltas) — along its axis turned the canonical way, from the
//! first piece's move: wherever the cutters fall between the same pieces, and for a copy turned
//! half round or mirrored, the same change. Two occurrences taking the same keep one component
//! — the one that differs only by a move along the axis moved by it; otherwise each change is a
//! component of its own (docs/model/data-model.md). Under
//! "all occurrences" the change most occurrences take is made in place (the occurrences
//! elsewhere show it), the others go to copies — all of them when the tree also reaches the
//! component unchanged (an occurrence only moved, or below one: OCL's `make_unique_c`); under
//! "only this one" the path is made the target's own first, and a change goes to a copy
//! whenever the component shows elsewhere too.

use crate::twins::Twins;
use crate::{FastMap, FastSet};

use glam::{DAffine3, DVec3};
use skraft_kernel::Stretch;

#[cfg(doc)]
use crate::document::StretchMask;
use crate::document::{ComponentKind, Document, EntityPath, GuideShape, Id, MAX_DEPTH, Occurrence};
use crate::{Error, Result, Scope};

/// A part stretched by an operation: the part as it is after it (the same, or a copy), the part
/// it was, and the stretch it took in its axes. What a preview draws in its stead.
#[derive(Clone, Debug, PartialEq)]
pub struct StretchedPart {
    pub part: Id,
    pub from: Id,
    pub stretch: Stretch,
}

/// A component's change: the component, and what the stretch does to each piece of it —
/// rounded, its axis made to point the canonical way, taken from the first piece's move (OCL's
/// md5 of section deltas, signed by `_axis_sign`). Two stretches with one key give one shape up
/// to a move along the axis: wherever the cutters fall between the same pieces, and for a copy
/// turned half round or mirrored, stretched alike.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Key {
    component: Id,
    numbers: Vec<i64>,
}

/// The stretch within `lo..=hi` along its axis: the cutters outside dropped, with the moves of
/// the sections they bounded.
pub(crate) fn within(s: &Stretch, lo: f64, hi: f64) -> Stretch {
    let (a, b) = (s.section(lo), s.section(hi));
    Stretch::new(s.axis(), s.cuts()[a..b].to_vec(), s.moves()[a..=b].to_vec()).unwrap_or_else(|_| s.clone())
}

/// The stretch `s` with every move less `m`: what it does relative to a section moving by `m`.
pub(crate) fn relative(s: &Stretch, m: f64) -> Stretch {
    Stretch::new(s.axis(), s.cuts().to_vec(), s.moves().iter().map(|x| x - m).collect()).unwrap_or_else(|_| s.clone())
}

/// The move of the anchor of something spanning `lo..=hi` along `s`'s axis, `0` its origin:
/// the move of the section holding the end nearest the origin (OCL's `section_def` of a split
/// container). The origin follows it.
pub(crate) fn anchor_move(s: &Stretch, lo: f64, hi: f64) -> f64 {
    s.move_at(if lo.abs() <= hi.abs() { lo } else { hi })
}

/// Widens `spans[i]` by `lo..=hi` moved by `shift`.
fn add_span(spans: &mut [Option<(f64, f64)>], i: usize, (lo, hi): (f64, f64), shift: f64) {
    let (lo, hi) = (lo + shift, hi + shift);
    spans[i] = Some(spans[i].map_or((lo, hi), |(a, b)| (a.min(lo), b.max(hi))));
}

/// Where the stretch of a whole tree is decided, then made.
struct Walk<'a> {
    /// The document before the stretch: copies are made from it.
    before: &'a Document,
    /// Each change, reached through every occurrence above, and the component it went to with
    /// the first move (canonical) of the stretch it took. A component reached somewhere
    /// unchanged — within an occurrence it only moves — is kept (OCL counts moved instances
    /// among the stretched ones, and makes a split unique when they are not all split alike).
    twins: Twins<Key, (Id, f64)>,
    /// Several occurrences stretched: a refusal in a part names it, even at the top.
    several: bool,
    stretched: Vec<StretchedPart>,
    /// The occurrences the walk placed, by the module (as it is after) holding them.
    walked: FastSet<(Id, Id)>,
    /// Per component changed in place, how far its origin moved in its axes: its occurrences
    /// the walk did not reach move as much (OCL's back translation of extern instances).
    anchored: FastMap<Id, DVec3>,
    /// The parts made detached before being stretched as any part
    /// ([`Document::detached_by_stretch`]).
    detaching: std::collections::BTreeSet<Id>,
}

impl Document {
    /// Is `component` locked along the axis of `s` (in its axes, [`StretchMask::locks_along`])?
    /// Then it is a block: never stretched, moved with the section holding its origin
    /// (docs/tools/stretch.md).
    fn blocked(&self, component: Id, s: &Stretch) -> bool {
        self.component(component).is_ok_and(|c| c.behavior.no_stretch.locks_along(s.axis()))
    }

    /// The move of `component` as a whole by `s` (in its axes), spanning `lo..=hi` along its
    /// axis: a block's, as its origin's section (OCL checks a lock before the bounds); else
    /// when every section it reaches moves alike. `None`: it is stretched.
    pub(crate) fn whole_move(&self, component: Id, s: &Stretch, lo: f64, hi: f64) -> Option<f64> {
        if self.blocked(component, s) { Some(s.move_at(0.0)) } else { s.rigid_move(lo, hi) }
    }

    /// The extent of `component` along `s`'s axis, in its axes (conservative for curved faces);
    /// `None` when it holds nothing.
    pub(crate) fn extent_along(&self, component: Id, s: &Stretch, depth: usize) -> Option<(f64, f64)> {
        if depth > MAX_DEPTH {
            return None;
        }
        match &self.component(component).ok()?.kind {
            ComponentKind::Part(p) => s.extent(p.shape()),
            ComponentKind::Module(a) => a
                .occurrences()
                .iter()
                .filter_map(|o| self.placed_extent(o.component, s, &o.transform, depth + 1))
                .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))),
        }
    }

    /// The extent of `component` placed by `t` in the axes `s` is given in, along its axis.
    pub(crate) fn placed_extent(&self, component: Id, s: &Stretch, t: &DAffine3, depth: usize) -> Option<(f64, f64)> {
        let shift = s.axis().dot(t.translation);
        let (lo, hi) = self.extent_along(component, &s.in_frame(t), depth)?;
        Some((lo + shift, hi + shift))
    }

    /// The occurrences `occurrences` of the module `context` leads into, each with its
    /// placement in the axes `frame` places in the context's: what a stretch in those axes
    /// applies to. Refused when there is none, or one is not there.
    pub(crate) fn stretched_occurrences(
        &self,
        context: &[Id],
        occurrences: &[Id],
        frame: &DAffine3,
    ) -> Result<Vec<(Occurrence, DAffine3)>> {
        let a = self.module(self.context_of(context)?)?;
        if occurrences.is_empty() {
            return Err(Error::Invalid(crate::Refusal::NothingStretched));
        }
        let to_frame = frame.inverse();
        occurrences
            .iter()
            .map(|id| {
                let o = a.occurrence(*id).ok_or(Error::NotFound(*id))?;
                Ok((o.clone(), to_frame * o.transform))
            })
            .collect()
    }

    /// The bounds of what `component` holds, in its axes (exact for what is flat or round about
    /// an axis, conservative otherwise); `None` when it holds nothing.
    pub(crate) fn component_bounds(&self, component: Id) -> Option<(DVec3, DVec3)> {
        let mut lo = DVec3::ZERO;
        let mut hi = DVec3::ZERO;
        for k in 0..3 {
            let s = Stretch::new(DVec3::AXES[k], Vec::new(), vec![0.0]).ok()?;
            (lo[k], hi[k]) = self.extent_along(component, &s, 0)?;
        }
        Some((lo, hi))
    }

    /// The bounds of what the occurrences `occurrences` of the context `context` place, in the
    /// axes `frame` places in the context's (exact for what is flat or round about an axis,
    /// conservative otherwise): the box a stretch works on.
    pub fn stretch_bounds(&self, context: &[Id], occurrences: &[Id], frame: &DAffine3) -> Result<Option<(DVec3, DVec3)>> {
        let occs = self.stretched_occurrences(context, occurrences, frame)?;
        let mut lo = DVec3::ZERO;
        let mut hi = DVec3::ZERO;
        for k in 0..3 {
            let s = Stretch::new(DVec3::AXES[k], Vec::new(), vec![0.0]).map_err(skraft_kernel::Error::from)?;
            let extent =
                occs.iter().filter_map(|(o, t)| self.placed_extent(o.component, &s, t, 0)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
            let Some((a, b)) = extent else { return Ok(None) };
            (lo[k], hi[k]) = (a, b);
        }
        Ok(Some((lo, hi)))
    }

    /// Per section of the cutters `cuts` along `axis` (in the axes `frame` places in the
    /// context's), the extent along the axis of the matter wholly in it, over the occurrences
    /// `occurrences` of the context — what a compression must keep apart (OpenCutList's section
    /// bounds): an occurrence wholly in a section counts whole, a part across a cutter by its
    /// edges in one section ([`Stretch::section_spans`]).
    pub fn stretch_spans(
        &self,
        context: &[Id],
        occurrences: &[Id],
        frame: &DAffine3,
        axis: DVec3,
        cuts: &[f64],
    ) -> Result<Vec<Option<(f64, f64)>>> {
        let occs = self.stretched_occurrences(context, occurrences, frame)?;
        let s = Stretch::new(axis, cuts.to_vec(), vec![0.0; cuts.len() + 1]).map_err(skraft_kernel::Error::from)?;
        let mut spans = vec![None; cuts.len() + 1];
        self.collect_occurrence_spans(occs.iter().map(|(o, t)| (o.component, *t)), &s, 0.0, &mut spans, 0);
        Ok(spans)
    }

    /// The extents along `axis` of the closed curves (holes, round sections) of the parts the
    /// components `placed` hold, each placed in the stretch's axes ([`Stretch::closed_curve_spans`]):
    /// where the tool keeps its default cutter clear of.
    pub fn closed_curve_spans(&self, placed: impl IntoIterator<Item = (Id, DAffine3)>, axis: DVec3) -> Vec<(f64, f64)> {
        let mut out = Vec::new();
        let Ok(s) = Stretch::new(axis, Vec::new(), vec![0.0]) else { return out };
        for (component, t) in placed {
            self.collect_closed_spans(component, &s.in_frame(&t), s.axis().dot(t.translation), &mut out, 0);
        }
        out
    }

    fn collect_closed_spans(&self, component: Id, s: &Stretch, shift: f64, out: &mut Vec<(f64, f64)>, depth: usize) {
        let Ok(c) = self.component(component) else { return };
        if depth > MAX_DEPTH {
            return;
        }
        match &c.kind {
            ComponentKind::Part(p) => out.extend(s.closed_curve_spans(p.shape()).into_iter().map(|(lo, hi)| (lo + shift, hi + shift))),
            ComponentKind::Module(a) => {
                for o in a.occurrences() {
                    let at = s.axis().dot(o.transform.translation);
                    self.collect_closed_spans(o.component, &s.in_frame(&o.transform), shift + at, out, depth + 1);
                }
            }
        }
    }

    /// [`Document::stretch_spans`] for bodies of the part `target` places, the stretch's axes
    /// placed by `frame` in the part's ([`Operation::StretchBodies`](crate::Operation::StretchBodies)).
    pub fn body_stretch_spans(
        &self,
        target: &crate::EntityPath,
        bodies: &[Id],
        frame: &DAffine3,
        axis: DVec3,
        cuts: &[f64],
    ) -> Result<Vec<Option<(f64, f64)>>> {
        let (_, p, _) = self.resolve_container(target)?;
        let s = Stretch::new(axis, cuts.to_vec(), vec![0.0; cuts.len() + 1]).map_err(skraft_kernel::Error::from)?;
        let mut spans = vec![None; cuts.len() + 1];
        for b in p.bodies.iter().filter(|b| bodies.contains(&b.id) && !p.def_of(b).source.follows()) {
            let t = frame.inverse() * b.placement;
            for (i, span) in s.in_frame(&t).section_spans(p.solid_of(b)).into_iter().enumerate() {
                if let Some(span) = span {
                    add_span(&mut spans, i, span, s.axis().dot(t.translation));
                }
            }
        }
        Ok(spans)
    }

    /// Adds to `spans` (along the target's axis) what `component` holds, `s` in its axes and
    /// `shift` from its axes' positions to the target's.
    fn collect_spans(&self, component: Id, s: &Stretch, shift: f64, spans: &mut [Option<(f64, f64)>], depth: usize) {
        let Ok(c) = self.component(component) else { return };
        if depth > MAX_DEPTH {
            return;
        }
        match &c.kind {
            ComponentKind::Part(p) => {
                for (i, span) in s.section_spans(p.shape()).into_iter().enumerate() {
                    if let Some(span) = span {
                        add_span(spans, i, span, shift);
                    }
                }
            }
            ComponentKind::Module(a) => {
                self.collect_occurrence_spans(a.occurrences().iter().map(|o| (o.component, o.transform)), s, shift, spans, depth + 1);
            }
        }
    }

    /// [`Document::collect_spans`] for components placed in `s`'s axes: whole in a section, or
    /// by what they hold.
    fn collect_occurrence_spans(
        &self,
        placed: impl Iterator<Item = (Id, DAffine3)>,
        s: &Stretch,
        shift: f64,
        spans: &mut [Option<(f64, f64)>],
        depth: usize,
    ) {
        for (component, t) in placed {
            let local = s.in_frame(&t);
            let at = s.axis().dot(t.translation);
            let Some((lo, hi)) = self.extent_along(component, &local, depth) else { continue };
            let (i, j) = (local.section(lo), local.section(hi));
            if self.blocked(component, &local) {
                // A block: in the section of its origin, all of it (OCL adds a locked
                // container's bounds to that section's).
                add_span(spans, local.section(0.0), (lo, hi), shift + at);
            } else if i == j {
                add_span(spans, i, (lo, hi), shift + at);
            } else {
                self.collect_spans(component, &local, shift + at, spans, depth);
            }
        }
    }

    /// Stretches what the occurrences `occurrences` of the context `context` place by
    /// `stretch`, given in the axes `frame` places in the context's; the scope deciding what
    /// else shows it (module doc). The context's own component is changed in place. Returns the
    /// parts stretched.
    pub(crate) fn stretch_tree(
        &mut self,
        context: &[Id],
        occurrences: &[Id],
        frame: &DAffine3,
        stretch: &Stretch,
        scope: Scope,
        stretch_part: &mut dyn FnMut(&mut Document, Id, &Stretch) -> Result<()>,
    ) -> Result<Vec<StretchedPart>> {
        self.stretched_occurrences(context, occurrences, frame)?;
        if !crate::ops::is_rigid(frame) {
            return Err(Error::Invalid(crate::Refusal::NotRigid));
        }
        // Only these: the context made its own once (OpenCutList's make unique); below, a change
        // goes to a copy whenever its component shows elsewhere too.
        if scope == Scope::This
            && let Some(path) = EntityPath::from_chain(context)
        {
            self.separate(&path)?;
        }
        let at = self.context_of(context)?;
        let before = self.clone();
        let occs = before.stretched_occurrences(context, occurrences, frame)?;
        let detaching = before.detached_by_stretch(&occs, stretch, before.module(at)?.occurrences());
        let mut placed = FastMap::default();
        before.count_placed(before.root, &mut placed);
        let mut walk = Walk {
            before: &before,
            twins: Twins::new(scope, placed),
            several: occs.len() > 1,
            stretched: Vec::new(),
            walked: FastSet::default(),
            anchored: FastMap::default(),
            detaching,
        };
        walk.count_occurrences(&occs, stretch, 0, Some(before.module(at)?.occurrences()));
        self.make_occurrences(&mut walk, at, &occs, stretch, frame, stretch_part, 0)?;
        self.move_unreached(&walk)?;
        Ok(walk.stretched)
    }

    /// Moves the occurrences the walk did not reach of each component changed in place by how
    /// far its origin moved: they show the same change in their own axes.
    fn move_unreached(&mut self, walk: &Walk<'_>) -> Result<()> {
        for (c, v) in &walk.anchored {
            let holders: Vec<(Id, Vec<Id>)> = self
                .components
                .values()
                .filter_map(|x| {
                    let a = x.as_module()?;
                    let ids: Vec<Id> = a
                        .occurrences()
                        .iter()
                        .filter(|o| o.component == *c && !walk.walked.contains(&(x.id, o.id)))
                        .map(|o| o.id)
                        .collect();
                    (!ids.is_empty()).then_some((x.id, ids))
                })
                .collect();
            for (holder, ids) in holders {
                let a = self.module_mut(holder)?;
                for id in ids {
                    if let Some(o) = a.occurrence_mut(id) {
                        o.transform *= DAffine3::from_translation(*v);
                    }
                }
            }
        }
        Ok(())
    }

    /// The document as the stretch would leave it, without its geometry: occurrences moved,
    /// components copied as the scope says, but no part changed — with the parts that would be,
    /// and how. What a preview draws, each stretched part from its former mesh deformed.
    #[allow(clippy::too_many_arguments)]
    pub fn stretch_sketch(
        &self,
        context: &[Id],
        occurrences: &[Id],
        frame: &DAffine3,
        axis: DVec3,
        cuts: &[f64],
        moves: &[f64],
        scope: Scope,
    ) -> Result<(Document, Vec<StretchedPart>)> {
        let s = Stretch::new(axis, cuts.to_vec(), moves.to_vec()).map_err(skraft_kernel::Error::from)?;
        let mut doc = self.clone();
        let parts = doc.stretch_tree(context, occurrences, frame, &s, scope, &mut |_, _, _| Ok(()))?;
        Ok((doc, parts))
    }

    /// The key of the change of `c` by the stretch `s` (in its axes), the axis it is signed by,
    /// and the first piece's move along it: what the stretch adds to the key's own — a move
    /// along that axis.
    fn signature(&self, c: Id, s: &Stretch, depth: usize) -> (Key, DVec3, f64) {
        // Along the axis pointing the canonical way: the same stretch, turned over.
        let a = s.axis();
        let flip = [a.x, a.y, a.z].into_iter().find(|x| x.abs() > 1e-6).is_some_and(|x| x < 0.0);
        let turned = flip.then(|| {
            let cuts = s.cuts().iter().rev().map(|c| -c).collect();
            let moves = s.moves().iter().rev().map(|m| -m).collect();
            Stretch::new(-a, cuts, moves).unwrap_or_else(|_| s.clone())
        });
        let s = turned.as_ref().unwrap_or(s);
        let mut moves = Vec::new();
        self.piece_moves(c, s, &mut moves, depth);
        let first = moves.first().copied().unwrap_or(0.0);
        let round = |x: f64| (x * 1e6).round() as i64;
        let axis = s.axis();
        let numbers = [axis.x, axis.y, axis.z].into_iter().chain(moves.iter().map(|m| m - first)).map(round).collect();
        (Key { component: c, numbers }, axis, first)
    }

    /// Adds to `out` what the stretch `s` (in `c`'s axes) does to each piece of `c`, as moves
    /// along its axis: a part's bodies, its guides; a module's
    /// occurrences — moved whole, or their own pieces — and its guides.
    fn piece_moves(&self, c: Id, s: &Stretch, out: &mut Vec<f64>, depth: usize) {
        let Ok(component) = self.component(c) else { return };
        if depth > MAX_DEPTH {
            return;
        }
        match &component.kind {
            ComponentKind::Part(p) => {
                // A linked body is its source's: never stretched (docs/model/bodies.md#links).
                for b in p.bodies.iter().filter(|b| !p.def_of(b).source.follows()) {
                    out.extend(s.in_frame(&b.placement).piece_moves(p.solid_of(b)));
                }
            }
            ComponentKind::Module(a) => {
                for o in a.occurrences() {
                    let local = s.in_frame(&o.transform);
                    let Some((lo, hi)) = self.extent_along(o.component, &local, depth + 1) else { continue };
                    match self.whole_move(o.component, &local, lo, hi) {
                        Some(m) => out.push(m),
                        None => self.piece_moves(o.component, &within(&local, lo, hi), out, depth + 1),
                    }
                }
            }
        }
        let a = s.axis();
        for g in &component.guides {
            match g.shape {
                GuideShape::Line { origin, dir } if dir.dot(a).abs() < 1e-9 => out.push(s.move_at(a.dot(origin))),
                GuideShape::Circle { center, normal, .. } if normal.cross(a).length() < 1e-9 => out.push(s.move_at(a.dot(center))),
                GuideShape::Point { at } => out.push(s.move_at(a.dot(at))),
                _ => {}
            }
        }
    }

    /// How many times the document places each component below `component` (every path):
    /// worked out over the distinct modules (each one's contents counted once, in runs),
    /// then carried down from `component` in topological order — not by visiting every
    /// placement.
    pub(crate) fn count_placed(&self, component: Id, placed: &mut FastMap<Id, usize>) {
        // Each module reached: its components, with how many occurrences of each.
        let mut direct: FastMap<Id, Vec<(Id, usize)>> = FastMap::default();
        // Reverse post-order of the depth-first walk: holders before what they hold.
        let mut order = Vec::new();
        self.gather_contents(component, &mut direct, &mut order, 0);
        let mut times: FastMap<Id, usize> = FastMap::from_iter([(component, 1)]);
        for a in order.iter().rev() {
            let n = times.get(a).copied().unwrap_or(0);
            for (c, k) in &direct[a] {
                *times.entry(*c).or_default() += n * k;
                *placed.entry(*c).or_default() += n * k;
            }
        }
    }

    fn gather_contents(&self, module: Id, direct: &mut FastMap<Id, Vec<(Id, usize)>>, order: &mut Vec<Id>, depth: usize) {
        if depth > MAX_DEPTH || direct.contains_key(&module) {
            return;
        }
        let Ok(a) = self.module(module) else { return };
        // Runs of the same component counted before one lookup each.
        let mut at: FastMap<Id, usize> = FastMap::default();
        let mut counts: Vec<(Id, usize)> = Vec::new();
        let mut occs = a.occurrences().iter().peekable();
        while let Some(o) = occs.next() {
            let mut run = 1;
            while occs.next_if(|n| n.component == o.component).is_some() {
                run += 1;
            }
            match at.get(&o.component) {
                Some(i) => counts[*i].1 += run,
                None => {
                    at.insert(o.component, counts.len());
                    counts.push((o.component, run));
                }
            }
        }
        direct.insert(module, counts.clone());
        for (c, _) in &counts {
            if matches!(self.component(*c).map(|x| &x.kind), Ok(ComponentKind::Module(_))) {
                self.gather_contents(*c, direct, order, depth + 1);
            }
        }
        order.push(module);
    }

    /// Makes the change of `c` by the stretch `s` (in its axes, relative to its anchor, which
    /// moves by `anchor`): in place, or in a copy (module doc). Returns the component that holds
    /// it, and how far (in its axes) an occurrence of it must move to show `s` — its anchor's
    /// move, and the rest when the change was made by a stretch alike up to a move.
    #[allow(clippy::too_many_arguments)]
    fn make(
        &mut self,
        walk: &mut Walk<'_>,
        c: Id,
        s: &Stretch,
        anchor: f64,
        stretch_part: &mut dyn FnMut(&mut Document, Id, &Stretch) -> Result<()>,
        depth: usize,
    ) -> Result<(Id, DVec3)> {
        let to_anchor = s.axis() * anchor;
        let (key, axis, first) = walk.before.signature(c, s, depth);
        if let Some((id, made_first)) = walk.twins.made(&key) {
            return Ok((*id, to_anchor + axis * (first - made_first)));
        }
        let in_place = walk.twins.in_place(c, &key);
        let id = if in_place { c } else { self.copy_from(walk.before, c)? };
        walk.twins.set_made(key, (id, first));
        if in_place && anchor.abs() > 1e-12 {
            walk.anchored.insert(c, to_anchor);
        }
        match &walk.before.component(c)?.kind {
            ComponentKind::Part(_) => {
                // A part made detached first: its generated body a body of its own, stretched;
                // in place, its generator no longer makes it (« Détacher »).
                if walk.detaching.contains(&c) {
                    if in_place {
                        self.detach(&[id])?;
                    } else {
                        for d in self.part_mut(id)?.defs.iter_mut().filter(|d| d.is_generated()) {
                            d.source = crate::BodySource::Local;
                        }
                    }
                }
                // Below the target, the refusal names the part.
                // Below the top, or with several stretched, the refusal names the part.
                stretch_part(self, id, s).map_err(|e| match depth {
                    0 if !walk.several => e,
                    _ => Error::InPart { part: walk.before.component(c).map(|c| c.name.clone()).unwrap_or_default(), error: Box::new(e) },
                })?;
                walk.stretched.push(StretchedPart { part: id, from: c, stretch: s.clone() });
            }
            ComponentKind::Module(a) => {
                let occs: Vec<_> = a.occurrences().iter().map(|o| (o.clone(), o.transform)).collect();
                self.make_occurrences(walk, id, &occs, s, &DAffine3::IDENTITY, stretch_part, depth + 1)?;
                self.stretch_guides(id, s, None)?;
            }
        }
        Ok((id, to_anchor))
    }

    /// Stretches the occurrences `occs` of the module `id` (each with its placement in the
    /// axes of `s`, which `frame` places in the module's): moved when in sections that move
    /// alike, else their component made by [`Document::make`].
    #[allow(clippy::too_many_arguments)]
    fn make_occurrences(
        &mut self,
        walk: &mut Walk<'_>,
        id: Id,
        occs: &[(Occurrence, DAffine3)],
        s: &Stretch,
        frame: &DAffine3,
        stretch_part: &mut dyn FnMut(&mut Document, Id, &Stretch) -> Result<()>,
        depth: usize,
    ) -> Result<()> {
        // A part a generator made follows its source when a cutter crosses its image (the parts
        // of its generator beside it, `made_images`): the source is stretched instead
        // (docs/decisions/0078-generators-parts-made-from-a-source.md), the part neither moved
        // nor stretched itself; a module standing for one (generators chained) likewise, moved
        // with it when its generator makes it again. Otherwise, its source kept, it moves as any
        // occurrence (docs/model/generators.md#the-parts-made).
        let holder: Option<Vec<Occurrence>> =
            (depth == 0).then(|| walk.before.module(id).map(|m| m.occurrences().to_vec()).unwrap_or_default());
        let following: FastSet<usize> = walk
            .before
            .made_images(occs, s, depth, holder.as_deref())
            .into_iter()
            .filter(|i| i.follows())
            .flat_map(|i| i.members)
            .collect();
        for (k, (o, t)) in occs.iter().enumerate() {
            if following.contains(&k) {
                walk.walked.insert((id, o.id));
                continue;
            }
            let local = s.in_frame(t);
            let Some((lo, hi)) = walk.before.extent_along(o.component, &local, depth) else { continue };
            let (transform, component) = match walk.before.whole_move(o.component, &local, lo, hi) {
                Some(m) => (*frame * DAffine3::from_translation(s.axis() * m) * *t, o.component),
                None => {
                    // The origin follows its anchor; the content moves relative to it.
                    let local = within(&local, lo, hi);
                    let anchor = anchor_move(&local, lo, hi);
                    let (child, v) = self.make(walk, o.component, &relative(&local, anchor), anchor, stretch_part, depth)?;
                    (o.transform * DAffine3::from_translation(v), child)
                }
            };
            walk.walked.insert((id, o.id));
            let detached = component != o.component && walk.detaching.contains(&o.component);
            if let Some(occ) = self.module_mut(id)?.occurrence_mut(o.id) {
                (occ.transform, occ.component) = (transform, component);
                // A copy detached stands for no key.
                if detached {
                    occ.key = None;
                }
            }
        }
        Ok(())
    }

    /// A copy of the component `c` as it is in `before` (ids of its occurrences, bodies and
    /// guides kept, docs/model/data-model.md, its behavior and its properties), under a name of its own.
    fn copy_from(&mut self, before: &Document, c: Id) -> Result<Id> {
        let src = before.component(c)?.clone();
        let copy = self.insert_component(&src.name, src.named, src.kind);
        let c = self.component_mut(copy)?;
        (c.guides, c.behavior, c.props, c.source) = (src.guides, src.behavior, src.props, src.source);
        (c.description, c.url) = (src.description, src.url);
        Ok(copy)
    }

    /// The guides of `component` follow their section: a line square to the axis, a circle
    /// about it or a point; a line along it stays, an oblique one has no section of its own.
    /// Only those of `only`, when given.
    pub(crate) fn stretch_guides(&mut self, component: Id, s: &Stretch, only: Option<&[Id]>) -> Result<()> {
        let a = s.axis();
        for g in &mut self.component_mut(component)?.guides {
            if only.is_some_and(|ids| !ids.contains(&g.id)) {
                continue;
            }
            let at = match g.shape {
                GuideShape::Line { origin, dir } if dir.dot(a).abs() < 1e-9 => Some(origin),
                GuideShape::Circle { center, normal, .. } if normal.cross(a).length() < 1e-9 => Some(center),
                GuideShape::Point { at } => Some(at),
                _ => None,
            };
            if let Some(at) = at {
                g.shape = g.shape.transformed(&DAffine3::from_translation(a * s.move_at(a.dot(at))));
            }
        }
        Ok(())
    }
}

impl Walk<'_> {
    /// Counts the change of `c` by the stretch `s` (in its axes) and those below it, once per
    /// time the tree reaches them.
    fn count(&mut self, c: Id, s: &Stretch, depth: usize) {
        let key = self.before.signature(c, s, depth).0;
        self.twins.count(c, key);
        let Ok(a) = self.before.module(c) else { return };
        if depth > MAX_DEPTH {
            return;
        }
        let occs: Vec<_> = a.occurrences().iter().map(|o| (o.clone(), o.transform)).collect();
        self.count_occurrences(&occs, s, depth + 1, None);
    }

    /// Counts the changes of the occurrences `occs` (each with its placement in `s`'s axes)
    /// that the stretch does not only move; `holder`, at the top, the occurrences of their
    /// module. A part made following its source is reached unchanged: its source changes it,
    /// not the walk, which must not change it in place for another of its occurrences.
    fn count_occurrences(&mut self, occs: &[(Occurrence, DAffine3)], s: &Stretch, depth: usize, holder: Option<&[Occurrence]>) {
        let following: FastSet<usize> =
            self.before.made_images(occs, s, depth, holder).into_iter().filter(|i| i.follows()).flat_map(|i| i.members).collect();
        for (k, (o, t)) in occs.iter().enumerate() {
            if following.contains(&k) {
                self.keep(o.component, depth);
                continue;
            }
            let local = s.in_frame(t);
            let Some((lo, hi)) = self.before.extent_along(o.component, &local, depth) else { continue };
            if self.before.whole_move(o.component, &local, lo, hi).is_none() {
                self.count(o.component, &within(&local, lo, hi), depth);
            } else {
                self.keep(o.component, depth);
            }
        }
    }

    /// Marks `c` and all it holds as reached unchanged.
    fn keep(&mut self, c: Id, depth: usize) {
        if depth > MAX_DEPTH || !self.twins.keep(c) {
            return;
        }
        let Ok(a) = self.before.module(c) else { return };
        let below: Vec<Id> = a.occurrences().iter().map(|o| o.component).collect();
        for b in below {
            self.keep(b, depth + 1);
        }
    }
}

/// How a stretch splits the bodies of a part (docs/model/bodies.md, after the components' rules above): the
/// bodies only moved, and the changes of definitions.
#[derive(Clone, Debug, Default)]
pub struct BodyStretch {
    /// Bodies lying in one section: their new placements.
    pub moved: Vec<(Id, DAffine3)>,
    pub changes: Vec<DefChange>,
}

/// A body a stretch builds again from its profile ([`Part::profile_rebuilds`](crate::Part::profile_rebuilds)):
/// its placement, its profile and the stretched one.
#[derive(Clone, Debug)]
pub struct ProfileRebuild {
    pub placement: DAffine3,
    pub from: crate::BodyProfile,
    pub to: crate::BodyProfile,
}

/// A change of a body definition: the stretch in its axes, the bodies reached taking it, and
/// whether it is made to the definition in place (the bodies not reached show it too) or to a
/// copy.
#[derive(Clone, Debug)]
pub struct DefChange {
    pub def: Id,
    pub local: Stretch,
    pub bodies: Vec<Id>,
    pub in_place: bool,
}

impl crate::Part {
    /// How `stretch` (in the part's axes) splits the bodies `ids` (all: `None`): a body lying
    /// in one section is moved; one across a cutter changes its definition, the stretch taken
    /// in its own axes. Bodies of one definition stretched alike share the change; the one most
    /// of them take is made in place, the others go to copies — all of them do when a body
    /// reached keeps the shape (only moved).
    pub fn body_stretch(&self, ids: Option<&[Id]>, stretch: &Stretch) -> BodyStretch {
        bodies_stretch(&self.defs, &self.bodies, ids, stretch)
    }

    /// The bodies `stretch` (in its axes) builds again from their profiles, an arc of it across a
    /// cutter: each with its placement in the part's axes, its profile and the stretched one.
    /// Its preview draws them so, in wireframe (docs/decisions/0084-stretch-keeps-profile-arcs-circular.md).
    pub fn profile_rebuilds(&self, stretch: &Stretch) -> Vec<ProfileRebuild> {
        let mut out = Vec::new();
        for b in &self.bodies {
            self.def_profile_rebuilds(self.def_of(b), &stretch.in_frame(&b.placement), b.placement, &mut out, 0);
        }
        out
    }

    /// [`Part::profile_rebuilds`](crate::Part::profile_rebuilds) of the definition `def`, stretched
    /// by `local` (in its axes) and placed by `at`, added to `out`: a leaf's own, a composition's
    /// children's.
    pub fn def_profile_rebuilds(&self, def: &crate::BodyDef, local: &Stretch, at: DAffine3, out: &mut Vec<ProfileRebuild>, depth: usize) {
        // A linked body is its source's: never stretched (docs/model/bodies.md#links).
        if depth > MAX_DEPTH || def.source.follows() {
            return;
        }
        if let Some(g) = &def.composition {
            for c in &g.children {
                if let Some(d) = self.def(c.def) {
                    self.def_profile_rebuilds(d, &local.in_frame(&c.placement), at * c.placement, out, depth + 1);
                }
            }
        } else if let Some(f) = def.profile.as_ref().filter(|f| f.arcs_across(local))
            && let Some(to) = f.stretched(local)
        {
            out.push(ProfileRebuild { placement: at, from: f.clone(), to });
        }
    }

    /// The bodies showing the change `c` once made: those it reaches, and, made in place, the
    /// others of its definition it does not.
    pub fn shown_by(&self, c: &DefChange, s: &BodyStretch) -> Vec<Id> {
        let reached = |id: Id| s.moved.iter().any(|(m, _)| *m == id) || s.changes.iter().any(|x| x.bodies.contains(&id));
        let mut out = c.bodies.clone();
        if c.in_place {
            out.extend(self.bodies.iter().filter(|b| b.def == c.def && !reached(b.id)).map(|b| b.id));
        }
        out
    }
}

/// [`Part::body_stretch`](crate::Part::body_stretch) for `bodies` of the definitions `defs`:
/// a part's, or a composition's children (in the composition's axes).
pub(crate) fn bodies_stretch(defs: &[crate::BodyDef], bodies: &[crate::Body], ids: Option<&[Id]>, stretch: &Stretch) -> BodyStretch {
    let solid_of = |b: &crate::Body| defs.iter().find(|d| d.id == b.def).map(|d| d.solid.clone());
    let key = |s: &Stretch| {
        let a = s.axis();
        let round = |x: f64| (x * 1e6).round() as i64;
        [a.x, a.y, a.z].into_iter().chain(s.cuts().iter().copied()).chain(s.moves().iter().copied()).map(round).collect::<Vec<_>>()
    };
    let mut out = BodyStretch::default();
    let mut keys: Vec<Vec<i64>> = Vec::new();
    let mut kept: FastSet<Id> = FastSet::default();
    for b in bodies.iter().filter(|b| ids.is_none_or(|ids| ids.contains(&b.id))) {
        // A linked body is its source's: never stretched (docs/model/bodies.md#links).
        if defs.iter().any(|d| d.id == b.def && d.source.follows()) {
            continue;
        }
        let local = stretch.in_frame(&b.placement);
        let Some(solid) = solid_of(b) else { continue };
        match local.extent(&solid).map_or(Some(0.0), |(lo, hi)| local.rigid_move(lo, hi)) {
            Some(d) => {
                out.moved.push((b.id, DAffine3::from_translation(stretch.axis() * d) * b.placement));
                kept.insert(b.def);
            }
            None => {
                let k = key(&local);
                match out.changes.iter().zip(&keys).position(|(c, ck)| c.def == b.def && *ck == k) {
                    Some(i) => out.changes[i].bodies.push(b.id),
                    None => {
                        out.changes.push(DefChange { def: b.def, local, bodies: vec![b.id], in_place: false });
                        keys.push(k);
                    }
                }
            }
        }
    }
    // Per definition, the change made in place: the one most bodies take, none when a body
    // reached keeps the shape.
    let mut best: FastMap<Id, usize> = FastMap::default();
    for (i, c) in out.changes.iter().enumerate() {
        if kept.contains(&c.def) {
            continue;
        }
        match best.get(&c.def) {
            Some(&j) if out.changes[j].bodies.len() >= c.bodies.len() => {}
            _ => {
                best.insert(c.def, i);
            }
        }
    }
    for i in best.into_values() {
        out.changes[i].in_place = true;
    }
    out
}
