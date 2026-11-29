//! Bodies pasted into a part (docs/tools/copy-paste.md).

use std::sync::Arc;

use glam::DAffine3;

use crate::clipboard::BodyFragment;
use crate::document::{Body, BodyDef, Document, EntityPath, Guide, Id};
use crate::{Error, FastMap, Refusal, Result};

use super::{Outcome, Scope, Solver, is_rigid};

impl Document {
    /// Adds to the part `target` places the bodies and guides of `fragment`, moved by `transform`
    /// in the part's axes ([`Operation::PasteBodies`]).
    pub(super) fn paste_bodies(
        &mut self,
        target: &EntityPath,
        fragment: &BodyFragment,
        transform: &DAffine3,
        scope: Scope,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        if !is_rigid(transform) {
            return Err(Error::Invalid(Refusal::NotRigid));
        }
        if fragment.is_empty() {
            return Err(Error::Invalid(Refusal::NothingPasted));
        }
        self.resolve_part(target)?;
        if scope == Scope::This && !fragment.bodies.is_empty() {
            self.separate(target)?;
        }
        let (part, p, _) = self.resolve_part(target)?;
        // Into the part copied from, its definitions as they are: the bodies pasted are
        // copies of theirs; elsewhere, copies of the definitions.
        let here = |b: &Body| {
            let from = fragment.defs.iter().find(|d| d.id == b.def);
            p.def(b.def).is_some_and(|d| from.is_some_and(|f| Arc::ptr_eq(&f.solid, &d.solid) && f.profile == d.profile))
        };
        let (same, other): (Vec<&Body>, Vec<&Body>) = fragment.bodies.iter().partition(|b| here(b));
        let other: Vec<Body> = other.into_iter().cloned().collect();
        let mut copies: Vec<Body> = Vec::with_capacity(fragment.bodies.len());
        for b in same {
            copies.push(Body { id: self.fresh_id(), placement: *transform * b.placement, ..b.clone() });
        }
        let (defs, rest) = self.copies_of_bodies(&fragment.defs, &other, transform);
        copies.extend(rest);
        let mut created: Vec<Id> = copies.iter().map(|b| b.id).collect();
        if !copies.is_empty() {
            let p = self.part_mut(part)?;
            p.defs.extend(defs);
            p.bodies.extend(copies);
            self.recompute(part, Some(&created), solver)?;
        }
        let guides: Vec<Guide> = fragment.guides.iter().map(|g| g.moved(self.fresh_id(), transform)).collect();
        created.extend(guides.iter().map(|g| g.id));
        self.component_mut(part)?.guides.extend(guides);
        Ok(Outcome { bodies: created, ..Outcome::default() })
    }

    /// Copies of `bodies` moved by `t`, and of the definitions `defs` they use through groups,
    /// all with fresh ids — bodies sharing a definition still share its copy: what another part
    /// receives.
    pub(super) fn copies_of_bodies(&mut self, defs: &[BodyDef], bodies: &[Body], t: &DAffine3) -> (Vec<BodyDef>, Vec<Body>) {
        let used = crate::document::used_defs(defs, bodies);
        let kept: Vec<&BodyDef> = defs.iter().filter(|d| used.contains(&d.id)).collect();
        let renamed: FastMap<Id, Id> = kept.iter().map(|d| (d.id, self.fresh_id())).collect();
        let mut out_defs = Vec::with_capacity(kept.len());
        for d in kept {
            // In another part it is a shape of its own: its link stays with the body it was, and
            // an imprint is no longer made of a body there.
            let mut copy = BodyDef { id: renamed[&d.id], source: crate::BodySource::Local, imprint: None, ..d.clone() };
            if let Some(g) = &mut copy.group {
                g.children.retain(|c| renamed.contains_key(&c.def));
                g.children.iter_mut().for_each(|c| c.def = renamed[&c.def]);
            }
            out_defs.push(self.renamed_children(copy));
        }
        let mut out = Vec::with_capacity(bodies.len());
        for b in bodies {
            let Some(&def) = renamed.get(&b.def) else { continue };
            out.push(Body { id: self.fresh_id(), def, placement: *t * b.placement, ..b.clone() });
        }
        (out_defs, out)
    }
}
