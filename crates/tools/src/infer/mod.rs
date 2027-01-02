//! Inferences (docs/tools/inferences.md): the point a tool takes under the cursor.
//!
//! Candidates come from the solids' exact snap features ([`Snaps`]), placed in the world by
//! each occurrence: endpoints, midpoints, thirds and centres; then — when the tool has a start point —
//! where a line through it crosses an edge, then the lines themselves (the context's red,
//! green and blue axes, parallel or perpendicular to the last straight edge hovered, tangent
//! or radial to the last arc); then points on edges, then the face under the cursor, then a
//! fallback plane. Within an aperture of [`APERTURE_PX`] the best kind wins, then the nearest
//! on screen, then the nearest to the eye; a point hidden behind the scene is skipped.
//!
//! A point hovered a while is **tracked**: its axes are inferred too, and where two lines of
//! different origins cross. The middle of two tracked points is a point to infer. The points
//! a tool has placed itself (the Prism's corners, not geometry yet) are endpoints, tracked
//! from the start. The geometry a tool draws itself (a profile's corners and sides while it is
//! edited) is inferred on as a solid's, its points tracked only when hovered a while.
//!
//! A **lock** (an arrow key, or Shift held on a line) keeps the point on one line: a feature
//! hovered is then projected onto it ("aligned with that corner"), an edge it crosses gives
//! the crossing.

mod crossings;
mod curves;
mod edges;
mod lines;
mod points;
#[cfg(test)]
mod tests;

use glam::{DAffine3, DVec2, DVec3};
use skraft_i18n::t;
use skraft_kernel::{Plane, Snaps};
use skraft_model::{EntityPath, GuideShape};

use crate::camera::{Camera, Projector, Ray};
use crate::scene::{DisplayScene, Hit, Owner, Piece, ray_box};
use crossings::{crossing, line_face};
use curves::kept_guides;
use lines::{Line, lines, on_line, two_lines};
use points::infer_points;

pub use edges::{EdgeHit, EdgesOn, edge_at, edges_of, tangent_chain};

/// How far from the cursor a feature is inferred (pixels).
pub const APERTURE_PX: f64 = 10.0;

/// How far from the cursor a third of an edge is inferred (pixels): narrower than
/// [`APERTURE_PX`], the edge stays easy to take between its points.
const THIRD_APERTURE_PX: f64 = 6.0;

/// How close (pixels, at the point's depth) a line must pass to an edge to cross it: two lines
/// in space seldom meet exactly.
const CROSSING_PX: f64 = 0.5;

/// Which line: through the start point, or through a tracked point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineKind {
    /// The context's axis `k` (0 red X, 1 green Y, 2 blue Z) through the start point.
    Axis(usize),
    /// The context's axis `k` through a tracked point.
    TrackedAxis(usize),
    /// Parallel to the last straight edge hovered.
    Parallel,
    /// Perpendicular to the last straight edge hovered, in the tool's plane.
    Perpendicular,
    /// Parallel to the tangent of the last arc hovered, where it was hovered.
    Tangent,
    /// Along the radius of the last arc hovered, where it was hovered.
    Radial,
    /// A guide line of the document (docs/tools/tape-measure.md).
    Guide,
    /// The axis `k` of the context's axes, as drawn: through their origin.
    ModelAxis(usize),
    /// The line the tool draws itself (the « Tournage » axis, [`Query::tool_line`]).
    Tool,
}

/// An axis's colour, as its name says it.
fn axis_name(k: usize) -> String {
    match k {
        0 => t!("infer.axis.red"),
        1 => t!("infer.axis.green"),
        _ => t!("infer.axis.blue"),
    }
}

/// The tooltip of two things crossing: `first` starts it, `second` follows, each language
/// writing them its way.
fn crossing_label(first: String, second: String) -> String {
    t!("infer.crossing", first = first, second = second)
}

impl LineKind {
    /// A line of the scene itself — a guide, an axis as drawn —, not one a tool's point
    /// gives: it is drawn depth-tested (not inferred where hidden), and it is an edge to refer
    /// to (the tape offsets a guide from it).
    pub const fn is_fixed(self) -> bool {
        matches!(self, LineKind::Guide | LineKind::ModelAxis(_) | LineKind::Tool)
    }

    /// The line's name starting a crossing.
    fn first_name(self) -> String {
        match self {
            LineKind::Axis(k) | LineKind::ModelAxis(k) => match k {
                0 => t!("infer.first.line.axis.red"),
                1 => t!("infer.first.line.axis.green"),
                _ => t!("infer.first.line.axis.blue"),
            },
            LineKind::TrackedAxis(k) => match k {
                0 => t!("infer.first.line.tracked_axis.red"),
                1 => t!("infer.first.line.tracked_axis.green"),
                _ => t!("infer.first.line.tracked_axis.blue"),
            },
            LineKind::Parallel => t!("infer.first.line.parallel"),
            LineKind::Perpendicular => t!("infer.first.line.perpendicular"),
            LineKind::Tangent => t!("infer.first.line.tangent"),
            LineKind::Radial => t!("infer.first.line.radial"),
            LineKind::Guide => t!("infer.first.line.guide"),
            LineKind::Tool => t!("infer.first.line.tool"),
        }
    }

    /// The line's name after a crossing's first.
    fn second_name(self) -> String {
        match self {
            LineKind::Axis(k) | LineKind::ModelAxis(k) => t!("infer.second.line.axis", axis = axis_name(k)),
            LineKind::TrackedAxis(k) => t!("infer.second.line.tracked_axis", axis = axis_name(k)),
            LineKind::Parallel => t!("infer.second.line.parallel"),
            LineKind::Perpendicular => t!("infer.second.line.perpendicular"),
            LineKind::Tangent => t!("infer.second.line.tangent"),
            LineKind::Radial => t!("infer.second.line.radial"),
            LineKind::Guide => t!("infer.second.line.guide"),
            LineKind::Tool => t!("infer.second.line.tool"),
        }
    }

    fn on_label(self) -> String {
        match self {
            LineKind::Axis(k) => t!("infer.on_line.axis", axis = axis_name(k)),
            LineKind::TrackedAxis(k) => t!("infer.on_line.tracked_axis", axis = axis_name(k)),
            LineKind::Parallel => t!("infer.on_line.parallel"),
            LineKind::Perpendicular => t!("infer.on_line.perpendicular"),
            LineKind::Tangent => t!("infer.on_line.tangent"),
            LineKind::Radial => t!("infer.on_line.radial"),
            LineKind::Guide => t!("infer.on_guide"),
            LineKind::ModelAxis(k) => t!("infer.on_line.axis", axis = axis_name(k)),
            LineKind::Tool => t!("infer.on_line.tool"),
        }
    }

    /// The axis it runs along, if any (its colour).
    pub fn axis(self) -> Option<usize> {
        match self {
            LineKind::Axis(k) | LineKind::TrackedAxis(k) | LineKind::ModelAxis(k) => Some(k),
            _ => None,
        }
    }
}

/// What kind of point was inferred, best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InferKind {
    /// A vertex: the end of an edge.
    Endpoint,
    /// A guide point.
    GuidePoint,
    /// The middle of a straight edge or of an arc.
    Midpoint,
    /// A point at one or two thirds of a straight edge or of an arc.
    Third,
    /// The middle of the two tracked points: built from them, it is not tracked itself.
    TrackedMiddle,
    /// A corner of the box of what the tool takes (docs/tools/inferences.md#selection-box).
    BoxCorner,
    /// The centre of an arc, a circle or an ellipse.
    Center,
    /// The origin of the context being edited.
    Origin,
    /// Where a line crosses an edge (a point built from both).
    OnEdgeAndLine(LineKind),
    /// Where two lines of different origins cross.
    OnTwoLines(LineKind, LineKind),
    /// Where a line crosses a guide circle.
    OnGuideAndLine(LineKind),
    /// Where a guide circle crosses an edge.
    OnGuideAndEdge,
    /// Where two guide circles cross.
    OnTwoGuides,
    /// Where edges of two solids cross.
    OnTwoEdges,
    /// Where an edge pierces the (planar) face of another solid under the cursor.
    OnEdgeAndFace,
    /// Where a line pierces the (planar) face under the cursor.
    OnFaceAndLine(LineKind),
    /// On a line.
    OnLine(LineKind),
    /// On a guide circle (a guide line gives `OnLine(LineKind::Guide)`).
    OnGuide,
    /// A point on an edge.
    OnEdge,
    /// A point on the face under the cursor.
    OnFace,
    /// Nothing under the cursor: the nearest node of the grid, on its plane
    /// (docs/render/look.md#grid).
    OnGrid,
    /// Nothing under the cursor: a point of the tool's fallback plane.
    OnPlane,
}

/// How many ranks [`InferKind::rank`] gives.
const RANKS: usize = InferKind::OnPlane.rank() + 1;

impl InferKind {
    /// Its priority, best first (0); kinds of one rank are equals.
    const fn rank(self) -> usize {
        match self {
            InferKind::Endpoint | InferKind::GuidePoint => 0,
            InferKind::Midpoint | InferKind::TrackedMiddle | InferKind::BoxCorner | InferKind::Center | InferKind::Origin => 1,
            InferKind::Third
            | InferKind::OnEdgeAndLine(_)
            | InferKind::OnTwoLines(..)
            | InferKind::OnGuideAndLine(_)
            | InferKind::OnGuideAndEdge
            | InferKind::OnTwoGuides
            | InferKind::OnTwoEdges
            | InferKind::OnEdgeAndFace
            | InferKind::OnFaceAndLine(_) => 2,
            InferKind::OnLine(l) if l.is_fixed() => 3,
            InferKind::OnGuide => 3,
            InferKind::OnEdge => 4,
            // A line a point gives (the start point's, a tracked point's) comes after the
            // edge hovered: an edge through that point is followed, not its axis.
            InferKind::OnLine(_) => 5,
            InferKind::OnFace => 6,
            InferKind::OnGrid => 7,
            InferKind::OnPlane => 8,
        }
    }

    /// A point of the geometry (endpoint, midpoint, third, centre, origin) or the middle of the
    /// tracked points.
    pub fn is_point(self) -> bool {
        self.rank() <= 1 || self == InferKind::Third
    }

    /// A place by itself, whatever the line or the plane it is read on: a point, or where two
    /// things cross. Else a point slides on what it is inferred on.
    pub fn is_place(self) -> bool {
        self.rank() <= InferKind::Third.rank()
    }

    /// A point that can be tracked: a point of the geometry, or where curves of the scene
    /// cross (edges, faces, guides, the axes as drawn: a point that does not hang on the tool's
    /// start point). The middle of the tracked points is not, it would replace one of the two it
    /// stands on.
    pub fn is_trackable(self) -> bool {
        match self {
            InferKind::TrackedMiddle => false,
            InferKind::OnTwoEdges | InferKind::OnEdgeAndFace | InferKind::OnGuideAndEdge | InferKind::OnTwoGuides => true,
            InferKind::OnEdgeAndLine(l) | InferKind::OnGuideAndLine(l) | InferKind::OnFaceAndLine(l) => l.is_fixed(),
            InferKind::OnTwoLines(a, b) => a.is_fixed() && b.is_fixed(),
            k => k.is_point(),
        }
    }

    /// Where curves or faces of the scene cross: drawn as a cross.
    pub fn is_intersection(self) -> bool {
        matches!(self, InferKind::OnTwoEdges | InferKind::OnEdgeAndFace | InferKind::OnFaceAndLine(_))
    }

    /// A point the geometry or a line gives, not just somewhere on a face or a plane: what a
    /// tool should take as is, even off its working plane.
    pub fn is_feature(self) -> bool {
        self.rank() <= InferKind::OnLine(LineKind::Axis(0)).rank()
    }

    /// The (first) line the point is on, if any.
    pub fn line(self) -> Option<LineKind> {
        match self {
            InferKind::OnLine(l)
            | InferKind::OnEdgeAndLine(l)
            | InferKind::OnTwoLines(l, _)
            | InferKind::OnGuideAndLine(l)
            | InferKind::OnFaceAndLine(l) => Some(l),
            _ => None,
        }
    }

    /// The tooltip (empty: none).
    pub fn label(self) -> String {
        match self {
            InferKind::Endpoint => t!("infer.endpoint"),
            InferKind::GuidePoint => t!("infer.guide_point"),
            InferKind::Midpoint => t!("infer.midpoint"),
            InferKind::Third => t!("infer.third"),
            InferKind::TrackedMiddle => t!("infer.tracked_middle"),
            InferKind::BoxCorner => t!("infer.box_corner"),
            InferKind::Center => t!("infer.center"),
            InferKind::Origin => t!("infer.origin"),
            InferKind::OnEdgeAndLine(l) => crossing_label(t!("infer.first.edge"), l.second_name()),
            InferKind::OnTwoLines(a, b) => crossing_label(a.first_name(), b.second_name()),
            InferKind::OnGuideAndLine(l) => crossing_label(t!("infer.first.guide"), l.second_name()),
            InferKind::OnGuideAndEdge => crossing_label(t!("infer.first.guide"), t!("infer.second.edge")),
            InferKind::OnTwoGuides => crossing_label(t!("infer.first.guide"), LineKind::Guide.second_name()),
            InferKind::OnTwoEdges => crossing_label(t!("infer.first.edge"), t!("infer.second.edge")),
            InferKind::OnEdgeAndFace => crossing_label(t!("infer.first.edge"), t!("infer.second.face")),
            InferKind::OnFaceAndLine(l) => crossing_label(t!("infer.first.face"), l.second_name()),
            InferKind::OnLine(l) => l.on_label(),
            InferKind::OnGuide => t!("infer.on_guide"),
            InferKind::OnEdge => t!("infer.on_edge"),
            InferKind::OnFace => t!("infer.on_face"),
            InferKind::OnGrid => t!("infer.on_grid"),
            InferKind::OnPlane => String::new(),
        }
    }

    /// The tooltip of a point of this kind on a locked line, aligned on a feature of the kind
    /// `on` ([`Inference::aligned`]).
    pub fn aligned_label(self, on: InferKind) -> String {
        let feature = match on {
            InferKind::Endpoint => t!("infer.aligned_on.endpoint"),
            InferKind::GuidePoint => t!("infer.aligned_on.guide_point"),
            InferKind::Midpoint => t!("infer.aligned_on.midpoint"),
            InferKind::Third => t!("infer.aligned_on.third"),
            InferKind::TrackedMiddle => t!("infer.aligned_on.tracked_middle"),
            InferKind::BoxCorner => t!("infer.aligned_on.box_corner"),
            InferKind::Center => t!("infer.aligned_on.center"),
            InferKind::Origin => t!("infer.aligned_on.origin"),
            InferKind::OnEdgeAndLine(_)
            | InferKind::OnTwoLines(..)
            | InferKind::OnGuideAndLine(_)
            | InferKind::OnGuideAndEdge
            | InferKind::OnTwoGuides
            | InferKind::OnTwoEdges
            | InferKind::OnEdgeAndFace
            | InferKind::OnFaceAndLine(_) => t!("infer.aligned_on.crossing"),
            InferKind::OnEdge => t!("infer.aligned_on.edge"),
            InferKind::OnGuide | InferKind::OnLine(LineKind::Guide) => t!("infer.aligned_on.guide"),
            InferKind::OnLine(LineKind::Tool) => t!("infer.aligned_on.tool"),
            InferKind::OnLine(l) if let Some(k) = l.axis() => t!("infer.aligned_on.axis", axis = axis_name(k)),
            // Nothing a line aligns on.
            InferKind::OnLine(_) | InferKind::OnFace | InferKind::OnGrid | InferKind::OnPlane => return self.label(),
        };
        t!("infer.aligned", line = self.label(), feature = feature)
    }
}

/// The edge a point was inferred on, as a reference for the next lines (world, unit vectors).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EdgeRef {
    /// A straight edge's direction.
    Straight(DVec3),
    /// An arc where the point is: its tangent there, and its radius (from the centre out);
    /// its centre and radius length (a concentric guide's).
    Arc { tangent: DVec3, radial: DVec3, center: DVec3, radius: f64 },
}

/// A curve of the scene a point lies on, as it is drawn (world): what an [`EdgeRef`] is taken
/// from, shown when a tool refers to it (the tape's guide offset from it).
#[derive(Clone, Debug, PartialEq)]
pub enum Curve {
    /// A straight edge, end to end.
    Segment(DVec3, DVec3),
    /// An arc (or an ellipse's) as a polyline.
    Arc(Vec<DVec3>),
    /// A guide: drawn as it is, its dashes where they are.
    Guide(GuideShape),
    /// An axis as drawn: the line through `origin` along `dir` (unit).
    Axis { origin: DVec3, dir: DVec3 },
}

/// The point inferred under the cursor.
#[derive(Clone, Debug, PartialEq)]
pub struct Inference {
    /// World point.
    pub point: DVec3,
    pub kind: InferKind,
    /// The solid the point belongs to (none for the origin, a line and the fallback plane).
    pub path: Option<EntityPath>,
    /// What the cursor's ray hits, whatever was inferred: tools orient themselves on its face.
    pub hit: Option<Hit>,
    /// For a point on a line: the line (its origin, unit direction).
    pub line: Option<(DVec3, DVec3)>,
    /// For a point where two lines cross: the second.
    pub line2: Option<(DVec3, DVec3)>,
    /// For a point of a straight edge or of an arc: the edge there (the next parallel,
    /// perpendicular or tangent inference refers to it).
    pub edge: Option<EdgeRef>,
    /// The curve `edge` is taken from, as drawn (an edge, a guide, an axis).
    pub curve: Option<Curve>,
    /// For a point on a locked line, taken from a feature hovered off it: that feature's point
    /// and kind, marked too. None where it fixes no place along the line (an edge askew to it:
    /// the point slides with the cursor).
    pub aligned: Option<(DVec3, InferKind)>,
    /// For a point where two curves cross — edges, guides, the axes as drawn —: each of them
    /// there, as `edge` would give it, with the curve itself (the tape's guide from a crossing
    /// picks one). Not a reference for the next lines: `edge` stays empty.
    pub crossed: Vec<(EdgeRef, Curve)>,
}

/// A world point a pilot meant at a pixel (`tool.input` at a world point,
/// docs/control-protocol.md#tool-input-and-the-view).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PilotPoint {
    /// The pixel the point was given at.
    pub px: DVec2,
    /// The world point meant.
    pub at: DVec3,
    /// Inferred as the pixel infers (an endpoint, an axis, a face before it), the point taken
    /// only where the inference lands on it; otherwise the point itself, whatever is inferred
    /// near it.
    pub snap: bool,
}

impl Inference {
    /// Does it tell a place along `dir` (OCL's `_stretch_ip_stable_along?`): a point (of the
    /// geometry, or where two things cross: guides, axes, edges, faces), an edge, a guide or a line
    /// across it, a face facing it? Elsewhere a point dragged along `dir` slides with the
    /// cursor. Stretch's grips and handles (docs/tools/stretch.md), Taper's slope grip
    /// (docs/tools/taper.md#the-slope-grip).
    pub fn tells_place_along(&self, dir: DVec3) -> bool {
        let across = |v: DVec3| v.dot(dir).abs() < 1e-6;
        match self.kind {
            k if k.is_place() => true,
            InferKind::OnLine(_) => self.line.is_some_and(|(_, l)| across(l)),
            InferKind::OnEdge | InferKind::OnGuide => match self.edge {
                Some(EdgeRef::Straight(e)) => across(e),
                // An arc (or a guide circle) in a plane across the axis.
                Some(EdgeRef::Arc { tangent, radial, .. }) => across(tangent) && across(radial),
                None => false,
            },
            InferKind::OnFace => self.hit.as_ref().is_some_and(|h| h.normal.cross(dir).length() < 1e-6),
            _ => false,
        }
    }

    /// What a pilot's point gives at its pixel, the pixel inferring `self` there: `self` at the
    /// point itself when `self` lands within `tol` of it (its kind, edge and lines kept); else,
    /// unless it snaps, the point itself, on the face hit when it lies on its plane, else on
    /// none. A point kept on a line or a plane (`constrained`: an axis lock, a protractor)
    /// stays inferred. **Why:** at a world point near an axis or an endpoint, or in empty
    /// space, the pixel's inference took another point (a table leg's corner on the red axis,
    /// a stool's seat on the ground; 2026-12-19).
    pub fn piloted(mut self, pilot: &PilotPoint, tol: f64, constrained: bool) -> Self {
        if self.point.distance(pilot.at) <= tol {
            self.point = pilot.at;
            return self;
        }
        if pilot.snap || constrained {
            return self;
        }
        let on_hit = self.hit.take().filter(|h| (pilot.at - h.point).dot(h.normal).abs() <= tol);
        match on_hit {
            Some(h) => Self::at(pilot.at, InferKind::OnFace, Some(h.path.clone()), Some(h), None),
            None => Self::at(pilot.at, InferKind::OnPlane, None, None, None),
        }
    }

    /// A point on no line: of the geometry, of a face or of the fallback plane.
    fn at(point: DVec3, kind: InferKind, path: Option<EntityPath>, hit: Option<Hit>, edge: Option<(EdgeRef, Curve)>) -> Self {
        let (edge, curve) = edge.unzip();
        Inference { point, kind, path, hit, line: None, line2: None, edge, curve, aligned: None, crossed: Vec::new() }
    }

    /// A point of the box of what the tool takes, `hit` being what the ray hits.
    pub(crate) fn on_box(point: DVec3, kind: InferKind, hit: Option<Hit>) -> Self {
        Self::at(point, kind, None, hit, None)
    }

    /// A point on the line `a`, and on `b` where two lines cross (those fixed then crossed).
    fn on_lines(point: DVec3, kind: InferKind, path: Option<EntityPath>, hit: Option<Hit>, a: &Line, b: Option<&Line>) -> Self {
        let crossed = b.map_or_else(Vec::new, |b| [a, b].iter().filter_map(|l| l.as_ref()).collect());
        let (line, line2) = (Some((a.origin, a.dir)), b.map(|b| (b.origin, b.dir)));
        Inference { point, kind, path, hit, line, line2, edge: None, curve: None, aligned: None, crossed }
    }
}

/// A lock: the point stays on this line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lock {
    /// Where the line passes; `None`: the tool's start point.
    pub origin: Option<DVec3>,
    /// Unit direction.
    pub dir: DVec3,
    pub line: LineKind,
}

/// What a tool asks for.
#[derive(Clone, Copy)]
pub struct Query<'a> {
    /// The geometry to infer on (and that may hide others), e.g. all but what is moving.
    pub keep: &'a dyn Fn(&Owner<'_>) -> bool,
    /// Where the point falls when nothing is under the cursor: world point and normal.
    pub plane: (DVec3, DVec3),
    /// A point offered as [`InferKind::Origin`] (world).
    pub origin: Option<DVec3>,
    /// The axes are drawn: their lines through `origin` are inferred on.
    pub model_axes: bool,
    /// The tool's start point: lines are inferred through it.
    pub from: Option<DVec3>,
    /// Points tracked (hovered a while): their axes are inferred too.
    pub tracked: &'a [DVec3],
    /// Only lines lying in `plane` (the rotate tool's protractor).
    pub in_plane: bool,
    /// The context's axes, in the world.
    pub axes: [DVec3; 3],
    /// The last edge hovered (straight or arc).
    pub reference: Option<EdgeRef>,
    /// Keeps the point on this line.
    pub lock: Option<Lock>,
    /// A line the tool draws itself (origin, unit direction; world): inferred on as the axes
    /// as drawn, its origin as an endpoint.
    pub tool_line: Option<(DVec3, DVec3)>,
    /// The corners of the box of what the tool takes (world), offered as [`InferKind::BoxCorner`].
    pub box_corners: &'a [DVec3],
    /// The points the tool has placed itself (world; the Prism's corners): offered as
    /// endpoints, their axes inferred as a tracked point's.
    pub tool_points: &'a [DVec3],
    /// The geometry the tool draws itself (world): inferred on as a solid's features (its
    /// points tracked only when hovered a while), on no solid.
    pub tool_snaps: Option<&'a Snaps>,
    /// The grid, when shown: a point falling on its plane snaps to its nodes.
    pub grid: Option<crate::grid::Grid>,
}

/// Where one of `others` (a line of the scene, an axis of a tracked point or of a point the
/// tool placed) crosses the locked line `l` and is `seen`, nearest on screen within the
/// aperture to `at` (the cursor's point on the line, so that it runs along it): the point,
/// and that other line.
fn locked_crossing<'a>(
    camera: &Camera,
    size: DVec2,
    screen: &Projector,
    at: DVec2,
    l: &Line,
    others: impl Iterator<Item = &'a Line>,
    seen: impl Fn(&Line, DVec3) -> bool,
) -> Option<(DVec3, Line)> {
    let tol = |p: DVec3| camera.world_per_pixel(size, p) * CROSSING_PX;
    others
        .filter_map(|&t| {
            let p = lines::lines_meet(l, &t, tol)?;
            // Through the locked line's origin: the start point, nothing to align on.
            if l.starts_at(p, tol(p)) {
                return None;
            }
            let dist = screen.project(p)?.distance(at);
            (dist <= APERTURE_PX && seen(&t, p)).then_some((dist, p, t))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, p, t)| (p, t))
}

/// The one of `lines` nearest the cursor on screen, within the aperture, where it is `seen`:
/// the point it gives, and that line.
fn line_under<'a>(
    camera: &Camera,
    size: DVec2,
    screen: &Projector,
    px: DVec2,
    hit: Option<&Hit>,
    lines: impl Iterator<Item = &'a Line>,
    seen: impl Fn(&Line, DVec3) -> bool,
) -> Option<(DVec3, Line)> {
    let ray = camera.ray(px, size);
    let mut best: Option<(f64, DVec3, Line)> = None;
    // A line seen nearly end on is a point on screen: its "nearest point" runs off anywhere.
    for l in lines.filter(|l| !end_on(&ray, l)) {
        let p = on_line(&ray, screen, px, l, hit);
        let Some(s) = screen.project(p) else { continue };
        // Every line a point gives passes through its origin: there, none means anything.
        if !l.kind.is_fixed() && screen.project(l.origin).is_some_and(|o| o.distance(s) < APERTURE_PX) {
            continue;
        }
        let dist = s.distance(px);
        if dist <= APERTURE_PX && seen(l, p) && best.as_ref().is_none_or(|b| dist < b.0) {
            best = Some((dist, p, *l));
        }
    }
    best.map(|(_, p, l)| (p, l))
}

/// The nearest of `found` (screen distance, point); at equal distance, the first.
fn nearest(found: impl IntoIterator<Item = (f64, Inference)>) -> Option<(f64, Inference)> {
    found.into_iter().reduce(|a, b| if b.0 < a.0 { b } else { a })
}

/// Is the line `l` seen nearly end on along `ray`?
fn end_on(ray: &Ray, l: &Line) -> bool {
    l.dir.dot(ray.dir).abs() > 0.995
}

/// The point inferred at `px`; `None` only when nothing is under the cursor and the ray
/// misses the fallback plane.
pub fn infer(scene: &DisplayScene, camera: &Camera, size: DVec2, px: DVec2, q: &Query<'_>) -> Option<Inference> {
    let base = infer_points(scene, camera, size, px, q);
    let ray = camera.ray(px, size);
    let screen = camera.projector(size);
    let hit = base.as_ref().and_then(|b| b.hit.clone());
    // The lines of the scene are drawn depth-tested: not inferred on where they are hidden.
    let seen = |l: &Line, p: DVec3| !l.kind.is_fixed() || visible(scene, camera, size, &screen, p, q);
    let dist = |p: DVec3| screen.project(p).map_or(f64::INFINITY, |s| s.distance(px));
    let all = lines(q, &kept_guides(scene, q));
    // The points built near the cursor, with their distance on screen: by the geometry (a
    // third, two edges, a guide circle across an edge…), or by one of `lines` with an edge,
    // another line or the face under the cursor. The nearest wins; at equal distance, the
    // geometry's, then in that order.
    let built_over = |lines: &[Line]| -> Option<(f64, Inference)> {
        let geometry = base.as_ref().filter(|b| b.kind.rank() == InferKind::Third.rank());
        let mut builds: Vec<(f64, Inference)> = geometry.map(|b| (dist(b.point), b.clone())).into_iter().collect();
        if let Some(c) = crossing(scene, camera, size, &screen, px, q, lines) {
            let l = lines[c.line];
            builds.push((dist(c.point), c.inference(&l, hit.clone())));
        }
        if let Some((d, p, i, j)) = two_lines(camera, size, &screen, px, lines, seen) {
            let (a, b) = (&lines[i], &lines[j]);
            builds.push((d, Inference::on_lines(p, InferKind::OnTwoLines(a.kind, b.kind), None, hit.clone(), a, Some(b))));
        }
        if let Some(h) = &hit
            && let Some((d, p, k)) = line_face(scene, camera, size, &screen, px, q, h, lines)
        {
            builds.push((d, on_face_and_line(p, &lines[k], hit.clone())));
        }
        nearest(builds)
    };
    // A line seen nearly end on is a point on screen, what crosses it anywhere along it; a
    // guide's crossings are kept: seen as a point, it is aimed at as one.
    let crossable = |l: &&Line| !end_on(&ray, l) || l.kind == LineKind::Guide;

    if let Some(lock) = q.lock
        && let Some(origin) = lock.origin.or(q.from)
    {
        let l = Line { origin, dir: lock.dir, kind: lock.line, source: 0 };
        // The point of the line nearest to `p`, a point of the feature `on` when that fixes it.
        let aligned = |p: DVec3, on: Option<InferKind>| {
            let point = origin + l.dir * (p - origin).dot(l.dir);
            let i = Inference::on_lines(point, InferKind::OnLine(l.kind), None, hit.clone(), &l, None);
            Inference { aligned: on.map(|k| (p, k)), ..i }
        };
        let crossed_at = |p: DVec3, t: &Line| Inference::on_lines(p, InferKind::OnTwoLines(l.kind, t.kind), None, hit.clone(), &l, Some(t));
        // Where a line of the scene or a tracked point's axis crosses the locked line, near `at`.
        let crossed = |at: DVec2| {
            let others = all.iter().filter(|t| t.kind.is_fixed() || matches!(t.kind, LineKind::TrackedAxis(_)));
            let (p, t) = locked_crossing(camera, size, &screen, at, &l, others, seen)?;
            Some(crossed_at(p, &t))
        };
        // An edge the locked line crosses near the cursor: the crossing.
        if let Some(c) = crossing(scene, camera, size, &screen, px, q, &[l]) {
            return Some(c.inference(&l, hit));
        }
        // Then in the order of the ranks. A point hovered: aligned with it.
        if let Some(b) = base.as_ref().filter(|b| b.kind.rank() < InferKind::Third.rank()) {
            return Some(aligned(b.point, Some(b.kind)));
        }
        // A crossing at the cursor: a line's with the locked one, or, beside it, a point built by
        // the scene alone, aligned with. The nearest wins.
        let scene_lines: Vec<Line> = all.iter().filter(|t| t.kind.is_fixed()).filter(crossable).copied().collect();
        let on_it = crossed(px).map(|i| (dist(i.point), i));
        let beside = built_over(&scene_lines).map(|(d, b)| (d, aligned(b.point, Some(b.kind))));
        if let Some((_, i)) = nearest([on_it, beside].into_iter().flatten()) {
            return Some(i);
        }
        // A line of the scene hovered across the locked one, then an edge or a guide circle:
        // aligned with it. Not askew: the point would only slide with the cursor.
        let across = scene_lines.iter().filter(|t| t.dir.dot(l.dir).abs() < 1e-6);
        if let Some((p, t)) = line_under(camera, size, &screen, px, hit.as_ref(), across, seen) {
            let tol = |p: DVec3| camera.world_per_pixel(size, p) * CROSSING_PX;
            // Crossing it farther on, seen there: the crossing.
            return Some(match lines::lines_meet(&l, &t, tol).filter(|p| !l.starts_at(*p, tol(*p)) && seen(&t, *p)) {
                Some(p) => crossed_at(p, &t),
                None => aligned(p, Some(InferKind::OnLine(t.kind))),
            });
        }
        let hovered = base.as_ref().filter(|b| b.kind.is_feature());
        if let Some(b) = hovered.filter(|b| b.tells_place_along(l.dir)) {
            return Some(aligned(b.point, Some(b.kind)));
        }
        // The cursor beside the line, the point it gives on it near a crossing.
        let point = on_line(&ray, &screen, px, &l, hit.as_ref());
        if let Some(i) = screen.project(point).and_then(crossed) {
            return Some(i);
        }
        // An edge askew: the point nearest to it.
        if let Some(b) = hovered {
            return Some(aligned(b.point, None));
        }
        // Where the locked line pierces the face under the cursor.
        if let Some(h) = &hit
            && let Some((_, p, _)) = line_face(scene, camera, size, &screen, px, q, h, &[l])
        {
            return Some(on_face_and_line(p, &l, hit.clone()));
        }
        return Some(Inference::on_lines(point, InferKind::OnLine(l.kind), None, hit, &l, None));
    }
    // Points of the geometry beat what lines give; a third only ranks with the points they build.
    if base.as_ref().is_some_and(|b| b.kind.is_point() && b.kind != InferKind::Third) {
        return base;
    }
    let crossable: Vec<Line> = all.iter().filter(crossable).copied().collect();
    if let Some((_, i)) = built_over(&crossable) {
        return Some(i);
    }

    // An edge hovered beats the lines a point gives, not those drawn in the scene.
    let on_edge = base.as_ref().is_some_and(|b| b.kind == InferKind::OnEdge);
    let offered = crossable.iter().filter(|l| if l.kind.is_fixed() { !q.in_plane || l.lies_in(q.plane) } else { !on_edge });
    match line_under(camera, size, &screen, px, hit.as_ref(), offered, seen) {
        Some((p, l)) => {
            let mut i = Inference::on_lines(p, InferKind::OnLine(l.kind), None, hit, &l, None);
            // A guide or an axis is an edge to refer to (parallel, perpendicular; a guide offset
            // from it).
            if let Some((edge, curve)) = l.as_ref() {
                (i.edge, i.curve) = (Some(edge), Some(curve));
            }
            Some(i)
        }
        None => base,
    }
}

/// The point where the line `l` pierces the face `hit` hits.
fn on_face_and_line(p: DVec3, l: &Line, hit: Option<Hit>) -> Inference {
    let path = hit.as_ref().map(|h| h.path.clone());
    let mut i = Inference::on_lines(p, InferKind::OnFaceAndLine(l.kind), path, hit, l, None);
    i.crossed = l.as_ref().into_iter().collect();
    i
}

/// Can the bounds `b` (world) hold a feature within the aperture of the ray?
fn near_ray(camera: &Camera, size: DVec2, ray: &Ray, (lo, hi): (DVec3, DVec3)) -> bool {
    // A pixel's size grows with depth: take it at the farthest corner.
    let wpp = skraft_kernel::box_corners(lo, hi).into_iter().map(|c| camera.world_per_pixel(size, c)).fold(0.0, f64::max);
    let pad = DVec3::splat(wpp * APERTURE_PX * 1.5);
    ray_box(ray.origin, ray.dir, (lo - pad, hi + pad), ray.t_min)
}

/// Is `p` seen from the camera: not cut away by the section, and nothing before it on its
/// own ray — what is drawn see-through hides nothing ([`DisplayScene::see_through`])?
fn visible(scene: &DisplayScene, camera: &Camera, size: DVec2, screen: &Projector, p: DVec3, q: &Query<'_>) -> bool {
    if scene.section().is_some_and(|s| s.cuts(p)) {
        return false;
    }
    let Some(s) = screen.project(p) else { return false };
    let ray = camera.ray(s, size);
    let depth = (p - ray.origin).dot(ray.dir);
    match scene.pick_inferable(&ray, |o| (q.keep)(o) && !scene.see_through(o.piece)) {
        None => true,
        // Points on the surface hit are seen: allow a few pixels (a mesh only approximates
        // curved faces) and a hair for rounding.
        Some(h) => h.t >= depth - camera.world_per_pixel(size, p) * 3.0 - 1e-9 * p.length().max(1.0),
    }
}

/// The plane of the face `hit` if it is planar (world point, unit normal).
fn face_plane(scene: &DisplayScene, hit: &Hit) -> Option<(DVec3, DVec3)> {
    let (t, part) = scene.inferable_at(hit)?;
    placed_plane(&t, part.snaps.planes.get(hit.face as usize).copied().flatten()?)
}

/// A plane placed by `t` (world point, unit normal).
fn placed_plane(t: &DAffine3, plane: Plane) -> Option<(DVec3, DVec3)> {
    // A normal goes by the inverse transpose: a placement may scale unevenly.
    let n = (t.matrix3.inverse().transpose() * plane.normal).try_normalize()?;
    Some((t.transform_point3(plane.point), n))
}

/// The face `face` of the solid `path`'s `piece`.
#[derive(Clone, Copy)]
struct FaceOf<'a> {
    path: &'a EntityPath,
    piece: Piece,
    face: u32,
}

impl<'a> From<&'a Hit> for FaceOf<'a> {
    fn from(h: &'a Hit) -> Self {
        FaceOf { path: &h.path, piece: h.piece, face: h.face }
    }
}

/// Is `p` on the face `f` (not only on its plane) and seen? Its own ray meets that face of that
/// solid first, at its depth — another solid may meet the ray there too (the edge piercing the
/// face) —, and nothing hides it.
fn on_face(scene: &DisplayScene, camera: &Camera, size: DVec2, screen: &Projector, p: DVec3, f: FaceOf<'_>, q: &Query<'_>) -> bool {
    let Some(s) = screen.project(p) else { return false };
    let ray = camera.ray(s, size);
    let depth = (p - ray.origin).dot(ray.dir);
    let of_f = |o: &Owner<'_>| o.piece == f.piece && o.path == f.path;
    scene
        .pick_inferable(&ray, of_f)
        .is_some_and(|h| h.face == f.face && (h.t - depth).abs() <= camera.world_per_pixel(size, p) * 3.0 + 1e-9 * p.length().max(1.0))
        && visible(scene, camera, size, screen, p, q)
}
