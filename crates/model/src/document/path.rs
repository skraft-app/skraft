//! Paths to an entity from the model's root: a guide's, an occurrence's or a body's.

use serde::{Deserialize, Serialize};

use super::Id;

/// A guide in the scene (docs/tools/tape-measure.md): the occurrences from the root to the
/// component it belongs to — an assembly, or a part placed by the last one —, then its id. Two
/// occurrences of one component make two paths to the same guide.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GuidePath {
    /// Occurrence ids from the root, outermost first; empty for a guide of the model.
    pub occurrences: Vec<Id>,
    pub guide: Id,
}

impl GuidePath {
    pub fn new(occurrences: Vec<Id>, guide: Id) -> Self {
        GuidePath { occurrences, guide }
    }

    pub fn root(guide: Id) -> Self {
        GuidePath::new(Vec::new(), guide)
    }
}

/// An occurrence in the scene: the occurrences of assemblies leading to it from the root,
/// then the occurrence itself. Two occurrences of one assembly make two paths to the same part.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntityPath {
    /// Occurrence ids from the root, outermost first; empty for an occurrence of the root.
    pub occurrences: Vec<Id>,
    pub entity: Id,
    /// In the part `entity` places, the group of bodies open (docs/model/bodies.md#body-groups): the
    /// bodies leading to it, the part's own first, each a group's. Empty: the part itself. Only
    /// the operations on bodies, and [`Document::resolve_container`], read it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub group: Vec<Id>,
}

impl EntityPath {
    pub fn new(occurrences: Vec<Id>, entity: Id) -> Self {
        EntityPath { occurrences, entity, group: Vec::new() }
    }

    pub fn root(entity: Id) -> Self {
        EntityPath::new(Vec::new(), entity)
    }

    /// This path into the group of bodies `group` of its part.
    pub fn in_group(mut self, group: Vec<Id>) -> Self {
        self.group = group;
        self
    }

    /// This path to the part itself, out of any group.
    pub fn part_path(&self) -> EntityPath {
        EntityPath::new(self.occurrences.clone(), self.entity)
    }

    /// The path `chain` (occurrences from the root, the last one included) names.
    pub fn from_chain(chain: &[Id]) -> Option<Self> {
        let (last, rest) = chain.split_last()?;
        Some(EntityPath::new(rest.to_vec(), *last))
    }
}
