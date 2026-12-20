//! Paths to an entity from the model's root: a guide's, an occurrence's or a body's, and what they
//! lead to in the document.

use glam::DAffine3;
use serde::{Deserialize, Serialize};

use crate::{Error, Result};

use super::{ComponentOccurrence, Document, Guide, Id, Part};

/// A guide in the scene (docs/tools/tape-measure.md): the occurrences from the root to the
/// component it belongs to — a module, or a part placed by the last one —, then its id. Two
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

/// An occurrence in the scene: the occurrences of modules leading to it from the root,
/// then the occurrence itself. Two occurrences of one module make two paths to the same part.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntityPath {
    /// Occurrence ids from the root, outermost first; empty for an occurrence of the root.
    pub occurrences: Vec<Id>,
    pub entity: Id,
    /// In the part `entity` places, the composition open (docs/model/bodies.md#compositions): the
    /// bodies leading to it, the part's own first, each a composition's. Empty: the part itself. Only
    /// the operations on bodies, and [`Document::resolve_container`], read it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub composition: Vec<Id>,
}

impl EntityPath {
    pub fn new(occurrences: Vec<Id>, entity: Id) -> Self {
        EntityPath { occurrences, entity, composition: Vec::new() }
    }

    pub fn root(entity: Id) -> Self {
        EntityPath::new(Vec::new(), entity)
    }

    /// This path into the composition `group` of its part.
    pub fn in_composition(mut self, composition: Vec<Id>) -> Self {
        self.composition = composition;
        self
    }

    /// Its occurrences from the root, the last one included: what [`EntityPath::from_chain`]
    /// reads.
    pub fn chain(&self) -> impl Iterator<Item = Id> + '_ {
        self.occurrences.iter().copied().chain([self.entity])
    }

    /// Its ids from the root: its [`EntityPath::chain`], then the compositions it leads into.
    pub fn ids(&self) -> impl Iterator<Item = Id> + '_ {
        self.chain().chain(self.composition.iter().copied())
    }

    /// This path to the part itself, out of any composition.
    pub fn part_path(&self) -> EntityPath {
        EntityPath::new(self.occurrences.clone(), self.entity)
    }

    /// The path `chain` (occurrences from the root, the last one included) names: the inverse
    /// of [`EntityPath::chain`].
    pub fn from_chain(chain: &[Id]) -> Option<Self> {
        let (last, rest) = chain.split_last()?;
        Some(EntityPath::new(rest.to_vec(), *last))
    }
}

impl Document {
    /// Does the occurrence path `occurrences` go through a module placed more than once — a
    /// change in the module it leads into then reaches other copies (outermost first: a copy
    /// of a module above makes those below it shared too)?
    pub fn shared_along(&self, occurrences: &[Id]) -> bool {
        (0..occurrences.len()).any(|k| {
            self.context_of(&occurrences[..k])
                .ok()
                .and_then(|c| self.module(c).ok())
                .and_then(|a| a.child(occurrences[k]))
                .is_some_and(|o| self.occurrence_count(o.component) > 1)
        })
    }

    /// The module an occurrence path leads into (the root for an empty path).
    pub fn context_of(&self, occurrences: &[Id]) -> Result<Id> {
        let mut at = self.root;
        for &i in occurrences {
            let o = self.module(at)?.child(i).ok_or(Error::NotFound(i))?;
            self.module(o.component)?;
            at = o.component;
        }
        Ok(at)
    }

    /// The component `occurrences` leads into — a module, or the part its last occurrence
    /// places — and its axes to the root's.
    pub fn component_at(&self, occurrences: &[Id]) -> Result<(Id, DAffine3)> {
        let Some((&last, parents)) = occurrences.split_last() else { return Ok((self.root, DAffine3::IDENTITY)) };
        let o = self.module(self.context_of(parents)?)?.child(last).ok_or(Error::NotFound(last))?;
        Ok((o.component, self.transform_of(parents)? * o.transform))
    }

    /// The guide `path` names, in its component's axes.
    pub fn resolve_guide(&self, path: &GuidePath) -> Result<&Guide> {
        let (c, _) = self.component_at(&path.occurrences)?;
        self.component(c)?.guide(path.guide).ok_or(Error::NotFound(path.guide))
    }

    /// From the axes of the module `occurrences` leads into to the root's.
    pub fn transform_of(&self, occurrences: &[Id]) -> Result<DAffine3> {
        let mut at = self.root;
        let mut t = DAffine3::IDENTITY;
        for &i in occurrences {
            let o = self.module(at)?.child(i).ok_or(Error::NotFound(i))?;
            t *= o.transform;
            at = o.component;
        }
        Ok(t)
    }

    /// The occurrence a path names.
    pub fn resolve(&self, path: &EntityPath) -> Result<&ComponentOccurrence> {
        let ctx = self.context_of(&path.occurrences)?;
        self.module(ctx)?.child(path.entity).ok_or(Error::NotFound(path.entity))
    }

    /// The part a path names, and its part-to-world transform.
    pub fn resolve_part(&self, path: &EntityPath) -> Result<(Id, &Part, DAffine3)> {
        let o = self.resolve(path)?;
        let part = self.part(o.component)?;
        Ok((o.component, part, self.transform_of(&path.occurrences)? * o.transform))
    }

    /// What `path` leads into: the part it places — its id, the part, part to world — or,
    /// when it names a composition (`path.composition`), that composition seen as a part (docs/model/bodies.md#compositions): its children as the part's children, its result as the shape, every body of
    /// the part, and composition to world.
    pub fn resolve_container(&self, path: &EntityPath) -> Result<(Id, std::borrow::Cow<'_, Part>, DAffine3)> {
        let (id, p, t) = self.resolve_part(path)?;
        if path.composition.is_empty() {
            return Ok((id, std::borrow::Cow::Borrowed(p), t));
        }
        // Through a part made, by its generated body: its generator's source, in the part's axes
        // (docs/decisions/0078-generators-parts-made-from-a-source.md).
        if let Some((generator, k, placed)) = self.sources_through(path).pop() {
            let source = self.source_of(generator).ok_or(Error::NotFound(generator))?;
            let rest = &path.composition[k + 1..];
            if rest.is_empty() {
                return Ok((id, std::borrow::Cow::Owned(source.clone()), t * placed));
            }
            let (def, inner) = source.composition_at(rest)?;
            let def = source.body(def).ok_or(Error::NotFound(path.entity))?;
            return Ok((id, std::borrow::Cow::Owned(source.composition_as_part(def)), t * placed * inner));
        }
        let (def, placed) = p.composition_at(&path.composition)?;
        let def = p.body(def).ok_or(Error::NotFound(path.entity))?;
        Ok((id, std::borrow::Cow::Owned(p.composition_as_part(def)), t * placed))
    }

    /// Where what `path` leads into lies in the axes of the part it places: a composition's
    /// placement there, a generator's source's through a part made (its placement undone,
    /// docs/decisions/0078-generators-parts-made-from-a-source.md); the identity for the part.
    pub fn container_in_part(&self, path: &EntityPath) -> Result<DAffine3> {
        let (_, _, part) = self.resolve_part(path)?;
        let (_, _, container) = self.resolve_container(path)?;
        Ok(part.inverse() * container)
    }

    /// Is the occurrence `id` of the module `context` a module's (can it be entered)?
    pub fn is_module_occurrence(&self, context: Id, id: Id) -> bool {
        self.module(context).ok().and_then(|a| a.child(id)).is_some_and(|o| self.module(o.component).is_ok())
    }
}
