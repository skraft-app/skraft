//! A panel as the kernel makes it ([`crate::Task::Panel`]): the paneling computed on the source's
//! faces by their names, one panel built as an exact solid in its axes, its faces named so that a
//! round or a machining over it holds when the source changes
//! (docs/decisions/0078-generators-parts-made-from-a-source.md).

use std::cell::OnceCell;
use std::collections::HashMap;

use glam::{DAffine3, DVec2, DVec3};
use solidcore_record::brep::{Brep as Record, Loop, Shell};

use super::named::{PANEL_LEVEL, PANEL_SOURCE, PANEL_ZONE, PanelMade, PanelTask, source_tags};
use super::trims::{BOX_QUADS, Side};
use super::{ArcCut, PanelFace, PanelMesh, panels};
use crate::names::{FaceMap, FaceName, FaceTag, InputNames, under};
use crate::snaps::plane_of;
use crate::{BooleanOp, Error, Plane, PolyFace, Polyhedron, Result, Solid};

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

/// What `cut` takes off, a little past both levels: beyond its edge, between the rays through
/// its ends — a convex arc's out to past the loose panel (its pushed chords meet a little beyond
/// their reach), a concave one's in to its centre. Its edge square to the face (an offset the
/// same across the thickness), a prism, the quicker; else its profile in a half plane through the
/// axis, turned about it over the sweep (a cone).
fn cutter(cut: &ArcCut) -> Result<Solid> {
    use solidcore::Point2;
    use solidcore::prism::profile::Seg2;
    let u = (cut.start - cut.centre).normalize();
    let (h0, h1) = (cut.heights[0] - 1.0, cut.heights[1] + 1.0);
    let (r0, r1) = (cut.radius_at(h0).max(0.0), cut.radius_at(h1).max(0.0));
    let far = 1.5 * (cut.radius + cut.reach);
    if (r0 - r1).abs() < super::geom::TOLERANCE * 1e-3 {
        let v = cut.axis.cross(u);
        let polar = |rho: f64, a: f64| Point2::new(rho * a.cos(), rho * a.sin());
        let (rho, sweep) = (r0, cut.sweep);
        let origin = Point2::new(0.0, 0.0);
        // A whole turn (a cylinder's cap): a ring, the arc's circle a hole in a disc.
        if sweep.abs() > std::f64::consts::TAU - 1e-6 {
            let outer = vec![Seg2::Arc { center: origin, radius: far, start: 0.0, sweep: std::f64::consts::TAU }];
            let hole = vec![Seg2::Arc { center: origin, radius: rho, start: 0.0, sweep: -std::f64::consts::TAU }];
            return Solid::new_extruded_region(cut.centre, u, v, outer, vec![hole], h0, h1);
        }
        let segs = if sweep > 0.0 {
            vec![
                Seg2::Line { a: polar(rho, 0.0), b: polar(far, 0.0) },
                Seg2::Arc { center: Point2::new(0.0, 0.0), radius: far, start: 0.0, sweep },
                Seg2::Line { a: polar(far, sweep), b: polar(rho, sweep) },
                Seg2::Arc { center: Point2::new(0.0, 0.0), radius: rho, start: sweep, sweep: -sweep },
            ]
        } else {
            vec![
                Seg2::Line { a: Point2::new(0.0, 0.0), b: polar(rho, sweep) },
                Seg2::Arc { center: Point2::new(0.0, 0.0), radius: rho, start: sweep, sweep: -sweep },
                Seg2::Line { a: polar(rho, 0.0), b: Point2::new(0.0, 0.0) },
            ]
        };
        return Solid::new_extruded_region(cut.centre, u, v, segs, Vec::new(), h0, h1);
    }
    let at = |rho: f64, h: f64| cut.centre + u * rho + cut.axis * h;
    let profile = if cut.sweep > 0.0 {
        vec![at(r0, h0), at(far, h0), at(far, h1), at(r1, h1)]
    } else {
        vec![at(0.0, h0), at(r0, h0), at(r1, h1), at(0.0, h1)]
    };
    Solid::new_turned(&profile, cut.centre, cut.axis * cut.sweep.signum(), cut.sweep.abs())
}

/// A panel built: its solid in its axes, the polyhedron it was made from (in them too) and what
/// each of its faces is, its cuts moved into them.
pub(super) struct Built {
    pub solid: Solid,
    pub poly: Polyhedron,
    pub kinds: Vec<PanelFace>,
    pub cuts: Vec<ArcCut>,
    /// The planes the source, or another panel, bounds it by past its own faces ([`super::Trims`]),
    /// each with the face of the mesh it comes from.
    pub bounds: Vec<(Plane, usize)>,
}

/// The turns about blue a panel's booleans are tried in, SolidCore's failing by where the panel
/// lies (a workaround, until they hold there).
const TURNS: [f64; 4] = [0.0, -0.7, 0.4, 1.3];

/// `a` `op` `b`, both about the same axes: tried again turned about blue should SolidCore fail, as
/// a panel's cuts are ([`super::Panel::built`]). Nothing left is its answer, not a failure.
fn boolean_turned(a: &Solid, b: &Solid, op: BooleanOp) -> Result<Solid> {
    let mut first = None;
    for turn in TURNS {
        let made = if turn == 0.0 {
            a.boolean(b, op)
        } else {
            let t = DAffine3::from_rotation_z(turn);
            a.transformed(&t).and_then(|a| a.boolean(&b.transformed(&t)?, op)).and_then(|s| s.transformed(&t.inverse()))
        };
        match made {
            Err(e @ Error::Empty(_)) => return Err(e),
            Err(e) => {
                first.get_or_insert(e);
            }
            made => return made,
        }
    }
    Err(first.expect("a turn tried"))
}

/// `solid` `op` `tool`, for a panel: nothing left of it, it is thinner than asked.
fn less(solid: &Solid, tool: &Solid, op: BooleanOp) -> Result<Solid> {
    match boolean_turned(solid, tool, op) {
        Err(Error::Empty(_)) => Err(Error::ThinPanel),
        made => made,
    }
}

/// `plane` moved by the rigid `t`.
fn placed(plane: &Plane, t: &DAffine3) -> Plane {
    Plane { point: t.transform_point3(plane.point), normal: t.transform_vector3(plane.normal) }
}

/// Has `solid`, in a panel's axes, a face on its level `z`?
fn has_level(solid: &Solid, z: f64) -> bool {
    solid.planes().any(|p| p.normal.z.abs() > 1.0 - 1e-6 && (p.point.z - z).abs() < super::geom::TOLERANCE)
}

/// The box of corners `c` (bit 0, 1, 2 its three directions) as a solid.
fn boxed(c: &[DVec3]) -> Result<Solid> {
    let centre = c.iter().copied().sum::<DVec3>() / 8.0;
    let faces = BOX_QUADS
        .iter()
        .map(|q| {
            let p: Vec<DVec3> = q.iter().map(|&i| c[i as usize]).collect();
            let mut normal = (p[2] - p[0]).cross(p[3] - p[1]);
            let mut loop_ = q.to_vec();
            // Turned outward, whichever way its directions run.
            if normal.dot(p[0] - centre) < 0.0 {
                normal = -normal;
                loop_.reverse();
            }
            PolyFace { normal, loops: vec![loop_] }
        })
        .collect();
    Solid::from_polyhedron(&Polyhedron { vertices: c.to_vec(), faces })
}

impl super::Panel {
    /// The panel as it is made, in its own axes: on its side of the source ([`Self::aside`]), then
    /// less the panels `all` it runs into, or of each what lies beyond the plane between them.
    /// [`Error::ThinPanel`] when one of its two levels is gone whole: the panel thinner than asked
    /// all over.
    fn settled(&self, all: &[super::Panel], mesh: &PanelMesh, records: &[u32], source: &Solid) -> Result<Built> {
        let mut built = self.aside(mesh, records, source)?;
        if self.trims.yields.is_empty() {
            return Ok(built);
        }
        let to_frame = self.frame.inverse();
        let mut solid = built.solid;
        for y in &self.trims.yields {
            let other = &all[y.to];
            let made = match other.aside(mesh, records, source) {
                // Refused itself: nothing to butt against.
                Err(Error::ThinPanel) => continue,
                made => made?,
            };
            let place = to_frame * other.frame;
            let mut tool = made.solid.transformed(&place)?;
            if let Some(beyond) = &y.beyond {
                let b = placed(beyond, &to_frame);
                // The half space beyond the plane, as a box holding the other.
                let reach =
                    tool.record().vertices.iter().map(|v| DVec3::from_array(v.point).distance(b.point)).fold(self.reach(), f64::max) * 2.0
                        + 10.0;
                let u = b.normal.any_orthonormal_vector();
                let v = b.normal.cross(u);
                let corners: Vec<DVec3> = (0..8)
                    .map(|k| {
                        let side = |bit: usize| if k & bit == 0 { -reach } else { reach };
                        b.point + u * side(1) + v * side(2) + b.normal * if k & 4 == 0 { 0.0 } else { reach }
                    })
                    .collect();
                tool = match boolean_turned(&tool, &boxed(&corners)?, BooleanOp::Intersection) {
                    Err(Error::Empty(_)) => continue,
                    tool => tool?,
                };
                built.bounds.push((b, other.face));
            }
            solid = less(&solid, &tool, BooleanOp::Difference)?;
            for (f, kind) in made.poly.faces.iter().zip(&made.kinds) {
                let from = match kind {
                    PanelFace::Ground | PanelFace::Up => other.face,
                    PanelFace::Side(Some(f)) => *f,
                    PanelFace::Side(None) => continue,
                };
                let point = made.poly.vertices[f.loops[0][0] as usize];
                built.bounds.push((placed(&Plane { point, normal: f.normal.normalize_or_zero() }, &place), from));
            }
            // What bounds the other past its own faces may bound this one.
            built.bounds.extend(made.bounds.iter().map(|(p, f)| (placed(p, &place), *f)));
        }
        built.solid = self.kept(solid)?;
        Ok(built)
    }

    /// The panel built, on its side of `source`: within the lump of it its face bounds, or out of
    /// it, that lump's openings filled.
    fn aside(&self, mesh: &PanelMesh, records: &[u32], source: &Solid) -> Result<Built> {
        let mut built = self.built()?;
        let Some(side) = self.trims.source else { return Ok(built) };
        let to_frame = self.frame.inverse();
        let lump = super::filled::filled(source.record(), records[self.face] as usize)
            .ok_or_else(|| Error::Kernel { call: "panel".into(), message: "the source's lump".into() })?;
        let op = match side {
            Side::Within => BooleanOp::Intersection,
            Side::Without => BooleanOp::Difference,
        };
        built.solid = self.kept(less(&built.solid, &lump.transformed(&to_frame)?, op)?)?;
        for (f, &r) in records.iter().enumerate().filter(|(f, _)| !mesh.is_facet(*f)) {
            built.bounds.extend(plane_of(&source.record().faces[r as usize].surface).map(|p| (placed(&p, &to_frame), f)));
        }
        Ok(built)
    }

    /// What is kept of `solid`, the panel cut: its pieces on the face it lines, not one left
    /// across what cut it (past a wall thinner than the panel); refused without one of its levels.
    fn kept(&self, solid: Solid) -> Result<Solid> {
        let levels = self.levels();
        let mut kept = solid;
        if kept.pieces() > 1 {
            let r = kept.record();
            let mut on_face: Vec<Solid> = Vec::new();
            let mut seen = 0;
            for region in r.regions.iter().skip(1).filter(|region| !region.void) {
                let Some(f) = region.shells.iter().find_map(|&s| match &r.shells[s as usize] {
                    Shell::Faces { faces, .. } => faces.first(),
                    _ => None,
                }) else {
                    continue;
                };
                seen += 1;
                let piece = super::filled::lump(r, f.face as usize, false)
                    .ok_or_else(|| Error::Kernel { call: "panel".into(), message: "a piece of it".into() })?;
                if has_level(&piece, levels[0]) {
                    on_face.push(piece);
                }
            }
            if on_face.len() < seen {
                let mut pieces = on_face.into_iter();
                let first = pieces.next().ok_or(Error::ThinPanel)?;
                kept = pieces.try_fold(first, |a, b| boolean_turned(&a, &b, BooleanOp::Union))?;
            }
        }
        if levels.iter().all(|&z| has_level(&kept, z)) { Ok(kept) } else { Err(Error::ThinPanel) }
    }

    /// Its levels along blue: its face's plane, and across.
    fn levels(&self) -> [f64; 2] {
        let to_frame = self.frame.inverse();
        let up = self.faces.iter().find(|(_, k)| *k == PanelFace::Up).and_then(|(p, _)| p.first());
        [0.0, up.map_or(0.0, |p| to_frame.transform_point3(*p).z)]
    }

    /// The longest reach of its corners from its axes' origin.
    fn reach(&self) -> f64 {
        self.faces.iter().flat_map(|(p, _)| p).map(|p| p.distance(self.frame.translation)).fold(0.0, f64::max)
    }

    /// The panel built as an exact solid in its own axes: its polyhedron, then its arcs' cuts
    /// (docs/decisions/0079-paneling-exact-curved-edges.md).
    pub(super) fn built(&self) -> Result<Built> {
        let (poly, kinds) = self.polyhedron();
        let to_frame = self.frame.inverse();
        let poly = Polyhedron {
            vertices: poly.vertices.iter().map(|p| to_frame.transform_point3(*p)).collect(),
            faces: poly.faces.iter().map(|f| PolyFace { normal: to_frame.transform_vector3(f.normal), loops: f.loops.clone() }).collect(),
        };
        let cuts: Vec<ArcCut> = self.cuts.iter().map(|c| c.moved(&to_frame)).collect();
        // A face whose outline is one whole circle (a cylinder's cap): the disc across the
        // thickness, at once.
        if let [cut] = cuts.as_slice()
            && cut.sweep.abs() > std::f64::consts::TAU - 1e-6
        {
            use solidcore::Point2;
            use solidcore::prism::profile::Seg2;
            let u = (cut.start - cut.centre).normalize();
            let disc = vec![Seg2::Arc { center: Point2::new(0.0, 0.0), radius: cut.radius, start: 0.0, sweep: std::f64::consts::TAU }];
            let (lo, hi) = (cut.thickness.min(0.0), cut.thickness.max(0.0));
            let solid = Solid::new_extruded_region(cut.centre, u, cut.axis.cross(u), disc, Vec::new(), lo, hi)?;
            return Ok(Built { solid, poly, kinds, cuts, bounds: Vec::new() });
        }
        // Square sided, its arcs convex about blue: its outline with its arcs, extruded — no
        // boolean.
        if let Some(Ok(solid)) = self.profiled(&poly, &cuts) {
            return Ok(Built { solid, poly, kinds, cuts, bounds: Vec::new() });
        }
        // SolidCore's boolean along an arc fails by the case, its rays on the panel's sides or
        // a little past them, and by where the panel lies: each cut tried both ways, then the
        // whole made again in axes turned about blue.
        let mut first = None;
        for turn in TURNS {
            match self.cut_in(&poly, &cuts, &to_frame, turn) {
                Ok(solid) => return Ok(Built { solid, poly, kinds, cuts, bounds: Vec::new() }),
                Err(e) => {
                    first.get_or_insert(e);
                }
            }
        }
        Err(first.expect("a turn tried"))
    }

    /// The panel as its outline extruded, when it can be (docs/decisions/0079-paneling-exact-curved-edges.md):
    /// square sided (its faces level or upright), no wedge, each cut a convex arc about blue of
    /// one radius across the thickness. Its lower level's outline (in its axes) has each run of
    /// corners beyond an arc, within its rays, made that arc, between where the outline
    /// crosses it. None when it cannot be so (an outline leaving a cut by its rays, two cuts
    /// over one corner): the boolean then.
    fn profiled(&self, poly: &Polyhedron, cuts: &[ArcCut]) -> Option<Result<Solid>> {
        use solidcore::Point2;
        use solidcore::prism::profile::Seg2;
        use std::f64::consts::TAU;
        if !self.wedges.is_empty() || cuts.is_empty() {
            return None;
        }
        let level = |c: &ArcCut| c.axis.normalize().z.abs() > 1.0 - 1e-9;
        if !cuts.iter().all(|c| c.sweep > 0.0 && level(c) && (c.offset[0] - c.offset[1]).abs() < 1e-9) {
            return None;
        }
        // Its faces level or upright; its lowest level one loop.
        let mut lowest: Option<(f64, &Vec<u32>)> = None;
        for f in &poly.faces {
            let n = f.normal.normalize_or_zero();
            if n.z.abs() > 1.0 - 1e-9 {
                let [l] = f.loops.as_slice() else { return None };
                let z = poly.vertices[l[0] as usize].z;
                if lowest.is_none_or(|(lz, _)| z < lz) {
                    lowest = Some((z, l));
                }
            } else if n.z.abs() > 1e-6 {
                // Upright within a micron a metre: a source's faces made by a boolean are off
                // square by some 1e-8.
                return None;
            }
        }
        let (lo, ring) = lowest?;
        let hi = poly.vertices.iter().map(|v| v.z).fold(f64::MIN, f64::max);
        let mut pts: Vec<DVec2> = ring.iter().map(|&i| poly.vertices[i as usize].truncate()).collect();
        let area: f64 = (0..pts.len()).map(|i| pts[i].perp_dot(pts[(i + 1) % pts.len()])).sum();
        if area < 0.0 {
            pts.reverse();
        }
        let n = pts.len();
        // Each corner's cut: the one it lies beyond, within its rays.
        let mut of: Vec<Option<usize>> = Vec::with_capacity(n);
        for &p in &pts {
            let mut found = None;
            for (k, c) in cuts.iter().enumerate() {
                if c.takes(p.extend(c.centre.z)) {
                    if found.is_some() {
                        return None;
                    }
                    found = Some(k);
                }
            }
            of.push(found);
        }
        let first = (0..n).find(|&i| of[i].is_none())?;
        // Where the edge from `a` to `b` crosses the circle of cut `c`.
        let crossing = |c: &ArcCut, a: DVec2, b: DVec2| -> Option<DVec2> {
            let (centre, r) = (c.centre.truncate(), c.radius_at(0.0));
            let (d, w) = (b - a, a - centre);
            let (qa, qb, qc) = (d.dot(d), 2.0 * w.dot(d), w.dot(w) - r * r);
            let disc = qb * qb - 4.0 * qa * qc;
            if qa < 1e-18 || disc < 0.0 {
                return None;
            }
            let ts = [(-qb - disc.sqrt()) / (2.0 * qa), (-qb + disc.sqrt()) / (2.0 * qa)];
            ts.into_iter().filter(|t| (-1e-9..=1.0 + 1e-9).contains(t)).map(|t| a + d * t).next()
        };
        let pt = |v: DVec2| Point2::new(v.x, v.y);
        let mut segs = Vec::new();
        let mut at = pts[first];
        let mut i = first;
        while i < first + n {
            let next = (i + 1) % n;
            match of[next] {
                None => {
                    segs.push(Seg2::Line { a: pt(at), b: pt(pts[next]) });
                    at = pts[next];
                    i += 1;
                }
                Some(k) => {
                    // A run beyond cut k: from where it leaves the circle to where it comes back.
                    let c = &cuts[k];
                    let mut j = i + 1;
                    while of[j % n] == Some(k) {
                        j += 1;
                        if j > i + n {
                            return None;
                        }
                    }
                    if of[j % n].is_some() {
                        return None;
                    }
                    let enter = crossing(c, pts[i % n], pts[next])?;
                    let leave = crossing(c, pts[(j - 1) % n], pts[j % n])?;
                    let centre = c.centre.truncate();
                    let (u, v) = (enter - centre, leave - centre);
                    let start = u.y.atan2(u.x);
                    let sweep = (u.perp_dot(v)).atan2(u.dot(v)).rem_euclid(TAU);
                    if sweep > c.sweep + 1e-6 {
                        return None;
                    }
                    if at.distance(enter) > 1e-9 {
                        segs.push(Seg2::Line { a: pt(at), b: pt(enter) });
                    }
                    segs.push(Seg2::Arc { center: pt(centre), radius: c.radius_at(0.0), start, sweep });
                    segs.push(Seg2::Line { a: pt(leave), b: pt(pts[j % n]) });
                    at = pts[j % n];
                    i = j;
                }
            }
        }
        Some(Solid::new_extruded_region(DVec3::ZERO, DVec3::X, DVec3::Y, segs, Vec::new(), lo, hi))
    }

    /// The panel's polyhedron `poly` (in its axes, `to_frame` taking the source's there) less
    /// its cuts and wedges, made in those axes turned by `turn` about blue, then turned back.
    fn cut_in(&self, poly: &Polyhedron, cuts: &[ArcCut], to_frame: &DAffine3, turn: f64) -> Result<Solid> {
        let t = DAffine3::from_rotation_z(turn);
        let turned = Polyhedron {
            vertices: poly.vertices.iter().map(|p| t.transform_point3(*p)).collect(),
            faces: poly.faces.iter().map(|f| PolyFace { normal: t.transform_vector3(f.normal), loops: f.loops.clone() }).collect(),
        };
        let mut solid = Solid::from_polyhedron(&turned)?;
        for cut in cuts {
            let cut = cut.moved(&t);
            // Its rays a little past the panel's sides, else on them.
            let off = |cut: &ArcCut| -> Result<Solid> {
                let s = solid.boolean(&cutter(cut)?, BooleanOp::Difference)?;
                if s.record().faces.is_empty() {
                    return Err(Error::Empty("panel".into()));
                }
                Ok(s)
            };
            solid = match off(&cut) {
                Err(e) if cut.nudged != [0.0, 0.0] => off(&cut.unnudged()).map_err(|_| e)?,
                r => r?,
            };
        }
        for corners in &self.wedges {
            let at: Vec<DVec3> = corners.iter().map(|c| (t * *to_frame).transform_point3(*c)).collect();
            solid = solid.boolean(&boxed(&at)?, BooleanOp::Difference)?;
        }
        if turn != 0.0 {
            solid = solid.transformed(&t.inverse())?;
        }
        Ok(solid)
    }
}

/// A source as a job panels it: its mesh, and each paneling asked of it with its faces' names
/// and its panels — made once for all the panels the job asks of that paneling, a job sending
/// its keys together.
pub struct PanelSource {
    mesh: std::result::Result<(PanelMesh, Vec<u32>), super::SourceError>,
    panelings: Vec<Paneled>,
}

/// A paneling of a [`PanelSource`]: what it is computed from — the source's names, the task's
/// faces, thickness and joints —, the source's faces by their names, its panels.
struct Paneled {
    names: InputNames,
    task: PanelTask,
    tags: Vec<Vec<FaceTag>>,
    panels: Vec<super::Panel>,
    /// The panels that give something up as they are made, by rank: each once, asked for or
    /// compared with.
    settled: Vec<OnceCell<Result<Built>>>,
}

impl Paneled {
    /// Panel `i` as it is made ([`super::Panel::settled`]).
    fn settled(&self, i: usize, mesh: &PanelMesh, records: &[u32], source: &Solid) -> &Result<Built> {
        self.settled[i].get_or_init(|| self.panels[i].settled(&self.panels, mesh, records, source))
    }

    /// Is it the paneling `task` asks over a source named `names`? Its key, candidates and
    /// mirroring left aside: one panel's.
    fn is(&self, names: &InputNames, task: &PanelTask) -> bool {
        self.names == *names
            && self.task.faces == task.faces
            && self.task.thickness == task.thickness
            && self.task.joint == task.joint
            && self.task.joints == task.joints
    }
}

impl PanelSource {
    /// The paneling `task` asks of `solid` (this source), its faces named by `names`: computed
    /// the first time only.
    fn paneled(&mut self, solid: &Solid, names: &InputNames, task: &PanelTask) -> Result<(&PanelMesh, &[u32], &Paneled)> {
        let (mesh, records) = self.mesh.as_ref().map_err(|e| Error::Kernel { call: "panel".to_string(), message: format!("{e:?}") })?;
        let at = match self.panelings.iter().position(|p| p.is(names, task)) {
            Some(at) => at,
            None => {
                let by_record = source_tags(solid.record(), names);
                let tags: Vec<Vec<FaceTag>> = records.iter().map(|&r| by_record.get(r as usize).cloned().unwrap_or_default()).collect();
                let panels = panels(mesh, &mesh.paneling(&tags, task));
                let settled = panels.iter().map(|_| OnceCell::new()).collect();
                self.panelings.push(Paneled { names: names.clone(), task: task.clone(), tags, panels, settled });
                self.panelings.len() - 1
            }
        };
        Ok((mesh, records, &self.panelings[at]))
    }
}

/// The panel of `task.key` in `paneled` (a paneling over `mesh`), and what [`PanelMade`] tells
/// of it — its axes, the first candidate equal to it: none when the face is gone or gives no
/// panel.
fn located(mesh: &PanelMesh, records: &[u32], source: &Solid, paneled: &Paneled, task: &PanelTask) -> Option<(usize, PanelMade)> {
    let Paneled { tags, panels: all, .. } = paneled;
    let face = |tag: &FaceTag| (0..tags.len()).find(|&f| !mesh.is_facet(f) && tags[f].contains(tag));
    let key = face(&task.key)?;
    let rank = |face: usize| all.iter().position(|p| p.face == face);
    let at = rank(key)?;
    let panel = &all[at];
    // One that gives something up is compared as it is made; one that cannot be is equal to none.
    let made = |i: usize| match all[i].trims.is_empty() {
        true => Some(None),
        false => paneled.settled(i, mesh, records, source).as_ref().ok().map(|b| Some(&b.solid)),
    };
    // The first candidate equal to it, its shape made once for them all.
    let sought = if task.candidates.is_empty() { None } else { made(at).and_then(|s| panel.sought(s)) };
    let equal = task.candidates.iter().enumerate().find_map(|(i, tag)| {
        let face = face(tag)?;
        let other = rank(face)?;
        sought.as_ref()?.congruent(&all[other], made(other)?, task.mirrored).map(|t| (i, t))
    });
    Some((at, PanelMade { frame: panel.frame, equal }))
}

impl Solid {
    /// This solid as a job panels it: its [`Solid::panel_mesh`], made once for all the panels
    /// asked of it (a curved source's facets cost the most of a panel's time), as each
    /// paneling's panels are.
    pub fn panel_source(&self) -> PanelSource {
        PanelSource { mesh: self.panel_mesh(), panelings: Vec::new() }
    }

    /// What [`Solid::panel_named_on`] tells of the panel besides its solid, the panel not
    /// built: its solid known already, which candidate it is equal to is still to be found.
    pub fn panel_made_on(&self, source: &mut PanelSource, names: &InputNames, task: &PanelTask) -> Result<PanelMade> {
        let (mesh, records, paneled) = source.paneled(self, names, task)?;
        Ok(located(mesh, records, self, paneled, task).map_or(PanelMade::default(), |(_, made)| made))
    }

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
        self.panel_named_on(&mut self.panel_source(), names, task)
    }

    /// [`Solid::panel_named`] on this solid's [`Solid::panel_source`]: a job's panels of one
    /// source share its mesh and their paneling's panels.
    pub fn panel_named_on(
        &self,
        source: &mut PanelSource,
        names: &InputNames,
        task: &PanelTask,
    ) -> Result<(Solid, Option<FaceMap>, PanelMade)> {
        let (mesh, records, paneled) = source.paneled(self, names, task)?;
        let Some((at, made)) = located(mesh, records, self, paneled, task) else {
            return Ok((Solid::empty(), None, PanelMade::default()));
        };
        let tags = &paneled.tags;
        let built;
        let Built { solid, poly, kinds, cuts, bounds } = if paneled.panels[at].trims.is_empty() {
            built = paneled.panels[at].built()?;
            &built
        } else {
            paneled.settled(at, mesh, records, self).as_ref().map_err(Clone::clone)?
        };
        let r = solid.record();
        let mut zones = 0u32;
        let mut zone_rank: HashMap<usize, u32> = HashMap::new();
        let mut zone = |key: usize| {
            *zone_rank.entry(key).or_insert_with(|| {
                zones += 1;
                zones - 1
            })
        };
        let named = |kind: PanelFace, j: usize, zone: &mut dyn FnMut(usize) -> u32| match kind {
            PanelFace::Ground => vec![FaceTag { path: vec![PANEL_LEVEL], face: FaceName::Bottom }],
            PanelFace::Up => vec![FaceTag { path: vec![PANEL_LEVEL], face: FaceName::Top }],
            PanelFace::Side(Some(f)) => tags[f].iter().map(|t| under(&[PANEL_SOURCE], t)).collect(),
            PanelFace::Side(None) => vec![FaceTag { path: vec![PANEL_ZONE], face: FaceName::Face(zone(j)) }],
        };
        let map: FaceMap = (0..r.faces.len())
            .map(|i| {
                if cuts.is_empty() && bounds.is_empty() {
                    // Each record face is the polyhedron's face holding all its corners.
                    let cs = corners(r, i);
                    let found = poly.faces.iter().position(|f| {
                        cs.iter().all(|c| f.loops[0].iter().any(|&v| poly.vertices[v as usize].distance(*c) < super::geom::TOLERANCE))
                    });
                    return found.map_or_else(Vec::new, |j| named(kinds[j], j, &mut zone));
                }
                // Cut, its planar faces are the polyhedron's by their planes, else what bounds it past
                // its neighbours (the source's face, another panel's), else a ray's, a zone; its
                // curved ones an arc's edge, named by the curved face across it.
                match plane_of(&r.faces[i].surface) {
                    Some(Plane { point: o, normal: n }) => {
                        let on = |v: DVec3, m: DVec3| m.dot(n).abs() > 1.0 - 1e-6 && (o - v).dot(m).abs() < super::geom::TOLERANCE;
                        let found = poly.faces.iter().position(|f| on(poly.vertices[f.loops[0][0] as usize], f.normal.normalize_or_zero()));
                        let bound = || bounds.iter().find(|(p, _)| on(p.point, p.normal)).map(|(_, f)| *f);
                        match found.map(|j| (kinds[j], j)).or_else(|| bound().map(|f| (PanelFace::Side(Some(f)), 0))) {
                            Some((kind, j)) => named(kind, j, &mut zone),
                            None => vec![FaceTag { path: vec![PANEL_ZONE], face: FaceName::Face(zone(poly.faces.len() + i)) }],
                        }
                    }
                    None => {
                        let c = corners(r, i).first().copied();
                        let cut = c.and_then(|c| cuts.iter().find(|k| k.holds(c)));
                        cut.and_then(|k| k.across).map_or_else(Vec::new, |f| tags[f].iter().map(|t| under(&[PANEL_SOURCE], t)).collect())
                    }
                }
            })
            .collect();
        Ok((solid.clone(), Some(map), made))
    }
}
