//! An assembly's occurrences and guides: where they stand, copied, moved, gathered in a new
//! assembly.

use glam::{DAffine3, DVec3};
use skraft_i18n::t;

use crate::document::{Assembly, ComponentKind, Document, Guide, Id, Occurrence, is_identity};
use crate::props::Props;
use crate::{Error, FastSet, Refusal, Result};

use super::{MAX_ARRAY, Outcome};

impl Document {
    /// Gathers the occurrences `entities` of `context` in a new assembly ([`Operation::MakeAssembly`]).
    pub(super) fn make_assembly(&mut self, context: Id, entities: &[Id], name: &Option<String>) -> Result<Outcome> {
        // The guides go along, where they stand.
        let (guides, entities) = &self.split_guides(context, entities)?;
        if entities.is_empty() {
            return Err(Error::Invalid(Refusal::EmptyAssembly));
        }
        let moved = self.occurrences_of(context, entities)?;
        let base = name.clone().unwrap_or_else(|| t!("default_name.assembly"));
        let assembly = self.insert_component(&base, name.is_some(), ComponentKind::Assembly(Assembly::new(moved)));
        // Its axes have their origin at the low corner of its content's bounds: the
        // content is moved by the opposite of that corner, the new occurrence by it, so
        // nothing moves in the context.
        let corner = self.component_bounds(assembly).map_or(DVec3::ZERO, |(lo, _)| lo);
        let to_axes = DAffine3::from_translation(-corner);
        for o in self.assembly_mut(assembly)?.occurrences_mut() {
            o.transform = to_axes * o.transform;
        }
        let taken: Vec<Guide> =
            self.component(context)?.guides.iter().filter(|g| guides.contains(&g.id)).map(|g| g.moved(g.id, &to_axes)).collect();
        self.component_mut(context)?.guides.retain(|g| !guides.contains(&g.id));
        self.component_mut(assembly)?.guides = taken;
        let id = self.fresh_id();
        let entities = id_set(entities);
        let ctx = self.assembly_mut(context)?;
        // The new occurrence stands where the first moved one stood, in the tree.
        let at = ctx.occurrences().iter().position(|o| entities.contains(&o.id)).unwrap_or(ctx.occurrences().len());
        ctx.occurrences_mut().retain(|o| !entities.contains(&o.id));
        let at = at.min(ctx.occurrences().len());
        ctx.occurrences_mut().insert(
            at,
            Occurrence {
                id,
                name: String::new(),
                component: assembly,
                transform: DAffine3::from_translation(corner),
                hidden: false,
                props: Props::default(),
            },
        );
        let gathered: Vec<Id> = entities.iter().copied().collect();
        self.links_gathered(context, &gathered, id);
        Ok(Outcome { created: vec![id], ..Outcome::default() })
    }

    /// `ids` split into the guides of `component` and the rest, each in the order given.
    pub(crate) fn split_guides(&self, component: Id, ids: &[Id]) -> Result<(Vec<Id>, Vec<Id>)> {
        let c = self.component(component)?;
        Ok(ids.iter().partition(|id| c.guide(**id).is_some()))
    }

    /// Moves the guides `ids` of `component` by the rigid `t`, in its axes.
    pub(super) fn move_guides(&mut self, component: Id, ids: &[Id], t: &DAffine3) -> Result<()> {
        if ids.is_empty() {
            return Ok(());
        }
        for g in &mut self.component_mut(component)?.guides {
            if ids.contains(&g.id) {
                g.shape = g.shape.transformed(t);
            }
        }
        Ok(())
    }

    /// Adds to `component`, for each transform of `steps`, a copy of its guides `ids` moved by
    /// it, with fresh ids; returns them in order.
    pub(super) fn copy_guides(&mut self, component: Id, ids: &[Id], steps: &[DAffine3]) -> Result<Vec<Id>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let sources: Vec<Guide> = self.component(component)?.guides.iter().filter(|g| ids.contains(&g.id)).cloned().collect();
        let mut copies = Vec::with_capacity(sources.len() * steps.len());
        for t in steps {
            for g in &sources {
                copies.push(g.moved(self.fresh_id(), t));
            }
        }
        let created = copies.iter().map(|g| g.id).collect();
        self.component_mut(component)?.guides.extend(copies);
        Ok(created)
    }

    /// Where the occurrences `ids` stand in `context`, in the context's order, each once;
    /// every id must be there.
    pub(super) fn positions_of(&self, context: Id, ids: &[Id]) -> Result<Vec<usize>> {
        let a = self.assembly(context)?;
        let mut at = if ids.len() * 8 <= a.occurrences().len() {
            // A few among many: looked up one by one, by the assembly's index.
            ids.iter().map(|id| a.position(*id).ok_or(Error::NotFound(*id))).collect::<Result<Vec<usize>>>()?
        } else {
            // Sets both ways: a selection can hold tens of thousands of occurrences.
            let wanted = id_set(ids);
            let at: Vec<usize> = a.occurrences().iter().enumerate().filter(|(_, o)| wanted.contains(&o.id)).map(|(i, _)| i).collect();
            if at.len() < wanted.len() {
                let present: FastSet<Id> = at.iter().map(|i| a.occurrences()[*i].id).collect();
                if let Some(&missing) = ids.iter().find(|id| !present.contains(id)) {
                    return Err(Error::NotFound(missing));
                }
            }
            at
        };
        at.sort_unstable();
        at.dedup();
        Ok(at)
    }

    /// Clones of the occurrences `ids` of `context`, in the context's order; every id must be
    /// there.
    pub(crate) fn occurrences_of(&self, context: Id, ids: &[Id]) -> Result<Vec<Occurrence>> {
        let at = self.positions_of(context, ids)?;
        let occurrences = self.assembly(context)?.occurrences();
        Ok(at.into_iter().map(|i| occurrences[i].clone()).collect())
    }

    /// Adds copies of `sources` (fresh ids, same components) to `context`, moved by `t`.
    pub(super) fn add_copies(&mut self, context: Id, sources: &[Occurrence], t: &DAffine3) -> Result<Vec<Id>> {
        let mut copies = Vec::with_capacity(sources.len());
        for s in sources {
            let id = self.fresh_id();
            copies.push(Occurrence { id, transform: *t * s.transform, ..s.clone() });
        }
        let created = copies.iter().map(|c| c.id).collect();
        self.assembly_mut(context)?.occurrences_mut().extend(copies);
        Ok(created)
    }
}

/// `ids` as a set, for lookups over a whole assembly.
pub(super) fn id_set(ids: &[Id]) -> FastSet<Id> {
    ids.iter().copied().collect()
}

/// Refuses `Copies` / `CopyBodies` doing nothing or too much, or not rigid.
pub(super) fn check_copies(moved: &DAffine3, placements: &[DAffine3]) -> Result<()> {
    if placements.len() > MAX_ARRAY as usize || (placements.is_empty() && is_identity(moved)) {
        return Err(Error::Invalid(Refusal::ArrayCount));
    }
    if !is_rigid(moved) || !placements.iter().all(is_rigid) {
        return Err(Error::Invalid(Refusal::NotRigid));
    }
    Ok(())
}

/// A move, a rotation and maybe a mirror: unit, square axes (docs/model/data-model.md).
pub(crate) fn is_rigid(t: &DAffine3) -> bool {
    let m = t.matrix3;
    let unit = |v: DVec3| (v.length_squared() - 1.0).abs() < 1e-9;
    unit(m.x_axis)
        && unit(m.y_axis)
        && unit(m.z_axis)
        && m.x_axis.dot(m.y_axis).abs() < 1e-9
        && m.y_axis.dot(m.z_axis).abs() < 1e-9
        && m.z_axis.dot(m.x_axis).abs() < 1e-9
        && t.translation.is_finite()
}
