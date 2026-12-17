//! A panel as the kernel makes it ([`crate::Task::Panel`]): the paneling computed on the source's
//! faces by their names, one panel built as an exact solid in its axes, its faces named so that a
//! round or a machining over it holds when the source changes
//! (docs/decisions/0078-generators-parts-made-from-a-source.md).

use std::collections::HashMap;

use glam::{DAffine3, DVec2, DVec3};
use solidcore_record::brep::{Brep as Record, Loop};

use super::named::{PANEL_LEVEL, PANEL_SOURCE, PANEL_ZONE, PanelMade, PanelTask, source_tags};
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
}

/// The box of corners `c` (bit 0, 1, 2 its three directions) as a solid.
fn boxed(c: &[DVec3]) -> Result<Solid> {
    let quads: [[u32; 4]; 6] = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];
    let centre = c.iter().copied().sum::<DVec3>() / 8.0;
    let faces = quads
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
            return Ok(Built { solid, poly, kinds, cuts });
        }
        // Square sided, its arcs convex about blue: its outline with its arcs, extruded — no
        // boolean.
        if let Some(Ok(solid)) = self.profiled(&poly, &cuts) {
            return Ok(Built { solid, poly, kinds, cuts });
        }
        // SolidCore's boolean along an arc fails by the case, its rays on the panel's sides or
        // a little past them, and by where the panel lies: each cut tried both ways, then the
        // whole made again in axes turned about blue, a few fixed turns (a workaround, until
        // the kernel's booleans hold there).
        let mut first = None;
        for turn in [0.0, -0.7, 0.4, 1.3] {
            match self.cut_in(&poly, &cuts, &to_frame, turn) {
                Ok(solid) => return Ok(Built { solid, poly, kinds, cuts }),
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
        let beyond = |c: &ArcCut, p: DVec2| {
            let centre = c.centre.truncate();
            let a0 = (c.start - c.centre).truncate();
            let d = p - centre;
            let turn = (a0.perp_dot(d)).atan2(a0.dot(d)).rem_euclid(TAU);
            d.length() > c.radius_at(0.0) + 1e-6 && turn <= c.sweep + 1e-9
        };
        let mut of: Vec<Option<usize>> = Vec::with_capacity(n);
        for &p in &pts {
            let mut found = None;
            for (k, c) in cuts.iter().enumerate() {
                if beyond(c, p) {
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
}

impl Paneled {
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
    fn paneled(&mut self, solid: &Solid, names: &InputNames, task: &PanelTask) -> Result<(&PanelMesh, &Paneled)> {
        let (mesh, records) = self.mesh.as_ref().map_err(|e| Error::Kernel { call: "panel".to_string(), message: format!("{e:?}") })?;
        let at = match self.panelings.iter().position(|p| p.is(names, task)) {
            Some(at) => at,
            None => {
                let by_record = source_tags(solid.record(), names);
                let tags: Vec<Vec<FaceTag>> = records.iter().map(|&r| by_record.get(r as usize).cloned().unwrap_or_default()).collect();
                let panels = panels(mesh, &mesh.paneling(&tags, task));
                self.panelings.push(Paneled { names: names.clone(), task: task.clone(), tags, panels });
                self.panelings.len() - 1
            }
        };
        Ok((mesh, &self.panelings[at]))
    }
}

/// The panel of `task.key` in `paneled` (a paneling over `mesh`), and what [`PanelMade`] tells
/// of it — its axes, the first candidate equal to it: none when the face is gone or gives no
/// panel.
fn located<'a>(mesh: &PanelMesh, paneled: &'a Paneled, task: &PanelTask) -> Option<(&'a super::Panel, PanelMade)> {
    let Paneled { tags, panels: all, .. } = paneled;
    let face = |tag: &FaceTag| (0..tags.len()).find(|&f| !mesh.is_facet(f) && tags[f].contains(tag));
    let key = face(&task.key)?;
    let panel = all.iter().find(|p| p.face == key)?;
    // The first candidate equal to it, its shape made once for them all.
    let sought = if task.candidates.is_empty() { None } else { panel.sought() };
    let equal = task.candidates.iter().enumerate().find_map(|(i, tag)| {
        let face = face(tag)?;
        let other = all.iter().find(|p| p.face == face)?;
        sought.as_ref()?.congruent(other, task.mirrored).map(|t| (i, t))
    });
    Some((panel, PanelMade { frame: panel.frame, equal }))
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
        let (mesh, paneled) = source.paneled(self, names, task)?;
        Ok(located(mesh, paneled, task).map_or(PanelMade::default(), |(_, made)| made))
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
        let (mesh, paneled) = source.paneled(self, names, task)?;
        let Some((panel, made)) = located(mesh, paneled, task) else {
            return Ok((Solid::empty(), None, PanelMade::default()));
        };
        let tags = &paneled.tags;
        let Built { solid, poly, kinds, cuts } = panel.built()?;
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
                if cuts.is_empty() {
                    // Each record face is the polyhedron's face holding all its corners.
                    let cs = corners(r, i);
                    let found = poly.faces.iter().position(|f| {
                        cs.iter().all(|c| f.loops[0].iter().any(|&v| poly.vertices[v as usize].distance(*c) < super::geom::TOLERANCE))
                    });
                    return found.map_or_else(Vec::new, |j| named(kinds[j], j, &mut zone));
                }
                // Cut, its planar faces are the polyhedron's by their planes, a ray's a zone; its
                // curved ones an arc's edge, named by the curved face across it.
                match plane_of(&r.faces[i].surface) {
                    Some(Plane { point: o, normal: n }) => {
                        let found = poly.faces.iter().position(|f| {
                            let m = f.normal.normalize_or_zero();
                            let v = poly.vertices[f.loops[0][0] as usize];
                            m.dot(n).abs() > 1.0 - 1e-6 && (o - v).dot(m).abs() < super::geom::TOLERANCE
                        });
                        match found {
                            Some(j) => named(kinds[j], j, &mut zone),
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
        Ok((solid, Some(map), made))
    }
}
