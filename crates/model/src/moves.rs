//! Bodies moved in a part's tree (docs/model/bodies.md#moving-bodies, decision 0044): from a
//! level of the part — its root, a composition or a body node — to another, or out of the part as a
//! new one. The world place is kept. Inside the part an occurrence keeps its id and its body,
//! and the names of the body nodes above both levels follow it (`[g1, b]` becomes `[g2, b]`);
//! a node it leaves loses the edges it took on it (in error, said). A composition shared by several
//! copies, left or entered, is made unique first. A body keeps what it does: its sign is
//! changed when the signs on its way differ (out of a machining composition, into one). A
//! generator's source, entered through a part it made, is a tree of its own: a move inside it is
//! made there; into it or out of it, as into or out of a part.

use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::sync::Arc;

use glam::DAffine3;

use crate::document::{Body, BodyOccurrence, ComponentOccurrence, Document, EntityPath, Id, Part, Sign};
use crate::ops::{BodiesTo, Operation, Outcome, Scope, Solver, Warning, note_refused, relocate};
use crate::{Error, Refusal, Result};

/// The bodies of the level `path` of `p` (the bodies leading to a composition from the part's root;
/// empty: its root).
fn level<'a>(p: &'a Part, path: &[Id]) -> Result<&'a [BodyOccurrence]> {
    match path.last() {
        None => Ok(&p.children),
        Some(_) => {
            let (def, _) = p.composition_at(path)?;
            Ok(p.body(def).map_or(&[][..], |d| d.children()))
        }
    }
}

/// [`level`], to change; its failures with it.
fn level_mut<'a>(p: &'a mut Part, path: &[Id]) -> Result<(&'a mut Vec<BodyOccurrence>, &'a mut BTreeSet<Id>)> {
    match path.last() {
        None => Ok((&mut p.children, &mut p.failed)),
        Some(_) => {
            let (def, _) = p.composition_at(path)?;
            let g = p.bodies.iter_mut().find(|d| d.id == def).and_then(|d| d.composition.as_mut()).ok_or(Error::NotFound(def))?;
            Ok((&mut g.children, &mut g.failed))
        }
    }
}

/// What the level `path` does to the part: adds (positive) or takes away (negative), the signs
/// of the compositions on its way multiplied.
fn effective(p: &Part, path: &[Id]) -> Result<Sign> {
    let mut sign = Sign::Positive;
    let mut bodies: &[BodyOccurrence] = &p.children;
    for id in path {
        let b = bodies.iter().find(|b| b.id == *id).ok_or(Error::NotFound(*id))?;
        if b.sign == Sign::Negative {
            sign = flip(sign);
        }
        bodies = p.body_of(b).children();
    }
    Ok(sign)
}

/// The other of adding and taking away; an intersection stays one, it limits wherever it goes
/// (docs/decisions/0045-intersection-a-third-sign.md).
fn flip(s: Sign) -> Sign {
    match s {
        Sign::Positive => Sign::Negative,
        Sign::Negative => Sign::Positive,
        Sign::Intersect => Sign::Intersect,
    }
}

/// The compositions `path` goes through, from the part's root (each a path, the shortest first).
fn prefixes(path: &[Id]) -> impl Iterator<Item = Vec<Id>> + '_ {
    (1..=path.len()).map(|n| path[..n].to_vec())
}

/// The body nodes of `p` in error, by body.
fn refused(p: &Part) -> BTreeSet<Id> {
    p.bodies.iter().filter(|d| d.composition.as_ref().is_some_and(|g| g.refused.is_some())).map(|d| d.id).collect()
}

impl Document {
    /// [`Operation::MoveBodies`].
    pub(crate) fn move_bodies(
        &mut self,
        from: &EntityPath,
        bodies: &[Id],
        to: &BodiesTo,
        copy: bool,
        scope: Scope,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        if bodies.is_empty() {
            return Err(Error::Invalid(Refusal::NoBodies));
        }
        // « Celle-ci »: the part, or the source, of the occurrence alone, then changed whole.
        let scope = match scope {
            Scope::This if self.holder_of(from)?.2 > 0 => {
                self.separate_source(from)?;
                Scope::All
            }
            Scope::This => {
                self.separate(from)?;
                scope
            }
            Scope::All => scope,
        };
        let (holder, p, n) = self.holder_of(from)?;
        let here = level(p, &from.composition[n..])?;
        if let Some(b) = bodies.iter().find(|b| !here.iter().any(|h| h.id == **b)) {
            return Err(Error::NotFound(*b));
        }
        // Out of its part, a generated body under a node would leave its generator making nothing
        // there (« Détacher » first, docs/model/generators.md#the-parts-made).
        let beside = |level: &[Id]| EntityPath { composition: level.to_vec(), ..from.clone() };
        let there = match to {
            BodiesTo::Level(to) => Some(beside(to)),
            BodiesTo::NewPart(_) => None,
            BodiesTo::Part(to) => Some(to.clone()),
        };
        // The level it goes to in the same tree: another occurrence of the same part, or another
        // part made from the same source, its level.
        let within = match &there {
            Some(to) => self.holder_of(to).map(|(h, _, n)| (h == holder).then(|| to.composition[n..].to_vec()))?,
            None => None,
        };
        if within.is_none() && !copy && here.iter().any(|b| bodies.contains(&b.id) && p.holds_generated(b)) {
            return Err(Error::Invalid(Refusal::GeneratedBody));
        }
        let before = refused(p);
        let mut outcome = match (to, within) {
            // Inside a source: there, the source standing as a part.
            (_, Some(level)) if n > 0 => {
                let from = beside(&from.composition[n..]);
                let op =
                    Operation::MoveBodies { from: from.clone(), occurrences: bodies.to_vec(), to: BodiesTo::Level(level), copy, scope };
                return self.apply_in_source(&from, holder, &op, solver);
            }
            (_, Some(level)) => self.move_in_part(holder, from, bodies, &level, copy, solver)?,
            (BodiesTo::NewPart(occurrences), None) => self.move_to_new_part(from, bodies, occurrences, copy, scope, solver)?,
            (BodiesTo::Level(to), None) => self.move_to_part(from, bodies, &beside(to), copy, scope, solver)?,
            (BodiesTo::Part(to), None) => self.move_to_part(from, bodies, to, copy, scope, solver)?,
        };
        // The nodes it left in error, said.
        let p = self.content(holder)?;
        let in_error: Vec<String> =
            p.bodies.iter().filter(|d| !before.contains(&d.id) && refused(p).contains(&d.id)).map(|d| d.name.clone()).collect();
        if let Some(Warning::Moved { in_error: e, .. }) = &mut outcome.warning {
            *e = in_error;
        } else if !in_error.is_empty() {
            outcome.warning = Some(Warning::Moved { made_unique: Vec::new(), in_error });
        }
        if matches!(&outcome.warning, Some(Warning::Moved { made_unique, in_error }) if made_unique.is_empty() && in_error.is_empty()) {
            outcome.warning = None;
        }
        Ok(outcome)
    }

    /// What the level `path` leads to does to what holds it, its part or its source ([`effective`]).
    fn effect_at(&self, path: &EntityPath) -> Result<Sign> {
        let (_, p, n) = self.holder_of(path)?;
        effective(p, &path.composition[n..])
    }

    /// The composition the bodies `path` leads to, made its own when its body is shared by
    /// several occurrences of `part`: its children's ids, old → new; none when it is not shared (or
    /// `path` is the root).
    fn own_composition(&mut self, part: Id, path: &[Id]) -> Result<Option<Vec<(Id, Id)>>> {
        let Some(&g) = path.last() else { return Ok(None) };
        let p = self.part(part)?;
        let def = p.descendant(g).ok_or(Error::NotFound(g))?.body;
        if p.copies_of(def) < 2 {
            return Ok(None);
        }
        let d = p.body(def).cloned().ok_or(Error::NotFound(def))?;
        let fresh = self.fresh_id();
        let (copy, renamed) = self.renamed_children_map(Body { id: fresh, ..d });
        let p = self.part_mut(part)?;
        if let Some(b) = p.descendant_mut(g) {
            b.body = copy.id;
        }
        p.bodies.push(copy);
        Ok(Some(renamed))
    }

    /// The move to another level of the same part.
    fn move_in_part(
        &mut self,
        part: Id,
        from: &EntityPath,
        bodies: &[Id],
        to: &[Id],
        copy: bool,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        let (mut src, mut dst, mut bodies) = (from.composition.clone(), to.to_vec(), bodies.to_vec());
        if src == dst {
            return Ok(Outcome::default());
        }
        // Into one of the bodies moved: into itself.
        if dst.iter().any(|g| bodies.contains(g)) {
            return Err(Error::Cycle);
        }
        self.part(part)?.composition_chain(&dst)?;
        // Paths from the part's root, old → new: what the names of the nodes on the way follow.
        let mut relocated: Vec<(Vec<Id>, Vec<Id>)> = Vec::new();
        let mut made_unique = Vec::new();
        for leaving in [true, false] {
            let path = if leaving { src.clone() } else { dst.clone() };
            let Some(renamed) = self.own_composition(part, &path)? else { continue };
            made_unique.push(*path.last().expect("a shared group"));
            let n = path.len();
            let follow = |q: &mut Vec<Id>| {
                if q.len() > n
                    && q[..n] == path[..]
                    && let Some((_, new)) = renamed.iter().find(|(old, _)| *old == q[n])
                {
                    q[n] = *new;
                }
            };
            follow(&mut src);
            follow(&mut dst);
            if leaving {
                for b in &mut bodies {
                    if let Some((_, new)) = renamed.iter().find(|(old, _)| old == b) {
                        *b = *new;
                    }
                }
            }
            relocated.extend(
                renamed
                    .iter()
                    .map(|&(old, new)| (path.iter().copied().chain([old]).collect(), path.iter().copied().chain([new]).collect())),
            );
        }
        // Placed in the axes of where they go, each keeping what it does.
        let p = self.part(part)?;
        let ((_, src_t), (_, dst_t)) = (p.composition_chain(&src)?, p.composition_chain(&dst)?);
        let into: DAffine3 = dst_t.inverse() * src_t;
        let turn = effective(p, &src)? != effective(p, &dst)?;
        let moving: Vec<BodyOccurrence> = level(p, &src)?.iter().filter(|b| bodies.contains(&b.id)).cloned().collect();
        let mut placed = Vec::with_capacity(moving.len());
        for b in moving {
            let id = if copy { self.fresh_id() } else { b.id };
            let sign = if turn { flip(b.sign) } else { b.sign };
            placed.push(BodyOccurrence { id, sign, placement: into * b.placement, ..b });
        }
        let p = self.part_mut(part)?;
        if !copy {
            let (children, failed) = level_mut(p, &src)?;
            children.retain(|b| !bodies.contains(&b.id));
            failed.retain(|f| !bodies.contains(f));
            relocated.extend(bodies.iter().map(|&b| (src.iter().copied().chain([b]).collect(), dst.iter().copied().chain([b]).collect())));
        }
        level_mut(p, &dst)?.0.extend(placed.iter().cloned());
        // The names of every composition on the way of either level follow the bodies that stay under
        // it; a node a body left keeps its names, lost (in error).
        let mut levels: Vec<Vec<Id>> = prefixes(&src).chain(prefixes(&dst)).collect();
        levels.sort();
        levels.dedup();
        for at in &levels {
            let moves: Vec<(Vec<Id>, Vec<Id>)> = relocated
                .iter()
                .filter(|(old, new)| old.starts_with(at) && new.starts_with(at))
                .map(|(old, new)| (old[at.len()..].to_vec(), new[at.len()..].to_vec()))
                .collect();
            if moves.is_empty() {
                continue;
            }
            let (def, _) = p.composition_at(at)?;
            if let Some(g) = p.bodies.iter_mut().find(|d| d.id == def).and_then(|d| d.composition.as_mut()) {
                relocate(g, &[], &moves);
            }
        }
        // The compositions on the way computed again, the deepest first, then the part.
        levels.sort_by_key(|l| Reverse(l.len()));
        for at in &levels {
            let p = self.part(part)?;
            let (def, _) = p.composition_at(at)?;
            let Some(group) = p.body(def).and_then(|d| d.composition.clone()) else { continue };
            let defs = p.bodies.clone();
            let (solid, group, inner) = Self::computed_composition(&defs, group, &[], solver)?;
            let p = self.part_mut(part)?;
            note_refused(&mut p.bodies, inner);
            if let Some(d) = p.bodies.iter_mut().find(|d| d.id == def) {
                d.solid = solid;
                d.composition = Some(group);
            }
        }
        let p = self.part_mut(part)?;
        p.drop_unused_bodies();
        self.recompute(part, None, solver)?;
        let p = self.part(part)?;
        let made_unique: Vec<String> = made_unique.iter().filter_map(|g| p.descendant(*g)).map(|b| p.body_of(b).name.clone()).collect();
        Ok(Outcome {
            body_occurrences: placed.iter().map(|b| b.id).collect(),
            warning: Some(Warning::Moved { made_unique, in_error: Vec::new() }),
            ..Outcome::default()
        })
    }

    /// The move out of the part: a new part in the module `occurrences` leads to (the part's
    /// own: « Sortir de la pièce »), as bodies pasted out of a part (docs/tools/copy-paste.md),
    /// then those left taken away.
    fn move_to_new_part(
        &mut self,
        from: &EntityPath,
        bodies: &[Id],
        occurrences: &[Id],
        copy: bool,
        scope: Scope,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        let turn = self.effect_at(from)? == Sign::Negative;
        let mut fragment = self.bodies_fragment(from, bodies)?;
        if turn {
            fragment.children.iter_mut().for_each(|b| b.sign = flip(b.sign));
        }
        let context = self.context_of(occurrences)?;
        let transform = self.transform_of(occurrences)?.inverse();
        let outcome = self.apply_in_place(&Operation::PasteAsPart { context, fragment: Arc::new(fragment), transform }, solver)?;
        if !copy {
            self.apply_in_place(&Operation::DeleteBodies { target: from.clone(), occurrences: bodies.to_vec(), scope }, solver)?;
        }
        Ok(outcome)
    }

    /// The move into another part: bodies pasted into it, at the level `to` names, each keeping
    /// what it does there; then taken away from where they were.
    fn move_to_part(
        &mut self,
        from: &EntityPath,
        bodies: &[Id],
        to: &EntityPath,
        copy: bool,
        scope: Scope,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        let (src, dst) = (self.effect_at(from)?, self.effect_at(to)?);
        let mut fragment = self.bodies_fragment(from, bodies)?;
        if src != dst {
            fragment.children.iter_mut().for_each(|b| b.sign = flip(b.sign));
        }
        let (_, _, world) = self.resolve_container(to)?;
        let transform = world.inverse() * fragment.world;
        let outcome = self.apply_in_place(
            &Operation::PasteBodies { target: to.clone(), fragment: Arc::new(fragment), transform, scope: Scope::All },
            solver,
        )?;
        if !copy {
            self.apply_in_place(&Operation::DeleteBodies { target: from.clone(), occurrences: bodies.to_vec(), scope }, solver)?;
        }
        Ok(outcome)
    }

    /// [`Operation::MoveParts`]: the occurrences pasted into the part as bodies (positive, a
    /// part keeps adding; negative where the level takes away), then taken away from their
    /// module. A part into itself, or into a part a module moved holds, is refused.
    pub(crate) fn move_parts(
        &mut self,
        from: &[Id],
        occurrences: &[Id],
        to: &EntityPath,
        copy: bool,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        if occurrences.is_empty() {
            return Err(Error::Invalid(Refusal::NoBodies));
        }
        let context = self.context_of(from)?;
        let moved: Vec<Id> = self.occurrences_of(context, occurrences)?.iter().map(|o| o.component).collect();
        let (part, _, _) = self.resolve_part(to)?;
        // The target itself moved, or inside a module moved.
        let n = from.len();
        let inside = |o: &Id| to.occurrences.len() > n && to.occurrences[..n] == *from && to.occurrences[n] == *o;
        if moved.contains(&part) || occurrences.iter().any(inside) || (to.occurrences == from && occurrences.contains(&to.entity)) {
            return Err(Error::Cycle);
        }
        let negative = self.effect_at(to)? == Sign::Negative;
        let fragment = self.entities_fragment(from, occurrences)?;
        let (_, _, world) = self.resolve_container(to)?;
        let outcome = self.apply_in_place(
            &Operation::PasteParts { target: to.clone(), fragment: Arc::new(fragment), transform: world.inverse(), scope: Scope::All },
            solver,
        )?;
        if negative && !outcome.body_occurrences.is_empty() {
            let set = Operation::SetSign {
                target: to.clone(),
                occurrences: outcome.body_occurrences.clone(),
                sign: Sign::Negative,
                scope: Scope::All,
            };
            self.apply_in_place(&set, solver)?;
        }
        if !copy {
            self.apply_in_place(&Operation::Delete { context, entities: occurrences.to_vec() }, solver)?;
        }
        Ok(outcome)
    }

    /// [`Operation::MoveOccurrences`]: out of their module into another, their world place
    /// kept; that module's definition changes (every copy of it). Nothing to do into the
    /// module they lie in.
    pub(crate) fn move_occurrences(&mut self, from: &[Id], occurrences: &[Id], to: &[Id], copy: bool) -> Result<Outcome> {
        if occurrences.is_empty() {
            return Err(Error::Invalid(Refusal::NoBodies));
        }
        let (source, into) = (self.context_of(from)?, self.context_of(to)?);
        let moving: Vec<ComponentOccurrence> = self.occurrences_of(source, occurrences)?;
        if source == into {
            return Ok(Outcome::default());
        }
        // Into one of them, or a module one of them holds.
        if moving.iter().any(|o| self.contains_component(o.component, into)) {
            return Err(Error::Cycle);
        }
        let carry: DAffine3 = self.transform_of(to)?.inverse() * self.transform_of(from)?;
        let mut placed = Vec::with_capacity(moving.len());
        for o in moving {
            let id = if copy { self.fresh_id() } else { o.id };
            placed.push(ComponentOccurrence { id, transform: carry * o.transform, ..o });
        }
        if !copy {
            self.module_mut(source)?.children_mut().retain(|o| !occurrences.contains(&o.id));
        }
        let created: Vec<Id> = placed.iter().map(|o| o.id).collect();
        self.module_mut(into)?.children_mut().extend(placed);
        if !copy {
            self.links_moved(from, occurrences, to)?;
        }
        Ok(Outcome { created, ..Outcome::default() })
    }
}
