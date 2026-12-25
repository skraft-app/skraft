//! Generators (docs/decisions/0078-generators-parts-made-from-a-source.md): parts made from a
//! source, kept with their parameters. A generator owns its source — the content of the part it
//! consumed — and lies in the document, carried by the parts it made together; it names them,
//! not their occurrences, so a part moved, grouped or ungrouped anywhere keeps its shape's link.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use glam::{DAffine3, DVec3};
use serde::{Deserialize, Serialize};
use skraft_i18n::t;
use skraft_kernel::names::{EdgeName, FaceMap, FaceTag, InputNames};
use skraft_kernel::paneling::{Joint, PanelTask};
use skraft_kernel::{Bound, SlabNames, Solid, Stretch};

use crate::document::{
    Body, BodyOccurrence, BodySource, Component, ComponentKind, ComponentOccurrence, Document, EntityPath, Id, Module, Part, Sign,
    identity, numbered_name,
};
use crate::ops::{Outcome, Scope, Solver, is_rigid};
use crate::twins::Twins;
use crate::{Error, FastMap, Refusal, Result};

mod names;
mod operations;
mod places;
mod remove;
mod sources;
mod stretch;
mod update;

pub use stretch::SourceStretched;
pub(crate) use stretch::{ImageAt, MadeImage};

/// Parts made from a source, by `kind`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Generator {
    pub id: Id,
    /// The name of the part it consumed, its source's: the parts it makes are numbered after it.
    pub name: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub named: bool,
    /// What it makes its parts from: the content of the part it consumed — its bodies, their
    /// occurrences, its shape — in that part's axes; no part of the model.
    pub source: Arc<Part>,
    pub kind: GeneratorKind,
    /// The parts made, each by its key.
    pub outputs: Vec<GeneratorOutput>,
    /// Made in the part it consumed (one part made, no module: `generate_in_place`): its parts
    /// lie where that part was, in their own axes — no module stands for it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_place: bool,
    /// The keys of its kind whose parts were detached (« Détacher », a stretch of one alone):
    /// still in its kind — a detached panel's face shapes the others' joints, a slab's planes
    /// the others —, but made no more, even when it is changed; a key taken out of its kind
    /// leaves the list, and is made again when put back (docs/model/generators.md).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub detached: Vec<OutputKey>,
}

/// Its source the same one, or equal (read back from a file): a source is compared by address
/// first, its records only when they differ.
impl PartialEq for Generator {
    fn eq(&self, o: &Self) -> bool {
        self.id == o.id
            && self.name == o.name
            && self.named == o.named
            && self.kind == o.kind
            && self.outputs == o.outputs
            && self.in_place == o.in_place
            && self.detached == o.detached
            && (Arc::ptr_eq(&self.source, &o.source) || self.source == o.source)
    }
}

/// A part made whose axes turned in its panel's plane with its key's frame
/// (docs/model/generators.md#recomputing): what it holds besides its generated body, turned by
/// `turn` into its new axes, keeps its orientation on the panel. Left by the operation that turned
/// them to the one following it, in the same undo step ([`crate::Operation::FollowMade`]): the turn
/// known only once the kernel gave the panel, both passes of the first make the same calls.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MadeTurn {
    /// The part made.
    pub part: Id,
    /// Its generated body, held where it is.
    pub body: Id,
    /// The turn, in the part's axes, about its origin.
    pub turn: glam::DMat3,
}

/// One part a generator made: what of the source it is (`key`), and its generated
/// body, whose solid is that part of the source as last computed. `part` names the part
/// made — or, a part made consumed by another generator (generators chained), that generator,
/// whose source holds the body now. Several keys may share one part (equal panels): each
/// its own `frame`.
///
/// It keeps only what its generator computes, the frame; where the part's axes lie for its key
/// is read from the part, by where it holds its generated body ([`Document::placement_of`]): what
/// changes those axes (« Réorienter ») needs to know nothing of generators
/// (docs/decisions/0085-generators-keep-their-frames.md).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GeneratorOutput {
    pub key: OutputKey,
    pub part: Id,
    pub body: Id,
    /// Where its generated body's own axes lie in the source's, as last computed: those the
    /// generator built its solid in (a panel's, OpenCutList's; a slab's, the source's, or those
    /// of the part whose place it took).
    #[serde(default = "identity", skip_serializing_if = "is_exactly_identity")]
    pub frame: DAffine3,
}

/// Is `t` the identity bit for bit: a frame a hair off it (the kernel's axes for a panel)
/// is written as it is, not dropped as [`crate::document::is_identity`] would — read back as
/// the identity, the parts it places would move by that hair.
fn is_exactly_identity(t: &DAffine3) -> bool {
    *t == DAffine3::IDENTITY
}

/// What of the source a part made is, the kind's own: Slice's the rank of its slab in its cuts,
/// Paneling's the name of the face it lines — never a position.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OutputKey {
    Rank(u32),
    Face(FaceTag),
}

/// What a generator makes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GeneratorKind {
    /// « Trancher »: the slabs between planes across the source.
    Slice(Slice),
    /// « Panneauter »: panels lining faces of the source.
    Paneling(Paneling),
}

/// Panels lining faces of a part (« Panneauter », docs/tools/paneling.md): OpenCutList's
/// paneling, its panels computed by the kernel ([`skraft_kernel::paneling`]), one part per face —
/// equal panels sharing one, each placed by its key (docs/decisions/0078-generators-parts-made-from-a-source.md).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Paneling {
    /// The faces lined, by their names in the source, in the order of the panels: with a flat
    /// joint, the earlier runs through, the later butts against it.
    pub faces: Vec<FaceTag>,
    /// The panels' thickness (mm).
    pub thickness: f64,
    /// Outside the source (« Extérieure »); else inside it, its outside kept.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub outward: bool,
    /// Every edge's joint but those in `joints`.
    pub joint: Joint,
    /// The edges whose joint is not `joint`, by name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub joints: Vec<(EdgeName, Joint)>,
    /// Equal panels share a part (« Réutiliser les pièces »), mirrored ones too when `mirrored`
    /// (« Pose en miroir »).
    pub reuse: bool,
    pub mirrored: bool,
}

impl Paneling {
    pub(crate) fn check(&self) -> Result<()> {
        let unique = self.faces.iter().enumerate().all(|(i, f)| !self.faces[..i].contains(f));
        if self.faces.is_empty() || !unique || !(self.thickness.is_finite() && self.thickness > 0.0) {
            return Err(Error::Invalid(Refusal::BadGenerator));
        }
        Ok(())
    }

    /// Each face it names leads to one face of `source` alone: refused when a name is carried
    /// by several, which a paneling would take for the first only (the tool offers a face by a
    /// name of its own, [`own_names`]).
    pub(crate) fn check_faces(&self, source: &Part) -> Result<()> {
        let tags = source_face_tags(source);
        let faces = faces_by_name(&tags);
        if self.faces.iter().any(|f| faces.get(f).is_some_and(|&n| n > 1)) {
            return Err(Error::Invalid(Refusal::SharedFaceName));
        }
        Ok(())
    }

    /// What two panelings of one part must share to be twins (docs/model/twins.md): all of it,
    /// in the part's names, its thickness to a millionth of a millimetre.
    fn twin_key(&self) -> Vec<i64> {
        let rest = Paneling { thickness: 0.0, ..self.clone() };
        let text = serde_json::to_string(&rest).unwrap_or_default();
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in text.bytes() {
            h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
        vec![crate::twins::micro(self.thickness), h as i64]
    }

    /// The kernel's task for the panel of `key`, equal maybe to one of `candidates`.
    pub fn task(&self, key: FaceTag, candidates: Vec<FaceTag>) -> PanelTask {
        PanelTask {
            faces: self.faces.clone(),
            thickness: if self.outward { self.thickness } else { -self.thickness },
            joint: self.joint,
            joints: self.joints.clone(),
            key,
            candidates,
            mirrored: self.mirrored,
        }
    }
}

/// The slabs of a part between parallel planes (« Trancher »): the planes across the Z of
/// `frame` (its axes in the source's), lowest first, each fixed or a share of the source's
/// extent along it; slab `k` lies between cuts `k - 1` and `k`, the first and the last open.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slice {
    pub frame: DAffine3,
    pub cuts: Vec<Bound>,
    /// The slabs left out (« couper »: one side kept).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dropped: Vec<u32>,
    /// Equal slabs share a part (« Réutiliser les pièces », OpenCutList's « réutiliser la
    /// définition »): moved onto one another, never mirrored.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reuse: bool,
}

impl Slice {
    /// How many slabs its cuts make.
    pub fn slabs(&self) -> u32 {
        self.cuts.len() as u32 + 1
    }

    /// The slabs kept, lowest first.
    pub fn kept(&self) -> impl Iterator<Item = u32> + '_ {
        (0..self.slabs()).filter(|k| !self.dropped.contains(k))
    }

    /// The bounds of slab `key`.
    pub fn bounds(&self, key: u32) -> (Bound, Bound) {
        let k = key as usize;
        let lower = if k == 0 { Bound::Open } else { self.cuts[k - 1] };
        let upper = self.cuts.get(k).copied().unwrap_or(Bound::Open);
        (lower, upper)
    }

    /// What two slices of one part must share to be twins (docs/model/twins.md): the same
    /// planes and slabs kept in the part's axes, whichever way their normal points (a copy
    /// turned half round slices alike), to a millionth of a millimetre. A spreading's shares
    /// are the part's own, wherever the frame's origin lies.
    fn twin_key(&self) -> Vec<i64> {
        let n = self.frame.matrix3.z_axis;
        let d = n.dot(self.frame.translation);
        let flip = !skraft_kernel::points_canonical(n);
        let sign = if flip { -1.0 } else { 1.0 };
        let mut cuts: Vec<[f64; 3]> = self
            .cuts
            .iter()
            .map(|b| match *b {
                Bound::At(z) => [0.0, sign * (d + z), 0.0],
                Bound::Extent { fraction, offset } if flip => [1.0, 1.0 - fraction, -offset],
                Bound::Extent { fraction, offset } => [1.0, fraction, offset],
                Bound::Open => [2.0, 0.0, 0.0],
            })
            .collect();
        let last = self.slabs() - 1;
        let mut dropped: Vec<f64> = self.dropped.iter().map(|k| f64::from(if flip { last - k } else { *k })).collect();
        if flip {
            cuts.reverse();
        }
        dropped.sort_by(f64::total_cmp);
        let normal = n * sign;
        let reuse = if self.reuse { 1.0 } else { 0.0 };
        // The cuts counted first: where the slabs dropped start.
        [normal.x, normal.y, normal.z, reuse, cuts.len() as f64]
            .into_iter()
            .chain(cuts.into_iter().flatten())
            .chain(dropped)
            .map(crate::twins::micro)
            .collect()
    }

    pub(crate) fn check(&self) -> Result<()> {
        let finite = |b: &Bound| match *b {
            Bound::Open => false,
            Bound::At(z) => z.is_finite(),
            Bound::Extent { fraction, offset } => fraction.is_finite() && offset.is_finite(),
        };
        if self.cuts.is_empty()
            || !self.cuts.iter().all(finite)
            || !is_rigid(&self.frame)
            || self.dropped.iter().any(|k| *k >= self.slabs())
            || self.kept().next().is_none()
        {
            return Err(Error::Invalid(Refusal::BadGenerator));
        }
        Ok(())
    }
}

impl GeneratorKind {
    /// The keys of the parts it makes, in order: each one a part of its own.
    pub fn keys(&self) -> Vec<OutputKey> {
        match self {
            GeneratorKind::Slice(s) => s.kept().map(OutputKey::Rank).collect(),
            GeneratorKind::Paneling(p) => p.faces.iter().cloned().map(OutputKey::Face).collect(),
        }
    }

    /// Does it fix the extent, along `axis` (in its source's axes), of the part it makes for
    /// `key` (its generated body's axes in the source, `frame`), the source stretched there
    /// changing it otherwise or not at all: a panel's thickness, along its face's normal (its
    /// blue); a slab's length, along its planes' normal, but at an end bounded by a fixed plane.
    /// A stretch of that part alone there detaches it first (docs/model/generators.md#the-parts-made).
    pub(crate) fn fixes(&self, key: &OutputKey, frame: &DAffine3, axis: DVec3) -> bool {
        const ALONG: f64 = 1e-6;
        match (self, key) {
            (GeneratorKind::Paneling(_), _) => axis.normalize().dot(frame.matrix3.z_axis.normalize()).abs() > ALONG,
            (GeneratorKind::Slice(s), OutputKey::Rank(k)) => {
                let follows =
                    matches!(s.bounds(*k), (Bound::Open, Bound::At(_)) | (Bound::At(_), Bound::Open) | (Bound::Open, Bound::Open));
                !follows && axis.normalize().dot(s.frame.matrix3.z_axis.normalize()).abs() > ALONG
            }
            _ => false,
        }
    }

    /// Refused when its parameters are not well formed.
    pub(crate) fn check(&self) -> Result<()> {
        match self {
            GeneratorKind::Slice(s) => s.check(),
            GeneratorKind::Paneling(p) => p.check(),
        }
    }

    /// What two generators of one part must share to be twins, making the same parts
    /// (docs/model/twins.md).
    fn twin_key(&self) -> Vec<i64> {
        match self {
            GeneratorKind::Slice(s) => s.twin_key(),
            GeneratorKind::Paneling(p) => p.twin_key(),
        }
    }

    /// The name of the module it makes, numbered (« Tranchage#1 »).
    fn module_name(&self) -> String {
        match self {
            GeneratorKind::Slice(_) => t!("generator.slice_name"),
            GeneratorKind::Paneling(_) => t!("generator.paneling_name"),
        }
    }

    /// The automatic name of the generated body of each part it makes (« Tranche »): what it
    /// made of its source there, one to a part, so not numbered (docs/model/generators.md); a
    /// slicing with slabs dropped is « Rogner »'s (« Fragment »).
    pub fn body_name(&self) -> String {
        match self {
            GeneratorKind::Slice(s) if !s.dropped.is_empty() => t!("generator.trim_body"),
            GeneratorKind::Slice(_) => t!("generator.slice_body"),
            GeneratorKind::Paneling(_) => t!("generator.paneling_body"),
        }
    }
}

impl Document {
    /// Every generator.
    pub fn generators(&self) -> &[Generator] {
        &self.generators
    }

    /// The generator `id`.
    pub fn generator(&self, id: Id) -> Option<&Generator> {
        self.generators.iter().find(|g| g.id == id)
    }

    fn generator_mut(&mut self, id: Id) -> Result<&mut Generator> {
        self.generators.iter_mut().find(|g| g.id == id).ok_or(Error::NotFound(id))
    }

    /// The generator that made `part`, and which of its outputs it is.
    pub fn generator_of(&self, part: Id) -> Option<(&Generator, GeneratorOutput)> {
        self.generators.iter().find_map(|g| g.outputs.iter().find(|o| o.part == part).map(|o| (g, o.clone())))
    }

    /// Where the axes of the part `o` names (the part made, or, chained, the source of the
    /// generator it names) lie in its generator's source for `o`'s key: its frame, the part's
    /// placement of its generated body undone — the frame itself until something gives the part
    /// other axes (docs/decisions/0085-generators-keep-their-frames.md).
    pub fn placement_of(&self, o: &GeneratorOutput) -> DAffine3 {
        let content = match self.part(o.part) {
            Ok(p) => Some(p),
            Err(_) => self.generator(o.part).map(|g| &*g.source),
        };
        let held = content.and_then(|p| held_at(p, &p.children, o.body, DAffine3::IDENTITY)).unwrap_or(DAffine3::IDENTITY);
        o.frame * held.inverse()
    }

    /// Where the source of the generator that made the part `occurrence` places lies in that
    /// part's axes, for the key it stands for: its placement undone ([`Document::placement_of`])
    /// (docs/decisions/0078-generators-parts-made-from-a-source.md).
    pub fn source_in_part(&self, occurrence: &ComponentOccurrence) -> DAffine3 {
        let Some((g, _)) = self.standing_for(occurrence.component) else { return DAffine3::IDENTITY };
        self.source_for(occurrence, g.id).unwrap_or(DAffine3::IDENTITY)
    }

    /// Where the source of the generator `generator` lies in the axes of the part made (or the
    /// module) `occurrence` places, when it stands for one of its keys: directly
    /// ([`Document::standing_for`]), or through the generators made in place since on what it
    /// made — a panel panelled again on one face, its part the same, the first generator's
    /// generated body in the next one's source —, each placement undone in turn. Through a
    /// generator whose parts a module holds too: that module stands for the earlier generator's
    /// key, and is where to open it (docs/model/generators.md#in-the-editor).
    pub fn source_for(&self, occurrence: &ComponentOccurrence, generator: Id) -> Option<DAffine3> {
        let (g, first) = self.standing_for(occurrence.component)?;
        let key = occurrence.key.as_ref().unwrap_or(&first.key);
        let out = g.outputs.iter().find(|o| o.part == first.part && o.key == *key).unwrap_or(&first);
        let mut at = self.placement_of(out).inverse();
        let mut g = g.id;
        while g != generator {
            // Its part made consumed by `g`: its generated body in `g`'s source.
            let (earlier, made) = self.generator_of(g)?;
            at *= self.placement_of(&made).inverse();
            g = earlier.id;
        }
        Some(at)
    }

    /// The generator whose key the component `component` stands for, and its first output it
    /// stands for: a part made, its generator's; a module placing the parts of a generator
    /// chained to another — the part it consumed was that other's, the module stands where it
    /// stood —, that other's (docs/model/generators.md#making-and-changing-them).
    pub fn standing_for(&self, component: Id) -> Option<(&Generator, GeneratorOutput)> {
        if let Some(made) = self.generator_of(component) {
            return Some(made);
        }
        self.generator_of(self.module_generator(component)?)
    }

    /// The generator every occurrence of the module `module` stands for a key of
    /// ([`Document::standing_for`]): the module « Panneauter » made, though some of its panels
    /// were panelled again since.
    pub fn module_generator(&self, module: Id) -> Option<Id> {
        let m = self.module(module).ok()?;
        let mut stands = m.children().iter().map(|o| self.standing_for(o.component).map(|(g, _)| g.id));
        let first = stands.next()??;
        stands.all(|g| g == Some(first)).then_some(first)
    }

    /// The generator whose output the generated body `body` is.
    pub fn generator_of_body(&self, body: Id) -> Option<&Generator> {
        self.generators.iter().find(|g| g.outputs.iter().any(|o| o.body == body))
    }

    /// The modules holding an occurrence `takes` takes.
    fn modules_holding(&self, takes: impl Fn(&ComponentOccurrence) -> bool) -> Vec<Id> {
        let holds = |c: &Component| matches!(&c.kind, ComponentKind::Module(m) if m.children().iter().any(&takes));
        self.components.iter().filter(|(_, c)| holds(c)).map(|(id, _)| *id).collect()
    }

    /// Every occurrence `takes` takes, in any module, changed by `change`; the modules holding
    /// none left as they are (not copied).
    fn change_occurrences(&mut self, takes: impl Fn(&ComponentOccurrence) -> bool, mut change: impl FnMut(&mut ComponentOccurrence)) {
        for c in self.components.values_mut() {
            let ComponentKind::Module(m) = &c.kind else { continue };
            if !m.children().iter().any(&takes) {
                continue;
            }
            let ComponentKind::Module(m) = &mut Arc::make_mut(c).kind else { continue };
            m.children_mut().iter_mut().filter(|o| takes(o)).for_each(&mut change);
        }
    }

    /// `content` standing in the document as a part of its own, of id `id` (a generator's, or
    /// one fresh), named `name`, for the while: `f` on it, then taken back out, as `f` left it —
    /// out even when `f` fails.
    fn standing_part<R>(
        &mut self,
        id: Id,
        name: String,
        content: Part,
        f: impl FnOnce(&mut Document, Id) -> Result<R>,
    ) -> Result<(Part, R)> {
        self.components.insert(id, Arc::new(Component::standing(id, name, ComponentKind::Part(content))));
        let done = f(self, id);
        let part = match self.components.remove(&id).map(|c| Arc::unwrap_or_clone(c).kind) {
            Some(ComponentKind::Part(p)) => p,
            _ => return Err(Error::NotFound(id)),
        };
        Ok((part, done?))
    }

    /// The source of the generator `generator`.
    pub fn source_of(&self, generator: Id) -> Option<&Part> {
        self.generator(generator).map(|g| &*g.source)
    }

    /// A part named `name` of the content `piece`, with what `from` is besides its bodies:
    /// its material, its finish, its properties, its source, its name given or not.
    fn piece_of(&mut self, from: &Component, name: &str, piece: Part) -> Result<Id> {
        let (material, finish) = match &from.kind {
            ComponentKind::Part(p) => (p.material, p.finish),
            ComponentKind::Module(_) => (None, None),
        };
        let piece = Part { material, finish, ..piece };
        let id = self.insert_component(name, from.named, ComponentKind::Part(piece));
        let c = self.component_mut(id)?;
        (c.props, c.source, c.description, c.url) = (from.props.clone(), from.source, from.description.clone(), from.url.clone());
        Ok(id)
    }

    /// `f` on the document, the source of the generator `generator` standing in it as a part of
    /// its own (its id the generator's) for the while, then given back.
    fn on_source<R>(&mut self, generator: Id, f: impl FnOnce(&mut Document, Id) -> Result<R>) -> Result<R> {
        let g = self.generator(generator).ok_or(Error::NotFound(generator))?;
        let (name, source) = (g.name.clone(), (*g.source).clone());
        let (part, r) = self.standing_part(generator, name, source, f)?;
        self.generator_mut(generator)?.source = Arc::new(part);
        Ok(r)
    }
}

/// Does the occurrence `o` stand for the key `key` of the part it places — it says so, or says
/// none and `key` is that part's `first`?
fn stands_for(o: &ComponentOccurrence, key: &OutputKey, first: bool) -> bool {
    o.key.as_ref() == Some(key) || (first && o.key.is_none())
}

/// How the shape of `p`, a generator's source, names its faces for a slab of it: always as a
/// part of several bodies names them, each body's faces under its id, so the names hold when it
/// gets more bodies or loses some — its one leaf unplaced named by the kernel on the solid
/// itself, unless it keeps names of its own (a generated body: its generator's; a composition
/// flattened), then named as a node is, computed in this job (`later`) by the map its task gives
/// under its id; a shape computed in this job by the map its task gives; else the part's map,
/// else its faces by index. Never hanging on a solid's content, which differs between an
/// operation's two passes (a stand-in, then the solid): whether a leaf keeps names is read on
/// its nature (generated) or the names it keeps, not whether they fit its solid.
pub fn slab_names(p: &Part, later: bool) -> SlabNames {
    if p.is_plain() {
        let (b, d) = (&p.children[0], p.body_of(&p.children[0]));
        // A generated body's names are its generator's, given with its solid: not yet while an
        // operation records the job that remakes it, so read on its nature.
        if !d.is_composition() && !d.is_generated() && d.kept_faces.is_empty() {
            return SlabNames::Leaf { body: b.id.0, recipe: d.profile.as_ref().map(|f| f.primitive()) };
        }
        if later {
            return SlabNames::EarlierBody(b.id.0);
        }
    }
    if later {
        return SlabNames::Earlier;
    }
    SlabNames::Given(p.face_names().map_or(InputNames::Recipe(None), InputNames::Map))
}

/// The names of the faces of `p`'s shape, by record index, as a generator of it names them
/// ([`slab_names`]): what a tool picks a source's faces by (« Panneauter »'s).
pub fn source_face_tags(p: &Part) -> Vec<Vec<FaceTag>> {
    let r = p.shape().record();
    let names = match slab_names(p, false) {
        SlabNames::Leaf { body, recipe } => InputNames::Map(skraft_kernel::names::leaf_map(r, recipe.as_ref(), body)),
        SlabNames::Given(n) => n,
        SlabNames::Earlier | SlabNames::EarlierBody(_) => InputNames::Recipe(None),
    };
    skraft_kernel::paneling::source_tags(r, &names)
}

/// Each face's name among its names `tags` (a source's, [`source_face_tags`]) that no other face
/// carries: its first such; none when each is another face's too — a face cut in two keeps its
/// name on both pieces, and SolidCore's union has given one face's name to another
/// (`crates/kernel/tests/kernel/solidcore_quirks.rs`). A generator takes a face by one name,
/// which must lead to it alone: what « Panneauter » takes a face by.
pub fn own_names(tags: &[Vec<FaceTag>]) -> Vec<Option<FaceTag>> {
    let faces = faces_by_name(tags);
    tags.iter().map(|f| f.iter().find(|t| faces[t] == 1).cloned()).collect()
}

/// How many faces carry each name, `tags` being each face's names.
fn faces_by_name(tags: &[Vec<FaceTag>]) -> BTreeMap<&FaceTag, usize> {
    let mut faces: BTreeMap<&FaceTag, usize> = BTreeMap::new();
    for t in tags.iter().flat_map(|f| f.iter().collect::<BTreeSet<_>>()) {
        *faces.entry(t).or_default() += 1;
    }
    faces
}

/// A frame whose Z is `normal` (a unit vector), at `origin`: its X and Y any square pair.
pub fn frame_across(origin: DVec3, normal: DVec3) -> DAffine3 {
    let z = normal.normalize();
    let x = z.any_orthonormal_vector();
    let y = z.cross(x);
    DAffine3::from_cols(x, y, z, origin)
}

/// Where the body `def` lies in the part `p` among the occurrences `bodies` (placed by `placed`), in
/// a composition too: the first found.
fn held_at(p: &Part, bodies: &[crate::document::BodyOccurrence], def: Id, placed: DAffine3) -> Option<DAffine3> {
    bodies.iter().find_map(|b| match b.body == def {
        true => Some(placed * b.placement),
        false => p.body(b.body).filter(|d| d.is_composition()).and_then(|d| held_at(p, d.children(), def, placed * b.placement)),
    })
}
