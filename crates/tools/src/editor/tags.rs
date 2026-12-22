//! The tags of an open part's bodies that follow something else — a generated body's, a linked
//! one's —: out of the part, as a drawing's callouts, a line from each to where it tells
//! something. Laid out here, on the screen; the app draws them and takes their clicks.

use glam::{DVec2, DVec3};
use skraft_kernel::box_corners;
use skraft_model::Id;

use super::Editor;
use crate::scene::{RecipeTool, placed_bounds, union};

/// How far a tag stands off what the part shows (pixels), between its edge and the outline.
const OFF: f64 = 24.0;
/// Not one pointing at something seen smaller (pixels).
const SEEN: f64 = 8.0;
/// How many of a generated body's edges, its longest, its tag may point at.
const EDGES: usize = 12;
/// How many ways out of the part a tag may take, all around.
const WAYS: usize = 16;
/// Which way a generated body's tag rather goes, and a linked one's, when several are as short:
/// apart from each other.
const RATHER: [DVec2; 2] = [DVec2::new(-0.6, -0.8), DVec2::new(0.6, -0.8)];
/// What going the opposite way costs (pixels of line).
const AGAINST: f64 = 40.0;

type Bounds = (DVec3, DVec3);

/// A tag, on the screen (pixels in the view).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyTag {
    /// Its body, in the level open.
    pub body: Id,
    /// Its middle.
    pub at: DVec2,
    /// Where its line points: the middle of an edge of a generated body, of what a linked body
    /// takes from the part.
    pub to: DVec2,
    /// That point, in the axes of the level open: a point of the model, which moves on the
    /// screen as the model does, never along an outline.
    point: DVec3,
    /// The way its line leaves the part.
    way: DVec2,
}

impl Editor {
    /// The tags of the level open, each a square of `side` pixels within the view's free area,
    /// while nothing is under way with the select tool. Each leaves the part by the shortest way
    /// with room for it; `last`, those of the frame before: a tag keeps its point and its way while
    /// they are not much longer, not to jump from side to side as the view turns.
    pub fn body_tags(&self, side: f64, last: &[BodyTag]) -> Vec<BodyTag> {
        if self.tool_kind() != crate::ToolKind::Select || self.tool_under_way() || self.result_drawn() {
            return Vec::new();
        }
        let level = self.open_part_path().and_then(|p| self.document().resolve_container(&p).ok());
        let (Some(r), Some((_, _, at))) = (self.scene.recipe(), level) else { return Vec::new() };
        if !r.blanks.iter().chain(&r.tools).any(|b| b.linked) {
            return Vec::new();
        }
        let projector = self.camera.projector(self.size);
        let seen = |points: &mut dyn Iterator<Item = DVec3>| -> Vec<DVec2> {
            points.filter_map(|p| projector.project(at.transform_point3(p))).collect()
        };
        let blanks = r.blanks.iter().filter_map(|b| self.level_bounds(b)).fold(None, |all, b| Some(union(all, b)));
        // What the part shows: its bodies' boxes, those sticking out of it too.
        let all: Vec<DVec2> = r
            .blanks
            .iter()
            .chain(&r.tools)
            .filter_map(|b| self.level_bounds(b))
            .flat_map(|(lo, hi)| seen(&mut box_corners(lo, hi).into_iter()))
            .collect();
        let outline = hull(all);
        let (lo, hi) = self.free_area().unwrap_or((DVec2::ZERO, self.size));
        let (lo, hi) = (lo + side, hi - side);
        let mut tags: Vec<BodyTag> = Vec::new();
        for (k, b) in r.blanks.iter().map(|b| (0, b)).chain(r.tools.iter().map(|b| (1, b))).filter(|(_, b)| b.linked) {
            let Some(bounds) = self.level_bounds(b) else { continue };
            let (points, about) = match k {
                0 => (self.edge_middles(b), bounds),
                _ => {
                    let taken = within(bounds, blanks);
                    (vec![(taken.0 + taken.1) / 2.0], taken)
                }
            };
            if extent(&seen(&mut box_corners(about.0, about.1).into_iter())) < SEEN {
                continue;
            }
            let held = |p: DVec2| p.cmpge(lo).all() && p.cmple(hi).all();
            let free = |p: DVec2| tags.iter().all(|t| (t.at - p).abs().max_element() >= side + 4.0);
            // The point of the model, seen in the view.
            let shown = |point: DVec3| {
                let p = projector.project(at.transform_point3(point))?;
                (p.cmpge(DVec2::ZERO).all() && p.cmple(self.size).all()).then_some(p)
            };
            // The tag of `point` leaving by `way`, and what it costs: `None` without room for it.
            let leave = |point: DVec3, way: DVec2| {
                let to = shown(point)?;
                let out = exit(&outline, to, way).unwrap_or(0.0).max(0.0) + OFF + side / 2.0;
                // Farther along its line when another is there.
                let at = (0..4).map(|n| to + way * (out + (side + 6.0) * f64::from(n))).find(|p| held(*p) && free(*p))?;
                let cost = at.distance(to) + AGAINST * (1.0 - way.dot(RATHER[k].normalize())) / 2.0;
                Some((BodyTag { body: b.body, at, to, point, way }, cost))
            };
            let ways = || (0..WAYS).map(|n| DVec2::from_angle(std::f64::consts::TAU * n as f64 / WAYS as f64));
            let best = points.iter().flat_map(|p| ways().filter_map(|w| leave(*p, w))).min_by(|a, b| a.1.total_cmp(&b.1));
            // Still a point of it: the body may have changed.
            let kept = last.iter().find(|t| t.body == b.body && points.contains(&t.point)).and_then(|t| leave(t.point, t.way));
            let tag = match (kept, best) {
                (Some(kept), Some(best)) if kept.1 <= best.1 * 1.6 + 40.0 => Some(kept.0),
                (_, best) => best.map(|b| b.0),
            };
            // The part fills the view: on it, near what it is about.
            let within_view = || {
                let (point, to) = points.iter().find_map(|p| Some((*p, shown(*p).filter(|p| held(*p))?)))?;
                let at = (1..8).map(|n| to + RATHER[k] * (OFF + side) * f64::from(n)).find(|p| held(*p) && free(*p))?;
                Some(BodyTag { body: b.body, at, to, point, way: RATHER[k] })
            };
            tags.extend(tag.or_else(within_view));
        }
        tags
    }

    /// The box of a body shown, in the axes of the level open.
    fn level_bounds(&self, b: &RecipeTool) -> Option<Bounds> {
        let mesh = self.scene.definition_mesh(b.key)?;
        mesh.parts.iter().filter_map(|p| placed_bounds(&b.placement, p)).fold(None, |all, b| Some(union(all, b)))
    }

    /// The middles of its longest edges, the longest first, in the axes of the level open.
    fn edge_middles(&self, b: &RecipeTool) -> Vec<DVec3> {
        let parts = self.scene.definition_mesh(b.key).map_or(&[][..], |d| &d.parts);
        let lines = parts.iter().flat_map(|p| p.mesh.edges.iter().map(|e| e.iter().map(|q| p.mesh.point(q)).collect::<Vec<_>>()));
        let mut middles: Vec<(f64, DVec3)> = lines.filter_map(|l| middle(&l)).collect();
        middles.sort_by(|a, b| b.0.total_cmp(&a.0));
        middles.truncate(EDGES);
        middles.into_iter().map(|(_, p)| b.placement.transform_point3(p)).collect()
    }
}

/// What of a box lies in the blanks'; itself when it is out of them.
fn within((lo, hi): Bounds, blanks: Option<Bounds>) -> Bounds {
    match blanks.map(|(l, h)| (lo.max(l), hi.min(h))) {
        Some((l, h)) if l.cmple(h).all() => (l, h),
        _ => (lo, hi),
    }
}

/// The convex outline of `points`, in order (Andrew's monotone chain).
fn hull(mut points: Vec<DVec2>) -> Vec<DVec2> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    points.dedup();
    if points.len() < 3 {
        return points;
    }
    let half = |points: &mut dyn Iterator<Item = &DVec2>| {
        let mut out: Vec<DVec2> = Vec::new();
        for &p in points {
            while let [.., a, b] = out[..]
                && (b - a).perp_dot(p - a) <= 0.0
            {
                out.pop();
            }
            out.push(p);
        }
        out.pop();
        out
    };
    let mut out = half(&mut points.iter());
    out.extend(half(&mut points.iter().rev()));
    out
}

/// How far from `from` along `way` the outline is left; `None` when the line misses it.
fn exit(outline: &[DVec2], from: DVec2, way: DVec2) -> Option<f64> {
    let next = outline.iter().cycle().skip(1);
    let crossings = outline.iter().zip(next).filter_map(|(&a, &b)| {
        let side = b - a;
        let d = way.perp_dot(side);
        if d.abs() < 1e-9 {
            return None;
        }
        let (t, u) = ((a - from).perp_dot(side) / d, (a - from).perp_dot(way) / d);
        (-1e-6..=1.0 + 1e-6).contains(&u).then_some(t)
    });
    crossings.reduce(f64::max)
}

/// The length of a line of points and the point halfway along it.
fn middle(line: &[DVec3]) -> Option<(f64, DVec3)> {
    let length: f64 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut left = length / 2.0;
    for w in line.windows(2) {
        let d = w[0].distance(w[1]);
        if d > 0.0 && left <= d {
            return Some((length, w[0].lerp(w[1], left / d)));
        }
        left -= d;
    }
    None
}

/// The longer side of the box around `points`.
fn extent(points: &[DVec2]) -> f64 {
    let (lo, hi) = points.iter().fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(l, h), p| (l.min(*p), h.max(*p)));
    if points.is_empty() { 0.0 } else { (hi - lo).max_element() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> Vec<DVec2> {
        hull([(0.0, 0.0), (100.0, 0.0), (50.0, 50.0), (100.0, 100.0), (0.0, 100.0)].map(DVec2::from).to_vec())
    }

    #[test]
    fn an_outline_drops_what_lies_inside_and_is_left_at_its_edge() {
        let s = square();
        assert_eq!(s.len(), 4);
        assert_eq!(exit(&s, DVec2::splat(50.0), DVec2::X), Some(50.0));
        assert_eq!(exit(&s, DVec2::new(50.0, 200.0), DVec2::X), None);
    }

    #[test]
    fn an_edge_is_pointed_at_halfway_along_it() {
        let bent = [DVec3::ZERO, DVec3::X * 10.0, DVec3::new(10.0, 30.0, 0.0)];
        assert_eq!(middle(&bent), Some((40.0, DVec3::new(10.0, 10.0, 0.0))));
        assert_eq!(middle(&[DVec3::ZERO]), None);
    }

    #[test]
    fn what_a_tool_takes_is_its_box_in_the_blanks() {
        let shelf = (DVec3::new(-10.0, 0.0, 0.0), DVec3::new(700.0, 300.0, 18.0));
        let panel = (DVec3::new(-10.0, -100.0, -200.0), DVec3::new(8.0, 400.0, 200.0));
        assert_eq!(within(shelf, Some(panel)), (DVec3::new(-10.0, 0.0, 0.0), DVec3::new(8.0, 300.0, 18.0)));
        assert_eq!(within(shelf, None), shelf);
    }
}
