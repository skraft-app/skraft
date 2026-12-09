//! Generators (docs/decisions/0078-generators-parts-made-from-a-source.md): parts made from a
//! source part, kept with their parameters. A generator lies in a module, beside its links; it
//! names components, not occurrences: the source part, the parts it made and the generated body
//! of each, so a piece moved anywhere keeps its shape's link.

use std::collections::BTreeSet;
use std::sync::Arc;

use glam::{DAffine3, DVec3};
use serde::{Deserialize, Serialize};
use skraft_i18n::t;
use skraft_kernel::{Bound, Solid};

use crate::document::{
    Body, BodyDef, BodySource, Component, ComponentKind, Document, EntityPath, Id, Module, Occurrence, Part, Sign, numbered_name,
};
use crate::ops::{Outcome, Scope, Solver, is_rigid};
use crate::{Error, Refusal, Result};

/// Parts made from the part `source`, by `kind`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Generator {
    pub id: Id,
    /// The part they are made from: it leaves the parts list.
    pub source: Id,
    pub kind: GeneratorKind,
    /// The parts made, each by its key.
    pub outputs: Vec<GeneratorOutput>,
}

/// One part a generator made: what of the source it is (`key`), and its generated body's
/// definition, whose solid is that part of the source as last computed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneratorOutput {
    pub key: u32,
    pub part: Id,
    pub def: Id,
}

/// What a generator makes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GeneratorKind {
    /// « Trancher »: the slabs between planes across the source.
    Slice(Slice),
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
    pub fn keys(&self) -> Vec<u32> {
        match self {
            GeneratorKind::Slice(s) => s.kept().collect(),
        }
    }

    /// Refused when its parameters are not well formed.
    pub(crate) fn check(&self) -> Result<()> {
        match self {
            GeneratorKind::Slice(s) => s.check(),
        }
    }

    /// The name of the module it makes, numbered (« Tranchage#1 »).
    fn module_name(&self) -> String {
        match self {
            GeneratorKind::Slice(_) => t!("generator.slice_name"),
        }
    }

    /// What of `source` (the source part's shape) the part `key` is.
    fn solid(&self, key: u32, source: &Arc<Solid>, solver: &mut dyn Solver) -> Result<Arc<Solid>> {
        match self {
            GeneratorKind::Slice(s) => {
                let (lower, upper) = s.bounds(key);
                solver.slab(source, &s.frame, lower, upper)
            }
        }
    }
}

impl Document {
    /// Every generator, with the module holding it.
    pub fn generators(&self) -> impl Iterator<Item = (Id, &Generator)> {
        self.components
            .iter()
            .filter_map(|(id, c)| match &c.kind {
                ComponentKind::Module(m) if !m.generators().is_empty() => Some(m.generators().iter().map(move |g| (*id, g))),
                _ => None,
            })
            .flatten()
    }

    /// The generator that made `part`, and which of its outputs it is.
    pub fn generator_of(&self, part: Id) -> Option<(&Generator, GeneratorOutput)> {
        self.generators().find_map(|(_, g)| g.outputs.iter().find(|o| o.part == part).map(|o| (g, *o)))
    }

    /// Is `part` the source of a generator: out of the parts list?
    pub fn is_generator_source(&self, part: Id) -> bool {
        self.generators().any(|(_, g)| g.source == part)
    }

    /// The parts generators made after an operation (`before` the document it was applied
    /// to): those of a generator new or changed, or whose source's shape changed — the sources
    /// first, so a part made from a part made follows (docs/decisions/0078-generators-parts-made-from-a-source.md).
    /// Decided on the solids' identities only: the job is recorded with stand-ins.
    pub(crate) fn update_generators(&mut self, before: &Document, solver: &mut dyn Solver) -> Result<()> {
        let mut todo: Vec<Generator> = self.generators().map(|(_, g)| g.clone()).collect();
        if todo.is_empty() {
            return Ok(());
        }
        let shape_of = |d: &Document, part: Id| d.part(part).ok().map(|p| p.shape().clone());
        let mut reshaped: BTreeSet<Id> = BTreeSet::new();
        // The sources first: a generator waits while its source is a part still to make.
        while !todo.is_empty() {
            let pending: BTreeSet<Id> = todo.iter().flat_map(|g| g.outputs.iter().map(|o| o.part)).collect();
            let Some(at) = todo.iter().position(|g| !pending.contains(&g.source)).or((!todo.is_empty()).then_some(0)) else { break };
            let g = todo.remove(at);
            let was = before.generators().find(|(_, w)| w.id == g.id).map(|(_, w)| w.clone());
            let source = shape_of(self, g.source).ok_or(Error::NotFound(g.source))?;
            let moved = reshaped.contains(&g.source) || shape_of(before, g.source).is_none_or(|s| !Arc::ptr_eq(&s, &source));
            if was.as_ref() == Some(&g) && !moved {
                continue;
            }
            for o in &g.outputs {
                // A part made new or changed by this operation, or whose source changed.
                let fresh = was.as_ref().is_none_or(|w| !w.outputs.contains(o) || w.kind != g.kind);
                if !fresh && !moved {
                    continue;
                }
                let Ok(p) = self.part(o.part) else { continue };
                if p.def(o.def).is_none() {
                    continue;
                }
                let solid = g.kind.solid(o.key, &source, solver)?;
                let p = self.part_mut(o.part)?;
                if let Some(d) = p.defs.iter_mut().find(|d| d.id == o.def) {
                    d.solid = solid;
                }
                self.recompute(o.part, None, solver)?;
                reshaped.insert(o.part);
            }
        }
        Ok(())
    }

    /// A generator made on each part `targets` leads to, of its kind (its parameters in that
    /// part's axes, docs/decisions/0078-generators-parts-made-from-a-source.md): the part becomes
    /// a module of what it is (« Tranchage#1 ») holding the part, hidden, as its source, and the
    /// parts it makes. Only that occurrence with [`Scope::This`]; with [`Scope::All`], every
    /// occurrence of the part.
    pub(crate) fn generate(&mut self, targets: &[(EntityPath, GeneratorKind)], scope: Scope) -> Result<Outcome> {
        if targets.is_empty() {
            return Err(Error::Invalid(Refusal::BadGenerator));
        }
        let mut created = Vec::new();
        for (path, kind) in targets {
            kind.check()?;
            self.resolve_part(path)?;
            if scope == Scope::This {
                self.separate(path)?;
            }
            let (part, _, _) = self.resolve_part(path)?;
            if self.is_generator_source(part) {
                return Err(Error::Invalid(Refusal::BadGenerator));
            }
            let module = self.generated_module(part, kind)?;
            // The occurrences of the part that become the module's: this one, or all of them.
            let holder = |d: &Document, path: &EntityPath| -> Result<Id> {
                let mut at = d.root;
                for &i in &path.occurrences {
                    at = d.module(at)?.occurrence(i).ok_or(Error::NotFound(i))?.component;
                }
                Ok(at)
            };
            let replaced: Vec<(Id, Id)> = match scope {
                Scope::This => vec![(holder(self, path)?, path.entity)],
                Scope::All => self
                    .components
                    .iter()
                    .filter(|(id, _)| **id != module)
                    .filter_map(|(id, c)| match &c.kind {
                        ComponentKind::Module(m) => {
                            Some(m.occurrences().iter().filter(|o| o.component == part).map(|o| (*id, o.id)).collect::<Vec<_>>())
                        }
                        ComponentKind::Part(_) => None,
                    })
                    .flatten()
                    .collect(),
            };
            for (at, occurrence) in &replaced {
                if let Some(o) = self.module_mut(*at)?.occurrence_mut(*occurrence) {
                    o.component = module;
                }
            }
            // Links through these occurrences now go through the module, to its source.
            let source = self.module(module)?.occurrences()[0].id;
            self.links_into_module(&replaced, source);
            created.push(path.entity);
        }
        Ok(Outcome { created, ..Outcome::default() })
    }

    /// The module made for the generator of kind `kind` on the part `part`: the part, hidden,
    /// then a part per key — its generated body still empty, made by
    /// [`Document::update_generators`]. The module is named after what it is (« Tranchage#1 »),
    /// the part keeps its name, the parts made are numbered after it (« Plateau#1 »,
    /// « Plateau#2 », automatic for a part named so).
    fn generated_module(&mut self, part: Id, kind: &GeneratorKind) -> Result<Id> {
        let base = crate::name_base(&self.component(part)?.name).to_owned();
        let mut occurrences = vec![Occurrence { hidden: true, ..self.placed(part) }];
        let mut outputs = Vec::new();
        for key in kind.keys() {
            let out = self.new_output(part, &base, key)?;
            occurrences.push(self.placed(out.part));
            outputs.push(out);
        }
        let generator = Generator { id: self.fresh_id(), source: part, kind: kind.clone(), outputs };
        let mut m = Module::new(occurrences);
        m.generators_mut().push(generator);
        Ok(self.insert_component(&kind.module_name(), false, ComponentKind::Module(m)))
    }

    /// A part made for the slab `key` of `source`, named `base#n` (the first free; automatic when
    /// the source's name is), its generated body still empty.
    fn new_output(&mut self, source: Id, base: &str, key: u32) -> Result<GeneratorOutput> {
        let (def, body) = (self.fresh_id(), self.fresh_id());
        let generated = BodyDef { source: BodySource::Generated, ..BodyDef::new(def, Arc::new(Solid::empty())) };
        let piece = Part::of_body(generated, Body::new(body, def, Sign::Positive, DAffine3::IDENTITY));
        let name = numbered_name(base, 1, |n| self.components.values().any(|c| c.name == n));
        let named = self.component(source)?.named;
        let part = self.piece_of(source, &name, named, piece)?;
        Ok(GeneratorOutput { key, part, def })
    }

    /// A generator changed (« Modifier le tranchage »): the generator `generator` of the module
    /// `module` makes its parts by `kind` now, of its own kind
    /// (docs/decisions/0078-generators-parts-made-from-a-source.md). A part whose key is still
    /// there keeps its part — its machinings, its rounds, its name —; one new is a part placed in
    /// the module where the source is; one gone leaves the module.
    pub(crate) fn set_generator(&mut self, module: Id, generator: Id, kind: &GeneratorKind) -> Result<Outcome> {
        kind.check()?;
        let m = self.module(module)?;
        let g = m.generators().iter().find(|g| g.id == generator).ok_or(Error::NotFound(generator))?.clone();
        if std::mem::discriminant(&g.kind) != std::mem::discriminant(kind) {
            return Err(Error::Invalid(Refusal::BadGenerator));
        }
        let at = m.occurrences().iter().find(|o| o.component == g.source).map_or(DAffine3::IDENTITY, |o| o.transform);
        let base = crate::name_base(&self.component(g.source)?.name).to_owned();
        let keys = kind.keys();
        let gone: Vec<Id> = g.outputs.iter().filter(|o| !keys.contains(&o.key)).map(|o| o.part).collect();
        let mut outputs: Vec<GeneratorOutput> = g.outputs.iter().filter(|o| keys.contains(&o.key)).copied().collect();
        let mut created = Vec::new();
        for key in keys.iter().filter(|k| !g.outputs.iter().any(|o| o.key == **k)) {
            let out = self.new_output(g.source, &base, *key)?;
            let o = Occurrence { transform: at, ..self.placed(out.part) };
            created.push(o.id);
            self.module_mut(module)?.occurrences_mut().push(o);
            outputs.push(out);
        }
        outputs.sort_by_key(|o| o.key);
        let m = self.module_mut(module)?;
        m.occurrences_mut().retain(|o| !gone.contains(&o.component));
        if let Some(g) = m.generators_mut().iter_mut().find(|g| g.id == generator) {
            g.kind = kind.clone();
            g.outputs = outputs;
        }
        Ok(Outcome { created, ..Outcome::default() })
    }

    /// An occurrence of `component` at the identity, of a fresh id.
    fn placed(&mut self, component: Id) -> Occurrence {
        Occurrence {
            id: self.fresh_id(),
            name: String::new(),
            component,
            transform: DAffine3::IDENTITY,
            hidden: false,
            props: Default::default(),
        }
    }

    /// A part named `name` of the content `piece`, with what `part` is besides its bodies:
    /// its material, its finish, its properties, its source.
    fn piece_of(&mut self, part: Id, name: &str, named: bool, piece: Part) -> Result<Id> {
        let src: Component = self.component(part)?.clone();
        let (material, finish) = match &src.kind {
            ComponentKind::Part(p) => (p.material, p.finish),
            ComponentKind::Module(_) => (None, None),
        };
        let piece = Part { material, finish, ..piece };
        let id = self.insert_component(name, named, ComponentKind::Part(piece));
        let c = self.component_mut(id)?;
        (c.props, c.source, c.description, c.url) = (src.props, src.source, src.description, src.url);
        Ok(id)
    }

    /// Does `component` hold a part a generator made, at any depth? A stretch does not reach
    /// one: it follows its source.
    pub(crate) fn holds_generated(&self, component: Id, depth: usize) -> bool {
        if depth > crate::MAX_DEPTH {
            return false;
        }
        match self.component(component).map(|c| &c.kind) {
            Ok(ComponentKind::Part(p)) => p.defs.iter().any(|d| d.source == BodySource::Generated),
            Ok(ComponentKind::Module(m)) => m.occurrences().iter().any(|o| self.holds_generated(o.component, depth + 1)),
            Err(_) => false,
        }
    }

    /// « Détacher »: the parts `parts`, made by generators, keep their shape as a body of their
    /// own; their generators no longer make them.
    pub(crate) fn detach(&mut self, parts: &[Id]) -> Result<Outcome> {
        if parts.is_empty() || parts.iter().any(|p| self.generator_of(*p).is_none()) {
            return Err(Error::Invalid(Refusal::NotGenerated));
        }
        let holders: Vec<Id> = self.generators().map(|(m, _)| m).collect::<BTreeSet<_>>().into_iter().collect();
        for m in holders {
            let module = self.module_mut(m)?;
            for g in module.generators_mut() {
                g.outputs.retain(|o| !parts.contains(&o.part));
            }
        }
        for &part in parts {
            let p = self.part_mut(part)?;
            for d in p.defs.iter_mut().filter(|d| d.source == BodySource::Generated) {
                d.source = BodySource::Local;
            }
        }
        Ok(Outcome::default())
    }

    /// The generated bodies no generator makes any more (an output part copied, a generator's
    /// module gone) become bodies of their own: what they are, frozen. Only the parts the
    /// operation changed or added (`before` the document it was applied to), and those it took
    /// from their generator, are looked at.
    pub(crate) fn settle_generated(&mut self, before: &Document) {
        let made: BTreeSet<(Id, Id)> = self.generators().flat_map(|(_, g)| g.outputs.iter().map(|o| (o.part, o.def))).collect();
        let left: BTreeSet<Id> =
            before.generators().flat_map(|(_, g)| g.outputs.iter()).filter(|o| !made.contains(&(o.part, o.def))).map(|o| o.part).collect();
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

/// A frame whose Z is `normal` (a unit vector), at `origin`: its X and Y any square pair.
pub fn frame_across(origin: DVec3, normal: DVec3) -> DAffine3 {
    let z = normal.normalize();
    let x = z.any_orthonormal_vector();
    let y = z.cross(x);
    DAffine3::from_cols(x, y, z, origin)
}
