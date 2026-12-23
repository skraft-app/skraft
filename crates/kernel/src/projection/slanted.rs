//! A slanted planar face seen along the view, exactly (docs/model/projection.md#slanted-faces):
//! read in its own plane, then laid on the view's, an affine map; by its corners alone when its
//! edges are straight.

use std::f64::consts::FRAC_PI_2;
use std::rc::Rc;

use glam::{DAffine3, DMat2, DVec2, DVec3};
use solidcore_ops::prism::conic_ellipse;
use solidcore_record::brep::Shell;
use solidcore_record::{Loop2, Plane, Region2, Seg2};

use super::tiling::{at, v};
use crate::Solid;
use crate::paneling::straight_face;
use crate::polyhedron::newell;
use crate::snaps::plane_of;

/// Under this lean a plane is across the view or along it, as SolidCore's `parallel_faces` has it.
pub(super) const LEAN: f64 = 1e-9;
/// An ellipse as near to a circle (mm) is one: a bore along the view through a slanted face.
const ROUND: f64 = 1e-6;

/// The height of a face over the view's plane, at a point of it.
#[derive(Clone, Debug)]
pub(super) enum Height {
    Flat(f64),
    /// At the frame's origin, and what it gains along X and Y.
    Slope {
        at: f64,
        grade: DVec2,
    },
    /// Another curved face's, by its mesh.
    Round(Rc<Vec<[DVec3; 3]>>),
    /// At its axis, and what it gains away from it: a countersink's rises.
    Cone {
        centre: DVec2,
        apex: f64,
        rise: f64,
    },
}

impl Height {
    /// Of the plane at `level` along `normal`, turned to the view.
    fn slanted(normal: DVec3, level: f64) -> Height {
        Height::Slope { at: level / normal.z, grade: -normal.truncate() / normal.z }
    }

    pub fn is_flat(&self) -> bool {
        matches!(self, Height::Flat(_))
    }

    pub fn over(&self, p: DVec2) -> f64 {
        match self {
            Height::Flat(at) => *at,
            Height::Slope { at, grade } => at + grade.dot(p),
            Height::Cone { centre, apex, rise } => apex + rise * p.distance(*centre),
            Height::Round(mesh) => on_mesh(mesh, p),
        }
    }
}

/// How high the mesh is over a point, by its triangle there (or the nearest to be).
fn on_mesh(mesh: &[[DVec3; 3]], p: DVec2) -> f64 {
    let shares = |[a, b, c]: &[DVec3; 3]| {
        let (u, w, q) = ((*b - *a).truncate(), (*c - *a).truncate(), p - a.truncate());
        let d = u.perp_dot(w);
        let (s, t) = (q.perp_dot(w) / d, u.perp_dot(q) / d);
        ((1.0 - s - t).min(s).min(t), a.z + (b.z - a.z) * s + (c.z - a.z) * t)
    };
    let over = mesh.iter().map(shares).filter(|s| s.0.is_finite()).max_by(|a, b| a.0.total_cmp(&b.0));
    over.map_or(f64::NEG_INFINITY, |s| s.1)
}

/// The solid's planar faces neither across the view nor along it.
#[derive(Default)]
pub(super) struct Slanted {
    /// How many there are.
    pub total: usize,
    /// Those of straight edges, laid on the view, each with whether it is turned to it: read from
    /// the record, a faceted shape having thousands, each in a plane of its own.
    pub straight: Vec<(bool, Region2, Height)>,
    /// The normals of the others, turned to the view, each once: no straight face has them.
    pub directions: Vec<DVec3>,
}

pub(super) fn slanted(solid: &Solid, frame: &DAffine3) -> Slanted {
    let r = solid.record();
    let to = frame.inverse();
    let points: Vec<DVec3> = r.vertices.iter().map(|v| to.transform_point3(DVec3::from_array(v.point))).collect();
    let mut out = Slanted::default();
    let mut straight = Vec::new();
    let mut read = vec![false; r.faces.len()];
    for shell in &r.shells {
        let Shell::Faces { faces, .. } = shell else { continue };
        for of in faces {
            let Some(plane) = plane_of(&r.faces[of.face as usize].surface) else { continue };
            let n = to.matrix3 * plane.normal;
            if n.z.abs() <= LEAN || n.z.abs() >= 1.0 - LEAN || std::mem::replace(&mut read[of.face as usize], true) {
                continue;
            }
            out.total += 1;
            let n = n * n.z.signum();
            match straight_face(r, of, &points) {
                Ok(Some((outer, holes))) => straight.push((n, to.transform_point3(plane.point).dot(n), outer, holes)),
                Ok(None) => {}
                Err(_) if out.directions.iter().any(|d| d.dot(n) >= 1.0 - LEAN) => {}
                Err(_) => out.directions.push(n),
            }
        }
    }
    for (n, level, outer, holes) in straight {
        if out.directions.iter().any(|d| d.dot(n) >= 1.0 - LEAN) {
            continue;
        }
        let up = newell(outer.iter().map(|&i| points[i])).z > 0.0;
        let one = |ring: &Vec<usize>| {
            let mut p: Vec<DVec2> = ring.iter().map(|&i| points[i].truncate()).collect();
            if !up {
                p.reverse();
            }
            Loop2 { segs: (0..p.len()).map(|i| Seg2::Line { a: at(p[i]), b: at(p[(i + 1) % p.len()]) }).collect() }
        };
        let region = Region2 { outer: one(&outer), holes: holes.iter().map(one).collect() };
        out.straight.push((up, region, Height::slanted(n, level)));
    }
    out
}

/// How a plane of normal `normal` (in the frame, turned to the view) through the frame's origin
/// lies on the view.
pub(super) struct Laying {
    pub plane: Plane,
    normal: DVec3,
    /// The plane's axes seen flat, and how far a level along its normal shifts them.
    axes: DMat2,
}

impl Laying {
    pub fn new(frame: &DAffine3, normal: DVec3) -> Laying {
        let (x, y) = normal.any_orthonormal_pair();
        let world = |a: DVec3| super::read::v3(frame.matrix3 * a);
        Laying {
            plane: Plane { origin: super::read::v3(frame.translation), x: world(x), y: world(y) },
            normal,
            axes: DMat2::from_cols(x.truncate(), y.truncate()),
        }
    }

    /// A face's region at `level` along the normal, laid on the view, and its height there.
    pub fn lay(&self, region: &Region2, level: f64) -> (Region2, Height) {
        let to = |p: DVec2| self.axes * p + self.normal.truncate() * level;
        let one = |l: &Loop2| Loop2 { segs: l.segs.iter().flat_map(|s| laid(s, &to)).collect() };
        (Region2 { outer: one(&region.outer), holes: region.holes.iter().map(one).collect() }, Height::slanted(self.normal, level))
    }
}

/// A segment through an affine map: its control points', an arc first made conics.
pub(super) fn laid(s: &Seg2, to: &impl Fn(DVec2) -> DVec2) -> Vec<Seg2> {
    let map = |p| at(to(v(p)));
    match *s {
        Seg2::Line { a, b } => vec![Seg2::Line { a: map(a), b: map(b) }],
        Seg2::Arc { center, radius, start, sweep } => {
            let n = (sweep.abs() / FRAC_PI_2 - 1e-9).ceil().max(1.0);
            let half = sweep / n / 2.0;
            let on = |t: f64, r: f64| at(to(v(center) + DVec2::from_angle(t) * r));
            (0..n as usize)
                .map(|k| start + half * (2 * k + 1) as f64)
                .map(|mid| {
                    rounded(Seg2::Conic {
                        a: on(mid - half, radius),
                        apex: on(mid, radius / half.cos()),
                        b: on(mid + half, radius),
                        w: half.cos(),
                    })
                })
                .collect()
        }
        Seg2::Cubic { p0, p1, p2, p3 } => vec![Seg2::Cubic { p0: map(p0), p1: map(p1), p2: map(p2), p3: map(p3) }],
        Seg2::Conic { a, apex, b, w } => vec![rounded(Seg2::Conic { a: map(a), apex: map(apex), b: map(b), w })],
        Seg2::Bezier { n, p } => vec![Seg2::Bezier { n, p: p.map(map) }],
    }
}

/// A conic lying on a circle as an arc of it.
fn rounded(s: Seg2) -> Seg2 {
    let Seg2::Conic { a, apex, b, w } = s else { return s };
    let Some(e) = conic_ellipse(a, apex, b, w).filter(|_| w > 0.0) else { return s };
    let radius = v(e.major).length();
    if radius * (1.0 - e.ratio).abs() > ROUND {
        return s;
    }
    let (from, to) = (v(a) - v(e.center), v(b) - v(e.center));
    Seg2::Arc { center: e.center, radius, start: from.to_angle(), sweep: from.perp_dot(to).atan2(from.dot(to)) }
}
