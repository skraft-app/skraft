//! The side faces of a panel (OpenCutList's `_get_sides_points`, ported), one or more per
//! plane in `side_planes` (a plane may carry several, the ends of the two arms of a U).
//!
//! Each section edge lying on a side plane at the ground level pairs with the one facing it at
//! the up level: the two are linked end to end by the planes of the adjacent sides. An edge left
//! alone tapers to an apex between the levels, where its plane meets the planes of its two
//! adjacent sides: the panel changes its topology across its thickness there, and the apex is
//! shared with these adjacent sides, whose ends are then linked through it. An apex lying ON a
//! level is inserted in that section's edge (the ground and up polygons are updated in place),
//! so the level faces are built after this. Each side is convex, its corners sorted around
//! their centroid.
//!
//! A pairing is kept only if the side it makes crosses the mid level (the section halfway
//! between the levels) along a single edge of that section: a level segment lying on two planes
//! (a corner's edge on a zone bisector through it) would otherwise pair with a far segment,
//! across the panel.
//!
//! Two corners may also be linked through TWO apexes, when a third plane runs between their
//! adjacent ones (an apex fan face and an earlier panel's thickness both crossing the side):
//! the side then has a corner more. Every apex strictly between the levels must lie on the
//! boundary of the section at its height, else the planes meet outside the panel.

use glam::DVec3;

use super::compute::edge_holding;
use super::geom::{self, AREA_NIL, NIL, Plane, TOLERANCE, same};

type Segment = [DVec3; 2];

fn center(points: &[DVec3]) -> DVec3 {
    points.iter().copied().sum::<DVec3>() / points.len() as f64
}

fn same_plane(a: &Plane, b: &Plane) -> bool {
    geom::parallel(a.normal, b.normal) && geom::on_plane(a.point, b)
}

fn same_segment(a: &Segment, b: &Segment) -> bool {
    (same(a[0], b[0]) && same(a[1], b[1])) || (same(a[0], b[1]) && same(a[1], b[0]))
}

/// The section edges lying on `plane`.
fn segments(polygons: &[Vec<DVec3>], plane: &Plane) -> Vec<Segment> {
    let mut out = Vec::new();
    for polygon in polygons {
        for (i, &p) in polygon.iter().enumerate() {
            let q = polygon[(i + 1) % polygon.len()];
            if !same(p, q) && geom::on_plane(p, plane) && geom::on_plane(q, plane) {
                out.push([p, q]);
            }
        }
    }
    out
}

fn segments_of(points: &[DVec3]) -> Vec<Segment> {
    (0..points.len()).map(|i| [points[i], points[(i + 1) % points.len()]]).collect()
}

struct Context<'a, 'b> {
    gd: &'a mut Vec<Vec<DVec3>>,
    up: &'a mut Vec<Vec<DVec3>>,
    md: &'a [Vec<DVec3>],
    gd_plane: Plane,
    thickness: f64,
    section_at: Option<&'a mut (dyn FnMut(f64) -> Vec<Vec<DVec3>> + 'b)>,
}

impl Context<'_, '_> {
    fn height(&self, p: DVec3) -> f64 {
        -(geom::project(p, &self.gd_plane) - p).dot(self.gd_plane.normal)
    }

    /// Does the convex side through `points` on `plane` cross the mid level along one edge of
    /// the mid section?
    fn on_md_section(&self, plane: &Plane, points: &[DVec3]) -> bool {
        if self.md.is_empty() {
            return true;
        }
        let md_height = self.thickness / 2.0;
        let mut crossings: Vec<DVec3> = Vec::new();
        for i in 0..points.len() {
            for j in i + 1..points.len() {
                let (p1, p2) = (points[i], points[j]);
                let h1 = self.height(p1) - md_height;
                let h2 = self.height(p2) - md_height;
                if h1.abs() < NIL {
                    crossings.push(p1);
                } else if h1 * h2 < 0.0 {
                    crossings.push(p1 * (h2 / (h2 - h1)) + p2 * (h1 / (h1 - h2)));
                }
            }
        }
        if let Some(&last) = points.last()
            && (self.height(last) - md_height).abs() < NIL
        {
            crossings.push(last);
        }
        if crossings.len() < 2 {
            return true;
        }
        let mut best = (crossings[0], crossings[1]);
        let mut best_d = f64::NEG_INFINITY;
        for i in 0..crossings.len() {
            for j in i + 1..crossings.len() {
                let d = crossings[i].distance(crossings[j]);
                if d > best_d {
                    best_d = d;
                    best = (crossings[i], crossings[j]);
                }
            }
        }
        let (c1, c2) = best;
        if same(c1, c2) {
            return true;
        }
        segments(self.md, plane).iter().any(|[m1, m2]| {
            let direction = (*m2 - *m1).normalize();
            let length = m1.distance(*m2);
            [c1, c2].iter().all(|c| {
                let abscissa = (*c - *m1).dot(direction);
                geom::on_line(*c, *m1, direction) && abscissa >= -TOLERANCE && abscissa <= length + TOLERANCE
            })
        })
    }

    /// Does `point` lie on the boundary of the section at its height (on a level: that
    /// level's section, as completed so far)?
    fn on_section_boundary(&mut self, point: DVec3) -> bool {
        let height = self.height(point);
        let computed;
        let polygons: &[Vec<DVec3>] = if height.abs() < NIL {
            self.gd
        } else if (height - self.thickness).abs() < NIL {
            self.up
        } else {
            match self.section_at.as_mut() {
                None => return true,
                Some(f) => {
                    computed = f(height);
                    &computed
                }
            }
        };
        polygons.iter().any(|polygon| {
            (0..polygon.len()).any(|i| {
                let (p1, p2) = (polygon[i], polygon[(i + 1) % polygon.len()]);
                same(point, p1) || geom::on_line(point, p1, p2 - p1) && (point - p1).dot(p2 - point) >= 0.0
            })
        })
    }

    /// The point where `a` and `b` meet on `plane` between the levels (`strict`: not on a
    /// level), on the panel's boundary, and not on the line of `p1` `p2`.
    #[allow(clippy::too_many_arguments)]
    fn apex_point(&mut self, plane: &Plane, a: &Plane, b: &Plane, p1: DVec3, p2: DVec3, strict: bool) -> Option<DVec3> {
        if same_plane(a, b) {
            return None;
        }
        let line = geom::plane_plane(a, b)?;
        let point = geom::line_plane(&line, plane)?;
        let margin = if strict { -TOLERANCE } else { NIL };
        let height = self.height(point);
        let (min, max) = (self.thickness.min(0.0), self.thickness.max(0.0));
        if !(height >= min - margin && height <= max + margin) {
            return None;
        }
        if geom::on_line(point, p1, p2 - p1) {
            return None;
        }
        if !self.on_section_boundary(point) {
            return None;
        }
        Some(point)
    }

    /// The apexes linking `p1` to `p2` on `plane` between the levels: one where their adjacent
    /// planes meet, else two through a third plane between them — both strictly between the
    /// levels. None if none.
    fn apex(&mut self, plane: &Plane, others: &[Plane], p1: DVec3, p2: DVec3, strict: bool) -> Option<Vec<DVec3>> {
        let p1_planes: Vec<Plane> = others.iter().copied().filter(|o| geom::on_plane(p1, o)).collect();
        let p2_planes: Vec<Plane> = others.iter().copied().filter(|o| geom::on_plane(p2, o)).collect();
        let c = center(&[p1, p2]);
        let mut best: Option<(f64, DVec3)> = None;
        for a in &p1_planes {
            for b in &p2_planes {
                if let Some(point) = self.apex_point(plane, a, b, p1, p2, strict) {
                    let d = point.distance(c);
                    if best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, point));
                    }
                }
            }
        }
        if let Some((_, apex)) = best {
            return Some(vec![apex]);
        }
        let mut best: Option<(f64, [DVec3; 2])> = None;
        for a in &p1_planes {
            for b in &p2_planes {
                for m in others {
                    if same_plane(m, a) || same_plane(m, b) {
                        continue;
                    }
                    let Some(a1) = self.apex_point(plane, a, m, p1, p2, true) else { continue };
                    let Some(a2) = self.apex_point(plane, m, b, p1, p2, true) else { continue };
                    if same(a1, a2) {
                        continue;
                    }
                    let d = a1.distance(c) + a2.distance(c);
                    if best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, [a1, a2]));
                    }
                }
            }
        }
        best.map(|(_, a)| a.to_vec())
    }

    /// Two corners facing each other across the side: on the plane of the same adjacent side,
    /// or on adjacent sides meeting at apexes between them. The apexes (none when direct), or
    /// None.
    fn link(&mut self, plane: &Plane, others: &[Plane], gd: DVec3, up: DVec3) -> Option<Vec<DVec3>> {
        if others.iter().any(|o| geom::on_plane(gd, o) && geom::on_plane(up, o)) {
            return Some(Vec::new());
        }
        self.apex(plane, others, gd, up, true)
    }

    fn on_level(&self, p: DVec3) -> bool {
        [0.0, self.thickness].iter().any(|l| (self.height(p) - l).abs() < NIL)
    }

    /// Pairs each section edge on `plane` at the ground level with the one facing it at the up
    /// level, the first whose side crosses the mid level along one edge, and pushes the sides
    /// made to `sides`. The edges left alone: the ground's, then the up's.
    fn pair(&mut self, plane: &Plane, others: &[Plane], sides: &mut Vec<(Plane, Vec<DVec3>)>) -> Vec<Segment> {
        let gd_segments = segments(self.gd, plane);
        let up_segments = segments(self.up, plane);
        let mut alone: Vec<Segment> = Vec::new();
        let mut used: Vec<usize> = Vec::new();
        for gd_segment in &gd_segments {
            let mut found: Option<(usize, Vec<DVec3>)> = None;
            for (k, segment) in up_segments.iter().enumerate() {
                if used.iter().any(|&u| same_segment_exact(&up_segments[u], segment)) {
                    continue;
                }
                let Some(side_apexes) = self.links(plane, others, gd_segment, segment) else { continue };
                let points: Vec<DVec3> = gd_segment.iter().chain(segment.iter()).chain(side_apexes.iter()).copied().collect();
                if self.on_md_section(plane, &points) {
                    found = Some((k, side_apexes));
                    break;
                }
            }
            match found {
                None => alone.push(*gd_segment),
                Some((k, side_apexes)) => {
                    used.push(k);
                    let s = up_segments[k];
                    sides.push((*plane, gd_segment.iter().chain(s.iter()).chain(side_apexes.iter()).copied().collect()));
                }
            }
        }
        alone.extend(up_segments.iter().enumerate().filter(|(k, _)| !used.contains(k)).map(|(_, s)| *s));
        alone
    }

    /// Each corner of ground edge `gd` to the corner of up edge `up` it links to most directly:
    /// the apexes on the way (none when direct), or None when a corner links to neither.
    fn links(&mut self, plane: &Plane, others: &[Plane], gd: &Segment, up: &Segment) -> Option<Vec<DVec3>> {
        let mut links: Vec<Option<Vec<DVec3>>> = Vec::new();
        for &gd_point in gd {
            let mut best: Option<Vec<DVec3>> = None;
            for &up_point in up {
                if let Some(l) = self.link(plane, others, gd_point, up_point)
                    && best.as_ref().is_none_or(|b| l.len() < b.len())
                {
                    best = Some(l);
                }
            }
            links.push(best);
        }
        if links.iter().any(Option::is_none) {
            return None;
        }
        Some(links.into_iter().flatten().flatten().collect())
    }

    /// Pushes the sides tapering to apexes, `tapers` (each plane's edges left alone, and their
    /// apexes), to `sides`; their apexes, each with its edge. A section edge borders one side
    /// only: when it lies on two planes (a mitre and the level of the panel it bisects with),
    /// keep the side tapering to an apex strictly between the levels.
    fn keep_tapers(&self, mut tapers: Vec<(Plane, Segment, Vec<DVec3>)>, sides: &mut Vec<(Plane, Vec<DVec3>)>) -> Vec<(DVec3, Segment)> {
        tapers.sort_by_key(|(_, _, t)| if t.iter().any(|a| self.on_level(*a)) { 1 } else { 0 });
        let mut apexes: Vec<(DVec3, Segment)> = Vec::new();
        let mut taper_segments: Vec<Segment> = Vec::new();
        for (plane, segment, taper) in tapers {
            if taper_segments.iter().any(|o| same_segment(o, &segment)) {
                continue;
            }
            taper_segments.push(segment);
            for &apex in &taper {
                apexes.push((apex, segment));
            }
            sides.push((plane, segment.iter().chain(taper.iter()).copied().collect()));
        }
        apexes
    }

    /// An apex ON a level splits the section edge it lies on: the sides on either side of it
    /// need that corner. Inserts each in its edge; whether one was.
    fn insert_level_apexes(&mut self, apexes: &[(DVec3, Segment)]) -> bool {
        let mut inserted = false;
        for (apex, _) in apexes {
            for level in [0.0, self.thickness] {
                if (self.height(*apex) - level).abs() >= NIL {
                    continue;
                }
                let polygons: &mut Vec<Vec<DVec3>> = if level == 0.0 { &mut *self.gd } else { &mut *self.up };
                for polygon in polygons.iter_mut() {
                    if let Some(i) = edge_holding(polygon, *apex) {
                        polygon.insert(i + 1, *apex);
                        inserted = true;
                    }
                }
            }
        }
        inserted
    }
}

/// The side faces of the panel, as corner lists.
pub(super) fn sides_points<'b>(
    side_planes: &[Plane],
    gd: &mut Vec<Vec<DVec3>>,
    up: &mut Vec<Vec<DVec3>>,
    md: &[Vec<DVec3>],
    gd_plane: &Plane,
    thickness: f64,
    section_at: Option<&mut (dyn FnMut(f64) -> Vec<Vec<DVec3>> + 'b)>,
) -> Vec<Vec<DVec3>> {
    let mut cx = Context { gd, up, md, gd_plane: *gd_plane, thickness, section_at };
    let mut sides: Vec<(Plane, Vec<DVec3>)> = Vec::new();
    for _ in 0..3 {
        sides = Vec::new();
        let mut tapers: Vec<(Plane, Segment, Vec<DVec3>)> = Vec::new();
        for plane in side_planes {
            let others: Vec<Plane> = side_planes.iter().copied().filter(|o| !same_plane(o, plane)).collect();
            for segment in cx.pair(plane, &others, &mut sides) {
                if let Some(taper) = cx.apex(plane, &others, segment[0], segment[1], false) {
                    tapers.push((*plane, segment, taper));
                }
            }
        }
        let apexes = cx.keep_tapers(tapers, &mut sides);
        share_apexes(&apexes, &mut sides);
        if !cx.insert_level_apexes(&apexes) {
            break;
        }
    }
    let mut sides: Vec<Vec<DVec3>> = sides.into_iter().filter_map(|(plane, points)| sorted_side(&plane, points)).collect();
    drop_redundant(&mut sides, cx.gd, cx.up);
    close_shell(&mut sides, cx.gd, cx.up);
    sides
}

/// Adjacent sides share the apex: each apex, with the edge of its side, goes to the other
/// sides on its plane holding a corner of that edge.
fn share_apexes(apexes: &[(DVec3, Segment)], sides: &mut [(Plane, Vec<DVec3>)]) {
    for (apex, segment) in apexes {
        for (plane, points) in sides.iter_mut() {
            if points.iter().any(|p| same(*p, *apex)) {
                continue;
            }
            if geom::on_plane(*apex, plane) && segment.iter().any(|e| points.iter().any(|p| same(*p, *e))) {
                points.push(*apex);
            }
        }
    }
}

/// A side on `plane` through `points`: its corners, each once, sorted around their centroid;
/// None when they make no polygon.
fn sorted_side(plane: &Plane, points: Vec<DVec3>) -> Option<Vec<DVec3>> {
    let mut unique: Vec<DVec3> = Vec::new();
    for p in points {
        if !unique.iter().any(|o| same(*o, p)) {
            unique.push(p);
        }
    }
    if unique.len() < 3 {
        return None;
    }
    let centroid = center(&unique);
    let x_axis = unique[0] - centroid;
    if !geom::valid(x_axis) {
        return None;
    }
    let x_axis = x_axis.normalize();
    let y_axis = plane.normal.cross(x_axis);
    if !geom::valid(y_axis) {
        return None;
    }
    let y_axis = y_axis.normalize();
    let angle = |p: &DVec3| {
        let v = *p - centroid;
        v.dot(y_axis).atan2(v.dot(x_axis))
    };
    unique.sort_by(|a, b| angle(a).total_cmp(&angle(b)));
    Some(unique)
}

/// A section edge borders one side only: drops a side whose every section edge (of the
/// levels `gd` and `up`) another side already borders, redundant (paired on a plane that only
/// grazes the panel along these edges, a zone bisector).
fn drop_redundant(sides: &mut Vec<Vec<DVec3>>, gd: &[Vec<DVec3>], up: &[Vec<DVec3>]) {
    let level_segments: Vec<Segment> = gd.iter().chain(up.iter()).flat_map(|p| segments_of(p)).collect();
    let mut sides_level_segments: Vec<Vec<Segment>> = sides
        .iter()
        .map(|points| segments_of(points).into_iter().filter(|s| level_segments.iter().any(|o| same_segment(o, s))).collect())
        .collect();
    loop {
        let count =
            |segment: &Segment, all: &[Vec<Segment>]| all.iter().filter(|segs| segs.iter().any(|o| same_segment(o, segment))).count();
        let index = (0..sides_level_segments.len())
            .find(|&i| !sides_level_segments[i].is_empty() && sides_level_segments[i].iter().all(|s| count(s, &sides_level_segments) > 1));
        let Some(i) = index else { break };
        sides.remove(i);
        sides_level_segments.remove(i);
    }
}

/// Closes the shell: a side touching no level by a whole edge (a zone face between apexes) is
/// a loop of the edges bordered once, by the levels `gd` and `up` and the `sides`. Pushes each
/// flat loop to `sides`.
fn close_shell(sides: &mut Vec<Vec<DVec3>>, gd: &[Vec<DVec3>], up: &[Vec<DVec3>]) {
    let mut open = bordered_once(gd.iter().chain(up.iter()).chain(sides.iter()));
    while !open.is_empty() {
        let ring = take_ring(&mut open);
        if ring.len() < 3 {
            continue;
        }
        let Some(normal) = ring_normal(&ring) else { continue };
        let plane = Plane::new(ring[0], normal);
        if !ring.iter().all(|p| geom::on_plane(*p, &plane)) {
            continue;
        }
        sides.push(ring);
    }
}

/// The edges of `polygons` that only one of them borders.
fn bordered_once<'p>(polygons: impl Iterator<Item = &'p Vec<DVec3>>) -> Vec<Segment> {
    let mut edges: Vec<(DVec3, DVec3, usize)> = Vec::new();
    for points in polygons {
        for i in 0..points.len() {
            let (p1, p2) = (points[i], points[(i + 1) % points.len()]);
            if same(p1, p2) {
                continue;
            }
            match edges.iter_mut().find(|(q1, q2, _)| (same(*q1, p1) && same(*q2, p2)) || (same(*q1, p2) && same(*q2, p1))) {
                Some(e) => e.2 += 1,
                None => edges.push((p1, p2, 1)),
            }
        }
    }
    edges.into_iter().filter(|e| e.2 == 1).map(|(a, b, _)| [a, b]).collect()
}

/// Takes from `open` (not empty) its first edge and those chained to it, end to end, until
/// the chain closes or breaks: the chain's corners.
fn take_ring(open: &mut Vec<Segment>) -> Vec<DVec3> {
    let first = open.remove(0);
    let mut ring: Vec<DVec3> = first.to_vec();
    loop {
        let last = ring[ring.len() - 1];
        let Some(index) = open.iter().position(|[a, b]| same(*a, last) || same(*b, last)) else { break };
        let [a, b] = open.remove(index);
        let next = if same(a, last) { b } else { a };
        if same(next, ring[0]) {
            break;
        }
        ring.push(next);
    }
    ring
}

/// The normal of the first three corners of `ring` (in order) making a triangle of some area,
/// or None.
fn ring_normal(ring: &[DVec3]) -> Option<DVec3> {
    for i in 0..ring.len() {
        for j in i + 1..ring.len() {
            for k in j + 1..ring.len() {
                let n = (ring[j] - ring[i]).cross(ring[k] - ring[i]);
                if geom::valid(n) && n.length() > AREA_NIL {
                    return Some(n);
                }
            }
        }
    }
    None
}

/// Ruby's `Array#include?` on two segments: their points `==`, in order.
fn same_segment_exact(a: &Segment, b: &Segment) -> bool {
    same(a[0], b[0]) && same(a[1], b[1])
}
