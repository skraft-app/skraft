//! « Mesurer une longueur » (docs/tools/measure-size.md#length): the length of the edges taken,
//! each counted once. A click near an edge takes it with those running on from it tangentially,
//! as « Arrondir » does; on a face, all its contour, its holes' too. Shift adds or takes off, a
//! drag takes the edges it passes over. Nothing of it is saved.

use std::sync::Arc;

use glam::{DAffine3, DVec2};
use skraft_i18n::{t, tp};
use skraft_kernel::Solid;
use skraft_model::{EntityPath, Id};

use super::kit::node_tool;
use super::kit::taken::{Aimed, Taking};
use super::kit::total::{around, write_total};
use super::{Cursor, Cx, MAGENTA, Preview, Tool, ToolInput, ToolKind, translucent};
use crate::draw::{Drawing, Pen};
use crate::infer::{EdgeHit, edge_at, edges_of, tangent_chain};
use crate::measured::{Measured, Of};
use crate::scene::{Owner, Piece};
use crate::tools::Command;

/// How strong the ink of an edge under the cursor is, next to one measured.
const HOVERED: f32 = 0.45;

/// An edge, as it was aimed at.
#[derive(Clone, Debug)]
struct Edge {
    hit: EdgeHit,
    /// Its solid then: once it changed, what was measured is no more.
    shape: Arc<Solid>,
}

impl PartialEq for Edge {
    fn eq(&self, o: &Self) -> bool {
        self.hit.edge == o.hit.edge && self.hit.piece == o.hit.piece && self.hit.path == o.hit.path
    }
}

/// The solid `piece` of `path` draws: a part's, or a body's of the open part; with its part.
fn solid_of(cx: &Cx<'_>, path: &EntityPath, piece: Piece) -> Option<(Id, Arc<Solid>)> {
    match piece {
        Piece::Shape => cx.doc.resolve_part(path).ok().map(|(part, p, _)| (part, p.shape().clone())),
        Piece::Blank(id) | Piece::Tool(id) => {
            let (part, level, _) = cx.doc.resolve_container(&cx.open_part_path()?).ok()?;
            Some((part, level.solid_of(level.child(id)?).clone()))
        }
        _ => None,
    }
}

impl Aimed for Edge {
    fn at(cx: &Cx<'_>, px: DVec2, sweeping: bool) -> Vec<Self> {
        let keep = |o: &Owner<'_>| node_tool::keeps(cx, o);
        let hits = match edge_at(cx.scene, cx.camera, cx.size, px, &keep, &|_| true, &keep) {
            Some(e) => tangent_chain(cx.scene, &e, &|_| true),
            // A drag crosses faces from one edge to the next.
            None if sweeping => vec![],
            None => {
                let Some(h) = cx.scene.pick_inferable(&cx.ray(px), keep) else { return vec![] };
                let Some((_, shape)) = solid_of(cx, &h.path, h.piece) else { return vec![] };
                edges_of(cx.scene, &h.path, h.piece, &shape.face_contour(h.face))
            }
        };
        let Some(shape) = hits.first().and_then(|h| solid_of(cx, &h.path, h.piece)).map(|s| s.1) else { return vec![] };
        hits.into_iter().map(|hit| Edge { hit, shape: shape.clone() }).collect()
    }

    fn piece(&self, cx: &Cx<'_>) -> Option<Measured> {
        let (part, shape) = solid_of(cx, &self.hit.path, self.hit.piece)?;
        let to_world: DAffine3 = match self.hit.piece {
            Piece::Shape => cx.doc.resolve_part(&self.hit.path).ok()?.2,
            _ => self.hit.transform,
        };
        // Moved, it is drawn no more where it was taken.
        (Arc::ptr_eq(&shape, &self.shape) && to_world.abs_diff_eq(self.hit.transform, 1e-9)).then(|| Measured {
            part,
            shape,
            to_world,
            of: Of::Edge(self.hit.edge),
        })
    }
}

/// Are `edges` all the contour of a face, and nothing else?
fn is_contour(edges: &[Edge]) -> bool {
    let Some(first) = edges.first() else { return false };
    let same = edges.iter().all(|e| e.hit.piece == first.hit.piece && e.hit.path == first.hit.path);
    same && first.shape.edge_faces(first.hit.edge).into_iter().any(|f| {
        let contour = first.shape.face_contour(f);
        contour.len() == edges.len() && edges.iter().all(|e| contour.contains(&e.hit.edge))
    })
}

#[derive(Default)]
pub struct MeasureLengthTool {
    edges: Taking<Edge>,
}

impl Tool for MeasureLengthTool {
    fn kind(&self) -> ToolKind {
        ToolKind::MeasureLength
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.edges.input(input, cx);
        vec![]
    }

    fn measured(&self, cx: &Cx<'_>) -> Vec<Arc<Solid>> {
        self.edges.pieces(cx).into_iter().map(|p| p.shape).collect()
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        let mut drawing = Drawing::default();
        let d = &mut cx.drawer(&mut drawing);
        let taken: Vec<&Edge> = self.edges.taken.iter().filter(|e| e.piece(cx).is_some()).collect();
        for e in self.edges.hovered() {
            d.pen(Pen::new(translucent(MAGENTA, HOVERED)).bold().lifted().blended()).polyline(&e.hit.drawn);
        }
        for e in &taken {
            d.pen(Pen::new(MAGENTA).bold().lifted()).polyline(&e.hit.drawn);
        }
        let bounds = around(taken.iter().flat_map(|e| e.hit.drawn.iter().copied()));
        write_total(d, cx, &self.edges.pieces(cx), bounds, |total| {
            let size = cx.units().measured_length(total.length);
            match taken.len() {
                _ if is_contour(&self.edges.taken) => t!("tool.measure_length.perimeter", size = size),
                1 => size,
                n => tp!("tool.measure_length.total", n, size = size),
            }
        });
        Preview { drawing, ..Default::default() }
    }

    fn status(&self, _: &Cx<'_>) -> String {
        match (self.edges.sweeping(), self.edges.taken.is_empty()) {
            (true, _) => t!("tool.measure_length.hint.sweep"),
            (false, true) => t!("tool.measure_length.hint.first"),
            (false, false) => t!("tool.measure_length.hint.more"),
        }
    }

    fn cursor(&self, cx: &Cx<'_>) -> Option<Cursor> {
        Some(if cx.shift_down { Cursor::SelectPlusMinus } else { Cursor::MeasureLength })
    }

    fn busy(&self) -> bool {
        self.edges.busy()
    }

    /// Esc during a drag leaves what was measured before it; then it clears that.
    fn back(&mut self) {
        if !self.edges.drop_drag() {
            self.reset();
        }
    }

    fn leave(&mut self) {
        self.edges.hover.clear();
    }

    fn reset(&mut self) {
        self.edges = Taking::default();
    }
}
