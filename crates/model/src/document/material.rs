//! Materials and their catalog (docs/decisions/0057-materials-on-the-definition-typed-sources.md).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::props::Props;

use super::Id;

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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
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

/// How a coat lays its colour over what is under it (docs/decisions/0057-materials-on-the-definition-typed-sources.md).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlendMode {
    /// Laid over it, its intensity its opacity (« Couvrant »): a paint.
    #[default]
    Cover,
    /// Multiplying it, its intensity its strength (« Teintant »): a stain, a tinted varnish.
    Tint,
}

impl BlendMode {
    fn is_cover(&self) -> bool {
        *self == BlendMode::Cover
    }
}

fn is_full(x: &f32) -> bool {
    *x == 1.0
}

fn full() -> f32 {
    1.0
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

/// An item of the catalog — a material, a covering or a finish: a name, a colour, maybe a
/// texture (a material's or a covering's, docs/render/look.md), its type, which tells its family ([`Catalog`]); a coat's
/// blend and intensity, a sequence's coats.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Material {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<MaterialKind>,
    /// sRGB; under a texture, what is shown until its image is loaded.
    pub color: [u8; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture: Option<Texture>,
    /// A coat's: how it lays its colour over what is under it.
    #[serde(default, skip_serializing_if = "BlendMode::is_cover")]
    pub blend: BlendMode,
    /// A coat's: its opacity, or its strength when it tints, from 0 to 1.
    #[serde(default = "full", skip_serializing_if = "is_full")]
    pub intensity: f32,
    /// A sequence's: the coats it lays, from the bottom up, referred to (a coat may come twice).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub coats: Vec<Id>,
    /// Its typed properties (docs/model/properties.md).
    #[serde(default, skip_serializing_if = "Props::is_empty")]
    pub props: Props,
}

impl Material {
    /// A coat of `color`, named `name`, covering, without texture nor properties.
    pub fn new(name: String, color: [u8; 3]) -> Self {
        Material::of_kind(name, color, None)
    }

    /// An item of `kind` (none: a coat) and `color`, named `name`.
    pub fn of_kind(name: String, color: [u8; 3], kind: Option<MaterialKind>) -> Self {
        let kind = Some(kind.unwrap_or(MaterialKind::Coat));
        Material { name, kind, color, texture: None, blend: BlendMode::Cover, intensity: 1.0, coats: Vec::new(), props: Props::default() }
    }

    /// Its family: its type's (a finish without one).
    pub fn family(&self) -> Family {
        self.kind.map_or(Family::Finish, MaterialKind::family)
    }

    pub fn is_sequence(&self) -> bool {
        self.kind == Some(MaterialKind::Sequence)
    }
}

/// The document's catalog: a table per family (docs/decisions/0057-materials-on-the-definition-typed-sources.md),
/// the ids unique across them (all from `next_id`). Each item's family is told by its type
/// ([`Material::family`]), set right when a file is read: a table's item takes its family's
/// first type when it has none of its family.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "CatalogFile", into = "CatalogFile")]
pub struct Catalog {
    materials: BTreeMap<Id, Material>,
    coverings: BTreeMap<Id, Material>,
    finishes: BTreeMap<Id, Material>,
}

/// The catalog as a file holds it: three tables.
#[derive(Clone, Default, Serialize, Deserialize)]
struct CatalogFile {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    materials: BTreeMap<Id, Material>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    coverings: BTreeMap<Id, Material>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    finishes: BTreeMap<Id, Material>,
}

impl From<CatalogFile> for Catalog {
    fn from(f: CatalogFile) -> Self {
        let mut c = Catalog::default();
        for (family, table) in [(Family::Material, f.materials), (Family::Covering, f.coverings), (Family::Finish, f.finishes)] {
            for (id, mut m) in table {
                if m.family() != family || m.kind.is_none() {
                    m.kind = family.kinds().first().copied();
                }
                c.insert(id, m);
            }
        }
        c
    }
}

impl From<Catalog> for CatalogFile {
    fn from(c: Catalog) -> Self {
        CatalogFile { materials: c.materials, coverings: c.coverings, finishes: c.finishes }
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

    /// Adds `m` to its family's table; a finish without a texture, which it never has (a
    /// file's is dropped: docs/decisions/0057-materials-on-the-definition-typed-sources.md).
    pub(crate) fn insert(&mut self, id: Id, mut m: Material) {
        if m.family() == Family::Finish {
            m.texture = None;
        }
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
