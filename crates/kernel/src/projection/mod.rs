//! A solid seen flat along a direction, exactly (docs/model/projection.md): its outline, the
//! regions seen at each depth, and the machinings read on them, each with what is missing in the
//! part and what a tool runs over. Computed by [`Task::Project`](crate::Task::Project).

use glam::{DAffine3, DVec2, DVec3};
use serde::{Deserialize, Serialize};
pub use solidcore_record::Region2;

pub(crate) use flat::side;
pub use flat::{loop_bounds, loop_points};

#[cfg(feature = "engine")]
mod curved;
mod flat;
#[cfg(feature = "engine")]
mod machinings;
#[cfg(feature = "engine")]
mod read;
#[cfg(feature = "engine")]
mod slanted;
#[cfg(feature = "engine")]
mod tiling;

/// How to project a solid.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectionTask {
    /// Seen from its Z, laid on its X and Y (a frame of unit axes square to one another, in the
    /// solid's axes; left-handed when the solid is placed mirrored: seen so).
    pub frame: DAffine3,
    /// How far an open pocket's tool runs past the part's edge, mm; none: not at all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overflow: Option<f64>,
    /// The part's machining bodies (the job's inputs, placed in the solid's axes): what an open
    /// machining runs over is read on them first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<(u32, DAffine3)>,
}

/// A solid seen flat, in its frame's X and Y.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Projection {
    /// What it covers, its holes through left out.
    pub outline: Vec<Region2>,
    /// Its highest point, along the frame's Z.
    pub top: f64,
    /// From its highest point to its lowest.
    pub thickness: f64,
    /// What is seen, flat across the view, by depth under the highest point, the shallowest first.
    pub levels: Vec<Level>,
    /// The slanted planar faces seen, each at a depth of its own at each point.
    pub slopes: Vec<Slope>,
    /// The cones along the view seen: countersinks, chamfered rims, drills' tips.
    pub cones: Vec<Cone>,
    /// The other curved faces seen, rounds most often.
    pub rounds: Vec<Round>,
    /// The shallowest first, those through last.
    pub machinings: Vec<Machining>,
    /// Its whole round holes that do not run along the view.
    pub cross_bores: Vec<CrossBore>,
    pub missed: Missed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Level {
    pub depth: f64,
    pub regions: Vec<Region2>,
}

/// A slanted planar face seen flat: no machining of one depth.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slope {
    pub region: Region2,
    /// Its plane's depth at the frame's origin.
    pub depth: f64,
    /// How much deeper it gets along X and Y, mm for a mm.
    pub grade: DVec2,
}

impl Slope {
    pub fn depth_at(&self, p: DVec2) -> f64 {
        self.depth + self.grade.dot(p)
    }
}

/// A face on a cone along the view, seen flat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cone {
    pub region: Region2,
    pub centre: DVec2,
    /// The nearest and the farthest it gets from its axis: none at a drill's tip.
    pub radii: [f64; 2],
    /// Its cone's depth at the axis.
    pub apex: f64,
    /// How much deeper it gets away from the axis, mm for a mm: negative for a hollow one.
    pub grade: f64,
}

impl Cone {
    /// Its depth at `radius` from its axis.
    pub fn depth_at(&self, radius: f64) -> f64 {
        self.apex + self.grade * radius
    }

    /// Is it hollow (a countersink), rather than standing (a pin's chamfered end)?
    pub fn is_hollow(&self) -> bool {
        self.grade < 0.0
    }
}

/// A curved face on no cone along the view, seen flat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Round {
    pub region: Region2,
    /// Its shallowest and its deepest, by its mesh ([`DISPLAY_CHORD`](crate::DISPLAY_CHORD)).
    pub depths: [f64; 2],
    /// That mesh, seen flat: its Z the depth.
    pub mesh: Vec<[DVec3; 3]>,
}

impl Round {
    /// Its depth at `p`, by its mesh.
    pub fn depth_at(&self, p: DVec2) -> f64 {
        flat::on_mesh(&self.mesh, p).map_or(self.depths[0], |d| d.clamp(self.depths[0], self.depths[1]))
    }
}

/// What the projection does not tell of the solid: nothing when all are zero, the solid's volume
/// then being its outline's less what both sides take away.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Missed {
    /// The faces not along the view that could not be projected, by their rank in the solid (a
    /// curved one turned both ways that no plane cuts where it turns), the cross bores' apart.
    pub faces: Vec<u32>,
    /// The area of the faces turned to the view that others hide (an undercut), mm².
    pub hidden: f64,
}

/// A place cleared to one depth, whatever is deeper inside it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Machining {
    pub depth: f64,
    /// Right through the solid.
    pub through: bool,
    /// Does it reach the part's edge?
    pub open: bool,
    /// What is missing in the solid.
    pub trace: Region2,
    /// What clears it: one for each body drawn, one alone when none tells. They may overlap.
    pub cuts: Vec<Cut>,
}

/// One go of a machining's tool.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cut {
    /// What the tool runs over: never what the solid keeps at that depth.
    pub region: Region2,
    /// The round hole it is, a pocket otherwise.
    pub bore: Option<Bore>,
    pub source: ToolSource,
}

/// A round hole along the view.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bore {
    pub centre: DVec2,
    pub radius: f64,
    /// Does it run past the part's edge?
    pub over: bool,
}

/// Where a cut's region comes from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolSource {
    /// The part's own trace.
    Trace,
    /// The footprint of the machining body that makes it (by rank in [`ProjectionTask::tools`]).
    Body(u32),
    /// The circles its arcs lie on.
    Arcs,
    /// Its open sides moved past the edge, its walls carried on.
    Walls,
    /// An overflow was asked for, none could be made without biting the part: its own trace.
    Refused,
}

/// A round hole across the view, or at a slant (a dowel's in an edge), in the frame.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CrossBore {
    pub from: DVec3,
    pub axis: DVec3,
    pub radius: f64,
    pub length: f64,
}
