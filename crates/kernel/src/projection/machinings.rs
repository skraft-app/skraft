//! The machinings read on a solid's levels (docs/model/projection.md#machinings).

use std::f64::consts::TAU;

use glam::DVec2;
use solidcore_record::{Loop2, Region2, Seg2, Vec2};

use super::flat::side;
use super::read::LEVEL;
use super::tiling::{Cover, Tiling, area, covers, polygons, slack};
use super::{Bore, Cut, Machining, ToolSource};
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
/// `bodies` gives the machining bodies, asked for only if a machining is no lone bore.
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
                let bores = bores(&cover, &filled, open);
                // One round hole within the part: no body tells more.
                let known = !open && bores.as_ref().is_some_and(|b| b.len() == 1);
                if !known && tools.is_none() {
                    tools = Some(bodies()?);
                }
                let through = depth >= thickness - LEVEL;
                let place = Place { cover: &cover, open, bores, through, floor: top - depth, top };
                let cuts = place.cuts(&filled, if known { &[] } else { tools.as_deref().unwrap_or(&[]) }, overflow);
                out.push(Machining { depth, through, open, trace: cover.region, cuts });
            }
        }
    }
    Ok(Some(out))
}

/// How far off a side the part is looked for (mm): more than the facets of its curves are.
const EDGE: f64 = 0.05;

/// A place cleared to one depth.
struct Place<'a> {
    cover: &'a Cover,
    open: bool,
    /// The bores its walls tell, when it is made of them alone.
    bores: Option<Vec<Bore>>,
    through: bool,
    floor: f64,
    top: f64,
}

impl Place<'_> {
    /// What clears it: one cut for each body drawn, one alone when none tells: what was drawn in
    /// one piece stays so.
    fn cuts(&self, filled: &Paths, tools: &[Tool], overflow: Option<f64>) -> Vec<Cut> {
        if let Some(theirs) = self.bodies(filled, tools, overflow) {
            return theirs;
        }
        let source = if self.open { ToolSource::Arcs } else { ToolSource::Trace };
        match self.bores.as_deref() {
            Some([b]) => return vec![Cut { region: disc(b), bore: Some(*b), source }],
            Some(several) if self.open => {
                if let Some(region) = joined(several) {
                    return vec![Cut { region, bore: None, source }];
                }
            }
            _ => {}
        }
        let (region, source) = self.moved_out(self.cover, filled, overflow, ToolSource::Trace);
        vec![Cut { region, bore: None, source }]
    }

    /// As the machining bodies cut it, when they cover it exactly: each its own footprint.
    fn bodies(&self, filled: &Paths, tools: &[Tool], overflow: Option<f64>) -> Option<Vec<Cut>> {
        let seen = polygons([&self.cover.region]);
        // Those reaching both the top and this floor, over this place.
        let theirs: Vec<&Tool> = tools
            .iter()
            .filter(|t| t.top >= self.top - LEVEL && t.bottom <= self.floor + LEVEL)
            .filter(|t| area(&clip::intersection(Fill::NonZero, &polygons(&t.footprint), &seen)) > slack(&seen))
            .collect();
        let footprint = polygons(theirs.iter().flat_map(|t| &t.footprint));
        if !alike(&clip::intersection(Fill::NonZero, &footprint, filled), &seen) {
            return None;
        }
        // The deeper ones are a deeper machining's.
        let own = theirs.into_iter().filter(|t| self.through || t.bottom >= self.floor - LEVEL);
        let cuts: Vec<Cut> = own.flat_map(|t| t.footprint.iter().map(|r| self.body(t.rank, r, filled, overflow))).collect();
        (!cuts.is_empty()).then_some(cuts)
    }

    /// What the body `rank` clears, of footprint `region`: as drawn past the edge; flush with it,
    /// it tells nothing of what the tool runs over there, which is computed.
    fn body(&self, rank: u32, region: &Region2, filled: &Paths, overflow: Option<f64>) -> Cut {
        let mut cover = Cover { region: region.clone(), open: vec![false; region.outer.segs.len()] };
        let drawn = ToolSource::Body(rank);
        if let Some([bore]) = bores(&cover, filled, true).as_deref() {
            return Cut { region: region.clone(), bore: Some(*bore), source: drawn };
        }
        let whole = polygons([region]);
        if self.open && area(&clip::difference(Fill::NonZero, &whole, filled)) <= slack(&whole) {
            cover.open = region.outer.segs.iter().map(|s| along_edge(s, filled)).collect();
        }
        let (region, source) = self.moved_out(&cover, filled, overflow, drawn);
        Cut { region, bore: None, source }
    }

    /// The region of `cover` with its open sides moved out by `overflow`, and where it comes from:
    /// `drawn` when there is nothing to move.
    fn moved_out(&self, cover: &Cover, filled: &Paths, overflow: Option<f64>, drawn: ToolSource) -> (Region2, ToolSource) {
        let Some(by) = overflow.filter(|d| *d > 0.0 && cover.open.contains(&true)) else {
            return (cover.region.clone(), drawn);
        };
        match carried_on(cover, by).filter(|t| spares(t, &polygons([&self.cover.region]), filled)) {
            Some(t) => (t, ToolSource::Walls),
            None => (cover.region.clone(), ToolSource::Refused),
        }
    }
}

/// Does the side `s` of a region, its inside on the left, run along the edge of `filled`: nothing
/// of it on its right?
fn along_edge(s: &Seg2, filled: &Paths) -> bool {
    let Some(s) = side(s) else { return false };
    [0.1, 0.3, 0.5, 0.7, 0.9].into_iter().all(|t| {
        let ahead = (s.at(t + 1e-3) - s.at(t - 1e-3)).normalize_or_zero();
        !covers(filled, s.at(t) - ahead.perp() * EDGE)
    })
}

/// What overlapping bores clear together, in one contour of exact arcs; none when it does not
/// close (two that only touch).
fn joined(bores: &[Bore]) -> Option<Region2> {
    let mut arcs: Vec<(Seg2, DVec2, DVec2)> = Vec::new();
    for (i, b) in bores.iter().enumerate() {
        let others = || bores.iter().enumerate().filter(move |(j, _)| *j != i).map(|(_, o)| o);
        // Where the other circles cross it, as angles.
        let mut cuts: Vec<f64> = Vec::new();
        for o in others() {
            let (to, d) = (o.centre - b.centre, o.centre.distance(b.centre));
            let cos = (d * d + b.radius * b.radius - o.radius * o.radius) / (2.0 * d * b.radius);
            if cos.abs() < 1.0 {
                cuts.extend([-cos.acos(), cos.acos()].map(|a| (to.to_angle() + a).rem_euclid(TAU)));
            }
        }
        cuts.sort_by(f64::total_cmp);
        for (k, &start) in cuts.iter().enumerate() {
            let end = cuts.get(k + 1).copied().unwrap_or(cuts[0] + TAU);
            let at = |a: f64| b.centre + DVec2::from_angle(a) * b.radius;
            if end - start > 1e-9 && others().all(|o| o.centre.distance(at((start + end) / 2.0)) > o.radius) {
                let center = Vec2 { x: b.centre.x, y: b.centre.y };
                arcs.push((Seg2::Arc { center, radius: b.radius, start, sweep: end - start }, at(start), at(end)));
            }
        }
    }
    let mut loops: Vec<Loop2> = Vec::new();
    while let Some((first, from, mut at)) = arcs.pop() {
        let mut segs = vec![first];
        while at.distance(from) > LEVEL {
            let next = arcs.iter().position(|a| a.1.distance(at) <= LEVEL)?;
            let (seg, _, to) = arcs.swap_remove(next);
            segs.push(seg);
            at = to;
        }
        loops.push(Loop2 { segs });
    }
    // The one round all the others, which are the gaps between the bores.
    let wide = |l: &Loop2| area(&polygons([&Region2 { outer: l.clone(), holes: vec![] }]));
    let outer = (0..loops.len()).max_by(|&a, &b| wide(&loops[a]).total_cmp(&wide(&loops[b])))?;
    let outer = loops.swap_remove(outer);
    Some(Region2 { outer, holes: loops })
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
