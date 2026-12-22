//! What of a view a dimension's tool may pick when its style shows no hidden lines (*Rendered*,
//! *Hybrid*): what its visible lines draw (docs/ui/drawing.md#dimensions).

use super::*;
use skraft_model::drawing::dims::Sight;
use skraft_tools::hidden_lines::ViewLines;

/// How near the visible line of an edge a point of it is seen (millimetres of paper): within
/// what a line's width and a mesh's facets leave of it.
pub(super) const SEEN_MM: f64 = 0.2;

/// The B-rep edge a visible line draws: its placed part (an index into the view's) and the
/// edge's index in the part's record; none for a silhouette.
type Source = Option<(u32, u32)>;

/// A view's visible lines on the sheet, each segment with the edge it draws, by cell of a grid:
/// the segments that come within `SEEN_MM` of each. What is seen is told by the edge a line
/// draws, not by where it lies: an edge behind a face running along a visible line, a corner
/// behind it on one, are not seen.
pub(super) struct Visible {
    segments: Vec<(DVec2, DVec2, Source)>,
    lo: DVec2,
    cell: f64,
    side: [usize; 2],
    cells: Vec<Vec<u32>>,
}

/// The most cells along a side.
const MAX_CELLS: usize = 256;

impl Visible {
    /// `lines`' visible ones (edges and silhouettes) drawn, their tangent joins as `tangent`
    /// draws them, as `sight` puts them on the sheet.
    pub(super) fn of(lines: &ViewLines, sight: &Sight, tangent: skraft_model::TangentEdges) -> Visible {
        let mut segments = Vec::new();
        for (i, (line, source)) in lines.visible.iter().zip(&lines.sources).enumerate() {
            if lines.visible_stroke(i, tangent).is_none() {
                continue;
            }
            let source = *source;
            for w in line.windows(2) {
                segments.push((sight.line_point(w[0]), sight.line_point(w[1]), source));
            }
        }
        let (mut lo, mut hi) = (DVec2::splat(f64::MAX), DVec2::splat(f64::MIN));
        for (a, b, _) in &segments {
            lo = lo.min(a.min(*b));
            hi = hi.max(a.max(*b));
        }
        if segments.is_empty() {
            return Visible { segments, lo: DVec2::ZERO, cell: 1.0, side: [0, 0], cells: Vec::new() };
        }
        let (lo, hi) = (lo - DVec2::splat(SEEN_MM), hi + DVec2::splat(SEEN_MM));
        let size = hi - lo;
        let cell = (size.max_element() / MAX_CELLS as f64).max(SEEN_MM);
        let side = [(size.x / cell).ceil().max(1.0) as usize, (size.y / cell).ceil().max(1.0) as usize];
        let mut v = Visible { segments, lo, cell, side, cells: vec![Vec::new(); side[0] * side[1]] };
        for (k, (a, b, _)) in v.segments.iter().enumerate() {
            let (c0, c1) = (v.cell_of(a.min(*b) - DVec2::splat(SEEN_MM)), v.cell_of(a.max(*b) + DVec2::splat(SEEN_MM)));
            for y in c0[1]..=c1[1] {
                for x in c0[0]..=c1[0] {
                    v.cells[y * side[0] + x].push(k as u32);
                }
            }
        }
        v
    }

    fn cell_of(&self, p: DVec2) -> [usize; 2] {
        let c = ((p - self.lo) / self.cell).floor();
        [(c.x.max(0.0) as usize).min(self.side[0] - 1), (c.y.max(0.0) as usize).min(self.side[1] - 1)]
    }

    /// Does a visible line of an edge of `edges` pass within `SEEN_MM` of `p`?
    fn drawn_near(&self, p: DVec2, edges: impl Fn(Source) -> bool) -> bool {
        let inside = !self.cells.is_empty()
            && p.cmpge(self.lo).all()
            && p.cmplt(self.lo + DVec2::new(self.side[0] as f64, self.side[1] as f64) * self.cell).all();
        if !inside {
            return false;
        }
        let c = self.cell_of(p);
        self.cells[c[1] * self.side[0] + c[0]].iter().any(|k| {
            let (a, b, source) = self.segments[*k as usize];
            edges(source) && skraft_tools::segment::nearest(p, a, b).1 <= SEEN_MM
        })
    }

    /// Is edge `edge` of placed part `part` seen at `p` on the sheet (its point there)?
    pub(super) fn shows_edge(&self, part: usize, edge: u32, p: DVec2) -> bool {
        self.drawn_near(p, |s| s == Some((part as u32, edge)))
    }

    /// Is an edge of `edges` of placed part `part` seen anywhere: a centre's circle or polygon
    /// shown?
    pub(super) fn shows_any(&self, part: usize, edges: &[u32]) -> bool {
        self.segments.iter().any(|(_, _, s)| s.is_some_and(|(p, e)| p as usize == part && edges.contains(&e)))
    }

    /// Is a silhouette seen at `p` on the sheet (a point of it): a visible one drawn there?
    /// Told by where it lies: a silhouette's line names no face.
    pub(super) fn shows_silhouette(&self, p: DVec2) -> bool {
        self.drawn_near(p, |s| s.is_none())
    }

    /// Is vertex `q` (in the axes of `snaps`' placed part `k`), at `at` on the sheet, seen: one
    /// of its edges seen there?
    pub(super) fn shows_vertex(&self, snaps: &Snaps, k: usize, q: DVec3, at: DVec2) -> bool {
        let edges: Vec<u32> = snaps
            .edges
            .iter()
            .filter(|e| e.0 == k && (e.3.first().is_some_and(|p| p.distance(q) < 1e-6) || e.3.last().is_some_and(|p| p.distance(q) < 1e-6)))
            .map(|e| e.1)
            .collect();
        self.drawn_near(at, |s| s.is_some_and(|(part, edge)| part as usize == k && edges.contains(&edge)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skraft_model::{Direction, Frame};

    #[test]
    fn an_edge_is_seen_where_its_own_visible_line_is() {
        // Edge 3 of part 0 seen along y = 0, edge 4 up x = 100; a silhouette along y = 20.
        let lines = ViewLines {
            visible: vec![
                vec![DVec2::new(0.0, 0.0), DVec2::new(100.0, 0.0)],
                vec![DVec2::new(100.0, 0.0), DVec2::new(100.0, 50.0)],
                vec![DVec2::new(0.0, 20.0), DVec2::new(100.0, 20.0)],
            ],
            hidden: vec![vec![DVec2::new(0.0, 50.0), DVec2::new(100.0, 50.0)]],
            sources: vec![Some((0, 3)), Some((0, 4)), None],
            ..Default::default()
        };
        let v = Visible::of(&lines, &Sight::parallel(Frame::of(Direction::Top)), skraft_model::TangentEdges::default());
        assert!(v.shows_edge(0, 3, DVec2::new(50.0, 0.1)) && v.shows_edge(0, 4, DVec2::new(100.0, 20.0)));
        assert!(!v.shows_edge(0, 5, DVec2::new(50.0, 0.0)), "another edge lying along a visible one");
        assert!(!v.shows_edge(1, 3, DVec2::new(50.0, 0.0)), "another part's");
        assert!(!v.shows_edge(0, 3, DVec2::new(50.0, 1.0)) && !v.shows_edge(0, 3, DVec2::new(-500.0, 0.0)));
        assert!(!v.shows_edge(0, 6, DVec2::new(50.0, 20.0)), "a silhouette draws no edge");
        assert!(v.shows_silhouette(DVec2::new(50.0, 20.1)), "a silhouette, where its line is");
        assert!(!v.shows_silhouette(DVec2::new(50.0, 0.0)) && !v.shows_silhouette(DVec2::new(50.0, 50.0)), "an edge's line, a hidden one");
    }
}
