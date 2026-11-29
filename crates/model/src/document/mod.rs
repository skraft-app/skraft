//! The document: components — parts and assemblies — placed by occurrences
//! (docs/model/data-model.md).
//!
//! The document is immutable piece by piece: components and solids sit behind `Arc`, so a
//! clone shares everything and an operation copies only what it changes (`Arc::make_mut`).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use glam::DAffine3;
use serde::{Deserialize, Serialize};

use crate::props::{PropDef, Props};
use skraft_i18n::t;

use crate::settings::Settings;
use skraft_kernel::Solid;

use crate::{Error, FastMap, FastSet, Operation, Result};

mod assembly;
mod body;
mod component;
mod material;
mod part;
mod path;

pub use assembly::*;
pub use body::*;
pub use component::*;
pub use material::*;
pub use part::*;
pub use path::*;

/// A stable identifier, from one counter: unique across a document for components, within
/// their assembly for occurrences and within their part for bodies (a copy of a component
/// keeps them, docs/model/data-model.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Id(pub u64);

impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{}", self.0)
    }
}

/// `t` within a hair of the identity.
pub(crate) fn is_identity(t: &DAffine3) -> bool {
    t.abs_diff_eq(DAffine3::IDENTITY, 1e-12)
}

/// [`Document::placed_changes`]'s walk: what it compares with, and what it found.
struct ChangesWalk<'a> {
    before: &'a Document,
    touched: &'a [Id],
    /// By component: does it differ from `before`'s, itself or below?
    dirty: FastMap<Id, bool>,
    out: Vec<(PlacedPart, Id, DAffine3)>,
}

/// A part placed in the scene, by [`Document::placed_parts`].
#[derive(Clone, Debug)]
pub struct PlacedPart {
    pub path: EntityPath,
    pub part: Id,
    /// Part to world.
    pub transform: DAffine3,
    pub shape: Arc<Solid>,
    /// The part's material ([`Part::material`]), what is counted.
    pub material: Option<Id>,
    /// The part's finish ([`Part::finish`]).
    pub finish: Option<Id>,
    /// The deepest hidden occurrence of its path, by its index in the path (the occurrence
    /// itself last): none when nothing along it is hidden.
    pub hidden_at: Option<u32>,
}

impl PlacedPart {
    /// What it shows where its faces have nothing of their own ([`Part::shown`]).
    pub fn shown(&self) -> Seen {
        Seen { under: self.material, over: self.finish }
    }
}

/// An occurrence the parts list counts ([`Document::listed`]): a part made, or a component
/// bought.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    pub path: EntityPath,
    pub component: Id,
}

/// What a part or a face shows (docs/render/look.md#palette-and-materials): what is under — a
/// covering or a material, else the theme's default — and the finish over it, if any.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Seen {
    pub under: Option<Id>,
    pub over: Option<Id>,
}

impl Seen {
    /// Nothing: the theme's default.
    pub const NONE: Seen = Seen { under: None, over: None };

    pub fn is_none(&self) -> bool {
        *self == Seen::NONE
    }

    /// The item named by `id`, as what is seen: a finish over nothing, else what is under.
    pub fn of(doc: &Document, id: Option<Id>) -> Seen {
        match id.and_then(|m| doc.material(m).ok().map(|x| (m, x.family()))) {
            Some((m, Family::Finish)) => Seen { under: None, over: Some(m) },
            Some((m, _)) => Seen { under: Some(m), over: None },
            None => Seen::NONE,
        }
    }

    /// The item on top: the finish, else what is under.
    pub fn top(&self) -> Option<Id> {
        self.over.or(self.under)
    }

    /// The items it names.
    pub fn ids(&self) -> impl Iterator<Item = Id> {
        self.under.into_iter().chain(self.over)
    }
}

/// A guide placed in the scene, by [`Document::placed_guides`].
#[derive(Clone, Debug)]
pub struct PlacedGuide {
    /// The occurrences from the root to the component holding it (empty: the root's).
    pub path: Vec<Id>,
    pub component: Id,
    /// The component's axes to world.
    pub transform: DAffine3,
    pub guide: Guide,
    /// The deepest hidden occurrence of `path`, by its index there: none when nothing along
    /// it is hidden.
    pub hidden_at: Option<u32>,
}

/// The whole model.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub(crate) components: BTreeMap<Id, Arc<Component>>,
    /// The root assembly: the model itself, never placed nor counted.
    pub(crate) root: Id,
    pub(crate) next_id: u64,
    /// Display style and units, saved with the model.
    #[serde(default)]
    pub(crate) settings: Settings,
    /// The materials, coverings and finishes parts are painted with, a table each
    /// (docs/decisions/0057-materials-on-the-definition-typed-sources.md).
    #[serde(default, rename = "catalog", skip_serializing_if = "Catalog::is_empty")]
    pub(crate) materials: Catalog,
    /// The definitions of the properties (docs/model/properties.md), by key: optional, a key
    /// without one keeps its values as they are.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) prop_defs: BTreeMap<String, PropDef>,
    /// The images of the materials' textures, by id ([`crate::Asset::id`]): only those a
    /// material uses ([`Document::prune_assets`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty", with = "crate::io::file::solids::images")]
    pub(crate) assets: BTreeMap<String, crate::Asset>,
    /// The sheets of its drawing (docs/ui/drawing.md): shared by the history's snapshots.
    #[serde(default, skip_serializing_if = "crate::drawing::Drawing::is_empty")]
    pub(crate) drawing: Arc<crate::drawing::Drawing>,
    /// While an operation runs in a group of bodies a node computes (the group itself or one
    /// under it), the part standing for that group: its shape is not computed, the node computes
    /// the group from its children afterwards (docs/model/bodies.md#body-nodes).
    #[serde(skip)]
    pub(crate) deferred: Option<Id>,
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    /// An empty model.
    pub fn new() -> Self {
        Self::with_settings(Settings::default())
    }

    /// An empty model with these settings (the app's defaults for new models).
    pub fn with_settings(settings: Settings) -> Self {
        let root = Id(1);
        let kind = ComponentKind::Assembly(Assembly::default());
        let c = Component {
            id: root,
            name: t!("default_name.model"),
            named: true,
            kind,
            guides: Vec::new(),
            behavior: Behavior::default(),
            props: Props::default(),
            source: Source::Made,
        };
        Document {
            components: BTreeMap::from([(root, Arc::new(c))]),
            root,
            next_id: 2,
            settings,
            materials: Catalog::default(),
            prop_defs: BTreeMap::new(),
            assets: BTreeMap::new(),
            drawing: Arc::default(),
            deferred: None,
        }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Every item of the catalog — materials, coverings, finishes —, family by family.
    pub fn materials(&self) -> impl Iterator<Item = (Id, &Material)> {
        self.materials.iter().map(|(id, m)| (*id, m))
    }

    /// The items of `family`, in id order.
    pub fn family(&self, family: Family) -> impl Iterator<Item = (Id, &Material)> {
        self.materials.family(family)
    }

    pub fn material(&self, id: Id) -> Result<&Material> {
        self.materials.get(&id).ok_or(Error::NotFound(id))
    }

    /// The image `id` of the materials' textures.
    pub fn asset(&self, id: &str) -> Option<&crate::Asset> {
        self.assets.get(id)
    }

    pub(crate) fn with_assets_pruned(mut self) -> Self {
        self.prune_assets();
        self
    }

    /// Drops the images no material uses any more.
    pub(crate) fn prune_assets(&mut self) {
        let used: BTreeSet<&str> =
            self.materials.values().filter_map(|m| m.texture.as_ref()).map(|t| t.image.as_str()).chain(self.drawing.images()).collect();
        if self.assets.keys().any(|id| !used.contains(id.as_str())) {
            let used: BTreeSet<String> = used.into_iter().map(str::to_owned).collect();
            self.assets.retain(|id, _| used.contains(id));
        }
    }

    /// A document of the materials `ids` alone (all when empty), without geometry: their
    /// textures' images, every definition of properties (a `.skraftmat`, docs/io/file-format.md).
    pub fn materials_fragment(&self, ids: &[Id]) -> Result<Document> {
        let mut out = Document::new();
        for id in ids {
            self.material(*id)?;
        }
        // The sequences' coats come along.
        let mut wanted: FastSet<Id> = ids.iter().copied().collect();
        wanted.extend(ids.iter().filter_map(|id| self.materials.get(id)).flat_map(|m| m.coats.iter().copied()));
        let mut fresh: HashMap<Id, Id> = HashMap::new();
        for (id, _) in self.materials.iter().filter(|(id, _)| ids.is_empty() || wanted.contains(id)) {
            fresh.insert(*id, out.fresh_id());
        }
        for (id, m) in self.materials.iter() {
            if let Some(k) = fresh.get(id) {
                let mut m = m.clone();
                m.coats = m.coats.iter().filter_map(|c| fresh.get(c).copied()).collect();
                out.materials.insert(*k, m);
            }
        }
        out.prop_defs = self.prop_defs.clone();
        out.assets = self.assets.clone();
        out.prune_assets();
        Ok(out)
    }

    pub fn root(&self) -> Id {
        self.root
    }

    /// The id the next thing made will take. It goes back with an undo: the ids of the steps
    /// undone are handed out again.
    pub fn next_id(&self) -> u64 {
        self.next_id
    }

    pub fn root_assembly(&self) -> &Assembly {
        // The root is always an assembly: `new` makes it, files are checked, no operation
        // changes it.
        self.assembly(self.root).expect("the root is an assembly")
    }

    pub fn component(&self, id: Id) -> Result<&Component> {
        self.components.get(&id).map(|c| &**c).ok_or(Error::NotFound(id))
    }

    pub fn assembly(&self, id: Id) -> Result<&Assembly> {
        self.component(id)?.as_assembly().ok_or(Error::NotAnAssembly(id))
    }

    pub fn part(&self, id: Id) -> Result<&Part> {
        self.component(id)?.as_part().ok_or(Error::NotAPart(id))
    }

    /// Every component but the root, in id order.
    pub fn components(&self) -> impl Iterator<Item = &Component> {
        self.components.values().map(|c| &**c).filter(|c| c.id != self.root)
    }

    /// The operation taking away the occurrences of the empty assemblies (docs/model/data-model.md#components-parts-and-assemblies):
    /// an assembly is empty with neither occurrences nor guides, or when it holds only empty
    /// ones — an assembly emptied empties its parent in turn. The root and `keep` (the active
    /// context, kept while it is edited) are never. One `Delete` per assembly holding some,
    /// in one batch; none when there are none placed.
    pub fn dropping_empty_assemblies(&self, keep: Id) -> Option<Operation> {
        let assemblies: Vec<(&Component, &Assembly)> =
            self.components.values().filter_map(|c| c.as_assembly().map(|a| (&**c, a))).collect();
        let empty = self.empty_assemblies(keep);
        if empty.is_empty() {
            return None;
        }
        let deletes: Vec<Operation> = assemblies
            .iter()
            .filter(|(c, _)| !empty.contains(&c.id))
            .filter_map(|(c, a)| {
                let entities: Vec<Id> = a.occurrences().iter().filter(|o| empty.contains(&o.component)).map(|o| o.id).collect();
                (!entities.is_empty()).then_some(Operation::Delete { context: c.id, entities })
            })
            .collect();
        (!deletes.is_empty()).then_some(Operation::Batch(deletes))
    }

    /// The empty assemblies (docs/model/data-model.md#components-parts-and-assemblies): with neither
    /// occurrences nor guides, or holding only empty ones; never the root nor `keep`.
    fn empty_assemblies(&self, keep: Id) -> BTreeSet<Id> {
        let assemblies: Vec<(&Component, &Assembly)> =
            self.components.values().filter_map(|c| c.as_assembly().map(|a| (&**c, a))).collect();
        let mut empty: BTreeSet<Id> = BTreeSet::new();
        // Up the tree, until no assembly more is found empty.
        loop {
            let before = empty.len();
            for (c, a) in &assemblies {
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

    /// Drops the empty assemblies placed nowhere (an empty assembly holds nothing to keep:
    /// docs/model/data-model.md#components-parts-and-assemblies), and so on up: one dropped may leave its
    /// parent unused. Any other component stays when unused, until purged
    /// ([`Operation::PurgeUnused`], docs/ui/components-library.md).
    pub(crate) fn drop_unused_empty_assemblies(&mut self) {
        loop {
            let used: FastSet<Id> =
                self.components.values().filter_map(|c| c.as_assembly()).flat_map(|a| a.occurrences.iter().map(|o| o.component)).collect();
            let gone: Vec<Id> = self.empty_assemblies(self.root).into_iter().filter(|id| !used.contains(id)).collect();
            if gone.is_empty() {
                return;
            }
            for id in gone {
                self.components.remove(&id);
            }
        }
    }

    /// How many occurrences of `component` there are, in all assemblies (not multiplied by
    /// the occurrences of those assemblies).
    pub fn occurrence_count(&self, component: Id) -> usize {
        self.components.values().filter_map(|c| c.as_assembly()).flat_map(|a| &a.occurrences).filter(|o| o.component == component).count()
    }

    /// How many times each component is in the model: its occurrences at any depth under the
    /// root, an assembly's multiplying those below it (the cut list's count,
    /// docs/ui/components-library.md#the-card); the root counts 1. A component placed nowhere
    /// under the root is absent (in no assembly, or only in assemblies themselves absent).
    pub fn counts_in_model(&self) -> FastMap<Id, u64> {
        // The components reached from the root, each after every assembly holding it (reverse
        // post-order of a depth-first walk: the graph has no cycle).
        fn walk(doc: &Document, c: Id, seen: &mut FastSet<Id>, order: &mut Vec<Id>) {
            if !seen.insert(c) {
                return;
            }
            if let Ok(a) = doc.assembly(c) {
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
            if let Ok(a) = self.assembly(c) {
                for o in a.occurrences() {
                    let k = counts.entry(o.component).or_insert(0);
                    *k = k.saturating_add(n);
                }
            }
        }
        counts
    }

    /// How many placed parts of the model show each material (docs/render/look.md): on one of
    /// their faces, or as the part's own. A part counts once per placement, whatever the
    /// number of its faces painted; hidden ones count, as in [`Document::counts_in_model`].
    /// Only the materials shown are in the map.
    pub fn material_counts(&self) -> FastMap<Id, u64> {
        fn walk(doc: &Document, c: Id, seen: &mut FastSet<Id>, order: &mut Vec<Id>) {
            if !seen.insert(c) {
                return;
            }
            if let Ok(a) = doc.assembly(c) {
                for o in a.occurrences() {
                    walk(doc, o.component, seen, order);
                }
            }
            order.push(c);
        }
        let (mut seen, mut order) = (FastSet::default(), Vec::new());
        walk(self, self.root, &mut seen, &mut order);
        // Each component, after all that hold it: how many times it is reached.
        let mut reached: FastMap<Id, u64> = FastMap::default();
        reached.insert(self.root, 1);
        let mut counts: FastMap<Id, u64> = FastMap::default();
        for &c in order.iter().rev() {
            let Some(n) = reached.remove(&c) else { continue };
            let Ok(component) = self.component(c) else { continue };
            match &component.kind {
                ComponentKind::Assembly(a) => {
                    for o in a.occurrences() {
                        let k = reached.entry(o.component).or_insert(0);
                        *k = k.saturating_add(n);
                    }
                }
                ComponentKind::Part(p) => {
                    // A sequence shows its coats too.
                    let held: Vec<Id> = p.materials_held().collect();
                    let coats = held.iter().filter_map(|id| self.materials.get(id)).flat_map(|m| m.coats.iter().copied());
                    let shown: FastSet<Id> = held.iter().copied().chain(coats).collect();
                    for m in shown {
                        let k = counts.entry(m).or_insert(0);
                        *k = k.saturating_add(n);
                    }
                }
            }
        }
        counts
    }

    /// The materials something refers to: a part or a face of any part, placed in the model or
    /// not, and the coats of the sequences they refer to.
    pub fn materials_referenced(&self) -> FastSet<Id> {
        let mut out = FastSet::default();
        for c in self.components.values() {
            if let ComponentKind::Part(p) = &c.kind {
                out.extend(p.materials_held());
            }
        }
        let coats: Vec<Id> = out.iter().filter_map(|id| self.materials.get(id)).flat_map(|m| m.coats.iter().copied()).collect();
        out.extend(coats);
        out
    }

    /// The coats a finish lays, from the bottom up: a sequence's (those still there), a coat
    /// itself (docs/decisions/0057-materials-on-the-definition-typed-sources.md).
    pub fn coats_of(&self, finish: Id) -> Vec<(Id, &Material)> {
        match self.materials.get(&finish) {
            Some(m) if m.is_sequence() => m.coats.iter().filter_map(|c| self.materials.get(c).map(|m| (*c, m))).collect(),
            Some(m) => vec![(finish, m)],
            None => Vec::new(),
        }
    }

    /// The sequences laying the coat `coat`.
    pub fn sequences_with(&self, coat: Id) -> Vec<Id> {
        self.materials.family(Family::Finish).filter(|(_, m)| m.is_sequence() && m.coats.contains(&coat)).map(|(id, _)| id).collect()
    }

    /// Does the occurrence path `occurrences` go through an assembly placed more than once — a
    /// change in the assembly it leads into then reaches other copies (outermost first: a copy
    /// of an assembly above makes those below it shared too)?
    pub fn shared_along(&self, occurrences: &[Id]) -> bool {
        (0..occurrences.len()).any(|k| {
            self.context_of(&occurrences[..k])
                .ok()
                .and_then(|c| self.assembly(c).ok())
                .and_then(|a| a.occurrence(occurrences[k]))
                .is_some_and(|o| self.occurrence_count(o.component) > 1)
        })
    }

    /// The assembly an occurrence path leads into (the root for an empty path).
    pub fn context_of(&self, occurrences: &[Id]) -> Result<Id> {
        let mut at = self.root;
        for &i in occurrences {
            let o = self.assembly(at)?.occurrence(i).ok_or(Error::NotFound(i))?;
            self.assembly(o.component)?;
            at = o.component;
        }
        Ok(at)
    }

    /// The component `occurrences` leads into — an assembly, or the part its last occurrence
    /// places — and its axes to the root's.
    pub fn component_at(&self, occurrences: &[Id]) -> Result<(Id, DAffine3)> {
        let Some((&last, parents)) = occurrences.split_last() else { return Ok((self.root, DAffine3::IDENTITY)) };
        let o = self.assembly(self.context_of(parents)?)?.occurrence(last).ok_or(Error::NotFound(last))?;
        Ok((o.component, self.transform_of(parents)? * o.transform))
    }

    /// The guide `path` names, in its component's axes.
    pub fn resolve_guide(&self, path: &GuidePath) -> Result<&Guide> {
        let (c, _) = self.component_at(&path.occurrences)?;
        self.component(c)?.guide(path.guide).ok_or(Error::NotFound(path.guide))
    }

    /// From the axes of the assembly `occurrences` leads into to the root's.
    pub fn transform_of(&self, occurrences: &[Id]) -> Result<DAffine3> {
        let mut at = self.root;
        let mut t = DAffine3::IDENTITY;
        for &i in occurrences {
            let o = self.assembly(at)?.occurrence(i).ok_or(Error::NotFound(i))?;
            t *= o.transform;
            at = o.component;
        }
        Ok(t)
    }

    /// The occurrence a path names.
    pub fn resolve(&self, path: &EntityPath) -> Result<&Occurrence> {
        let ctx = self.context_of(&path.occurrences)?;
        self.assembly(ctx)?.occurrence(path.entity).ok_or(Error::NotFound(path.entity))
    }

    /// The part a path names, and its part-to-world transform.
    pub fn resolve_part(&self, path: &EntityPath) -> Result<(Id, &Part, DAffine3)> {
        let o = self.resolve(path)?;
        let part = self.part(o.component)?;
        Ok((o.component, part, self.transform_of(&path.occurrences)? * o.transform))
    }

    /// What `path` leads into: the part it places — its id, the part, part to world — or,
    /// when it names a group of bodies (`path.group`), that group seen as a part (docs/model/bodies.md « Body
    /// groups »): its children as the bodies, its result as the shape, every definition of
    /// the part, and group to world.
    pub fn resolve_container(&self, path: &EntityPath) -> Result<(Id, std::borrow::Cow<'_, Part>, DAffine3)> {
        let (id, p, t) = self.resolve_part(path)?;
        if path.group.is_empty() {
            return Ok((id, std::borrow::Cow::Borrowed(p), t));
        }
        let (chain, placed) = p.group_chain(&path.group)?;
        let def = p.def(*chain.last().expect("a group path is not empty")).ok_or(Error::NotFound(path.entity))?;
        Ok((id, std::borrow::Cow::Owned(p.group_as_part(def)), t * placed))
    }

    /// Is the occurrence `id` of the assembly `context` an assembly's (can it be entered)?
    pub fn is_assembly_occurrence(&self, context: Id, id: Id) -> bool {
        self.assembly(context).ok().and_then(|a| a.occurrence(id)).is_some_and(|o| self.assembly(o.component).is_ok())
    }

    /// Every part of the scene, placed: a part of an assembly with three occurrences appears
    /// three times.
    pub fn placed_parts(&self) -> Vec<PlacedPart> {
        let mut out = Vec::new();
        self.walk(self.root, &mut Vec::new(), DAffine3::IDENTITY, None, &mut out, 0);
        out
    }

    /// The parts placed below `assembly`, in its axes (`transform`: part to assembly), their
    /// paths from it.
    pub fn parts_below(&self, assembly: Id) -> Vec<PlacedPart> {
        let mut out = Vec::new();
        self.walk(assembly, &mut Vec::new(), DAffine3::IDENTITY, None, &mut out, 0);
        out
    }

    /// What the parts list counts (docs/ui/parts-list.md#rows), in the model's order: each
    /// occurrence of a part made, and of a component bought, part or assembly, not gone through;
    /// nothing of an existing one. Hidden occurrences count: they are in the model.
    pub fn listed(&self) -> Vec<Listed> {
        fn walk(doc: &Document, assembly: Id, path: &mut Vec<Id>, out: &mut Vec<Listed>) {
            let Ok(a) = doc.assembly(assembly) else { return };
            if path.len() > MAX_DEPTH {
                return;
            }
            for o in &a.occurrences {
                let Ok(c) = doc.component(o.component) else { continue };
                match (c.source, &c.kind) {
                    (Source::Existing, _) => {}
                    (Source::Bought, _) | (Source::Made, ComponentKind::Part(_)) => {
                        out.push(Listed { path: EntityPath::new(path.clone(), o.id), component: c.id });
                    }
                    (Source::Made, ComponentKind::Assembly(_)) => {
                        path.push(o.id);
                        walk(doc, c.id, path, out);
                        path.pop();
                    }
                }
            }
        }
        let mut out = Vec::new();
        walk(self, self.root, &mut Vec::new(), &mut out);
        out
    }

    /// The parts `self` places otherwise than `before` does at the same path — another part,
    /// the same one changed (its component not `before`'s, or one of `touched`), or elsewhere —
    /// as `self` places them, each with what `before` placed there (part and part-to-world).
    /// Paths `before` lacks are left out. What both share (the same components, unchanged down
    /// the tree, placed alike) is skipped whole: a change to a few occurrences of a large model
    /// costs a pass over the assemblies holding them, not a walk of every placement.
    pub fn placed_changes(&self, before: &Document, touched: &[Id]) -> Vec<(PlacedPart, Id, DAffine3)> {
        let mut walk = ChangesWalk { before, touched, dirty: FastMap::default(), out: Vec::new() };
        let t = DAffine3::IDENTITY;
        self.walk_changes(&mut walk, (self.root, before.root), &mut Vec::new(), (t, t), None, 0);
        walk.out
    }

    /// Does `id` differ from `before`'s, or hold (at any depth) a component that does?
    fn dirty(&self, walk: &mut ChangesWalk<'_>, id: Id, depth: usize) -> bool {
        if let Some(d) = walk.dirty.get(&id) {
            return *d;
        }
        let d = depth > MAX_DEPTH
            || walk.touched.contains(&id)
            || match (self.components.get(&id), walk.before.components.get(&id)) {
                (Some(c), Some(cb)) if Arc::ptr_eq(c, cb) => match &c.kind {
                    ComponentKind::Part(_) => false,
                    ComponentKind::Assembly(a) => a.occurrences.iter().any(|o| self.dirty(walk, o.component, depth + 1)),
                },
                _ => true,
            };
        walk.dirty.insert(id, d);
        d
    }

    fn walk_changes(
        &self,
        walk: &mut ChangesWalk<'_>,
        (assembly, was): (Id, Id),
        path: &mut Vec<Id>,
        (t, tb): (DAffine3, DAffine3),
        hidden_at: Option<u32>,
        depth: usize,
    ) {
        let before = walk.before;
        let (Ok(a), Ok(b)) = (self.assembly(assembly), before.assembly(was)) else { return };
        if depth > MAX_DEPTH {
            return;
        }
        // Occurrences keep their order: matched by place, else (some added or removed) by id.
        let mut by_id: Option<FastMap<Id, &Occurrence>> = None;
        // Placed alike above: an occurrence left as it was is placed alike (no product to
        // work out). Neighbours often share their component: the last one found unchanged.
        let same_above = t == tb;
        let mut unchanged: Option<Id> = None;
        for (i, o) in a.occurrences.iter().enumerate() {
            let ob = match b.occurrences.get(i) {
                Some(ob) if ob.id == o.id => ob,
                _ => match by_id.get_or_insert_with(|| b.occurrences.iter().map(|o| (o.id, o)).collect()).get(&o.id) {
                    Some(ob) => *ob,
                    None => continue,
                },
            };
            let mut clean = |c: Id| {
                if unchanged == Some(c) {
                    return true;
                }
                let clean = !self.dirty(walk, c, depth + 1);
                if clean {
                    unchanged = Some(c);
                }
                clean
            };
            if o.component == ob.component && same_above && o.transform == ob.transform && clean(o.component) {
                continue;
            }
            let (t, tb) = (t * o.transform, tb * ob.transform);
            if o.component == ob.component && t.abs_diff_eq(tb, 1e-9) && clean(o.component) {
                continue;
            }
            let (Ok(c), Ok(cb)) = (self.component(o.component), before.component(ob.component)) else { continue };
            let hidden_at = if o.hidden { Some(depth as u32) } else { hidden_at };
            match (&c.kind, &cb.kind) {
                (ComponentKind::Part(p), ComponentKind::Part(_)) => walk.out.push((
                    PlacedPart {
                        path: EntityPath::new(path.clone(), o.id),
                        part: c.id,
                        transform: t,
                        shape: p.shape().clone(),
                        material: p.material,
                        finish: p.finish,
                        hidden_at,
                    },
                    cb.id,
                    tb,
                )),
                (ComponentKind::Assembly(_), ComponentKind::Assembly(_)) => {
                    path.push(o.id);
                    self.walk_changes(walk, (c.id, cb.id), path, (t, tb), hidden_at, depth + 1);
                    path.pop();
                }
                _ => {}
            }
        }
    }

    /// `hidden_at`: the deepest hidden occurrence ([`PlacedPart::hidden_at`]) coming from the
    /// occurrences above.
    pub(crate) fn walk(
        &self,
        assembly: Id,
        path: &mut Vec<Id>,
        t: DAffine3,
        hidden_at: Option<u32>,
        out: &mut Vec<PlacedPart>,
        depth: usize,
    ) {
        let Ok(a) = self.assembly(assembly) else { return };
        if depth > MAX_DEPTH {
            return;
        }
        for o in &a.occurrences {
            let Ok(c) = self.component(o.component) else { continue };
            let t = t * o.transform;
            let hidden_at = if o.hidden { Some(depth as u32) } else { hidden_at };
            match &c.kind {
                ComponentKind::Part(p) => out.push(PlacedPart {
                    path: EntityPath::new(path.clone(), o.id),
                    part: c.id,
                    transform: t,
                    shape: p.shape().clone(),
                    material: p.material,
                    finish: p.finish,
                    hidden_at,
                }),
                ComponentKind::Assembly(_) => {
                    path.push(o.id);
                    self.walk(c.id, path, t, hidden_at, out, depth + 1);
                    path.pop();
                }
            }
        }
    }

    /// Every component's guides as the scene shows them: the root's, then each occurrence's
    /// down the tree, a part's in each of its occurrences.
    pub fn placed_guides(&self) -> Vec<PlacedGuide> {
        // Most models have none: no walk of every occurrence for them.
        if self.components.values().all(|c| c.guides.is_empty()) {
            return Vec::new();
        }
        let mut out = Vec::new();
        self.walk_guides(self.root, &mut Vec::new(), DAffine3::IDENTITY, None, &mut out, 0);
        out
    }

    fn walk_guides(
        &self,
        component: Id,
        path: &mut Vec<Id>,
        t: DAffine3,
        hidden_at: Option<u32>,
        out: &mut Vec<PlacedGuide>,
        depth: usize,
    ) {
        let Ok(c) = self.component(component) else { return };
        if depth > MAX_DEPTH {
            return;
        }
        for g in &c.guides {
            out.push(PlacedGuide { path: path.clone(), component, transform: t, guide: g.clone(), hidden_at });
        }
        if let ComponentKind::Assembly(a) = &c.kind {
            for o in &a.occurrences {
                path.push(o.id);
                let hidden_at = if o.hidden { Some(depth as u32) } else { hidden_at };
                self.walk_guides(o.component, path, t * o.transform, hidden_at, out, depth + 1);
                path.pop();
            }
        }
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
            doc.assembly(c).is_ok_and(|a| a.occurrences.iter().any(|o| go(doc, o.component, target, depth + 1)))
        }
        go(self, component, target, 0)
    }

    // --- mutation helpers, for operations ---------------------------------------------------

    pub(crate) fn fresh_id(&mut self) -> Id {
        let id = Id(self.next_id);
        self.next_id += 1;
        id
    }

    /// A part of the single positive body `solid`, unplaced, its definition and body named
    /// with fresh ids.
    pub(crate) fn plain_part(&mut self, solid: Arc<Solid>) -> Part {
        let def = self.fresh_id();
        Part::new(def, self.fresh_id(), solid)
    }

    pub(crate) fn component_mut(&mut self, id: Id) -> Result<&mut Component> {
        self.components.get_mut(&id).map(Arc::make_mut).ok_or(Error::NotFound(id))
    }

    pub(crate) fn assembly_mut(&mut self, id: Id) -> Result<&mut Assembly> {
        match &mut self.component_mut(id)?.kind {
            ComponentKind::Assembly(a) => Ok(a),
            ComponentKind::Part(_) => Err(Error::NotAnAssembly(id)),
        }
    }

    pub(crate) fn part_mut(&mut self, id: Id) -> Result<&mut Part> {
        match &mut self.component_mut(id)?.kind {
            ComponentKind::Part(p) => Ok(p),
            ComponentKind::Assembly(_) => Err(Error::NotAPart(id)),
        }
    }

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
    /// parts changed since `before` (all of them without it: a document read or imported).
    pub(crate) fn settle_names(&mut self, before: Option<&Document>) {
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

    /// Drops the components no occurrence uses that the user did not name (docs/model/data-model.md), and so on
    /// down: an unnamed assembly dropped may leave its parts unused.
    pub(crate) fn purge(&mut self) {
        loop {
            let mut used = crate::FastSet::default();
            for c in self.components.values() {
                if let ComponentKind::Assembly(a) = &c.kind {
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
            if let Some(m) = self.materials.get_mut(&k)
                && !m.coats.is_empty()
            {
                m.coats = m.coats.iter().filter_map(|c| materials.get(c).copied()).collect();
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
                ComponentKind::Assembly(a) => ComponentKind::Assembly(Assembly::new(occurrences(self, &a.occurrences)?)),
                ComponentKind::Part(p) => {
                    let mut p = p.clone();
                    // Its body definitions' ids drawn afresh too: the fragment's may be past
                    // this document's counter, or taken by the ids drawn for its bodies.
                    let defs: HashMap<Id, Id> = p.defs.iter().map(|d| (d.id, self.fresh_id())).collect();
                    for d in &mut p.defs {
                        d.id = defs[&d.id];
                        if let Some(g) = &mut d.group {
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
                    for g in p.defs.iter_mut().filter_map(|d| d.group.as_mut()) {
                        let mut own: HashMap<Id, Id> = HashMap::new();
                        for b in &mut g.children {
                            let id = self.fresh_id();
                            own.insert(b.id, id);
                            b.id = id;
                        }
                        g.failed = g.failed.iter().filter_map(|id| own.get(id).copied()).collect();
                    }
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
                }),
            );
        }
        // The links of the assemblies copied, through the ids drawn afresh: their occurrences
        // and bodies stand at the same positions (docs/decisions/0055-linked-bodies-through-imprints.md).
        for (old, c) in fragment.components.iter().filter(|(id, _)| **id != fragment.root && !kept.contains(*id)) {
            let ComponentKind::Assembly(a) = &c.kind else { continue };
            if a.links.is_empty() {
                continue;
            }
            let walk = |doc: &Document, path: &[Id]| -> Option<(Vec<Id>, Id)> {
                let (mut at, mut out) = (*old, Vec::with_capacity(path.len()));
                for &i in path {
                    let from = fragment.assembly(at).ok()?;
                    let k = from.position(i)?;
                    out.push(if kept.contains(&at) { i } else { doc.assembly(components[&at]).ok()?.occurrences[k].id });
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
            self.assembly_mut(components[old])?.links = links;
        }
        Ok((occurrences(self, &fragment.root_assembly().occurrences)?, renamed))
    }
}

/// The deepest nesting walked; deeper is treated as a cycle.
pub const MAX_DEPTH: usize = 64;
