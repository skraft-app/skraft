//! A panel's names: the source's faces and edges a paneling asks by their names, and the names
//! of the faces a panel is made with (docs/decisions/0078-generators-parts-made-from-a-source.md).

use std::collections::HashMap;

use glam::DAffine3;
use serde::{Deserialize, Serialize};
use solidcore_record::brep::Brep as Record;

use super::{Joint, PanelMesh, Paneling};
use crate::names::{EdgeName, FaceTag, InputNames, leaf_names};

/// The ids a panel's face names lie under: the source's faces its sides are made on keep their
/// names under [`PANEL_SOURCE`]; the face it lines and the face across are a box's `Bottom` and
/// `Top` under [`PANEL_LEVEL`]; a side on a zone given up to a neighbour, by its rank, under
/// [`PANEL_ZONE`].
pub const PANEL_SOURCE: u64 = 1;
pub const PANEL_LEVEL: u64 = 3;
pub const PANEL_ZONE: u64 = 4;

/// What [`crate::Task::Panel`] makes: the paneling, the source's faces and edges by name, and
/// which panel, in which axes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PanelTask {
    /// The faces lined, in order (a face the source no longer has, left out).
    pub faces: Vec<FaceTag>,
    /// Signed (mm): outward when positive.
    pub thickness: f64,
    pub joint: Joint,
    /// The edges whose joint is not `joint`, by name (an edge the source no longer has, left out).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub joints: Vec<(EdgeName, Joint)>,
    /// The face whose panel is made.
    pub key: FaceTag,
    /// The faces whose panels this one may be equal to, in order: the first equal is told
    /// ([`PanelMade::equal`]); a face gone or giving no panel passed by.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub candidates: Vec<FaceTag>,
    /// May an equal panel be a mirror of this one?
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mirrored: bool,
}

/// What [`crate::Task::Panel`] tells besides its solid: where the panel's axes lie in the
/// source's (OpenCutList's: blue on its face's outward normal, red along its longest edge), and
/// the first of its candidates it is equal to, with the placement laying that one on it.
/// By default its axes the source's and equal to none: what a stand-in or a face gone tells.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PanelMade {
    pub frame: DAffine3,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equal: Option<(usize, DAffine3)>,
}

/// The names of `r`'s faces, by record index, as `names` gives them.
pub fn source_tags(r: &Record, names: &InputNames) -> Vec<Vec<FaceTag>> {
    match names {
        InputNames::Recipe(recipe) => leaf_names(r, recipe.as_ref())
            .into_iter()
            .map(|n| n.into_iter().map(|face| FaceTag { path: Vec::new(), face }).collect())
            .collect(),
        InputNames::Map(map) | InputNames::Own(map) => (0..r.faces.len()).map(|i| map.get(i).cloned().unwrap_or_default()).collect(),
    }
}

impl PanelMesh {
    /// The paneling `task` asks, on this mesh whose faces are named `tags`: the faces and edges
    /// found by their names.
    pub fn paneling(&self, tags: &[Vec<FaceTag>], task: &PanelTask) -> Paneling {
        let face = |tag: &FaceTag| (0..tags.len()).find(|&f| !self.is_facet(f) && tags[f].contains(tag));
        let mut joints = HashMap::new();
        for (name, joint) in &task.joints {
            let pair = (0..tags.len())
                .flat_map(|a| (0..tags.len()).map(move |b| (a, b)))
                .find(|&(a, b)| a < b && name.matches(&tags[a], &tags[b]));
            if let Some((a, b)) = pair {
                for edge in self.edges_between(a, b) {
                    joints.insert(edge, *joint);
                }
            }
        }
        Paneling { faces: task.faces.iter().filter_map(face).collect(), thickness: task.thickness, joint: task.joint, joints }
    }
}
