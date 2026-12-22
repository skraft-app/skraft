//! What a panel gives up besides what its neighbours take (docs/tools/paneling.md#beyond-its-neighbours).
//! Its planes come from the faces meeting its own only: it may run out of the source past a face
//! farther off (a chamfer thinner than the panel), outward into it (across a groove narrower than
//! the panel), or into a panel no edge joins it to (behind a
//! round tighter than the panel, across a narrow part). Found here on the polyhedra, cheaply; cut
//! by the kernel, exactly ([`super::Panel::settled`]).

use std::collections::HashMap;

use glam::DVec3;

use super::mesh::{Edge, Mesh, edge_key};
use super::{ArcCut, Joint, Panel, PanelMesh, Paneling};
use crate::{Plane, Polyhedron};

/// How deep a panel must run out of the source, or into another, to be cut (mm): past what a
/// curved face's facets lie off it (the display's chord, 0.1 mm), a hair with none.
const DEPTH_FACETED: f64 = 0.3;
const DEPTH: f64 = 0.05;
/// The pieces an edge is read in at least, besides where it crosses the other's faces: an arc's
/// cut may take a part of it.
const PIECES: usize = 8;

/// Which side of the source a panel is kept on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Inward: it runs out of the source, only what lies within is kept.
    Within,
    /// Outward: it runs into the source, only what lies out of it is kept.
    Without,
}

/// What a panel gives up, asked of the kernel's booleans.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trims {
    /// It crosses the source: the side of it kept.
    pub source: Option<Side>,
    pub yields: Vec<Yield>,
}

impl Trims {
    pub fn is_empty(&self) -> bool {
        self.source.is_none() && self.yields.is_empty()
    }
}

/// What a panel gives up to another it shares no edge with.
#[derive(Clone, Debug, PartialEq)]
pub struct Yield {
    /// The other, by its rank among the panels.
    pub to: usize,
    /// Mitred: only what lies beyond this plane, its normal towards the other (each keeps what
    /// lies nearer its own face); else all of the other.
    pub beyond: Option<Plane>,
}

/// The winding number of `p` in closed `triangles` (Van Oosterom and Strackee's solid angles):
/// 1 inside, 0 outside.
pub(super) fn winding(triangles: &[[DVec3; 3]], p: DVec3) -> f64 {
    let mut total = 0.0;
    for [a, b, c] in triangles {
        let (a, b, c) = (*a - p, *b - p, *c - p);
        let (la, lb, lc) = (a.length(), b.length(), c.length());
        let num = a.dot(b.cross(c));
        let den = la * lb * lc + a.dot(b) * lc + b.dot(c) * la + c.dot(a) * lb;
        total += 2.0 * num.atan2(den);
    }
    total / (4.0 * std::f64::consts::PI)
}

/// The triangles of an oriented polyhedron: a fan per loop (a planar polygon's solid angle is its
/// fan's, concave too).
pub(super) fn fans(poly: &Polyhedron) -> Vec<[DVec3; 3]> {
    let v = |i: u32| poly.vertices[i as usize];
    poly.faces.iter().flat_map(|f| f.loops.iter()).flat_map(|l| (1..l.len() - 1).map(move |k| [v(l[0]), v(l[k]), v(l[k + 1])])).collect()
}

/// An edge of a body: its ends, its two faces' outward unit normals.
type BodyEdge = (DVec3, DVec3, DVec3, DVec3);

/// A panel, or the source, as points are told in or out of it.
struct Body<'a> {
    tris: Vec<[DVec3; 3]>,
    edges: Vec<BodyEdge>,
    lo: DVec3,
    hi: DVec3,
    /// A panel's: loose along its arcs, what they cut off is no part of it.
    panel: Option<&'a Panel>,
}

impl<'a> Body<'a> {
    fn new(tris: Vec<[DVec3; 3]>, edges: Vec<BodyEdge>, panel: Option<&'a Panel>) -> Self {
        let (lo, hi) = tris.iter().flatten().fold((DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        Body { tris, edges, lo, hi, panel }
    }

    fn of(panel: &'a Panel) -> Option<Self> {
        let (poly, _) = panel.polyhedron().0.oriented().ok()?;
        let mut normals: HashMap<(u32, u32), DVec3> = HashMap::new();
        for f in &poly.faces {
            for l in &f.loops {
                let n = crate::polyhedron::newell(l.iter().map(|&i| poly.vertices[i as usize])).normalize_or_zero();
                normals.extend((0..l.len()).map(|i| ((l[i], l[(i + 1) % l.len()]), n)));
            }
        }
        let v = |i: u32| poly.vertices[i as usize];
        let edges =
            normals.iter().filter(|((a, b), _)| a < b).filter_map(|(&(a, b), &n)| Some((v(a), v(b), n, *normals.get(&(b, a))?))).collect();
        Some(Body::new(fans(&poly), edges, Some(panel)))
    }

    /// The source as a panel is to stay within, or out of: `faces` ([`joined`]), what stands in
    /// their holes left out, filled ([`super::filled`] on the record).
    fn source(m: &Mesh, holes: &[Vec<Vec<usize>>], faces: &[usize]) -> Self {
        let mut tris = Vec::new();
        let mut edges = Vec::new();
        let fan = |ring: &[usize]| -> Vec<[DVec3; 3]> {
            (1..ring.len().saturating_sub(1)).map(|k| [ring[0], ring[k], ring[k + 1]].map(|i| m.points[i])).collect()
        };
        for &f in faces {
            tris.extend(fan(&m.faces[f].ring));
            // A hole a face of `faces` stands in is one: its fan, turning the other way, takes it off.
            for hole in holes.get(f).into_iter().flatten() {
                let walls: Vec<_> = ring_edges(hole)
                    .flat_map(|e| m.edge_faces(e).iter().filter(|g| faces.binary_search(g).is_ok()).map(move |&g| (e, g)))
                    .collect();
                if !walls.is_empty() {
                    tris.extend(fan(hole));
                    edges.extend(walls.iter().map(|&(e, g)| (m.points[e.0], m.points[e.1], m.faces[f].normal, m.faces[g].normal)));
                }
            }
            for e in m.face_edges(f) {
                if let Some(g) = m.across(e, f)
                    && f < g
                    && !(m.faces[f].facet && m.faces[g].facet)
                {
                    edges.push((m.points[e.0], m.points[e.1], m.faces[f].normal, m.faces[g].normal));
                }
            }
        }
        Body::new(tris, edges, None)
    }

    fn holds(&self, p: DVec3) -> bool {
        p.cmpge(self.lo).all() && p.cmple(self.hi).all() && winding(&self.tris, p) > 0.5 && !self.cut_off(p)
    }

    /// Is `p` in what a panel's arcs cut off it?
    fn cut_off(&self, p: DVec3) -> bool {
        self.panel.is_some_and(|q| q.cuts.iter().any(|c| c.takes(p)) || q.wedges.iter().any(|w| in_box(w, p)))
    }

    /// Where the segment `a`–`b` may enter or leave it: the middles of its pieces between its
    /// faces, and between even steps.
    fn stops(&self, a: DVec3, b: DVec3) -> Vec<DVec3> {
        let mut at: Vec<f64> = (0..=PIECES).map(|k| k as f64 / PIECES as f64).collect();
        let d = b - a;
        for [p, q, r] in &self.tris {
            let n = (*q - *p).cross(*r - *p);
            let slope = n.dot(d);
            if slope.abs() < 1e-12 {
                continue;
            }
            let t = n.dot(*p - a) / slope;
            if !(0.0..=1.0).contains(&t) {
                continue;
            }
            let x = a + d * t;
            let side = |u: DVec3, v: DVec3| (v - u).cross(x - u).dot(n) >= -1e-9 * n.length_squared();
            if side(*p, *q) && side(*q, *r) && side(*r, *p) {
                at.push(t);
            }
        }
        at.sort_by(f64::total_cmp);
        at.windows(2).filter(|w| w[1] - w[0] > 1e-9).map(|w| a + d * ((w[0] + w[1]) / 2.0)).collect()
    }

    /// Its edges moved `depth` under both their faces (over them when negative), those near the
    /// box `lo`–`hi`.
    fn moved_edges(&self, depth: f64, lo: DVec3, hi: DVec3) -> impl Iterator<Item = (DVec3, DVec3)> + '_ {
        let margin = DVec3::splat(depth.abs());
        self.edges.iter().filter_map(move |&(a, b, n, m)| {
            if a.max(b).cmplt(lo - margin).any() || a.min(b).cmpgt(hi + margin).any() {
                return None;
            }
            let along = 1.0 + n.dot(m);
            // Two faces nearly back to back: a blade, no inside to speak of.
            (along > 0.05).then(|| {
                let by = (n + m) * (-depth / along);
                (a + by, b + by)
            })
        })
    }

    /// Points `depth` within it, along its edges — its arcs' too —, those near `other`'s box or,
    /// `everywhere`, all.
    fn inner_points(&self, other: &Body<'_>, depth: f64, everywhere: bool) -> Vec<DVec3> {
        let (lo, hi) = if everywhere { (self.lo, self.hi) } else { (other.lo, other.hi) };
        let mut points: Vec<DVec3> = self
            .moved_edges(depth, lo, hi)
            // A chord pushed past its arc is cut off whole: no edge of the panel.
            .filter(|&(a, b)| (0..=PIECES).any(|k| !self.cut_off(a.lerp(b, k as f64 / PIECES as f64))))
            .flat_map(|(a, b)| other.stops(a, b))
            .collect();
        for cut in self.panel.iter().flat_map(|p| &p.cuts) {
            points.extend(cut.edge_points(depth));
        }
        points
    }

    /// Does it run into `other`?
    fn meets(&self, other: &Body<'_>, depth: f64) -> bool {
        if self.lo.cmpge(other.hi - depth).any() || other.lo.cmpge(self.hi - depth).any() {
            return false;
        }
        let into = |a: &Body<'_>, b: &Body<'_>| a.inner_points(b, depth, false).into_iter().any(|p| b.holds(p) && a.holds(p));
        into(self, other) || into(other, self)
    }

    /// Does it run out of `source`: a point of its own out of it, or one just out of it by an
    /// edge of its own (a groove's rim within the panel)?
    fn leaves(&self, source: &Body<'_>, depth: f64) -> bool {
        self.inner_points(source, depth, true).into_iter().any(|p| self.holds(p) && !source.holds(p))
            || source.moved_edges(-depth, self.lo, self.hi).flat_map(|(a, b)| self.stops(a, b)).any(|p| self.holds(p) && !source.holds(p))
    }
}

/// The sides of a box given by its corners (bit 0, 1, 2 its three directions).
pub(super) const BOX_QUADS: [[u32; 4]; 6] = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];

/// Is `p` in the box of corners `c` (its sides may slant)?
fn in_box(c: &[DVec3; 8], p: DVec3) -> bool {
    let centre = c.iter().copied().sum::<DVec3>() / 8.0;
    BOX_QUADS.iter().all(|q| {
        let [i, j, k, _] = q.map(|i| i as usize);
        let n = (c[j] - c[i]).cross(c[k] - c[i]);
        n.dot(p - c[i]) * n.dot(centre - c[i]) >= 0.0
    })
}

impl ArcCut {
    /// Does it take `p` off its panel: beyond its edge, between its rays?
    pub(super) fn takes(&self, p: DVec3) -> bool {
        let d = p - self.centre;
        let h = d.dot(self.axis);
        let flat = d - self.axis * h;
        let from = self.start - self.centre;
        let turn = self.axis.dot(from.cross(flat)).atan2(from.dot(flat)) * self.sweep.signum();
        let beyond = if self.sweep > 0.0 { flat.length() > self.radius_at(h) + 1e-6 } else { flat.length() < self.radius_at(h) - 1e-6 };
        beyond && turn.rem_euclid(std::f64::consts::TAU) <= self.sweep.abs() + 1e-9
    }

    /// Points along its edge at both levels, `depth` within the panel.
    fn edge_points(&self, depth: f64) -> Vec<DVec3> {
        let steps = (self.sweep.abs() / 0.2).ceil().max(1.0) as usize;
        let u = (self.start - self.centre).normalize_or_zero();
        let v = self.axis.cross(u);
        let heights = [self.heights[0] + depth, self.heights[1] - depth];
        heights
            .into_iter()
            .flat_map(|h| {
                let r = self.radius_at(h) - depth * self.sweep.signum();
                (0..=steps).map(move |k| (h, r, self.sweep * k as f64 / steps as f64))
            })
            .map(|(h, r, a)| self.centre + (u * a.cos() + v * a.sin()) * r + self.axis * h)
            .collect()
    }
}

/// The edges of `ring`.
fn ring_edges(ring: &[usize]) -> impl Iterator<Item = Edge> + '_ {
    (0..ring.len()).map(|i| edge_key(ring[i], ring[(i + 1) % ring.len()]))
}

/// The faces met from `face` by their outer loops, in order; `holed`, the face whose hole an edge
/// is of: from a pocket's face, or a boss's, on to the face it stands in, never the other way.
fn joined(m: &Mesh, holed: &HashMap<Edge, usize>, face: usize) -> Vec<usize> {
    let mut seen = vec![false; m.faces.len()];
    seen[face] = true;
    let mut out = vec![face];
    let mut k = 0;
    while k < out.len() {
        for e in m.face_edges(out[k]) {
            for &g in m.edge_faces(e).iter().chain(holed.get(&e)) {
                if !std::mem::replace(&mut seen[g], true) {
                    out.push(g);
                }
            }
        }
        k += 1;
    }
    out.sort_unstable();
    out
}

/// The plane between the panels `a` and `b` of faces of outward normals `n` and `m`, as near one
/// face as the other, its normal towards `b`; none when both look the same way. Of one
/// thickness, it parts what they share in two halves, each the other's mirror.
fn between(a: &Panel, n: DVec3, b: &Panel, m: DVec3, outward: bool) -> Option<Plane> {
    let across = if outward { n - m } else { m - n };
    let normal = across.try_normalize().filter(|_| across.length() > 1e-6)?;
    let (da, db) = (n.dot(a.frame.translation), m.dot(b.frame.translation));
    let offset = if outward { da - db } else { db - da } / across.length();
    let near = a.front;
    Some(Plane { point: near + normal * (offset - normal.dot(near)), normal })
}

/// What each of `panels` gives up, set on it.
pub(super) fn find(m: &Mesh, mesh: &PanelMesh, paneling: &Paneling, panels: &mut [Panel]) {
    let depth = if mesh.facets.contains(&true) { DEPTH_FACETED } else { DEPTH };
    let outward = paneling.thickness > 0.0;
    let mut trims = vec![Trims::default(); panels.len()];
    let bodies: Vec<Option<Body<'_>>> = panels.iter().map(Body::of).collect();
    let holed: HashMap<Edge, usize> =
        mesh.holes.iter().enumerate().flat_map(|(f, holes)| holes.iter().flat_map(|h| ring_edges(h)).map(move |e| (e, f))).collect();
    // The source as each panel's face sees it, once for those that see the same.
    let mut sources: Vec<(Vec<usize>, Body<'_>)> = Vec::new();
    for (i, body) in bodies.iter().enumerate() {
        let Some(body) = body else { continue };
        let faces = joined(m, &holed, panels[i].face);
        let at = sources.iter().position(|(seen, _)| *seen == faces).unwrap_or_else(|| {
            let source = Body::source(m, &mesh.holes, &faces);
            sources.push((faces, source));
            sources.len() - 1
        });
        let source = &sources[at].1;
        trims[i].source = match outward {
            false => body.leaves(source, depth).then_some(Side::Within),
            true => body.meets(source, depth).then_some(Side::Without),
        };
    }
    for j in 1..panels.len() {
        let edges = m.face_edges(panels[j].face);
        for i in 0..j {
            let (Some(a), Some(b)) = (&bodies[i], &bodies[j]) else { continue };
            // Joined by an edge: their joint settles them.
            if m.face_edges(panels[i].face).iter().any(|e| edges.contains(e)) || !a.meets(b, depth) {
                continue;
            }
            let (n, o) = (m.faces[panels[i].face].normal, m.faces[panels[j].face].normal);
            let middle = (paneling.joint == Joint::Mitre).then(|| between(&panels[i], n, &panels[j], o, outward)).flatten();
            if let Some(plane) = middle {
                trims[i].yields.push(Yield { to: j, beyond: Some(plane) });
                trims[j].yields.push(Yield { to: i, beyond: Some(Plane { point: plane.point, normal: -plane.normal }) });
            } else {
                trims[j].yields.push(Yield { to: i, beyond: None });
            }
        }
    }
    drop(bodies);
    for (panel, t) in panels.iter_mut().zip(trims) {
        panel.trims = t;
    }
}
