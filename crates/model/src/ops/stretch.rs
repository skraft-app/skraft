//! Parts and bodies stretched across cutters (docs/tools/stretch.md).

use skraft_kernel::Stretch;

use crate::document::{BodyDef, Document, Id};
use crate::stretch::BodyStretch;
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
