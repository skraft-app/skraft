//! A drawing view's lines found on the display meshes (docs/ui/drawing.md#lines, decision
//! 0048): the parts' edges and the silhouettes of their curved faces, seen parallel along a
//! frame, split where the front faces of every part hide them.
//!
//! The front-facing triangles are the occluders, sorted from the nearest, in a grid over the
//! sheet; each segment is tested against the occluders of the cells it crosses, nearest first,
//! and stops as soon as it is hidden whole or the next occluder lies behind it.
//!
//! In perspective the same search runs on the scene mapped by (x, y, z) → (d x / z, d y / z,
//! -d² / z), d a distance within it: straight lines and planes stay so, the rays from the eye become
//! parallel, and about d lengths and depths keep their size, so that the tolerances still hold.

use std::sync::Arc;

use glam::{DAffine3, DVec2, DVec3};
use skraft_kernel::Mesh;

use skraft_model::{FastMap, TangentEdges};

/// A view's lines in its frame (sheet x, y in model units; in perspective, the tangents of their
/// angles off its axis, within its frame): polylines, visible and hidden.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewLines {
    pub visible: Vec<Vec<DVec2>>,
    pub hidden: Vec<Vec<DVec2>>,
    /// Per visible polyline, the B-rep edge it draws — its part (an index into the parts drawn)
    /// and the edge's index in the part's record —; none for a silhouette.
    pub sources: Vec<Option<(u32, u32)>>,
    /// Per visible polyline, per hidden one: does it draw a tangent join
    /// ([`skraft_kernel::Mesh::edge_smooth`], docs/ui/drawing.md#tangent-edges)? Missing: no.
    pub tangent: Vec<bool>,
    pub hidden_tangent: Vec<bool>,
}

/// How a view draws one of its lines (docs/ui/drawing.md#tangent-edges).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stroke {
    /// A visible edge or silhouette: bold, nearly black.
    Bold,
    /// A visible tangent join, softened: thin, grey, continuous.
    Thin,
    /// A hidden line: thin, grey, dashed.
    Dashed,
}

impl ViewLines {
    /// How a view drawing its tangent joins `mode` draws visible line `i`: bold, thin when a
    /// softened tangent join, none when a tangent join left out.
    pub fn visible_stroke(&self, i: usize, mode: TangentEdges) -> Option<Stroke> {
        match (self.tangent.get(i).copied().unwrap_or(false), mode) {
            (false, _) | (true, TangentEdges::Visible) => Some(Stroke::Bold),
            (true, TangentEdges::Soft) => Some(Stroke::Thin),
            (true, TangentEdges::Hidden) => None,
        }
    }

    /// Whether a view drawing its tangent joins `mode` draws hidden line `i`: a hidden tangent
    /// join only when they are drawn as the other edges.
    pub fn hidden_drawn(&self, i: usize, mode: TangentEdges) -> bool {
        !self.hidden_tangent.get(i).copied().unwrap_or(false) || mode == TangentEdges::Visible
    }

    /// Its lines as a view drawing its tangent joins `mode` draws them, each with its stroke:
    /// the hidden ones first (when `hidden`, the style drawing them), the visible ones over them.
    pub fn strokes(&self, mode: TangentEdges, hidden: bool) -> impl Iterator<Item = (Stroke, &[DVec2])> {
        let hidden = self.hidden.iter().enumerate().filter(move |(i, _)| hidden && self.hidden_drawn(*i, mode));
        let visible = self.visible.iter().enumerate().filter_map(move |(i, l)| Some((self.visible_stroke(i, mode)?, l.as_slice())));
        hidden.map(|(_, l)| (Stroke::Dashed, l.as_slice())).chain(visible)
    }

    /// Their extent (none when empty).
    pub fn bounds(&self) -> Option<(DVec2, DVec2)> {
        self.visible.iter().chain(&self.hidden).flatten().fold(None, |b, p| Some(b.map_or((*p, *p), |(a, z)| (a.min(*p), z.max(*p)))))
    }

    /// What of them lies within `lo`–`hi`.
    pub fn clipped(&self, lo: DVec2, hi: DVec2) -> ViewLines {
        // Each piece with the index of the line it comes from.
        let cut = |lines: &[Vec<DVec2>]| {
            let mut out: Vec<(usize, Vec<DVec2>)> = Vec::new();
            for (k, line) in lines.iter().enumerate() {
                let mut open: Option<Vec<DVec2>> = None;
                for w in line.windows(2) {
                    let (a, d) = (w[0], w[1] - w[0]);
                    let (mut from, mut to) = (0.0f64, 1.0f64);
                    let mut inside = true;
                    for (p, r, low, high) in [(a.x, d.x, lo.x, hi.x), (a.y, d.y, lo.y, hi.y)] {
                        for (q, s) in [(high - p, r), (p - low, -r)] {
                            if s == 0.0 {
                                inside &= q >= 0.0;
                            } else if s > 0.0 {
                                to = to.min(q / s);
                            } else {
                                from = from.max(q / s);
                            }
                        }
                    }
                    if !inside || from >= to {
                        out.extend(open.take().map(|l| (k, l)));
                        continue;
                    }
                    let (p, q) = (a + d * from, a + d * to);
                    match &mut open {
                        Some(l) if from == 0.0 => l.push(q),
                        _ => {
                            out.extend(open.take().map(|l| (k, l)));
                            open = Some(vec![p, q]);
                        }
                    }
                    if to < 1.0 {
                        out.extend(open.take().map(|l| (k, l)));
                    }
                }
                out.extend(open.map(|l| (k, l)));
            }
            out
        };
        let (visible, hidden) = (cut(&self.visible), cut(&self.hidden));
        let sources = visible.iter().map(|(k, _)| self.sources.get(*k).copied().flatten()).collect();
        let flags = |v: &[(usize, Vec<DVec2>)], of: &[bool]| v.iter().map(|(k, _)| of.get(*k).copied().unwrap_or(false)).collect();
        let (tangent, hidden_tangent) = (flags(&visible, &self.tangent), flags(&hidden, &self.hidden_tangent));
        let strip = |v: Vec<(usize, Vec<DVec2>)>| v.into_iter().map(|(_, l)| l).collect();
        ViewLines { visible: strip(visible), hidden: strip(hidden), sources, tangent, hidden_tangent }
    }

    /// The segments' count.
    pub fn segments(&self) -> usize {
        self.visible.iter().chain(&self.hidden).map(|p| p.len().saturating_sub(1)).sum()
    }
}

/// A frame to look along: `forward` from the eye into the scene, `right` and `up` the sheet's.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub right: DVec3,
    pub up: DVec3,
    pub forward: DVec3,
    /// Seen in perspective, else parallel.
    pub lens: Option<Lens>,
}

/// How far from square to the sight a tangent join's normal may be (its cosine) and the join
/// still be seen edge-on.
const EDGE_ON: f64 = 1e-4;

/// Which edges of a part's meshes, placed by `place` (part to the view's axes), draw softened
/// tangent joins seen by `look`; made once per placed part. Both ways of finding a view's lines
/// ask it (docs/ui/drawing.md#tangent-edges).
pub struct TangentJudge<'a> {
    place: DAffine3,
    /// Normals turn as the inverse transpose (a scale or a mirror included).
    turn: glam::DMat3,
    look: &'a Look,
}

impl<'a> TangentJudge<'a> {
    pub fn new(place: DAffine3, look: &'a Look) -> Self {
        TangentJudge { place, turn: place.matrix3.inverse().transpose(), look }
    }

    /// Does edge `j` of `m` draw a softened tangent join: a tangent join ([`Mesh::edge_smooth`])
    /// not seen edge-on? Seen edge-on — its faces' normal square to the sight all along — it is
    /// their outline, drawn as an edge.
    pub fn drawn(&self, m: &Mesh, j: usize) -> bool {
        if !m.edge_smooth.get(j).copied().unwrap_or(false) {
            return false;
        }
        let (Some(normals), Some(poly)) = (m.edge_normals.get(j), m.edges.get(j)) else { return true };
        let at = |k: usize| {
            let p = poly[(k * poly.len() / normals.len().max(1)).min(poly.len() - 1)];
            self.place.transform_point3(m.origin + DVec3::from(p.map(f64::from)))
        };
        let edge_on = normals.iter().enumerate().all(|(k, n)| {
            let n = (self.turn * DVec3::from(n.map(f64::from))).normalize_or_zero();
            let sight = self.look.lens.map_or(self.look.forward, |l| (at(k) - l.eye).normalize_or_zero());
            n.dot(sight).abs() < EDGE_ON
        });
        !(edge_on && !normals.is_empty())
    }
}

/// A perspective's eye, and its frame's corners as tangents off its axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lens {
    pub eye: DVec3,
    pub lo: DVec2,
    pub hi: DVec2,
}

/// A perspective as the search uses it, on points in the eye's axes (x, y, distance).
#[derive(Clone, Copy)]
struct Mapped {
    /// The distance about which lengths keep their size.
    dist: f64,
    near: f64,
    lo: DVec2,
    hi: DVec2,
}

impl Mapped {
    /// From the distances the parts stand at; none when they are all behind the eye.
    fn of(parts: &[(Arc<Mesh>, DAffine3)], look: &Look, lens: Lens) -> Option<Mapped> {
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        for (mesh, place) in parts {
            let t = *place * DAffine3::from_translation(mesh.origin);
            for p in &mesh.positions {
                let z = (t.transform_point3(DVec3::from(p.map(f64::from))) - lens.eye).dot(look.forward);
                lo = lo.min(z);
                hi = hi.max(z);
            }
        }
        if hi <= 0.0 {
            return None;
        }
        let near = (hi * 1e-4).max(1e-3);
        Some(Mapped { dist: (lo.max(near) + hi) / 2.0, near, lo: lens.lo, hi: lens.hi })
    }

    fn screen(&self, c: DVec3) -> DVec3 {
        DVec3::new(self.dist * c.x / c.z, self.dist * c.y / c.z, -self.dist * self.dist / c.z)
    }

    /// Where `a`–`b` crosses the near plane.
    fn cut(&self, a: DVec3, b: DVec3) -> DVec3 {
        a.lerp(b, (self.near - a.z) / (b.z - a.z))
    }

    /// The segment `a`–`b` past the near plane and within the frame, mapped.
    fn segment(&self, a: DVec3, b: DVec3) -> Option<(DVec3, DVec3)> {
        let (a, b) = match (a.z >= self.near, b.z >= self.near) {
            (true, true) => (a, b),
            (true, false) => (a, self.cut(a, b)),
            (false, true) => (self.cut(a, b), b),
            (false, false) => return None,
        };
        let (a, b) = (self.screen(a), self.screen(b));
        let (low, high) = (self.lo * self.dist, self.hi * self.dist);
        let (mut from, mut to) = (0.0f64, 1.0f64);
        for (p, d, low, high) in [(a.x, b.x - a.x, low.x, high.x), (a.y, b.y - a.y, low.y, high.y)] {
            for (q, r) in [(high - p, d), (p - low, -d)] {
                if r == 0.0 {
                    if q < 0.0 {
                        return None;
                    }
                } else if r > 0.0 {
                    to = to.min(q / r);
                } else {
                    from = from.max(q / r);
                }
            }
        }
        // The depth mapped is linear along the segment on the sheet.
        (from < to).then(|| (a.lerp(b, from), a.lerp(b, to)))
    }

    /// The triangle past the near plane, mapped, in one or two triangles; those off the frame left
    /// out.
    fn triangles(&self, tri: [DVec3; 3], out: &mut Vec<[DVec3; 3]>) {
        out.clear();
        let mut poly: Vec<DVec3> = Vec::with_capacity(4);
        for k in 0..3 {
            let (a, b) = (tri[k], tri[(k + 1) % 3]);
            if a.z >= self.near {
                poly.push(a);
            }
            if (a.z >= self.near) != (b.z >= self.near) {
                poly.push(self.cut(a, b));
            }
        }
        if poly.len() < 3 {
            return;
        }
        let poly: Vec<DVec3> = poly.into_iter().map(|c| self.screen(c)).collect();
        let (low, high) = (self.lo * self.dist, self.hi * self.dist);
        let (lo, hi) = poly.iter().fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), q| (lo.min(q.truncate()), hi.max(q.truncate())));
        if hi.x < low.x || hi.y < low.y || lo.x > high.x || lo.y > high.y {
            return;
        }
        out.extend((1..poly.len() - 1).map(|k| [poly[0], poly[k], poly[k + 1]]));
    }
}

/// The occluder of a front-facing triangle; none when it covers nothing on the sheet.
fn occluder(a: DVec3, b: DVec3, c: DVec3) -> Option<Occluder> {
    let (e1, e2) = (b - a, c - a);
    let den = e1.x * e2.y - e2.x * e1.y;
    if den.abs() < 1e-18 {
        return None;
    }
    let gx = (e1.z * e2.y - e2.z * e1.y) / den;
    let gy = (e2.z * e1.x - e1.z * e2.x) / den;
    let g = DVec3::new(gx, gy, a.z - gx * a.x - gy * a.y);
    let p = if den > 0.0 { [a.truncate(), b.truncate(), c.truncate()] } else { [a.truncate(), c.truncate(), b.truncate()] };
    Some(Occluder { p, g, near: a.z.min(b.z).min(c.z) })
}

/// Segment `a`–`b` (in the eye's axes) added, what of it the look shows.
fn add_segment(segs: &mut Vec<Seg>, mapped: Option<Mapped>, a: DVec3, b: DVec3, chain: u32) {
    match mapped {
        None => segs.push(Seg { a, b, chain }),
        Some(m) => {
            if let Some((a, b)) = m.segment(a, b) {
                segs.push(Seg { a, b, chain });
            }
        }
    }
}

impl Look {
    fn project(&self, p: DVec3) -> DVec3 {
        DVec3::new(p.dot(self.right), p.dot(self.up), p.dot(self.forward))
    }
}

/// A front-facing triangle on the sheet: its corners (counterclockwise), its depth plane
/// (depth = g.x x + g.y y + g.z), its nearest depth.
struct Occluder {
    p: [DVec2; 3],
    g: DVec3,
    near: f64,
}

/// A segment to draw: its ends on the sheet with their depths, the polyline it belongs to.
struct Seg {
    a: DVec3,
    b: DVec3,
    chain: u32,
}

/// The lines of `parts` (each mesh, part to world), seen along `look`.
pub fn hidden_lines(parts: &[(Arc<Mesh>, DAffine3)], look: &Look) -> ViewLines {
    let eye = look.lens.map_or(DVec3::ZERO, |l| l.eye);
    let mapped = match look.lens {
        Some(lens) => match Mapped::of(parts, look, lens) {
            Some(m) => Some(m),
            None => return ViewLines::default(),
        },
        None => None,
    };
    let mut clipped = Vec::new();
    let mut occ = Vec::new();
    let mut segs = Vec::new();
    let mut chain = 0u32;
    // Per chain, the edge it draws (part, edge in its record), none for a silhouette; and
    // whether it is a tangent join.
    let mut drawn: Vec<Option<(u32, u32)>> = Vec::new();
    let mut smooth: Vec<bool> = Vec::new();
    let (mut lo, mut hi) = (DVec2::splat(f64::MAX), DVec2::splat(f64::MIN));
    let mut inner: FastMap<*const Mesh, Vec<(u32, u32, u32, u32)>> = FastMap::default();
    for (pi, (mesh, place)) in parts.iter().enumerate() {
        let m = &**mesh;
        let t = *place * DAffine3::from_translation(m.origin);
        let flip = t.matrix3.determinant() < 0.0;
        let pts: Vec<DVec3> = m.positions.iter().map(|p| look.project(t.transform_point3(DVec3::from(p.map(f64::from))) - eye)).collect();
        if mapped.is_none() {
            for p in &pts {
                lo = lo.min(p.truncate());
                hi = hi.max(p.truncate());
            }
        }
        // The cosine of each triangle's normal to the eye: counterclockwise on the sheet (as the
        // eye sees it) is front.
        let facing: Vec<f64> = m
            .indices
            .chunks_exact(3)
            .map(|tri| {
                let [a, b, c] = [pts[tri[0] as usize], pts[tri[1] as usize], pts[tri[2] as usize]];
                let cos = if mapped.is_some() {
                    // Towards the eye, wherever the triangle stands (its corners may be behind it).
                    let n = (b - a).cross(c - a);
                    a.dot(n) / (a.length() * n.length()).max(1e-300)
                } else {
                    let area = (b - a).truncate().perp_dot((c - a).truncate());
                    area / (b - a).cross(c - a).length().max(1e-300)
                };
                if flip { -cos } else { cos }
            })
            .collect();
        for (tri, &cos) in m.indices.chunks_exact(3).zip(&facing) {
            // Edge-on triangles (f32 positions: noise ~1e-7) hide nothing.
            if cos <= 1e-4 {
                continue;
            }
            let [a, b, c] = [pts[tri[0] as usize], pts[tri[1] as usize], pts[tri[2] as usize]];
            match mapped {
                None => occ.extend(occluder(a, b, c)),
                Some(v) => {
                    v.triangles([a, b, c], &mut clipped);
                    occ.extend(clipped.iter().filter_map(|q| occluder(q[0], q[1], q[2])));
                }
            }
        }
        // The part's edges, one chain each.
        let judge = TangentJudge::new(*place, look);
        for (j, poly) in m.edges.iter().enumerate() {
            for w in poly.windows(2) {
                let p = |v: [f32; 3]| look.project(t.transform_point3(DVec3::from(v.map(f64::from))) - eye);
                add_segment(&mut segs, mapped, p(w[0]), p(w[1]), chain);
            }
            drawn.push(m.edge_ids.get(j).map(|e| (pi as u32, *e)));
            smooth.push(judge.drawn(m, j));
            chain += 1;
        }
        // The silhouettes: edges inside one B-rep face whose two triangles face either way.
        let edges = inner.entry(Arc::as_ptr(mesh)).or_insert_with(|| inner_edges(m));
        for &(t0, t1, i, j) in edges.iter() {
            if (facing[t0 as usize] > 0.0) != (facing[t1 as usize] > 0.0) {
                add_segment(&mut segs, mapped, pts[i as usize], pts[j as usize], chain);
                drawn.push(None);
                smooth.push(false);
                chain += 1;
            }
        }
    }
    if segs.is_empty() {
        return ViewLines::default();
    }
    if let Some(m) = mapped {
        (lo, hi) = (m.lo * m.dist, m.hi * m.dist);
    }
    // Nearest first: a cell's list, filled in this order, is sorted by depth.
    occ.sort_by(|a, b| a.near.total_cmp(&b.near));
    let grid = Grid::build(&occ, lo, hi);
    let size = (hi - lo).max_element().max(1e-9);
    // Occluders grown a little (no cracks between neighbours); a segment on a face's plane is
    // not behind it.
    let (grow, epsz) = (size * 1e-7, size * 1e-4);
    // Chunks of whole chains, so their pieces join again.
    let mut chunks: Vec<&[Seg]> = Vec::new();
    let mut start = 0;
    for i in 1..=segs.len() {
        if i == segs.len() || (i - start >= 2048 && segs[i].chain != segs[i - 1].chain) {
            chunks.push(&segs[start..i]);
            start = i;
        }
    }
    let parts = map_chunks(&chunks, |chunk| {
        let mut out = ViewLines::default();
        let mut cells = Vec::new();
        let mut hid: Vec<(f64, f64)> = Vec::new();
        // The open polyline of each kind, with its chain.
        let mut open: [Option<(u32, Vec<DVec2>)>; 2] = [None, None];
        for s in *chunk {
            grid.cells_along(s.a.truncate(), s.b.truncate(), &mut cells);
            let far = s.a.z.max(s.b.z) + epsz;
            hid.clear();
            // Each cell's occluders nearest first, till one lies behind the segment (an occluder
            // in two cells tested twice: no matter).
            'cells: for &c in &cells {
                for &i in grid.cell(c) {
                    let o = &occ[i as usize];
                    if o.near > far {
                        break; // the rest of the cell lies behind it
                    }
                    if let Some(iv) = hidden_by(s, o, grow, epsz) {
                        hid.push(iv);
                        if covered(&mut hid) {
                            break 'cells;
                        }
                    }
                }
            }
            merge(&mut hid);
            // Pieces shorter than the depth's tolerance take their neighbours' look (no specks
            // where an edge hidden leaves a corner seen).
            let len = s.a.truncate().distance(s.b.truncate());
            absorb(&mut hid, if len > 0.0 { epsz / len } else { 1.0 });
            let at = |t: f64| s.a.truncate().lerp(s.b.truncate(), t);
            let mut t = 0.0;
            let mut piece = |from: f64, to: f64, visible: bool| {
                if to - from <= 1e-9 {
                    return;
                }
                let k = usize::from(!visible);
                let (a, b) = (at(from), at(to));
                match &mut open[k] {
                    Some((c, line)) if *c == s.chain && line.last().is_some_and(|l| l.distance_squared(a) < 1e-18) => line.push(b),
                    slot => {
                        if let Some((c, line)) = slot.take() {
                            if visible {
                                out.visible.push(line);
                                out.sources.push(drawn[c as usize]);
                                out.tangent.push(smooth[c as usize]);
                            } else {
                                out.hidden.push(line);
                                out.hidden_tangent.push(smooth[c as usize]);
                            }
                        }
                        *slot = Some((s.chain, vec![a, b]));
                    }
                }
            };
            for &(a, b) in &hid {
                piece(t, a, true);
                piece(a, b, false);
                t = b;
            }
            piece(t, 1.0, true);
        }
        for (k, slot) in open.into_iter().enumerate() {
            if let Some((c, line)) = slot {
                if k == 0 {
                    out.visible.push(line);
                    out.sources.push(drawn[c as usize]);
                    out.tangent.push(smooth[c as usize]);
                } else {
                    out.hidden.push(line);
                    out.hidden_tangent.push(smooth[c as usize]);
                }
            }
        }
        out
    });
    let mut lines = ViewLines::default();
    for p in parts {
        lines.visible.extend(p.visible);
        lines.hidden.extend(p.hidden);
        lines.sources.extend(p.sources);
        lines.tangent.extend(p.tangent);
        lines.hidden_tangent.extend(p.hidden_tangent);
    }
    // In perspective, back to tangents.
    if let Some(m) = mapped {
        lines.visible.iter_mut().chain(&mut lines.hidden).flatten().for_each(|q| *q /= m.dist);
    }
    lines
}

/// `f` over the chunks: on every core natively, one after the other on the web (no threads;
/// the kernel's pool lives in its worker there).
fn map_chunks<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    #[cfg(not(target_arch = "wasm32"))]
    return skraft_kernel::parallel_map(items, f);
    #[cfg(target_arch = "wasm32")]
    items.iter().map(f).collect()
}

/// Sorts and joins the intervals; covering `[0, 1]` whole?
fn covered(hid: &mut Vec<(f64, f64)>) -> bool {
    merge(hid);
    hid.len() == 1 && hid[0].0 <= 1e-9 && hid[0].1 >= 1.0 - 1e-9
}

/// The hidden intervals with what lies within `min` of an end or of each other joined, and
/// those shorter than `min` dropped; a segment shorter than `min` whole takes the look of most
/// of it (hidden ones would else all come out seen: specks, a small part's edges behind a face
/// drawn as dots).
fn absorb(hid: &mut Vec<(f64, f64)>, min: f64) {
    if min >= 1.0 {
        let hidden: f64 = hid.iter().map(|(a, b)| b - a).sum();
        *hid = if hidden >= 0.5 { vec![(0.0, 1.0)] } else { Vec::new() };
        return;
    }
    for iv in hid.iter_mut() {
        if iv.0 < min {
            iv.0 = 0.0;
        }
        if iv.1 > 1.0 - min {
            iv.1 = 1.0;
        }
    }
    let mut out: Vec<(f64, f64)> = Vec::with_capacity(hid.len());
    for &(a, b) in hid.iter() {
        match out.last_mut() {
            Some(m) if a - m.1 < min => m.1 = m.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out.retain(|(a, b)| b - a >= min);
    *hid = out;
}

fn merge(hid: &mut Vec<(f64, f64)>) {
    if hid.len() < 2 {
        return;
    }
    hid.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64)> = Vec::with_capacity(hid.len());
    for &(a, b) in hid.iter() {
        match out.last_mut() {
            Some(m) if a <= m.1 => m.1 = m.1.max(b),
            _ => out.push((a, b)),
        }
    }
    *hid = out;
}

/// The parameter interval of `s` inside `o` (grown by `grow`), and behind its plane by more
/// than `epsz`.
fn hidden_by(s: &Seg, o: &Occluder, grow: f64, epsz: f64) -> Option<(f64, f64)> {
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    let (a, b) = (s.a.truncate(), s.b.truncate());
    let mut clip = |f0: f64, f1: f64| -> bool {
        if f0 < 0.0 && f1 < 0.0 {
            return false;
        }
        if f0 < 0.0 || f1 < 0.0 {
            let t = f0 / (f0 - f1);
            if f0 < 0.0 { lo = lo.max(t) } else { hi = hi.min(t) }
        }
        lo < hi
    };
    for i in 0..3 {
        let (p, q) = (o.p[i], o.p[(i + 1) % 3]);
        let e = q - p;
        let len = e.length();
        let f = |v: DVec2| e.perp_dot(v - p) / len + grow;
        if !clip(f(a), f(b)) {
            return None;
        }
    }
    let h = |v: DVec3| v.z - (o.g.x * v.x + o.g.y * v.y + o.g.z) - epsz;
    if !clip(h(s.a), h(s.b)) {
        return None;
    }
    Some((lo, hi))
}

/// Each edge inside one B-rep face: its two triangles and its two vertices.
fn inner_edges(m: &Mesh) -> Vec<(u32, u32, u32, u32)> {
    let key = |i: u32| {
        let p = m.positions[i as usize];
        [p[0].to_bits(), p[1].to_bits(), p[2].to_bits()]
    };
    let mut ids: FastMap<[u32; 3], u32> = FastMap::default();
    let vid: Vec<u32> = (0..m.positions.len() as u32)
        .map(|i| {
            let n = ids.len() as u32;
            *ids.entry(key(i)).or_insert(n)
        })
        .collect();
    let mut seen: FastMap<(u32, u32), (u32, u32, u32)> = FastMap::default();
    let mut inner = Vec::new();
    for (t, tri) in m.indices.chunks_exact(3).enumerate() {
        for k in 0..3 {
            let (i, j) = (tri[k], tri[(k + 1) % 3]);
            let (a, b) = (vid[i as usize], vid[j as usize]);
            match seen.remove(&(a.min(b), a.max(b))) {
                Some((t0, i0, j0)) => {
                    if m.tri_face.get(t0 as usize) == m.tri_face.get(t) {
                        inner.push((t0, t as u32, i0, j0));
                    }
                }
                None => {
                    seen.insert((a.min(b), a.max(b)), (t as u32, i, j));
                }
            }
        }
    }
    inner
}

/// The occluders by the cells of a grid over the sheet, each cell's in depth order.
struct Grid {
    lo: DVec2,
    cell: f64,
    n: [usize; 2],
    start: Vec<u32>,
    items: Vec<u32>,
}

impl Grid {
    fn build(occ: &[Occluder], lo: DVec2, hi: DVec2) -> Grid {
        let size = (hi - lo).max(DVec2::splat(1e-9));
        let target = ((occ.len() as f64).sqrt() * 1.5).clamp(16.0, 4096.0);
        let cell = size.max_element() / target;
        let n = [((size.x / cell) as usize + 1).min(8192), ((size.y / cell) as usize + 1).min(8192)];
        let range = |o: &Occluder| {
            let (a, b) = (o.p[0].min(o.p[1]).min(o.p[2]), o.p[0].max(o.p[1]).max(o.p[2]));
            let c = |v: DVec2| {
                let q = (v - lo) / cell;
                [(q.x.max(0.0) as usize).min(n[0] - 1), (q.y.max(0.0) as usize).min(n[1] - 1)]
            };
            (c(a), c(b))
        };
        let mut count = vec![0u32; n[0] * n[1] + 1];
        for o in occ {
            let (a, b) = range(o);
            for y in a[1]..=b[1] {
                for x in a[0]..=b[0] {
                    count[y * n[0] + x + 1] += 1;
                }
            }
        }
        for i in 1..count.len() {
            count[i] += count[i - 1];
        }
        let mut fill = count.clone();
        let mut items = vec![0u32; *count.last().unwrap_or(&0) as usize];
        for (i, o) in occ.iter().enumerate() {
            let (a, b) = range(o);
            for y in a[1]..=b[1] {
                for x in a[0]..=b[0] {
                    let c = y * n[0] + x;
                    items[fill[c] as usize] = i as u32;
                    fill[c] += 1;
                }
            }
        }
        Grid { lo, cell, n, start: count, items }
    }

    /// The occluders of cell `c`, nearest first.
    fn cell(&self, c: usize) -> &[u32] {
        &self.items[self.start[c] as usize..self.start[c + 1] as usize]
    }

    /// The cells the segment `a`–`b` crosses (and those it runs along).
    fn cells_along(&self, a: DVec2, b: DVec2, out: &mut Vec<usize>) {
        out.clear();
        let qa = (a - self.lo) / self.cell;
        let qb = (b - self.lo) / self.cell;
        let steps = ((qb - qa).abs().max_element().ceil() as usize * 2).max(1);
        let mut last = usize::MAX;
        for s in 0..=steps {
            let q = qa.lerp(qb, s as f64 / steps as f64);
            // The cells around the sample: a segment on a cell border sees both sides.
            for (dx, dy) in [(0.0, 0.0), (0.5, 0.0), (-0.5, 0.0), (0.0, 0.5), (0.0, -0.5)] {
                let x = ((q.x + dx).max(0.0) as usize).min(self.n[0] - 1);
                let y = ((q.y + dy).max(0.0) as usize).min(self.n[1] - 1);
                let c = y * self.n[0] + x;
                if c == last {
                    continue;
                }
                last = c;
                out.push(c);
            }
        }
        out.sort_unstable();
        out.dedup();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box `lo`–`hi` as a mesh: 12 triangles (counterclockwise from outside), its 12 edges.
    fn cube(lo: DVec3, hi: DVec3) -> Arc<Mesh> {
        let corners = skraft_kernel::box_corners(lo, hi).map(|p| p.as_vec3().to_array());
        let c = |i: usize| corners[i];
        let positions: Vec<[f32; 3]> = (0..8).map(c).collect();
        // Faces: -z, +z, -y, +y, -x, +x, each as two triangles, outward.
        let quads: [[u32; 4]; 6] = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];
        let mut indices = Vec::new();
        let mut tri_face = Vec::new();
        for (f, q) in quads.iter().enumerate() {
            indices.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
            tri_face.extend([f as u32, f as u32]);
        }
        let edges: Vec<Vec<[f32; 3]>> = (0..8usize)
            .flat_map(|i| [1usize, 2, 4].into_iter().filter(move |b| i & b == 0).map(move |b| (i, i | b)))
            .map(|(a, b)| vec![c(a), c(b)])
            .collect();
        let edge_ids = (0..edges.len() as u32).collect();
        Arc::new(Mesh {
            origin: DVec3::ZERO,
            normals: vec![[0.0, 0.0, 1.0]; 8],
            positions,
            indices,
            tri_face,
            edges,
            edge_ids,
            edge_smooth: Vec::new(),
            edge_normals: Vec::new(),
        })
    }

    fn front() -> Look {
        Look { right: DVec3::X, up: DVec3::Z, forward: DVec3::Y, lens: None }
    }

    fn length(lines: &[Vec<DVec2>]) -> f64 {
        lines.iter().flat_map(|l| l.windows(2)).map(|w| w[0].distance(w[1])).sum()
    }

    #[test]
    fn a_box_from_the_front_shows_its_outline_and_hides_its_back() {
        let lines = hidden_lines(&[(cube(DVec3::ZERO, DVec3::new(100.0, 50.0, 20.0)), DAffine3::IDENTITY)], &front());
        // The front face's outline seen: 2 × (100 + 20); the back face's edges and the four
        // edges along y (points, seen end on) hidden or of no length.
        assert!((length(&lines.visible) - 240.0).abs() < 1e-6, "{}", length(&lines.visible));
        assert!((length(&lines.hidden) - 240.0).abs() < 1e-6, "the back face's, under the front's: {}", length(&lines.hidden));
    }

    /// Each line says whether it draws a tangent join: the mesh's `edge_smooth`, kept through a
    /// clip.
    #[test]
    fn lines_say_which_draw_tangent_joins() {
        let mut m = (*cube(DVec3::ZERO, DVec3::new(100.0, 50.0, 20.0))).clone();
        // The front bottom edge (y = 0, z = 0, along x) and the back top one (y = 50, z = 20).
        let along_x = |e: &Vec<[f32; 3]>, y: f32, z: f32| e.iter().all(|p| p[1] == y && p[2] == z);
        // The front top one (y = 0, z = 20) too, its faces' normal up: seen edge-on from the
        // front, it is the outline, drawn as an edge.
        m.edge_smooth = m.edges.iter().map(|e| along_x(e, 0.0, 0.0) || along_x(e, 50.0, 20.0) || along_x(e, 0.0, 20.0)).collect();
        m.edge_normals = m.edges.iter().map(|e| if along_x(e, 0.0, 20.0) { vec![[0.0, 0.0, 1.0]; 2] } else { Vec::new() }).collect();
        let lines = hidden_lines(&[(Arc::new(m), DAffine3::IDENTITY)], &front());
        assert_eq!((lines.tangent.len(), lines.hidden_tangent.len()), (lines.visible.len(), lines.hidden.len()));
        let tangent = |lines: &[Vec<DVec2>], flags: &[bool]| -> f64 {
            lines.iter().zip(flags).filter(|(_, t)| **t).map(|(l, _)| length(std::slice::from_ref(l))).sum()
        };
        assert!((tangent(&lines.visible, &lines.tangent) - 100.0).abs() < 1e-6, "the front bottom edge, seen");
        assert!((tangent(&lines.hidden, &lines.hidden_tangent) - 100.0).abs() < 1e-6, "the back top edge, hidden");
        let cut = lines.clipped(DVec2::new(-1.0, -1.0), DVec2::new(50.0, 30.0));
        assert!((tangent(&cut.visible, &cut.tangent) - 50.0).abs() < 1e-6, "half of it, clipped");
    }

    /// A tangent join visible: bold as the other edges, thin, or left out; hidden: dashed only
    /// when drawn as the other edges (docs/ui/drawing.md#tangent-edges).
    #[test]
    fn tangent_joins_are_stroked_as_the_view_says() {
        let line = vec![DVec2::ZERO, DVec2::X];
        let lines = ViewLines {
            visible: vec![line.clone(), line.clone()],
            hidden: vec![line.clone(), line],
            tangent: vec![false, true],
            hidden_tangent: vec![false, true],
            ..Default::default()
        };
        let strokes = |mode, hidden| lines.strokes(mode, hidden).map(|(s, _)| s).collect::<Vec<_>>();
        use Stroke::*;
        assert_eq!(strokes(TangentEdges::Visible, true), [Dashed, Dashed, Bold, Bold]);
        assert_eq!(strokes(TangentEdges::Soft, true), [Dashed, Bold, Thin]);
        assert_eq!(strokes(TangentEdges::Hidden, true), [Dashed, Bold]);
        assert_eq!(strokes(TangentEdges::Soft, false), [Bold, Thin], "no hidden lines in the style");
    }

    #[test]
    fn a_box_hides_the_one_behind_it_but_not_what_sticks_out() {
        let near = (cube(DVec3::ZERO, DVec3::new(100.0, 10.0, 100.0)), DAffine3::IDENTITY);
        // Behind it, taller: its top 50 above the near one's.
        let far = (cube(DVec3::new(25.0, 50.0, 0.0), DVec3::new(75.0, 60.0, 150.0)), DAffine3::IDENTITY);
        let lines = hidden_lines(&[near, far], &front());
        let seen = length(&lines.visible);
        // The near box's front outline (400), the far one's top 50 above it: its top edge (50)
        // and its sides' upper halves (2 × 50).
        assert!((seen - 550.0).abs() < 1e-3, "{seen}");
        assert!(lines.bounds().is_some_and(|(lo, hi)| (hi - lo - DVec2::new(100.0, 150.0)).length() < 1e-9));
    }

    #[test]
    fn a_small_box_behind_a_face_leaves_no_speck() {
        // A panel 2 000 wide, a 0.1 mm block 4.5 mm behind its face: its edges shorter than the
        // depth's tolerance (1e-4 of the view, 0.2), hidden whole all the same.
        let panel = (cube(DVec3::ZERO, DVec3::new(2000.0, 19.0, 2000.0)), DAffine3::IDENTITY);
        let block = (cube(DVec3::new(500.0, 4.5, 500.0), DVec3::new(500.1, 4.6, 500.1)), DAffine3::IDENTITY);
        let lines = hidden_lines(&[panel, block], &front());
        assert!((length(&lines.visible) - 8000.0).abs() < 1e-3, "{}", length(&lines.visible));
        assert!(length(&lines.hidden) > 0.5, "{}", length(&lines.hidden));
    }

    #[test]
    fn a_box_in_perspective_shows_its_near_face_and_hides_the_far_one() {
        let lens = Lens { eye: DVec3::new(0.0, -30.0, 0.0), lo: -DVec2::ONE, hi: DVec2::ONE };
        let look = Look { lens: Some(lens), ..front() };
        let cube = cube(DVec3::new(-10.0, 0.0, -10.0), DVec3::new(10.0, 20.0, 10.0));
        let lines = hidden_lines(&[(cube, DAffine3::IDENTITY)], &look);
        // The near face, 30 from the eye: 4 sides of 20 / 30.
        assert!((length(&lines.visible) - 4.0 * 20.0 / 30.0).abs() < 1e-6, "{}", length(&lines.visible));
        // The far face, 50 from it, and the four edges going to it, from (1/3, 1/3) to (1/5, 1/5).
        let spokes = 4.0 * (2.0f64).sqrt() * (1.0 / 3.0 - 1.0 / 5.0);
        assert!((length(&lines.hidden) - (4.0 * 20.0 / 50.0 + spokes)).abs() < 1e-6, "{}", length(&lines.hidden));
    }

    #[test]
    fn a_perspective_stops_at_its_frame_and_at_the_eye() {
        // The eye inside the box: what is behind it is gone, the rest cut at the frame.
        let half = DVec2::new(1.5, 1.2);
        let lens = Lens { eye: DVec3::ZERO, lo: -half, hi: half };
        let look = Look { lens: Some(lens), ..front() };
        let lines = hidden_lines(&[(cube(DVec3::splat(-10.0), DVec3::splat(10.0)), DAffine3::IDENTITY)], &look);
        let all: Vec<&DVec2> = lines.visible.iter().chain(&lines.hidden).flatten().collect();
        assert!(!all.is_empty());
        assert!(all.iter().all(|q| q.x.abs() <= half.x + 1e-9 && q.y.abs() <= half.y + 1e-9));
    }

    #[test]
    fn a_nearer_box_hides_a_farther_one_in_perspective() {
        let lens = Lens { eye: DVec3::new(0.0, -100.0, 0.0), lo: -DVec2::ONE, hi: DVec2::ONE };
        let look = Look { lens: Some(lens), ..front() };
        // The far box's outline, seen through the near one's silhouette or not.
        let far = (cube(DVec3::new(-5.0, 100.0, -5.0), DVec3::new(5.0, 110.0, 5.0)), DAffine3::IDENTITY);
        let alone = hidden_lines(std::slice::from_ref(&far), &look);
        assert!(length(&alone.visible) > 0.0);
        let near = (cube(DVec3::new(-20.0, 0.0, -20.0), DVec3::new(20.0, 10.0, 20.0)), DAffine3::IDENTITY);
        let both = hidden_lines(&[near.clone(), far], &look);
        let near_alone = hidden_lines(&[near], &look);
        assert!((length(&both.visible) - length(&near_alone.visible)).abs() < 1e-6, "nothing of the far box seen");
    }

    #[test]
    fn a_perspective_frame_may_be_off_its_axis() {
        let (lo, hi) = (DVec2::new(0.1, -0.2), DVec2::new(0.5, 0.2));
        let look = Look { lens: Some(Lens { eye: DVec3::new(0.0, -30.0, 0.0), lo, hi }), ..front() };
        let cube = cube(DVec3::new(-10.0, 0.0, -10.0), DVec3::new(10.0, 20.0, 10.0));
        let lines = hidden_lines(&[(cube, DAffine3::IDENTITY)], &look);
        // Of the near face, at 1/3: its right side, across the frame's height.
        assert!((length(&lines.visible) - 0.4).abs() < 1e-6, "{}", length(&lines.visible));
        assert!(lines.visible.iter().chain(&lines.hidden).flatten().all(|q| q.cmpge(lo - 1e-9).all() && q.cmple(hi + 1e-9).all()));
    }

    #[test]
    fn lines_clipped_keep_what_is_inside_in_one_piece() {
        let lines = ViewLines {
            visible: vec![vec![DVec2::new(-5.0, 1.0), DVec2::new(5.0, 1.0), DVec2::new(5.0, 9.0), DVec2::new(20.0, 9.0)]],
            hidden: vec![vec![DVec2::new(20.0, 20.0), DVec2::new(30.0, 20.0)]],
            sources: vec![Some((0, 7))],
            ..Default::default()
        };
        let cut = lines.clipped(DVec2::ZERO, DVec2::splat(10.0));
        assert_eq!(cut.visible, vec![vec![DVec2::new(0.0, 1.0), DVec2::new(5.0, 1.0), DVec2::new(5.0, 9.0), DVec2::new(10.0, 9.0)]]);
        assert!(cut.hidden.is_empty());
        assert_eq!(cut.sources, vec![Some((0, 7))], "its edge kept");
    }

    #[test]
    fn an_iso_view_joins_pieces_into_polylines() {
        let iso = {
            let f = DVec3::new(-1.0, 1.0, -1.0).normalize();
            let r = f.cross(DVec3::Z).normalize();
            Look { right: r, up: r.cross(f), forward: f, lens: None }
        };
        let lines = hidden_lines(&[(cube(DVec3::ZERO, DVec3::splat(10.0)), DAffine3::IDENTITY)], &iso);
        // A cube seen iso: 9 edges seen, 3 hidden (meeting at the far corner).
        assert_eq!(lines.visible.len(), 9, "{:?}", lines.visible);
        assert_eq!(lines.hidden.len(), 3);
    }
}
