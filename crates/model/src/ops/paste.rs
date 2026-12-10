//! What is pasted or inserted (docs/tools/copy-paste.md): a document grafted into a module,
//! bodies as a new part or into a part.

use std::sync::Arc;

use glam::DAffine3;
use skraft_i18n::t;

use crate::clipboard::BodyFragment;
use crate::document::{Body, BodyDef, ComponentKind, Document, EntityPath, Guide, Id, Module, Occurrence, Part, Sign};
use crate::props::Props;
use crate::{Error, FastMap, Refusal, Result};

use super::{Outcome, Scope, Solver, Warning, is_rigid};

impl Document {
    /// Grafts the document `fragment` into `context`, moved by `transform` ([`Operation::Insert`]).
    pub(super) fn insert_fragment(&mut self, context: Id, fragment: &Arc<Document>, transform: DAffine3) -> Result<Outcome> {
        self.module(context)?;
        if !is_rigid(&transform) {
            return Err(Error::Invalid(Refusal::PlacementNotRigid));
        }
        let (mut top, renamed) = self.graft(fragment, false)?;
        let placed = match top.len() {
            0 => return Err(Error::Invalid(Refusal::EmptyModule)),
            1 => {
                let mut o = top.remove(0);
                o.transform = transform * o.transform;
                o
            }
            _ => {
                let name = fragment.component(fragment.root)?.name.clone();
                let module = self.insert_component(&name, true, ComponentKind::Module(Module::new(top)));
                Occurrence {
                    key: None,
                    id: self.fresh_id(),
                    name: String::new(),
                    component: module,
                    transform,
                    hidden: false,
                    props: Props::default(),
                }
            }
        };
        let id = placed.id;
        self.module_mut(context)?.occurrences_mut().push(placed);
        Ok(Outcome { created: vec![id], warning: Warning::renamed(renamed), ..Outcome::default() })
    }

    /// Places the bodies of `fragment` as one new part in `context` ([`Operation::PasteAsPart`]).
    pub(super) fn paste_as_part(
        &mut self,
        context: Id,
        fragment: &Arc<BodyFragment>,
        transform: DAffine3,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        self.module(context)?;
        if !is_rigid(&transform) {
            return Err(Error::Invalid(Refusal::NotRigid));
        }
        if fragment.bodies.is_empty() {
            return Err(Error::Invalid(Refusal::NothingPasted));
        }
        let (fragment, renamed) = self.adopt_fragment_props(fragment);
        let (defs, mut bodies) = self.copies_of_bodies(&fragment.defs, &fragment.bodies, &DAffine3::IDENTITY);
        // No positive among them (machinings, intersections): all positive.
        if bodies.iter().all(|b| b.sign != Sign::Positive) {
            bodies.iter_mut().for_each(|b| b.sign = Sign::Positive);
        }
        // A single body named: the new part takes its name (docs/model/bodies.md#body-names).
        let base = match &bodies[..] {
            [b] => defs.iter().find(|d| d.id == b.def).filter(|d| d.named).map(|d| d.name.clone()),
            _ => None,
        };
        let base = base.unwrap_or_else(|| t!("default_name.part"));
        // Its own name, the occurrence's now.
        let occurrence_name = match &mut bodies[..] {
            [b] => std::mem::take(&mut b.name),
            _ => String::new(),
        };
        let part = Part {
            defs,
            bodies,
            shape: None,
            failed: Default::default(),
            face_names: Vec::new(),
            face_names_of: 0,
            material: None,
            finish: None,
            coverings: Default::default(),
            faces: Default::default(),
        };
        let part = self.insert_component(&base, false, ComponentKind::Part(part));
        self.component_mut(part)?.guides = fragment.guides.iter().map(|g| Guide { id: self.fresh_id(), ..g.clone() }).collect();
        self.recompute(part, None, solver)?;
        let id = self.fresh_id();
        self.module_mut(context)?.occurrences_mut().push(Occurrence {
            key: None,
            id,
            name: occurrence_name,
            component: part,
            transform: transform * fragment.world,
            hidden: false,
            props: Props::default(),
        });
        Ok(Outcome { created: vec![id], warning: Warning::renamed(renamed), ..Outcome::default() })
    }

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

    /// Copies of `bodies` moved by `t`, and of the definitions `defs` they use through compositions,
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
            if let Some(g) = &mut copy.composition {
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
