//! A part: its bodies and their occurrences, its shape, what paints it (docs/model/bodies.md).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use glam::DAffine3;
use serde::{Deserialize, Serialize};

use skraft_kernel::Solid;
use skraft_kernel::names::FaceMap;

use crate::Error;

use super::{Allowance3, Body, BodyOccurrence, Family, Id, Seen, Sign, is_identity, name_base, numbered_name};

/// A part: the union of its positive body occurrences minus the union of its negative ones, every
/// occurrence placed in the part's own axes (docs/model/data-model.md, docs/model/bodies.md). An
/// occurrence places one of the part's bodies: copies share theirs, a change to its shape shows
/// in every one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Part {
    /// Its bodies, each placed by one occurrence at least.
    pub bodies: Vec<Body>,
    /// What it holds: occurrences of its bodies, placed in its axes.
    pub children: Vec<BodyOccurrence>,
    /// The part as last computed from its bodies; absent when it is its single positive body,
    /// unplaced (no kernel). A cache saved with the file: the bodies are the source.
    #[serde(default, skip_serializing_if = "Option::is_none", with = "crate::io::file::solid_opt")]
    pub(crate) shape: Option<Arc<Solid>>,
    /// The bodies whose boolean failed when the shape was computed: skipped, the others
    /// computed (docs/model/data-model.md). Part of the same cache.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub(crate) failed: BTreeSet<Id>,
    /// The names of the shape's faces when it is computed from its bodies (each face's tags,
    /// under its bodies' ids), as the kernel gave them with it: a dimension follows a corner by
    /// them (docs/ui/drawing.md#dimensions). Held only for the shape whose fingerprint is
    /// `face_names_of` ([`Part::face_names`]); part of the same cache.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) face_names: FaceMap,
    #[serde(default, skip_serializing_if = "super::body::is_zero_u64")]
    pub(crate) face_names_of: u64,
    /// What the part is made of, a material of a part's type (docs/render/look.md): counted,
    /// and seen under its finish.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<Id>,
    /// What the part looks like, a finish, over its material.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finish: Option<Id>,
    /// What is added to it to cut it, on top of its material's allowances: only where its
    /// material takes one ([`MaterialSpec::takes_allowance`](super::MaterialSpec::takes_allowance),
    /// docs/ui/parts-list.md#allowances).
    #[serde(default, skip_serializing_if = "Allowance3::is_zero")]
    pub allowances: Allowance3,
    /// How many layers it is glued up from, over one another in its thickness: only where its
    /// material takes them ([`MaterialSpec::takes_layers`](super::MaterialSpec::takes_layers),
    /// docs/ui/parts-list.md#layers).
    #[serde(default = "one_layer", skip_serializing_if = "is_one_layer")]
    pub layers: u32,
    /// Its axes are as the user wants them, its thickness past its width or not: the parts list
    /// does not ask to check them (docs/ui/parts-list.md#orientation). Turned, they are to be
    /// judged again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub axes_kept: bool,
    /// The veneers and edges of single faces of the shape, by their index in its record. A
    /// boolean renumbers faces: an index may then name another face, or none (ignored).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub coverings: BTreeMap<u32, Id>,
    /// The finishes of single faces, by their index as [`Part::coverings`]: over the face's
    /// covering, else over the part.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub faces: BTreeMap<u32, Id>,
}

/// The most layers a part is glued up from.
pub const MAX_LAYERS: u32 = 100;

fn one_layer() -> u32 {
    1
}

fn is_one_layer(layers: &u32) -> bool {
    *layers == 1
}

/// What a part is besides its shape: what a part made from it keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Making {
    material: Option<Id>,
    finish: Option<Id>,
    allowances: Allowance3,
    layers: u32,
    axes_kept: bool,
}

impl Default for Making {
    fn default() -> Self {
        Making { material: None, finish: None, allowances: Allowance3::default(), layers: 1, axes_kept: false }
    }
}

impl Part {
    pub(crate) fn making(&self) -> Making {
        Making { material: self.material, finish: self.finish, allowances: self.allowances, layers: self.layers, axes_kept: self.axes_kept }
    }

    pub(crate) fn made(self, Making { material, finish, allowances, layers, axes_kept }: Making) -> Part {
        Part { material, finish, allowances, layers, axes_kept, ..self }
    }

    /// A part of the single positive body `solid`, unplaced: its body `body`, the occurrence
    /// `id`.
    pub fn new(body: Id, id: Id, solid: Arc<Solid>) -> Self {
        Part::of_body(Body::new(body, solid), BodyOccurrence::new(id, body, Sign::Positive, DAffine3::IDENTITY))
    }

    /// A part of the single positive occurrence `occurrence` of `body`; computed when it is placed.
    pub(crate) fn of_body(body: Body, occurrence: BodyOccurrence) -> Self {
        Part {
            bodies: vec![body],
            children: vec![occurrence],
            shape: None,
            failed: BTreeSet::new(),
            face_names: Vec::new(),
            face_names_of: 0,
            material: None,
            finish: None,
            allowances: Allowance3::default(),
            layers: 1,
            axes_kept: false,
            coverings: BTreeMap::new(),
            faces: BTreeMap::new(),
        }
    }

    /// Settles the automatic names of its bodies (docs/model/bodies.md#body-names): each its
    /// nature's, numbered from #1, unique in the part — one of another nature (an extrusion
    /// stretched askew is a free solid now), or taken by an earlier body (a copy made
    /// unique), or none yet, numbered anew. A generated body is left to its generator
    /// ([`Document::settle_names`]). Whether one changed.
    pub(crate) fn settle_names(&mut self) -> bool {
        if self.names_settled() {
            return false;
        }
        let mut taken: crate::FastSet<String> = self.bodies.iter().filter(|d| d.named).map(|d| d.name.clone()).collect();
        let mut renamed = vec![false; self.bodies.len()];
        for (i, d) in self.bodies.iter().enumerate() {
            if !d.named
                && !d.is_generated()
                && !(name_base(&d.name) == d.nature().base() && d.name.contains('#') && taken.insert(d.name.clone()))
            {
                renamed[i] = true;
            }
        }
        for (d, renamed) in self.bodies.iter_mut().zip(renamed) {
            if renamed {
                d.name = numbered_name(&d.nature().base(), 1, |n| taken.contains(n));
                taken.insert(d.name.clone());
            }
        }
        true
    }

    /// Whether its automatic names are settled ([`Part::settle_names`]), without allocating
    /// for the usual few bodies (many: not known, settled again).
    pub(super) fn names_settled(&self) -> bool {
        self.bodies.len() <= 32
            && self.bodies.iter().enumerate().all(|(i, d)| {
                d.named
                    || d.is_generated()
                    || (d.name.contains('#')
                        && name_base(&d.name) == d.nature().base()
                        && !self.bodies[..i].iter().any(|e| e.name == d.name)
                        && !self.bodies[i + 1..].iter().any(|e| e.named && e.name == d.name))
            })
    }

    /// The part as it is drawn and used: its bodies combined.
    pub fn shape(&self) -> &Arc<Solid> {
        match &self.shape {
            Some(s) => s,
            // The single positive body is the shape (`is_plain`).
            None => self.solid_of(&self.children[0]),
        }
    }

    pub fn body(&self, id: Id) -> Option<&Body> {
        self.bodies.iter().find(|d| d.id == id)
    }

    /// The body of `b`, an occurrence in this part (a part read or changed keeps every occurrence's).
    pub fn body_of(&self, b: &BodyOccurrence) -> &Body {
        self.body(b.body).expect("a body's definition is in its part")
    }

    /// The solid of `b`, in its own axes.
    pub fn solid_of(&self, b: &BodyOccurrence) -> &Arc<Solid> {
        &self.body_of(b).solid
    }

    /// The profile `b`'s solid is built from, if any.
    pub fn profile_of(&self, b: &BodyOccurrence) -> Option<&crate::BodyProfile> {
        self.body_of(b).profile.as_ref()
    }

    /// How many occurrences the body `body` has, those in compositions included (a composition's
    /// children counted once, however many copies of the composition there are).
    pub fn copies_of(&self, body: Id) -> usize {
        self.descendants().filter(|b| b.body == body).count()
    }

    /// Every body occurrence of the part: its own, then those of the compositions they lead to, at
    /// any depth (each composition's once, however many copies of it there are).
    pub fn descendants(&self) -> impl Iterator<Item = &BodyOccurrence> {
        let used = used_bodies(&self.bodies, &self.children);
        self.children.iter().chain(self.bodies.iter().filter(move |d| used.contains(&d.id)).flat_map(|d| d.children()))
    }

    /// Is the body of `b` generated, or one under it (a node over a panel)?
    pub(crate) fn holds_generated(&self, b: &BodyOccurrence) -> bool {
        self.body_of(b).is_generated() || self.children_of(b.body).iter().any(|c| self.holds_generated(c))
    }

    /// Its generated bodies `made` does not keep made bodies of its own: what they are, frozen.
    pub(crate) fn freeze_generated(&mut self, made: impl Fn(Id) -> bool) {
        for d in self.bodies.iter_mut().filter(|d| d.is_generated() && !made(d.id)) {
            d.source = super::BodySource::Local;
        }
    }

    /// The children of the composition `body` (none for a leaf or an unknown body).
    pub fn children_of(&self, body: Id) -> &[BodyOccurrence] {
        self.body(body).map_or(&[], |d| d.children())
    }

    /// The composition bodies the occurrences `group` lead through (the part's own body first, each
    /// a composition's, the next one among its children), and the last one's placement in the part's
    /// axes.
    pub fn composition_chain(&self, composition: &[Id]) -> crate::Result<(Vec<Id>, DAffine3)> {
        let mut chain = Vec::with_capacity(composition.len());
        let mut placed = DAffine3::IDENTITY;
        let mut bodies: &[BodyOccurrence] = &self.children;
        for id in composition {
            let b = bodies.iter().find(|b| b.id == *id).ok_or(Error::NotFound(*id))?;
            let d = self.body(b.body).filter(|d| d.is_composition()).ok_or(Error::NotFound(*id))?;
            placed *= b.placement;
            chain.push(d.id);
            bodies = d.children();
        }
        Ok((chain, placed))
    }

    /// The composition `composition` (not empty) leads to, and its placement in the part's
    /// axes: the last of [`Part::composition_chain`].
    pub fn composition_at(&self, composition: &[Id]) -> crate::Result<(Id, DAffine3)> {
        let (chain, placed) = self.composition_chain(composition)?;
        Ok((*chain.last().expect("a composition path is not empty"), placed))
    }

    /// The composition `body` (one of this part's) seen as a part: its children as the part's,
    /// its result as the shape, every body of the part.
    pub(crate) fn composition_as_part(&self, body: &Body) -> Part {
        let g = body.composition.clone().unwrap_or_default();
        let mut p = Part {
            bodies: self.bodies.clone(),
            children: g.children,
            shape: None,
            failed: g.failed,
            face_names: g.faces.clone(),
            face_names_of: g.faces_of,
            material: self.material,
            finish: self.finish,
            allowances: self.allowances,
            layers: self.layers,
            axes_kept: self.axes_kept,
            coverings: BTreeMap::new(),
            faces: BTreeMap::new(),
        };
        // Only a plain part reads its shape from its body: an emptied composition has none to read.
        if !p.is_plain() {
            p.shape = Some(body.solid.clone());
        }
        p
    }

    /// The names of its shape's faces by record index (each face's tags, relative to the part),
    /// when it has them: a single positive body's — its recipe's, or its composition's or node's map —
    /// under the body's id; a shape computed from its bodies, the map the kernel gave with it,
    /// while it is that shape's.
    pub fn face_names(&self) -> Option<FaceMap> {
        match self.is_one_body() {
            true => self.body_names(&self.children[0]),
            false => self.computed_names(),
        }
    }

    /// The names of the faces of `b`, one of its bodies, seen from the part: under its id.
    pub(crate) fn body_names(&self, b: &BodyOccurrence) -> Option<FaceMap> {
        let def = self.body_of(b);
        match (def.face_map(), &def.composition) {
            (Some(m), _) => Some(m.iter().map(|tags| tags.iter().map(|t| skraft_kernel::names::under(&[b.id.0], t)).collect()).collect()),
            (None, None) => {
                Some(skraft_kernel::names::leaf_map(def.solid.record(), def.profile.as_ref().map(|p| p.primitive()).as_ref(), b.id.0))
            }
            (None, Some(_)) => None,
        }
    }

    /// The names the kernel gave with its shape, while it is that shape.
    pub(crate) fn computed_names(&self) -> Option<FaceMap> {
        let shape = self.shape.as_ref()?;
        (!self.face_names.is_empty() && self.face_names_of == skraft_kernel::names::fingerprint(shape.record()))
            .then(|| self.face_names.clone())
    }

    /// Takes `faces` as the names of its shape as it is now (none, or not that shape's:
    /// forgotten).
    pub(crate) fn set_face_names(&mut self, faces: Option<FaceMap>) {
        match (faces, &self.shape) {
            (Some(faces), Some(shape)) if !faces.is_empty() && faces.len() == shape.record().faces.len() => {
                self.face_names_of = skraft_kernel::names::fingerprint(shape.record());
                self.face_names = faces;
            }
            _ => {
                self.face_names = Vec::new();
                self.face_names_of = 0;
            }
        }
    }

    /// Drops the bodies no occurrence uses, through compositions.
    pub(crate) fn drop_unused_bodies(&mut self) {
        let used = used_bodies(&self.bodies, &self.children);
        self.bodies.retain(|d| used.contains(&d.id));
    }

    /// Is the part its single positive body, unplaced: its own shape, with no kernel?
    pub fn is_plain(&self) -> bool {
        matches!(&self.children[..], [b] if b.sign == Sign::Positive && is_identity(&b.placement))
    }

    /// Is the part its single positive body, placed or not: its shape that body's, its faces
    /// in the same order (docs/decisions/0054-changing-a-components-axes.md)?
    /// What the part shows where its faces have nothing of their own: its finish over its
    /// material (docs/render/look.md#palette-and-materials).
    pub fn shown(&self) -> Seen {
        Seen { under: self.material, over: self.finish }
    }

    /// What each face with something of its own (a covering, a finish) shows: its
    /// finish, else the part's, over its covering, else the part's material.
    pub fn faces_shown(&self) -> BTreeMap<u32, Seen> {
        let faces = self.coverings.keys().chain(self.faces.keys());
        faces
            .map(|f| {
                let under = self.coverings.get(f).copied().or(self.material);
                (*f, Seen { under, over: self.faces.get(f).copied().or(self.finish) })
            })
            .collect()
    }

    /// Every material and finish it holds, each slot's (a material may come twice).
    pub fn materials_held(&self) -> impl Iterator<Item = Id> + '_ {
        self.material.into_iter().chain(self.finish).chain(self.coverings.values().copied()).chain(self.faces.values().copied())
    }

    /// The slot of `layer`, on the part.
    pub(crate) fn slot_mut(&mut self, layer: Family) -> Option<&mut Option<Id>> {
        match layer {
            Family::Material => Some(&mut self.material),
            Family::Finish => Some(&mut self.finish),
            Family::Covering => None,
        }
    }

    /// The faces' slots of `layer`.
    pub(crate) fn faces_mut(&mut self, layer: Family) -> Option<&mut BTreeMap<u32, Id>> {
        match layer {
            Family::Covering => Some(&mut self.coverings),
            Family::Finish => Some(&mut self.faces),
            Family::Material => None,
        }
    }

    pub fn is_one_body(&self) -> bool {
        matches!(&self.children[..], [b] if b.sign == Sign::Positive)
    }

    pub fn child(&self, id: Id) -> Option<&BodyOccurrence> {
        self.children.iter().find(|b| b.id == id)
    }

    /// The body `id`, the part's own or a composition's (ids are unique in the whole part).
    pub fn descendant(&self, id: Id) -> Option<&BodyOccurrence> {
        let compositions = self.bodies.iter().filter_map(|d| d.composition.as_ref()).flat_map(|g| g.children.iter());
        self.children.iter().chain(compositions).find(|b| b.id == id)
    }

    /// The body `id`, the part's own or a composition's, to change.
    pub(crate) fn descendant_mut(&mut self, id: Id) -> Option<&mut BodyOccurrence> {
        let compositions = self.bodies.iter_mut().filter_map(|d| d.composition.as_mut()).flat_map(|g| g.children.iter_mut());
        self.children.iter_mut().chain(compositions).find(|b| b.id == id)
    }

    pub fn positives(&self) -> impl Iterator<Item = &BodyOccurrence> {
        self.children.iter().filter(|b| b.sign == Sign::Positive)
    }

    pub fn negatives(&self) -> impl Iterator<Item = &BodyOccurrence> {
        self.children.iter().filter(|b| b.sign == Sign::Negative)
    }

    /// Its intersections (∩ bodies), each limiting it (docs/decisions/0045-intersection-a-third-sign.md).
    pub fn intersects(&self) -> impl Iterator<Item = &BodyOccurrence> {
        self.children.iter().filter(|b| b.sign == Sign::Intersect)
    }

    /// The first positive body with a profile: the one the Profile tool edits for now.
    pub fn profiled(&self) -> Option<&BodyOccurrence> {
        self.positives().find(|b| self.profile_of(b).is_some())
    }

    /// Did the body `id` fail, the last time the shape (or its composition) was computed?
    pub fn is_failed(&self, id: Id) -> bool {
        self.failed.contains(&id)
            || self.bodies.iter().any(|d| d.composition.as_ref().is_some_and(|g| g.failed.contains(&id)))
            || self.refusal_of(id).is_some()
    }

    /// Why the body node `id` (at any depth) left its children's result as it was, when it did
    /// (docs/decisions/0042-body-nodes-operators.md).
    pub fn refusal_of(&self, id: Id) -> Option<&skraft_kernel::names::NodeRefusal> {
        let body = self.children.iter().chain(self.bodies.iter().flat_map(|d| d.children())).find(|b| b.id == id)?;
        self.body(body.body)?.composition.as_ref()?.refused.as_ref()
    }

    /// Is the body `b` computed as it should be, all it holds too (nothing failed, no node
    /// refused)?
    pub(crate) fn is_sound(&self, b: &BodyOccurrence) -> bool {
        fn sound(p: &Part, b: &BodyOccurrence, depth: usize) -> bool {
            !p.is_failed(b.id) && depth <= crate::MAX_DEPTH && p.body_of(b).children().iter().all(|c| sound(p, c, depth + 1))
        }
        sound(self, b, 0)
    }

    /// Does it hold more than one plain body: several, or a composition or node?
    pub fn has_tree(&self) -> bool {
        self.children.len() > 1 || self.children.iter().any(|b| self.body_of(b).is_composition())
    }

    /// How many separate lumps of material the shape holds: a part is one piece, more
    /// is an error the user has to correct (docs/model/bodies.md).
    pub fn pieces(&self) -> usize {
        self.shape().pieces()
    }
}

/// The bodies `children` are occurrences of, through compositions (`bodies` the part's).
pub(crate) fn used_bodies(bodies: &[Body], children: &[BodyOccurrence]) -> BTreeSet<Id> {
    let mut used = BTreeSet::new();
    let mut stack: Vec<Id> = children.iter().map(|b| b.body).collect();
    while let Some(id) = stack.pop() {
        if used.insert(id)
            && let Some(d) = bodies.iter().find(|d| d.id == id)
        {
            stack.extend(d.children().iter().map(|b| b.body));
        }
    }
    used
}
