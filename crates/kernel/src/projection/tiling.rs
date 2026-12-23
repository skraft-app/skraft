//! Planar regions side by side, sharing their borders (docs/model/projection.md#side-by-side):
//! what covers any of them is found by leaving out the borders two of them share, without a
//! boolean.

use std::collections::HashMap;
use std::f64::consts::TAU;

use glam::DVec2;
use solidcore_record::{Loop2, Region2, Seg2, Vec2};

use crate::clip::{self, Path, Paths};
use crate::disjoint::DisjointSets;
use crate::profile::Side;

/// Points nearer than this are one (mm).
pub(super) const SAME: f64 = 1e-5;
/// How far the polygons a decision is taken on stand off the arcs (mm).
pub(super) const SAG: f64 = 1e-3;

pub(super) fn v(p: Vec2) -> DVec2 {
    DVec2::new(p.x, p.y)
}

pub(super) fn at(p: DVec2) -> Vec2 {
    Vec2 { x: p.x, y: p.y }
}

/// A straight or circular segment as a profile's side.
pub(super) fn side(s: &Seg2) -> Option<Side> {
    match *s {
        Seg2::Line { a, b } => Some(Side::Line { a: v(a), b: v(b) }),
        Seg2::Arc { center, radius, start, sweep } => {
            let on = |t: f64| v(center) + DVec2::from_angle(t) * radius;
            Some(Side::Arc { a: on(start), b: on(start + sweep), c: v(center), r: radius, start, sweep })
        }
        _ => None,
    }
}

fn point(s: &Seg2, t: f64) -> DVec2 {
    match side(s) {
        Some(s) => s.at(t),
        None => v(solidcore_ops::prism::segment_point(s, t)),
    }
}

/// A closed curve by itself: a whole circle.
fn whole(s: &Seg2) -> bool {
    matches!(s, Seg2::Arc { sweep, .. } if sweep.abs() > TAU - 1e-9)
}

pub(super) fn backwards(s: &Seg2) -> Seg2 {
    match *s {
        Seg2::Line { a, b } => Seg2::Line { a: b, b: a },
        Seg2::Arc { center, radius, start, sweep } => Seg2::Arc { center, radius, start: start + sweep, sweep: -sweep },
        Seg2::Cubic { p0, p1, p2, p3 } => Seg2::Cubic { p0: p3, p1: p2, p2: p1, p3: p0 },
        Seg2::Conic { a, apex, b, w } => Seg2::Conic { a: b, apex, b: a, w },
        Seg2::Bezier { n, mut p } => {
            p[..=usize::from(n)].reverse();
            Seg2::Bezier { n, p }
        }
    }
}

/// The part of a line or an arc between two of its parameters.
fn between(s: &Seg2, t0: f64, t1: f64) -> Seg2 {
    match *s {
        Seg2::Arc { center, radius, start, sweep } => Seg2::Arc { center, radius, start: start + sweep * t0, sweep: sweep * (t1 - t0) },
        _ => Seg2::Line { a: at(point(s, t0)), b: at(point(s, t1)) },
    }
}

/// How many even spans of a free segment stay about within [`SAG`] of it, by its control points.
fn spans(s: &Seg2) -> u32 {
    let points: Vec<DVec2> = match *s {
        Seg2::Conic { a, apex, b, .. } => vec![v(a), v(apex), v(b)],
        Seg2::Cubic { p0, p1, p2, p3 } => vec![v(p0), v(p1), v(p2), v(p3)],
        Seg2::Bezier { n, p } => p[..=usize::from(n)].iter().map(|p| v(*p)).collect(),
        Seg2::Line { .. } | Seg2::Arc { .. } => return 1,
    };
    let length: f64 = points.windows(2).map(|w| w[0].distance(w[1])).sum();
    (length / (4.0 * SAG)).sqrt().ceil().clamp(8.0, 512.0) as u32
}

/// The loop's points, its curves within [`SAG`].
pub(super) fn facets(l: &Loop2) -> Path {
    let mut out = Path::new();
    for s in &l.segs {
        let mut points: Vec<DVec2> = match side(s) {
            Some(s) => s.points_within(SAG),
            None => {
                let n = spans(s);
                (0..=n).map(|k| point(s, f64::from(k) / f64::from(n))).collect()
            }
        };
        points.pop();
        out.extend(points.into_iter().map(|p| [p.x, p.y]));
    }
    out
}

pub(super) fn polygons<'a>(regions: impl IntoIterator<Item = &'a Region2>) -> Paths {
    regions.into_iter().flat_map(|r| r.loops().map(facets).collect::<Vec<_>>()).collect()
}

pub(super) fn area(p: &Paths) -> f64 {
    p.iter().map(clip::area).sum()
}

/// The area under which two polygons are alike: what their facets may differ by along `p`.
pub(super) fn slack(p: &Paths) -> f64 {
    let length = |p: &Path| (0..p.len()).map(|i| DVec2::from(p[i]).distance(DVec2::from(p[(i + 1) % p.len()]))).sum::<f64>();
    1e-3 + 2.0 * SAG * p.iter().map(length).sum::<f64>()
}

/// A point well inside what the polygons cover: the middle of the widest stretch on the level
/// halfway up the tallest band without a corner.
pub(super) fn inside(p: &Paths) -> Option<DVec2> {
    let mut levels: Vec<f64> = p.iter().flatten().map(|q| q[1]).collect();
    levels.sort_by(f64::total_cmp);
    let band = levels.windows(2).max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])))?;
    let y = f64::midpoint(band[0], band[1]);
    let mut across: Vec<f64> = p
        .iter()
        .flat_map(|p| (0..p.len()).map(move |i| (p[i], p[(i + 1) % p.len()])))
        .filter(|(a, b)| (a[1] > y) != (b[1] > y))
        .map(|(a, b)| a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]))
        .collect();
    across.sort_by(f64::total_cmp);
    let (pairs, _) = across.as_chunks::<2>();
    let widest = pairs.iter().max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])))?;
    Some(DVec2::new(f64::midpoint(widest[0], widest[1]), y))
}

pub(super) fn bounds(p: &Paths) -> (DVec2, DVec2) {
    p.iter().flatten().fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), q| (lo.min((*q).into()), hi.max((*q).into())))
}

/// One piece of a region's border, from node to node, the region on its left.
struct Edge {
    seg: Seg2,
    region: usize,
    from: usize,
    to: usize,
    /// The piece of another region's border lying on it, the other way round.
    twin: Option<usize>,
}

/// A stretch of a loop [`Tiling::cover`] gives: is there nothing on its other side?
pub(super) type Open = bool;

/// A region covering tiles, its outer loop's segments each open or not.
pub(super) struct Cover {
    pub region: Region2,
    pub open: Vec<Open>,
}

pub(super) struct Tiling {
    edges: Vec<Edge>,
    pub regions: usize,
}

/// Points found again by where they are.
#[derive(Default)]
struct Nodes {
    cells: HashMap<(i64, i64), Vec<usize>>,
    points: Vec<DVec2>,
}

impl Nodes {
    fn of(&mut self, p: DVec2) -> usize {
        let cell = |x: f64| (x / (4.0 * SAME)).floor() as i64;
        for x in cell(p.x - SAME)..=cell(p.x + SAME) {
            for y in cell(p.y - SAME)..=cell(p.y + SAME) {
                if let Some(&n) = self.cells.get(&(x, y)).and_then(|c| c.iter().find(|&&n| self.points[n].distance(p) <= SAME)) {
                    return n;
                }
            }
        }
        self.points.push(p);
        self.cells.entry((cell(p.x), cell(p.y))).or_default().push(self.points.len() - 1);
        self.points.len() - 1
    }
}

impl Tiling {
    /// `regions`, none over another.
    pub fn new(regions: &[Region2]) -> Tiling {
        let mut nodes = Nodes::default();
        let raw: Vec<(usize, Seg2)> =
            regions.iter().enumerate().flat_map(|(i, r)| r.loops().flat_map(move |l| l.segs.iter().map(move |s| (i, *s)))).collect();
        // A whole circle has no corner of its own: only others' cut it.
        for (_, s) in raw.iter().filter(|(_, s)| !whole(s)) {
            nodes.of(point(s, 0.0));
            nodes.of(point(s, 1.0));
        }
        let near = Near::new(&nodes.points);
        let mut edges = Vec::with_capacity(raw.len());
        for (region, s) in &raw {
            for piece in cut(s, &nodes.points, &near) {
                let (from, to) = (nodes.of(point(&piece, 0.0)), nodes.of(point(&piece, 1.0)));
                edges.push(Edge { seg: piece, region: *region, from, to, twin: None });
            }
        }
        let mut tiling = Tiling { edges, regions: regions.len() };
        tiling.pair();
        tiling
    }

    /// Loops in any order, outer ones and holes, as regions; a border run both ways is none. None
    /// when they do not close.
    pub fn sorted(loops: Vec<Loop2>) -> Option<Vec<Region2>> {
        let mut loops = loops.into_iter();
        let all = Region2 { outer: loops.next().unwrap_or_default(), holes: loops.collect() };
        Some(Tiling::new(&[all]).cover(&[true])?.into_iter().map(|c| c.region).collect())
    }

    /// Finds each piece's twin: the same ends the other way round, the same middle (a whole
    /// circle: the same circle, wherever it starts).
    fn pair(&mut self) {
        let mut waiting: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        let mut circles: Vec<usize> = Vec::new();
        for i in 0..self.edges.len() {
            let e = &self.edges[i];
            let found = if let Seg2::Arc { center, radius, sweep, .. } = e.seg
                && whole(&e.seg)
            {
                let k = circles.iter().position(|&j| {
                    matches!(self.edges[j].seg, Seg2::Arc { center: c, radius: r, sweep: s, .. }
                        if v(c).distance(v(center)) <= SAME && (r - radius).abs() <= SAME && s * sweep < 0.0)
                });
                if k.is_none() {
                    circles.push(i);
                }
                k.map(|k| circles.swap_remove(k))
            } else {
                let middle = point(&e.seg, 0.5);
                let list = waiting.entry((e.to, e.from)).or_default();
                let k = list.iter().position(|&j| point(&self.edges[j].seg, 0.5).distance(middle) <= 10.0 * SAME);
                let found = k.map(|k| list.swap_remove(k));
                if found.is_none() {
                    waiting.entry((e.from, e.to)).or_default().push(i);
                }
                found
            };
            if let Some(j) = found {
                self.edges[i].twin = Some(j);
                self.edges[j].twin = Some(i);
            }
        }
    }

    /// Adds the holes in the whole cover as tiles of their own, less what stands in them (a piece
    /// apart); their number.
    pub fn fill_holes(&mut self) -> Option<usize> {
        let everything = vec![true; self.regions];
        let loops: Vec<(Vec<usize>, Path)> = self
            .loops(&everything)?
            .into_iter()
            .map(|l| {
                let path = facets(&Loop2 { segs: l.iter().map(|&e| self.edges[e].seg).collect() });
                (l, path)
            })
            .collect();
        let (outers, holes): (Vec<_>, Vec<_>) = loops.into_iter().partition(|l| clip::is_positive(&l.1));
        let around: Vec<&Path> = holes.iter().map(|h| &h.1).collect();
        let mut tiles: Vec<Vec<usize>> = holes.iter().map(|h| h.0.clone()).collect();
        for (l, path) in &outers {
            if let Some(hole) = holding(path, &around) {
                tiles[hole].extend(l);
            }
        }
        let added = tiles.len();
        for (tile, l) in tiles.into_iter().enumerate() {
            for e in l {
                let twin = self.edges.len();
                let Edge { seg, from, to, .. } = self.edges[e];
                self.edges.push(Edge { seg: backwards(&seg), region: self.regions + tile, from: to, to: from, twin: Some(e) });
                self.edges[e].twin = Some(twin);
            }
        }
        self.regions += added;
        Some(added)
    }

    /// The tiles sharing a border, by pairs.
    pub fn neighbours(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.edges.iter().enumerate().filter_map(|(i, e)| e.twin.filter(|t| *t > i).map(|t| (e.region, self.edges[t].region)))
    }

    /// The tiles `among` joined by the borders they share.
    pub fn joined(&self, among: &[bool]) -> DisjointSets {
        let mut sets = DisjointSets::new(self.regions);
        for (a, b) in self.neighbours() {
            if among[a] && among[b] {
                sets.union(a, b);
            }
        }
        sets
    }

    /// The loops around the tiles `among`, as edges; none when one does not close.
    fn loops(&self, among: &[bool]) -> Option<Vec<Vec<usize>>> {
        let border = |e: &Edge| among[e.region] && e.twin.is_none_or(|t| !among[self.edges[t].region]);
        let mut out = Vec::new();
        let mut leaving: HashMap<usize, Vec<usize>> = HashMap::new();
        for (i, e) in self.edges.iter().enumerate().filter(|(_, e)| border(e)) {
            if whole(&e.seg) {
                out.push(vec![i]);
            } else {
                leaving.entry(e.from).or_default().push(i);
            }
        }
        let mut starts: Vec<usize> = leaving.values().flatten().copied().collect();
        starts.sort_unstable();
        let mut used = vec![false; self.edges.len()];
        for first in starts {
            if used[first] {
                continue;
            }
            let mut ring = vec![first];
            used[first] = true;
            loop {
                let last = &self.edges[ring[ring.len() - 1]];
                if last.to == self.edges[first].from {
                    break;
                }
                let into = point(&last.seg, 1.0) - point(&last.seg, 0.999);
                // Tiles touching at a corner stay apart: the sharpest turn to the left.
                let turn = |i: usize| {
                    let out = point(&self.edges[i].seg, 0.001) - point(&self.edges[i].seg, 0.0);
                    into.perp_dot(out).atan2(into.dot(out))
                };
                let next = leaving.get(&last.to)?.iter().copied().filter(|&i| !used[i]).max_by(|&a, &b| turn(a).total_cmp(&turn(b)))?;
                used[next] = true;
                ring.push(next);
            }
            out.push(ring);
        }
        Some(out)
    }

    /// What the tiles `among` cover, each region with its holes; none when a border does not
    /// close.
    pub fn cover(&self, among: &[bool]) -> Option<Vec<Cover>> {
        let mut outers: Vec<(Cover, Path)> = Vec::new();
        let mut holes: Vec<(Loop2, Path)> = Vec::new();
        for ring in self.loops(among)? {
            let (segs, open) = tidied(ring.iter().map(|&e| (self.edges[e].seg, self.edges[e].twin.is_none())).collect());
            let outer = Loop2 { segs };
            let path = facets(&outer);
            if clip::is_positive(&path) {
                outers.push((Cover { region: Region2 { outer, holes: vec![] }, open }, path));
            } else {
                holes.push((outer, path));
            }
        }
        for (hole, path) in holes {
            let around: Vec<&Path> = outers.iter().map(|o| &o.1).collect();
            let i = match holding(&path, &around) {
                _ if outers.len() == 1 => 0,
                Some(i) => i,
                // Two borders a rounding apart, not paired: no hole.
                None if clip::area(&path).abs() < slack(&vec![path.clone()]) => continue,
                None => return None,
            };
            outers[i].0.region.holes.push(hole);
        }
        Some(outers.into_iter().map(|o| o.0).collect())
    }
}

/// The smallest of the loops `around` that `path` lies inside.
fn holding(path: &Path, around: &[&Path]) -> Option<usize> {
    let one = vec![path.clone()];
    let (slack, own) = (slack(&one), bounds(&one));
    let holds = |o: &Path| {
        let (lo, hi) = bounds(&vec![o.clone()]);
        let inside = lo.cmple(own.0 + SAG).all() && hi.cmpge(own.1 - SAG).all();
        inside && area(&clip::difference(clip::Fill::NonZero, &one, &vec![o.clone()])).abs() < slack
    };
    let size = |i: usize| clip::area(around[i]).abs();
    (0..around.len()).filter(|&i| holds(around[i])).min_by(|&a, &b| size(a).total_cmp(&size(b)))
}

/// The loop with its segments going on along one line or one circle made one, if alike open.
fn tidied(mut ring: Vec<(Seg2, Open)>) -> (Vec<Seg2>, Vec<Open>) {
    let join = |a: &(Seg2, Open), b: &(Seg2, Open)| -> Option<Seg2> {
        if a.1 != b.1 {
            return None;
        }
        match (a.0, b.0) {
            (Seg2::Line { a: p, b: q }, Seg2::Line { b: r, .. }) => {
                let (u, w) = ((v(q) - v(p)).normalize_or_zero(), v(r) - v(p));
                (u.perp_dot(w).abs() <= SAME && u.dot(v(r) - v(q)) > 0.0).then_some(Seg2::Line { a: p, b: r })
            }
            (Seg2::Arc { center, radius, start, sweep }, Seg2::Arc { center: c, radius: r, sweep: more, .. }) => {
                let same = v(center).distance(v(c)) <= SAME && (radius - r).abs() <= SAME && sweep * more > 0.0;
                (same && (sweep + more).abs() <= TAU + 1e-6).then(|| Seg2::Arc {
                    center,
                    radius,
                    start,
                    sweep: (sweep + more).clamp(-TAU, TAU),
                })
            }
            _ => None,
        }
    };
    let mut i = 0;
    while ring.len() > 1 && i < ring.len() {
        let next = (i + 1) % ring.len();
        match join(&ring[i], &ring[next]) {
            Some(s) => {
                ring[i].0 = s;
                ring.remove(next);
                i = i.saturating_sub(usize::from(next < i));
            }
            None => i += 1,
        }
    }
    ring.into_iter().unzip()
}

/// The points sorted by x, to find those under a segment.
struct Near {
    order: Vec<(f64, usize)>,
}

impl Near {
    fn new(points: &[DVec2]) -> Near {
        let mut order: Vec<(f64, usize)> = points.iter().enumerate().map(|(i, p)| (p.x, i)).collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        Near { order }
    }

    fn between(&self, lo: f64, hi: f64) -> impl Iterator<Item = usize> + '_ {
        let from = self.order.partition_point(|p| p.0 < lo);
        self.order[from..].iter().take_while(move |p| p.0 <= hi).map(|p| p.1)
    }
}

/// The segment cut at the points lying on it: another region's corner along its border.
fn cut(s: &Seg2, points: &[DVec2], near: &Near) -> Vec<Seg2> {
    let Some(on) = side(s) else { return vec![*s] };
    let (lo, hi) = match on {
        Side::Line { a, b } => (a.min(b), a.max(b)),
        Side::Arc { c, r, .. } => (c - r, c + r),
    };
    let mut at: Vec<f64> = near
        .between(lo.x - SAME, hi.x + SAME)
        .map(|i| points[i])
        .filter(|p| p.y >= lo.y - SAME && p.y <= hi.y + SAME && on.holds(*p, SAME))
        .filter(|p| whole(s) || (p.distance(on.a()) > SAME && p.distance(on.b()) > SAME))
        .map(|p| match on {
            Side::Line { a, b } => (p - a).dot(b - a) / (b - a).length_squared(),
            Side::Arc { c, start, sweep, .. } => (((p - c).to_angle() - start) * sweep.signum()).rem_euclid(TAU) / sweep.abs(),
        })
        .collect();
    at.sort_by(f64::total_cmp);
    if whole(s) {
        // From its first corner round to it.
        let Some(&first) = at.first() else { return vec![*s] };
        at.push(first + 1.0);
    } else {
        at.insert(0, 0.0);
        at.push(1.0);
    }
    at.windows(2).map(|w| between(s, w[0], w[1])).collect()
}
