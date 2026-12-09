//! A module and the occurrences it places (docs/model/data-model.md).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

use glam::DAffine3;
use serde::{Deserialize, Serialize};

use crate::props::Props;

use crate::FastMap;

use super::Id;

/// A module: occurrences of other components.
///
/// Found by id through an index (id → position), dropped by any change to the list and built
/// again only once searched a few times since (a copy made to change one occurrence is not
/// indexed for a search or two; a clone keeps the index): a search per occurrence of a large
/// module stays linear in all, not quadratic. An occurrence's id never changes.
#[derive(Default, Serialize, Deserialize)]
pub struct Module {
    pub(super) occurrences: Vec<Occurrence>,
    /// The links between occurrences it holds, at any depth
    /// (docs/decisions/0055-linked-bodies-through-imprints.md).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) links: Vec<crate::Link>,
    /// The generators it holds (docs/decisions/0078-generators-parts-made-from-a-source.md).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) generators: Vec<crate::Generator>,
    #[serde(skip)]
    index: OnceLock<FastMap<Id, u32>>,
    /// Searches by scanning since the index was dropped.
    #[serde(skip)]
    scans: AtomicU32,
}

/// Below this many occurrences, a search scans them (cheaper than hashing).
const INDEXED_FROM: usize = 16;
/// Searches by scanning before the index is built.
const SCANS_BEFORE_INDEX: u32 = 4;

impl Module {
    pub fn new(occurrences: Vec<Occurrence>) -> Self {
        Module { occurrences, links: Vec::new(), generators: Vec::new(), index: OnceLock::new(), scans: AtomicU32::new(0) }
    }

    pub fn occurrences(&self) -> &[Occurrence] {
        &self.occurrences
    }

    /// The links it holds (docs/decisions/0055-linked-bodies-through-imprints.md).
    pub fn links(&self) -> &[crate::Link] {
        &self.links
    }

    pub(crate) fn links_mut(&mut self) -> &mut Vec<crate::Link> {
        &mut self.links
    }

    /// The generators it holds (docs/decisions/0078-generators-parts-made-from-a-source.md).
    pub fn generators(&self) -> &[crate::Generator] {
        &self.generators
    }

    pub(crate) fn generators_mut(&mut self) -> &mut Vec<crate::Generator> {
        &mut self.generators
    }

    /// The list, to change: the index is dropped.
    pub(crate) fn occurrences_mut(&mut self) -> &mut Vec<Occurrence> {
        self.index = OnceLock::new();
        self.scans = AtomicU32::new(0);
        &mut self.occurrences
    }

    pub fn occurrence(&self, id: Id) -> Option<&Occurrence> {
        self.position(id).map(|i| &self.occurrences[i])
    }

    /// The occurrence at `i` (its [`Module::position`]), to change but for its id: the
    /// index stays.
    pub(crate) fn occurrence_at_mut(&mut self, i: usize) -> &mut Occurrence {
        &mut self.occurrences[i]
    }

    pub(crate) fn occurrence_mut(&mut self, id: Id) -> Option<&mut Occurrence> {
        let i = self.position(id)?;
        Some(&mut self.occurrences[i])
    }

    pub(crate) fn position(&self, id: Id) -> Option<usize> {
        let scan = || self.occurrences.iter().position(|o| o.id == id);
        if self.occurrences.len() < INDEXED_FROM {
            return scan();
        }
        if self.index.get().is_none() && self.scans.fetch_add(1, Ordering::Relaxed) < SCANS_BEFORE_INDEX {
            return scan();
        }
        let index = self.index.get_or_init(|| self.occurrences.iter().enumerate().map(|(i, o)| (o.id, i as u32)).collect());
        index.get(&id).map(|i| *i as usize).filter(|i| self.occurrences[*i].id == id)
    }
}

impl Clone for Module {
    fn clone(&self) -> Self {
        Module {
            occurrences: self.occurrences.clone(),
            links: self.links.clone(),
            generators: self.generators.clone(),
            index: self.index.clone(),
            scans: AtomicU32::new(self.scans.load(Ordering::Relaxed)),
        }
    }
}

impl PartialEq for Module {
    fn eq(&self, other: &Self) -> bool {
        self.occurrences == other.occurrences && self.links == other.links && self.generators == other.generators
    }
}

impl std::fmt::Debug for Module {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Module")
            .field("occurrences", &self.occurrences)
            .field("links", &self.links)
            .field("generators", &self.generators)
            .finish()
    }
}

/// A component placed: one copy of a part or a module (docs/model/data-model.md).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Occurrence {
    pub id: Id,
    /// The copy's own name ("Gauche", "Droite"); may be empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    pub component: Id,
    /// From the component's axes to its module's: a move, a rotation, maybe a mirror; never
    /// a scale.
    pub transform: DAffine3,
    /// Hidden by the user (docs/tools/interaction.md): neither drawn, picked, inferred on nor framed, nor is
    /// anything under it — but while it is being edited, or with the hidden shown.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    /// Its typed properties (docs/model/properties.md).
    #[serde(default, skip_serializing_if = "Props::is_empty")]
    pub props: Props,
}
