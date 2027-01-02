//! What the pointer snaps on while drawing or moving on a sheet.

use skraft_model::corners_through;

use super::*;

/// Where the pointer aims on a sheet (docs/ui/drawing.md#snapping).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Aim {
    /// The point, in the axes of the level open (the sheet's, none open).
    pub(super) at: DVec2,
    /// The same on the sheet, where its marks are drawn; `along_x` and `along_y` are too.
    pub(super) mark: DVec2,
    /// Snapped on a point: what it is.
    pub(super) point: Option<SnapKind>,
    /// The point it is aligned with along the sheet's x (the same y), along its y (the same x).
    pub(super) along_x: Option<DVec2>,
    pub(super) along_y: Option<DVec2>,
    /// The point it is aligned with along neither axis (a slanted dimension's line).
    pub(super) along_free: Option<DVec2>,
}

/// What a point snapped on is, which its marker tells (docs/ui/drawing.md#snapping).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SnapKind {
    /// A rectangle's or an image's corner, a line's end, a view's vertex or frame corner.
    End,
    /// A circle's centre, the paper's.
    Center,
    /// A circle's right, top, left or bottom point.
    Quadrant,
    /// A line's middle, a rectangle's, an image's, the paper's or its border's side's.
    Midpoint,
}

/// A point snapped on (on the sheet), and what it is.
pub(super) type Snap = (DVec2, SnapKind);

/// The points of sheet `sheet`'s elements a point snaps on, and those it aligns with: rectangles'
/// and images' corners and sides' middles, circles' centres and quadrants, lines' ends and
/// middles, views' corners ([`View::aligned`]) (both);
/// views' vertices (snapped on only: so many would align everywhere), through its occurrences; not
/// those of `skip` (right in the level `open`), nor what is hidden.
pub(super) fn snap_points(e: &Editor, d: &Drawing, views: &mut ViewsCache, sheet: Id, open: &[Id], skip: &[Id]) -> (Vec<Snap>, Vec<DVec2>) {
    // The points aligned with, snapped on too.
    let (mut on, mut align) = (Vec::new(), Vec::<Snap>::new());
    let Some(s) = d.sheet(sheet) else { return (on, Vec::new()) };
    for shown in d.placed(s.id) {
        if shown.hidden || shown.under(open).is_some_and(|u| skip.contains(&u)) {
            continue;
        }
        let t = shown.transform;
        let el = shown.element;
        match &el.kind {
            ElementKind::Rect { min, max } | ElementKind::Image { min, max, .. } => {
                align.extend(corners_through(t, (*min, *max)).map(|q| (q, SnapKind::End)));
                align.extend(middles(*min, *max).map(|q| (t.transform_point2(q), SnapKind::Midpoint)));
            }
            ElementKind::Line { from, to } => {
                align.extend([*from, *to].map(|q| (t.transform_point2(q), SnapKind::End)));
                align.push((t.transform_point2((*from + *to) / 2.0), SnapKind::Midpoint));
            }
            ElementKind::Circle { center, radius } => {
                let r = *radius;
                align.push((t.transform_point2(*center), SnapKind::Center));
                let quadrants = [DVec2::X * r, DVec2::Y * r, DVec2::NEG_X * r, DVec2::NEG_Y * r];
                align.extend(quadrants.map(|q| (t.transform_point2(*center + q), SnapKind::Quadrant)));
            }
            ElementKind::View(v) => {
                let Some(r) = d.resolve_as(el.id, shown.projection) else { continue };
                let data = views.get(e, el.id, &r);
                let (lo, hi) = v.aligned(frame_of(&r, data.bx3.map(|(lo, hi)| (lo.truncate(), hi.truncate()))));
                align.extend(corners_through(t, (lo, hi)).map(|q| (q, SnapKind::End)));
                on.extend(data.snaps(e, &r).vertices.iter().map(|v| (t.transform_point2(v.3), SnapKind::End)));
            }
            _ => {}
        }
    }
    on.extend(align.iter().copied());
    (on, align.into_iter().map(|(q, _)| q).collect())
}

/// Box `lo`–`hi`'s sides' middles: bottom, right, top, left.
fn middles(lo: DVec2, hi: DVec2) -> [DVec2; 4] {
    let m = (lo + hi) / 2.0;
    [DVec2::new(m.x, lo.y), DVec2::new(hi.x, m.y), DVec2::new(m.x, hi.y), DVec2::new(lo.x, m.y)]
}

/// The points of sheet `s`'s paper a point snaps on and aligns with: its corners and its
/// border's; with `whole`, their sides' middles and the paper's centre too (a box moved takes
/// the centre by its middle alone, `Moving::centre`).
pub(super) fn paper_points(s: &Sheet, whole: bool) -> Vec<Snap> {
    let size = s.paper.size();
    let mut boxes = vec![(DVec2::ZERO, size)];
    boxes.extend(s.border.map(|b| (DVec2::splat(b.margin), size - DVec2::splat(b.margin))));
    let mut out = Vec::new();
    for (lo, hi) in boxes {
        out.extend(corners_through(DAffine2::IDENTITY, (lo, hi)).map(|q| (q, SnapKind::End)));
        if whole {
            out.extend(middles(lo, hi).map(|q| (q, SnapKind::Midpoint)));
        }
    }
    if whole {
        out.push((size / 2.0, SnapKind::Center));
    }
    out
}

/// [`snap_points`] with the paper's ([`paper_points`]).
fn sheet_points(
    e: &Editor,
    d: &Drawing,
    views: &mut ViewsCache,
    sheet: Id,
    open: &[Id],
    skip: &[Id],
    whole: bool,
) -> (Vec<Snap>, Vec<DVec2>) {
    let (mut on, mut align) = snap_points(e, d, views, sheet, open, skip);
    if let Some(s) = d.sheet(sheet) {
        let paper = paper_points(s, whole);
        align.extend(paper.iter().map(|q| q.0));
        on.extend(paper);
    }
    (on, align)
}

/// Where a pointer at `p` aims (sheet millimetres, `reach` the snapping distance): the nearest
/// point within reach; else aligned, along each axis apart, with the nearest point within
/// reach of it (or `from`, where the shape started); else on the grid (step `grid`, 0: none).
pub(super) fn aim_at(on: &[Snap], align: &[DVec2], p: DVec2, reach: f64, from: Option<DVec2>, grid: f64) -> Aim {
    let nearest = on.iter().map(|q| (*q, q.0.distance(p))).filter(|(_, dist)| *dist <= reach).min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some(((q, kind), _)) = nearest {
        return Aim { at: q, point: Some(kind), ..Aim::default() };
    }
    let mut aim = Aim { at: p, ..Aim::default() };
    let cands = || align.iter().copied().chain(from);
    // The same x (aligned along y): the nearest across, then the nearest along.
    let across = |a: f64, b: f64| (a - b).abs();
    if let Some(q) = cands()
        .filter(|q| across(q.x, p.x) <= reach)
        .min_by(|a, b| across(a.x, p.x).total_cmp(&across(b.x, p.x)).then(across(a.y, p.y).total_cmp(&across(b.y, p.y))))
    {
        aim.at.x = q.x;
        aim.along_y = Some(q);
    } else if grid > 0.0 {
        aim.at.x = (p.x / grid).round() * grid;
    }
    if let Some(q) = cands()
        .filter(|q| across(q.y, p.y) <= reach)
        .min_by(|a, b| across(a.y, p.y).total_cmp(&across(b.y, p.y)).then(across(a.x, p.x).total_cmp(&across(b.x, p.x))))
    {
        aim.at.y = q.y;
        aim.along_x = Some(q);
    } else if grid > 0.0 {
        aim.at.y = (p.y / grid).round() * grid;
    }
    aim
}

/// Where the pointer at `p` (in the axes of the level open) aims for the shape being drawn or
/// the handle being dragged (in its element's; `place`: from those axes to the sheet's), `from` in them too; `lock` (Shift, a line): its direction
/// from where it started kept horizontal or vertical, the nearer. Snapped on the sheet, its
/// points and grid, and given back in those axes.
#[allow(clippy::too_many_arguments)]
pub(super) fn aim_for(
    e: &Editor,
    st: &mut SheetState,
    sheet: Id,
    place: DAffine2,
    zoom: f64,
    p: DVec2,
    skip: Option<Id>,
    from: Option<DVec2>,
    lock: bool,
) -> Aim {
    let d = e.document().drawing();
    let grid = d.sheet(sheet).map_or(0.0, |s| s.grid);
    let (p, from) = (place.transform_point2(p), from.map(|f| place.transform_point2(f)));
    let open = st.open.clone();
    let (on, align) = sheet_points(e, d, &mut st.views, sheet, &open, skip.as_slice(), true);
    let reach = SNAP_PT as f64 / zoom;
    let mut aim = aim_on_sheet(&on, &align, p, reach, from, grid, lock);
    aim.mark = aim.at;
    aim.at = place.inverse().transform_point2(aim.at);
    aim
}

/// [`aim_at`], `lock` keeping a line horizontal or vertical from `from`.
fn aim_on_sheet(on: &[Snap], align: &[DVec2], p: DVec2, reach: f64, from: Option<DVec2>, grid: f64, lock: bool) -> Aim {
    match from {
        Some(f) if lock => {
            // Along the axis through its start: only the other coordinate snaps.
            let horizontal = (p.x - f.x).abs() >= (p.y - f.y).abs();
            let mut aim = aim_at(&[], align, p, reach, None, grid);
            if horizontal {
                aim.at.y = f.y;
                aim.along_x = Some(f);
            } else {
                aim.at.x = f.x;
                aim.along_y = Some(f);
            }
            aim
        }
        _ => aim_at(on, align, p, reach, from, grid),
    }
}

/// The selection being dragged (docs/ui/drawing.md#snapping): what it snaps with and on, taken
/// once when the drag starts (nothing else changes meanwhile).
#[derive(Clone, Debug)]
pub(super) struct Moving {
    /// Where it was taken, in the axes of the level open.
    pub(super) from: DVec2,
    /// Its box on the sheet as it was, if it has one.
    pub(super) bounds: Option<(DVec2, DVec2)>,
    /// The points of it that snap on others: its corners, its own when it is one element, turned
    /// with it.
    pub(super) corners: [DVec2; 4],
    /// The point of it the grid takes.
    pub(super) held: DVec2,
    /// The sheet's points it snaps on and aligns with, what moves with it left out.
    pub(super) on: Vec<Snap>,
    pub(super) align: Vec<DVec2>,
    /// The paper's centre, which its box's middle snaps on.
    pub(super) centre: Option<DVec2>,
    /// The sheet's axes it can move along (a projected view, a linear dimension: one; a slanted
    /// one: none).
    pub(super) free: (bool, bool),
    /// The way each linear dimension's offset goes ([`dim_normal`]).
    pub(super) normals: HashMap<Id, DVec2>,
    /// The level open is turned from the sheet.
    pub(super) turned: bool,
}

/// The axes (of the level) the elements `moved` can go along together; `normals`: the way
/// the linear dimensions among them go.
fn free_axes(d: &Drawing, moved: &[Id], normals: &HashMap<Id, DVec2>) -> (bool, bool) {
    let mut free = (true, true);
    for id in moved.iter().filter(|id| !carried(d, **id, moved)) {
        match d.element(*id).map(|el| &el.kind) {
            Some(ElementKind::View(View { kind: ViewKind::Projected { side, .. }, .. })) => {
                let way = d.axes_of(*id).transform_vector2(side.dir());
                free = (free.0 && way.y.abs() < 1e-9, free.1 && way.x.abs() < 1e-9);
            }
            Some(ElementKind::Dimension(_)) if let Some(n) = normals.get(id) => {
                let n = d.axes_of(*id).transform_vector2(*n);
                free = (free.0 && n.y.abs() < 1e-9, free.1 && n.x.abs() < 1e-9);
            }
            _ => {}
        }
    }
    free
}

/// The selection taken at `from` (axes of the level `to`, put on the sheet by `place`).
pub(super) fn start_moving(e: &Editor, st: &mut SheetState, sheet: Id, to: Container, place: DAffine2, from: DVec2) -> Moving {
    let d = e.document().drawing();
    let boxes: Vec<(DAffine2, (DVec2, DVec2))> =
        st.selected.iter().filter_map(|id| Some((place * d.box_axes_of(*id), st.place_of(d, *id)?))).collect();
    let bounds = boxes.iter().map(|(t, b)| skraft_model::box_through(*t, *b)).reduce(around);
    // Of one alone, its own corners, and the point its entity info gives the position of.
    let (corners, held) = match (&boxes[..], &st.selected[..]) {
        ([(t, b)], [id]) => {
            let by = d.element(*id).map_or(PaperAnchor::BottomLeft, |el| el.held_own());
            (corners_through(*t, *b), t.transform_point2(by.of_box(b.0, b.1)))
        }
        _ => {
            let b = bounds.unwrap_or_default();
            (corners_through(DAffine2::IDENTITY, b), b.0)
        }
    };
    // What moves with it is no target: a view's projections and dimensions.
    let hung: Vec<Id> = st.selected.iter().copied().filter(|id| d.element(*id).is_some_and(|el| el.kind.carried_by().is_some())).collect();
    let mut skip = e.document().families(to, &hung).unwrap_or(hung);
    let list = d.elements_in(to).unwrap_or(&[]);
    skip.extend(list.iter().map(|el| el.id).filter(|id| st.selected.contains(id) || carried(d, *id, &st.selected)));
    let open = st.open.clone();
    let (on, align) = sheet_points(e, d, &mut st.views, sheet, &open, &skip, false);
    let turned = place.matrix2.x_axis.y.abs() > 1e-12 || place.matrix2.x_axis.x < 0.0;
    let centre = d.sheet(sheet).map(|s| s.paper.size() / 2.0);
    let dims: Vec<(Id, &Dimension)> = st
        .selected
        .iter()
        .filter_map(|id| match &d.element(*id)?.kind {
            ElementKind::Dimension(dim) => Some((*id, dim)),
            _ => None,
        })
        .collect();
    let normals = dims.into_iter().filter_map(|(id, dim)| Some((id, dim_normal(e, st, dim)?))).collect();
    let free = free_axes(d, &st.selected, &normals);
    Moving { from, bounds, corners, held, on, align, centre, free, normals, turned }
}

impl Moving {
    /// The offset (in the level's axes) for the pointer gone `offset` from where it took it, and
    /// what it snapped on. An axis it cannot go along in a turned level: not snapped at all.
    pub(super) fn aim(&self, place: DAffine2, offset: DVec2, reach: f64, grid: f64) -> (DVec2, Option<Aim>) {
        let Some(bounds) = self.bounds else { return (offset, None) };
        if self.turned && self.free != (true, true) {
            return (offset, None);
        }
        let on_sheet = place.transform_vector2(offset);
        let (snapped, aim) =
            aim_box(&self.on, &self.align, self.centre, bounds, (self.corners, self.held), on_sheet, reach, grid, self.free);
        // Unchanged, exactly: no rounding through the level's axes.
        let out = if snapped == on_sheet { offset } else { place.inverse().transform_vector2(snapped) };
        (out, Some(aim))
    }
}

/// Box `lo`–`hi` dragged by `offset`, snapped (all on the sheet): one of its `corners` or its
/// centre on the nearest point within reach, its centre alone on the paper's `centre`; else, each
/// axis apart, one of its sides or its middle aligned with the nearest point within reach, its
/// middle alone with `centre`; else its point `held` on the grid (step `grid`, 0: none). `free`: the
/// axes it can move along. The offset, and the marks to draw.
#[allow(clippy::too_many_arguments)]
pub(super) fn aim_box(
    on: &[Snap],
    align: &[DVec2],
    centre: Option<DVec2>,
    (lo, hi): (DVec2, DVec2),
    (corners, held): ([DVec2; 4], DVec2),
    offset: DVec2,
    reach: f64,
    grid: f64,
    free: (bool, bool),
) -> (DVec2, Aim) {
    let (lo, hi) = (lo + offset, hi + offset);
    let middle = (lo + hi) / 2.0;
    if free == (true, true) {
        let refs: Vec<DVec2> = corners.iter().map(|q| *q + offset).chain([middle]).collect();
        let best = centre
            .map(|q| (middle, (q, SnapKind::Center), middle.distance(q)))
            .into_iter()
            .chain(refs.iter().flat_map(|r| on.iter().map(move |q| (*r, *q, r.distance(q.0)))))
            .filter(|(_, _, dist)| *dist <= reach)
            .min_by(|a, b| a.2.total_cmp(&b.2));
        if let Some((r, (q, kind), _)) = best {
            return (offset + q - r, Aim { at: q, mark: q, point: Some(kind), ..Aim::default() });
        }
    }
    // The point of `align` nearest one of `refs` along `of`, then nearest the middle across it.
    let nearest = |refs: [f64; 3], of: fn(DVec2) -> f64, across: fn(DVec2) -> f64| {
        centre
            .map(|q| (refs[1], q, (refs[1] - of(q)).abs()))
            .into_iter()
            .chain(refs.iter().flat_map(|r| align.iter().map(move |q| (*r, *q, (r - of(*q)).abs()))))
            .filter(|(_, _, dist)| *dist <= reach)
            .min_by(|a, b| a.2.total_cmp(&b.2).then((across(a.1) - across(middle)).abs().total_cmp(&(across(b.1) - across(middle)).abs())))
    };
    let on_grid = |v: f64| if grid > 0.0 { (v / grid).round() * grid - v } else { 0.0 };
    let held = held + offset;
    let mut out = offset;
    let mut aim = Aim::default();
    let mut mark = middle;
    if free.0 {
        if let Some((r, q, _)) = nearest([lo.x, middle.x, hi.x], |v| v.x, |v| v.y) {
            out.x += q.x - r;
            mark.x = q.x;
            aim.along_y = Some(q);
        } else {
            let step = on_grid(held.x);
            out.x += step;
            mark.x += step;
        }
    }
    if free.1 {
        if let Some((r, q, _)) = nearest([lo.y, middle.y, hi.y], |v| v.y, |v| v.x) {
            out.y += q.y - r;
            mark.y = q.y;
            aim.along_x = Some(q);
        } else {
            let step = on_grid(held.y);
            out.y += step;
            mark.y += step;
        }
    }
    aim.at = mark;
    aim.mark = mark;
    (out, aim)
}

/// A linear dimension's line, its handle taken (docs/ui/drawing.md#handles): it goes across
/// itself only, and snaps on the lines of the sheet's other linear dimensions parallel to it,
/// else on the grid.
#[derive(Clone, Debug)]
pub(super) struct DimLine {
    /// The way its offset goes, in its view's axes.
    pub(super) normal: DVec2,
    /// Its offset when taken.
    pub(super) offset: f64,
    /// The other linear dimensions' lines on the sheet, taken once: a point of each, its
    /// direction.
    pub(super) others: Vec<(DVec2, DVec2)>,
}

/// What grip `g` snaps on when it holds a linear dimension's line on sheet `sheet`.
pub(super) fn dim_line(e: &Editor, st: &mut SheetState, sheet: Id, g: &Grip) -> Option<DimLine> {
    let (ElementKind::Dimension(dim), Handle::Dim) = (&g.kind, g.handle) else { return None };
    let (_, offset) = dim.kind.line()?;
    let normal = dim_normal(e, st, dim)?;
    Some(DimLine { normal, offset, others: dim_lines(e, st, sheet, Some(g.element)) })
}

/// The way linear dimension `dim`'s offset goes, in its view's axes: square to its line,
/// its offset changing by a move's dot product with it (`dims::offset_per`).
pub(super) fn dim_normal(e: &Editor, st: &mut SheetState, dim: &Dimension) -> Option<DVec2> {
    use skraft_model::drawing::dims;
    let (orient, _) = dim.kind.line()?;
    let plain = match orient {
        Orient::Horizontal => Some(DVec2::Y),
        Orient::Vertical => Some(DVec2::X),
        _ => None,
    };
    if plain.is_some() && !matches!(dim.kind, DimKind::Rise { .. }) {
        return plain;
    }
    // Across its line, as the dimension's shape takes it (an orphan's points where picked).
    let d = e.document().drawing();
    let projection = st.projection(d);
    let (r, c) = view_map(e, d, &mut st.views, dim.view, projection)?;
    let sight = dims::Sight::of(&r, c);
    let (orient, a, b, across) = match &dim.kind {
        DimKind::Linear { a, b, across, .. } => {
            let find = |x: &skraft_model::Anchor| e.document().find(&r, x);
            let ends = dims::linear_ends(&sight, find(a), find(b), a.at, b.at);
            (orient, ends.a, ends.b, *across)
        }
        DimKind::Rise { edge, .. } => {
            let Some(rise) = e.document().find_rise(&r, edge) else { return plain };
            let (a, b, across) = dims::rise_ends(&sight, &rise);
            (Orient::Aligned, a, b, Some(across))
        }
        _ => return None,
    };
    let (t, n) = dims::linear_axes_at(&sight, orient, a, b, across);
    Some(dims::offset_per(t, n))
}

/// The lines of sheet `sheet`'s linear dimensions shown but `skip`, on the sheet: a point of
/// each, its direction.
pub(super) fn dim_lines(e: &Editor, st: &mut SheetState, sheet: Id, skip: Option<Id>) -> Vec<(DVec2, DVec2)> {
    let d = e.document().drawing();
    let mut out = Vec::new();
    for shown in d.placed(sheet) {
        let el = shown.element;
        let ElementKind::Dimension(other) = &el.kind else { continue };
        let Some((orient, _)) = other.kind.line() else { continue };
        if shown.hidden || Some(el.id) == skip {
            continue;
        }
        let Some(s) = d.resolve_as(other.view, shown.projection).and_then(|r| st.views.dim(e, el.id, other, &r)) else { continue };
        let t = shown.transform;
        // A run's texts are across its line.
        let along = match orient {
            Orient::Horizontal => DVec2::X,
            Orient::Vertical => DVec2::Y,
            _ => DVec2::from_angle(s.text_angle),
        };
        out.push((t.transform_point2(s.grip), t.transform_vector2(along)));
    }
    out
}

impl DimLine {
    /// Where its handle, taken at `start`, goes for the pointer's `q` (both in its view's
    /// axes, `place` putting them on the sheet): across its line only, onto the line of
    /// another dimension parallel to it within `reach`; else on the grid (step `grid`, 0: none),
    /// a line along an axis of the sheet on the grid's lines, a slanted one a whole number of
    /// steps off its points.
    pub(super) fn aim(&self, start: DVec2, q: DVec2, place: DAffine2, reach: f64, grid: f64) -> Aim {
        let n = place.transform_vector2(self.normal);
        let s0 = place.transform_point2(start);
        let here = s0.dot(n);
        let mut moved = (q - start).dot(self.normal);
        // Its line along the sheet's x, along its y.
        let (along_x, along_y) = (n.x.abs() < 1e-9, n.y.abs() < 1e-9);
        let mut aim = Aim::default();
        let near = self
            .others
            .iter()
            .filter(|(_, dir)| dir.dot(n).abs() < 1e-6)
            .map(|(m, _)| (*m, m.dot(n) - here))
            .filter(|(_, by)| (by - moved).abs() <= reach)
            .min_by(|x, y| (x.1 - moved).abs().total_cmp(&(y.1 - moved).abs()));
        if let Some((m, by)) = near {
            moved = by;
            match (along_x, along_y) {
                (true, _) => aim.along_x = Some(m),
                (_, true) => aim.along_y = Some(m),
                _ => aim.along_free = Some(m),
            }
        } else if grid > 0.0 {
            // Rounded from the sheet's origin, or from its points for a slanted one.
            let base = if along_x || along_y { here } else { self.offset };
            moved = ((base + moved) / grid).round() * grid - base;
        }
        aim.at = start + self.normal * moved;
        aim.mark = s0 + n * moved;
        aim
    }
}

/// A text's height handle at `q` (in its axes, `place` putting them on the sheet), its top on the
/// sheet's grid (step `grid`, 0: none). One turned has no top: where the pointer is.
pub(super) fn top_on_grid(q: DVec2, place: DAffine2, grid: f64) -> DVec2 {
    if grid <= 0.0 || place.matrix2.x_axis.distance(DVec2::X) > 1e-9 {
        return q;
    }
    let y = place.transform_point2(q).y;
    DVec2::new(q.x, q.y + (y / grid).round() * grid - y)
}

/// How near a point the pointer snaps on it (points).
pub(super) const SNAP_PT: f32 = 8.0;

/// The marker of a point of kind `kind` snapped on, the 3D view's inferences' (on the white
/// paper whatever the theme: the markers' colours are the same in both).
pub(super) fn snap_marker(kind: SnapKind, theme: &Theme) -> Marker {
    match kind {
        SnapKind::End => Marker::Point(crate::kit::style::color(theme.endpoint)),
        SnapKind::Center => Marker::Center(crate::kit::style::color(theme.center)),
        SnapKind::Quadrant | SnapKind::Midpoint => Marker::Point(crate::kit::style::color(theme.midpoint)),
    }
}

/// How a dimension's tool marks a point it picks: a centre as a centre, a vertex as an end.
pub(super) fn point_kind(a: &skraft_model::Anchor) -> SnapKind {
    if a.entity == skraft_model::Entity::Centre { SnapKind::Center } else { SnapKind::End }
}

/// An aim's marks: the point snapped on marked as the 3D view's inferences mark theirs, the
/// alignments dotted — along the sheet's x red, along its y green, as the 3D view's axes, along
/// neither magenta (light inks: the paper is white whatever the theme).
pub(super) fn draw_aim(painter: &egui::Painter, pv: &Paperview, aim: &Aim, theme: &Theme) {
    let at = pv.to_screen(aim.mark);
    for (q, ink) in [(aim.along_x, Inks::LIGHT.axis_x), (aim.along_y, Inks::LIGHT.axis_y), (aim.along_free, Inks::LIGHT.free_line)] {
        if let Some(q) = q {
            overlay::dashed(painter, &[pv.to_screen(q), at], egui::Stroke::new(1.0, crate::kit::style::color(ink)), overlay::ALIGNMENT);
        }
    }
    if let Some(kind) = aim.point {
        overlay::marker(painter, at, snap_marker(kind, theme), theme);
    }
}
