//! Recomputing the parts generators make (docs/model/generators.md#recomputing): each kind's
//! keys computed, then settled alike — a part of its own, shared, split, chained.

use super::*;
use crate::axes::turn_about;

impl Document {
    /// The parts generators made after an operation (`before` the document it was applied
    /// to): those of a generator new or changed, or whose source changed — the sources first, so
    /// a part made from a part made follows (docs/decisions/0078-generators-parts-made-from-a-source.md).
    /// Decided on the solids' identities only: the job is recorded with stand-ins. What it leaves
    /// to what follows it: the turns, and the parts made again ([`Remade`]).
    pub(crate) fn update_generators(&mut self, before: &Document, solver: &mut dyn Solver) -> Result<Remade> {
        let mut todo: Vec<Id> = self.generators.iter().map(|g| g.id).collect();
        if todo.is_empty() {
            return Ok(Remade::default());
        }
        // The parts made, and the generators whose source holds a part made, changed here.
        let mut reshaped: BTreeSet<Id> = BTreeSet::new();
        let mut seen: BTreeSet<Id> = todo.iter().copied().collect();
        let mut left = Left::default();
        while !todo.is_empty() {
            // A generator waits while its source holds a part still to make.
            let pending: BTreeSet<Id> =
                todo.iter().filter_map(|id| self.generator(*id)).flat_map(|g| g.outputs.iter().map(|o| o.part)).collect();
            let at = todo.iter().position(|id| !pending.contains(id)).unwrap_or(0);
            let id = todo.remove(at);
            let Some(g) = self.generator(id).cloned() else { continue };
            let was = before.generator(g.id).cloned();
            let moved = reshaped.contains(&g.id) || was.as_ref().is_none_or(|w| !Arc::ptr_eq(&w.source, &g.source));
            // As it was, but for parts of their own given to keys that shared one: their shape
            // kept, what the operation put on them with it.
            if let Some(copied) = was.as_ref().filter(|_| !moved).and_then(|w| self.copied_outputs(&g, w, before)) {
                for k in copied {
                    self.take_own_names(&g, k, solver)?;
                }
                continue;
            }
            let split = match &g.kind {
                GeneratorKind::Paneling(p) => self.update_paneling(&g, was.as_ref(), p, &mut left, solver)?,
                GeneratorKind::Slice(s) => self.update_slice(&g, was.as_ref(), moved, s, &mut left, solver)?,
            };
            // Made or changed, or a key split from a shared part: its parts numbered again.
            if split || was.as_ref().is_none_or(|w| w.kind != g.kind) {
                self.renumber_made(g.id)?;
            }
            reshaped.extend(self.generator(g.id).into_iter().flat_map(|g| g.outputs.iter().map(|o| o.part)));
            // A generator made by this update (a chained part split, `split_chained`): made too.
            let new: Vec<Id> = self.generators.iter().map(|g| g.id).filter(|id| !seen.contains(id)).collect();
            seen.extend(new.iter().copied());
            todo.extend(new);
        }
        // A split tried for a key found equal after all (known in the second pass only): undone.
        for t in left.tried.into_iter().filter(|t| t.equal.is_some()) {
            self.undo_split(t)?;
        }
        // The turns of parts still holding their generated body: not of a split undone, nor of a
        // part gone into another.
        left.turns.retain(|t| self.part(t.part).is_ok_and(|p| p.children.iter().any(|b| b.body == t.body)));
        Ok(Remade { turns: left.turns, parts: reshaped })
    }

    /// A split tried ([`TriedSplit`]) undone: what it made gone, the occurrences it took placing
    /// the shared generator's modules again, where that key's placement puts them, the key made
    /// by that generator again.
    fn undo_split(&mut self, t: TriedSplit) -> Result<()> {
        let Some((frame, placement)) = t.equal else { return Ok(()) };
        self.generators.retain(|g| !t.generators.contains(&g.id));
        for id in &t.components {
            self.components.remove(id);
        }
        for Taken { holder, occurrence, component, key, transform } in t.taken {
            if let Some(o) = self.module_mut(holder)?.child_mut(occurrence) {
                (o.component, o.key, o.transform) = (component, key, transform * t.from.inverse() * placement);
            }
        }
        if let Some(o) = self.generator_mut(t.generator)?.outputs.iter_mut().find(|o| o.key == t.key) {
            (o.part, o.frame) = (t.shared, frame);
        }
        Ok(())
    }

    /// The slabs of the slicing `s` of `g` made again (docs/decisions/0078-generators-parts-made-from-a-source.md):
    /// those new or changed by this operation, all of them when its source changed (`moved`).
    /// With « Réutiliser les pièces », when the slicing is made or changed (not when only its
    /// source is), a slab with a part of its own, untouched, shares the part of an earlier slab
    /// equal to it, untouched and alike, moved onto it; its part goes. A slab sharing a part is
    /// laid on it, or, no longer equal, gets a part of its own — as Paneling's
    /// ([`Document::update_paneling`]). The slabs only compared are computed too, but not given
    /// to their parts. A slab given back once what was made of it is taken away shares again too. Whether a slab
    /// split from a shared part, or was given back: numbered again.
    fn update_slice(
        &mut self,
        g: &Generator,
        was: Option<&Generator>,
        moved: bool,
        s: &Slice,
        left: &mut Left,
        solver: &mut dyn Solver,
    ) -> Result<bool> {
        let source = g.source.clone();
        let names = slab_names(&source, solver.named_later(source.shape()));
        // A part made new or changed by this operation, or whose source changed.
        let changed = |o: &GeneratorOutput| moved || was.is_none_or(|w| !w.outputs.contains(o) || w.kind != g.kind);
        let new = |o: &GeneratorOutput| was.is_none_or(|w| !w.outputs.iter().any(|x| x.key == o.key));
        // Made or changed: equal slabs grouped, those there already too.
        let regroup = s.reuse && was.is_none_or(|w| w.kind != g.kind);
        let back = self.given_back(g, was);
        let compared = regroup || (s.reuse && (g.outputs.iter().any(new) || back.contains(&true)));
        // What may share a part, read on the outputs as they were (both passes alike): a part
        // its slab's alone, untouched; another's alike, untouched too.
        let alone = |o: &GeneratorOutput| g.outputs.iter().filter(|x| x.part == o.part).count() == 1;
        let fits: Vec<bool> = g.outputs.iter().map(|o| self.untouched(o)).collect();
        let n = g.outputs.len();
        let alike: Vec<Vec<bool>> =
            (0..if compared { n } else { 0 }).map(|k| (0..k).map(|j| self.alike(g.outputs[k].part, g.outputs[j].part)).collect()).collect();
        // One given back, or after one: maybe equal again to what it left.
        let meets = |k: usize| s.reuse && fits[k] && back[..=k].contains(&true);
        let mut outputs = g.outputs.clone();
        let mut split = back.contains(&true);
        // Each slab computed, chained or not (a key and its leader are both or neither).
        let mut slabs: Vec<Option<Arc<Solid>>> = vec![None; outputs.len()];
        for k in 0..outputs.len() {
            let o = outputs[k].clone();
            let OutputKey::Rank(rank) = o.key else { continue };
            if !self.makes(&o) || !(changed(&o) || compared) {
                continue;
            }
            let (lower, upper) = s.bounds(rank);
            let (solid, faces) = solver.slab(source.shape(), &s.frame, lower, upper, Some(&names))?;
            slabs[k] = Some(solid.clone());
            if !changed(&o) && !meets(k) {
                continue;
            }
            let leader = leader_of(&outputs, k);
            // Its first (the leader it had: the same in both passes), then, grouped again, the
            // earlier slabs that may share with it — a part not chained (`fits`), new and alone,
            // or any when the slicing is made or changed: a group whose first changed joins an
            // earlier part, a slab leaving it one another left too (issue #51).
            let first = leader_of(&g.outputs, k);
            let grouped = s.reuse && fits[k] && (regroup || (new(&o) && alone(&o)));
            let candidates: Vec<usize> = first
                .into_iter()
                .chain((0..k).filter(|&j| (grouped || (meets(k) && (back[k] || back[j]))) && Some(j) != first && fits[j] && alike[k][j]))
                .filter(|&j| slabs[j].is_some())
                .collect();
            let against: Vec<Arc<Solid>> = candidates.iter().filter_map(|&j| slabs[j].clone()).collect();
            let equal = if against.is_empty() { None } else { solver.congruent(&solid, &against)? };
            // A part of its own keeps its frame: the source's axes, but where it took another's
            // place; one split from a shared part, the source's.
            let (solid, frame) = match leader {
                None if !crate::document::is_identity(&o.frame) => (solver.transform(&solid, &o.frame.inverse())?, o.frame),
                None => (solid, o.frame),
                Some(_) => (solid, DAffine3::IDENTITY),
            };
            split |= self.settle_key(g, &mut outputs, k, &candidates, KeyMade { solid, faces, frame, equal }, left, solver)?;
        }
        self.generator_mut(g.id)?.outputs = outputs;
        Ok(split)
    }

    /// The parts the generator `generator` makes, several, numbered again in the order of its
    /// keys after its name ([`Document::renumber`], OpenCutList's `_name_pieces`) — when it is
    /// made or changed, or a key split from a shared part, whatever its kind; a part chained (consumed by another
    /// generator) passed by. One part made (« Rogner ») keeps its name.
    fn renumber_made(&mut self, generator: Id) -> Result<()> {
        let g = self.generator(generator).ok_or(Error::NotFound(generator))?;
        if g.outputs.len() < 2 {
            return Ok(());
        }
        let base = crate::name_base(&g.name).to_owned();
        let mut parts: Vec<Id> = Vec::new();
        for o in &g.outputs {
            if self.part(o.part).is_ok() && !parts.contains(&o.part) {
                parts.push(o.part);
            }
        }
        self.renumber(&parts, &base)
    }

    /// Which keys of `g` have a part again since `was`, the generator that had consumed it taken
    /// away ([`Document::remove_generator`]).
    fn given_back(&self, g: &Generator, was: Option<&Generator>) -> Vec<bool> {
        let consumed = |x: &GeneratorOutput| self.part(x.part).is_err() && self.generator(x.part).is_none();
        let back = |o: &GeneratorOutput| {
            self.part(o.part).is_ok() && was.is_some_and(|w| w.outputs.iter().any(|x| x.key == o.key && x.part != o.part && consumed(x)))
        };
        g.outputs.iter().map(back).collect()
    }

    /// Is the part of `o` its generated body alone, as made: no body added, no node over it, no
    /// covering?
    fn untouched(&self, o: &GeneratorOutput) -> bool {
        self.part(o.part).is_ok_and(|p| {
            p.is_plain() && p.children[0].body == o.body && p.coverings.is_empty() && p.body(o.body).is_some_and(|d| !d.is_composition())
        })
    }

    /// Are the parts `a` and `b` alike besides their shapes: material, finish, properties,
    /// description, link, their names given or not?
    fn alike(&self, a: Id, b: Id) -> bool {
        let (Ok(ca), Ok(cb)) = (self.component(a), self.component(b)) else { return false };
        let (ComponentKind::Part(pa), ComponentKind::Part(pb)) = (&ca.kind, &cb.kind) else { return false };
        (pa.material, pa.finish) == (pb.material, pb.finish)
            && (&ca.props, ca.source, &ca.description, &ca.url, ca.named) == (&cb.props, cb.source, &cb.description, &cb.url, cb.named)
    }

    /// The parts `parts` named after `base` numbered again, in order (« Plateau#1 »,
    /// « Plateau#2 »…), from the first number free for all of them — their own names free —, as
    /// OpenCutList's `_name_pieces`: a part sliced again goes on with its numbering. A part
    /// renamed otherwise keeps its name.
    fn renumber(&mut self, parts: &[Id], base: &str) -> Result<()> {
        let ours: Vec<Id> = parts.iter().copied().filter(|p| self.component(*p).is_ok_and(|c| crate::name_base(&c.name) == base)).collect();
        let taken = |n: &str| self.components.values().any(|c| !ours.contains(&c.id) && c.name == n);
        let start = (1u32..).find(|s| (0..ours.len() as u32).all(|i| !taken(&format!("{base}#{}", s + i)))).unwrap_or(1);
        for (i, p) in ours.iter().enumerate() {
            let name = format!("{base}#{}", start + i as u32);
            if self.component(*p)?.name != name {
                self.component_mut(*p)?.name = name;
            }
        }
        Ok(())
    }

    /// The panels of the paneling `p` of `g` made again, all together (each depends on the
    /// others: their order, their joints), in order (docs/decisions/0078-generators-parts-made-from-a-source.md):
    /// a key with a part of its own gets its solid, and — new (`was` had it not), as « Réutiliser
    /// les pièces » asks — shares the part of an earlier panel it is equal to; a key sharing a
    /// part is laid on it, or, no longer equal, gets a part of its own — computed in both passes
    /// of the operation, kept only then. Each key's placement changed moves the occurrences it
    /// stands for. A panel given back once what was made of it is taken away shares again with the
    /// one it left. Whether a key split from a shared part, or was given back: numbered again.
    fn update_paneling(
        &mut self,
        g: &Generator,
        was: Option<&Generator>,
        p: &Paneling,
        left: &mut Left,
        solver: &mut dyn Solver,
    ) -> Result<bool> {
        let source = g.source.clone();
        let names = slab_names(&source, solver.named_later(source.shape()));
        let face = |k: &OutputKey| match k {
            OutputKey::Face(f) => Some(f.clone()),
            OutputKey::Rank(_) => None,
        };
        // Those given back share again with what they left, read as they were (both passes alike).
        let back = self.given_back(g, was);
        let again = |k: usize, j: usize| {
            let (a, b) = (&g.outputs[k], &g.outputs[j]);
            p.reuse && (back[k] || back[j]) && self.untouched(a) && self.untouched(b) && self.alike(a.part, b.part)
        };
        let again: Vec<Vec<usize>> = (0..g.outputs.len()).map(|k| (0..k).filter(|&j| again(k, j)).collect()).collect();
        // One consumed by another generator has no part to share. New: made for no panel yet —
        // those of a generator copied hold theirs, and what was added to them since.
        let shares: Vec<bool> = g.outputs.iter().map(|o| self.part(o.part).is_ok()).collect();
        let empty = |o: &GeneratorOutput| self.part(o.part).is_ok_and(|q| q.body(o.body).is_some_and(|d| d.solid.is_empty()));
        let known = |o: &GeneratorOutput| was.is_some_and(|w| w.outputs.iter().any(|x| x.key == o.key));
        let fresh: Vec<bool> = g.outputs.iter().map(|o| empty(o) && !known(o)).collect();
        let mut outputs = g.outputs.clone();
        let mut split = back.contains(&true);
        for k in 0..outputs.len() {
            let o = outputs[k].clone();
            let Some(key) = face(&o.key) else { continue };
            if !self.makes(&o) {
                continue;
            }
            // The leader it had: the same in both passes, though its part went into another.
            let leader = leader_of(&g.outputs, k);
            let candidates: Vec<usize> = match leader {
                Some(j) => vec![j],
                None if fresh[k] && p.reuse => (0..k).filter(|&j| shares[j]).collect(),
                None => again[k].clone(),
            };
            let task = p.task(key, candidates.iter().filter_map(|&j| face(&outputs[j].key)).collect());
            let (solid, faces, made) = solver.panel(source.shape(), &names, &task)?;
            let made = KeyMade { solid, faces, frame: made.frame, equal: made.equal };
            split |= self.settle_key(g, &mut outputs, k, &candidates, made, left, solver)?;
        }
        self.generator_mut(g.id)?.outputs = outputs;
        Ok(split)
    }

    /// The key `k` of `outputs`, the generator `g`'s, given what its kind computed for it (`made`,
    /// equal maybe to one of `candidates`, outputs before it): what every kind shares
    /// (docs/model/generators.md#recomputing). Chained (its part consumed by another generator):
    /// [`Document::make_chained`]. Equal to a candidate of its own part, it is laid on it. A part
    /// of its own gets the solid — and, equal to an earlier key, shares that one's part instead,
    /// its own (plain) gone, the keys sharing it following. Sharing a part with an earlier key
    /// (its leader), no longer equal to it, it gets a part of its own — computed in both passes of
    /// the operation, so they record the same tasks, kept in the second only —, or, equal to
    /// another part, goes into that one. Its placement changed moves the occurrences standing for
    /// it. Whether it split from a shared part.
    #[allow(clippy::too_many_arguments)]
    fn settle_key(
        &mut self,
        g: &Generator,
        outputs: &mut [GeneratorOutput],
        k: usize,
        candidates: &[usize],
        made: KeyMade,
        left: &mut Left,
        solver: &mut dyn Solver,
    ) -> Result<bool> {
        let o = outputs[k].clone();
        let leader = leader_of(outputs, k);
        if self.part(o.part).is_err() {
            // Its part lies in the source of the generator `o.part`. Shared with an earlier key:
            // that generator copied for it, its source this key's solid, whether it is still
            // equal or not — known in the operation's second pass only, both passes record the
            // same tasks —; still equal after all, the split is undone once all is made
            // (`undo_split`). The modules placing that generator's parts stand where it stood,
            // moved as it would be.
            let equal = leader.and_then(|j| made.equal.map(|(_, t)| (t * outputs[j].frame, t * self.placement_of(&outputs[j]))));
            self.make_chained(g.id, outputs, k, made, equal, left, solver)?;
            return Ok(false);
        }
        let mut split = false;
        // Where the part's axes lay for its key: the occurrences standing for it move from there.
        let from = self.placement_of(&o);
        // No panel (a face gone, a thickness through the source): its frame kept.
        let frame = if made.solid.is_empty() { o.frame } else { made.frame };
        let equal = made.equal.map(|(i, t)| (outputs[candidates[i]].clone(), t));
        let frame = match (leader, equal) {
            // Equal to a key of its own part: laid on it. The part it would get if it were not
            // computed all the same: the first pass, not knowing, computed it (`member_part`).
            (_, Some((to, t))) if to.part == o.part => {
                self.member_part(o.part, o.body, (made.solid, made.faces), solver)?;
                t * to.frame
            }
            (None, equal) => {
                if equal.is_none() {
                    left.turns.extend(self.made_turn(&o, &from, &frame)?);
                }
                self.set_output(&o, (made.solid, made.faces), solver)?;
                match equal {
                    // Equal to an earlier key: its part, plain, goes — the keys sharing it with it too.
                    Some((to, t)) => {
                        self.join_part(o.part, to.part, &o.key);
                        for x in outputs.iter_mut().filter(|x| x.part == o.part) {
                            (x.part, x.body) = (to.part, to.body);
                        }
                        t * to.frame
                    }
                    None => frame,
                }
            }
            (Some(_), equal) => {
                // The part it would get: computed in both passes, the same tasks.
                let own = self.member_part(o.part, o.body, (made.solid, made.faces), solver)?;
                let id = self.split_part(o.part, own, &g.name, &o.key)?;
                split = true;
                match equal {
                    // Equal to another part: it goes into it.
                    Some((to, t)) => {
                        self.join_part(id, to.part, &o.key);
                        (outputs[k].part, outputs[k].body) = (to.part, to.body);
                        t * to.frame
                    }
                    None => {
                        outputs[k].part = id;
                        frame
                    }
                }
            }
        };
        outputs[k].frame = frame;
        // Where they lie now: in the part it is made in now, by where it holds its generated body.
        let placement = self.placement_of(&outputs[k]);
        let first = leader_of(outputs, k).is_none();
        self.move_made(outputs[k].part, &o.key, first, &from, &placement);
        Ok(split)
    }

    /// The part of the output `o`, its own and its key first, its axes turning in its panel's
    /// plane with its key's frame (`to`; red along its face's longest edge, docs/tools/paneling.md)
    /// from where they lay (`from`): what it holds besides its generated body is to be turned into
    /// the new axes by that turn, about the part's origin, so that it keeps its orientation on the
    /// panel once its occurrences are moved by its key ([`Document::settle_key`]) — a turn the
    /// operation leaves to the one following it ([`MadeTurn`]). Only the turn about the frame's
    /// blue axis: the face tilting (a taper's slope changed) carries the part's bodies with it.
    fn made_turn(&self, o: &GeneratorOutput, from: &DAffine3, to: &DAffine3) -> Result<Option<MadeTurn>> {
        let Some(kept) = self.part(o.part)?.children.iter().find(|b| b.body == o.body).map(|b| b.placement) else { return Ok(None) };
        // The frame's change in its own axes, its tilt left out, brought into the part's.
        let change = turn_about(&((*from * kept).matrix3.inverse() * to.matrix3), DVec3::Z);
        let turn = kept.matrix3 * change * kept.matrix3.inverse();
        if turn.abs_diff_eq(glam::DMat3::IDENTITY, 1e-9) || turn.determinant() <= 0.0 {
            return Ok(None);
        }
        Ok(Some(MadeTurn { part: o.part, body: o.body, turn }))
    }

    /// What the part of `t` holds besides its generated body turned into its new axes, about the
    /// part's origin (`turn_content`, what « Réorienter » does to a component's content), its
    /// generated body held where it was, then its shape computed again.
    pub(crate) fn turn_made(&mut self, t: &MadeTurn, solver: &mut dyn Solver) -> Result<()> {
        let Some(i) = self.part(t.part)?.children.iter().position(|b| b.body == t.body) else { return Ok(()) };
        let kept = self.part(t.part)?.children[i].placement;
        self.turn_content(t.part, &DAffine3::from_mat3(t.turn))?;
        self.part_mut(t.part)?.children[i].placement = kept;
        self.recompute(t.part, None, solver)
    }

    /// The modules placing parts the generator `generator` made: what stands, chained, for the
    /// part it consumed (the module its gesture made, or a copy of it).
    pub(super) fn modules_of_generator(&self, generator: Id) -> Vec<Id> {
        let made: BTreeSet<Id> = self.generator(generator).map(|g| g.outputs.iter().map(|o| o.part).collect()).unwrap_or_default();
        self.modules_holding(|o| made.contains(&o.component))
    }

    /// The key `k` of `outputs` (the generator `generator`'s), chained: `made` for the generated
    /// body in the source of the generator its part is, placed by its `frame`. Sharing that part
    /// with an earlier key, split from it whether it is still equal or not — known in
    /// the operation's second pass only (`equal`, where it then goes), both passes recording the
    /// same tasks —, the split undone once all is made when it is (`undo_split`). The modules
    /// placing the parts of the generator it is now stand where it stood, moved as it is.
    #[allow(clippy::too_many_arguments)]
    fn make_chained(
        &mut self,
        generator: Id,
        outputs: &mut [GeneratorOutput],
        k: usize,
        made: KeyMade,
        equal: Option<(DAffine3, DAffine3)>,
        left: &mut Left,
        solver: &mut dyn Solver,
    ) -> Result<()> {
        let o = outputs[k].clone();
        let from = self.placement_of(&o);
        let mut part = o.part;
        if (0..k).any(|i| outputs[i].part == o.part) {
            let (components, generators): (BTreeSet<Id>, BTreeSet<Id>) =
                (self.components.keys().copied().collect(), self.generators.iter().map(|g| g.id).collect());
            let (copy, taken) = self.split_chained(o.part, &o.key)?;
            left.tried.push(TriedSplit {
                generator,
                key: o.key.clone(),
                shared: o.part,
                from,
                equal,
                taken,
                components: self.components.keys().copied().filter(|id| !components.contains(id)).collect(),
                generators: self.generators.iter().map(|g| g.id).filter(|id| !generators.contains(id)).collect(),
            });
            part = copy;
        }
        self.set_output(&GeneratorOutput { part, ..o.clone() }, (made.solid, made.faces), solver)?;
        (outputs[k].part, outputs[k].frame) = (part, made.frame);
        let placement = self.placement_of(&outputs[k]);
        let first = (0..k).all(|i| outputs[i].part != part);
        if self.generator(part).is_some_and(|g| g.in_place) {
            self.move_in_place(part, &(from.inverse() * placement));
        } else {
            for module in self.modules_of_generator(part) {
                self.move_made(module, &o.key, first, &from, &placement);
            }
        }
        Ok(())
    }

    /// The generator `generator`, made in place (its parts where the part it consumed was, in
    /// their own axes), its source's axes moved by `change` (in them): each part it made moved
    /// alike, its occurrences standing for that key by the change brought into its axes — its
    /// placement undone, then done again —, so that its source stays where it is; a part
    /// consumed again, the generator it is in turn (made in place, likewise; else the modules
    /// standing for it, as [`Document::make_chained`] moves them).
    fn move_in_place(&mut self, generator: Id, change: &DAffine3) {
        let Some(g) = self.generator(generator).cloned() else { return };
        for (i, out) in g.outputs.iter().enumerate() {
            let first = (0..i).all(|j| g.outputs[j].part != out.part);
            let at = self.placement_of(out);
            let inner = at.inverse() * *change * at;
            if self.part(out.part).is_ok() {
                self.change_occurrences(|o| o.component == out.part && stands_for(o, &out.key, first), |o| o.transform *= inner);
            } else if self.generator(out.part).is_some_and(|h| h.in_place) {
                self.move_in_place(out.part, &inner);
            } else {
                for module in self.modules_of_generator(out.part) {
                    self.move_made(module, &out.key, first, &DAffine3::IDENTITY, &inner);
                }
            }
        }
    }

    /// The generator `generator`, whose source is a part made shared by several keys of another
    /// generator, no longer equal for `key` — never that part's first key, so the occurrences
    /// standing for it say so —: a copy of it made for that key, its parts copied (`copy_generator`), and the modules placing them that stand for
    /// `key` copied onto them (`copy_module_onto`); the copy, whose source is given that key's
    /// panel and whose parts are then made again (docs/model/generators.md#recomputing).
    fn split_chained(&mut self, generator: Id, key: &OutputKey) -> Result<(Id, Vec<Taken>)> {
        let (copy, parts) = self.copy_generator(generator)?;
        let modules: BTreeSet<Id> = self.modules_of_generator(generator).into_iter().collect();
        let stands = |o: &ComponentOccurrence| modules.contains(&o.component) && o.key.as_ref() == Some(key);
        let holders = self.modules_holding(stands);
        let mut copies: BTreeMap<Id, Id> = BTreeMap::new();
        let mut taken: Vec<Taken> = Vec::new();
        for h in holders {
            let standing: Vec<(Id, Id)> = self.module(h)?.children().iter().filter(|o| stands(o)).map(|o| (o.id, o.component)).collect();
            for (occurrence, module) in standing {
                let to = match copies.get(&module) {
                    Some(to) => *to,
                    None => {
                        let to = self.copy_module_onto(module, &parts)?;
                        copies.insert(module, to);
                        to
                    }
                };
                if let Some(o) = self.module_mut(h)?.child_mut(occurrence) {
                    taken.push(Taken { holder: h, occurrence, component: o.component, key: o.key.clone(), transform: o.transform });
                    (o.component, o.key) = (to, None);
                }
            }
        }
        Ok((copy, taken))
    }

    /// A copy of the generator `generator`: its source, its kind, its outputs, each part copied
    /// (a chained one's generator copied in turn); with the copies of the parts by the originals.
    pub(super) fn copy_generator(&mut self, generator: Id) -> Result<(Id, BTreeMap<Id, Id>)> {
        let g = self.generator(generator).cloned().ok_or(Error::NotFound(generator))?;
        let id = self.fresh_id();
        let mut parts: BTreeMap<Id, Id> = BTreeMap::new();
        let mut outputs = g.outputs.clone();
        for o in &mut outputs {
            let to = match parts.get(&o.part) {
                Some(to) => *to,
                None if self.part(o.part).is_ok() => self.copy_component(o.part)?,
                None => {
                    let (to, inner) = self.copy_generator(o.part)?;
                    parts.extend(inner);
                    to
                }
            };
            parts.insert(o.part, to);
            o.part = to;
        }
        self.generators.push(Generator { id, outputs, ..g });
        Ok((id, parts))
    }

    /// A copy of the module `module` placing, in place of the parts of `parts`, their copies —
    /// and, in place of a module holding some at any depth, its copy so made.
    pub(super) fn copy_module_onto(&mut self, module: Id, parts: &BTreeMap<Id, Id>) -> Result<Id> {
        let copy = self.copy_component(module)?;
        let occurrences: Vec<(Id, Id)> = self.module(copy)?.children().iter().map(|o| (o.id, o.component)).collect();
        for (occurrence, component) in occurrences {
            let to = match parts.get(&component) {
                Some(to) => *to,
                None if self.module(component).is_ok() && self.holds_any(component, parts) => self.copy_module_onto(component, parts)?,
                None => continue,
            };
            if let Some(o) = self.module_mut(copy)?.child_mut(occurrence) {
                o.component = to;
            }
        }
        Ok(copy)
    }

    /// Does the module `module` place one of `parts`, at any depth?
    pub(super) fn holds_any(&self, module: Id, parts: &BTreeMap<Id, Id>) -> bool {
        self.module(module).is_ok_and(|m| {
            m.children()
                .iter()
                .any(|o| parts.contains_key(&o.component) || (self.module(o.component).is_ok() && self.holds_any(o.component, parts)))
        })
    }

    /// The occurrences of `part` standing for `key` (theirs, or none said when it is the part's
    /// `first`) moved by the change of its placement `from` to `to`.
    fn move_made(&mut self, part: Id, key: &OutputKey, first: bool, from: &DAffine3, to: &DAffine3) {
        if from.abs_diff_eq(*to, 1e-12) {
            return;
        }
        let change = from.inverse();
        self.change_occurrences(|o| o.component == part && stands_for(o, key, first), |o| o.transform = o.transform * change * *to);
    }

    /// The part `from`, `key`'s, gone into the part `to` an earlier key made: its occurrences
    /// place `to`, for `key` those standing for its first, the others for their own keys still.
    fn join_part(&mut self, from: Id, to: Id, key: &OutputKey) {
        self.change_occurrences(|o| o.component == from, |o| (o.component, o.key) = (to, o.key.take().or_else(|| Some(key.clone()))));
        self.components.remove(&from);
    }

    /// The part `part` would be with `made` for its generated body `def`: its content, that body
    /// given the solid, computed again standing as a part of its own for the while.
    fn member_part(&mut self, part: Id, def: Id, made: (Arc<Solid>, Option<FaceMap>), solver: &mut dyn Solver) -> Result<Part> {
        let c = self.component(part)?.clone();
        let ComponentKind::Part(mut content) = c.kind.clone() else { return Err(Error::NotAPart(part)) };
        renew(&mut content.bodies, def, made.0, made.1, solver)?;
        let id = self.fresh_id();
        Ok(self.standing_part(id, c.name.clone(), content, |d, id| d.recompute(id, None, solver))?.0)
    }

    /// A panel no longer equal to the one whose part `part` it shared: `own` a part of its own,
    /// named after the generator's source (« Caisson#4 »), with what `part` is besides its bodies;
    /// the occurrences standing for `key` place it now.
    fn split_part(&mut self, part: Id, own: Part, name: &str, key: &OutputKey) -> Result<Id> {
        let from = self.component(part)?.clone();
        let base = crate::name_base(name).to_owned();
        let name = numbered_name(&base, 1, |n| self.components.values().any(|c| c.name == n));
        let id = self.piece_of(&from, &name, own)?;
        self.change_occurrences(|o| o.component == part && o.key.as_ref() == Some(key), |o| (o.component, o.key) = (id, None));
        Ok(id)
    }

    /// Is the body of `o` there: in the part it names, or in the source of the generator
    /// it names (chained)?
    pub(super) fn makes(&self, o: &GeneratorOutput) -> bool {
        match self.part(o.part) {
            Ok(p) => p.body(o.body).is_some(),
            Err(_) => self.generator(o.part).is_some_and(|g| g.source.body(o.body).is_some()),
        }
    }

    /// `solid` for the generated body of `o`, its part (or the source holding it) computed again.
    fn set_output(&mut self, o: &GeneratorOutput, (solid, faces): (Arc<Solid>, Option<FaceMap>), solver: &mut dyn Solver) -> Result<()> {
        if self.part(o.part).is_ok() {
            let mut p = self.part(o.part)?.clone();
            renew(&mut p.bodies, o.body, solid, faces, solver)?;
            *self.part_mut(o.part)? = p;
            return self.recompute(o.part, None, solver);
        }
        if self.generator(o.part).is_none() {
            return Ok(());
        }
        self.on_source(o.part, |d, id| {
            renew(&mut d.part_mut(id)?.bodies, o.body, solid, faces, solver)?;
            d.recompute(id, None, solver)
        })
    }
}

/// What a kind computed for one key, for [`Document::settle_key`]: its solid and face map in
/// the axes a part of its own gets for it, those axes in the source's (`frame`: a panel's own; a
/// slab's the source's, or where its part took another's place), and which of the key's
/// candidates it is equal to, moved onto it by.
struct KeyMade {
    solid: Arc<Solid>,
    faces: Option<FaceMap>,
    frame: DAffine3,
    equal: Option<(usize, DAffine3)>,
}

/// The first output before `k` sharing its part (its leader), if any.
fn leader_of(outputs: &[GeneratorOutput], k: usize) -> Option<usize> {
    (0..k).find(|&j| outputs[j].part == outputs[k].part)
}

/// An occurrence a split took: where it is (its module, its id), then what it placed, for which
/// key, where — what [`Document::undo_split`] gives it back.
struct Taken {
    holder: Id,
    occurrence: Id,
    component: Id,
    key: Option<OutputKey>,
    transform: DAffine3,
}

/// What an update of the generators tells the operation it is in: the parts made whose content is
/// to turn, and all those it made again (with the generators chained, by their ids) — which of them
/// an occurrence places, and where, the first pass does not know: what depends on it is left to the
/// operation following (docs/model/generators.md#recomputing).
#[derive(Default)]
pub(crate) struct Remade {
    pub(crate) turns: Vec<MadeTurn>,
    pub(crate) parts: BTreeSet<Id>,
}

/// What an update of the generators leaves for after it: the splits tried, undone once all is
/// made when found equal after all; the parts made whose axes turned in their panel's plane, their
/// content to turn by the operation following ([`MadeTurn`]).
#[derive(Default)]
struct Left {
    tried: Vec<TriedSplit>,
    turns: Vec<MadeTurn>,
}

/// A split tried for the key `key` of the generator `generator`, chained to the generator
/// `shared` its earlier key shares ([`Document::split_chained`]): what it made, the occurrences
/// it took, the key's placement `from` before; `equal`: the key found equal to the earlier one
/// after all (the second pass), its frame and placement then.
struct TriedSplit {
    generator: Id,
    key: OutputKey,
    shared: Id,
    from: DAffine3,
    equal: Option<(DAffine3, DAffine3)>,
    taken: Vec<Taken>,
    components: Vec<Id>,
    generators: Vec<Id>,
}

/// The generated body `def` of `defs` given `solid` and its names (held while that
/// solid is its), then the compositions holding it computed again, the innermost first: a round
/// over it found on its edges again (docs/decisions/0042-body-nodes-operators.md).
fn renew(defs: &mut [Body], def: Id, solid: Arc<Solid>, faces: Option<FaceMap>, solver: &mut dyn Solver) -> Result<()> {
    let Some(d) = defs.iter_mut().find(|d| d.id == def) else { return Ok(()) };
    d.kept_faces_of = if faces.is_some() { skraft_kernel::names::fingerprint(solid.record()) } else { 0 };
    d.kept_faces = faces.unwrap_or_default();
    d.solid = solid;
    // The compositions holding it, those holding fewer first: the innermost.
    let mut holding: Vec<(usize, Id)> = defs
        .iter()
        .filter(|g| g.is_composition())
        .filter_map(|g| {
            let under = crate::document::used_bodies(defs, g.children());
            under.contains(&def).then_some((under.len(), g.id))
        })
        .collect();
    holding.sort();
    for (_, id) in holding {
        let Some(composition) = defs.iter().find(|d| d.id == id).and_then(|d| d.composition.clone()) else { continue };
        let (solid, composition, inner) = Document::computed_composition(defs, composition, &[], solver)?;
        crate::ops::note_refused(defs, inner);
        if let Some(d) = defs.iter_mut().find(|d| d.id == id) {
            d.solid = solid;
            d.composition = Some(composition);
        }
    }
    Ok(())
}
