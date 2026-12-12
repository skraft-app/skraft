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
    Body, BodyDef, BodySource, Component, ComponentKind, Document, EntityPath, Id, Module, Occurrence, Part, Sign, numbered_name,
};
use crate::ops::{Outcome, Scope, Solver, is_rigid};
use crate::twins::Twins;
use crate::{Error, FastMap, Refusal, Result};

/// Occurrences of one part changed alike by [`Document::generate`] (docs/model/twins.md): the
/// part and the change's key, each occurrence by the module holding it, and the first target
/// taking it.
struct TwinGroup {
    key: (Id, Vec<i64>),
    occurrences: Vec<(Id, Id)>,
    first: usize,
}

/// A generator's source a stretch reaches through the parts it made (docs/decisions/0078-generators-parts-made-from-a-source.md):
/// what a stretch's preview draws — the source stretched where it lies, the parts made hidden.
#[derive(Clone, Debug)]
pub struct SourceStretched {
    pub generator: Id,
    /// The source's axes to the world, at the first part made reached.
    pub to_world: DAffine3,
    /// The stretch in the source's axes, as the operation applies it.
    pub stretch: Stretch,
    /// The parts it made beside the parts the stretch reaches, those included, by their paths
    /// from the model: all follow their source.
    pub made: Vec<EntityPath>,
}

/// Parts made from a source, by `kind`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Generator {
    pub id: Id,
    /// The name of the part it consumed, its source's: the parts it makes are numbered after it.
    pub name: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub named: bool,
    /// What it makes its parts from: the content of the part it consumed — its bodies, their
    /// definitions, its shape — in that part's axes; no part of the model.
    pub source: Arc<Part>,
    pub kind: GeneratorKind,
    /// The parts made, each by its key.
    pub outputs: Vec<GeneratorOutput>,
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
            && (Arc::ptr_eq(&self.source, &o.source) || self.source == o.source)
    }
}

/// One part a generator made: what of the source it is (`key`), and its generated body's
/// definition, whose solid is that part of the source as last computed. `part` names the part
/// made — or, a part made consumed by another generator (generators chained), that generator,
/// whose source holds the definition now. Several keys may share one part (equal panels): each
/// its own `placement`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GeneratorOutput {
    pub key: OutputKey,
    pub part: Id,
    pub def: Id,
    /// Where the part's axes lie in the source's for this key, as last computed: the
    /// occurrences standing for it move by its change (docs/decisions/0078-generators-parts-made-from-a-source.md).
    #[serde(default = "identity", skip_serializing_if = "is_identity")]
    pub placement: DAffine3,
}

fn identity() -> DAffine3 {
    DAffine3::IDENTITY
}

fn is_identity(t: &DAffine3) -> bool {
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

    /// What two panelings of one part must share to be twins (docs/model/twins.md): all of it,
    /// in the part's names.
    fn twin_key(&self) -> Vec<i64> {
        let text = serde_json::to_string(self).unwrap_or_default();
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in text.bytes() {
            h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
        vec![h as i64]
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
        let flip = [n.x, n.y, n.z].into_iter().find(|x| x.abs() > 1e-6).is_some_and(|x| x < 0.0);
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
        let round = |x: f64| (x * 1e6).round() as i64;
        let normal = n * sign;
        let reuse = if self.reuse { 1.0 } else { 0.0 };
        [normal.x, normal.y, normal.z, reuse]
            .into_iter()
            .chain(cuts.into_iter().flatten())
            .chain([f64::NAN])
            .chain(dropped)
            .map(round)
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

    /// Where the source of the generator that made the part `occurrence` places lies in that
    /// part's axes, for the key it stands for: its placement undone — the identity for a part
    /// made in its source's axes (a slab), a panel's own otherwise
    /// (docs/decisions/0078-generators-parts-made-from-a-source.md).
    pub fn source_in_part(&self, occurrence: &Occurrence) -> DAffine3 {
        let Some((g, first)) = self.standing_for(occurrence.component) else { return DAffine3::IDENTITY };
        let key = occurrence.key.as_ref().unwrap_or(&first.key);
        let placement = g.outputs.iter().find(|o| o.part == first.part && o.key == *key).map_or(first.placement, |o| o.placement);
        placement.inverse()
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
        let mut stands = m.occurrences().iter().map(|o| self.standing_for(o.component).map(|(g, _)| g.id));
        let first = stands.next()??;
        stands.all(|g| g == Some(first)).then_some(first)
    }

    /// The generator whose output `def` is a generated body definition of.
    pub fn generator_of_def(&self, def: Id) -> Option<&Generator> {
        self.generators.iter().find(|g| g.outputs.iter().any(|o| o.def == def))
    }

    /// The parts generators made after an operation (`before` the document it was applied
    /// to): those of a generator new or changed, or whose source changed — the sources first, so
    /// a part made from a part made follows (docs/decisions/0078-generators-parts-made-from-a-source.md).
    /// Decided on the solids' identities only: the job is recorded with stand-ins.
    pub(crate) fn update_generators(&mut self, before: &Document, solver: &mut dyn Solver) -> Result<()> {
        let mut todo: Vec<Id> = self.generators.iter().map(|g| g.id).collect();
        if todo.is_empty() {
            return Ok(());
        }
        // The parts made, and the generators whose source holds a part made, changed here.
        let mut reshaped: BTreeSet<Id> = BTreeSet::new();
        let mut seen: BTreeSet<Id> = todo.iter().copied().collect();
        let mut tried: Vec<TriedSplit> = Vec::new();
        while !todo.is_empty() {
            // A generator waits while its source holds a part still to make.
            let pending: BTreeSet<Id> =
                todo.iter().filter_map(|id| self.generator(*id)).flat_map(|g| g.outputs.iter().map(|o| o.part)).collect();
            let at = todo.iter().position(|id| !pending.contains(id)).unwrap_or(0);
            let id = todo.remove(at);
            let Some(g) = self.generator(id).cloned() else { continue };
            let was = before.generator(g.id).cloned();
            let moved = reshaped.contains(&g.id) || was.as_ref().is_none_or(|w| !Arc::ptr_eq(&w.source, &g.source));
            if !moved && was.as_ref().is_some_and(|w| w.kind == g.kind && w.outputs == g.outputs) {
                continue;
            }
            match &g.kind {
                GeneratorKind::Paneling(p) => self.update_paneling(&g, was.as_ref(), p, &mut tried, solver)?,
                GeneratorKind::Slice(s) => self.update_slice(&g, was.as_ref(), moved, s, &mut tried, solver)?,
            }
            reshaped.extend(self.generator(g.id).into_iter().flat_map(|g| g.outputs.iter().map(|o| o.part)));
            // A generator made by this update (a chained part split, `split_chained`): made too.
            let new: Vec<Id> = self.generators.iter().map(|g| g.id).filter(|id| !seen.contains(id)).collect();
            seen.extend(new.iter().copied());
            todo.extend(new);
        }
        // A split tried for a key found equal after all (known in the second pass only): undone.
        for t in tried.into_iter().filter(|t| t.equal.is_some()) {
            self.undo_split(t)?;
        }
        Ok(())
    }

    /// A split tried ([`TriedSplit`]) undone: what it made gone, the occurrences it took placing
    /// the shared generator's modules again, where that key's placement puts them, the key made
    /// by that generator again.
    fn undo_split(&mut self, t: TriedSplit) -> Result<()> {
        let Some(placement) = t.equal else { return Ok(()) };
        self.generators.retain(|g| !t.generators.contains(&g.id));
        for id in &t.components {
            self.components.remove(id);
        }
        for (holder, occurrence, component, key, transform) in t.taken {
            if let Some(o) = self.module_mut(holder)?.occurrence_mut(occurrence) {
                (o.component, o.key, o.transform) = (component, key, transform * t.from.inverse() * placement);
            }
        }
        if let Some(o) = self.generator_mut(t.generator)?.outputs.iter_mut().find(|o| o.key == t.key) {
            (o.part, o.placement) = (t.shared, placement);
        }
        Ok(())
    }

    /// The slabs of the slicing `s` of `g` made again (docs/decisions/0078-generators-parts-made-from-a-source.md):
    /// those new or changed by this operation, all of them when its source changed (`moved`).
    /// With « Réutiliser les pièces », when the slicing is made or changed (not when only its
    /// source is), a slab with a part of its own, untouched, shares the part of an earlier slab
    /// equal to it, untouched and alike, moved onto it; its part goes. A slab sharing a part is
    /// laid on it, or, no longer equal, gets a part of its own — as Paneling's
    /// ([`Document::update_paneling`]). Then the parts are numbered again, as OpenCutList's
    /// `_name_pieces`. The slabs only compared are computed too, but not given to their parts.
    fn update_slice(
        &mut self,
        g: &Generator,
        was: Option<&Generator>,
        moved: bool,
        s: &Slice,
        tried: &mut Vec<TriedSplit>,
        solver: &mut dyn Solver,
    ) -> Result<()> {
        let source = g.source.clone();
        let names = slab_names(&source, solver.named_later(source.shape()));
        // A part made new or changed by this operation, or whose source changed.
        let changed = |o: &GeneratorOutput| moved || was.is_none_or(|w| !w.outputs.contains(o) || w.kind != g.kind);
        let new = |o: &GeneratorOutput| was.is_none_or(|w| !w.outputs.iter().any(|x| x.key == o.key));
        // Made or changed: equal slabs grouped, those there already too.
        let regroup = s.reuse && was.is_none_or(|w| w.kind != g.kind);
        let compared = regroup || (s.reuse && g.outputs.iter().any(new));
        // What may share a part, read on the outputs as they were (both passes alike): a part
        // its slab's alone, untouched; another's alike, untouched too.
        let alone = |o: &GeneratorOutput| g.outputs.iter().filter(|x| x.part == o.part).count() == 1;
        let fits: Vec<bool> = g.outputs.iter().map(|o| self.untouched(o)).collect();
        let n = g.outputs.len();
        let alike: Vec<Vec<bool>> =
            (0..if compared { n } else { 0 }).map(|k| (0..k).map(|j| self.alike(g.outputs[k].part, g.outputs[j].part)).collect()).collect();
        let mut outputs = g.outputs.clone();
        let mut split = false;
        let mut slabs: Vec<Option<Arc<Solid>>> = vec![None; outputs.len()];
        let mut chained: Vec<Option<Arc<Solid>>> = vec![None; outputs.len()];
        for k in 0..outputs.len() {
            let o = outputs[k].clone();
            let OutputKey::Rank(rank) = o.key else { continue };
            if !self.makes(&o) || !(changed(&o) || compared) {
                continue;
            }
            let (lower, upper) = s.bounds(rank);
            let (solid, faces) = solver.slab(source.shape(), &s.frame, lower, upper, Some(&names))?;
            if self.part(o.part).is_err() {
                // Chained: its part lies in another generator's source. Alone, in its part's
                // axes; shared with an earlier slab (equal ones, that part sliced again), split
                // from it, tried (`make_chained`), in the source's axes.
                chained[k] = Some(solid.clone());
                if !changed(&o) {
                    continue;
                }
                match (0..k).find(|&j| outputs[j].part == o.part) {
                    Some(j) => {
                        let against: Vec<Arc<Solid>> = chained[j].iter().cloned().collect();
                        let equal = if against.is_empty() { None } else { solver.congruent(&solid, &against)? };
                        let equal = equal.map(|(_, t)| t * outputs[j].placement);
                        self.make_chained(g.id, &mut outputs, k, ((solid, faces), DAffine3::IDENTITY, equal), tried, solver)?;
                    }
                    None => {
                        let made = if o.placement.abs_diff_eq(DAffine3::IDENTITY, 1e-12) {
                            solid
                        } else {
                            solver.transform(&solid, &o.placement.inverse())?
                        };
                        self.set_output(&o, (made, faces), solver)?;
                    }
                }
                continue;
            }
            slabs[k] = Some(solid.clone());
            if !changed(&o) {
                continue;
            }
            let leader = (0..k).find(|&j| outputs[j].part == o.part);
            let candidates: Vec<usize> = match leader {
                Some(j) => vec![j],
                None if s.reuse && (new(&o) || regroup) && alone(&o) && fits[k] => {
                    (0..k).filter(|&j| slabs[j].is_some() && fits[j] && alike[k][j]).collect()
                }
                None => Vec::new(),
            };
            let against: Vec<Arc<Solid>> = candidates.iter().filter_map(|&j| slabs[j].clone()).collect();
            let equal = if against.is_empty() { None } else { solver.congruent(&solid, &against)? };
            let placement = match leader {
                None => {
                    // Its part's axes are the source's but where it took another's place.
                    let made = if o.placement.abs_diff_eq(DAffine3::IDENTITY, 1e-12) {
                        solid
                    } else {
                        solver.transform(&solid, &o.placement.inverse())?
                    };
                    self.set_output(&o, (made, faces), solver)?;
                    match equal.map(|(i, t)| (candidates[i], t)) {
                        // New, equal to an earlier slab: its part, plain and new, goes.
                        Some((j, t)) => {
                            let to = outputs[j].clone();
                            self.join_part(o.part, to.part, &o.key);
                            outputs[k].part = to.part;
                            outputs[k].def = to.def;
                            t * to.placement
                        }
                        None => o.placement,
                    }
                }
                Some(j) => {
                    // The part it would get: computed in both passes, the same tasks.
                    let own = self.member_part(o.part, o.def, (solid, faces), solver)?;
                    match equal {
                        Some((_, t)) => t * outputs[j].placement,
                        None => {
                            outputs[k].part = self.split_part(o.part, own, &g.name, &o.key)?;
                            split = true;
                            DAffine3::IDENTITY
                        }
                    }
                }
            };
            let first = (0..k).all(|j| outputs[j].part != outputs[k].part);
            self.move_made(outputs[k].part, &o.key, first, &o.placement, &placement);
            outputs[k].placement = placement;
        }
        if (regroup || split) && outputs.len() > 1 {
            let mut parts: Vec<Id> = Vec::new();
            for o in &outputs {
                if self.part(o.part).is_ok() && !parts.contains(&o.part) {
                    parts.push(o.part);
                }
            }
            self.renumber(&parts, crate::name_base(&g.name))?;
        }
        self.generator_mut(g.id)?.outputs = outputs;
        Ok(())
    }

    /// Is the part of `o` its generated body alone, as made: no body added, no node over it, no
    /// covering?
    fn untouched(&self, o: &GeneratorOutput) -> bool {
        self.part(o.part).is_ok_and(|p| {
            p.is_plain() && p.bodies[0].def == o.def && p.coverings.is_empty() && p.def(o.def).is_some_and(|d| !d.is_composition())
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
    /// stands for.
    fn update_paneling(
        &mut self,
        g: &Generator,
        was: Option<&Generator>,
        p: &Paneling,
        tried: &mut Vec<TriedSplit>,
        solver: &mut dyn Solver,
    ) -> Result<()> {
        let source = g.source.clone();
        let names = slab_names(&source, solver.named_later(source.shape()));
        let face = |k: &OutputKey| match k {
            OutputKey::Face(f) => Some(f.clone()),
            OutputKey::Rank(_) => None,
        };
        let mut outputs = g.outputs.clone();
        for k in 0..outputs.len() {
            let o = outputs[k].clone();
            let Some(key) = face(&o.key) else { continue };
            if !self.makes(&o) {
                continue;
            }
            let chained = self.part(o.part).is_err();
            let leader = (0..k).find(|&j| outputs[j].part == o.part);
            let fresh = was.is_none_or(|w| !w.outputs.iter().any(|x| x.key == o.key));
            let candidates: Vec<usize> = match leader {
                Some(j) => vec![j],
                None if fresh && p.reuse && !chained => (0..k).collect(),
                None => Vec::new(),
            };
            let task = p.task(key, candidates.iter().filter_map(|&j| face(&outputs[j].key)).collect());
            let (solid, faces, made) = solver.panel(source.shape(), &names, &task)?;
            if chained {
                // Its part lies in the source of the generator `o.part`. Shared with an earlier
                // key: that generator copied for it, its source this panel, whether it is still
                // equal or not — known in the operation's second pass only, both passes record
                // the same tasks —; still equal after all, the split is undone once all is made
                // (`undo_split`). The modules placing that generator's parts stand where it
                // stood, moved as it would be.
                let equal = leader.and_then(|j| made.equal.map(|(_, t)| t * outputs[j].placement));
                self.make_chained(g.id, &mut outputs, k, ((solid, faces), made.frame, equal), tried, solver)?;
                continue;
            }
            let placement = match leader {
                None => {
                    self.set_output(&o, (solid, faces), solver)?;
                    match made.equal.map(|(i, t)| (candidates[i], t)) {
                        // New, equal to an earlier panel: its part, plain and new, goes.
                        Some((j, t)) => {
                            let to = outputs[j].clone();
                            self.join_part(o.part, to.part, &o.key);
                            outputs[k].part = to.part;
                            outputs[k].def = to.def;
                            t * to.placement
                        }
                        None => made.frame,
                    }
                }
                Some(j) => {
                    // The part it would get: computed in both passes, the same tasks.
                    let own = self.member_part(o.part, o.def, (solid, faces), solver)?;
                    match made.equal {
                        Some((_, t)) => t * outputs[j].placement,
                        None => {
                            let id = self.split_part(o.part, own, &g.name, &o.key)?;
                            outputs[k].part = id;
                            made.frame
                        }
                    }
                }
            };
            let first = (0..k).all(|j| outputs[j].part != outputs[k].part);
            self.move_made(outputs[k].part, &o.key, first, &o.placement, &placement);
            outputs[k].placement = placement;
        }
        self.generator_mut(g.id)?.outputs = outputs;
        Ok(())
    }

    /// The modules placing parts the generator `generator` made: what stands, chained, for the
    /// part it consumed (the module its gesture made, or a copy of it).
    fn modules_of_generator(&self, generator: Id) -> Vec<Id> {
        let made: BTreeSet<Id> = self.generator(generator).map(|g| g.outputs.iter().map(|o| o.part).collect()).unwrap_or_default();
        self.components
            .iter()
            .filter(|(_, c)| matches!(&c.kind, ComponentKind::Module(m) if m.occurrences().iter().any(|o| made.contains(&o.component))))
            .map(|(id, _)| *id)
            .collect()
    }

    /// The key `k` of `outputs` (the generator `generator`'s), chained: `made` for the generated
    /// body in the source of the generator its part is, placed by `placement`. Sharing that part
    /// with an earlier key, split from it whether it is still equal or not — known in
    /// the operation's second pass only (`equal`, where it then goes), both passes recording the
    /// same tasks —, the split undone once all is made when it is (`undo_split`). The modules
    /// placing the parts of the generator it is now stand where it stood, moved as it is.
    #[allow(clippy::type_complexity)]
    fn make_chained(
        &mut self,
        generator: Id,
        outputs: &mut [GeneratorOutput],
        k: usize,
        (made, placement, equal): ((Arc<Solid>, Option<FaceMap>), DAffine3, Option<DAffine3>),
        tried: &mut Vec<TriedSplit>,
        solver: &mut dyn Solver,
    ) -> Result<()> {
        let o = outputs[k].clone();
        let mut part = o.part;
        if (0..k).any(|i| outputs[i].part == o.part) {
            let first = (0..k).all(|i| outputs[i].part != o.part);
            let (components, generators): (BTreeSet<Id>, BTreeSet<Id>) =
                (self.components.keys().copied().collect(), self.generators.iter().map(|g| g.id).collect());
            let (copy, taken) = self.split_chained(o.part, &o.key, first)?;
            tried.push(TriedSplit {
                generator,
                key: o.key.clone(),
                shared: o.part,
                from: o.placement,
                equal,
                taken,
                components: self.components.keys().copied().filter(|id| !components.contains(id)).collect(),
                generators: self.generators.iter().map(|g| g.id).filter(|id| !generators.contains(id)).collect(),
            });
            part = copy;
        }
        self.set_output(&GeneratorOutput { part, ..o.clone() }, made, solver)?;
        let first = (0..k).all(|i| outputs[i].part != part);
        for module in self.modules_of_generator(part) {
            self.move_made(module, &o.key, first, &o.placement, &placement);
        }
        (outputs[k].part, outputs[k].placement) = (part, placement);
        Ok(())
    }

    /// The generator `generator`, whose source is a part made shared by several keys of another
    /// generator, no longer equal for `key` (its `first` key or not): a copy of it made for that
    /// key, its parts copied (`copy_generator`), and the modules placing them that stand for
    /// `key` copied onto them (`copy_module_onto`); the copy, whose source is given that key's
    /// panel and whose parts are then made again (docs/model/generators.md#recomputing).
    fn split_chained(&mut self, generator: Id, key: &OutputKey, first: bool) -> Result<(Id, Vec<Taken>)> {
        let (copy, parts) = self.copy_generator(generator)?;
        let modules: BTreeSet<Id> = self.modules_of_generator(generator).into_iter().collect();
        let stands = |o: &Occurrence| modules.contains(&o.component) && (o.key.as_ref() == Some(key) || (first && o.key.is_none()));
        let holders: Vec<Id> = self
            .components
            .iter()
            .filter(|(_, c)| matches!(&c.kind, ComponentKind::Module(m) if m.occurrences().iter().any(stands)))
            .map(|(id, _)| *id)
            .collect();
        let mut copies: BTreeMap<Id, Id> = BTreeMap::new();
        let mut taken: Vec<Taken> = Vec::new();
        for h in holders {
            let standing: Vec<(Id, Id)> = self.module(h)?.occurrences().iter().filter(|o| stands(o)).map(|o| (o.id, o.component)).collect();
            for (occurrence, module) in standing {
                let to = match copies.get(&module) {
                    Some(to) => *to,
                    None => {
                        let to = self.copy_module_onto(module, &parts)?;
                        copies.insert(module, to);
                        to
                    }
                };
                if let Some(o) = self.module_mut(h)?.occurrence_mut(occurrence) {
                    taken.push((h, occurrence, o.component, o.key.clone(), o.transform));
                    (o.component, o.key) = (to, None);
                }
            }
        }
        Ok((copy, taken))
    }

    /// A copy of the generator `generator`: its source, its kind, its outputs, each part copied
    /// (a chained one's generator copied in turn); with the copies of the parts by the originals.
    fn copy_generator(&mut self, generator: Id) -> Result<(Id, BTreeMap<Id, Id>)> {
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
    fn copy_module_onto(&mut self, module: Id, parts: &BTreeMap<Id, Id>) -> Result<Id> {
        let copy = self.copy_component(module)?;
        let occurrences: Vec<(Id, Id)> = self.module(copy)?.occurrences().iter().map(|o| (o.id, o.component)).collect();
        for (occurrence, component) in occurrences {
            let to = match parts.get(&component) {
                Some(to) => *to,
                None if self.module(component).is_ok() && self.holds_any(component, parts) => self.copy_module_onto(component, parts)?,
                None => continue,
            };
            if let Some(o) = self.module_mut(copy)?.occurrence_mut(occurrence) {
                o.component = to;
            }
        }
        Ok(copy)
    }

    /// Does the module `module` place one of `parts`, at any depth?
    fn holds_any(&self, module: Id, parts: &BTreeMap<Id, Id>) -> bool {
        self.module(module).is_ok_and(|m| {
            m.occurrences()
                .iter()
                .any(|o| parts.contains_key(&o.component) || (self.module(o.component).is_ok() && self.holds_any(o.component, parts)))
        })
    }

    /// « Rendre unique » on the occurrence `occurrence` of `context`, which placed the part made
    /// `part` and places its copy `copy` now: the copy takes the key that occurrence stands for,
    /// still made by the generator, when the part is shared by several keys and no other
    /// occurrence stands for it — the part made separated, as a panel no longer equal is; else
    /// (a key is one part) the copy is detached (docs/model/generators.md#the-parts-made).
    pub(crate) fn made_unique(&mut self, context: Id, occurrence: Id, part: Id, copy: Id) -> Result<()> {
        let Some((g, first)) = self.generator_of(part).map(|(g, f)| (g.clone(), f)) else { return Ok(()) };
        let Some(key) = self.module(context)?.occurrence(occurrence).map(|o| o.key.clone().unwrap_or(first.key.clone())) else {
            return Ok(());
        };
        let stands = |o: &Occurrence| o.component == part && o.key.as_ref().unwrap_or(&first.key) == &key;
        let others = self.components.values().filter_map(|c| c.as_module()).flat_map(|m| m.occurrences()).any(stands);
        let shared = g.outputs.iter().filter(|o| o.part == part).count() > 1;
        if shared && !others {
            if let Some(o) = self.generator_mut(g.id)?.outputs.iter_mut().find(|o| o.part == part && o.key == key) {
                o.part = copy;
            }
        } else {
            for d in self.part_mut(copy)?.defs.iter_mut().filter(|d| d.is_generated()) {
                d.source = BodySource::Local;
            }
        }
        if let Some(o) = self.module_mut(context)?.occurrence_mut(occurrence) {
            o.key = None;
        }
        Ok(())
    }

    /// The occurrences of `part` standing for `key` (theirs, or none said when it is the part's
    /// `first`) moved by the change of its placement `from` to `to`.
    fn move_made(&mut self, part: Id, key: &OutputKey, first: bool, from: &DAffine3, to: &DAffine3) {
        if from.abs_diff_eq(*to, 1e-12) {
            return;
        }
        let change = from.inverse();
        for c in self.components.values_mut() {
            let ComponentKind::Module(m) = &c.kind else { continue };
            let stands = |o: &Occurrence| o.component == part && (o.key.as_ref() == Some(key) || (first && o.key.is_none()));
            if !m.occurrences().iter().any(stands) {
                continue;
            }
            let c = Arc::make_mut(c);
            let ComponentKind::Module(m) = &mut c.kind else { continue };
            for o in m.occurrences_mut().iter_mut().filter(|o| stands(o)) {
                o.transform = o.transform * change * *to;
            }
        }
    }

    /// The part `from`, made new for `key`, gone into the part `to` an earlier key made: its
    /// occurrences place `to` for `key` now.
    fn join_part(&mut self, from: Id, to: Id, key: &OutputKey) {
        for c in self.components.values_mut() {
            let ComponentKind::Module(m) = &c.kind else { continue };
            if !m.occurrences().iter().any(|o| o.component == from) {
                continue;
            }
            let c = Arc::make_mut(c);
            let ComponentKind::Module(m) = &mut c.kind else { continue };
            for o in m.occurrences_mut().iter_mut().filter(|o| o.component == from) {
                o.component = to;
                o.key = Some(key.clone());
            }
        }
        self.components.remove(&from);
    }

    /// The part `part` would be with `made` for its generated body `def`: its content, that body
    /// given the solid, computed again standing as a part of its own for the while.
    fn member_part(&mut self, part: Id, def: Id, made: (Arc<Solid>, Option<FaceMap>), solver: &mut dyn Solver) -> Result<Part> {
        let c = self.component(part)?.clone();
        let ComponentKind::Part(mut content) = c.kind.clone() else { return Err(Error::NotAPart(part)) };
        renew(&mut content.defs, def, made.0, made.1, solver)?;
        let id = self.fresh_id();
        self.components.insert(id, Arc::new(Component::standing(id, c.name.clone(), ComponentKind::Part(content))));
        let done = self.recompute(id, None, solver);
        let content = match self.components.remove(&id).map(|c| Arc::unwrap_or_clone(c).kind) {
            Some(ComponentKind::Part(p)) => p,
            _ => return Err(Error::NotFound(id)),
        };
        done?;
        Ok(content)
    }

    /// A panel no longer equal to the one whose part `part` it shared: `own` a part of its own,
    /// named after the generator's source (« Caisson#4 »), with what `part` is besides its bodies;
    /// the occurrences standing for `key` place it now.
    fn split_part(&mut self, part: Id, own: Part, name: &str, key: &OutputKey) -> Result<Id> {
        let from = self.component(part)?.clone();
        let base = crate::name_base(name).to_owned();
        let name = numbered_name(&base, 1, |n| self.components.values().any(|c| c.name == n));
        let id = self.piece_of(&from, &name, own)?;
        for c in self.components.values_mut() {
            let ComponentKind::Module(m) = &c.kind else { continue };
            if !m.occurrences().iter().any(|o| o.component == part && o.key.as_ref() == Some(key)) {
                continue;
            }
            let c = Arc::make_mut(c);
            let ComponentKind::Module(m) = &mut c.kind else { continue };
            for o in m.occurrences_mut().iter_mut().filter(|o| o.component == part && o.key.as_ref() == Some(key)) {
                o.component = id;
                o.key = None;
            }
        }
        Ok(id)
    }

    /// Is the definition of `o` there: in the part it names, or in the source of the generator
    /// it names (chained)?
    fn makes(&self, o: &GeneratorOutput) -> bool {
        match self.part(o.part) {
            Ok(p) => p.def(o.def).is_some(),
            Err(_) => self.generator(o.part).is_some_and(|g| g.source.def(o.def).is_some()),
        }
    }

    /// `solid` for the generated body of `o`, its part (or the source holding it) computed again.
    fn set_output(&mut self, o: &GeneratorOutput, (solid, faces): (Arc<Solid>, Option<FaceMap>), solver: &mut dyn Solver) -> Result<()> {
        if self.part(o.part).is_ok() {
            let mut p = self.part(o.part)?.clone();
            renew(&mut p.defs, o.def, solid, faces, solver)?;
            *self.part_mut(o.part)? = p;
            return self.recompute(o.part, None, solver);
        }
        if self.generator(o.part).is_none() {
            return Ok(());
        }
        self.with_source(o.part, solver, |p, solver| renew(&mut p.defs, o.def, solid, faces, solver))
    }

    /// `f` on the source of the generator `generator`, standing as a part of its own (its id the
    /// generator's, for the while), then computed again and given back.
    pub(crate) fn with_source<R>(
        &mut self,
        generator: Id,
        solver: &mut dyn Solver,
        f: impl FnOnce(&mut Part, &mut dyn Solver) -> Result<R>,
    ) -> Result<R> {
        let g = self.generator(generator).ok_or(Error::NotFound(generator))?;
        let (mut part, name) = ((*g.source).clone(), g.name.clone());
        let r = f(&mut part, solver)?;
        let standing = Component::standing(generator, name, ComponentKind::Part(part));
        self.components.insert(generator, Arc::new(standing));
        let done = self.recompute(generator, None, solver);
        let part = match self.components.remove(&generator).map(|c| Arc::unwrap_or_clone(c).kind) {
            Some(ComponentKind::Part(p)) => p,
            _ => return Err(Error::NotFound(generator)),
        };
        done?;
        self.generator_mut(generator)?.source = Arc::new(part);
        Ok(r)
    }

    /// The generator `path` leads into, by its id, with the rank in the path's compositions of
    /// the generated body it goes through (under the nodes over it), and where the source lies
    /// in the part's axes: that body's placement, and the part's own placement for the key its
    /// occurrence stands for undone (a panel's axes are its own, [`Document::source_in_part`]) —
    /// the source holding still while the part made moves with it.
    pub fn source_through(&self, path: &EntityPath) -> Option<(Id, usize, DAffine3)> {
        self.sources_through(path).into_iter().next()
    }

    /// Every generator `path` leads into, the outermost first ([`Document::source_through`]):
    /// through a part made into its generator's source, then, a generated body there (generators
    /// chained: a panel panelled again), into that one's generator's source, and so on — each
    /// with the rank of the generated body it goes through and where its source lies in the
    /// part's axes (docs/model/generators.md#reaching-the-source).
    pub fn sources_through(&self, path: &EntityPath) -> Vec<(Id, usize, DAffine3)> {
        let mut levels = Vec::new();
        let Ok((part, p, _)) = self.resolve_part(path) else { return levels };
        // What holds the bodies walked: the part, or the generator whose source stands in it.
        let mut holder = self.standing.iter().rev().find(|(x, _)| *x == part).map_or(part, |(_, g)| *g);
        let (mut content, mut placed) = (p, DAffine3::IDENTITY);
        let mut bodies = &content.bodies[..];
        for (k, id) in path.composition.iter().enumerate() {
            let Some(b) = bodies.iter().find(|b| b.id == *id) else { break };
            placed *= b.placement;
            let d = content.def_of(b);
            if d.source != BodySource::Generated {
                bodies = d.children();
                continue;
            }
            let Some((g, out)) =
                self.generators.iter().find_map(|g| g.outputs.iter().find(|o| o.part == holder && o.def == d.id).map(|o| (g, o)))
            else {
                break;
            };
            // Its source where the part made stands for its key: a part's own placement undone, by
            // the key its occurrence stands for; a generator's, by the key the occurrence on the
            // way standing for it does (the module where its part made was).
            let own = match holder == part {
                true => self
                    .resolve(&EntityPath::new(path.occurrences.clone(), path.entity))
                    .map_or(DAffine3::IDENTITY, |o| self.source_in_part(o)),
                false => self.key_on_path(path, g, holder).unwrap_or(out.placement).inverse(),
            };
            placed *= own;
            levels.push((g.id, k, placed));
            content = &g.source;
            holder = g.id;
            bodies = &content.bodies[..];
        }
        levels
    }

    /// The placement of the output of `g` whose part is the generator `holder`, for the key the
    /// deepest occurrence on `path` standing for one of its keys stands for (the module standing
    /// where the part made it consumed was); none when no occurrence on the way does.
    fn key_on_path(&self, path: &EntityPath, g: &Generator, holder: Id) -> Option<DAffine3> {
        let chain: Vec<Id> = path.occurrences.iter().copied().chain([path.entity]).collect();
        (1..=chain.len()).rev().find_map(|n| {
            let o = self.resolve(&EntityPath::new(chain[..n - 1].to_vec(), chain[n - 1])).ok()?;
            let (x, first) = self.standing_for(o.component).filter(|(x, first)| x.id == g.id && first.part == holder)?;
            let key = o.key.clone().unwrap_or(first.key.clone());
            x.outputs.iter().find(|out| out.part == holder && out.key == key).map(|out| out.placement)
        })
    }

    /// The source of the generator `generator`.
    pub fn source_of(&self, generator: Id) -> Option<&Part> {
        self.generator(generator).map(|g| &*g.source)
    }

    /// `op`, an operation on bodies whose target `path` led through the part made it names into
    /// its generator's source (`path` without its generated body now, maybe into a composition of
    /// the source): applied to the source standing in the part's place, as a composition is
    /// (docs/model/bodies.md#compositions), then given back to the generator — the parts it makes
    /// computed again after the operation.
    pub(crate) fn apply_in_source(
        &mut self,
        path: &EntityPath,
        generator: Id,
        op: &crate::Operation,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        let (part, _, _) = self.resolve_part(path)?;
        let source = self.source_of(generator).ok_or(Error::NotFound(generator))?.clone();
        let original = std::mem::replace(self.part_mut(part)?, source);
        self.standing.push((part, generator));
        let done = self.apply_in_place(op, solver);
        self.standing.pop();
        let edited = std::mem::replace(self.part_mut(part)?, original);
        let outcome = done?;
        self.generator_mut(generator)?.source = Arc::new(edited);
        Ok(outcome)
    }

    /// A generator made on each part `targets` leads to, of its kind (its parameters in that
    /// part's axes, docs/model/generators.md). Its occurrences made alike are twins
    /// (docs/model/twins.md): one generator for them all, the change most of them take made to
    /// the part itself — under [`Scope::All`], or when nothing else places it —, each other one
    /// to a copy. The parts `kept`, taken but not changed, keep their shape; those `removed`
    /// (wholly on the side a cut leaves) are erased from the modules holding them, before the
    /// twins are counted. Several parts made:
    /// the part is consumed — its content the generator's source —, a module of what it is
    /// (« Tranchage#1 ») holding them taking its place where it changes, the part gone once
    /// nothing places it; one part made: the part makes it itself (« Couper »). Under
    /// [`Scope::This`], the modules on each path are made their own first (OpenCutList's make
    /// unique).
    pub(crate) fn generate(
        &mut self,
        targets: &[(EntityPath, GeneratorKind)],
        kept: &[EntityPath],
        removed: &[EntityPath],
        scope: Scope,
    ) -> Result<Outcome> {
        if targets.is_empty() {
            return Err(Error::Invalid(Refusal::BadGenerator));
        }
        for (path, kind) in targets {
            kind.check()?;
            self.resolve_part(path)?;
        }
        let ancestors = |path: &EntityPath| path.occurrences.split_last().map(|(last, rest)| EntityPath::new(rest.to_vec(), *last));
        if scope == Scope::This {
            for path in targets.iter().map(|(p, _)| p).chain(kept).chain(removed) {
                if let Some(up) = ancestors(path) {
                    self.separate(&up)?;
                }
            }
        }
        // The parts the cut leaves wholly: out of the modules holding them (OpenCutList erases
        // their instance), every occurrence of those modules under « all occurrences ».
        let mut erased: Vec<(Id, Id)> = Vec::new();
        for path in removed {
            self.resolve_part(path)?;
            erased.push((self.context_of(&path.occurrences)?, path.entity));
        }
        for (holder, occurrence) in erased {
            self.module_mut(holder)?.occurrences_mut().retain(|o| o.id != occurrence);
        }
        // Each occurrence reached, by the module holding it, its part and its change; one reached
        // through a module placed elsewhere changed otherwise gets that module of its own
        // (OpenCutList's parting ancestors).
        let mut reached: Vec<(Id, Id, Id, Vec<i64>, usize)> = Vec::new();
        for (i, (path, kind)) in targets.iter().enumerate() {
            let key = kind.twin_key();
            let mut at = (self.context_of(&path.occurrences)?, path.entity);
            if reached.iter().any(|r| (r.0, r.1) == at && r.3 != key)
                && let Some(up) = ancestors(path)
            {
                self.separate(&up)?;
                at.0 = self.context_of(&path.occurrences)?;
            }
            let (part, _, _) = self.resolve_part(path)?;
            reached.push((at.0, at.1, part, key, i));
        }
        let mut placed = FastMap::default();
        self.count_placed(self.root, &mut placed);
        let mut twins: Twins<(Id, Vec<i64>), ()> = Twins::new(scope, placed);
        for r in &reached {
            twins.count(r.2, (r.2, r.3.clone()));
        }
        for path in kept {
            if let Ok((part, _, _)) = self.resolve_part(path) {
                twins.keep(part);
            }
        }
        // The twin groups, in the order met: those to copies first, the part itself changed last.
        let mut groups: Vec<TwinGroup> = Vec::new();
        for (holder, occurrence, part, key, first) in reached {
            let key = (part, key);
            match groups.iter_mut().find(|g| g.key == key) {
                Some(g) if !g.occurrences.contains(&(holder, occurrence)) => g.occurrences.push((holder, occurrence)),
                Some(_) => {}
                None => groups.push(TwinGroup { key, occurrences: vec![(holder, occurrence)], first }),
            }
        }
        groups.sort_by_key(|g| twins.in_place(g.key.0, &g.key));
        for TwinGroup { key, occurrences, first } in &groups {
            let (part, kind) = (key.0, &targets[*first].1);
            let in_place = twins.in_place(part, key);
            let point = |d: &mut Document, to: Id| -> Result<()> {
                for (holder, occurrence) in occurrences {
                    if let Some(o) = d.module_mut(*holder)?.occurrence_mut(*occurrence) {
                        o.component = to;
                    }
                }
                Ok(())
            };
            // One part made: the part makes it itself, or its copy for these twins.
            if let [k] = &kind.keys()[..] {
                let made = if in_place { part } else { self.copy_component(part)? };
                point(self, made)?;
                self.generate_in_place(made, kind, k.clone())?;
                continue;
            }
            let module = self.generated_module(part, kind, in_place)?;
            if in_place {
                // Every occurrence of the part left: they follow the change most take.
                let holders: Vec<Id> = self
                    .components
                    .iter()
                    .filter(|(_, c)| matches!(&c.kind, ComponentKind::Module(m) if m.occurrences().iter().any(|o| o.component == part)))
                    .map(|(id, _)| *id)
                    .collect();
                for h in holders {
                    for o in self.module_mut(h)?.occurrences_mut().iter_mut().filter(|o| o.component == part) {
                        o.component = module;
                    }
                }
                self.components.remove(&part);
            } else {
                point(self, module)?;
            }
        }
        Ok(Outcome { created: targets.iter().map(|(p, _)| p.entity).collect(), ..Outcome::default() })
    }

    /// A part made, consumed by the generator `generator`: its own generator makes it into that
    /// one's source now (generators chained).
    fn consumed_by(&mut self, part: Id, generator: Id) {
        for g in &mut self.generators {
            for o in g.outputs.iter_mut().filter(|o| o.part == part) {
                o.part = generator;
            }
        }
    }

    /// The generator of kind `kind` making one part, its key `key`, from the part `part`, which
    /// it makes itself: its content the generator's source, its root a generated body — its id,
    /// name, occurrences, material and finish kept; the part count unchanged
    /// (docs/model/generators.md).
    fn generate_in_place(&mut self, part: Id, kind: &GeneratorKind, key: OutputKey) -> Result<()> {
        let consumed = self.component(part)?.clone();
        let ComponentKind::Part(content) = &consumed.kind else { return Err(Error::NotAPart(part)) };
        let id = self.fresh_id();
        self.consumed_by(part, id);
        let (def, piece) = self.generated_piece(kind);
        let piece = Part { material: content.material, finish: content.finish, ..piece };
        let source = Arc::new(self.own_source(content, id));
        *self.part_mut(part)? = piece;
        let outputs = vec![GeneratorOutput { key, part, def, placement: DAffine3::IDENTITY }];
        self.generators.push(Generator { id, name: consumed.name.clone(), named: consumed.named, source, kind: kind.clone(), outputs });
        Ok(())
    }

    /// The generator of kind `kind` made from the part `part` — `goes`: the part goes, a part
    /// made going into this one's source —, added to the document, and the module made to place
    /// what it makes: a part per key — its generated body still empty, made by
    /// [`Document::update_generators`] —, named after the part (« Plateau#1 », « Plateau#2 »,
    /// automatic for a part named so); the module a plain one, named after what it is
    /// (« Tranchage#1 »), which may be ungrouped without the generator.
    fn generated_module(&mut self, part: Id, kind: &GeneratorKind, goes: bool) -> Result<Id> {
        let consumed = self.component(part)?.clone();
        let ComponentKind::Part(content) = &consumed.kind else { return Err(Error::NotAPart(part)) };
        let base = crate::name_base(&consumed.name).to_owned();
        let mut occurrences = Vec::new();
        let mut outputs = Vec::new();
        for key in kind.keys() {
            let out = self.new_output(&consumed, kind, &base, key)?;
            occurrences.push(self.placed(out.part));
            outputs.push(out);
        }
        let id = self.fresh_id();
        if goes {
            self.consumed_by(part, id);
        }
        let source = Arc::new(self.own_source(content, id));
        let name = (consumed.name.clone(), consumed.named);
        self.generators.push(Generator { id, name: name.0, named: name.1, source, kind: kind.clone(), outputs });
        Ok(self.insert_component(&kind.module_name(), false, ComponentKind::Module(Module::new(occurrences))))
    }

    /// `content`, a part's, as the source of the generator `generator`: a generated body no
    /// generator makes there any more (the part made copied, or left to the occurrences not
    /// changed) a body of its own, what it is, frozen.
    fn own_source(&self, content: &Part, generator: Id) -> Part {
        let made = |def: Id| self.generators.iter().any(|g| g.outputs.iter().any(|o| o.part == generator && o.def == def));
        let mut p = content.clone();
        for d in p.defs.iter_mut().filter(|d| d.source == BodySource::Generated && !made(d.id)) {
            d.source = BodySource::Local;
        }
        p
    }

    /// A part made for the key `key` of a generator of kind `kind` whose source was `from`, named
    /// `base#n` (the first free; automatic when `from`'s name is), its generated body still empty.
    fn new_output(&mut self, from: &Component, kind: &GeneratorKind, base: &str, key: OutputKey) -> Result<GeneratorOutput> {
        let (def, piece) = self.generated_piece(kind);
        let name = numbered_name(base, 1, |n| self.components.values().any(|c| c.name == n));
        let part = self.piece_of(from, &name, piece)?;
        Ok(GeneratorOutput { key, part, def, placement: DAffine3::IDENTITY })
    }

    /// The content of a part a generator of kind `kind` makes: its generated body alone, still
    /// empty, named after what the kind makes (« Tranche »), and that body's definition.
    fn generated_piece(&mut self, kind: &GeneratorKind) -> (Id, Part) {
        let (def, body) = (self.fresh_id(), self.fresh_id());
        let generated =
            BodyDef { source: BodySource::Generated, name: kind.body_name(), named: false, ..BodyDef::new(def, Arc::new(Solid::empty())) };
        (def, Part::of_body(generated, Body::new(body, def, Sign::Positive, DAffine3::IDENTITY)))
    }

    /// A generator changed (« Modifier le tranchage »): the generator `generator` makes its parts
    /// by `kind` now, of its own kind (docs/decisions/0078-generators-parts-made-from-a-source.md).
    /// A part whose key is still there keeps its part — its machinings, its rounds, its name —;
    /// one new is a part placed beside each occurrence of the first part made placed, where it
    /// is (OpenCutList lays its pieces beside the part); one gone leaves the modules placing it.
    pub(crate) fn set_generator(&mut self, generator: Id, kind: &GeneratorKind) -> Result<Outcome> {
        kind.check()?;
        let g = self.generator(generator).ok_or(Error::NotFound(generator))?.clone();
        if std::mem::discriminant(&g.kind) != std::mem::discriminant(kind) {
            return Err(Error::Invalid(Refusal::BadGenerator));
        }
        // Beside the first part made placed somewhere; made of what it is.
        let made: Vec<Id> = g.outputs.iter().map(|o| o.part).collect();
        let first = made.iter().copied().find(|p| self.part(*p).is_ok() && self.occurrence_count(*p) > 0);
        // Where that part stands for its first key: a part shared by several keys once only.
        let beside: Vec<(Id, DAffine3)> = match first {
            Some(p) => {
                let key = g.outputs.iter().find(|o| o.part == p).map(|o| o.key.clone());
                self.placements_of(p).into_iter().filter(|(_, _, k)| k.is_none() || *k == key).map(|(m, t, _)| (m, t)).collect()
            }
            None => vec![(self.root, DAffine3::IDENTITY)],
        };
        let from = match first.or(made.iter().copied().find(|p| self.part(*p).is_ok())) {
            Some(p) => self.component(p)?.clone(),
            None => Component::standing(generator, g.name.clone(), ComponentKind::Part((*g.source).clone())),
        };
        let from = Component { name: g.name.clone(), named: g.named, ..from };
        let base = crate::name_base(&g.name).to_owned();
        let keys = kind.keys();
        // One part made before and after (« Couper », the other side kept): still that part.
        let renamed: Vec<GeneratorOutput> = match (&g.outputs[..], &keys[..]) {
            ([o], [key]) => vec![GeneratorOutput { key: key.clone(), ..o.clone() }],
            _ => g.outputs.clone(),
        };
        let mut outputs: Vec<GeneratorOutput> = renamed.iter().filter(|o| keys.contains(&o.key)).cloned().collect();
        // The keys gone, each with its part and whether it was that part's first: a part no key
        // left makes leaves the modules, a part shared loses the occurrences standing for it.
        let gone: Vec<(Id, OutputKey, bool)> = renamed
            .iter()
            .enumerate()
            .filter(|(_, o)| !keys.contains(&o.key))
            .map(|(i, o)| (o.part, o.key.clone(), renamed[..i].iter().all(|x| x.part != o.part)))
            .collect();
        // A new part placed where the first is, from where that one's key places it.
        let first_placement = g.outputs.iter().find(|o| Some(o.part) == first).map_or(DAffine3::IDENTITY, |o| o.placement);
        let mut created = Vec::new();
        for key in keys.iter().filter(|k| !renamed.iter().any(|o| o.key == **k)) {
            let mut out = self.new_output(&from, kind, &base, key.clone())?;
            out.placement = first_placement;
            for (module, at) in &beside {
                let o = Occurrence { transform: *at, ..self.placed(out.part) };
                created.push(o.id);
                self.module_mut(*module)?.occurrences_mut().push(o);
            }
            outputs.push(out);
        }
        outputs.sort_by_key(|o| keys.iter().position(|k| *k == o.key));
        if !gone.is_empty() {
            let kept: BTreeSet<Id> = outputs.iter().map(|o| o.part).collect();
            let leaves = |o: &Occurrence| {
                gone.iter().any(|(part, key, first)| {
                    o.component == *part && (!kept.contains(part) || o.key.as_ref() == Some(key) || (*first && o.key.is_none()))
                })
            };
            let holders: Vec<Id> = self
                .components
                .iter()
                .filter(|(_, c)| matches!(&c.kind, ComponentKind::Module(m) if m.occurrences().iter().any(leaves)))
                .map(|(id, _)| *id)
                .collect();
            for m in holders {
                self.module_mut(m)?.occurrences_mut().retain(|o| !leaves(o));
            }
        }
        let g = self.generator_mut(generator)?;
        g.kind = kind.clone();
        g.outputs = outputs;
        Ok(Outcome { created, ..Outcome::default() })
    }

    /// Where `component` is placed: each module placing it, with each occurrence's placement and
    /// the key it stands for, when it says.
    fn placements_of(&self, component: Id) -> Vec<(Id, DAffine3, Option<OutputKey>)> {
        self.components
            .iter()
            .filter_map(|(id, c)| match &c.kind {
                ComponentKind::Module(m) => Some(
                    m.occurrences()
                        .iter()
                        .filter(|o| o.component == component)
                        .map(|o| (*id, o.transform, o.key.clone()))
                        .collect::<Vec<_>>(),
                ),
                ComponentKind::Part(_) => None,
            })
            .flatten()
            .collect()
    }

    /// An occurrence of `component` at the identity, of a fresh id.
    fn placed(&mut self, component: Id) -> Occurrence {
        Occurrence {
            key: None,
            id: self.fresh_id(),
            name: String::new(),
            component,
            transform: DAffine3::IDENTITY,
            hidden: false,
            props: Default::default(),
        }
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

    /// The parts generators made under the occurrences `occs` (each placed in a stretch's frame),
    /// by their paths of occurrences from there, each with the stretch `s` in its source's axes
    /// (its own undone by its key's placement): a stretch reaching them stretches their sources
    /// ([`Document::stretch_sources`]).
    pub(crate) fn parts_made_reached(&self, occs: &[(Occurrence, DAffine3)], s: &Stretch) -> Vec<(Vec<Id>, Stretch)> {
        fn walk(d: &Document, occs: &[(Occurrence, DAffine3)], s: &Stretch, at: &mut Vec<Id>, out: &mut Vec<(Vec<Id>, Stretch)>) {
            if at.len() > crate::MAX_DEPTH {
                return;
            }
            for (o, t) in occs {
                at.push(o.id);
                if let Some((g, first)) = d.generator_of(o.component) {
                    // In its source's axes: the part's own undone by its key's placement.
                    let key = o.key.as_ref().unwrap_or(&first.key);
                    let placement =
                        g.outputs.iter().find(|x| x.part == o.component && x.key == *key).map_or(first.placement, |x| x.placement);
                    out.push((at.clone(), s.in_frame(&(*t * placement.inverse()))));
                } else if let Ok(m) = d.module(o.component) {
                    let inner: Vec<(Occurrence, DAffine3)> = m.occurrences().iter().map(|c| (c.clone(), *t * c.transform)).collect();
                    walk(d, &inner, s, at, out);
                }
                at.pop();
            }
        }
        let mut out = Vec::new();
        walk(self, occs, s, &mut Vec::new(), &mut out);
        out
    }

    /// The sources a stretch of the occurrences `occurrences` of the module `context` leads to
    /// (`frame` its axes there) reaches through parts made, each once, as
    /// [`Document::stretch_sources`] stretches them: what its preview draws.
    pub fn sources_stretched(
        &self,
        context: &[Id],
        occurrences: &[Id],
        frame: &DAffine3,
        axis: DVec3,
        cuts: &[f64],
        moves: &[f64],
    ) -> Result<Vec<SourceStretched>> {
        let stretch = Stretch::new(axis, cuts.to_vec(), moves.to_vec()).map_err(skraft_kernel::Error::from)?;
        let occs = self.stretched_occurrences(context, occurrences, frame)?;
        let mut out: Vec<SourceStretched> = Vec::new();
        for (path, local) in self.parts_made_reached(&occs, &stretch) {
            let Some((&entity, inner)) = path.split_last() else { continue };
            let p = EntityPath::new(context.iter().chain(inner).copied().collect(), entity);
            let Ok(o) = self.resolve(&p) else { continue };
            let Some(generator) = self.generator_of(o.component).map(|(g, _)| g.id) else { continue };
            match out.iter_mut().find(|s| s.generator == generator) {
                Some(s) if !s.made.contains(&p) => s.made.push(p),
                Some(_) => {}
                None => {
                    let to_world = self.transform_of(&p.occurrences)? * o.transform * self.source_in_part(o);
                    // All its parts follow, not only those reached: each beside it.
                    let parts: Vec<Id> = self.generator(generator).map(|g| g.outputs.iter().map(|o| o.part).collect()).unwrap_or_default();
                    let mut made: Vec<EntityPath> = self
                        .context_of(&p.occurrences)
                        .and_then(|c| self.module(c))
                        .map(|m| {
                            m.occurrences()
                                .iter()
                                .filter(|o| parts.contains(&o.component))
                                .map(|o| EntityPath::new(p.occurrences.clone(), o.id))
                                .collect()
                        })
                        .unwrap_or_default();
                    if !made.contains(&p) {
                        made.push(p);
                    }
                    out.push(SourceStretched { generator, to_world, stretch: local, made });
                }
            }
        }
        Ok(out)
    }

    /// The sources of the generators of the parts made `made` (paths from the module `context`
    /// leads into, as after the stretch: its modules maybe made unique) stretched, each once, by
    /// the stretch the first of its parts saw; its parts then follow it.
    pub(crate) fn stretch_sources(&mut self, context: &[Id], made: &[(Vec<Id>, Stretch)], solver: &mut dyn Solver) -> Result<()> {
        let mut done: BTreeSet<Id> = BTreeSet::new();
        for (path, local) in made {
            let Some((&entity, inner)) = path.split_last() else { continue };
            let at: Vec<Id> = context.iter().chain(inner).copied().collect();
            let Ok(o) = self.resolve(&EntityPath::new(at, entity)) else { continue };
            let Some(generator) = self.generator_of(o.component).map(|(g, _)| g.id) else { continue };
            if !done.insert(generator) {
                continue;
            }
            self.on_source(generator, |d, id| d.stretch_part(id, local, solver))?;
        }
        Ok(())
    }

    /// `f` on the document, the source of the generator `generator` standing in it as a part of
    /// its own (its id the generator's) for the while, then given back.
    fn on_source<R>(&mut self, generator: Id, f: impl FnOnce(&mut Document, Id) -> Result<R>) -> Result<R> {
        let g = self.generator(generator).ok_or(Error::NotFound(generator))?;
        let standing = Component::standing(generator, g.name.clone(), ComponentKind::Part((*g.source).clone()));
        self.components.insert(generator, Arc::new(standing));
        let done = f(self, generator);
        let part = match self.components.remove(&generator).map(|c| Arc::unwrap_or_clone(c).kind) {
            Some(ComponentKind::Part(p)) => p,
            _ => return Err(Error::NotFound(generator)),
        };
        let r = done?;
        self.generator_mut(generator)?.source = Arc::new(part);
        Ok(r)
    }

    /// « Détacher »: the parts `parts`, made by generators, keep their shape as a body of their
    /// own; their generators no longer make them.
    pub(crate) fn detach(&mut self, parts: &[Id]) -> Result<Outcome> {
        if parts.is_empty() || parts.iter().any(|p| self.generator_of(*p).is_none()) {
            return Err(Error::Invalid(Refusal::NotGenerated));
        }
        for g in &mut self.generators {
            g.outputs.retain(|o| !parts.contains(&o.part));
        }
        self.generators.retain(|g| !g.outputs.is_empty());
        for &part in parts {
            let p = self.part_mut(part)?;
            for d in p.defs.iter_mut().filter(|d| d.source == BodySource::Generated) {
                d.source = BodySource::Local;
            }
        }
        Ok(Outcome::default())
    }

    /// The outputs whose part (or generator chained) is gone dropped, and the generators left
    /// with none: a generator lives while one of the parts it made does. Then the generated
    /// bodies no generator makes any more (an output part copied, pasted) become bodies of their
    /// own: what they are, frozen. Only the parts the operation changed or added (`before` the
    /// document it was applied to), and those it took from their generator, are looked at.
    pub(crate) fn settle_generated(&mut self, before: &Document) {
        // Until nothing goes: a generator gone takes the outputs chained to it.
        loop {
            let ids: BTreeSet<Id> = self.generators.iter().map(|g| g.id).collect();
            let (components, mut changed) = (&self.components, false);
            for g in &mut self.generators {
                let n = g.outputs.len();
                g.outputs.retain(|o| components.contains_key(&o.part) || ids.contains(&o.part));
                changed |= g.outputs.len() != n;
            }
            let n = self.generators.len();
            self.generators.retain(|g| !g.outputs.is_empty());
            if !changed && self.generators.len() == n {
                break;
            }
        }
        let made: BTreeSet<(Id, Id)> = self.generators.iter().flat_map(|g| g.outputs.iter().map(|o| (o.part, o.def))).collect();
        let left: BTreeSet<Id> =
            before.generators.iter().flat_map(|g| g.outputs.iter()).filter(|o| !made.contains(&(o.part, o.def))).map(|o| o.part).collect();
        let orphans: Vec<Id> = self
            .components
            .iter()
            .filter(|(id, c)| left.contains(id) || before.components.get(*id).is_none_or(|b| !Arc::ptr_eq(b, c)))
            .filter(|(id, c)| matches!(&c.kind, ComponentKind::Part(p) if p.defs.iter().any(|d| d.source == BodySource::Generated && !made.contains(&(**id, d.id)))))
            .map(|(id, _)| *id)
            .collect();
        for id in orphans {
            if let Ok(p) = self.part_mut(id) {
                for d in p.defs.iter_mut() {
                    if d.source == BodySource::Generated && !made.contains(&(id, d.id)) {
                        d.source = BodySource::Local;
                    }
                }
            }
        }
    }
}

/// An occurrence a split took: its module, its id, then what it placed, for which key, where.
type Taken = (Id, Id, Id, Option<OutputKey>, DAffine3);

/// A split tried for the key `key` of the generator `generator`, chained to the generator
/// `shared` its earlier key shares ([`Document::split_chained`]): what it made, the occurrences
/// it took, the key's placement `from` before; `equal`: the key found equal to the earlier one
/// after all (the second pass), placed so.
struct TriedSplit {
    generator: Id,
    key: OutputKey,
    shared: Id,
    from: DAffine3,
    equal: Option<DAffine3>,
    taken: Vec<Taken>,
    components: Vec<Id>,
    generators: Vec<Id>,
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
        let (b, d) = (&p.bodies[0], p.def_of(&p.bodies[0]));
        // A generated body's names are its generator's, given with its solid: not yet while an
        // operation records the job that remakes it, so read on its nature.
        if !d.is_composition() && !d.is_generated() && d.kept_faces.is_empty() {
            return SlabNames::Leaf { body: b.id.0, recipe: d.profile.as_ref().map(|f| f.primitive()) };
        }
        if !d.is_composition() && later {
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

/// The generated body's definition `def` of `defs` given `solid` and its names (held while that
/// solid is its), then the compositions holding it computed again, the innermost first: a round
/// over it found on its edges again (docs/decisions/0042-body-nodes-operators.md).
fn renew(defs: &mut [BodyDef], def: Id, solid: Arc<Solid>, faces: Option<FaceMap>, solver: &mut dyn Solver) -> Result<()> {
    let Some(d) = defs.iter_mut().find(|d| d.id == def) else { return Ok(()) };
    d.kept_faces_of = if faces.is_some() { skraft_kernel::names::fingerprint(solid.record()) } else { 0 };
    d.kept_faces = faces.unwrap_or_default();
    d.solid = solid;
    // The compositions holding it, those holding fewer first: the innermost.
    let mut holding: Vec<(usize, Id)> = defs
        .iter()
        .filter(|g| g.is_composition())
        .filter_map(|g| {
            let under = crate::document::used_defs(defs, g.children());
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

/// A frame whose Z is `normal` (a unit vector), at `origin`: its X and Y any square pair.
pub fn frame_across(origin: DVec3, normal: DVec3) -> DAffine3 {
    let z = normal.normalize();
    let x = z.any_orthonormal_vector();
    let y = z.cross(x);
    DAffine3::from_cols(x, y, z, origin)
}
