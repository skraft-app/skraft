//! The curved faces seen flat, exactly (docs/model/projection.md#curved-faces). Turned one way all
//! over, a face covers what its edges go round; one turned both ways is first cut where it turns.

use std::cell::OnceCell;
use std::f64::consts::TAU;
use std::rc::Rc;

use glam::{DAffine3, DMat2, DVec2, DVec3};
use solidcore::Kernel;
use solidcore::surface::face_surface::analytic_label;
use solidcore_ops::body::Body;
use solidcore_ops::prism::PlanarPiece;
use solidcore_ops::query::Query;
use solidcore_ops::spline_projection::project_curve;
use solidcore_ops::split::{Tool, split_faces};
use solidcore_record::brep::{Loop, Shell, Surface};
use solidcore_record::{Loop2, Region2, Seg2};

use super::flat::at;
use super::read::{cross_bores, v3, view};
use super::slanted::{Height, LEAN, laid};
use super::tiling::{SAG, SAME, Tiling, area, backwards, facets};
use crate::snaps::plane_of;
use crate::topo::{CONE_FLAT, EdgeShape, Turned};
use crate::{Result, Solid};

/// How far a traced curve may run from the line or the circle it is (mm).
const TRACED: f64 = 1e-4;
/// How many steps a traced curve is looked at in.
const STEPS: u32 = 32;
/// A face's part turned the other way smaller than this in all (mm²) and than this share of it is
/// its mesh's rounding.
const ASTRAY: f64 = 0.01;
const ASTRAY_SHARE: f64 = 1e-3;
/// How far the area a face's edges go round may be from its mesh's, a share of it: its chords'.
const MESHED: f64 = 0.1;

/// The solid's curved faces laid on the view.
#[derive(Default)]
pub(super) struct Curved {
    /// Each with whether it is turned to the view.
    pub faces: Vec<(bool, Vec<Region2>, Height)>,
    /// Those not along the view that could not be, the whole round holes' apart.
    pub left: Vec<u32>,
}

/// The triangles of a face's mesh in the frame, and the area turned to the view and away from it.
#[derive(Clone, Default)]
struct Facets {
    triangles: Vec<[DVec3; 3]>,
    up: f64,
    down: f64,
}

/// `cross`: the faces of its whole round holes across the view, told apart.
pub(super) fn curved(solid: &Solid, frame: &DAffine3, cross: &[usize]) -> Result<Curved> {
    curved_in(solid, frame, cross, true)
}

fn curved_in(solid: &Solid, frame: &DAffine3, cross: &[usize], cut: bool) -> Result<Curved> {
    let to = frame.inverse();
    let r = solid.record();
    let surfaces: Vec<Option<Surface>> = (0..r.faces.len()).map(|f| recognised(solid, f)).collect();
    let turned: Vec<Option<Turned>> = (0..r.faces.len())
        .map(|f| {
            solid.face_turned_as(f as u32, surfaces[f].as_ref()?).map(|t| t.placed(&to)).filter(|t| t.axis.truncate().length() <= LEAN)
        })
        .collect();
    let mut skipped: Vec<bool> = r.faces.iter().map(|f| plane_of(&f.surface).is_some()).collect();
    for &f in cross {
        skipped[f] = true;
    }
    let sides: Vec<Facets> = if (0..r.faces.len()).any(|f| !skipped[f] && turned[f].is_none()) { sides(solid, &to)? } else { vec![] };
    let both_ways = |s: &Facets| {
        let astray = ASTRAY.max(ASTRAY_SHARE * (s.up + s.down));
        s.up > astray && s.down > astray
    };
    if cut {
        let two: Vec<usize> = (0..sides.len()).filter(|&f| !skipped[f] && turned[f].is_none() && both_ways(&sides[f])).collect();
        let cut = split(solid, frame, &two, &surfaces);
        if let Some(cut) = cut {
            let cross = cross_bores(&cut, frame)?.1;
            let read = curved_in(&cut, frame, &cross, false)?;
            // By their ranks before the cut.
            let left = same_faces(&cut, r, &read.left.iter().map(|&f| f as usize).collect::<Vec<_>>());
            return Ok(Curved { left: left.into_iter().map(|f| f as u32).collect(), ..read });
        }
    }

    let edges = Edges { solid, frame, to, turned: &turned, query: OnceCell::new() };
    let mut out = Curved::default();
    for shell in &r.shells {
        let Shell::Faces { faces, .. } = shell else { continue };
        for of in faces {
            let f = of.face as usize;
            if std::mem::replace(&mut skipped[f], true) || turned[f].is_some_and(|t| t.slope == 0.0) {
                continue;
            }
            let side = sides.get(f).filter(|_| turned[f].is_none());
            if side.is_some_and(|s| s.up.max(s.down) <= ASTRAY) {
                // A wall along the view, held as a spline.
                continue;
            }
            let axis = turned[f].map(|t| t.origin.truncate());
            let laid = if side.is_some_and(both_ways) { None } else { edges.around(f, axis) };
            let Some((turn, cover)) = laid else {
                out.left.push(of.face);
                continue;
            };
            let (up, height) = match (turned[f], side) {
                (Some(cone), _) => {
                    // z = origin + v, the radius = radius + v slope.
                    let rise = cone.axis.z.signum() / cone.slope;
                    let apex = cone.origin.z - cone.radius * rise;
                    // The loops run about the outward normal, once the face's sense is counted:
                    // counter-clockwise as seen from above when it is turned there.
                    ((turn > 0.0) == of.forward, Height::Cone { centre: cone.origin.truncate(), apex, rise })
                }
                (None, Some(s)) => {
                    // Folded over itself, or its edges misread: not what its mesh covers.
                    if (turn.abs() - s.up.max(s.down)).abs() > MESHED * turn.abs() {
                        out.left.push(of.face);
                        continue;
                    }
                    (s.up > s.down, Height::Round(Rc::new(s.triangles.clone())))
                }
                (None, None) => continue,
            };
            out.faces.push((up, cover, height));
        }
    }
    Ok(out)
}

/// Each face's mesh, in the frame.
fn sides(solid: &Solid, to: &DAffine3) -> Result<Vec<Facets>> {
    let mesh = solid.mesh()?;
    let mut out = vec![Facets::default(); solid.record().faces.len()];
    let point = |i: u32| to.transform_point3(mesh.origin + glam::Vec3::from(mesh.positions[i as usize]).as_dvec3());
    for (t, &f) in mesh.indices.chunks_exact(3).zip(&mesh.tri_face) {
        let t = [point(t[0]), point(t[1]), point(t[2])];
        let flat = (t[1] - t[0]).cross(t[2] - t[0]).z / 2.0;
        let side = &mut out[f as usize];
        side.triangles.push(t);
        if flat > 0.0 {
            side.up += flat;
        } else {
            side.down -= flat;
        }
    }
    Ok(out)
}

/// The surface of face `f`, one held as a spline (as many STEP files hold them) the cylinder, cone,
/// sphere or torus SolidCore proves it is.
fn recognised(solid: &Solid, f: usize) -> Option<Surface> {
    let face = &solid.record().faces[f];
    if let Some(cylinder) = straight_cone(&face.surface) {
        return Some(cylinder);
    }
    if !matches!(face.surface, Surface::RationalSpline { .. }) {
        return Some(face.surface.clone());
    }
    let net = solidcore_convert::surface(&face.surface).ok()?;
    let label = analytic_label(&Kernel::default(), &net, face.domain).ok()??;
    solidcore_convert::record_surface(label).ok()
}

/// A cone without an angle, as some STEP files hold a cylinder, as the cylinder it is.
pub(super) fn straight_cone(s: &Surface) -> Option<Surface> {
    match s {
        Surface::Cone { frame, radius_at_origin, half_angle } if half_angle.abs() < CONE_FLAT => {
            Some(Surface::Cylinder { frame: frame.clone(), radius: radius_at_origin.abs() })
        }
        _ => None,
    }
}

/// The solid with those of its `faces` that turn from the view in one plane cut there: a cylinder
/// lying down, a ball, a ring lying flat. None when none is.
fn split(solid: &Solid, frame: &DAffine3, faces: &[usize], surfaces: &[Option<Surface>]) -> Option<Solid> {
    let view = frame.matrix3.z_axis;
    let (lo, hi) = solid.vertex_bounds()?;
    let mut planes: Vec<(DVec3, DVec3, Vec<usize>)> = Vec::new();
    for &f in faces {
        let of =
            |frame: &solidcore_record::brep::Frame| (DVec3::from(frame.origin), DVec3::from(frame.x_axis).cross(DVec3::from(frame.y_axis)));
        let (point, normal) = match surfaces[f].as_ref() {
            Some(Surface::Cylinder { frame, .. }) => {
                // Turned edge-on to the view, its normal is square to its axis and to the view.
                let (o, axis) = of(frame);
                let Some(across) = view.cross(axis).try_normalize() else { continue };
                (o, axis.normalize().cross(across))
            }
            Some(Surface::Sphere { frame, .. }) => (of(frame).0, view),
            Some(Surface::Torus { frame, .. }) if of(frame).1.normalize().cross(view).length() <= LEAN => (of(frame).0, view),
            _ => continue,
        };
        match planes.iter_mut().find(|p| p.1.dot(normal).abs() >= 1.0 - 1e-12 && (point - p.0).dot(normal).abs() <= 1e-9) {
            Some(p) => p.2.push(f),
            None => planes.push((point, normal, vec![f])),
        }
    }
    let mut record = None;
    // One plane after the other: a cut changes the faces' ranks, found again by their surfaces.
    for (point, normal, of) in planes {
        let (body, order) = Body::from_record(record.as_ref().unwrap_or_else(|| solid.record()), true).ok()?;
        let of = match &record {
            None => of,
            Some(r) => same_faces(solid, r, &of),
        };
        let (u, v) = normal.any_orthonormal_pair();
        let size = (hi - lo).length() * 2.0 + point.distance((lo + hi) / 2.0);
        let surface = Surface::Plane { origin: point.to_array(), u_axis: u.to_array(), v_axis: v.to_array() };
        let tool = Tool { surface, domain: [[-size, size]; 2] };
        // A face the kernel does not cut stays turned both ways, and is told as missed.
        let c = split_faces(&body, &order, &of, &[tool]);
        if let Ok(Some((cut, _))) = c {
            record = Some(cut.to_record().ok()?.0);
        }
    }
    record.map(Solid::from_record)
}

/// The faces of `r` on the surfaces of the solid's `faces`, whatever their ranks became.
fn same_faces(solid: &Solid, r: &solidcore_record::brep::Brep, faces: &[usize]) -> Vec<usize> {
    let surfaces: Vec<&Surface> = faces.iter().map(|&f| &solid.record().faces[f].surface).collect();
    (0..r.faces.len()).filter(|&f| surfaces.contains(&&r.faces[f].surface)).collect()
}

/// A solid's edges seen flat.
struct Edges<'a> {
    solid: &'a Solid,
    frame: &'a DAffine3,
    to: DAffine3,
    /// Its faces about axes along the view, in the frame.
    turned: &'a [Option<Turned>],
    query: OnceCell<Query<'a>>,
}

impl Edges<'_> {
    /// What the edges of face `f` go round, and the signed area of its loops as they run; none when
    /// one is not read. `axis`, its own if along the view.
    fn around(&self, f: usize, axis: Option<DVec2>) -> Option<(f64, Vec<Region2>)> {
        let mut loops: Vec<Loop2> = Vec::new();
        for l in &self.solid.record().faces[f].loops {
            let Loop::Edges { edges } = l else { continue };
            let mut segs = Vec::new();
            for oe in edges {
                let seen = self.seen(oe.edge, axis)?;
                if oe.forward {
                    segs.extend(seen);
                } else {
                    segs.extend(seen.iter().rev().map(backwards));
                }
            }
            loops.push(Loop2 { segs });
        }
        let turn: f64 = area(&loops.iter().map(facets).collect());
        if turn < 0.0 {
            loops.iter_mut().for_each(|l| l.segs = l.segs.iter().rev().map(backwards).collect());
        }
        // A seam, run both ways, falls between the two sides of one tile.
        let cover = Tiling::sorted(loops)?;
        (!cover.is_empty()).then_some((turn, cover))
    }

    /// Edge `e` seen flat, from its start to its end: nothing for one seen as a point; none for one
    /// not read, or folded over itself.
    fn seen(&self, e: u32, axis: Option<DVec2>) -> Option<Vec<Seg2>> {
        let shape = self.solid.edge_shape(e)?;
        let flat = |p: DVec3| self.to.transform_point3(p).truncate();
        let (a, b) = shape.ends();
        let (a, b) = (flat(a), flat(b));
        match shape {
            EdgeShape::Line { .. } => return Some((a.distance(b) > SAME).then(|| Seg2::Line { a: at(a), b: at(b) }).into_iter().collect()),
            EdgeShape::Circle { centre, normal, radius, .. } if self.to.transform_vector3(normal).truncate().length() <= LEAN => {
                let c = flat(centre);
                let sweep = shape.sweep() * self.to.transform_vector3(normal).z.signum();
                return Some(vec![Seg2::Arc { center: at(c), radius, start: (a - c).to_angle(), sweep }]);
            }
            _ => {}
        }
        // SolidCore's booleans leave a curve they traced, whatever it is: known by where it runs.
        let query = self.query.get_or_init(|| Query::new(self.solid.record()));
        let [from, until] = query.edge_interval(e as usize)?;
        let step = (until - from) / f64::from(STEPS);
        let samples: Vec<(DVec2, DVec2)> = (0..=STEPS)
            .map(|k| query.edge_at(e as usize, from + step * f64::from(k)))
            .map(|p| p.map(|(p, d)| (flat(DVec3::new(p.x, p.y, p.z)), self.to.transform_vector3(DVec3::new(d.x, d.y, d.z)).truncate())))
            .collect::<Option<_>>()?;
        let points: Vec<DVec2> = samples.iter().map(|s| s.0).collect();
        // On a bore's wall along the view, it is seen on the bore's circle; else on one about the
        // face's own axis; else, in a plane along the view (the part's edge), as a line; else on any
        // circle.
        let wall = self.solid.edge_faces(e).into_iter().filter_map(|f| self.turned[f as usize]).find(|t| t.slope == 0.0);
        let known = wall.map(|t| (t.origin.truncate(), t.radius)).or_else(|| axis.map(|c| (c, points[0].distance(c))));
        if let Some(s) = known.and_then(|(c, r)| on_circle(&points, c, r, TRACED)) {
            return Some(vec![s]);
        }
        if let Some(straight) = on_line(&points) {
            return straight.map(|s| vec![s]);
        }
        if let Some(s) = through(&points).and_then(|(c, r)| on_circle(&points, c, r, SAME / 2.0)) {
            return Some(vec![s]);
        }
        if let EdgeShape::Circle { centre, normal, radius, a, .. } = shape {
            // Seen at a slant: conics, as a slope's edges are (its neighbour's may be this one).
            let (x, n) = ((a - centre).normalize(), normal.normalize());
            let turn = DMat2::from_cols(self.to.transform_vector3(x).truncate(), self.to.transform_vector3(n.cross(x)).truncate());
            let arc = Seg2::Arc { center: at(DVec2::ZERO), radius, start: 0.0, sweep: shape.sweep() };
            return Some(laid(&arc, &|p| flat(centre) + turn * p));
        }
        self.free(e).or_else(|| Some(cubics(&samples, step)))
    }

    /// Edge `e`, a free curve, as SolidCore projects it exactly: as it reads a flat face's.
    fn free(&self, e: u32) -> Option<Vec<Seg2>> {
        let r = self.solid.record();
        let edge = &r.edges[e as usize];
        let ends = edge.vertices.map(|v| v3(DVec3::from(r.vertices[v as usize].point)));
        let mut work = 1 << 18;
        let pieces = project_curve(edge.parameters(), edge.interval, true, ends, &view(self.frame), SAME, &mut work)?;
        pieces.into_iter().map(|p| if let PlanarPiece::Seg(s) = p { Some(s) } else { None }).collect()
    }
}

/// The samples joined by cubics of the same tangents.
fn cubics(samples: &[(DVec2, DVec2)], step: f64) -> Vec<Seg2> {
    let one = |w: &[(DVec2, DVec2)]| {
        let ((a, da), (b, db)) = (w[0], w[1]);
        Seg2::Cubic { p0: at(a), p1: at(a + da * step / 3.0), p2: at(b - db * step / 3.0), p3: at(b) }
    };
    samples.windows(2).map(one).collect()
}

/// The circle through the ends of the points' first two thirds.
fn through(points: &[DVec2]) -> Option<(DVec2, f64)> {
    let third = points.len() / 3;
    let (a, b, c) = (points[0], points[third], points[2 * third]);
    let (u, w) = (b - a, c - a);
    let d = 2.0 * u.perp_dot(w);
    if d.abs() < SAG * SAG {
        return None;
    }
    let centre =
        a + DVec2::new(w.y * u.length_squared() - u.y * w.length_squared(), u.x * w.length_squared() - w.x * u.length_squared()) / d;
    Some((centre, centre.distance(a)))
}

/// The arc of this circle the points run along, one way.
fn on_circle(points: &[DVec2], centre: DVec2, radius: f64, within: f64) -> Option<Seg2> {
    if points.iter().any(|p| (p.distance(centre) - radius).abs() > within) {
        return None;
    }
    // By the arc tangent: exact for the small angles of a wide circle.
    let turn = |a: DVec2, b: DVec2| a.perp_dot(b).atan2(a.dot(b));
    let turns: Vec<f64> = points.windows(2).map(|w| turn(w[0] - centre, w[1] - centre)).collect();
    let sweep: f64 = turns.iter().sum();
    if turns.iter().any(|t| t * sweep < 0.0) {
        return None;
    }
    let closed = points[0].distance(points[points.len() - 1]) <= within;
    let sweep = if closed { TAU.copysign(sweep) } else { sweep };
    Some(Seg2::Arc { center: at(centre), radius, start: (points[0] - centre).to_angle(), sweep })
}

/// The line the points run along: `Some(None)` when they turn back on it.
fn on_line(points: &[DVec2]) -> Option<Option<Seg2>> {
    let a = points[0];
    let far = points.iter().copied().max_by(|p, q| p.distance(a).total_cmp(&q.distance(a)))?;
    let u = (far - a).try_normalize()?;
    if points.iter().any(|p| u.perp_dot(*p - a).abs() > TRACED) {
        return None;
    }
    let onward = points.windows(2).all(|w| u.dot(w[1] - w[0]) >= -SAME);
    Some(onward.then(|| Seg2::Line { a: at(a), b: at(points[points.len() - 1]) }))
}
