//! Cuboid, and Cylinder and Regular prism (their round base: `round.rs`): click the base, then
//! the height (SketchUp's rectangle then push/pull, in one tool). Values can be typed at each step: `600;400` or `600=` for the base, `@*2` for
//! twice the value so far; a typed length keeps the direction of the gesture. The height can
//! come with the base (`600;400;19`, `600==` a cube; `r;h` for a cylinder): the shape is done.
//! Esc goes back one step.
//!
//! The "Offset" option (after OpenCutList's shape offset; typed in the bar, or `3x` at any
//! step) moves the outline drawn, never the height: the cuboid's base grows by it on every side,
//! the cylinder's radius by it; negative, they shrink. The lengths written and typed stay the
//! drawn shape's, dashed then, and the shape made is drawn solid. The cuboid's "Fillet" option
//! (`5r` at any step, as the prism's) then rounds the four corners of the base made: the cuboid
//! is made a prism then, its profile the rectangle with a radius on each corner; a radius over
//! half the shorter side is refused.
//!
//! The cuboid's opposite corner snaps to the square's near it (not on a feature, nor on a plane
//! seen edge on). The cylinder's radius snaps likewise to the red, green or blue axis through
//! the centre, and is dashed in that axis's colour along it; its "Measure" option (Tab) takes
//! the base's length as the radius or the diameter. The cuboid's "Centred" option (the
//! bar, or a tap of the copy modifier while drawing the base) takes the first click as the
//! centre of the base; typed lengths are then the whole ones.
//!
//! The first point, after OpenCutList: with the copy modifier held over a face, its centroid;
//! Shift tapped then, the whole face is the base (the cuboid: the rectangle around it, along its
//! longest side; the cylinder: a disc's circle) and the height follows. The other modifier
//! tapped (Command on macOS, Alt elsewhere) measures the first point from a corner: along an
//! edge, from its nearer end; across a face, from the two sides at its corner nearest the
//! cursor; the distances are typed (`d` or `d1;d2`).
//!
//! The height takes that of a feature inferred, or the plane of a planar face parallel to the
//! base (not in its plane) the cursor is on. After OpenCutList: Shift held takes the last height again (the cursor's way), as
//! a double-click on the opposite corner does; the copy modifier held runs it up to the first
//! face along the normal from the middle of the base; tapped, it centres the height on the
//! plane (the "Centred height" option, saved), typed heights then being the whole ones.
//!
//! The drawing plane follows what the cursor aims at, after OpenCutList's smart draw tool:
//! - the first click: the plane of the face under it, through the point inferred there
//!   (docs/tools/inferences.md); on an edge, the face it bounds, else the ground, else the upright plane
//!   through it; with nothing, the ground of the axes (the open part's, docs/model/opening-a-part.md,
//!   else the context's). A guide line is taken as an edge, a guide circle as its tangent
//!   there (off a face, in its plane). On a straight edge or a guide askew to the axes, the
//!   base's sides run along it;
//! - the cuboid's second corner (a cylinder keeps the plane of its centre) sets the plane again:
//!   a point in the ground, or in the red or green upright plane through the first corner,
//!   takes that plane; an edge, the plane through it and the first corner (its sides along the
//!   edge unless the first click gave them); a guide (a line, a circle's tangent there),
//!   likewise, its sides always along it; a face the first corner lies on, its plane;
//!   another face or a point off the ground, the upright plane through both corners; else the
//!   plane so far is kept.
//!
//! The height runs along the normal, towards the eye. The arrow keys lock the plane instead:
//! ↑ horizontal, → across the red axis, ← across the green one, ↓ the face under the cursor;
//! the same key again frees it. A shape aligned with the axes is built as is; any other is
//! built in its own frame and placed.

use glam::{DAffine3, DVec2, DVec3};
use skraft_i18n::t;
use skraft_model::kernel::profile::{self, Corner};
use skraft_model::{EntityPath, Id, Primitive, Sign};

use super::kit::again::{Made, Replays, keep_made, typed_again};
use super::kit::face::{self, Face};
use super::{
    ASK_NAME, BLUE, BODY_SIGN, Command, Cx, DRAW_IN, DragClicks, GREEN, INK, Key, MAGENTA, OptionChoice, OptionValue, OptionValues,
    PICK_MATERIAL, Preview, RED, Tool, ToolInput, ToolKind, ToolOption, alt_key, copy_key,
};
use crate::camera::Ray;
use crate::draw::{BoxStyle, Drawer, Drawing, Pen};
use crate::infer::{EdgeRef, InferKind, Inference, LineKind};
use crate::vcb::{Vcb, VcbKind, VcbValue};

mod prism;
mod round;
pub use prism::PrismTool;
pub use round::{CylinderTool, RegularPrismTool};

/// The smallest dimension built (mm).
const MIN: f64 = 1e-3;
/// How far off a plane a point still lies in it (mm).
const ON: f64 = 1e-3;
/// Below this cosine, two unit vectors are perpendicular; above 1 − this, parallel.
const SQUARE: f64 = 1e-9;
/// The size of the shape drawn at the cursor before the first click (pixels).
const GAUGE_PX: f64 = 40.0;

/// A drawing frame, in the axes' coordinates: origin `o`, in-plane axes `u` and `v`, normal `n`
/// (right-handed, orthonormal).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::tools) struct Frame {
    o: DVec3,
    u: DVec3,
    v: DVec3,
    n: DVec3,
}

impl Frame {
    /// The frame of the plane through `o` with normal `n`. Its `u` runs along `dir` when that
    /// lies in the plane askew to the frame's usual sides (an edge aimed at); otherwise `u` is
    /// horizontal (the red axis on a horizontal plane) and `v` = `n` × `u` (up on a wall).
    /// Directions within a hair of an axis are taken as that axis, so a frame on a face of an
    /// aligned box is exactly aligned.
    fn new(o: DVec3, n: DVec3, dir: Option<DVec3>) -> Frame {
        let n = to_axis(n.normalize());
        let mut u = if n.z.abs() > 0.999 { (DVec3::X - n * n.x).normalize() } else { DVec3::Z.cross(n).normalize() };
        if let Some(d) = dir.and_then(DVec3::try_normalize).filter(|d| d.dot(n).abs() < SQUARE) {
            let c = d.dot(u);
            // Along `u` or `v`, the base is the same rectangle: the usual frame is kept.
            if c.abs() > SQUARE && c.abs() < 1.0 - SQUARE {
                u = to_axis(d * c.signum());
            }
        }
        Frame { o, u, v: n.cross(u), n }
    }

    /// `p` in the frame's coordinates.
    fn local(&self, p: DVec3) -> DVec3 {
        let d = p - self.o;
        DVec3::new(d.dot(self.u), d.dot(self.v), d.dot(self.n))
    }

    /// The frame's point `l`, in the axes' coordinates.
    fn at(&self, l: DVec3) -> DVec3 {
        self.o + self.u * l.x + self.v * l.y + self.n * l.z
    }

    /// Along the axes themselves?
    fn aligned(&self) -> bool {
        self.u == DVec3::X && self.v == DVec3::Y && self.n == DVec3::Z
    }

    fn placement(&self) -> DAffine3 {
        DAffine3::from_cols(self.u, self.v, self.n, self.o)
    }

    /// Where a primitive drawn on this plane lies, its XY on it (docs/tools/prism.md): its origin
    /// `z0` high, at `world` in the axes (as clicked, no rounding through a frame), else at
    /// `local` in the frame; and its placement.
    fn origin(&self, world: DVec2, local: DVec2, z0: f64) -> (DVec3, DAffine3) {
        if self.aligned() {
            (world.extend(z0), DAffine3::from_translation(DVec3::Z * self.o.z))
        } else {
            (local.extend(z0), self.placement())
        }
    }

    /// `p` brought along the normal onto the plane.
    fn flatten(&self, p: DVec3) -> DVec3 {
        p - self.n * (p - self.o).dot(self.n)
    }
}

/// `d` (unit), exactly the axis it is within a hair of, if any.
fn to_axis(d: DVec3) -> DVec3 {
    for a in [DVec3::X, DVec3::Y, DVec3::Z] {
        let c = d.dot(a);
        if c.abs() > 1.0 - SQUARE {
            return a * c.signum();
        }
    }
    d
}

/// `n`, or its opposite, towards the eye (`ray`: the cursor's ray direction).
fn facing(n: DVec3, ray: DVec3) -> DVec3 {
    if n.dot(ray) > 0.0 { -n } else { n }
}

/// A world direction in the axes' coordinates (unit).
fn dir_to_axes(cx: &Cx<'_>, d: DVec3) -> DVec3 {
    cx.axes().matrix3.inverse().mul_vec3(d).normalize()
}

/// A direction of the axes' coordinates in the world (unit).
fn dir_to_world(cx: &Cx<'_>, d: DVec3) -> DVec3 {
    cx.axes().matrix3.mul_vec3(d).normalize()
}

/// The normal the locks give the drawing plane: → red, ← green reversed (so that `u` stays
/// red and `v` up), ↑ blue, ↓ the face's, taken when the key was pressed.
fn locked_normal(cx: &Cx<'_>) -> Option<DVec3> {
    match (cx.axis_lock, cx.face_lock) {
        (Some(0), _) => Some(DVec3::X),
        (Some(1), _) => Some(-DVec3::Y),
        (Some(_), _) => Some(DVec3::Z),
        (None, Some(n)) => Some(dir_to_axes(cx, n)),
        (None, None) => None,
    }
}

/// The direction (axes) of the straight edge `inf` is on, if any: its midpoint, a third or a point
/// along it.
fn edge_dir(cx: &Cx<'_>, inf: &Inference) -> Option<DVec3> {
    match (inf.kind, inf.edge) {
        (InferKind::Midpoint | InferKind::Third | InferKind::OnEdge, Some(EdgeRef::Straight(d))) => Some(dir_to_axes(cx, d)),
        _ => None,
    }
}

/// The direction (axes) of the guide `inf` is on, if any: a line's, a circle's tangent there.
fn guide_dir(cx: &Cx<'_>, inf: &Inference) -> Option<DVec3> {
    match (inf.kind, inf.line, inf.edge) {
        (InferKind::OnLine(LineKind::Guide), Some((_, d)), _) => Some(dir_to_axes(cx, d)),
        (InferKind::OnGuide, _, Some(EdgeRef::Arc { tangent, .. })) => Some(dir_to_axes(cx, tangent)),
        _ => None,
    }
}

/// The normal (axes) of the guide circle `inf` is on, if any.
fn guide_normal(cx: &Cx<'_>, inf: &Inference) -> Option<DVec3> {
    match (inf.kind, inf.edge) {
        (InferKind::OnGuide, Some(EdgeRef::Arc { tangent, radial, .. })) => {
            radial.cross(tangent).try_normalize().map(|n| dir_to_axes(cx, n))
        }
        _ => None,
    }
}

/// The normal (axes) of the face the cursor's ray hits, and a point of it.
fn hit_face(cx: &Cx<'_>, inf: &Inference) -> Option<(DVec3, DVec3)> {
    inf.hit.as_ref().map(|h| (dir_to_axes(cx, h.normal), cx.to_axes(h.point)))
}

/// The plane through an edge along `d` when no face of it is aimed at: the ground for a level
/// edge, else the upright plane through it (for an upright edge, the one across the red or
/// green axis the eye faces most).
fn edge_plane(d: DVec3, ray: DVec3) -> DVec3 {
    if d.z.abs() < SQUARE {
        return DVec3::Z;
    }
    let across = if ray.x.abs() > ray.y.abs() { DVec3::X } else { DVec3::Y };
    facing(DVec3::Z.cross(d).try_normalize().unwrap_or(across), ray)
}

/// The upright plane through `o` and `q`, unless `q` is right above or below `o`.
fn upright(o: DVec3, q: DVec3, ray: DVec3, dir: Option<DVec3>) -> Option<Frame> {
    let h = DVec3::new(q.x - o.x, q.y - o.y, 0.0);
    if h.length() < ON {
        return None;
    }
    Some(Frame::new(o, facing(DVec3::Z.cross(h).normalize(), ray), dir))
}

/// What the first step finds under the cursor: the frame a click there gives (§ module doc),
/// the direction of the edge it is on, the inference, and the planar face under it.
struct StartAt {
    f: Frame,
    dir: Option<DVec3>,
    inf: Inference,
    face: Option<Face>,
}

/// The first step under `px`. With the copy modifier held over a face, its centroid.
fn start_at(cx: &Cx<'_>, px: DVec2) -> Option<StartAt> {
    let mut inf = cx.infer(px, |_| true, None)?;
    // The face under it, unless the point is on an edge or a corner of it (a centre is not).
    let inside =
        !matches!(inf.kind, InferKind::Endpoint | InferKind::Midpoint | InferKind::Third | InferKind::OnEdge | InferKind::OnEdgeAndLine(_));
    let face =
        inf.hit.as_ref().filter(|_| inside).and_then(|h| Face::at(cx.scene, h)).filter(|f| (inf.point - f.point).dot(f.normal).abs() < ON);
    if cx.copy_down
        && let Some(c) = face.as_ref().map(Face::centroid)
    {
        inf = Inference {
            point: c,
            kind: InferKind::Center,
            line: None,
            line2: None,
            edge: None,
            curve: None,
            aligned: None,
            crossed: Vec::new(),
            ..inf
        };
    }
    let o = cx.to_axes(inf.point);
    // A guide line gives its direction as an edge does.
    let dir = edge_dir(cx, &inf).or_else(|| guide_dir(cx, &inf));
    let ray = cx.axes_ray(px).dir;
    let n = match (locked_normal(cx), dir, hit_face(cx, &inf), guide_normal(cx, &inf)) {
        (Some(n), ..) => n,
        // An edge: the face it bounds, if that is the one aimed at.
        (None, Some(d), Some((n, p)), _) if d.dot(n).abs() < SQUARE && (o - p).dot(n).abs() < ON => n,
        // A guide circle: its plane.
        (None, Some(_), _, Some(n)) => facing(n, ray),
        (None, Some(d), _, None) => edge_plane(d, ray),
        (None, None, Some((n, _)), _) => n,
        (None, None, None, _) => DVec3::Z,
    };
    Some(StartAt { f: Frame::new(o, n, dir), dir, inf, face })
}

/// The first point measured from a corner (OpenCutList's "measure from vertex"), in the axes'
/// coordinates: the corner `v`, the cursor's point `p`, and per side measured from (along an
/// edge, one; across a face, the two sides at its corner nearest the cursor) its unit
/// direction from the corner and the foot of `p` on it.
#[derive(Clone, Debug)]
struct Measure {
    v: DVec3,
    p: DVec3,
    sides: Vec<(DVec3, DVec3)>,
}

impl Measure {
    fn at(cx: &Cx<'_>, s: &StartAt) -> Option<Measure> {
        let p = s.f.o;
        let foot = |v: DVec3, d: DVec3| v + d * (p - v).dot(d);
        if edge_dir(cx, &s.inf).is_some()
            && let Some((a, b)) = face::segment_at(cx.scene, &s.inf)
        {
            let (a, b) = (cx.to_axes(a), cx.to_axes(b));
            let (v, w) = if a.distance(p) <= b.distance(p) { (a, b) } else { (b, a) };
            let d = (w - v).try_normalize()?;
            return Some(Measure { v, p, sides: vec![(d, foot(v, d))] });
        }
        let (v, sides) = s.face.as_ref()?.corner_near(cx.to_world(p))?;
        if sides.len() < 2 {
            return None;
        }
        let v = cx.to_axes(v);
        let sides = sides.iter().take(2).map(|d| dir_to_axes(cx, *d)).map(|d| (d, foot(v, d))).collect();
        Some(Measure { v, p, sides })
    }

    /// The distances: along the edge from the corner; across the face from each side.
    fn lengths(&self) -> Vec<f64> {
        match self.sides.as_slice() {
            [(_, foot)] => vec![foot.distance(self.v)],
            sides => sides.iter().map(|(_, foot)| foot.distance(self.p)).collect(),
        }
    }

    /// The point at the distances `d` (as [`Measure::lengths`] gives them).
    fn point(&self, d: &[f64]) -> Option<DVec3> {
        match (self.sides.as_slice(), d) {
            ([(_, foot)], [d, ..]) => Some(self.v + (*foot - self.v).try_normalize()? * *d),
            // Each side moved towards the cursor by its distance: where the two meet.
            ([(d0, f0), (d1, f1)], [a, b, ..]) => {
                let (n0, n1) = ((self.p - *f0).try_normalize()?, (self.p - *f1).try_normalize()?);
                meet(self.v + n0 * *a, *d0, self.v + n1 * *b, *d1)
            }
            _ => None,
        }
    }
}

/// Where the line through `p` along `a` meets the one through `q` along `b` (unit, coplanar).
fn meet(p: DVec3, a: DVec3, q: DVec3, b: DVec3) -> Option<DVec3> {
    let (w, c) = (p - q, a.dot(b));
    let det = 1.0 - c * c;
    (det > 1e-12).then(|| p + a * ((c * b.dot(w) - a.dot(w)) / det))
}

/// The sign of `x`, as a factor: what a value typed after a shape is given back, the box showing
/// it unsigned.
fn sign(x: f64) -> f64 {
    if x < 0.0 { -1.0 } else { 1.0 }
}

/// The first step, the same for both tools: what the cursor gives there, and the corner the
/// first point is measured from (the mode [`FROM_CORNER`]).
#[derive(Default)]
struct First {
    at: Option<StartAt>,
    from_corner: bool,
    measure: Option<Measure>,
    /// The part under the cursor, kept by the first click: where « Dessiner dans » draws, the
    /// material « Pipette » takes (docs/tools/draw-options.md).
    picked: Option<EntityPath>,
    /// The module « Dessiner dans » draws in, for `picked`: its occurrences from the root
    /// and its box in its axes (docs/tools/draw-options.md).
    container: Option<(Vec<Id>, DVec3, DVec3)>,
}

impl First {
    fn hover(&mut self, cx: &Cx<'_>, px: DVec2) {
        self.at = start_at(cx, px);
        self.measure = self.at.as_ref().filter(|_| self.from_corner).and_then(|s| Measure::at(cx, s));
        self.pick(cx, px);
    }

    /// The part under `px` picked, and the module « Dessiner dans » would draw in: at each
    /// hover before the first click (Turn's: before its axis's first point).
    fn pick(&mut self, cx: &Cx<'_>, px: DVec2) {
        self.picked = cx.creation_pick(px);
        // Its box measured at the move, not at each frame (it grows with what is drawn in it).
        let parent = cx.draw_in(self.picked.as_ref());
        self.container = parent.and_then(|p| container_bounds(cx, p).map(|(lo, hi)| (p.to_vec(), lo, hi)));
    }

    fn leave(&mut self) {
        self.at = None;
        self.measure = None;
        self.picked = None;
        self.container = None;
    }

    /// The operation making the part: in the picked part's module, with its material, as the
    /// options say.
    fn add_part(&self, cx: &Cx<'_>, primitive: Primitive, placement: DAffine3) -> Command {
        Command::Apply(cx.add_part(primitive, placement, self.picked.as_ref()))
    }

    /// A shape made: `primitive` added at `placement`, its `height` remembered, kept with its
    /// `step` in `made` for a value typed after it.
    fn made<S>(
        &self,
        cx: &Cx<'_>,
        primitive: Primitive,
        placement: DAffine3,
        height: f64,
        step: Option<S>,
        made: &mut Option<Made<S>>,
    ) -> Vec<Command> {
        keep_made(vec![self.add_part(cx, primitive, placement), Command::RememberHeight(height)], step, made)
    }

    /// The box of the module « Dessiner dans » draws in, as OCL's: dark grey corners and a
    /// dotted box, at every step.
    fn container_preview(&self, cx: &Cx<'_>, d: &mut Drawer<'_>) {
        let Some((parent, lo, hi)) = &self.container else { return };
        if cx.draw_in(self.picked.as_ref()) != Some(parent.as_slice()) {
            return;
        }
        let frame = cx.doc.transform_of(parent).unwrap_or(DAffine3::IDENTITY);
        container_box(d, frame, *lo, *hi);
    }

    fn inference(&self) -> Option<Inference> {
        self.at.as_ref().map(|s| s.inf.clone())
    }

    /// The frame of a first point typed as distances from the corner, and its direction.
    fn typed(&self, d: &[f64]) -> Option<(Frame, Option<DVec3>)> {
        let s = self.at.as_ref()?;
        let o = self.measure.as_ref()?.point(d)?;
        Some((Frame { o, ..s.f }, s.dir))
    }

    fn vcb(&self) -> Option<Vcb> {
        self.measure.as_ref().map(|m| Vcb::new(t!("tool.shape.vcb.distances"), VcbKind::Lengths(m.lengths())))
    }

    /// The corner measured from, and the distances, dashed (one along the edge, else one per
    /// side).
    fn preview(&self, d: &mut Drawer<'_>) {
        let Some(m) = &self.measure else { return };
        d.mark(m.v);
        match m.sides.as_slice() {
            [(_, foot)] => {
                d.pen(Pen::dimension(RED)).line(m.v, *foot).length(m.v, *foot, RED, Some(0));
            }
            sides => {
                for (slot, ((_, foot), color)) in sides.iter().zip([RED, GREEN]).enumerate() {
                    d.pen(Pen::dimension(INK)).line(m.v, *foot);
                    d.pen(Pen::dimension(color)).line(*foot, m.p).length(*foot, m.p, color, Some(slot));
                }
            }
        }
    }
}

/// The cursor's point on the frame's plane (the axes' coordinates): a feature inferred anywhere
/// (endpoint, midpoint, edge…) is brought along the normal onto the plane; otherwise the
/// cursor's ray meets the plane.
fn on_plane(cx: &Cx<'_>, px: DVec2, f: &Frame) -> Option<(DVec3, Option<Inference>)> {
    let n_world = dir_to_world(cx, f.n);
    if let Some(inf) = cx.infer(px, |_| true, Some((cx.to_world(f.o), n_world))).filter(|i| i.kind.is_feature()) {
        return Some((f.flatten(cx.to_axes(inf.point)), Some(inf)));
    }
    cx.axes_ray(px).hit_plane(f.o, f.n).map(|p| (p, None))
}

/// The plane the cuboid's second corner under `px` sets (§ module doc), and the corner on it:
/// `f` is the plane so far, `dir` the direction the first click gave.
fn base_at(cx: &Cx<'_>, px: DVec2, f: &Frame, dir: Option<DVec3>) -> Option<(Frame, DVec3, Option<Inference>)> {
    let o = f.o;
    if let Some(n) = locked_normal(cx) {
        let (p2, snap) = on_plane(cx, px, &Frame::new(o, n, dir))?;
        // A guide aimed at: the sides along it.
        let dir = snap.as_ref().and_then(|i| guide_dir(cx, i)).or(dir);
        return Some((Frame::new(o, n, dir), p2, snap));
    }
    // Nothing under the cursor: the ground through the first corner.
    let inf = cx.infer(px, |_| true, Some((cx.to_world(o), dir_to_world(cx, DVec3::Z))))?;
    // A crossing (guides, edges…) as a vertex: the plane so far kept.
    let point = inf.kind.is_place();
    Some(second_plane(cx, px, f, dir, inf, point))
}

/// The plane a second point inferred as `inf` sets through the first one, `f.o` (§ module doc:
/// the cuboid's second corner, the prism's second corner), and the point on it: `f` is the plane
/// so far, `dir` the direction the first click gave. A `point` off the axis planes through the
/// first one keeps the plane so far; anything else sets the upright one through both.
fn second_plane(cx: &Cx<'_>, px: DVec2, f: &Frame, dir: Option<DVec3>, inf: Inference, point: bool) -> (Frame, DVec3, Option<Inference>) {
    let o = f.o;
    let ray = cx.axes_ray(px).dir;
    let q = cx.to_axes(inf.point);
    let on = |a: DVec3| (q - o).dot(a).abs() < ON;
    // An axis plane through the first corner, its normal the way the plane so far has it.
    let axis = |a: DVec3| Frame::new(o, if f.n == -a { -a } else { a }, dir);
    let axes = [DVec3::Z, DVec3::X, DVec3::Y];
    // A guide aimed at gives the sides its direction, whatever the first click gave.
    let guide = guide_dir(cx, &inf);
    let dir = guide.or(dir);
    let g = match edge_dir(cx, &inf).or(guide) {
        // An edge or a guide across an axis plane it touches there: that plane; else the plane
        // through it and the first corner (one lying in the ground among them), its sides
        // along it unless the first click gave them (a guide's always).
        Some(d) => match axes.into_iter().find(|&a| on(a) && d.dot(a).abs() > SQUARE) {
            Some(a) => axis(a),
            None => match d.cross(q - o).try_normalize() {
                Some(n) => Frame::new(o, facing(n, ray), dir.or(Some(d))),
                // A guide through the first corner: the plane so far, along it.
                None if guide.is_some() => Frame::new(o, f.n, dir),
                None => *f,
            },
        },
        None if point => axes.into_iter().find(|&a| on(a)).map_or(*f, axis),
        None if inf.kind == InferKind::OnFace => match hit_face(cx, &inf) {
            Some((n, p)) if (o - p).dot(n).abs() < ON => Frame::new(o, n, dir),
            _ => upright(o, q, ray, dir).unwrap_or(*f),
        },
        None if on(DVec3::Z) => axis(DVec3::Z),
        None => upright(o, q, ray, dir).unwrap_or(*f),
    };
    let snap = Some(inf).filter(|i| i.kind != InferKind::OnPlane);
    (g, g.flatten(q), snap)
}

/// The second end of a segment from `a` under `px` — the prism's first side, the regular
/// prism's side drawn from its first end (docs/tools/prism.md): the point inferred from `a` (its
/// axes followed, `lock`, an arrow's, held), on the plane `locked` when the first click locked one,
/// else the one the box's second corner sets through `a` (`n` the first click's, `dir` its
/// direction); with that plane's normal and the inference.
fn segment_end(
    cx: &Cx<'_>,
    px: DVec2,
    a: DVec3,
    n: DVec3,
    dir: Option<DVec3>,
    locked: Option<DVec3>,
    lock: Option<super::Lock>,
) -> Option<(DVec3, DVec3, Option<Inference>)> {
    let plane = (cx.to_world(a), dir_to_world(cx, locked.unwrap_or(n)));
    let inf = cx.infer_from(px, |_| true, Some(plane), cx.to_world(a), lock)?;
    Some(segment_plane(cx, px, a, n, dir, locked, inf))
}

/// The point `inf` gives as a segment's second end from `a` ([`segment_end`]) and its plane's
/// normal: on the plane `locked`; else, on the normal `n` through `a` (up the blue axis from the
/// ground), in the plane through it the eye faces — no plane through both from the box's rule,
/// which would bring it back onto `a` —; else on the box's second corner's plane.
fn segment_plane(
    cx: &Cx<'_>,
    px: DVec2,
    a: DVec3,
    n: DVec3,
    dir: Option<DVec3>,
    locked: Option<DVec3>,
    inf: Inference,
) -> (DVec3, DVec3, Option<Inference>) {
    if let Some(n) = locked {
        let (p, snap) = cx.onto_plane(px, inf, a, n);
        return (p, n, snap);
    }
    let ray = cx.axes_ray(px).dir;
    let q = cx.to_axes(inf.point);
    if (q - a).length() >= MIN && (q - a - n * (q - a).dot(n)).length() < ON {
        return (q, edge_plane(n, ray), Some(inf));
    }
    // A crossing off the ground is reached, a segment's end being the point itself.
    let point = inf.kind.is_point();
    let (g, p, snap) = second_plane(cx, px, &Frame::new(a, n, dir), dir, inf, point);
    (p, g.n, snap)
}

/// How opaque (a share of the ink's) the guide from a segment's start towards the cursor is
/// along no axis: fainter than the side it leads.
const GUIDE_ALPHA: f32 = 0.35;

/// A segment from `a` to `p` as the prism draws the side it places (OCL's): an endless guide
/// from `a` towards `p` in the colour of the axis it runs along (faint ink otherwise); the side
/// and its length in the plane's colour `color` (dashed when `dash`), bold in the colour of the
/// line `lock` holds it on (an axis's, else magenta).
fn segment_preview(cx: &Cx<'_>, d: &mut Drawer<'_>, a: DVec3, p: DVec3, color: [f32; 4], dash: bool, lock: Option<super::Lock>) {
    let along = axis_color(p - a);
    let held = lock.map(|l| axis_color(dir_to_axes(cx, l.dir)).unwrap_or(MAGENTA));
    let (o, q) = (cx.to_world(a), cx.to_world(p));
    if let Some(dir) = (q - o).try_normalize().filter(|_| o.distance(q) >= MIN) {
        d.pen(Pen::guide(along.unwrap_or([INK[0], INK[1], INK[2], INK[3] * GUIDE_ALPHA])))
            .guide(&skraft_model::GuideShape::Line { origin: o, dir });
    }
    d.pen(pen(held.unwrap_or(color), dash).bold_if(held.is_some())).line(a, p).length(a, p, color, Some(0));
}

/// The height the cursor gives above the plane at `p` (the axes' coordinates): that of a feature
/// inferred, or of a planar face parallel to the plane (not in it) the cursor is on; else that
/// of the closest point of the normal through `p` to the cursor's ray.
fn height_at(cx: &Cx<'_>, px: DVec2, f: &Frame, p: DVec3) -> (f64, Option<Inference>) {
    if let Some(inf) = cx.infer(px, |_| true, None) {
        if inf.kind.is_feature() {
            return (f.local(cx.to_axes(inf.point)).z, Some(inf));
        }
        if inf.kind == InferKind::OnFace
            && let Some((q, n)) = inf.hit.as_ref().and_then(|h| face::plane_at(cx.scene, h))
            && dir_to_axes(cx, n).dot(f.n).abs() > 1.0 - SQUARE
        {
            let h = f.local(cx.to_axes(q)).z;
            if h.abs() >= ON {
                return (h, Some(inf));
            }
        }
    }
    (f.local(cx.axes_ray(px).closest_on_line(p, f.n)).z, None)
}

/// The height step's `h`, the top's height above the plane (centred, the bottom as far below):
/// the cursor's at `p`, or with Shift held, the last height (the cursor's way); with the copy
/// modifier held, up to the first face met along the normal from `mid` (the base's middle).
fn pull_at(cx: &Cx<'_>, px: DVec2, f: &Frame, p: DVec3, mid: DVec3, centered: bool) -> (f64, Option<Inference>) {
    let (h, snap) = height_at(cx, px, f, p);
    let sign = if h < 0.0 { -1.0 } else { 1.0 };
    if cx.shift_down
        && let Some(last) = cx.last_height
    {
        return (sign * last * if centered { 0.5 } else { 1.0 }, None);
    }
    if cx.copy_down {
        let ray = Ray { origin: cx.to_world(mid), dir: dir_to_world(cx, f.n * sign), t_min: ON };
        if let Some(hit) = cx.scene.pick_inferable(&ray, |_| true) {
            // On a planar face, up to its exact plane: the hit is on the `f32` display mesh,
            // some 1e-5 mm off, which would leave a skin that thin (or a step) at the face.
            let t = face::plane_at(cx.scene, &hit)
                .map(|(q, n)| (q - ray.origin).dot(n) / ray.dir.dot(n))
                .filter(|t| t.is_finite() && (t - hit.t).abs() < 1e-2)
                .unwrap_or(hit.t);
            return (sign * t, None);
        }
    }
    (h, snap)
}

/// The bottom and the top (heights above the plane) of a shape pulled to `h`.
fn span(h: f64, centered: bool) -> (f64, f64) {
    if centered { (-h.abs(), h.abs()) } else { (h.min(0.0), h.max(0.0)) }
}

/// The height of a shape pulled to `h`, signed as `h` (what the measurements box shows).
fn whole(h: f64, centered: bool) -> f64 {
    if centered { 2.0 * h } else { h }
}

/// The `h` a whole height `w` asks for.
fn pull_of(w: f64, centered: bool) -> f64 {
    if centered { w / 2.0 } else { w }
}

/// The colour of a plane's lines: its normal's axis, magenta for another locked one, else ink.
fn plane_color(cx: &Cx<'_>, f: &Frame) -> [f32; 4] {
    let n = f.n.abs();
    if n.x == 1.0 {
        RED
    } else if n.y == 1.0 {
        GREEN
    } else if n.z == 1.0 {
        BLUE
    } else if locked_normal(cx).is_some() {
        MAGENTA
    } else {
        INK
    }
}

/// The pen of a shape's lines, drawn in the scene, plain where seen and translucent long dashes
/// where faces hide them (`x_ray`, as a measure: docs/render/drawer.md#dimensions): dashed (the
/// shape drawn when an offset or a fillet makes another one, a measure) or not.
fn pen(color: [f32; 4], dash: bool) -> Pen {
    let pen = Pen::new(color).x_ray();
    if dash { pen.dashed() } else { pen }
}

/// Whether the cursor's point is an inferred feature, worth a cross: not on the empty ground
/// (the fallback plane), nor without any inference.
fn snapped(snap: &Option<Inference>) -> bool {
    snap.as_ref().is_some_and(|i| i.kind != InferKind::OnPlane)
}

// ---- Options shared by both tools --------------------------------------------------------------

/// The height runs as far below the plane as above (saved for the tool).
const PULL_CENTERED: &str = "pull_centered";
/// The first point is measured from a corner (the first step's mode, not saved).
const FROM_CORNER: &str = "from_corner";
/// The outline is moved by this length, out (positive) or in (saved for each tool).
const OFFSET: &str = "offset";

/// The corners rounded by this radius (saved for each tool: the cuboid's,
/// the prism's).
const FILLET: &str = "fillet";
/// How far an arc of a body's ghost turns between two points (radians).
const STEP: f64 = 0.06;

/// The fillet option, after the offset.
fn fillet_option(cx: &Cx<'_>) -> ToolOption {
    ToolOption {
        key: FILLET,
        label: t!("tool.shape.option.fillet"),
        tip: t!("tool.shape.option.fillet_tip"),
        value: OptionValue::Length(cx.length(FILLET)),
        choices: Vec::new(),
        saved: true,
        icon: None,
        swatch: None,
    }
}

/// The points along the closed outline `p` (in the plane of `f`, at the height `z`), as fine as
/// `d`'s view sees them: a curve to draw closed.
fn ring(d: &Drawer<'_>, f: &Frame, p: &[Corner], z: f64) -> Vec<DVec3> {
    d.outline_points(p, |q| f.at(q.extend(z)))
}

/// The ghost of the body made on the outline `p` in the plane of `f`, pulled over `span` (none:
/// flat) — in an open part only (docs/model/bodies.md#the-interface-of-bodies).
fn body_ghost(cx: &Cx<'_>, f: &Frame, p: &[Corner], span: Option<(f64, f64)>) -> Option<super::BodyGhost> {
    cx.body_ghost(f.placement(), || profile::sample(p, STEP), span)
}

/// The offset option, first in the bar (as OCL's).
fn offset_option(cx: &Cx<'_>) -> ToolOption {
    ToolOption {
        key: OFFSET,
        label: t!("tool.shape.option.offset"),
        tip: t!("tool.shape.option.offset_tip"),
        value: OptionValue::Length(cx.length(OFFSET)),
        choices: Vec::new(),
        saved: true,
        icon: None,
        swatch: None,
    }
}

/// How the gauge before the first click shows an offset: its sides moved by this share of its
/// width, out or in (OCL's `_preview_shape_start`); and a fillet: its corners rounded by this
/// share. Signs, not sizes: the gauge keeps its size whatever the lengths.
const GAUGE_OFFSET: f64 = 0.1;
const GAUGE_FILLET: f64 = 0.12;

/// The gauge's offset for a gauge `w` wide: `±GAUGE_OFFSET · w` as the tool's offset, or 0.
fn gauge_offset(cx: &Cx<'_>, w: f64) -> f64 {
    match cx.length(OFFSET) {
        0.0 => 0.0,
        off => GAUGE_OFFSET * w * off.signum(),
    }
}

/// The gauge at the cursor before the first click, in the plane of `f`, every drawing tool's:
/// the outline `drawn` (local) and the one `made` (an offset and a fillet shown by their signs),
/// as [`outlines`] draws them; in an open part, the one made as the body's flat ghost, in its
/// sign's hue as the shape drawn later ([`body_ghost`], docs/model/bodies.md).
fn gauge(cx: &Cx<'_>, d: &mut Drawer<'_>, f: &Frame, drawn: &[Corner], made: &[Corner], color: [f32; 4]) -> Option<super::BodyGhost> {
    outlines(d, f, Some(drawn), Some(made), 0.0, color);
    body_ghost(cx, f, made, None)
}

/// A polygon gauge's outlines: the one drawn through `corners`, and the one made, moved by the
/// offset `off` and rounded by `fillet` (their signs, not their sizes).
fn gauge_polygon(corners: &[DVec2], off: f64, fillet: f64) -> (Vec<Corner>, Vec<Corner>) {
    let drawn = profile::polygon(corners);
    let made = if off != 0.0 || fillet > 0.0 { gauge_made(drawn.clone(), off, fillet) } else { drawn.clone() };
    (drawn, made)
}

/// A shape's outline as drawn and as made, in the plane of `f` at the height `z`: the one drawn
/// solid; or, when the tool changes it (an offset, a fillet), dashed, and the one made solid
/// (`None`: nothing left of it).
fn outlines(d: &mut Drawer<'_>, f: &Frame, drawn: Option<&[Corner]>, made: Option<&[Corner]>, z: f64, color: [f32; 4]) {
    let changed = drawn != made;
    if let Some(p) = drawn {
        stroke(d, f, p, z, color, changed);
    }
    if changed && let Some(p) = made {
        stroke(d, f, p, z, color, false);
    }
}

/// The closed outline `p` in the plane of `f` at the height `z`: a polygon's sides each dashed
/// from its corners, a curve's along it.
fn stroke(d: &mut Drawer<'_>, f: &Frame, p: &[Corner], z: f64, color: [f32; 4], dash: bool) {
    // Its fillets as the arcs they make: the ring samples bulges only.
    let r = ring(d, f, &profile::rounded(p), z);
    if p.iter().all(|c| c.bulge == 0.0 && c.fillet == 0.0) {
        d.pen(pen(color, dash)).polygon(&r);
    } else {
        d.pen(pen(color, dash)).curve(&r, true);
    }
}

/// The gauge's outline made from the one `drawn`: moved by `off`, rounded by `fillet`.
fn gauge_made(drawn: Vec<Corner>, off: f64, fillet: f64) -> Vec<Corner> {
    let made = profile::offset(&drawn, off).unwrap_or(drawn);
    profile::rounded(&profile::with_fillets(&made, fillet))
}

/// A toggle drawn as its icon (after OCL's Smart Draw, `get_action_option_btn_child`).
fn toggle(key: &'static str, label: String, tip: String, on: bool, saved: bool, icon: &'static str) -> ToolOption {
    ToolOption { key, label, tip, value: OptionValue::Toggle(on), choices: Vec::new(), saved, icon: Some(icon), swatch: None }
}

/// The tools making a part, the « Dessiner » group's (docs/tools/draw-options.md): their part
/// options, and in an open part the body's sign.
pub const PART_TOOLS: &[ToolKind] = &[ToolKind::Cuboid, ToolKind::Cylinder, ToolKind::RegularPrism, ToolKind::Prism, ToolKind::Turn];

/// The part creation tools a setting of one of them is shared with, after OpenCutList's
/// `get_action_option_sync_actions` (Rectangle, Circle, Polygon): the offset and the centred
/// height with the tools that have them, « Dessiner dans », « Pipette » and « Nommage des
/// pièces » and « Solide » with all five; the solid tools' « Conserver A », « Conserver B » and broom with
/// the three of them (docs/tools/solid-tools.md); none for the others.
pub fn synced_with(key: &str) -> &'static [ToolKind] {
    const DRAWN: &[ToolKind] = &[ToolKind::Cuboid, ToolKind::Cylinder, ToolKind::RegularPrism, ToolKind::Prism];
    match key {
        OFFSET | PULL_CENTERED => DRAWN,
        DRAW_IN | PICK_MATERIAL | ASK_NAME | BODY_SIGN => PART_TOOLS,
        super::boolean::KEEP_TARGETS | super::boolean::KEEP_TOOLS | super::boolean::DROP_UNUSED => super::boolean::SOLID_TOOLS,
        _ => &[],
    }
}

/// The signs of « Solide » ([`BODY_SIGN`]), in its order — a machining first, what a part opened
/// is most often for —, each with its value and icon.
const SIGNS: [(Sign, &str, &str); 3] =
    [(Sign::Negative, "negative", "subtract"), (Sign::Positive, "positive", "union"), (Sign::Intersect, "intersect", "intersect")];

/// The sign « Solide » gives among a drawing tool's saved settings `options`: a machining until
/// said otherwise.
pub fn sign_of(options: &OptionValues) -> Sign {
    let saved = match options.get(BODY_SIGN) {
        Some(OptionValue::Choice(v)) => SIGNS.iter().find(|(_, value, _)| v == value),
        _ => None,
    };
    saved.map_or(Sign::Negative, |(sign, _, _)| *sign)
}

/// « Solide », in an open part only (docs/model/bodies.md#the-interface-of-bodies): what the
/// shape drawn makes there — a machining, a blank or an intersection.
fn sign_option(cx: &Cx<'_>) -> Option<ToolOption> {
    cx.open_part?;
    let sign = sign_of(cx.options);
    let texts = |s: Sign| match s {
        Sign::Negative => (t!("tool.shape.option.sign_negative"), t!("tool.shape.option.sign_negative_tip")),
        Sign::Positive => (t!("tool.shape.option.sign_positive"), t!("tool.shape.option.sign_positive_tip")),
        Sign::Intersect => (t!("tool.shape.option.sign_intersect"), t!("tool.shape.option.sign_intersect_tip")),
    };
    let choices = SIGNS
        .iter()
        .map(|&(s, value, icon)| {
            let (label, tip) = texts(s);
            OptionChoice { value, label, tip, icon: Some(icon) }
        })
        .collect();
    let value = SIGNS.iter().find(|(s, _, _)| *s == sign).map_or("negative", |(_, v, _)| v);
    Some(ToolOption {
        key: BODY_SIGN,
        label: t!("tool.shape.option.sign"),
        tip: t!("tool.shape.option.sign_tip"),
        value: OptionValue::Choice(value.into()),
        choices,
        saved: true,
        icon: None,
        swatch: None,
    })
}

/// A drawing tool's options: « Solide » first in an open part (what the shape will be decides
/// the rest), then the tool's `own`, then its part options.
fn drawing_options(cx: &Cx<'_>, first: &First, own: impl IntoIterator<Item = ToolOption>) -> Vec<ToolOption> {
    sign_option(cx).into_iter().chain(own).chain(part_options(cx, first)).collect()
}

/// The part creation tools' last options (none in an open part, a body made there is no new
/// part): « Dessiner dans », « Pipette » (its button filled with the material it takes, named
/// in its tip, docs/tools/draw-options.md), « Nommage des pièces ».
fn part_options(cx: &Cx<'_>, first: &First) -> Vec<ToolOption> {
    if cx.open_part.is_some() {
        return Vec::new();
    }
    let draw_in =
        toggle(DRAW_IN, t!("tool.shape.option.draw_in"), t!("tool.shape.option.draw_in_tip"), cx.toggle(DRAW_IN), true, "draw_in");
    let material = cx.picked_material(first.picked.as_ref()).and_then(|m| cx.doc.material(m).ok());
    let label = match material {
        Some(m) => t!("tool.shape.option.pick_material_named", material = m.name),
        None => t!("tool.shape.option.pick_material"),
    };
    let pick = toggle(PICK_MATERIAL, label, t!("tool.shape.option.pick_material_tip"), cx.toggle(PICK_MATERIAL), true, "pick_material");
    let pick = ToolOption { swatch: material.map(|m| m.color), ..pick };
    [draw_in, pick].into_iter().chain(ask_name_option(cx)).collect()
}

/// The box of the module `parent` (its occurrences from the root), in its axes.
fn container_bounds(cx: &Cx<'_>, parent: &[Id]) -> Option<(DVec3, DVec3)> {
    let module = cx.doc.module(cx.doc.context_of(parent).ok()?).ok()?;
    let occs: Vec<_> = module.children().iter().collect();
    super::kit::handle::occurrences_bounds(cx, parent, &occs, DAffine3::IDENTITY)
}

/// The colour of the module « Dessiner dans » draws in (OCL's `COLOR_DARK_GREY`).
const CONTAINER: [f32; 4] = [0.25, 0.25, 0.25, 1.0];
/// How long its corners are drawn (pixels), and how much larger than its box (mm: OCL's inch).
const CONTAINER_CORNER_PX: f32 = 20.0;
const CONTAINER_MARGIN: f64 = 25.4;

/// A box (`lo`..`hi`, in the axes `frame` places in the world), grown by OCL's margin, as OCL
/// draws a container (`Kuix::BoxMotif3d` dotted, `BoxCornersMotif3d` solid and bolder): the
/// edges of its faces turned to the eye over the scene (OCL's `shell_on_top`), its back hidden
/// behind faces.
fn container_box(d: &mut Drawer<'_>, frame: DAffine3, lo: DVec3, hi: DVec3) {
    let (lo, hi) = (lo - DVec3::splat(CONTAINER_MARGIN), hi + DVec3::splat(CONTAINER_MARGIN));
    d.in_frame(d.frame().inverse() * frame, |d| {
        d.pen(Pen::new(CONTAINER).dotted()).box_(lo, hi);
        let corners = BoxStyle { corners: Some(CONTAINER_CORNER_PX), ..Default::default() };
        d.pen(Pen::new(CONTAINER).bold()).box_styled(lo, hi, corners);
    });
}

/// The creation tools' last option, OCL's `ask_name`: the part's name asked as soon as it is
/// made, else offered by a toast's button (docs/tools/quick-tools.md). None in an open part: a body
/// made there is no new part.
fn ask_name_option(cx: &Cx<'_>) -> Option<ToolOption> {
    cx.open_part.is_none().then(|| {
        toggle(ASK_NAME, t!("tool.shape.option.ask_name"), t!("tool.shape.option.ask_name_tip"), cx.toggle(ASK_NAME), true, "ask_name")
    })
}

/// The options both tools have: the height centred, the first point measured from a corner.
fn shared_options(cx: &Cx<'_>, first: &First) -> Vec<ToolOption> {
    vec![
        toggle(
            PULL_CENTERED,
            t!("tool.shape.option.pull_centered"),
            t!("tool.shape.option.pull_centered_tip", copy_key = copy_key()),
            cx.toggle(PULL_CENTERED),
            true,
            "centered",
        ),
        toggle(
            FROM_CORNER,
            t!("tool.shape.option.from_corner"),
            t!("tool.shape.option.from_corner_tip", alt_key = alt_key()),
            first.from_corner,
            false,
            "from_corner",
        ),
    ]
}

/// A key tapped at the first step: the other modifier switches the measure from a corner.
fn first_key(key: Key, first: &First) -> Option<Command> {
    (key == Key::Alt).then_some(Command::SetOption { key: FROM_CORNER, value: OptionValue::Toggle(!first.from_corner) })
}

// ---- Cuboid ------------------------------------------------------------------------------------

/// The cuboid's option: the first click is the centre of the base (saved for the tool).
const CENTERED: &str = "centered";

/// How close (pixels) the opposite corner is drawn to the square's to snap to it (OpenCutList's
/// 20 px aperture, across).
const SQUARE_PX: f64 = 10.0;
/// Below this cosine between the eye's ray and a plane's normal, the plane is seen edge on.
const EDGE_ON: f64 = 0.1;

#[derive(Default)]
pub struct CuboidTool {
    state: CuboidState,
    first: First,
    snap: Option<Inference>,
    /// The saved options, as the editor last gave them: the first click is the centre of the
    /// base ([`CENTERED`]); the height is centred ([`PULL_CENTERED`]).
    centered: bool,
    pull_centered: bool,
    /// The cuboid made: this tool is then the previous one, taking the values typed after it.
    made: Option<Made<CuboidState>>,
}

#[derive(Default, Clone, Copy)]
pub(in crate::tools) enum CuboidState {
    #[default]
    First,
    /// The first click (`f.o`) is set, `dir` the direction it gave; the cursor's corner, `p2`,
    /// follows the cursor, and the plane `f` with it.
    Base { f: Frame, dir: Option<DVec3>, p2: DVec3 },
    /// The base is set (`centered` on `f.o` or not); the height follows the cursor.
    Height { f: Frame, dir: Option<DVec3>, p2: DVec3, centered: bool, h: f64 },
}

/// The base from the first click `f.o` to the cursor's corner `p2`, as a frame on its first
/// corner and its opposite one: centred on `f.o`, the base runs as far on the other side.
fn base(f: Frame, p2: DVec3, centered: bool) -> (Frame, DVec3) {
    if !centered {
        return (f, p2);
    }
    let d = f.local(p2);
    (Frame { o: f.at(DVec3::new(-d.x, -d.y, 0.0)), ..f }, p2)
}

/// The cursor's corner snapped to the square's (side the first one, as drawn) when it is
/// near it on screen, for a corner not taken from a feature. Not on a plane seen nearly edge
/// on: every point of it is near the cursor there; nor for a point a pilot means exactly.
fn square(cx: &Cx<'_>, px: DVec2, f: &Frame, p2: DVec3) -> Option<DVec3> {
    if cx.exact_at(px).is_some() || cx.axes_ray(px).dir.dot(f.n).abs() < EDGE_ON {
        return None;
    }
    let d = f.local(p2);
    let sq = f.at(DVec3::new(d.x, d.x.abs() * if d.y < 0.0 { -1.0 } else { 1.0 }, 0.0));
    (d.x.abs() >= MIN && cx.within(px, sq, SQUARE_PX).is_some()).then_some(sq)
}

/// The rectangle `w` × `l` from its first corner, counter-clockwise.
fn rectangle(w: f64, l: f64) -> Vec<Corner> {
    profile::polygon(&[DVec2::ZERO, DVec2::new(w, 0.0), DVec2::new(w, l), DVec2::new(0.0, l)])
}

/// The base made, `w` × `l` from its first corner, with the cuboid's fillet on its corners (at
/// most half the shorter side: the clicks' rounding off a stadium's); `None` when it is sharp.
fn filleted(w: f64, l: f64, r: f64) -> Option<Vec<Corner>> {
    let r = r.min(w.min(l) / 2.0);
    (r > 0.0).then(|| profile::with_fillets(&rectangle(w, l), r))
}

/// Does the cuboid's fillet fit a base made `w` × `l` (at most half its shorter side, within
/// [`MIN`])?
fn fillet_fits(w: f64, l: f64, r: f64) -> bool {
    2.0 * r <= w.abs().min(l.abs()) + MIN
}

/// The base of the face `face` (the world): the rectangle around it, its sides along its
/// longest straight side; as a frame on a corner, the opposite corner and the direction.
fn face_base(cx: &Cx<'_>, face: &Face) -> Option<(Frame, DVec3, Option<DVec3>)> {
    let dir = face.longest_side().map(|d| dir_to_axes(cx, d));
    let f = Frame::new(cx.to_axes(face.point), dir_to_axes(cx, face.normal), dir);
    let (lo, hi) = face.points().map(|p| f.local(cx.to_axes(p))).fold((DVec3::MAX, DVec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
    let p2 = f.at(DVec3::new(hi.x, hi.y, 0.0));
    let f = Frame { o: f.at(DVec3::new(lo.x, lo.y, 0.0)), ..f };
    let d = f.local(p2);
    (d.x >= MIN && d.y >= MIN).then_some((f, p2, dir))
}

impl CuboidTool {
    /// The cuboid on the base `f.o`–`p2` (its first corner and the opposite one), pulled to `h`.
    fn finish(&mut self, cx: &Cx<'_>, f: Frame, p2: DVec3, h: f64) -> Vec<Command> {
        // The step it is made from, kept for a value typed after it.
        let step = match self.state {
            CuboidState::Height { f, dir, p2, centered, .. } => Some(CuboidState::Height { f, dir, p2, centered, h }),
            _ => None,
        };
        let d = f.local(p2);
        let (z0, z1) = span(h, self.pull_centered);
        // The base grown by the offset on every side.
        let off = cx.length(OFFSET);
        let size = DVec3::new(d.x.abs() + 2.0 * off, d.y.abs() + 2.0 * off, z1 - z0);
        // A fillet too big for the base made: the step stays, to change it.
        let r = cx.length(FILLET);
        if size.x >= MIN && size.y >= MIN && !fillet_fits(size.x, size.y, r) {
            return vec![super::refuse(t!("tool.cuboid.say.fillet_too_big"))];
        }
        self.state = CuboidState::First;
        if d.x.abs() < MIN || d.y.abs() < MIN || z1 - z0 < MIN {
            return vec![super::refuse(t!("tool.cuboid.say.empty"))];
        }
        if size.x < MIN || size.y < MIN {
            return vec![super::refuse(t!("tool.shape.say.offset_empty"))];
        }
        let (origin, placement) = f.origin(f.o.min(p2).truncate() - off, d.truncate().min(DVec2::ZERO) - off, z0);
        // Filleted, a prism: the rectangle with a radius on each corner (docs/tools/prism.md).
        let primitive = match filleted(size.x, size.y, r) {
            Some(profile) => Primitive::Prism { origin, profile, height: size.z },
            None => Primitive::Box { origin, size },
        };
        self.first.made(cx, primitive, placement, z1 - z0, step, &mut self.made)
    }

    /// The height step ends at `h`: the cuboid, or, without a height, a word and the step stays.
    fn pulled(&mut self, cx: &Cx<'_>, h: f64) -> Vec<Command> {
        let CuboidState::Height { f, dir, p2, centered, .. } = self.state else { return vec![] };
        if h.abs() < MIN {
            self.state = CuboidState::Height { f, dir, p2, centered, h };
            return vec![super::refuse(t!("tool.cuboid.say.empty"))];
        }
        let (f, p2) = base(f, p2, centered);
        self.finish(cx, f, p2, h)
    }
}

/// A value typed after the cuboid made (docs/tools/interaction.md#the-previous-tool): alone, its
/// height; two, its base (length, width); three, both. Made again in its place, the values
/// unsigned, the sides going the way they were drawn.
impl Replays for CuboidTool {
    type Step = CuboidState;
    fn made(&mut self) -> &mut Option<Made<CuboidState>> {
        &mut self.made
    }
    fn resume(&mut self, step: &CuboidState) {
        self.state = *step;
    }
    fn settle(&mut self) {
        self.state = CuboidState::First;
    }
    /// The height step put back, or the base's for a base typed: the values signed the way it
    /// was drawn, played through `input`.
    fn play(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        let (ToolInput::Value(VcbValue::Lengths(v)), CuboidState::Height { f, dir, p2, centered, h }) = (input, self.state) else {
            return Vec::new();
        };
        let d = f.local(p2) * if centered { 2.0 } else { 1.0 };
        let whole_h = whole(h, self.pull_centered);
        let value = match v.as_slice() {
            [t] => vec![sign(whole_h) * t],
            [w, l, rest @ ..] => {
                self.state = CuboidState::Base { f, dir, p2 };
                vec![sign(d.x) * w, sign(d.y) * l, rest.first().map_or(whole_h, |t| sign(whole_h) * t)]
            }
            [] => return Vec::new(),
        };
        self.input(&ToolInput::Value(VcbValue::Lengths(value)), cx)
    }
}

impl Tool for CuboidTool {
    fn kind(&self) -> ToolKind {
        ToolKind::Cuboid
    }

    /// OCL's pencil, then its `STATE_PULL`.
    fn cursor(&self, _cx: &Cx<'_>) -> Option<crate::tools::Cursor> {
        Some(if matches!(self.state, CuboidState::Height { .. }) { crate::tools::Cursor::Pull } else { crate::tools::Cursor::PencilCuboid })
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.centered = cx.toggle(CENTERED);
        self.pull_centered = cx.toggle(PULL_CENTERED);
        if let Some(out) = typed_again(self, input, cx) {
            return out;
        }
        match (input, self.state) {
            // The copy modifier tapped: the base centred, or the height.
            (ToolInput::Key { key: Key::Copy, .. }, CuboidState::Base { .. }) => {
                return vec![Command::SetOption { key: CENTERED, value: OptionValue::Toggle(!self.centered) }];
            }
            (ToolInput::Key { key: Key::Copy, .. }, CuboidState::Height { .. }) => {
                return vec![Command::SetOption { key: PULL_CENTERED, value: OptionValue::Toggle(!self.pull_centered) }];
            }
            // Shift tapped with the copy modifier held over a face: the whole face as the base.
            (ToolInput::Key { key: Key::Shift, .. }, CuboidState::First) if cx.copy_down => {
                if let Some((f, p2, dir)) = self.first.at.as_ref().and_then(|s| s.face.as_ref()).and_then(|face| face_base(cx, face)) {
                    self.state = CuboidState::Height { f, dir, p2, centered: false, h: 0.0 };
                    self.first.from_corner = false;
                }
            }
            (ToolInput::Key { key, .. }, CuboidState::First) => return first_key(*key, &self.first).into_iter().collect(),
            (ToolInput::Hover { px }, CuboidState::First) => self.first.hover(cx, *px),
            (ToolInput::Hover { px }, CuboidState::Base { f, dir, .. }) => {
                if let Some((f, mut p2, mut snap)) = base_at(cx, *px, &f, dir) {
                    if !snap.as_ref().is_some_and(|i| i.kind.is_feature())
                        && let Some(sq) = square(cx, *px, &f, p2)
                    {
                        (p2, snap) = (sq, None);
                    }
                    self.state = CuboidState::Base { f, dir, p2 };
                    self.snap = snap;
                }
            }
            (ToolInput::Hover { px }, CuboidState::Height { f, dir, p2, centered, .. }) => {
                let (g, q) = base(f, p2, centered);
                let d = g.local(q);
                let (h, snap) = pull_at(cx, *px, &f, p2, g.at(DVec3::new(d.x / 2.0, d.y / 2.0, 0.0)), self.pull_centered);
                self.state = CuboidState::Height { f, dir, p2, centered, h };
                self.snap = snap;
            }
            (ToolInput::Click { px, .. }, CuboidState::First) => {
                if let Some(s) = start_at(cx, *px) {
                    self.state = CuboidState::Base { f: s.f, dir: s.dir, p2: s.f.o };
                    self.first.from_corner = false;
                }
            }
            (ToolInput::Click { .. }, CuboidState::Base { f, dir, p2 }) => {
                let d = f.local(p2);
                if d.x.abs() < MIN || d.y.abs() < MIN {
                    return vec![super::refuse(t!("tool.cuboid.say.empty_base"))];
                }
                self.state = CuboidState::Height { f, dir, p2, centered: self.centered, h: 0.0 };
            }
            (ToolInput::Click { .. }, CuboidState::Height { h, .. }) => return self.pulled(cx, h),
            // A double-click on the opposite corner: the last height again.
            (ToolInput::DoubleClick { .. }, CuboidState::Height { .. }) => {
                if let Some(last) = cx.last_height {
                    return self.pulled(cx, pull_of(last, self.pull_centered));
                }
            }
            (ToolInput::Value(VcbValue::Lengths(v)), CuboidState::First) => {
                if let Some((f, dir)) = self.first.typed(v) {
                    self.state = CuboidState::Base { f, dir, p2: f.o };
                    self.first.from_corner = false;
                }
            }
            (ToolInput::Value(VcbValue::Lengths(v)), CuboidState::Base { f, dir, .. }) => {
                // Signed as the drag (the cuboid's VCB gives the current ones); centred, the
                // whole lengths, half on each side.
                let k = if self.centered { 0.5 } else { 1.0 };
                let (w, l) = (v[0], v[1]);
                if w.abs() < MIN || l.abs() < MIN {
                    return vec![super::refuse(t!("tool.cuboid.say.base_lengths"))];
                }
                let p2 = if f.aligned() { f.o + DVec3::new(w * k, l * k, 0.0) } else { f.at(DVec3::new(w * k, l * k, 0.0)) };
                self.state = CuboidState::Height { f, dir, p2, centered: self.centered, h: 0.0 };
                if let Some(&h) = v.get(2) {
                    return self.pulled(cx, pull_of(h, self.pull_centered));
                }
            }
            (ToolInput::Value(VcbValue::Lengths(v)), CuboidState::Height { .. }) => {
                return self.pulled(cx, pull_of(v[0], self.pull_centered));
            }
            _ => {}
        }
        vec![]
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        let mut drawing = Drawing::default();
        let d = &mut cx.axes_drawer(&mut drawing);
        // The module « Dessiner dans » draws in, at every step (docs/tools/draw-options.md).
        self.first.container_preview(cx, d);
        // The corners of the base from `f.o` to the local `(x, y)`, at height `z`.
        let corners = |f: &Frame, x: f64, y: f64, z: f64| [(0.0, 0.0), (x, 0.0), (x, y), (0.0, y)].map(|(x, y)| f.at(DVec3::new(x, y, z)));
        let rect = |d: &mut Drawer<'_>, c: [DVec3; 4], color, dash| {
            d.pen(pen(color, dash)).polygon(&c);
        };
        // The base from `f.o` to the local `(x, y)`, grown by the offset: its frame and sides,
        // if anything is left of it.
        let off = cx.length(OFFSET);
        let r = cx.length(FILLET);
        // The shape made differs from the one drawn (dashed then).
        let changed = off != 0.0 || r > 0.0;
        let grown = |f: &Frame, x: f64, y: f64| {
            let (sx, sy) = (if x < 0.0 { -1.0 } else { 1.0 }, if y < 0.0 { -1.0 } else { 1.0 });
            let (gx, gy) = (x + 2.0 * off * sx, y + 2.0 * off * sy);
            (gx * sx >= MIN && gy * sy >= MIN).then(|| (Frame { o: f.at(DVec3::new(-off * sx, -off * sy, 0.0)), ..*f }, gx, gy))
        };
        // The outline made on the base from `f.o` to the local `(x, y)`: grown, rounded by the
        // fillet if it fits (in the frame of its lowest corner); else nothing.
        let made = |f: &Frame, x: f64, y: f64| {
            let (o, x, y) = grown(f, x, y)?;
            if !fillet_fits(x, y, r) {
                return None;
            }
            let lo = Frame { o: o.at(DVec3::new(x.min(0.0), y.min(0.0), 0.0)), ..o };
            let (w, l) = (x.abs(), y.abs());
            Some((lo, profile::rounded(&filleted(w, l, r).unwrap_or_else(|| rectangle(w, l)))))
        };
        let mut inference = self.snap.clone();
        let mut body = None;
        match self.state {
            CuboidState::First => {
                inference = self.first.inference();
                if let Some(s) = &self.first.at {
                    // A small base at the cursor, in the plane it would take (around it, centred).
                    // With an offset or a fillet, the base drawn dashed and the one made solid,
                    // grown or shrunk and rounded (their signs, not their sizes).
                    let f = s.f;
                    let w = d.px(f.o, GAUGE_PX);
                    let o = if self.centered { DVec2::new(-w / 2.0, -w / 4.0) } else { DVec2::ZERO };
                    let quad = [(0.0, 0.0), (w, 0.0), (w, w / 2.0), (0.0, w / 2.0)].map(|(x, y)| o + DVec2::new(x, y));
                    let fillet = if r > 0.0 { GAUGE_FILLET * w } else { 0.0 };
                    let (drawn, made) = gauge_polygon(&quad, gauge_offset(cx, w), fillet);
                    body = gauge(cx, d, &f, &drawn, &made, plane_color(cx, &f));
                }
                self.first.preview(d);
            }
            CuboidState::Base { f, p2, .. } => {
                let color = plane_color(cx, &f);
                let (g, p2) = base(f, p2, self.centered);
                let v = g.local(p2);
                let c = corners(&g, v.x, v.y, 0.0);
                rect(d, c, color, changed);
                if changed && let Some((o, outline)) = made(&g, v.x, v.y) {
                    let r = ring(d, &o, &outline, 0.0);
                    d.pen(pen(color, false)).curve(&r, true);
                }
                if v.x.abs() >= MIN && v.y.abs() >= MIN {
                    body = made(&g, v.x, v.y).and_then(|(o, outline)| body_ghost(cx, &o, &outline, None));
                }
                d.length(c[0], c[1], RED, Some(0)).length(c[0], c[3], GREEN, Some(1));
                // A square base: its diagonal; centred: the centre, and on to the cursor.
                if (v.x.abs() - v.y.abs()).abs() <= 1e-9 * v.x.abs().max(1.0) && v.x.abs() >= MIN {
                    d.pen(Pen::dimension(color)).line(c[0], c[2]);
                } else if self.centered {
                    d.pen(Pen::dimension(INK)).line(f.o, p2);
                }
                if self.centered {
                    d.mark(f.o);
                }
            }
            CuboidState::Height { f, p2, centered, h, .. } => {
                let color = plane_color(cx, &f);
                let (f, p2) = base(f, p2, centered);
                let v = f.local(p2);
                let (z0, z1) = span(h, self.pull_centered);
                let solid = |d: &mut Drawer<'_>, f: &Frame, x: f64, y: f64, dash: bool| {
                    let (bottom, top) = (corners(f, x, y, z0), corners(f, x, y, z1));
                    rect(d, bottom, color, dash);
                    rect(d, top, color, dash);
                    d.segments(bottom.into_iter().zip(top));
                };
                solid(d, &f, v.x, v.y, changed);
                if v.x.abs() >= MIN && v.y.abs() >= MIN {
                    let span = (h.abs() >= MIN).then_some((z0, z1));
                    body = made(&f, v.x, v.y).and_then(|(o, outline)| body_ghost(cx, &o, &outline, span));
                }
                if changed && let Some((o, outline)) = made(&f, v.x, v.y) {
                    let (r0, r1) = (ring(d, &o, &outline, z0), ring(d, &o, &outline, z1));
                    d.pen(pen(color, false)).curve(&r0, true).curve(&r1, true);
                    d.segments(outline.iter().map(|c| (o.at(c.p.extend(z0)), o.at(c.p.extend(z1)))));
                }
                let (bottom, top) = (corners(&f, v.x, v.y, z0), corners(&f, v.x, v.y, z1));
                d.length(bottom[0], top[0], BLUE, Some(0));
                // Centred: the diagonal through the cursor (at the opposite corner, height `h`).
                if self.pull_centered {
                    let (a, b) = (f.at(DVec3::new(0.0, 0.0, -h)), f.at(DVec3::new(v.x, v.y, h)));
                    d.pen(Pen::dimension(INK)).line(a, b);
                }
            }
        }
        Preview { drawing, inference, body, ..Default::default() }
    }

    fn status(&self, _: &Cx<'_>) -> String {
        if self.made.is_some() {
            return t!("tool.cuboid.hint.again", list = super::list_separator());
        }
        match self.state {
            CuboidState::First => t!("tool.cuboid.hint.first", copy_key = copy_key(), alt_key = alt_key()),
            CuboidState::Base { .. } => t!("tool.cuboid.hint.base", copy_key = copy_key(), list = super::list_separator()),
            CuboidState::Height { .. } => t!("tool.shape.hint.height", copy_key = copy_key()),
        }
    }

    fn vcb(&self) -> Option<Vcb> {
        // Made: its height, then its base's lengths, unsigned (`again`).
        if let Some(Made { step: CuboidState::Height { f, p2, centered, h, .. }, .. }) = &self.made {
            let d = f.local(*p2) * if *centered { 2.0 } else { 1.0 };
            let lengths = vec![whole(*h, self.pull_centered).abs(), d.x.abs(), d.y.abs()];
            return Some(Vcb::new(t!("tool.cuboid.vcb.height"), VcbKind::Lengths(lengths)).optional(2));
        }
        match self.state {
            CuboidState::First => self.first.vcb(),
            CuboidState::Base { f, p2, .. } => {
                // The whole lengths, signed as the drag.
                let d = f.local(p2) * if self.centered { 2.0 } else { 1.0 };
                Some(Vcb::new(t!("tool.cuboid.vcb.dimensions"), VcbKind::Lengths(vec![d.x, d.y, 0.0])).optional(1))
            }
            CuboidState::Height { h, .. } => {
                Some(Vcb::new(t!("tool.cuboid.vcb.height"), VcbKind::Lengths(vec![whole(h, self.pull_centered)])))
            }
        }
    }

    fn busy(&self) -> bool {
        !matches!(self.state, CuboidState::First)
    }

    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let centered = toggle(
            CENTERED,
            t!("tool.cuboid.option.centered"),
            t!("tool.cuboid.option.centered_tip", copy_key = copy_key()),
            cx.toggle(CENTERED),
            true,
            "rectangle_centered",
        );
        drawing_options(
            cx,
            &self.first,
            [offset_option(cx), fillet_option(cx), centered].into_iter().chain(shared_options(cx, &self.first)),
        )
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        match (key, value) {
            (CENTERED, OptionValue::Toggle(on)) => self.centered = *on,
            (PULL_CENTERED, OptionValue::Toggle(on)) => self.pull_centered = *on,
            (FROM_CORNER, OptionValue::Toggle(on)) => self.first.from_corner = *on,
            _ => {}
        }
    }

    fn down_locks_face(&self) -> bool {
        !matches!(self.state, CuboidState::Height { .. })
    }

    fn drag_clicks(&self) -> DragClicks {
        if matches!(self.state, CuboidState::First) { DragClicks::PressAndRelease } else { DragClicks::Release }
    }

    fn length_suffix(&self, suffix: char) -> Option<&'static str> {
        match suffix {
            'x' => Some(OFFSET),
            'r' => Some(FILLET),
            _ => None,
        }
    }

    fn leave(&mut self) {
        self.first.leave();
        self.snap = None;
    }

    fn back(&mut self) {
        self.state = match self.state {
            CuboidState::Height { f, dir, p2, .. } => CuboidState::Base { f, dir, p2 },
            _ => CuboidState::First,
        };
        self.snap = None;
    }

    fn reset(&mut self) {
        self.state = CuboidState::First;
        self.snap = None;
    }
}

/// The colour of the axis `d` runs along, if it does; `d` in the axes' coordinates, where the
/// shapes are drawn.
fn axis_color(d: DVec3) -> Option<[f32; 4]> {
    super::ink_along([DVec3::X, DVec3::Y, DVec3::Z], d, SQUARE)
}
