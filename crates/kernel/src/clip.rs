//! The 2D polygon operations the paneling and the projection make (OpenCutList's Clippy's), by
//! `i_overlay` on a grid of a nanometre (i64): a path is a closed loop, counter-clockwise when
//! positive.

use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::core::solver::{Precision, Solver};
use i_overlay::float::overlay::FloatOverlay;
use i_overlay::mesh::float::outline::offset::OutlineOffset;
use i_overlay::mesh::float::style::{LineJoin, OutlineStyle};

pub type Path = Vec<[f64; 2]>;
pub type Paths = Vec<Path>;
pub use i_overlay::core::fill_rule::FillRule as Fill;

/// The grid: a nanometre.
const SCALE: f64 = 1e6;
/// Corners snap a grid step apart, then sixteen times farther at each pass that still finds
/// crossings. **Why:** hundreds of borders along the same lines, seen askew, cross a step apart all
/// along: at the library's own pace (twice the square), 214 rectangles take minutes.
const SOLVER: Solver = Solver { precision: Precision { start: 0, progression: 8 }, ..Solver::AUTO };

pub fn path(points: impl IntoIterator<Item = (f64, f64)>) -> Path {
    points.into_iter().map(|(x, y)| [x, y]).collect()
}

/// The shapes' loops, outlines counter-clockwise, holes clockwise; none if the input does not
/// fit the grid.
fn execute(rule: OverlayRule, fill: FillRule, subjects: &Paths, clips: &Paths) -> Paths {
    match FloatOverlay::<[f64; 2], i64>::from_subj_and_clip_fixed_scale_custom(subjects, clips, Default::default(), SOLVER, SCALE) {
        Ok(mut overlay) => overlay.overlay(rule, fill).into_iter().flatten().collect(),
        Err(_) => Paths::new(),
    }
}

pub fn union(fill: FillRule, subjects: &Paths) -> Paths {
    execute(OverlayRule::Subject, fill, subjects, &Paths::new())
}

pub fn intersection(fill: FillRule, subjects: &Paths, clips: &Paths) -> Paths {
    execute(OverlayRule::Intersect, fill, subjects, clips)
}

pub fn difference(fill: FillRule, subjects: &Paths, clips: &Paths) -> Paths {
    execute(OverlayRule::Difference, fill, subjects, clips)
}

/// `path`, either way round, grown by `delta`, its corners mitred.
pub fn grow(path: &Path, delta: f64) -> Paths {
    // A clockwise path reads as a hole, which would shrink: the trims come either way round.
    let path: Path = if area(path) < 0.0 { path.iter().rev().copied().collect() } else { path.clone() };
    let style = OutlineStyle::new(delta).line_join(LineJoin::Miter(0.01 * std::f64::consts::PI));
    path.outline(&style).into_iter().flatten().collect()
}

/// The signed area, positive counter-clockwise.
pub fn area(path: &Path) -> f64 {
    let n = path.len();
    (0..n)
        .map(|i| {
            let (a, b) = (path[i], path[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        / 2.0
}

pub fn is_positive(path: &Path) -> bool {
    area(path) >= 0.0
}
