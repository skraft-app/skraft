//! A panel as the kernel makes it ([`crate::Task::Panel`]): the paneling computed on the source's
//! faces by their names, one panel built as an exact solid in its axes, its faces named so that a
//! round or a machining over it holds when the source changes
//! (docs/decisions/0078-generators-parts-made-from-a-source.md).

use std::collections::HashMap;

use glam::{DAffine3, DVec3};
use solidcore_record::brep::{Brep as Record, Loop};

use super::named::{PANEL_LEVEL, PANEL_SOURCE, PANEL_ZONE, PanelMade, PanelTask, source_tags};
use super::{PanelFace, PanelMesh, panels};
use crate::names::{FaceMap, FaceName, FaceTag, InputNames, under};
use crate::{Error, PolyFace, Polyhedron, Result, Solid};

/// The corners of record face `i`.
fn corners(r: &Record, i: usize) -> Vec<DVec3> {
    let mut out = Vec::new();
    for l in &r.faces[i].loops {
        if let Loop::Edges { edges } = l {
            for e in edges {
                let edge = &r.edges[e.edge as usize];
                out.push(DVec3::from_array(r.vertices[edge.vertices[if e.forward { 0 } else { 1 }] as usize].point));
            }
        }
    }
    out
}

impl Solid {
    /// Its mesh as the paneling reads it: its faces as they are when all are planar, else its
    /// curved faces cut in the facets of its display mesh.
    pub fn panel_mesh(&self) -> std::result::Result<(PanelMesh, Vec<u32>), super::SourceError> {
        match PanelMesh::from_record(self.record()) {
            Err(super::SourceError::Curved(_) | super::SourceError::CurvedEdge(_)) => {
                let display = self.display().map_err(|_| super::SourceError::Empty)?;
                PanelMesh::from_faceted(self.record(), &display.mesh)
            }
            r => r,
        }
    }

    /// The panel of `task.key` over this solid, its faces named by `names`: built in its own
    /// axes, its face map with it, and what [`PanelMade`] tells. Empty when the face is gone or
    /// gives no panel: an empty part, told (docs/model/bodies.md#empty-parts).
    pub fn panel_named(&self, names: &InputNames, task: &PanelTask) -> Result<(Solid, Option<FaceMap>, PanelMade)> {
        self.panel_named_on(&self.panel_mesh(), names, task)
    }

    /// [`Solid::panel_named`] on this solid's [`Solid::panel_mesh`] made already: a job's panels
    /// of one source share it (a curved source's facets cost the most of a panel's time).
    pub fn panel_named_on(
        &self,
        source: &std::result::Result<(PanelMesh, Vec<u32>), super::SourceError>,
        names: &InputNames,
        task: &PanelTask,
    ) -> Result<(Solid, Option<FaceMap>, PanelMade)> {
        let call = || "panel".to_string();
        let (mesh, records) = source.as_ref().map_err(|e| Error::Kernel { call: call(), message: format!("{e:?}") })?;
        let by_record = source_tags(self.record(), names);
        let tags: Vec<Vec<FaceTag>> = records.iter().map(|&r| by_record.get(r as usize).cloned().unwrap_or_default()).collect();
        let nothing = || Ok((Solid::empty(), None, PanelMade { frame: DAffine3::IDENTITY, equal: None }));
        let Some(key) = (0..tags.len()).find(|&f| !mesh.is_facet(f) && tags[f].contains(&task.key)) else {
            return nothing();
        };
        let paneling = mesh.paneling(&tags, task);
        let all = panels(&mesh, &paneling);
        let Some(panel) = all.iter().find(|p| p.face == key) else {
            return nothing();
        };
        // The first candidate equal to it.
        let equal = task.candidates.iter().enumerate().find_map(|(i, tag)| {
            let face = (0..tags.len()).find(|&f| !mesh.is_facet(f) && tags[f].contains(tag))?;
            let other = all.iter().find(|p| p.face == face)?;
            panel.congruent(other, task.mirrored).map(|t| (i, t))
        });
        let made = PanelMade { frame: panel.frame, equal };
        let (poly, kinds) = panel.polyhedron();
        let to_frame = panel.frame.inverse();
        let poly = Polyhedron {
            vertices: poly.vertices.iter().map(|p| to_frame.transform_point3(*p)).collect(),
            faces: poly.faces.iter().map(|f| PolyFace { normal: to_frame.transform_vector3(f.normal), loops: f.loops.clone() }).collect(),
        };
        let solid = Solid::from_polyhedron(&poly)?;
        // Each record face is the polyhedron's face holding all its corners.
        let r = solid.record();
        let mut zones = 0u32;
        let mut zone_rank: HashMap<usize, u32> = HashMap::new();
        let map: FaceMap = (0..r.faces.len())
            .map(|i| {
                let cs = corners(r, i);
                let found = poly.faces.iter().position(|f| {
                    cs.iter().all(|c| f.loops[0].iter().any(|&v| poly.vertices[v as usize].distance(*c) < super::geom::TOLERANCE))
                });
                match found.map(|j| (j, kinds[j])) {
                    Some((_, PanelFace::Ground)) => vec![FaceTag { path: vec![PANEL_LEVEL], face: FaceName::Bottom }],
                    Some((_, PanelFace::Up)) => vec![FaceTag { path: vec![PANEL_LEVEL], face: FaceName::Top }],
                    Some((_, PanelFace::Side(Some(f)))) => tags[f].iter().map(|t| under(&[PANEL_SOURCE], t)).collect(),
                    Some((j, PanelFace::Side(None))) => {
                        let rank = *zone_rank.entry(j).or_insert_with(|| {
                            zones += 1;
                            zones - 1
                        });
                        vec![FaceTag { path: vec![PANEL_ZONE], face: FaceName::Face(rank) }]
                    }
                    None => Vec::new(),
                }
            })
            .collect();
        Ok((solid, Some(map), made))
    }
}
