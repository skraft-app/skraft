//! Parts and bodies stretched across cutters (docs/tools/stretch.md).

use skraft_kernel::Stretch;

use crate::document::{BodyDef, Document, Id};
use crate::stretch::{BodyStretch, StretchPlan};
use crate::{Error, Refusal, Result};

use super::Solver;

impl Document {
    /// Stretches `part` (docs/tools/stretch.md): each body moved when in one section, stretched in its own
    /// axes across a cutter (its profile kept when it stays one, docs/tools/prism.md), and its guides;
    /// then computes it again.
    pub(crate) fn stretch_part(&mut self, part: Id, stretch: &Stretch, solver: &mut dyn Solver) -> Result<()> {
        self.stretch_bodies(part, None, stretch, solver)?;
        self.stretch_guides(part, stretch, None)?;
        self.recompute(part, None, solver)
    }

    /// Stretches the bodies `ids` of `part` (all of them: `None`) by `stretch`, in the part's
    /// axes (docs/model/bodies.md, after docs/tools/stretch.md' components): a body lying in one section is moved; one
    /// across a cutter changes its definition, the stretch taken in its own axes (its profile
    /// kept when it stays one, docs/tools/prism.md). Bodies of one definition stretched alike keep one;
    /// the change most of them take is made to it in place — the bodies not reached show it
    /// too —, the others go to copies; all of them do when a body reached keeps the shape (only
    /// moved). The part is not computed again.
    pub(super) fn stretch_bodies(&mut self, part: Id, ids: Option<&[Id]>, stretch: &Stretch, solver: &mut dyn Solver) -> Result<()> {
        let p = self.part(part)?.clone();
        let BodyStretch { moved, changes } = p.body_stretch(ids, stretch);
        let mut defs = p.defs.clone();
        let mut bodies = p.bodies.clone();
        for c in &changes {
            let def = p.def(c.def).ok_or(Error::NotFound(c.def))?;
            let (stretched, inner) = self.stretched_def(&p.defs, def, &c.local, solver)?;
            defs.extend(inner);
            if c.in_place {
                if let Some(d) = defs.iter_mut().find(|d| d.id == c.def) {
                    *d = stretched;
                }
            } else {
                let id = self.fresh_id();
                let copy = self.renamed_children(BodyDef { id, ..stretched });
                for b in bodies.iter_mut().filter(|b| c.bodies.contains(&b.id)) {
                    b.def = copy.id;
                }
                defs.push(copy);
            }
            for b in bodies.iter_mut().filter(|b| c.bodies.contains(&b.id)) {
                b.placement = c.placement_of(b);
            }
        }
        for b in &mut bodies {
            if let Some((_, t)) = moved.iter().find(|(id, _)| *id == b.id) {
                b.placement = *t;
            }
        }
        let p = self.part_mut(part)?;
        (p.defs, p.bodies) = (defs, bodies);
        p.drop_unused_defs();
        Ok(())
    }

    /// The definition `def` (of the definitions `defs`) stretched by `local`, in its axes, under
    /// its id; and the definitions it now needs that `defs` lacks. A leaf has its solid
    /// stretched (its profile kept when it stays one, docs/tools/prism.md); a composition has its children
    /// stretched in turn — each in one section moved, each across a cutter given a definition
    /// of its own, stretched in its axes — then is computed again.
    fn stretched_def(
        &mut self,
        defs: &[BodyDef],
        def: &BodyDef,
        local: &Stretch,
        solver: &mut dyn Solver,
    ) -> Result<(BodyDef, Vec<BodyDef>)> {
        let Some(g) = &def.composition else {
            let profile = def.profile.as_ref().and_then(|f| f.stretched(local));
            let solid = match (&def.profile, &profile) {
                // A turned body: along its axis only, rebuilt from its half profile (docs/tools/turned-bodies.md).
                (Some(f), None) if f.is_turned() => return Err(Error::Invalid(Refusal::TurnedAcross)),
                (_, Some(f)) if f.is_turned() => solver.primitive(&f.primitive())?,
                // Its arcs across a cutter kept circles: rebuilt from the profile
                // (docs/decisions/0084-stretch-keeps-profile-arcs-circular.md).
                (Some(was), Some(f)) if was.arcs_across(local) => solver.primitive(&f.primitive())?,
                _ => solver.stretch(&def.solid, local)?,
            };
            return Ok((BodyDef { solid, profile, ..def.clone() }, Vec::new()));
        };
        let BodyStretch { moved, changes } = crate::stretch::bodies_stretch(defs, &g.children, None, local);
        let mut children = g.children.clone();
        let mut extra: Vec<BodyDef> = Vec::new();
        for c in &changes {
            let inner = defs.iter().find(|d| d.id == c.def).ok_or(Error::NotFound(c.def))?;
            let (stretched, more) = self.stretched_def(defs, inner, &c.local, solver)?;
            let id = self.fresh_id();
            let copy = self.renamed_children(BodyDef { id, ..stretched });
            for b in children.iter_mut().filter(|b| c.bodies.contains(&b.id)) {
                b.def = copy.id;
                b.placement = c.placement_of(b);
            }
            extra.extend(more);
            extra.push(copy);
        }
        for b in &mut children {
            if let Some((_, t)) = moved.iter().find(|(id, _)| *id == b.id) {
                b.placement = *t;
            }
        }
        let all: Vec<BodyDef> = defs.iter().chain(&extra).cloned().collect();
        let group = crate::BodyComposition { children, ..def.composition.clone().unwrap_or_default() };
        // Its children stretched first (`stretched_def`), each computed on its own: no node
        // inside is computed with it.
        let (solid, group, _) = Self::computed_composition(&all, group, &[], solver)?;
        Ok((BodyDef { solid, composition: Some(group), ..def.clone() }, extra))
    }
}

/// How far a stretch may go while every profile it stretches stays one
/// ([`Document::profile_range`]): the range of its move, and how many bodies would lose their
/// profile past each end (0: that end is not the profiles').
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProfileRange {
    pub range: (f64, f64),
    pub lost: (usize, usize),
}

/// What a stretch would do that its tool warns of before it starts
/// ([`Document::stretch_warnings`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StretchWarnings {
    /// Bodies turned from a profile into a free shape whatever its length, either way (a cutter
    /// across a half circle, a stretch askew); those lost one way only bound it
    /// ([`Document::profile_range`], docs/decisions/0084-stretch-keeps-profile-arcs-circular.md).
    /// A turned body is not counted: its stretch is refused instead (docs/tools/turned-bodies.md).
    pub profiles_lost: usize,
    /// Parts made it detaches before stretching them as any part: picked partly (one panel of a
    /// carcass) or along an axis their generator fixes (docs/model/generators.md#the-parts-made).
    pub detached: usize,
    /// Parts detached before from the generators whose sources it stretches, which stay as they
    /// are — a frozen part no longer fitting its neighbours. Counted, not shown: a part detached
    /// keeps no link to its generator.
    pub left_behind: usize,
}

impl Document {
    /// The range of the move `d` of the stretch `op` — given for `d` = 1, its sections' moves
    /// proportional to `d` — within `range`, past which a body would lose its profile (a
    /// compression leaving an arc no room for its sagitta, flattening it, or folding the outline):
    /// the stretch stops there rather than lose it in silence. A profile lost for the least move
    /// (a cutter across a half circle) does not bound it: the tool warns of it before
    /// (docs/decisions/0084-stretch-keeps-profile-arcs-circular.md).
    pub fn profile_range(&self, op: &crate::Operation, range: (f64, f64)) -> ProfileRange {
        /// Beyond this, a move is taken as unbounded.
        const FAR: f64 = 1e5;
        let leaves = self.stretched_profiles(op, None);
        // Those lost either way are lost whatever the length: warned of, not bounding.
        let mine: Vec<_> = leaves.iter().filter(|l| !lost_anyway(l)).collect();
        let bound = |end: f64, sign: f64| -> (f64, usize) {
            let far = sign * end.abs().min(FAR);
            if mine.iter().all(|l| kept(l, far)) {
                return (end, 0);
            }
            // Kept as it is: from no move at all, an arc already at its limit holding it there.
            let (mut ok, mut lost) = (0.0, far);
            while (lost - ok).abs() > EPS {
                let mid = (ok + lost) / 2.0;
                if mine.iter().all(|l| kept(l, mid)) {
                    ok = mid;
                } else {
                    lost = mid;
                }
            }
            (ok, mine.iter().filter(|l| !kept(l, lost)).count())
        };
        let (lo, lo_lost) = if range.0 < 0.0 { bound(range.0, -1.0) } else { (range.0, 0) };
        let (hi, hi_lost) = if range.1 > 0.0 { bound(range.1, 1.0) } else { (range.1, 0) };
        ProfileRange { range: (lo, hi), lost: (lo_lost, hi_lost) }
    }

    /// What the stretch `op` would do that its tool warns of before it starts, from one plan
    /// (docs/tools/stretch.md#the-plan).
    pub fn stretch_warnings(&self, op: &crate::Operation) -> StretchWarnings {
        let plan = match op {
            crate::Operation::Stretch { context, occurrences, frame, axis, cuts, moves, .. } => {
                self.stretch_plan(context, occurrences, frame, *axis, cuts, moves).ok()
            }
            _ => None,
        };
        let profiles_lost = self.stretched_profiles(op, plan.as_ref()).iter().filter(|l| !l.0.is_turned() && lost_anyway(l)).count();
        let Some(plan) = plan else { return StretchWarnings { profiles_lost, ..StretchWarnings::default() } };
        // The generators whose sources it stretches.
        let generators: std::collections::BTreeSet<Id> = plan.images.iter().filter(|i| i.stretch.is_some()).map(|i| i.generator).collect();
        StretchWarnings {
            profiles_lost,
            detached: plan.detaching.len(),
            left_behind: generators.iter().filter_map(|g| self.generator(*g)).map(|g| g.detached.len()).sum(),
        }
    }

    /// The profiles of the bodies the stretch `op` reaches, each with the stretch in its axes;
    /// `plan`, an `Operation::Stretch`'s when made already.
    fn stretched_profiles(&self, op: &crate::Operation, plan: Option<&StretchPlan>) -> Vec<(crate::BodyProfile, Stretch)> {
        let mut out = Vec::new();
        match op {
            crate::Operation::Stretch { context, occurrences, frame, axis, cuts, moves, scope, .. } => {
                let made;
                let plan = match plan {
                    Some(p) => p,
                    None => match self.stretch_plan(context, occurrences, frame, *axis, cuts, moves) {
                        Ok(p) => {
                            made = p;
                            &made
                        }
                        Err(_) => return out,
                    },
                };
                let Ok((_, parts)) = self.stretch_sketch(plan, *scope) else { return out };
                for sp in parts {
                    let Ok(p) = self.part(sp.from) else { continue };
                    for b in &p.bodies {
                        leaf_profiles(p, p.def_of(b), &sp.stretch.in_frame(&b.placement), &mut out, 0);
                    }
                }
            }
            crate::Operation::StretchBodies { target, bodies, frame, axis, cuts, moves, .. } => {
                let (Ok((_, p, _)), Ok(s)) = (self.resolve_part(target), Stretch::new(*axis, cuts.clone(), moves.clone())) else {
                    return out;
                };
                for c in p.body_stretch(Some(bodies), &s.in_frame(&frame.inverse())).changes {
                    if let Some(def) = p.def(c.def) {
                        leaf_profiles(p, def, &c.local, &mut out, 0);
                    }
                }
            }
            _ => {}
        }
        out
    }
}

/// The least move tried, and how close a bound is sought (mm).
const EPS: f64 = 1e-3;

/// The stretch `s` with its moves times `d`.
fn scaled(s: &Stretch, d: f64) -> Option<Stretch> {
    Stretch::new(s.axis(), s.cuts().to_vec(), s.moves().iter().map(|m| m * d).collect()).ok()
}

/// Does the profile stay one, stretched by `s` times `d`?
fn kept((f, s): &(crate::BodyProfile, Stretch), d: f64) -> bool {
    scaled(s, d).is_some_and(|s| f.stretched(&s).is_some())
}

/// Is the profile lost for the least move, either way?
fn lost_anyway(l: &(crate::BodyProfile, Stretch)) -> bool {
    !kept(l, EPS) && !kept(l, -EPS)
}

/// The profiles of the leaves of `def` (of the part `p`), stretched by `local` in its axes,
/// added to `out` with the stretch in theirs.
fn leaf_profiles(p: &crate::Part, def: &BodyDef, local: &Stretch, out: &mut Vec<(crate::BodyProfile, Stretch)>, depth: usize) {
    if depth > crate::document::MAX_DEPTH || def.source.follows() {
        return;
    }
    match (&def.composition, &def.profile) {
        (Some(g), _) => {
            for c in &g.children {
                if let Some(d) = p.def(c.def) {
                    leaf_profiles(p, d, &local.in_frame(&c.placement), out, depth + 1);
                }
            }
        }
        (None, Some(f)) => out.push((f.clone(), local.clone())),
        (None, None) => {}
    }
}
