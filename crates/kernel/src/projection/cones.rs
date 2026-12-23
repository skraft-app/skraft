//! A cone along the view, seen flat exactly (docs/model/projection.md#cones): a countersink, a
//! chamfered rim, a drill's tip. Turned one way all over, it covers what its edges go round.

use std::cell::OnceCell;
use std::f64::consts::TAU;

use glam::{DAffine3, DVec2, DVec3};
use solidcore::Kernel;
use solidcore::surface::face_surface::analytic_label;
use solidcore_ops::query::Query;
use solidcore_record::brep::{Loop, Shell, Surface};
use solidcore_record::{Loop2, Region2, Seg2};

use super::slanted::{Height, LEAN};
use super::tiling::{SAME, Tiling, area, at, backwards, facets};
use crate::Solid;
use crate::topo::{EdgeShape, Turned};

/// How far a traced curve may run from the line or the circle it is (mm).
const TRACED: f64 = 1e-4;
/// How many steps a traced curve is looked at in.
const STEPS: u32 = 32;

/// The solid's faces on a cone along the view, laid on it, each with whether it is turned to it.
/// One with an edge not seen as a line or an arc is left out.
pub(super) fn cones(solid: &Solid, frame: &DAffine3) -> Vec<(bool, Vec<Region2>, Height)> {
    let to = frame.inverse();
    let r = solid.record();
    let turned: Vec<Option<Turned>> =
        (0..r.faces.len()).map(|f| recognised(solid, f).map(|t| t.placed(&to)).filter(|t| t.axis.truncate().length() <= LEAN)).collect();
    let query = OnceCell::new();
    let mut out = Vec::new();
    let mut read = vec![false; r.faces.len()];
    for shell in &r.shells {
        let Shell::Faces { faces, .. } = shell else { continue };
        for of in faces {
            let Some(cone) = turned[of.face as usize].filter(|t| t.slope != 0.0) else { continue };
            if std::mem::replace(&mut read[of.face as usize], true) {
                continue;
            }
            let edge = |e: u32| seen_edge(solid, e, &to, cone.origin.truncate(), &turned, &query);
            let mut loops: Vec<Loop2> = Vec::new();
            let mut whole = true;
            for l in &r.faces[of.face as usize].loops {
                let Loop::Edges { edges } = l else { continue };
                let segs: Option<Vec<Option<Seg2>>> =
                    edges.iter().map(|oe| edge(oe.edge).map(|s| s.map(|s| if oe.forward { s } else { backwards(&s) }))).collect();
                match segs {
                    Some(s) => loops.push(Loop2 { segs: s.into_iter().flatten().collect() }),
                    None => whole = false,
                }
            }
            if !whole || loops.is_empty() {
                continue;
            }
            // The loops run about the outward normal, once the face's sense is counted: counter-
            // clockwise as seen from above when it is turned there.
            let turn: f64 = area(&loops.iter().map(facets).collect());
            let up = (turn > 0.0) == of.forward;
            if turn < 0.0 {
                loops.iter_mut().for_each(|l| l.segs = l.segs.iter().rev().map(backwards).collect());
            }
            // Its seam, run both ways, falls between the two sides of one tile.
            let Some(cover) = Tiling::sorted(loops) else { continue };
            // z = origin + v, the radius = radius + v slope.
            let along = cone.axis.z.signum();
            let rise = along / cone.slope;
            let apex = cone.origin.z - cone.radius * rise;
            out.push((up, cover, Height::Cone { centre: cone.origin.truncate(), apex, rise }));
        }
    }
    out
}

/// Face `f` on a cylinder or a cone, one held as a spline too (as many STEP files hold them): the
/// one SolidCore proves it is.
fn recognised(solid: &Solid, f: usize) -> Option<Turned> {
    let face = &solid.record().faces[f];
    if !matches!(face.surface, Surface::RationalSpline { .. }) {
        return solid.face_turned(f as u32);
    }
    let net = solidcore_convert::surface(&face.surface).ok()?;
    let label = analytic_label(&Kernel::default(), &net, face.domain).ok()??;
    solid.face_turned_as(f as u32, &solidcore_convert::record_surface(label).ok()?)
}

/// Edge `e` of a cone about `axis` (`turned`, the solid's faces about axes along the view) seen flat, from its start to its end: `Some(None)` for one seen
/// as a point, none for one neither straight nor round there.
fn seen_edge<'a>(
    solid: &'a Solid,
    e: u32,
    to: &DAffine3,
    axis: DVec2,
    turned: &[Option<Turned>],
    query: &OnceCell<Query<'a>>,
) -> Option<Option<Seg2>> {
    let shape = solid.edge_shape(e)?;
    let flat = |p: DVec3| to.transform_point3(p).truncate();
    let (a, b) = shape.ends();
    let (a, b) = (flat(a), flat(b));
    match shape {
        EdgeShape::Line { .. } => return Some((a.distance(b) > SAME).then(|| Seg2::Line { a: at(a), b: at(b) })),
        EdgeShape::Circle { centre, normal, radius, .. } if to.transform_vector3(normal).truncate().length() <= LEAN => {
            let c = flat(centre);
            let sweep = shape.sweep() * to.transform_vector3(normal).z.signum();
            return Some(Some(Seg2::Arc { center: at(c), radius, start: (a - c).to_angle(), sweep }));
        }
        _ => {}
    }
    // SolidCore's booleans leave a curve they traced, whatever it is: known by where it runs.
    let query = query.get_or_init(|| Query::new(solid.record()));
    let [from, until] = query.edge_interval(e as usize)?;
    let points: Vec<DVec2> = (0..=STEPS)
        .map(|k| query.edge_at(e as usize, from + (until - from) * f64::from(k) / f64::from(STEPS)))
        .map(|p| p.map(|(p, _)| flat(DVec3::new(p.x, p.y, p.z))))
        .collect::<Option<_>>()?;
    // On a bore's wall along the view, it is seen on the bore's circle; else on one about the
    // cone's own axis; else, in a plane along the view (the part's edge), as a line.
    let wall = solid.edge_faces(e).into_iter().filter_map(|f| turned[f as usize]).find(|t| t.slope == 0.0);
    let (centre, radius) = wall.map_or((axis, points[0].distance(axis)), |t| (t.origin.truncate(), t.radius));
    on_circle(&points, centre, radius).or_else(|| on_line(&points)).map(Some)
}

/// The arc of this circle the points run along, one way.
fn on_circle(points: &[DVec2], centre: DVec2, radius: f64) -> Option<Seg2> {
    if points.iter().any(|p| (p.distance(centre) - radius).abs() > TRACED) {
        return None;
    }
    // By the arc tangent: exact for the small angles of a wide circle.
    let turn = |a: DVec2, b: DVec2| a.perp_dot(b).atan2(a.dot(b));
    let turns: Vec<f64> = points.windows(2).map(|w| turn(w[0] - centre, w[1] - centre)).collect();
    let sweep: f64 = turns.iter().sum();
    if turns.iter().any(|t| t * sweep < 0.0) {
        return None;
    }
    let closed = points[0].distance(points[points.len() - 1]) <= TRACED;
    let sweep = if closed { TAU.copysign(sweep) } else { sweep };
    Some(Seg2::Arc { center: at(centre), radius, start: (points[0] - centre).to_angle(), sweep })
}

/// The line the points run along, one way.
fn on_line(points: &[DVec2]) -> Option<Seg2> {
    let (a, b) = (points[0], points[points.len() - 1]);
    let u = (b - a).try_normalize()?;
    let straight = points.iter().all(|p| u.perp_dot(*p - a).abs() <= TRACED);
    let onward = points.windows(2).all(|w| u.dot(w[1] - w[0]) >= 0.0);
    (straight && onward).then(|| Seg2::Line { a: at(a), b: at(b) })
}
