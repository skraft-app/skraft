//! Copy and paste (docs/tools/copy-paste.md): what a selection copies, as a fragment
//! that [`Operation::Paste`](crate::Operation::Paste) or
//! [`Operation::PasteBodies`](crate::Operation::PasteBodies) places again.
//!
//! A fragment shares the source's solids (`Arc`): copying costs nearly nothing, whatever the
//! model's size.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use glam::DAffine3;
use serde::{Deserialize, Serialize};

use crate::document::{
    Body, BodyOccurrence, Component, ComponentKind, Document, EntityPath, Guide, GuidePath, Id, Module, Sign, identity, is_identity,
    used_bodies,
};
use crate::props::{EntityKind, PropDef, Props};
use crate::{Error, Result};

/// Bodies and guides copied from an open part, in the part's axes, with the definitions of
/// the bodies (pasted into the same part, its bodies are copies of them).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BodyFragment {
    #[serde(rename = "defs")]
    pub bodies: Vec<Body>,
    #[serde(rename = "bodies")]
    pub children: Vec<BodyOccurrence>,
    /// Their ids those of the guides copied (fresh ones drawn when pasted).
    pub guides: Vec<Guide>,
    /// The world transformation of the part copied from: pasted out of a part, the new part
    /// takes its axes (docs/tools/copy-paste.md, across the part's boundary).
    #[serde(default = "identity", skip_serializing_if = "is_identity")]
    pub world: DAffine3,
    /// The definitions of the properties of the document copied from (docs/model/properties.md).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub prop_defs: BTreeMap<String, PropDef>,
}

impl Default for BodyFragment {
    fn default() -> Self {
        BodyFragment { bodies: Vec::new(), children: Vec::new(), guides: Vec::new(), world: DAffine3::IDENTITY, prop_defs: BTreeMap::new() }
    }
}

impl BodyFragment {
    pub fn is_empty(&self) -> bool {
        self.children.is_empty() && self.guides.is_empty()
    }

    /// Every properties it holds, with the kind of their entity.
    pub(crate) fn each_props(&self) -> impl Iterator<Item = (EntityKind, &Props)> {
        let defs = self.bodies.iter().map(|d| (EntityKind::Body, &d.props));
        let children = self.bodies.iter().flat_map(|d| d.children()).chain(&self.children).map(|b| (EntityKind::BodyOccurrence, &b.props));
        defs.chain(children).chain(self.guides.iter().map(|g| (EntityKind::Guide, &g.props)))
    }

    /// The same, the keys of `renamed` (old → new) renamed.
    pub(crate) fn with_props_renamed(&self, renamed: &BTreeMap<String, String>) -> BodyFragment {
        let mut out = self.clone();
        for d in &mut out.bodies {
            d.props = d.props.renamed(renamed);
            if let Some(g) = &mut d.composition {
                g.children.iter_mut().for_each(|b| b.props = b.props.renamed(renamed));
            }
        }
        out.children.iter_mut().for_each(|b| b.props = b.props.renamed(renamed));
        out.guides.iter_mut().for_each(|g| g.props = g.props.renamed(renamed));
        out.prop_defs = self.prop_defs.iter().map(|(k, d)| (renamed.get(k).unwrap_or(k).clone(), d.clone())).collect();
        out
    }
}

impl Document {
    /// What copying `ids` — occurrences and guides of the module `from` leads into —
    /// copies: a document whose root holds those occurrences and guides, in **world** axes,
    /// with the components they use and the materials they are painted with, under their ids
    /// here (pasting into this document again uses them, docs/tools/copy-paste.md).
    pub fn entities_fragment(&self, from: &[Id], ids: &[Id]) -> Result<Document> {
        let context = self.context_of(from)?;
        let world = self.transform_of(from)?;
        let (guides, entities) = self.split_guides(context, ids)?;
        let occurrences = self.occurrences_of(context, &entities)?;
        let occurrences = occurrences.into_iter().map(|o| crate::Occurrence { transform: world * o.transform, ..o }).collect();
        let shown = self.component(context)?;
        let guides = shown.guides.iter().filter(|g| guides.contains(&g.id)).map(|g| g.moved(g.id, &world)).collect();
        self.fragment(occurrences, guides, self.next_id)
    }

    /// What copying the occurrences `paths` names and the guides `guides` names — at any depth
    /// (« Parts », docs/tools/selection.md) — copies, as [`Document::entities_fragment`]: each
    /// in world axes, side by side in the fragment's root; an id met twice (copies of one
    /// module keep their occurrences' ids) drawn afresh.
    pub fn paths_fragment(&self, paths: &[EntityPath], guides: &[GuidePath]) -> Result<Document> {
        let mut next = self.next_id;
        let mut seen = BTreeSet::new();
        let mut fresh = |id: Id| {
            if seen.insert(id) {
                return id;
            }
            next += 1;
            Id(next - 1)
        };
        let mut occurrences = Vec::new();
        for p in paths {
            let world = self.transform_of(&p.occurrences)?;
            let mut o = self.resolve(p)?.clone();
            o.transform = world * o.transform;
            o.id = fresh(o.id);
            occurrences.push(o);
        }
        let mut shapes = Vec::new();
        for g in guides {
            let (_, world) = self.component_at(&g.occurrences)?;
            let guide = self.resolve_guide(g)?;
            shapes.push(Guide { id: fresh(g.guide), shape: guide.shape.transformed(&world), props: guide.props.clone() });
        }
        self.fragment(occurrences, shapes, next)
    }

    /// A fragment whose root holds `occurrences` and `guides` (in world axes), with the
    /// components they use at any depth and the materials they are painted with; ids counted
    /// from `next_id`.
    fn fragment(&self, occurrences: Vec<crate::Occurrence>, guides: Vec<Guide>, next_id: u64) -> Result<Document> {
        // The components the occurrences use, at any depth, and their materials.
        let mut components = BTreeSet::new();
        let mut materials: BTreeSet<Id> = BTreeSet::new();
        let mut stack: Vec<Id> = occurrences.iter().map(|o| o.component).collect();
        while let Some(id) = stack.pop() {
            if !components.insert(id) {
                continue;
            }
            match &self.component(id)?.kind {
                ComponentKind::Module(a) => stack.extend(a.occurrences().iter().map(|o| o.component)),
                ComponentKind::Part(p) => materials.extend(p.materials_held()),
            }
        }
        // The sequences' coats come along.
        let coats: Vec<Id> = materials.iter().filter_map(|id| self.materials.get(id)).flat_map(|m| m.coats().iter().copied()).collect();
        materials.extend(coats);

        let root = self.component(self.root)?;
        let top = Component {
            id: self.root,
            name: root.name.clone(),
            named: true,
            kind: ComponentKind::Module(Module::new(occurrences)),
            guides,
            behavior: Default::default(),
            props: Default::default(),
            source: Default::default(),
            description: String::new(),
            url: String::new(),
            symmetric: false,
        };
        let mut all: BTreeMap<Id, Arc<Component>> = components.iter().map(|id| (*id, self.components[id].clone())).collect();
        all.insert(self.root, Arc::new(top));
        Ok(Document {
            components: all,
            root: self.root,
            next_id,
            settings: self.settings.clone(),
            materials: materials.iter().filter_map(|id| self.materials.get(id).map(|m| (*id, m.clone()))).collect(),
            // All of them, few: the properties of what was copied keep their definitions.
            prop_defs: self.prop_defs.clone(),
            // A fragment's groups are the target's: no cutting settings.
            cutting: Vec::new(),
            assets: self.assets.clone(),
            drawing: Arc::default(),
            // The parts made pasted keep their shape, not their generator.
            generators: Vec::new(),
            deferred: None,
            standing: Vec::new(),
            saved: Default::default(),
        }
        .with_assets_pruned())
    }

    /// What copying `ids` — bodies and guides of the part `target` places — copies, in the
    /// part's axes.
    pub fn bodies_fragment(&self, target: &EntityPath, ids: &[Id]) -> Result<BodyFragment> {
        // In an open composition, its bodies (docs/model/bodies.md#compositions), in its axes.
        let (part, p, world) = self.resolve_container(target)?;
        let (guides, bodies) = self.split_guides(part, ids)?;
        let bodies: Vec<BodyOccurrence> =
            bodies.iter().map(|id| p.child(*id).cloned().ok_or(Error::NotFound(*id))).collect::<Result<_>>()?;
        let used = used_bodies(&p.bodies, &bodies);
        let defs = p.bodies.iter().filter(|d| used.contains(&d.id)).cloned().collect();
        // The part's guides, in the axes of what is open (a composition's, docs/model/bodies.md#compositions).
        let into = self.resolve_part(target)?.2.inverse() * world;
        let into = into.inverse();
        let guides = self.component(part)?.guides.iter().filter(|g| guides.contains(&g.id)).map(|g| g.moved(g.id, &into)).collect();
        Ok(BodyFragment { bodies: defs, children: bodies, guides, world, prop_defs: self.prop_defs.clone() })
    }

    /// This document — an entities' fragment ([`Document::entities_fragment`]) — as the bodies
    /// it pastes into an open part, in world axes: one positive body per part placed, at any
    /// depth (hidden occurrences left out). A part that is its single positive body gives it
    /// whole, its profile with it; any other comes as a composition of its bodies (docs/model/bodies.md#compositions), its shape the composition's, under the part's id: copies of a part share it.
    pub fn parts_as_bodies(&self) -> Result<BodyFragment> {
        let mut out = BodyFragment { prop_defs: self.prop_defs.clone(), ..BodyFragment::default() };
        let root = self.component(self.root)?;
        out.guides = root.guides.clone();
        // A part's occurrence's name: the body's own (docs/model/bodies.md#body-names).
        let mut stack: Vec<(Id, DAffine3, &str)> = vec![(self.root, DAffine3::IDENTITY, "")];
        while let Some((id, t, occurrence)) = stack.pop() {
            let c = self.component(id)?;
            // A part the user named names the body it becomes, unless that one has a name
            // (docs/model/bodies.md#body-names).
            let named = c.named.then(|| c.name.clone());
            match &c.kind {
                ComponentKind::Module(a) => {
                    // Reversed: popped in the module's order.
                    for o in a.occurrences().iter().rev().filter(|o| !o.hidden) {
                        stack.push((o.component, t * o.transform, &o.name));
                    }
                }
                ComponentKind::Part(p) => {
                    let used = used_bodies(&p.bodies, &p.children);
                    for d in p.bodies.iter().filter(|d| used.contains(&d.id)) {
                        if !out.bodies.iter().any(|o| o.id == d.id) {
                            out.bodies.push(d.clone());
                        }
                    }
                    let (def, placement) = match p.is_one_body() {
                        true => (p.children[0].body, t * p.children[0].placement),
                        false => {
                            if !out.bodies.iter().any(|d| d.id == id) {
                                let mut g = Body::composition(id, p.shape().clone(), p.children.clone(), p.failed.clone());
                                g.composition = g.composition.take().map(|x| x.with_faces(p.shape(), p.face_names()));
                                out.bodies.push(g);
                            }
                            (id, t)
                        }
                    };
                    if let Some(d) = out.bodies.iter_mut().find(|d| d.id == def)
                        && !d.named
                        && named.is_some()
                    {
                        d.set_name(named);
                    }
                    let mut body = BodyOccurrence::new(Id(out.children.len() as u64), def, Sign::Positive, placement);
                    body.name = match (occurrence, p.is_one_body()) {
                        ("", true) => p.children[0].name.clone(),
                        (name, _) => name.to_owned(),
                    };
                    out.children.push(body);
                }
            }
        }
        Ok(out)
    }
}
