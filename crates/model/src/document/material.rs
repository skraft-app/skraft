//! Materials and their catalog (docs/decisions/0057-materials-on-the-definition-typed-sources.md),
//! the document's: listed, counted, the images they use kept or pruned.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

use crate::props::Props;
use crate::{Error, FastMap, FastSet, Result};

use super::{BlendMode, ComponentKind, CoveringSpec, Document, FinishSpec, Id, MaterialSpec, Rates, Spec, TypeSpec};

/// The three families of the « Matières » card, each a table of the document
/// (docs/decisions/0057-materials-on-the-definition-typed-sources.md), and where each goes on a
/// part.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Family {
    /// What a part is made of, counted and cut ([`Part::material`]).
    #[default]
    Material,
    /// What covers a face: a veneer, an edge banding ([`Part::coverings`]).
    Covering,
    /// What colours a part or a face, never counted ([`Part::finish`], [`Part::faces`]).
    Finish,
}

impl Family {
    pub const ALL: [Family; 3] = [Family::Material, Family::Covering, Family::Finish];

    /// Its types, in the order they are offered, the first a new item's (none for finishes).
    pub fn kinds(self) -> &'static [MaterialKind] {
        match self {
            Family::Material => &[MaterialKind::Generic, MaterialKind::Solid, MaterialKind::Sheet, MaterialKind::Profile],
            Family::Covering => &[MaterialKind::GenericCovering, MaterialKind::Veneer, MaterialKind::Edge],
            Family::Finish => &[MaterialKind::Coat, MaterialKind::Sequence],
        }
    }
}

/// A material's or a covering's type: how it is counted and cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialKind {
    /// Whatever is listed without being cut from a stock (« Générique »): glass, steel, a
    /// plastic, a foam, a cast or printed part; a new material's type.
    Generic,
    /// Solid wood (« Bois massif »).
    Solid,
    /// A sheet good (« Panneau »).
    Sheet,
    /// Dimensional timber, a tube, a bar (« Profilé »).
    Profile,
    /// Whatever covers a face and is neither a veneer nor an edge banding (« Générique »): a
    /// laminate, a fabric, a leather; a new covering's type.
    GenericCovering,
    /// A veneer (« Placage »).
    Veneer,
    /// An edge banding (« Chant »).
    Edge,
    /// A finish of its own: a colour, a mode, an intensity (« Couche »).
    Coat,
    /// A finish made of coats of the catalog, in order (« Séquence »).
    Sequence,
}

impl MaterialKind {
    /// The family it is a type of.
    pub fn family(self) -> Family {
        match self {
            MaterialKind::Generic | MaterialKind::Solid | MaterialKind::Sheet | MaterialKind::Profile => Family::Material,
            MaterialKind::GenericCovering | MaterialKind::Veneer | MaterialKind::Edge => Family::Covering,
            MaterialKind::Coat | MaterialKind::Sequence => Family::Finish,
        }
    }
}

/// An item of the catalog — a material, a covering or a finish: a name, a colour, its
/// properties, and what it is by family then by type ([`Spec`]: a material's or a covering's
/// texture and standards, a coat's blend, a sequence's coats;
/// docs/decisions/0064-material-standards-and-parts-list-groups.md).
#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    pub name: String,
    /// sRGB; under a texture, what is shown until its image is loaded.
    pub color: [u8; 3],
    /// Its typed properties (docs/model/properties.md).
    pub props: Props,
    pub spec: Spec,
    /// What it is, in the user's words (a reference, a finish), and where it comes from (a
    /// supplier's page): optional, empty when not given (OpenCutList's description and URL).
    pub description: String,
    pub url: String,
}

impl Material {
    /// The colour a new item starts with, a wood's: in its box, changed there
    /// (docs/decisions/0069-resource-editors-in-modal-boxes.md), and through the control protocol.
    pub const NEW_COLOR: [u8; 3] = [196, 152, 98];

    /// A coat of `color`, named `name`, covering, without properties.
    pub fn new(name: String, color: [u8; 3]) -> Self {
        Material::of_kind(name, color, None)
    }

    /// An item of `kind` (none: a coat) and `color`, named `name`, its type empty.
    pub fn of_kind(name: String, color: [u8; 3], kind: Option<MaterialKind>) -> Self {
        Material::with_spec(name, color, TypeSpec::of_kind(kind.unwrap_or(MaterialKind::Coat)))
    }

    /// An item of `spec` and `color`, named `name`, without texture.
    pub fn with_spec(name: String, color: [u8; 3], spec: TypeSpec) -> Self {
        Material { name, color, props: Props::default(), spec: Spec::new(spec), description: String::new(), url: String::new() }
    }

    pub fn kind(&self) -> MaterialKind {
        self.spec.kind()
    }

    pub fn family(&self) -> Family {
        self.spec.family()
    }

    pub fn texture(&self) -> Option<&Texture> {
        self.spec.texture()
    }

    pub fn is_sequence(&self) -> bool {
        self.kind() == MaterialKind::Sequence
    }

    /// A coat's blend and intensity.
    pub fn coat(&self) -> Option<(BlendMode, f32)> {
        match &self.spec {
            Spec::Finish(FinishSpec::Coat { blend, intensity }) => Some((*blend, *intensity)),
            _ => None,
        }
    }

    /// A sequence's coats, from the bottom up (none for another item).
    pub fn coats(&self) -> &[Id] {
        match &self.spec {
            Spec::Finish(FinishSpec::Sequence { coats }) => coats,
            _ => &[],
        }
    }

    pub(crate) fn coats_mut(&mut self) -> Option<&mut Vec<Id>> {
        match &mut self.spec {
            Spec::Finish(FinishSpec::Sequence { coats }) => Some(coats),
            _ => None,
        }
    }
}

/// The document's catalog: a table per family (docs/decisions/0057-materials-on-the-definition-typed-sources.md),
/// the ids unique across them (all from `next_id`). Each item's family is its [`Spec`]'s; in
/// the file, its table's, each table's items typed by their family's types.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "CatalogFile", into = "CatalogFile")]
pub struct Catalog {
    materials: BTreeMap<Id, Material>,
    coverings: BTreeMap<Id, Material>,
    finishes: BTreeMap<Id, Material>,
}

/// The catalog as a file holds it: three tables, each item's type and its fields beside its
/// name (`{"name": …, "color": …, "type": "sheet", "thicknesses": […]}`).
#[derive(Clone, Default, Serialize, Deserialize)]
struct CatalogFile {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    materials: BTreeMap<Id, Item<MaterialSpec>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    coverings: BTreeMap<Id, Item<CoveringSpec>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    finishes: BTreeMap<Id, FinishItem>,
}

/// A material or a covering in the file.
#[derive(Clone, Serialize, Deserialize)]
struct Item<K> {
    name: String,
    color: [u8; 3],
    #[serde(default, skip_serializing_if = "String::is_empty")]
    description: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    texture: Option<Texture>,
    #[serde(default, skip_serializing_if = "Props::is_empty")]
    props: Props,
    #[serde(default, skip_serializing_if = "Rates::is_empty")]
    rates: Rates,
    #[serde(flatten)]
    kind: K,
}

/// A finish in the file: no texture.
#[derive(Clone, Serialize, Deserialize)]
struct FinishItem {
    name: String,
    color: [u8; 3],
    #[serde(default, skip_serializing_if = "String::is_empty")]
    description: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    url: String,
    #[serde(default, skip_serializing_if = "Props::is_empty")]
    props: Props,
    #[serde(flatten)]
    kind: FinishSpec,
}

impl From<CatalogFile> for Catalog {
    fn from(f: CatalogFile) -> Self {
        let mut c = Catalog::default();
        for (id, i) in f.materials {
            c.insert(
                id,
                Material {
                    name: i.name,
                    color: i.color,
                    props: i.props,
                    spec: Spec::Material { texture: i.texture, kind: i.kind, rates: i.rates },
                    description: i.description,
                    url: i.url,
                },
            );
        }
        for (id, i) in f.coverings {
            c.insert(
                id,
                Material {
                    name: i.name,
                    color: i.color,
                    props: i.props,
                    spec: Spec::Covering { texture: i.texture, kind: i.kind, rates: i.rates },
                    description: i.description,
                    url: i.url,
                },
            );
        }
        for (id, i) in f.finishes {
            let (description, url) = (i.description, i.url);
            c.insert(id, Material { name: i.name, color: i.color, props: i.props, spec: Spec::Finish(i.kind), description, url });
        }
        c
    }
}

impl From<Catalog> for CatalogFile {
    fn from(c: Catalog) -> Self {
        let mut f = CatalogFile::default();
        for (id, m) in c.materials.into_iter().chain(c.coverings).chain(c.finishes) {
            let Material { name, color, props, spec, description, url } = m;
            match spec {
                Spec::Material { texture, kind, rates } => {
                    f.materials.insert(id, Item { name, color, description, url, texture, props, rates, kind });
                }
                Spec::Covering { texture, kind, rates } => {
                    f.coverings.insert(id, Item { name, color, description, url, texture, props, rates, kind });
                }
                Spec::Finish(kind) => {
                    f.finishes.insert(id, FinishItem { name, color, description, url, props, kind });
                }
            }
        }
        f
    }
}

impl FromIterator<(Id, Material)> for Catalog {
    fn from_iter<I: IntoIterator<Item = (Id, Material)>>(items: I) -> Self {
        let mut c = Catalog::default();
        for (id, m) in items {
            c.insert(id, m);
        }
        c
    }
}

impl Catalog {
    fn table(&self, family: Family) -> &BTreeMap<Id, Material> {
        match family {
            Family::Material => &self.materials,
            Family::Covering => &self.coverings,
            Family::Finish => &self.finishes,
        }
    }

    fn table_mut(&mut self, family: Family) -> &mut BTreeMap<Id, Material> {
        match family {
            Family::Material => &mut self.materials,
            Family::Covering => &mut self.coverings,
            Family::Finish => &mut self.finishes,
        }
    }

    /// Adds `m` to its family's table.
    pub(crate) fn insert(&mut self, id: Id, m: Material) {
        self.table_mut(m.family()).insert(id, m);
    }

    pub(crate) fn get(&self, id: &Id) -> Option<&Material> {
        Family::ALL.iter().find_map(|f| self.table(*f).get(id))
    }

    pub(crate) fn get_mut(&mut self, id: &Id) -> Option<&mut Material> {
        let family = Family::ALL.into_iter().find(|f| self.table(*f).contains_key(id))?;
        self.table_mut(family).get_mut(id)
    }

    pub(crate) fn contains_key(&self, id: &Id) -> bool {
        self.get(id).is_some()
    }

    pub(crate) fn remove(&mut self, id: &Id) -> Option<Material> {
        Family::ALL.into_iter().find_map(|f| self.table_mut(f).remove(id))
    }

    /// Every item, family by family, each in id order.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&Id, &Material)> {
        self.materials.iter().chain(&self.coverings).chain(&self.finishes)
    }

    pub(crate) fn keys(&self) -> impl Iterator<Item = &Id> {
        self.iter().map(|(id, _)| id)
    }

    pub(crate) fn values(&self) -> impl Iterator<Item = &Material> {
        self.iter().map(|(_, m)| m)
    }

    pub(crate) fn values_mut(&mut self) -> impl Iterator<Item = &mut Material> {
        self.materials.values_mut().chain(self.coverings.values_mut()).chain(self.finishes.values_mut())
    }

    pub(crate) fn retain(&mut self, mut keep: impl FnMut(&Id, &mut Material) -> bool) {
        for f in Family::ALL {
            self.table_mut(f).retain(&mut keep);
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.materials.len() + self.coverings.len() + self.finishes.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The items of `family`, in id order.
    pub fn family(&self, family: Family) -> impl Iterator<Item = (Id, &Material)> {
        self.table(family).iter().map(|(id, m)| (*id, m))
    }
}

/// A material's texture (docs/render/look.md#textures): an image of the document's assets, laid
/// on the faces at its real size by a projection in the part's axes, its width along the
/// part's length (a wood's grain).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Texture {
    /// Its image: its id among the document's assets ([`crate::Asset::id`]).
    pub image: String,
    /// Its real size (mm): the image's width, along the grain, then its height.
    pub size: [f64; 2],
    /// Turned in the face's plane (radians).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotation: f64,
}

fn is_zero(x: &f64) -> bool {
    *x == 0.0
}

impl Texture {
    /// Well formed: a size positive and finite, a rotation finite.
    pub fn is_valid(&self) -> bool {
        self.size.iter().all(|s| s.is_finite() && *s > 0.0) && self.rotation.is_finite()
    }
}

impl Document {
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
            self.materials.values().filter_map(|m| m.texture()).map(|t| t.image.as_str()).chain(self.drawing.images()).collect();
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
        wanted.extend(ids.iter().filter_map(|id| self.materials.get(id)).flat_map(|m| m.coats().iter().copied()));
        let mut fresh: HashMap<Id, Id> = HashMap::new();
        for (id, _) in self.materials.iter().filter(|(id, _)| ids.is_empty() || wanted.contains(id)) {
            fresh.insert(*id, out.fresh_id());
        }
        for (id, m) in self.materials.iter() {
            if let Some(k) = fresh.get(id) {
                let mut m = m.clone();
                if let Some(coats) = m.coats_mut() {
                    *coats = coats.iter().filter_map(|c| fresh.get(c).copied()).collect();
                }
                out.materials.insert(*k, m);
            }
        }
        out.prop_defs = self.prop_defs.clone();
        out.assets = self.assets.clone();
        out.prune_assets();
        Ok(out)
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
            if let Ok(a) = doc.module(c) {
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
                ComponentKind::Module(a) => {
                    for o in a.occurrences() {
                        let k = reached.entry(o.component).or_insert(0);
                        *k = k.saturating_add(n);
                    }
                }
                ComponentKind::Part(p) => {
                    // A sequence shows its coats too.
                    let held: Vec<Id> = p.materials_held().collect();
                    let coats = held.iter().filter_map(|id| self.materials.get(id)).flat_map(|m| m.coats().iter().copied());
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

    /// Is a material referred to by nothing ([`Document::materials_referenced`]): what
    /// `Operation::PurgeMaterials` takes away?
    pub fn materials_unused(&self) -> bool {
        let referenced = self.materials_referenced();
        self.materials().any(|(id, _)| !referenced.contains(&id))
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
        let coats: Vec<Id> = out.iter().filter_map(|id| self.materials.get(id)).flat_map(|m| m.coats().iter().copied()).collect();
        out.extend(coats);
        out
    }

    /// The coats a finish lays, from the bottom up: a sequence's (those still there), a coat
    /// itself (docs/decisions/0057-materials-on-the-definition-typed-sources.md).
    pub fn coats_of(&self, finish: Id) -> Vec<(Id, &Material)> {
        match self.materials.get(&finish) {
            Some(m) if m.is_sequence() => m.coats().iter().filter_map(|c| self.materials.get(c).map(|m| (*c, m))).collect(),
            Some(m) => vec![(finish, m)],
            None => Vec::new(),
        }
    }

    /// The sequences laying the coat `coat`.
    pub fn sequences_with(&self, coat: Id) -> Vec<Id> {
        self.materials.family(Family::Finish).filter(|(_, m)| m.is_sequence() && m.coats().contains(&coat)).map(|(id, _)| id).collect()
    }
}
