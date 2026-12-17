//! A set of parts a two-step tool picks — the solid tools' targets or tools, « Empreindre »'s
//! parts gone through or sources (docs/tools/solid-tools.md) —, each with the point it was taken at,
//! where its step's badge goes (docs/ui/interface.md#steps-bar).

use glam::DVec3;
use skraft_model::EntityPath;

use crate::tools::StepBadge;

/// Once it holds more than one, or Shift added to it, it waits for Enter (OCL's `Selection`).
#[derive(Clone, Debug, Default)]
pub(in crate::tools) struct PartsPicked {
    pub paths: Vec<EntityPath>,
    /// Where each was taken (world), in the order of `paths`.
    points: Vec<DVec3>,
    pub gathering: bool,
}

impl PartsPicked {
    /// `path` added, taken at `point`, or taken out if it was in.
    pub fn toggle(&mut self, path: EntityPath, point: DVec3) {
        if let Some(i) = self.paths.iter().position(|p| *p == path) {
            self.paths.remove(i);
            self.points.remove(i);
        } else {
            self.paths.push(path);
            self.points.push(point);
            self.gathering |= self.paths.len() > 1;
        }
    }

    pub fn clear(&mut self) {
        *self = PartsPicked::default();
    }

    /// The badges on its parts of the step named `name` ([`crate::tools::Steps::name`]).
    pub fn badges(&self, name: String) -> impl Iterator<Item = StepBadge> + '_ {
        self.points.iter().map(move |at| StepBadge { at: *at, name: name.clone() })
    }
}
