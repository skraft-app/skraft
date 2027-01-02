//! A solid's topology read from its record, for what points at its vertices, edges and turned
//! faces (a drawing's dimensions, docs/ui/drawing.md#dimensions): their places, the faces
//! around them, an edge's curve, a cylinder's or a cone's silhouettes. No kernel: the record
//! alone.

use std::f64::consts::TAU;

use glam::{DAffine3, DVec3};
use solidcore_record::brep::{Brep as Record, Curve, Edge, Loop, Shell, Surface};

use crate::Solid;
use crate::snaps::plane_of;
use crate::stretch::{Span, edge_span, face_span};

/// An edge's shape, in the solid's axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EdgeShape {
    /// A straight edge from `a` to `b`.
    Line { a: DVec3, b: DVec3 },
    /// A circle's arc (or the whole circle: `a == b`), from `a` to `b`.
    Circle { centre: DVec3, normal: DVec3, radius: f64, a: DVec3, b: DVec3 },
    /// Any other curve: its ends.
    Other { a: DVec3, b: DVec3 },
}

impl EdgeShape {
    /// Placed by `t` (rigid, or a mirror).
    pub fn placed(&self, t: &DAffine3) -> EdgeShape {
        let p = |v: DVec3| t.transform_point3(v);
        match *self {
            EdgeShape::Line { a, b } => EdgeShape::Line { a: p(a), b: p(b) },
            EdgeShape::Other { a, b } => EdgeShape::Other { a: p(a), b: p(b) },
            EdgeShape::Circle { centre, normal, radius, a, b } => {
                // A mirror turns an arc the other way about its normal.
                let normal = t.transform_vector3(normal).normalize_or_zero() * t.matrix3.determinant().signum();
                EdgeShape::Circle { centre: p(centre), normal, radius, a: p(a), b: p(b) }
            }
        }
    }

    /// A circle all around, not an arc.
    pub fn is_whole_circle(&self) -> bool {
        matches!(self, EdgeShape::Circle { radius, a, b, .. } if a.distance(*b) <= radius * 1e-9)
    }

    /// Its ends.
    pub fn ends(&self) -> (DVec3, DVec3) {
        match *self {
            EdgeShape::Line { a, b } | EdgeShape::Circle { a, b, .. } | EdgeShape::Other { a, b } => (a, b),
        }
    }

    /// How far a circle's arc turns about its normal from its start to its end (a whole turn when
    /// closed), radians; none for any other shape.
    pub fn sweep(&self) -> f64 {
        let &EdgeShape::Circle { centre, normal, a, b, .. } = self else { return 0.0 };
        let x = (a - centre).normalize_or_zero();
        let y = normal.normalize_or_zero().cross(x);
        let end = (b - centre).normalize_or_zero();
        let sweep = end.dot(y).atan2(end.dot(x));
        if sweep <= 1e-9 { sweep + TAU } else { sweep }
    }

    /// The middle of an arc's chord, and the arc's own: what its rise is between. None for a whole
    /// circle or any other shape.
    pub fn rise(&self) -> Option<(DVec3, DVec3)> {
        let &EdgeShape::Circle { a, b, .. } = self else { return None };
        (!self.is_whole_circle()).then(|| ((a + b) / 2.0, self.points(2)[1]))
    }

    /// Its point the farthest along `dir`; of a curve neither straight nor a circle, its ends'.
    pub fn farthest(&self, dir: DVec3) -> DVec3 {
        let (a, b) = self.ends();
        let end = if a.dot(dir) >= b.dot(dir) { a } else { b };
        let &EdgeShape::Circle { centre, normal, radius, .. } = self else { return end };
        let n = normal.normalize_or_zero();
        let top = (dir - n * dir.dot(n)).try_normalize().map(|d| centre + d * radius);
        top.filter(|p| self.covers(*p)).unwrap_or(end)
    }

    /// Does a circle's arc pass where the ray from its centre through `p` does?
    pub fn covers(&self, p: DVec3) -> bool {
        let &EdgeShape::Circle { centre, normal, a, .. } = self else { return false };
        let x = (a - centre).normalize_or_zero();
        let d = p - centre;
        let turn = d.dot(normal.normalize_or_zero().cross(x)).atan2(d.dot(x));
        turn.rem_euclid(TAU) <= self.sweep() + 1e-9
    }

    /// How far `p` is from it; from a curve neither straight nor a circle, from its chord.
    pub fn distance(&self, p: DVec3) -> f64 {
        match *self {
            EdgeShape::Circle { centre, normal, radius, a, b } => {
                if !self.covers(p) {
                    return p.distance(a).min(p.distance(b));
                }
                let d = p - centre;
                let along = d.dot(normal);
                ((d - normal * along).length() - radius).hypot(along)
            }
            EdgeShape::Line { a, b } | EdgeShape::Other { a, b } => {
                let ab = b - a;
                let k = ((p - a).dot(ab) / ab.length_squared().max(1e-300)).clamp(0.0, 1.0);
                (a + ab * k).distance(p)
            }
        }
    }

    /// Its points: a circle or an arc in `n` steps from its start to its end about its normal (a
    /// whole turn when closed), any other shape its ends.
    pub fn points(&self, n: usize) -> Vec<DVec3> {
        let &EdgeShape::Circle { centre, normal, radius, a, .. } = self else {
            let (a, b) = self.ends();
            return vec![a, b];
        };
        let x = (a - centre).normalize_or_zero();
        let y = normal.normalize_or_zero().cross(x);
        let sweep = self.sweep();
        (0..=n).map(|j| centre + (x * (sweep * j as f64 / n as f64).cos() + y * (sweep * j as f64 / n as f64).sin()) * radius).collect()
    }
}

fn v3(p: [f64; 3]) -> DVec3 {
    DVec3::from_array(p)
}

/// A chamfer's size, read from its face (docs/ui/drawing.md#dimensions): how far it runs along
/// each face it cuts from their corner (the narrower first), and the angle between them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChamferSize {
    pub legs: [f64; 2],
    /// The angle between the faces it cuts (radians): a square corner's π/2.
    pub corner: f64,
}

impl ChamferSize {
    /// The angle it makes with the face along which it runs the longer leg (radians): 45° for
    /// equal legs on a square corner.
    pub fn angle(&self) -> f64 {
        let [a, b] = self.legs;
        // The triangle (corner, the leg ends): the angle at the longer leg's end.
        let c = (a * a + b * b - 2.0 * a * b * self.corner.cos()).sqrt();
        if c < 1e-12 { 0.0 } else { (a * self.corner.sin() / c).clamp(-1.0, 1.0).asin() }
    }
}

/// A face turned about an axis, a cylinder or a cone, as far as its silhouettes need it
/// (docs/ui/drawing.md#dimensions): `origin + v axis + (radius + v slope)(cos u x + sin u y)`,
/// `v` within `span`, `u` within `arc`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turned {
    pub origin: DVec3,
    /// Unit; `x`, `y` and it a right-handed frame (left-handed once mirrored).
    pub axis: DVec3,
    pub x: DVec3,
    pub y: DVec3,
    /// At the origin.
    pub radius: f64,
    /// How the radius grows along the axis: a cone's half angle's tangent, 0 for a cylinder.
    pub slope: f64,
    /// The face's extent along the axis, from the origin.
    pub span: [f64; 2],
    /// The angles it covers, from its start counter-clockwise about the axis (radians); none:
    /// the whole turn.
    pub arc: Option<[f64; 2]>,
}

impl Turned {
    /// Its point at angle `u`, `v` along the axis.
    pub fn point(&self, u: f64, v: f64) -> DVec3 {
        self.origin + self.axis * v + (self.x * u.cos() + self.y * u.sin()) * (self.radius + v * self.slope)
    }

    /// Placed by `t` (rigid, or a mirror).
    pub fn placed(&self, t: &DAffine3) -> Turned {
        let d = |v: DVec3| t.transform_vector3(v);
        Turned { origin: t.transform_point3(self.origin), axis: d(self.axis), x: d(self.x), y: d(self.y), ..*self }
    }

    /// Does it cover angle `u`?
    fn covers(&self, u: f64) -> bool {
        self.arc.is_none_or(|[from, to]| (u - from).rem_euclid(TAU) <= to - from + 1e-9)
    }

    /// Its silhouettes seen along `forward` in a parallel view: the straight lines along it
    /// where its surface turns away from the eye, each within its extent; none seen end on
    /// (a cone's from within its angle).
    pub fn silhouettes(&self, forward: DVec3) -> Vec<(DVec3, DVec3)> {
        let d = forward.normalize_or_zero();
        let (dx, dy, dz) = (d.dot(self.x), d.dot(self.y), d.dot(self.axis));
        let across = dx.hypot(dy);
        if across < 1e-9 {
            return Vec::new();
        }
        // The normal, along (cos u x + sin u y) − slope axis, square to the view.
        let c = self.slope * dz / across;
        if c.abs() >= 1.0 {
            return Vec::new();
        }
        let phi = dy.atan2(dx);
        let half = c.acos();
        let [mut lo, mut hi] = self.span;
        // A cone's part on the side of its apex where its radius is not negative.
        if self.slope.abs() > 1e-12 {
            let apex = -self.radius / self.slope;
            if self.slope > 0.0 {
                lo = lo.max(apex);
            } else {
                hi = hi.min(apex);
            }
        }
        if lo >= hi {
            return Vec::new();
        }
        [phi - half, phi + half].into_iter().filter(|&u| self.covers(u)).map(|u| (self.point(u, lo), self.point(u, hi))).collect()
    }
}

/// How far two unit directions may be off parallel (the sine of the angle between them).
const PARALLEL: f64 = 1e-6;

/// A cone's half angle under which it is a cylinder (radians).
pub(crate) const CONE_FLAT: f64 = 1e-9;

/// The faces `edge` of a record lies between, ascending, each once: two for a manifold edge, one
/// for a seam or a sheet's border.
pub(crate) fn faces_of_edge(edge: &Edge) -> Vec<u32> {
    let mut out: Vec<u32> = edge.uses.iter().map(|u| u.face).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// Per face of `record`, whether its surface's natural normal points out of the matter; none for
/// a face of no shell.
pub(crate) fn outward_faces(record: &Record) -> Vec<Option<bool>> {
    let mut out = vec![None; record.faces.len()];
    for shell in &record.shells {
        if let Shell::Faces { faces, .. } = shell {
            for f in faces {
                if let Some(o) = out.get_mut(f.face as usize) {
                    *o = Some(f.forward);
                }
            }
        }
    }
    out
}

impl Solid {
    /// Its vertices' places.
    pub fn vertex_points(&self) -> Vec<DVec3> {
        self.record.vertices.iter().map(|v| v3(v.point)).collect()
    }

    /// The edges that end at vertex `v`.
    pub fn vertex_edges(&self, v: u32) -> Vec<u32> {
        (0u32..).zip(&self.record.edges).filter(|(_, e)| e.vertices.contains(&v)).map(|(i, _)| i).collect()
    }

    /// The faces around vertex `v` (of its edges), each once.
    pub fn vertex_faces(&self, v: u32) -> Vec<u32> {
        let mut out: Vec<u32> =
            self.record.edges.iter().filter(|e| e.vertices.contains(&v)).flat_map(|e| e.uses.iter().map(|u| u.face)).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The edges around face `f`, its holes' too; not the seam a cylinder closes on, which bounds
    /// nothing.
    pub fn face_contour(&self, f: u32) -> Vec<u32> {
        (0u32..).zip(&self.record.edges).filter(|(_, e)| e.uses.iter().filter(|u| u.face == f).count() == 1).map(|(i, _)| i).collect()
    }

    /// How many edges it has.
    pub fn edge_count(&self) -> usize {
        self.record.edges.len()
    }

    /// The faces edge `e` lies between (two for a manifold edge).
    pub fn edge_faces(&self, e: u32) -> Vec<u32> {
        self.record.edges.get(e as usize).map_or_else(Vec::new, faces_of_edge)
    }

    /// The arc edge `e` is of, with the edges that go on from it on the same circle; none when it
    /// is no arc, or when they close the circle.
    pub fn edge_arc(&self, e: u32) -> Option<EdgeShape> {
        let EdgeShape::Circle { centre, normal, radius, mut a, mut b } = self.edge_shape(e)? else { return None };
        let tol = 1e-6 * (1.0 + radius);
        let mut others: Vec<(DVec3, DVec3)> = self
            .circle_centres()
            .into_iter()
            .find(|c| c.edges.contains(&e))?
            .edges
            .into_iter()
            .filter(|o| *o != e)
            .filter_map(|o| match self.edge_shape(o)? {
                // Turning as `e` does.
                EdgeShape::Circle { normal: n, a, b, .. } => Some(if n.dot(normal) < 0.0 { (b, a) } else { (a, b) }),
                _ => None,
            })
            .collect();
        while a.distance(b) > tol {
            if let Some(i) = others.iter().position(|o| o.0.distance(b) <= tol) {
                b = others.swap_remove(i).1;
            } else if let Some(i) = others.iter().position(|o| o.1.distance(a) <= tol) {
                a = others.swap_remove(i).0;
            } else {
                return Some(EdgeShape::Circle { centre, normal, radius, a, b });
            }
        }
        None
    }

    /// The radius of a cylinder beside straight edge `e` whose axis runs along it: a round's
    /// tangent line, a bore's side where it meets another face (not its seam).
    pub fn edge_cylinder(&self, e: u32) -> Option<f64> {
        let EdgeShape::Line { a, b } = self.edge_shape(e)? else { return None };
        let d = (b - a).normalize_or_zero();
        // Between two faces: not a cylinder's seam.
        let faces = self.edge_faces(e);
        if faces.len() < 2 {
            return None;
        }
        faces.into_iter().find_map(|f| match &self.record.faces.get(f as usize)?.surface {
            Surface::Cylinder { frame, radius } => {
                let axis = v3(frame.x_axis).cross(v3(frame.y_axis)).normalize_or_zero();
                (axis.cross(d).length() < PARALLEL).then_some(*radius)
            }
            // A cylinder the kernel gave as a cone of no angle (a round blended again).
            Surface::Cone { frame, radius_at_origin, half_angle } if half_angle.abs() < CONE_FLAT => {
                let axis = v3(frame.x_axis).cross(v3(frame.y_axis)).normalize_or_zero();
                (axis.cross(d).length() < PARALLEL).then_some(radius_at_origin.abs())
            }
            _ => None,
        })
    }

    /// The size of a chamfer edge `e` bounds (its face's edge with either face it cuts, or with
    /// an end): of its faces, a plane strip between two planes, along two parallel straight
    /// edges, slanting to both — the narrowest such strip when both faces are one.
    pub fn edge_chamfer(&self, e: u32) -> Option<ChamferSize> {
        self.edge_faces(e).into_iter().filter_map(|f| self.face_chamfer(f)).min_by(|x, y| x.0.total_cmp(&y.0)).map(|(_, c)| c)
    }

    /// Face `f` as a chamfer: its width and size.
    fn face_chamfer(&self, f: u32) -> Option<(f64, ChamferSize)> {
        let nf = plane_of(&self.record.faces.get(f as usize)?.surface)?.normal;
        // Its straight edges, each with the plane on its other side.
        let sides: Vec<(DVec3, DVec3, DVec3)> = (0..self.edge_count() as u32)
            .filter(|&e| self.edge_faces(e).contains(&f))
            .filter_map(|e| {
                let EdgeShape::Line { a, b } = self.edge_shape(e)? else { return None };
                let other = self.edge_faces(e).into_iter().find(|&g| g != f)?;
                let n = plane_of(&self.record.faces.get(other as usize)?.surface)?.normal;
                Some((a, (b - a).normalize_or_zero(), n))
            })
            // Slanting to the face: neither square to it nor in its plane.
            .filter(|&(_, _, n)| (0.02..0.9998).contains(&n.dot(nf).abs()))
            .collect();
        let mut best: Option<(f64, ChamferSize)> = None;
        for (i, &(p1, d, na)) in sides.iter().enumerate() {
            for &(q, d2, nb) in &sides[i + 1..] {
                if d.cross(d2).length() > PARALLEL || na.cross(nb).length() < 1e-3 {
                    continue;
                }
                // Across the strip: the second edge's point level with the first's, each
                // face's trace there, square to the edges, and where they meet (the corner).
                let p2 = q + d * (p1 - q).dot(d);
                let width = p1.distance(p2);
                if width < 1e-9 {
                    continue;
                }
                let (ta, tb) = (d.cross(na), d.cross(nb));
                let den = ta.cross(tb).length_squared();
                let s = (p2 - p1).cross(tb).dot(ta.cross(tb)) / den;
                let c = p1 + ta * s;
                let (la, lb) = (p1.distance(c), p2.distance(c));
                if la < 1e-9 || lb < 1e-9 {
                    continue;
                }
                let corner = ((p1 - c) / la).dot((p2 - c) / lb).clamp(-1.0, 1.0).acos();
                let legs = if la <= lb { [la, lb] } else { [lb, la] };
                if best.is_none_or(|(w, _)| width < w) {
                    best = Some((width, ChamferSize { legs, corner }));
                }
            }
        }
        best
    }

    /// Is its farthest point, any way, on a vertex or a circular edge? True of plane faces,
    /// cylinders and cones between straight and circular edges.
    pub fn reaches_by_edges(&self) -> bool {
        self.record.edges.iter().all(|e| matches!(e.curve, Curve::Line { .. } | Curve::Circle { .. }))
            && self.record.faces.iter().all(|f| {
                matches!(f.surface, Surface::Plane { .. } | Surface::PlaneThrough { .. } | Surface::Cylinder { .. } | Surface::Cone { .. })
            })
    }

    /// How many faces it has.
    pub fn face_count(&self) -> usize {
        self.record.faces.len()
    }

    /// Face `f` turned about an axis: a cylinder (or a cone of no angle, as the kernel gives a
    /// round blended again) or a cone, with its extent along the axis and the angles it covers.
    pub fn face_turned(&self, f: u32) -> Option<Turned> {
        self.face_turned_as(f, &self.record.faces.get(f as usize)?.surface)
    }

    /// [`Solid::face_turned`], its surface known otherwise than the record holds it (a spline
    /// recognised).
    pub(crate) fn face_turned_as(&self, f: u32, surface: &Surface) -> Option<Turned> {
        let (frame, radius, slope) = match surface {
            Surface::Cylinder { frame, radius } => (frame, *radius, 0.0),
            Surface::Cone { frame, radius_at_origin, half_angle } => (frame, *radius_at_origin, half_angle.tan()),
            _ => return None,
        };
        let (origin, x, y) = (v3(frame.origin), v3(frame.x_axis).normalize_or_zero(), v3(frame.y_axis).normalize_or_zero());
        let axis = x.cross(y).normalize_or_zero();
        let r = &self.record;
        let span = face_span(axis, r, f as usize, |e| r.edges.get(e).map_or(Span::EMPTY, |e| edge_span(axis, r, e)));
        let o = axis.dot(origin);
        if span.lo > span.hi {
            return None;
        }
        let mut t = Turned { origin, axis, x, y, radius, slope, span: [span.lo - o, span.hi - o], arc: None };
        t.arc = self.face_arc(f, &t);
        Some(t)
    }

    /// The angles face `f` (turned as `t`) covers about its axis, walking its loops' edges:
    /// none when a loop goes the whole turn (a whole cylinder's, by its seam or its circles).
    fn face_arc(&self, f: u32, t: &Turned) -> Option<[f64; 2]> {
        let angle = |p: DVec3| {
            let q = p - t.origin;
            q.dot(t.y).atan2(q.dot(t.x))
        };
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for l in &self.record.faces.get(f as usize)?.loops {
            let Loop::Edges { edges } = l else { continue };
            // Its points in order, each angle unwrapped from the one before.
            let mut last: Option<f64> = None;
            for oe in edges {
                let mut pts = self.edge_points(oe.edge);
                if !oe.forward {
                    pts.reverse();
                }
                for p in pts {
                    let a = angle(p);
                    let u = match last {
                        Some(l) => l + (a - l + std::f64::consts::PI).rem_euclid(TAU) - std::f64::consts::PI,
                        None => a,
                    };
                    lo = lo.min(u);
                    hi = hi.max(u);
                    last = Some(u);
                }
            }
        }
        (lo <= hi && hi - lo < TAU - 1e-6).then_some([lo, hi])
    }

    /// Edge `e`'s points from its start to its end: a circle's or an ellipse's arc sampled
    /// about its normal (a whole turn when closed), its ends for another curve.
    pub(crate) fn edge_points(&self, e: u32) -> Vec<DVec3> {
        if let Some(Curve::Ellipse { frame, radii }) = self.record.edges.get(e as usize).map(|x| &x.curve) {
            let (o, x, y) = (v3(frame.origin), v3(frame.x_axis), v3(frame.y_axis));
            let Some(EdgeShape::Other { a, b }) = self.edge_shape(e) else { return Vec::new() };
            let at = |p: DVec3| ((p - o).dot(y) / radii[1]).atan2((p - o).dot(x) / radii[0]);
            let start = at(a);
            let mut sweep = (at(b) - start).rem_euclid(TAU);
            if sweep <= 1e-9 {
                sweep += TAU;
            }
            return (0..=32)
                .map(|j| {
                    let t = start + sweep * j as f64 / 32.0;
                    o + x * (radii[0] * t.cos()) + y * (radii[1] * t.sin())
                })
                .collect();
        }
        self.edge_shape(e).map_or_else(Vec::new, |s| s.points(32))
    }

    /// Edge `e`'s shape.
    pub fn edge_shape(&self, e: u32) -> Option<EdgeShape> {
        let edge = self.record.edges.get(e as usize)?;
        let point = |i: u32| self.record.vertices.get(i as usize).map(|v| v3(v.point));
        let (a, b) = (point(edge.vertices[0])?, point(edge.vertices[1])?);
        Some(match &edge.curve {
            Curve::Line { .. } => EdgeShape::Line { a, b },
            Curve::Circle { frame, radius } => {
                let (x, y) = (v3(frame.x_axis), v3(frame.y_axis));
                EdgeShape::Circle { centre: v3(frame.origin), normal: x.cross(y).normalize_or_zero(), radius: *radius, a, b }
            }
            _ => EdgeShape::Other { a, b },
        })
    }
}

/// A centre a dimension or a tool may take (docs/ui/drawing.md#dimensions,
/// docs/tools/inferences.md): a circle's or an arc's, or a regular polygon's — a loop of a
/// planar face whose straight sides are all alike.
#[derive(Clone, Debug, PartialEq)]
pub struct Centre {
    pub point: DVec3,
    /// The normal of its circle's or polygon's plane (unit).
    pub normal: DVec3,
    /// Its edges: the circle's (its arcs), the polygon's sides.
    pub edges: Vec<u32>,
}

/// How far two lengths of a regular polygon may differ, relative to them.
const REGULAR: f64 = 1e-6;

/// The regular polygons `r`'s planar faces' loops make: 3 sides, or 5 and more (a square is
/// left out: every box's face would offer its centre).
pub(crate) fn regular_polygons(r: &Record) -> Vec<Centre> {
    let point = |v: u32| r.vertices.get(v as usize).map(|v| v3(v.point));
    let mut out = Vec::new();
    for face in &r.faces {
        let Some(plane) = plane_of(&face.surface) else { continue };
        for l in &face.loops {
            let Loop::Edges { edges } = l else { continue };
            if edges.len() < 3 || edges.len() == 4 {
                continue;
            }
            // Its corners in order, each side straight.
            let corners: Option<Vec<DVec3>> = edges
                .iter()
                .map(|oe| {
                    let e = r.edges.get(oe.edge as usize)?;
                    matches!(e.curve, Curve::Line { .. }).then_some(())?;
                    point(e.vertices[if oe.forward { 0 } else { 1 }])
                })
                .collect();
            let Some(corners) = corners else { continue };
            let n = corners.len();
            let centre = corners.iter().sum::<DVec3>() / n as f64;
            let side = corners[0].distance(corners[1]);
            let radius = corners[0].distance(centre);
            let alike = |x: f64, y: f64| (x - y).abs() <= REGULAR * y;
            if side > 0.0
                && corners.iter().all(|c| alike(c.distance(centre), radius))
                && (0..n).all(|i| alike(corners[i].distance(corners[(i + 1) % n]), side))
            {
                out.push(Centre { point: centre, normal: plane.normal, edges: edges.iter().map(|oe| oe.edge).collect() });
            }
        }
    }
    out
}

impl Solid {
    /// Its centres: each circle's (its arcs gathered), then each regular polygon's.
    pub fn centres(&self) -> Vec<Centre> {
        let mut out = self.circle_centres();
        out.extend(regular_polygons(&self.record));
        out
    }

    /// Each circle's centre, its arcs gathered.
    fn circle_centres(&self) -> Vec<Centre> {
        let mut out: Vec<(Centre, f64)> = Vec::new();
        for e in 0..self.edge_count() as u32 {
            let Some(EdgeShape::Circle { centre, normal, radius, .. }) = self.edge_shape(e) else { continue };
            let tol = 1e-9 * (1.0 + radius);
            let same = |c: &(Centre, f64)| {
                c.0.point.distance(centre) <= tol && c.0.normal.cross(normal).length() < PARALLEL && (c.1 - radius).abs() <= tol
            };
            match out.iter_mut().find(|c| same(c)) {
                Some(c) => c.0.edges.push(e),
                None => out.push((Centre { point: centre, normal, edges: vec![e] }, radius)),
            }
        }
        out.into_iter().map(|(c, _)| c).collect()
    }

    /// The faces around centre `c` (its edges'), each once.
    pub fn centre_faces(&self, c: &Centre) -> Vec<u32> {
        let mut out: Vec<u32> = c.edges.iter().flat_map(|&e| self.edge_faces(e)).collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

#[cfg(all(test, feature = "engine"))]
mod tests {
    use super::*;
    use crate::BooleanOp;

    /// The silhouettes of `s`'s turned faces seen along `forward`, each line's ends sorted.
    fn silhouettes(s: &Solid, forward: DVec3) -> Vec<(DVec3, DVec3)> {
        let mut out: Vec<(DVec3, DVec3)> = (0..s.face_count() as u32)
            .filter_map(|f| s.face_turned(f))
            .flat_map(|t| t.silhouettes(forward))
            .map(|(a, b)| if a.z <= b.z { (a, b) } else { (b, a) })
            .collect();
        out.sort_by(|p, q| p.0.x.total_cmp(&q.0.x).then(p.0.y.total_cmp(&q.0.y)));
        out
    }

    fn near(a: DVec3, b: DVec3) -> bool {
        a.distance(b) < 1e-6
    }

    /// A regular prism of `n` sides, radius `r`, centred on `c`, 10 high.
    fn regular_prism(n: usize, c: DVec3, r: f64) -> Solid {
        let profile: Vec<crate::profile::Corner> = (0..n)
            .map(|i| {
                let a = TAU * i as f64 / n as f64;
                crate::profile::Corner::new(c.truncate() + glam::DVec2::new(a.cos(), a.sin()) * r)
            })
            .collect();
        Solid::new_prism(DVec3::new(0.0, 0.0, c.z), &profile, 10.0).unwrap()
    }

    #[test]
    fn an_arcs_rise_is_from_its_chord_to_its_middle() {
        let arc = |deg: f64| {
            let b = deg.to_radians();
            EdgeShape::Circle {
                centre: DVec3::ZERO,
                normal: DVec3::Z,
                radius: 10.0,
                a: DVec3::X * 10.0,
                b: DVec3::new(b.cos(), b.sin(), 0.0) * 10.0,
            }
        };
        // Past a half circle too, the centre then inside.
        for deg in [1.0, 60.0, 180.0, 300.0] {
            let (chord, top) = arc(deg).rise().unwrap();
            let want = 10.0 * (1.0 - (deg.to_radians() / 2.0).cos());
            assert!((chord.distance(top) - want).abs() < 1e-9, "{deg}°");
        }
        assert!(arc(360.0).rise().is_none() && EdgeShape::Line { a: DVec3::ZERO, b: DVec3::X }.rise().is_none());
    }

    #[test]
    fn a_cylinders_rim_is_no_arc_a_cut_ones_is() {
        let rod = Solid::new_cylinder(DVec3::ZERO, 10.0, 20.0).unwrap();
        assert!((0..rod.edge_count() as u32).all(|e| rod.edge_arc(e).is_none()));
        // Cut flat at x = 6: each end's arc 16 deep, in however many edges.
        let block = Solid::new_box(DVec3::new(6.0, -20.0, -5.0), DVec3::new(20.0, 40.0, 30.0)).unwrap();
        let cut = rod.boolean(&block, BooleanOp::Difference).unwrap();
        let arcs: Vec<EdgeShape> = (0..cut.edge_count() as u32).filter_map(|e| cut.edge_arc(e)).collect();
        assert!(arcs.len() >= 2);
        for arc in arcs {
            let (chord, top) = arc.rise().unwrap();
            assert!((chord.distance(top) - 16.0).abs() < 1e-6, "{arc:?}");
        }
    }

    #[test]
    fn a_mirrored_arc_is_the_arcs_mirror() {
        let b = DVec3::new(50f64.to_radians().cos(), 50f64.to_radians().sin(), 0.0) * 10.0;
        let arc = EdgeShape::Circle { centre: DVec3::ZERO, normal: DVec3::Z, radius: 10.0, a: DVec3::X * 10.0, b };
        let along = DAffine3::from_scale(DVec3::new(-1.0, 1.0, 1.0));
        let through = DAffine3::from_scale(DVec3::new(1.0, 1.0, -1.0));
        for t in [along, through, along * DAffine3::from_rotation_x(0.7), DAffine3::from_rotation_y(0.4)] {
            for (p, q) in arc.points(8).into_iter().zip(arc.placed(&t).points(8)) {
                assert!(near(t.transform_point3(p), q), "{t:?}");
            }
        }
    }

    #[test]
    fn an_arc_in_several_edges_is_taken_whole() {
        // A third of a turn closed straight, each end's arc then cut in three, as where its faces change.
        let at = |deg: f64| glam::DVec2::from_angle(deg.to_radians()) * 10.0;
        let bulge = crate::profile::bulge_of(TAU / 3.0);
        let profile = [crate::profile::Corner::arc(at(0.0), bulge), crate::profile::Corner::new(at(120.0))];
        let mut s = Solid::new_prism(DVec3::ZERO, &profile, 5.0).unwrap();
        let arcs: Vec<u32> = (0..s.edge_count() as u32).filter(|&e| s.edge_arc(e).is_some()).collect();
        assert_eq!(arcs.len(), 2);
        let mut pieces = arcs.clone();
        for e in arcs {
            let cuts = s.edge_shape(e).unwrap().points(3);
            let mut last = s.record.edges[e as usize].clone();
            for (k, p) in [cuts[1], cuts[2]].into_iter().enumerate() {
                let mut v = s.record.vertices[last.vertices[0] as usize].clone();
                v.point = p.to_array();
                s.record.vertices.push(v);
                let cut = s.record.vertices.len() as u32 - 1;
                if k == 0 {
                    s.record.edges[e as usize].vertices[1] = cut;
                } else {
                    let mut middle = last.clone();
                    middle.vertices[1] = cut;
                    s.record.edges.push(middle);
                    pieces.push(s.record.edges.len() as u32 - 1);
                }
                last.vertices[0] = cut;
            }
            s.record.edges.push(last);
            pieces.push(s.record.edges.len() as u32 - 1);
        }
        assert_eq!(pieces.len(), 6);
        for e in pieces {
            let rise = |arc: EdgeShape| arc.rise().map(|(chord, top)| chord.distance(top)).unwrap();
            assert!(rise(s.edge_shape(e).unwrap()) < 1.0, "a piece's own is less");
            assert!((rise(s.edge_arc(e).unwrap()) - 5.0).abs() < 1e-6, "edge {e}");
        }
    }

    #[test]
    fn a_regular_prism_has_its_ends_centres() {
        let c = DVec3::new(100.0, 50.0, 0.0);
        let s = regular_prism(7, c, 500.0);
        let centres = s.centres();
        assert_eq!(centres.len(), 2, "{centres:?}");
        for z in [0.0, 10.0] {
            let k = centres.iter().find(|k| near(k.point, c + DVec3::Z * z)).expect("a centre at each end");
            assert_eq!(k.edges.len(), 7);
            assert!(k.normal.cross(DVec3::Z).length() < 1e-9);
            // Its cap and its 7 sides.
            assert_eq!(s.centre_faces(k).len(), 8);
        }
        // A triangle too; a square, a box's faces, not.
        assert_eq!(regular_prism(3, c, 20.0).centres().len(), 2);
        assert!(regular_prism(4, c, 20.0).centres().is_empty());
        assert!(Solid::new_box(DVec3::ZERO, DVec3::splat(20.0)).unwrap().centres().is_empty());
    }

    #[test]
    fn a_hole_has_its_circles_centres_and_a_mortise_its_polygons() {
        let a = Solid::new_box(DVec3::ZERO, DVec3::new(100.0, 100.0, 20.0)).unwrap();
        let hole = Solid::new_cylinder(DVec3::new(30.0, 30.0, -5.0), 4.0, 30.0).unwrap();
        let mortise = regular_prism(6, DVec3::new(70.0, 70.0, 10.0), 8.0);
        let d = a.boolean(&hole, BooleanOp::Difference).unwrap().boolean(&mortise, BooleanOp::Difference).unwrap();
        let mut got: Vec<DVec3> = d.centres().into_iter().map(|k| k.point).collect();
        got.sort_by(|p, q| p.x.total_cmp(&q.x).then(p.z.total_cmp(&q.z)));
        // The hole's two circles; the mortise's bottom and its opening (a loop inside the top).
        let want = [DVec3::new(30.0, 30.0, 0.0), DVec3::new(30.0, 30.0, 20.0), DVec3::new(70.0, 70.0, 10.0), DVec3::new(70.0, 70.0, 20.0)];
        assert_eq!(got.len(), 4, "{got:?}");
        assert!(got.iter().zip(want).all(|(p, q)| near(*p, q)), "{got:?}");
    }

    #[test]
    fn a_cylinder_seen_from_its_side_has_two_silhouettes() {
        let c = Solid::new_cylinder(DVec3::new(1.0, 2.0, 3.0), 5.0, 10.0).unwrap();
        let s = silhouettes(&c, DVec3::Y);
        assert_eq!(s.len(), 2, "{s:?}");
        assert!(near(s[0].0, DVec3::new(-4.0, 2.0, 3.0)) && near(s[0].1, DVec3::new(-4.0, 2.0, 13.0)), "{s:?}");
        assert!(near(s[1].0, DVec3::new(6.0, 2.0, 3.0)) && near(s[1].1, DVec3::new(6.0, 2.0, 13.0)), "{s:?}");
        // Seen end on: none.
        assert!(silhouettes(&c, DVec3::Z).is_empty());
    }

    #[test]
    fn a_cones_silhouettes_run_along_its_slant() {
        let c = Solid::new_cone(DVec3::ZERO, 10.0, 4.0, 30.0).unwrap();
        let s = silhouettes(&c, -DVec3::Y);
        assert_eq!(s.len(), 2, "{s:?}");
        assert!(near(s[0].0, DVec3::new(-10.0, 0.0, 0.0)) && near(s[0].1, DVec3::new(-4.0, 0.0, 30.0)), "{s:?}");
        assert!(near(s[1].0, DVec3::new(10.0, 0.0, 0.0)) && near(s[1].1, DVec3::new(4.0, 0.0, 30.0)), "{s:?}");
    }

    #[test]
    fn a_half_cylinder_has_the_silhouettes_its_angles_cover() {
        // A box notched by a cylinder through its side: a half cylinder, y ≥ 0.
        let a = Solid::new_box(DVec3::ZERO, DVec3::splat(20.0)).unwrap();
        let c = Solid::new_cylinder(DVec3::new(10.0, 0.0, -5.0), 4.0, 30.0).unwrap();
        let d = a.boolean(&c, BooleanOp::Difference).unwrap();
        // Seen along x: only the side at y = 4.
        let s = silhouettes(&d, DVec3::X);
        assert_eq!(s.len(), 1, "{s:?}");
        assert!(near(s[0].0, DVec3::new(10.0, 4.0, 0.0)) && near(s[0].1, DVec3::new(10.0, 4.0, 20.0)), "{s:?}");
        // Along y: both ends of the half, x = 6 and 14.
        assert_eq!(silhouettes(&d, DVec3::Y).len(), 2);
    }
}
