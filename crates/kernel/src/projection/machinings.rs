//! The machinings read on a solid's levels (docs/model/projection.md#machinings).

use glam::DVec2;
use solidcore_record::{Loop2, Region2, Seg2, Vec2};

use super::flat::side;
use super::read::LEVEL;
use super::tiling::{Cover, Tiling, area, polygons, slack};
use super::{Bore, Machining, MachiningKind, ToolSource};
use crate::Result;
use crate::clip::{self, Fill, Paths};
use crate::profile::{self, Corner, Side};

/// A machining body along the view: its footprint and its levels.
pub(super) struct Tool {
    pub rank: u32,
    pub top: f64,
    pub bottom: f64,
    pub footprint: Vec<Region2>,
}

/// How deep a tile is.
#[derive(Clone, Copy)]
pub(super) struct Depth {
    /// Its shallowest point's.
    pub from: f64,
    /// Is it all at that depth? A slope is not: never a machining's floor, but part of the place
    /// cleared above it.
    pub floor: bool,
}

/// The machinings of the tiles `tiling`, each at its depth; none when a border does not close.
/// `bodies` gives the machining bodies, asked for only if a machining is open.
pub(super) fn machinings(
    tiling: &Tiling,
    depths: &[Depth],
    thickness: f64,
    top: f64,
    overflow: Option<f64>,
    bodies: impl Fn() -> Result<Vec<Tool>>,
) -> Result<Option<Vec<Machining>>> {
    let mut each: Vec<f64> = depths.iter().filter(|d| d.floor && d.from > LEVEL).map(|d| d.from).collect();
    each.sort_by(f64::total_cmp);
    each.dedup_by(|b, a| *b - *a <= LEVEL);
    let Some(filled) = tiling.cover(&vec![true; tiling.regions]) else { return Ok(None) };
    let filled = polygons(filled.iter().map(|c| &c.region));
    let mut tools: Option<Vec<Tool>> = None;
    let mut out = Vec::new();
    for depth in each {
        // What is cleared at this depth, whatever is deeper; each place in it with a floor of its
        // own there (the others are a deeper machining's).
        let deep: Vec<bool> = depths.iter().map(|d| d.from >= depth - LEVEL).collect();
        let mut joined = tiling.joined(&deep);
        let mut places: Vec<usize> =
            (0..depths.len()).filter(|&i| deep[i] && depths[i].floor && depths[i].from <= depth + LEVEL).map(|i| joined.find(i)).collect();
        places.sort_unstable();
        places.dedup();
        for place in places {
            let among: Vec<bool> = (0..depths.len()).map(|i| deep[i] && joined.find(i) == place).collect();
            let Some(cover) = tiling.cover(&among) else { return Ok(None) };
            for cover in cover {
                let open = cover.open.iter().any(|o| *o);
                if open && tools.is_none() {
                    tools = Some(bodies()?);
                }
                let through = depth >= thickness - LEVEL;
                let (kind, tool, source) = made(&cover, open, &filled, top - depth, top, tools.as_deref().unwrap_or(&[]), overflow);
                out.push(Machining { kind, depth, through, open, trace: cover.region, tool, source });
            }
        }
    }
    Ok(Some(out))
}

/// What cut this place: its kind, what its tool runs over and where that comes from.
fn made(
    cover: &Cover,
    open: bool,
    filled: &Paths,
    floor: f64,
    top: f64,
    tools: &[Tool],
    overflow: Option<f64>,
) -> (MachiningKind, Vec<Region2>, ToolSource) {
    let trace = std::slice::from_ref(&cover.region);
    if !open {
        return match bores(cover, filled, false) {
            Some(b) => (MachiningKind::Bores(b.clone()), b.iter().map(disc).collect(), ToolSource::Trace),
            None => (MachiningKind::Pocket, trace.to_vec(), ToolSource::Trace),
        };
    }
    let seen = polygons(trace);
    // The bodies reaching both the top and this floor, over this place.
    let theirs: Vec<&Tool> = tools
        .iter()
        .filter(|t| t.top >= top - LEVEL && t.bottom <= floor + LEVEL)
        .filter(|t| area(&clip::intersection(Fill::NonZero, &polygons(&t.footprint), &seen)) > slack(&seen))
        .collect();
    if !theirs.is_empty() {
        let regions: Vec<Region2> = theirs.iter().flat_map(|t| t.footprint.clone()).collect();
        let footprint = polygons(&regions);
        // Drawn flush with the edge, they tell nothing of what the tool runs over.
        let past = area(&clip::difference(Fill::NonZero, &footprint, filled)) > slack(&seen);
        if past && alike(&clip::intersection(Fill::NonZero, &footprint, filled), &seen) {
            let source = ToolSource::Bodies(theirs.iter().map(|t| t.rank).collect());
            let each: Option<Vec<Vec<Bore>>> =
                regions.iter().map(|r| bores(&Cover { region: r.clone(), open: vec![false; r.outer.segs.len()] }, filled, true)).collect();
            return match each {
                Some(b) => {
                    let b: Vec<Bore> = b.into_iter().flatten().collect();
                    (MachiningKind::Bores(b.clone()), b.iter().map(disc).collect(), source)
                }
                None => (MachiningKind::Pocket, regions, source),
            };
        }
    }
    if let Some(b) = bores(cover, filled, true) {
        return (MachiningKind::Bores(b.clone()), b.iter().map(disc).collect(), ToolSource::Arcs);
    }
    let Some(by) = overflow.filter(|d| *d > 0.0) else {
        return (MachiningKind::Pocket, trace.to_vec(), ToolSource::Trace);
    };
    match carried_on(cover, by).filter(|t| spares(t, &seen, filled)) {
        Some(t) => (MachiningKind::Pocket, vec![t], ToolSource::Walls),
        None => (MachiningKind::Pocket, trace.to_vec(), ToolSource::Refused),
    }
}

/// Do two sets of polygons cover the same, but for their facets?
fn alike(a: &Paths, b: &Paths) -> bool {
    let differ = area(&clip::difference(Fill::NonZero, a, b)) + area(&clip::difference(Fill::NonZero, b, a));
    differ < slack(a).min(slack(b))
}

/// Does the tool run over nothing of the part (`filled`) but the place already cleared?
fn spares(tool: &Region2, cleared: &Paths, filled: &Paths) -> bool {
    let tool = polygons([tool]);
    let past = clip::difference(Fill::NonZero, &tool, cleared);
    area(&clip::intersection(Fill::NonZero, &past, filled)) < slack(cleared)
}

fn disc(b: &Bore) -> Region2 {
    Region2 { outer: Loop2::circle(Vec2 { x: b.centre.x, y: b.centre.y }, b.radius), holes: vec![] }
}

/// The bores a place is made of: the circles the arcs of its walls lie on, when their discs
/// cover it exactly, `filled` cutting them.
fn bores(cover: &Cover, filled: &Paths, over: bool) -> Option<Vec<Bore>> {
    if !cover.region.holes.is_empty() {
        return None;
    }
    let mut out: Vec<Bore> = Vec::new();
    for (s, open) in cover.region.outer.segs.iter().zip(&cover.open) {
        if *open {
            continue;
        }
        let Seg2::Arc { center, radius, sweep, .. } = *s else { return None };
        // A wall bulging into the place is no bore's.
        if sweep <= 0.0 {
            return None;
        }
        let centre = DVec2::new(center.x, center.y);
        if !out.iter().any(|b| b.centre.distance(centre) <= LEVEL && (b.radius - radius).abs() <= LEVEL) {
            out.push(Bore { centre, radius, over: false });
        }
    }
    if out.is_empty() {
        return None;
    }
    // One circle all round: nothing to compare.
    let round = cover.region.outer.segs.len() == 1 && !cover.open[0];
    if !round {
        let discs: Vec<Region2> = out.iter().map(disc).collect();
        let mut discs = clip::union(Fill::NonZero, &polygons(&discs));
        if cover.open.iter().any(|o| *o) {
            discs = clip::intersection(Fill::NonZero, &discs, filled);
        }
        if !alike(&discs, &polygons([&cover.region])) {
            return None;
        }
    }
    if over {
        for b in &mut out {
            let d = polygons([&disc(b)]);
            b.over = area(&clip::difference(Fill::NonZero, &d, filled)) > slack(&d);
        }
    }
    Some(out)
}

/// The place with its open sides moved out by `by`, its walls carried on to them; none when they
/// no longer meet, or for a border neither straight nor circular.
fn carried_on(cover: &Cover, by: f64) -> Option<Region2> {
    let sides: Vec<Side> = cover.region.outer.segs.iter().map(side).collect::<Option<_>>()?;
    // A whole circle, open all round.
    if let [Side::Arc { c, r, .. }] = sides[..] {
        let outer = Loop2::circle(Vec2 { x: c.x, y: c.y }, r + by);
        return Some(Region2 { outer, holes: cover.region.holes.clone() });
    }
    let corners: Vec<Corner> = sides
        .iter()
        .map(|s| match *s {
            Side::Line { a, .. } => Corner::new(a),
            Side::Arc { a, sweep, .. } => Corner::arc(a, profile::bulge_of(sweep)),
        })
        .collect();
    let by: Vec<f64> = cover.open.iter().map(|o| if *o { by } else { 0.0 }).collect();
    let moved = profile::offset_sides(&corners, &by).ok()?;
    let segs = profile::sides(&moved)
        .into_iter()
        .map(|s| match s {
            Side::Line { a, b } => Seg2::Line { a: Vec2 { x: a.x, y: a.y }, b: Vec2 { x: b.x, y: b.y } },
            Side::Arc { c, r, start, sweep, .. } => Seg2::Arc { center: Vec2 { x: c.x, y: c.y }, radius: r, start, sweep },
        })
        .collect();
    Some(Region2 { outer: Loop2 { segs }, holes: cover.region.holes.clone() })
}
