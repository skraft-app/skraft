//! Components (docs/model/data-model.md): what they are, where they come from, how they stretch,
//! the guides they hold; the document's made, copied, named, counted, purged, and grafted from
//! another document.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use glam::{DAffine3, DVec3};
use serde::{Deserialize, Serialize};

use crate::props::Props;
use crate::{Error, FastMap, FastSet, Operation, Result};

use super::{Document, Id, MAX_DEPTH, Module, Occurrence, Part, name_base, numbered_name};

/// A shared, named definition: a part or a module (docs/model/data-model.md).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Component {
    pub id: Id,
    pub name: String,
    /// Named by the user (else its name is automatic, docs/model/bodies.md#automatic-names). Named
    /// or not, a component stays when unused, in the library's « Inutilisés », until purged
    /// (docs/ui/components-library.md).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub named: bool,
    pub kind: ComponentKind,
    /// Construction guides, in the component's axes (docs/tools/tape-measure.md).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guides: Vec<Guide>,
    /// How it is stretched: its cutters and locked axes (docs/tools/stretch.md).
    #[serde(default, skip_serializing_if = "Behavior::is_default")]
    pub behavior: Behavior,
    /// Its typed properties (docs/model/properties.md).
    #[serde(default, skip_serializing_if = "Props::is_empty")]
    pub props: Props,
    /// Where it comes from: made, bought or there already (docs/ui/parts-list.md#rows).
    #[serde(default, skip_serializing_if = "Source::is_made")]
    pub source: Source,
    /// What it is, in the user's words, and where it comes from (a supplier's page): optional,
    /// empty when not given (OpenCutList's part description and URL,
    /// docs/decisions/0069-resource-editors-in-modal-boxes.md).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub url: String,
    /// Its mirror image is the same part: the parts list does not tell its mirrored occurrences
    /// apart (OpenCutList's `symmetrical`, docs/ui/parts-list.md#rows).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub symmetric: bool,
}

/// Where a component comes from
/// (docs/decisions/0057-materials-on-the-definition-typed-sources.md): what the parts list
/// counts of it. The model itself has none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// Made in the workshop: a part is a row of the parts list, a module is gone through.
    #[default]
    Made,
    /// Bought (hardware, an appliance): one row, part or module, not gone through.
    Bought,
    /// There already (a wall, a fridge), drawn to work around it: no row, not gone through.
    Existing,
}

impl Source {
    pub const ALL: [Source; 3] = [Source::Made, Source::Bought, Source::Existing];

    pub fn is_made(&self) -> bool {
        *self == Source::Made
    }
}

/// How a component behaves when stretched (docs/tools/stretch.md, after SketchUp's
/// `Behavior`): the axes it never stretches along, and where its cutters stand. Both follow
/// the component: its copies keep them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Behavior {
    /// The axes (its own) it never stretches along.
    #[serde(default, skip_serializing_if = "StretchMask::is_empty")]
    pub no_stretch: StretchMask,
    /// The cutters along each of its axes, as increasing ratios of its box in ]0, 1[; none:
    /// one in the middle. A locked axis has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cutters: Option<[Vec<f64>; 3]>,
}

impl Behavior {
    pub fn is_default(&self) -> bool {
        *self == Behavior::default()
    }

    /// A known mask, and cutters finite, inside ]0, 1[ and increasing.
    pub fn is_valid(&self) -> bool {
        let increasing = |r: &Vec<f64>| r.iter().all(|x| x.is_finite() && *x > 0.0 && *x < 1.0) && r.windows(2).all(|w| w[0] < w[1]);
        self.no_stretch.0 <= StretchMask::ALL && self.cutters.as_ref().is_none_or(|c| c.iter().all(increasing))
    }

    /// The same, the cutters of its locked axes dropped (the mask is the one truth).
    pub fn normalized(mut self) -> Behavior {
        if let Some(c) = &mut self.cutters {
            for (k, r) in c.iter_mut().enumerate() {
                if self.no_stretch.locks(k) {
                    r.clear();
                }
            }
        }
        self
    }
}

/// The axes a component never stretches along, in its own axes: SketchUp's `no_scale_mask`
/// bits — X 1, Y 2, Z 4; the planes' and the uniform scale's (8 to 64) kept, unused (there is
/// no scaling: stretching is ours).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct StretchMask(pub u8);

impl StretchMask {
    /// Every bit SketchUp knows.
    pub const ALL: u8 = 0b111_1111;

    pub fn is_empty(&self) -> bool {
        self.0 & 0b111 == 0
    }

    /// Is the axis `k` (0 X, 1 Y, 2 Z) locked?
    pub fn locks(self, k: usize) -> bool {
        k < 3 && self.0 & (1 << k) != 0
    }

    /// The same, the axis `k` locked or not.
    pub fn with(self, k: usize, locked: bool) -> StretchMask {
        if locked { StretchMask(self.0 | (1 << k)) } else { StretchMask(self.0 & !(1 << k)) }
    }

    /// Does it lock a stretch along `axis` (unit, in the component's axes)? As soon as the
    /// axis has a component along a locked one.
    pub fn locks_along(self, axis: DVec3) -> bool {
        (0..3).any(|k| self.locks(k) && axis[k].abs() > 1e-9)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentKind {
    Part(Part),
    Module(Module),
}

impl Component {
    /// A component of nothing but `kind`, named `name`, under the id `id`: what stands for
    /// something else while an operation runs (a generator's source computed as a part,
    /// docs/decisions/0078-generators-parts-made-from-a-source.md).
    pub(crate) fn standing(id: Id, name: String, kind: ComponentKind) -> Component {
        Component {
            id,
            name,
            named: true,
            kind,
            guides: Vec::new(),
            behavior: Behavior::default(),
            props: Props::default(),
            source: Source::Made,
            description: String::new(),
            url: String::new(),
            symmetric: false,
        }
    }

    pub fn as_part(&self) -> Option<&Part> {
        match &self.kind {
            ComponentKind::Part(p) => Some(p),
            ComponentKind::Module(_) => None,
        }
    }

    pub fn as_module(&self) -> Option<&Module> {
        match &self.kind {
            ComponentKind::Module(a) => Some(a),
            ComponentKind::Part(_) => None,
        }
    }

    pub fn is_part(&self) -> bool {
        self.as_part().is_some()
    }

    pub fn guide(&self, id: Id) -> Option<&Guide> {
        self.guides.iter().find(|g| g.id == id)
    }
}

/// A construction guide of a component (docs/tools/tape-measure.md): drawn and inferred, never cut.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Guide {
    pub id: Id,
    pub shape: GuideShape,
    /// Its typed properties (docs/model/properties.md).
    #[serde(default, skip_serializing_if = "Props::is_empty")]
    pub props: Props,
}

impl Guide {
    /// A copy of it, `id`, its shape moved by `t`: its properties go along.
    pub fn moved(&self, id: Id, t: &DAffine3) -> Guide {
        Guide { id, shape: self.shape.transformed(t), props: self.props.clone() }
    }
}

/// A guide's geometry, in its component's axes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuideShape {
    /// The infinite line through `origin` along `dir` (unit).
    Line { origin: DVec3, dir: DVec3 },
    /// The whole circle of `radius` about `center`, in the plane of `normal` (unit).
    Circle { center: DVec3, normal: DVec3, radius: f64 },
    /// A point.
    Point { at: DVec3 },
}

impl GuideShape {
    /// The shape moved by the rigid `t`, its directions kept unit.
    pub fn transformed(&self, t: &DAffine3) -> GuideShape {
        match *self {
            GuideShape::Line { origin, dir } => {
                GuideShape::Line { origin: t.transform_point3(origin), dir: t.transform_vector3(dir).normalize_or_zero() }
            }
            GuideShape::Circle { center, normal, radius } => {
                GuideShape::Circle { center: t.transform_point3(center), normal: t.transform_vector3(normal).normalize_or_zero(), radius }
            }
            GuideShape::Point { at } => GuideShape::Point { at: t.transform_point3(at) },
        }
    }

    /// Finite values, unit directions, a positive radius.
    pub fn is_valid(&self) -> bool {
        let unit = |v: DVec3| v.is_finite() && (v.length() - 1.0).abs() < 1e-6;
        match *self {
            GuideShape::Line { origin, dir } => origin.is_finite() && unit(dir),
            GuideShape::Circle { center, normal, radius } => center.is_finite() && unit(normal) && radius.is_finite() && radius > 0.0,
            GuideShape::Point { at } => at.is_finite(),
        }
    }
}

impl Document {
    /// The operation taking away the occurrences of the empty modules (docs/model/data-model.md#components-parts-and-modules):
    /// a module is empty with neither occurrences nor guides, or when it holds only empty
    /// ones — a module emptied empties its parent in turn. The root and `keep` (the active
    /// context, kept while it is edited) are never. One `Delete` per module holding some,
    /// in one batch; none when there are none placed.
    pub fn dropping_empty_modules(&self, keep: Id) -> Option<Operation> {
        let modules: Vec<(&Component, &Module)> = self.components.values().filter_map(|c| c.as_module().map(|a| (&**c, a))).collect();
        let empty = self.empty_modules(keep);
        if empty.is_empty() {
            return None;
        }
        let deletes: Vec<Operation> = modules
            .iter()
            .filter(|(c, _)| !empty.contains(&c.id))
            .filter_map(|(c, a)| {
                let entities: Vec<Id> = a.occurrences().iter().filter(|o| empty.contains(&o.component)).map(|o| o.id).collect();
                (!entities.is_empty()).then_some(Operation::Delete { context: c.id, entities })
            })
            .collect();
        (!deletes.is_empty()).then_some(Operation::Batch(deletes))
    }

    /// The empty modules (docs/model/data-model.md#components-parts-and-modules): with neither
    /// occurrences nor guides, or holding only empty ones; never the root nor `keep`.
    fn empty_modules(&self, keep: Id) -> BTreeSet<Id> {
        let modules: Vec<(&Component, &Module)> = self.components.values().filter_map(|c| c.as_module().map(|a| (&**c, a))).collect();
        let mut empty: BTreeSet<Id> = BTreeSet::new();
        // Up the tree, until no module more is found empty.
        loop {
            let before = empty.len();
            for (c, a) in &modules {
                if c.id != self.root
                    && c.id != keep
                    && !empty.contains(&c.id)
                    && c.guides.is_empty()
                    && a.occurrences().iter().all(|o| empty.contains(&o.component))
                {
                    empty.insert(c.id);
                }
            }
            if empty.len() == before {
                break;
            }
        }
        empty
    }

    /// Drops the empty modules placed nowhere (an empty module holds nothing to keep:
    /// docs/model/data-model.md#components-parts-and-modules), and so on up: one dropped may leave its
    /// parent unused. Any other component stays when unused, until purged
    /// ([`Operation::PurgeUnused`], docs/ui/components-library.md).
    pub(crate) fn drop_unused_empty_modules(&mut self) {
        loop {
            let used: FastSet<Id> =
                self.components.values().filter_map(|c| c.as_module()).flat_map(|a| a.occurrences.iter().map(|o| o.component)).collect();
            let gone: Vec<Id> = self.empty_modules(self.root).into_iter().filter(|id| !used.contains(id)).collect();
            if gone.is_empty() {
                return;
            }
            for id in gone {
                self.components.remove(&id);
            }
        }
    }

    /// How many occurrences of `component` there are, in all modules (not multiplied by
    /// the occurrences of those modules).
    pub fn occurrence_count(&self, component: Id) -> usize {
        self.components.values().filter_map(|c| c.as_module()).flat_map(|a| &a.occurrences).filter(|o| o.component == component).count()
    }

    /// How many times each component is in the model: its occurrences at any depth under the
    /// root, a module's multiplying those below it (the cut list's count,
    /// docs/ui/components-library.md#the-card); the root counts 1. A component placed nowhere
    /// under the root is absent (in no module, or only in modules themselves absent).
    pub fn counts_in_model(&self) -> FastMap<Id, u64> {
        // The components reached from the root, each after every module holding it (reverse
        // post-order of a depth-first walk: the graph has no cycle).
        fn walk(doc: &Document, c: Id, seen: &mut FastSet<Id>, order: &mut Vec<Id>) {
            if !seen.insert(c) {
                return;
            }
            if let Ok(a) = doc.module(c) {
                for o in a.occurrences() {
                    walk(doc, o.component, seen, order);
                }
            }
            order.push(c);
        }
        let mut seen = FastSet::default();
        let mut order = Vec::new();
        walk(self, self.root, &mut seen, &mut order);
        let mut counts: FastMap<Id, u64> = FastMap::default();
        counts.insert(self.root, 1);
        for &c in order.iter().rev() {
            let n = counts.get(&c).copied().unwrap_or(0);
            if let Ok(a) = self.module(c) {
                for o in a.occurrences() {
                    let k = counts.entry(o.component).or_insert(0);
                    *k = k.saturating_add(n);
                }
            }
        }
        counts
    }

    /// Does `component` contain an occurrence of `target`, at any depth (or is it `target`)?
    pub fn contains_component(&self, component: Id, target: Id) -> bool {
        fn go(doc: &Document, c: Id, target: Id, depth: usize) -> bool {
            if c == target {
                return true;
            }
            if depth > MAX_DEPTH {
                return true; // treat a runaway as a cycle
            }
            doc.module(c).is_ok_and(|a| a.occurrences.iter().any(|o| go(doc, o.component, target, depth + 1)))
        }
        go(self, component, target, 0)
    }

    // --- mutation helpers, for operations ---------------------------------------------------

    /// Adds a component, under a name no other component has ([`Document::unique_name`]).
    pub(crate) fn insert_component(&mut self, base: &str, named: bool, kind: ComponentKind) -> Id {
        let id = self.fresh_id();
        let name = self.unique_name(base, named);
        self.components.insert(
            id,
            Arc::new(Component {
                id,
                name,
                named,
                kind,
                guides: Vec::new(),
                behavior: Behavior::default(),
                props: Props::default(),
                source: Source::Made,
                description: String::new(),
                url: String::new(),
                symmetric: false,
            }),
        );
        id
    }

    /// Adds a copy of the component `src` (its recipe or its occurrences, its guides — ids
    /// kept —, its behavior and its properties), under a name of its own.
    pub(crate) fn copy_component(&mut self, src: Id) -> Result<Id> {
        let src = self.component(src)?.clone();
        let copy = self.insert_component(&src.name, src.named, src.kind);
        let c = self.component_mut(copy)?;
        (c.guides, c.behavior, c.props, c.source) = (src.guides, src.behavior, src.props, src.source);
        (c.description, c.url) = (src.description, src.url);
        Ok(copy)
    }

    /// A name not used by another component, from `base` (its number dropped: a copy of
    /// « Caisson#2 » is « Caisson#3 »): given by the user (`named`), `base` if free, else
    /// `base#2`, `base#3`, …; automatic, always numbered from `base#1`, as SketchUp's (docs/model/data-model.md).
    pub(crate) fn unique_name(&self, base: &str, named: bool) -> String {
        let taken = |n: &str| self.components.values().any(|c| c.name == n);
        if named && !taken(base) {
            return base.to_owned();
        }
        // « Caisson » taken: « Caisson#2 »; « Caisson#2 »: the first number free.
        let numbered = name_base(base);
        numbered_name(numbered, if named && numbered == base { 2 } else { 1 }, taken)
    }

    /// Settles the automatic names of the body definitions ([`Part::settle_names`]) of the
    /// parts and generators' sources changed since `before` (all of them without it: a document
    /// read or imported), then those of the generated bodies, their generator's
    /// ([`Document::settle_generated_names`]).
    pub(crate) fn settle_names(&mut self, before: Option<&Document>) {
        self.settle_generated_names();
        // A body made through « Éditer la pièce source » lands in the source (`apply_in_source`).
        for g in &mut self.generators {
            let changed =
                before.is_none_or(|b| b.generators.iter().find(|x| x.id == g.id).is_none_or(|x| !Arc::ptr_eq(&x.source, &g.source)));
            if changed && !g.source.names_settled() {
                Arc::make_mut(&mut g.source).settle_names();
            }
        }
        let parts: Vec<Id> = self
            .components
            .iter()
            .filter(|(id, c)| {
                before.is_none_or(|b| b.components.get(*id).is_none_or(|b| !Arc::ptr_eq(b, c)))
                    && matches!(&c.kind, ComponentKind::Part(p) if !p.names_settled())
            })
            .map(|(id, _)| *id)
            .collect();
        for id in parts {
            if let Some(ComponentKind::Part(p)) = self.components.get_mut(&id).map(|c| &mut Arc::make_mut(c).kind) {
                p.settle_names();
            }
        }
    }

    /// Names each generated body the user did not name after what its generator makes
    /// (`GeneratorKind::body_name`, « Tranche »): in the part made, or, chained, in the source of
    /// the generator that consumed it (docs/model/generators.md#the-parts-made).
    fn settle_generated_names(&mut self) {
        let mut renamed: Vec<(Id, Id, String)> = Vec::new();
        for g in &self.generators {
            let name = g.kind.body_name();
            for out in &g.outputs {
                let def = match self.components.get(&out.part).map(|c| &c.kind) {
                    Some(ComponentKind::Part(p)) => p.def(out.def),
                    _ => self.generator(out.part).and_then(|c| c.source.def(out.def)),
                };
                if def.is_some_and(|d| !d.named && d.name != name) {
                    renamed.push((out.part, out.def, name.clone()));
                }
            }
        }
        for (holder, def, name) in renamed {
            let part = match self.components.get_mut(&holder) {
                Some(c) => match &mut Arc::make_mut(c).kind {
                    ComponentKind::Part(p) => p,
                    _ => continue,
                },
                None => match self.generators.iter_mut().find(|g| g.id == holder) {
                    Some(g) => Arc::make_mut(&mut g.source),
                    None => continue,
                },
            };
            if let Some(d) = part.defs.iter_mut().find(|d| d.id == def) {
                d.name = name;
            }
        }
    }

    /// Drops the components no occurrence uses that the user did not name (docs/model/data-model.md), and so on
    /// down: an unnamed module dropped may leave its parts unused.
    pub(crate) fn purge(&mut self) {
        loop {
            let mut used = crate::FastSet::default();
            for c in self.components.values() {
                if let ComponentKind::Module(a) = &c.kind {
                    used.extend(a.occurrences.iter().map(|o| o.component));
                }
            }
            let unused: Vec<Id> =
                self.components.values().filter(|c| c.id != self.root && !c.named && !used.contains(&c.id)).map(|c| c.id).collect();
            if unused.is_empty() {
                return;
            }
            for id in unused {
                self.components.remove(&id);
            }
        }
    }

    /// Copies the components and materials of `fragment` (another document) into this one,
    /// every id drawn afresh, names made unique; a material equal to one already here (same
    /// name and colour) is that one. Returns the fragment root's occurrences, renumbered too,
    /// for the caller to place.
    ///
    /// With `reuse` (the fragment was copied from this document, whose ids still name the same
    /// things, docs/tools/copy-paste.md), the components and materials still here are used as they are; only
    /// the others are copied.
    pub(crate) fn graft(&mut self, fragment: &Document, reuse: bool) -> Result<(Vec<Occurrence>, BTreeMap<String, String>)> {
        // Its properties' definitions taken in, its keys renamed where they would contradict
        // ours (docs/model/properties.md).
        let renamed = self.adopt_prop_defs(&fragment.prop_defs, fragment.each_props());
        let owned;
        let fragment = match renamed.is_empty() {
            true => fragment,
            false => {
                owned = fragment.with_props_renamed(&renamed);
                &owned
            }
        };
        // Decided before anything is added: a fresh id may be one of the fragment's.
        let here: crate::FastSet<Id> = if reuse {
            fragment.materials.keys().filter(|id| self.materials.contains_key(id)).copied().collect()
        } else {
            crate::FastSet::default()
        };
        // The images first: the same id, the same bytes.
        for (id, a) in &fragment.assets {
            self.assets.entry(id.clone()).or_insert_with(|| a.clone());
        }
        let mut materials: HashMap<Id, Id> = HashMap::new();
        let mut added = Vec::new();
        for (id, m) in fragment.materials.iter() {
            let same = if here.contains(id) { Some(*id) } else { self.materials.iter().find(|(_, here)| *here == m).map(|(k, _)| *k) };
            let to = match same {
                Some(k) => k,
                None => {
                    let k = self.fresh_id();
                    self.materials.insert(k, m.clone());
                    added.push(k);
                    k
                }
            };
            materials.insert(*id, to);
        }
        // The sequences added lay the coats as they came in.
        for k in added {
            if let Some(coats) = self.materials.get_mut(&k).and_then(|m| m.coats_mut()) {
                *coats = coats.iter().filter_map(|c| materials.get(c).copied()).collect();
            }
        }
        // Decided before anything is added: a fresh id may be one of the fragment's.
        let kept: crate::FastSet<Id> = if reuse {
            fragment
                .components
                .keys()
                .filter(|id| **id != fragment.root && **id != self.root && self.components.contains_key(id))
                .copied()
                .collect()
        } else {
            crate::FastSet::default()
        };
        let components: HashMap<Id, Id> = fragment
            .components
            .keys()
            .filter(|id| **id != fragment.root)
            .map(|id| (*id, if kept.contains(id) { *id } else { self.fresh_id() }))
            .collect();
        let occurrences = |doc: &mut Document, list: &[Occurrence]| -> Result<Vec<Occurrence>> {
            list.iter()
                .map(|o| {
                    let component = *components.get(&o.component).ok_or(Error::NotFound(o.component))?;
                    Ok(Occurrence {
                        key: None,
                        id: doc.fresh_id(),
                        name: o.name.clone(),
                        props: o.props.clone(),
                        component,
                        transform: o.transform,
                        hidden: o.hidden,
                    })
                })
                .collect()
        };
        // In the fragment's order: ids and names come out the same each time.
        for (old, c) in fragment.components.iter().filter(|(id, _)| **id != fragment.root && !kept.contains(*id)) {
            let new = &components[old];
            let kind = match &c.kind {
                ComponentKind::Module(a) => ComponentKind::Module(Module::new(occurrences(self, &a.occurrences)?)),
                ComponentKind::Part(p) => {
                    let mut p = p.clone();
                    // Its body definitions' ids drawn afresh too: the fragment's may be past
                    // this document's counter, or taken by the ids drawn for its bodies.
                    let defs: HashMap<Id, Id> = p.defs.iter().map(|d| (d.id, self.fresh_id())).collect();
                    for d in &mut p.defs {
                        d.id = defs[&d.id];
                        if let Some(g) = &mut d.composition {
                            g.children.iter_mut().for_each(|b| b.def = defs.get(&b.def).copied().unwrap_or(b.def));
                        }
                    }
                    let mut bodies: HashMap<Id, Id> = HashMap::new();
                    for b in &mut p.bodies {
                        let id = self.fresh_id();
                        bodies.insert(b.id, id);
                        b.id = id;
                        b.def = defs.get(&b.def).copied().unwrap_or(b.def);
                    }
                    p.failed = p.failed.iter().filter_map(|id| bodies.get(id).copied()).collect();
                    // Its compositions' children too, and the names their nodes and face maps give
                    // with them ([`Document::renamed_children_map`]).
                    let mut children: Vec<(Id, Vec<(Id, Id)>)> = Vec::new();
                    for d in &mut p.defs {
                        if d.composition.is_some() {
                            let (renamed, map) = self.renamed_children_map(d.clone());
                            *d = renamed;
                            children.push((d.id, map));
                        }
                    }
                    // The face names kept with the shape, under the bodies' ids: theirs too.
                    let mut moves: Vec<(Vec<Id>, Vec<Id>)> = bodies.iter().map(|(old, new)| (vec![*old], vec![*new])).collect();
                    for b in &p.bodies {
                        if let Some((_, map)) = children.iter().find(|(def, _)| *def == b.def) {
                            moves.extend(map.iter().map(|(old, new)| (vec![b.id, *old], vec![b.id, *new])));
                        }
                    }
                    crate::ops::relocate_names(&mut p.face_names, &moves);
                    p.material = p.material.and_then(|m| materials.get(&m).copied());
                    p.finish = p.finish.and_then(|m| materials.get(&m).copied());
                    p.coverings = p.coverings.iter().filter_map(|(f, m)| materials.get(m).map(|m| (*f, *m))).collect();
                    p.faces = p.faces.iter().filter_map(|(f, m)| materials.get(m).map(|m| (*f, *m))).collect();
                    ComponentKind::Part(p)
                }
            };
            let guides = c.guides.iter().map(|g| Guide { id: self.fresh_id(), ..g.clone() }).collect();
            let name = self.unique_name(&c.name, c.named);
            self.components.insert(
                *new,
                Arc::new(Component {
                    id: *new,
                    name,
                    named: c.named,
                    kind,
                    guides,
                    behavior: c.behavior.clone(),
                    props: c.props.clone(),
                    source: c.source,
                    description: c.description.clone(),
                    url: c.url.clone(),
                    symmetric: c.symmetric,
                }),
            );
        }
        // The links of the modules copied, through the ids drawn afresh: their occurrences
        // and bodies stand at the same positions (docs/decisions/0055-linked-bodies-through-imprints.md).
        for (old, c) in fragment.components.iter().filter(|(id, _)| **id != fragment.root && !kept.contains(*id)) {
            let ComponentKind::Module(a) = &c.kind else { continue };
            if a.links.is_empty() {
                continue;
            }
            let walk = |doc: &Document, path: &[Id]| -> Option<(Vec<Id>, Id)> {
                let (mut at, mut out) = (*old, Vec::with_capacity(path.len()));
                for &i in path {
                    let from = fragment.module(at).ok()?;
                    let k = from.position(i)?;
                    out.push(if kept.contains(&at) { i } else { doc.module(components[&at]).ok()?.occurrences[k].id });
                    at = from.occurrences[k].component;
                }
                Some((out, at))
            };
            let body = |doc: &Document, part: Id, id: Id| -> Option<Id> {
                if kept.contains(&part) {
                    return Some(id);
                }
                let k = fragment.part(part).ok()?.bodies.iter().position(|b| b.id == id)?;
                Some(doc.part(components[&part]).ok()?.bodies.get(k)?.id)
            };
            let mut links = Vec::with_capacity(a.links.len());
            for l in &a.links {
                let copied = (|| {
                    let (source, from) = walk(self, &l.source)?;
                    let (receiver, to) = walk(self, &l.receiver)?;
                    self.part(from).ok()?;
                    Some((source, receiver, body(self, to, l.body)?))
                })();
                if let Some((source, receiver, linked)) = copied {
                    links.push(crate::Link { id: self.fresh_id(), source, receiver, body: linked, seat: l.seat });
                }
            }
            self.module_mut(components[old])?.links = links;
        }
        Ok((occurrences(self, &fragment.root_module().occurrences)?, renamed))
    }
}
