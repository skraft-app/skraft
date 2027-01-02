//! Dimensions on a sheet: picked on a view, placed, drawn.

use super::*;
use skraft_model::drawing::dims;

/// Dimension `dim` as drawn now, its view's box computed afresh (the PDF's).
pub fn dim_shape(e: &Editor, dim: &Dimension, projection: skraft_model::Projection) -> Option<skraft_model::drawing::dims::DimShape> {
    let d = e.document().drawing();
    let r = d.resolve_as(dim.view, projection)?;
    let (lo, hi) = subject_box3(e, &r)?;
    Some(skraft_model::drawing::dims::shape(e.document(), &r, ((lo + hi) / 2.0).truncate(), dim))
}

/// How a view maps its model onto the sheet: its resolution and its box's centre.
pub(super) fn view_map<'a>(
    e: &Editor,
    d: &'a Drawing,
    views: &mut ViewsCache,
    view: Id,
    projection: Projection,
) -> Option<(Resolved<'a>, DVec2)> {
    let r = d.resolve_as(view, projection)?;
    let centre = views.get(e, view, &r).centre()?;
    Some((r, centre))
}

/// An element moved, as it is kept (`dims::settled`).
pub(super) fn settled(e: &Editor, st: &mut SheetState, kind: ElementKind) -> ElementKind {
    let ElementKind::Dimension(dim) = kind else { return kind };
    let d = e.document().drawing();
    let projection = st.projection(d);
    ElementKind::Dimension(match view_map(e, d, &mut st.views, dim.view, projection) {
        Some((r, c)) => dims::settled(e.document(), &r, c, dim),
        None => dim,
    })
}

/// A point of a view's subject on the sheet.
pub(super) fn on_sheet(r: &Resolved<'_>, centre: DVec2, p: DVec3) -> DVec2 {
    dims::Sight::of(r, centre).on_sheet(p)
}

/// The distance from `p` to the polyline `line`, and the point of it there (index of its
/// segment, parameter along it).
fn near_polyline(line: &[DVec2], p: DVec2) -> (f64, usize, f64) {
    let mut best = (f64::MAX, 0, 0.0);
    for (i, w) in line.windows(2).enumerate() {
        let (t, d) = skraft_tools::segment::nearest(p, w[0], w[1]);
        if d < best.0 {
            best = (d, i, t);
        }
    }
    best
}

/// What a dimension's tool picks at `p` (sheet millimetres) within `reach`: a vertex or a
/// centre (a circle's, a regular polygon's) or, none near, a straight edge or a turned face's silhouette (linear; after an edge, one parallel to
/// it, as the view shows them — as the model has them in an oblique view), a vertex or a centre only
/// (run), a vertex or a centre, else any edge or a silhouette (note) or an edge (a
/// circle's seen face on, or a straight one along a cylinder: radius, diameter; a straight
/// one: angle; one of a chamfer: chamfer), a cylinder's silhouette (diameter)
/// of a view right in `list`, what is edited (after a `first` pick: its
/// view's; a dimension stays beside its view, so one in an occurrence is dimensioned once in
/// its composition), `p` in its axes; its view, its anchor, and where it is. In a view whose
/// style shows no hidden lines (*Rendered*, *Hybrid*), only what its visible lines draw
/// (`lines`, asked for when they are not there yet: `waiting` then).
#[allow(clippy::too_many_arguments)]
pub(super) fn pick_at(
    e: &Editor,
    d: &Drawing,
    views: &mut ViewsCache,
    lines: &mut crate::workspaces::drawing::sheet::lines::LinesCache,
    waiting: &mut bool,
    list: &[skraft_model::Element],
    projection: Projection,
    tool: SheetTool,
    p: DVec2,
    reach: f64,
    first: Option<&(Id, skraft_model::Anchor)>,
) -> Option<(Id, skraft_model::Anchor, Vec<DVec2>)> {
    let only = first.map(|f| f.0);
    let ids: Vec<(Id, &View)> = list
        .iter()
        .filter(|el| !el.hidden && only.is_none_or(|o| o == el.id))
        .filter_map(|el| match &el.kind {
            ElementKind::View(v) => Some((el.id, v)),
            _ => None,
        })
        .collect();
    let mut best = Best::default();
    for (id, v) in ids {
        let Some(r) = d.resolve_as(id, projection) else { continue };
        let data = views.get(e, id, &r);
        let snaps = data.snaps(e, &r);
        let Some(centre) = data.centre() else { continue };
        let sight = dims::Sight::of(&r, centre);
        // A run is along the sheet's axes: nothing there in an oblique view.
        if tool == SheetTool::Run && sight.oblique() {
            continue;
        }
        // What it shows: all of its vertices and edges, its hidden ones drawn too; else those
        // its visible lines draw, nothing until they are computed.
        let seen = if v.style.hidden_lines() {
            None
        } else {
            let (got, busy) = lines.get(slot_of(id, v, projection), data.lines.as_ref(), true);
            *waiting |= busy;
            match got.and_then(|l| data.visible(&r, &l, v.tangent_edges)) {
                Some(seen) => Some(seen),
                None => continue,
            }
        };
        // The first pick's straight edge, in the subject's axes: what a second edge runs along.
        let along = first.filter(|_| tool == SheetTool::Linear).and_then(|(_, a)| e.document().find(&r, a)?.line(r.frame.forward));
        let p = d.axes_of(id).inverse().transform_point2(p);
        let pick = ViewPick { e, id, r: &r, data: &data, snaps, sight, seen, along, tool, p, reach };
        // A vertex or a centre first (linear), else an edge, else a turned face's silhouette; a linear
        // dimension's silhouette also beats another silhouette's face of this view.
        let points = matches!(tool, SheetTool::Linear | SheetTool::Run | SheetTool::Note);
        if points {
            pick.points(&mut best);
        }
        if tool != SheetTool::Run && (!points || best.0.is_none()) {
            pick.edges(&mut best);
        }
        let silhouettes = match tool {
            SheetTool::Linear => best.0.as_ref().is_none_or(|b| b.2 == id && b.3.entity == Entity::Face),
            SheetTool::Diameter => true,
            SheetTool::Note => best.0.is_none(),
            _ => false,
        };
        if silhouettes {
            pick.silhouettes(&mut best);
        }
    }
    best.0.map(|(_, _, id, a, m)| {
        let axes = d.axes_of(id);
        (id, a, m.into_iter().map(|q| axes.transform_point2(q)).collect())
    })
}

/// The best pick so far: its distance on the sheet, its depth, its view, its anchor, its mark.
#[derive(Default)]
struct Best(Option<(f64, f64, Id, skraft_model::Anchor, Vec<DVec2>)>);

impl Best {
    /// Would a pick `dist` away on the sheet, `depth` deep, be better? The nearest on the
    /// sheet; of those seen at one place (an iso view's corner in front of the one behind it, a
    /// face view's front and back edges), the nearest the eye.
    fn better(&self, dist: f64, depth: f64) -> bool {
        self.0.as_ref().is_none_or(|b| dist < b.0 - SAME_MM || (dist <= b.0 + SAME_MM && depth < b.1))
    }
}

/// One view's share of a dimension's pick at `p`: what it offers (`snaps`), how it is seen
/// (`sight`; `seen`, its visible lines when it hides some) and, after a straight edge, what a
/// second one runs along (`along`, in the subject's axes).
struct ViewPick<'a> {
    e: &'a Editor,
    id: Id,
    r: &'a Resolved<'a>,
    data: &'a ViewData,
    snaps: &'a Snaps,
    sight: dims::Sight,
    seen: Option<Arc<Visible>>,
    along: Option<(DVec3, DVec3)>,
    tool: SheetTool,
    p: DVec2,
    reach: f64,
}

impl ViewPick<'_> {
    /// The line `(p0, p1)` (subject's axes) parallel to `along` and not on its line, as the view
    /// shows them (the model, oblique); any without `along`.
    fn beside(&self, (p0, p1): (DVec3, DVec3)) -> bool {
        let forward = self.r.frame.forward;
        let flat = |v: DVec3| if self.sight.oblique() { v } else { v - forward * v.dot(forward) };
        self.along.is_none_or(|(a, b)| {
            let (u, v) = (flat(b - a).normalize_or_zero(), flat(p1 - p0).normalize_or_zero());
            u != DVec3::ZERO && u.cross(v).length() < 1e-6 && flat(p0 - a).cross(u).length() > 1e-6
        })
    }

    /// Its vertices, and its circles' and regular polygons' centres (a centre seen while one
    /// of its edges is drawn).
    fn points(&self, best: &mut Best) {
        // Each with the edges of its centre (none: a vertex).
        let note = self.tool == SheetTool::Note;
        let vertices = self.snaps.vertices.iter().map(|&(k, v, q, at)| (k, v, q, at, None));
        let centres = self.snaps.centres.iter().map(|(k, c, q, at, edges)| (*k, *c, *q, *at, Some(edges.as_slice())));
        for (k, index, q, at, edges) in vertices.chain(centres) {
            let dist = at.distance(self.p);
            let depth = self.sight.depth(self.data.placed[k].transform.transform_point3(q));
            let shown = |s: &Arc<Visible>| match edges {
                None => s.shows_vertex(self.snaps, k, q, at),
                Some(edges) => s.shows_any(k, edges),
            };
            if dist <= self.reach && best.better(dist, depth) && self.seen.as_ref().is_none_or(shown) {
                // A note on a circle's centre is on the circle: a hole's tells the hole.
                if note && let Some((edge, on, line)) = edges.and_then(|edges| self.circle_of(k, edges)) {
                    let Some(anchor) = self.e.document().anchor(&self.data.placed[k], Entity::Edge, edge, on) else { continue };
                    best.0 = Some((dist, depth, self.id, anchor, line));
                    continue;
                }
                let entity = if edges.is_some() { Entity::Centre } else { Entity::Vertex };
                let Some(anchor) = self.e.document().anchor(&self.data.placed[k], entity, index, q) else { continue };
                best.0 = Some((dist, depth, self.id, anchor, vec![at]));
            }
        }
    }

    /// The first circle of part `k`'s `edges`: its index, a point of it, its line on the sheet.
    fn circle_of(&self, k: usize, edges: &[u32]) -> Option<(u32, DVec3, Vec<DVec2>)> {
        use skraft_model::kernel::topo::EdgeShape;
        self.snaps.edges.iter().find_map(|(j, i, shape, _, line)| match shape {
            EdgeShape::Circle { a, .. } if *j == k && edges.contains(i) => Some((*i, *a, line.clone())),
            _ => None,
        })
    }

    /// Its edges the tool takes.
    fn edges(&self, best: &mut Best) {
        use skraft_model::kernel::topo::EdgeShape;
        for (k, i, shape, local, line) in &self.snaps.edges {
            let place = self.data.placed[*k].transform;
            let (dist, seg, t) = near_polyline(line, self.p);
            let at = local[seg].lerp(local[(seg + 1).min(local.len() - 1)], t);
            let depth = self.sight.depth(place.transform_point3(at));
            if dist > self.reach || !best.better(dist, depth) {
                continue;
            }
            // Seen there: its own visible line (an arc's point taken on it, not on its
            // samples' chord).
            if let Some(s) = &self.seen {
                let on = match shape {
                    EdgeShape::Circle { centre, normal, radius, .. } => {
                        let v = at - *centre;
                        *centre + (v - *normal * v.dot(*normal)).normalize_or_zero() * *radius
                    }
                    _ => at,
                };
                if !s.shows_edge(*k, *i, self.sight.on_sheet(place.transform_point3(on))) {
                    continue;
                }
            }
            // The part's shape, read only for the edges near (its cylinders, its chamfers).
            let part = || self.e.document().part(self.data.placed[*k].part).ok().map(|p| p.shape());
            let fits = match shape {
                _ if self.tool == SheetTool::Note => {
                    line.first().zip(line.last()).is_some_and(|(s, t)| line.len() > 2 || s.distance(*t) > SAME_MM)
                }
                // Its normal in the subject's axes: not seen edge on.
                EdgeShape::Circle { .. } => {
                    let takes = match self.tool {
                        SheetTool::Radius | SheetTool::Diameter => true,
                        SheetTool::Rise => part().is_some_and(|s| s.edge_arc(*i).is_some()),
                        _ => false,
                    };
                    takes && !dims::edge_on(&self.r.frame, &shape.placed(&place))
                }
                EdgeShape::Line { a, b } => match self.tool {
                    SheetTool::Angle => true,
                    SheetTool::Linear => self.beside((place.transform_point3(*a), place.transform_point3(*b))),
                    // Not end on.
                    SheetTool::Radius | SheetTool::Diameter => {
                        line.first().zip(line.last()).is_some_and(|(s, t)| s.distance(*t) > SAME_MM)
                            && part().is_some_and(|s| s.edge_cylinder(*i).is_some())
                    }
                    SheetTool::Chamfer => part().is_some_and(|s| s.edge_chamfer(*i).is_some()),
                    _ => false,
                },
                EdgeShape::Other { .. } => false,
            };
            if fits {
                let Some(anchor) = self.e.document().anchor(&self.data.placed[*k], Entity::Edge, *i, at) else { continue };
                best.0 = Some((dist, depth, self.id, anchor, line.clone()));
            }
        }
    }

    /// Its turned faces' silhouettes: straight lines (linear), a cylinder's (diameter).
    fn silhouettes(&self, best: &mut Best) {
        for (k, f, (a, b), ends, slope) in &self.snaps.silhouettes {
            if self.tool == SheetTool::Diameter && slope.abs() > 1e-12 {
                continue;
            }
            let place = self.data.placed[*k].transform;
            let (t, dist) = skraft_tools::segment::nearest(self.p, ends[0], ends[1]);
            let at = a.lerp(*b, t);
            let depth = self.sight.depth(place.transform_point3(at));
            if dist > self.reach || !best.better(dist, depth) {
                continue;
            }
            if self.tool == SheetTool::Linear && !self.beside((place.transform_point3(*a), place.transform_point3(*b))) {
                continue;
            }
            if self.seen.as_ref().is_some_and(|s| !s.shows_silhouette(ends[0].lerp(ends[1], t))) {
                continue;
            }
            let Some(anchor) = self.e.document().anchor(&self.data.placed[*k], Entity::Face, *f, at) else { continue };
            best.0 = Some((dist, depth, self.id, anchor, ends.to_vec()));
        }
    }
}

/// How near on the sheet two snaps are seen at one place (millimetres of paper).
const SAME_MM: f64 = 1e-3;

/// Where a pick made is on the sheet, as the model is now: a vertex's point, a straight edge's
/// or a silhouette's ends.
pub(super) fn pick_mark(
    e: &Editor,
    d: &Drawing,
    views: &mut ViewsCache,
    projection: Projection,
    pick: &(Id, skraft_model::Anchor),
) -> Option<Vec<DVec2>> {
    let axes = d.axes_of(pick.0);
    Some(mark_in_view(e, d, views, projection, pick)?.into_iter().map(|q| axes.transform_point2(q)).collect())
}

/// [`pick_mark`] in its view's axes.
fn mark_in_view(
    e: &Editor,
    d: &Drawing,
    views: &mut ViewsCache,
    projection: Projection,
    (view, anchor): &(Id, skraft_model::Anchor),
) -> Option<Vec<DVec2>> {
    let (r, centre) = view_map(e, d, views, *view, projection)?;
    let found = e.document().find(&r, anchor)?;
    Some(match found.line(r.frame.forward) {
        Some((a, b)) => vec![on_sheet(&r, centre, a), on_sheet(&r, centre, b)],
        None => vec![on_sheet(&r, centre, found.point())],
    })
}

/// The dimension the picks and the pointer at `p` (in their view's container's axes) make (none while it needs more picks); a run along
/// `settled` when there is one.
#[allow(clippy::too_many_arguments)]
pub(super) fn dimension_of(
    e: &Editor,
    d: &Drawing,
    views: &mut ViewsCache,
    tool: SheetTool,
    picks: &[(Id, skraft_model::Anchor)],
    settled: Option<Orient>,
    p: DVec2,
    projection: Projection,
) -> Option<Dimension> {
    let (view, _) = picks.first()?;
    let (r, centre) = view_map(e, d, views, *view, projection)?;
    let p = d.axes_of(*view).inverse().transform_point2(p);
    let found = |a: &skraft_model::Anchor| e.document().find(&r, a);
    let kind = match (tool, picks) {
        (SheetTool::Linear, [(_, a), (_, b)]) => {
            let sight = dims::Sight::of(&r, centre);
            let ends = dims::linear_ends(&sight, Some(found(a)?), Some(found(b)?), a.at, b.at);
            // To an edge: across it, aligned; else by the pointer.
            let (orient, offset, across) = if a.entity == Entity::Edge || b.entity == Entity::Edge {
                dims::linear_offset(&sight, Orient::Aligned, ends.a, ends.b, p)
            } else {
                dims::linear_place(&sight, ends.a, ends.b, p)
            };
            DimKind::Linear { a: a.clone(), b: b.clone(), orient, offset, across, diameter: false }
        }
        // A cylinder's silhouette: its diameter, a linear dimension across to the other one.
        (SheetTool::Diameter, [(_, a)]) if a.entity == Entity::Face => {
            let b = e.document().silhouette_across(&r, a, r.frame.forward)?;
            let sight = dims::Sight::of(&r, centre);
            let ends = dims::linear_ends(&sight, Some(found(a)?), Some(found(&b)?), a.at, b.at);
            let (orient, offset, across) = dims::linear_offset(&sight, Orient::Aligned, ends.a, ends.b, p);
            DimKind::Linear { a: a.clone(), b, orient, offset, across, diameter: true }
        }
        (SheetTool::Radius | SheetTool::Diameter, [(_, edge)]) => {
            // A circle's centre, or a cylinder's edge where it was picked.
            let c = match found(edge)? {
                Found::Edge(skraft_model::kernel::topo::EdgeShape::Line { .. }) => e.document().find_cylinder(&r, edge)?.1,
                found => found.point(),
            };
            DimKind::Radius { edge: edge.clone(), diameter: tool == SheetTool::Diameter, at: p - on_sheet(&r, centre, c) }
        }
        (SheetTool::Run, [(_, from), points @ ..]) if !points.is_empty() => {
            let at = |a: &skraft_model::Anchor| found(a).map(|x| x.point());
            let through: Vec<DVec3> = points.iter().filter_map(|(_, a)| at(a)).collect();
            let (orient, offset) = dims::run_place(&dims::Sight::of(&r, centre), at(from)?, &through, settled, p);
            DimKind::Run { from: from.clone(), points: points.iter().map(|(_, a)| a.clone()).collect(), orient, offset, steps: false }
        }
        (SheetTool::Note, [(_, on)]) => {
            // What the machining there is; elsewhere a text to write.
            let note = |text| Dimension::new(*view, DimKind::Note { on: on.clone(), at: DVec2::ZERO, text });
            let told = |dim: &Dimension| dims::shape(e.document(), &r, centre, dim);
            let mut dim = note(None);
            let mut shape = told(&dim);
            if shape.orphan {
                dim = note(Some(t!("drawing.text_default")));
                shape = told(&dim);
            }
            // Its text's middle is at what it is on.
            if let DimKind::Note { at, .. } = &mut dim.kind {
                *at = p - shape.grip;
            }
            return Some(dim);
        }
        (SheetTool::Rise, [(_, edge)]) => {
            let rise = e.document().find_rise(&r, edge)?;
            let (orient, offset) = dims::rise_place(&dims::Sight::of(&r, centre), &rise, p);
            DimKind::Rise { edge: edge.clone(), orient, offset }
        }
        (SheetTool::Chamfer, [(_, edge)]) => {
            let (_, q) = e.document().find_chamfer(&r, edge)?;
            DimKind::Chamfer { edge: edge.clone(), at: p - on_sheet(&r, centre, q) }
        }
        (SheetTool::Angle, [(_, a), (_, b)]) => {
            let line = |x: &skraft_model::Anchor| match found(x)? {
                Found::Edge(skraft_model::kernel::topo::EdgeShape::Line { a, b }) => {
                    Some((on_sheet(&r, centre, a), on_sheet(&r, centre, b)))
                }
                _ => None,
            };
            let ((p1, q1), (p2, q2)) = (line(a)?, line(b)?);
            let (d1, d2) = ((q1 - p1).normalize_or(DVec2::X), (q2 - p2).normalize_or(DVec2::Y));
            let den = d1.perp_dot(d2);
            let o = if den.abs() < 1e-9 { p1 } else { p1 + d1 * ((p2 - p1).perp_dot(d2) / den) };
            DimKind::Angle { a: a.clone(), b: b.clone(), at: p - o }
        }
        _ => return None,
    };
    Some(dims::settled(e.document(), &r, centre, Dimension::new(*view, kind)))
}

/// How many picks a dimension's tool takes before its last click places it.
pub(super) fn picks_needed(tool: SheetTool) -> usize {
    match tool {
        SheetTool::Radius | SheetTool::Diameter | SheetTool::Rise | SheetTool::Chamfer | SheetTool::Note => 1,
        _ => 2,
    }
}

/// Point `pick` of a run added to `picks` (its origin first), or taken off with those it is at the
/// place of: along `settled` when there is one, else at the same point of the sheet. Its origin
/// stays.
pub(super) fn toggle_point(
    e: &Editor,
    d: &Drawing,
    views: &mut ViewsCache,
    projection: Projection,
    picks: &mut Vec<(Id, skraft_model::Anchor)>,
    settled: Option<Orient>,
    pick: (Id, skraft_model::Anchor),
) {
    let mut place = |x: &(Id, skraft_model::Anchor)| {
        let q = *mark_in_view(e, d, views, projection, x)?.first()?;
        Some(match settled {
            Some(Orient::Vertical) => DVec2::new(0.0, q.y),
            Some(_) => DVec2::new(q.x, 0.0),
            None => q,
        })
    };
    let Some(at) = place(&pick) else { return };
    let mut same = |x: &(Id, skraft_model::Anchor)| place(x).is_some_and(|q| q.distance(at) < SAME_MM);
    if picks.first().is_some_and(&mut same) {
        return;
    }
    let before = picks.len();
    picks.retain(|x| !same(x));
    if picks.len() == before {
        picks.push(pick);
    }
}

/// A dimension's shape drawn on the sheet: its lines, arrows, circles and texts (red when an orphan);
/// its box on screen.
pub(super) fn draw_dim(painter: &egui::Painter, pv: &Paperview, s: &skraft_model::drawing::dims::DimShape) -> egui::Rect {
    let color = if s.orphan { PAPER_ERROR } else { egui::Color32::from_gray(25) };
    let stroke = egui::Stroke::new((super::DIM_MM * pv.zoom).max(1.0) as f32, color);
    for ground in s.grounds() {
        let corners = ground.iter().map(|q| pv.to_screen(*q)).collect();
        painter.add(egui::Shape::convex_polygon(corners, egui::Color32::WHITE, egui::Stroke::NONE));
    }
    let grey = super::StrokeLook::of(skraft_tools::hidden_lines::Stroke::Thin).grey();
    let fine = egui::Stroke::new(screen_widths(pv.zoom).1, if s.orphan { color } else { egui::Color32::from_gray(grey) });
    for [a, b] in &s.fine {
        painter.line_segment([pv.to_screen(*a), pv.to_screen(*b)], fine);
    }
    for [a, b] in &s.lines {
        painter.line_segment([pv.to_screen(*a), pv.to_screen(*b)], stroke);
    }
    for tri in &s.arrows {
        painter.add(egui::Shape::convex_polygon(tri.iter().map(|q| pv.to_screen(*q)).collect(), color, egui::Stroke::NONE));
    }
    for (c, radius) in &s.circles {
        painter.circle(pv.to_screen(*c), (radius * pv.zoom) as f32, egui::Color32::WHITE, stroke);
    }
    let font = egui::FontId::proportional((s.text_mm * pv.zoom).max(1.0) as f32);
    for t in s.texts() {
        let galley = painter.layout_no_wrap(t.text, font.clone(), color);
        // Turned about its middle, with what places it; the screen's y down.
        let angle = -t.angle as f32 + pv.angle();
        let rot = egui::emath::Rot2::from_angle(angle);
        let centre = pv.to_screen(t.at);
        let pos = centre - rot * (galley.size() / 2.0);
        painter.add(egui::epaint::TextShape::new(pos, galley, color).with_angle(angle));
    }
    let (lo, hi) = s.bounds();
    pv.rect(lo, hi).expand(4.0)
}
