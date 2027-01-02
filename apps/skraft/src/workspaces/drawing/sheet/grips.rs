//! The handles of what is picked on a sheet, and what dragging or typing on them does.

use skraft_tools::tools::SNAP_STEP;

use super::*;

/// How near a handle the pointer takes it (points), and its square's side.
pub(super) const GRIP_PT: f32 = 6.0;

pub(super) const GRIP_SIDE: f32 = 7.0;

/// A handle of the element picked alone (docs/ui/drawing.md#handles).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Handle {
    /// A box's (rectangle, image) corner or side middle: the sides it moves along x and y
    /// (-1 the left or bottom one, 1 the right or top one, 0 none).
    Side(i8, i8),
    /// A line's start (0) or end (1).
    End(u8),
    /// A circle's point on its right, left, top or bottom (its direction from the centre): its
    /// radius.
    Round(i8, i8),
    /// A base view frame's corner: its scale.
    Scale(i8, i8),
    /// A text's or a parts list's corner opposite the point of its box that stays: its text's
    /// height.
    Size(i8, i8),
    /// A dimension's line (linear) or text (radius, diameter) or arc (angle).
    Dim,
    /// A part mark's bubble ([`Grip::mark`]).
    Mark,
    /// The disc over an element: its turn about its middle.
    Turn,
}

/// How far over its box an element's turn handle stands (points).
const TURN_GAP: f64 = 22.0;
/// How near one of its steps a turn snaps (radians); a free one is rounded to a tenth of a degree.
const TURN_NEAR: f64 = std::f64::consts::PI / 60.0;
const TURN_FINE: f64 = std::f64::consts::PI / 1800.0;

impl Handle {
    /// The pointer over it, its element turned by `turn` on the sheet; none: the kit's, over a turn's.
    pub(super) fn cursor(self, turn: f64) -> Option<egui::CursorIcon> {
        use egui::CursorIcon as C;
        // The sides it pulls, as they are seen: by eighths of a turn, two opposite ones alike.
        let seen = |x: i8, y: i8| {
            let eighth = std::f64::consts::FRAC_PI_4;
            let k = ((DVec2::new(x as f64, y as f64).to_angle() + turn) / eighth).round() as i64;
            [C::ResizeHorizontal, C::ResizeNeSw, C::ResizeVertical, C::ResizeNwSe][k.rem_euclid(4) as usize]
        };
        Some(match self {
            Handle::Side(x, y) | Handle::Round(x, y) | Handle::Scale(x, y) | Handle::Size(x, y) => seen(x, y),
            Handle::End(_) | Handle::Dim | Handle::Mark => C::Move,
            Handle::Turn => return None,
        })
    }
}

/// A handle taken: the element as it was, where the handle was and where it was taken, its box
/// then, all in its own axes; a linear dimension's line, what it snaps on.
#[derive(Clone, Debug)]
pub(super) struct Grip {
    pub(super) element: Id,
    pub(super) handle: Handle,
    /// From its own axes then to the level's ([`Drawing::box_axes_of`]), and its turn.
    pub(super) axes: DAffine2,
    pub(super) rotation: f64,
    pub(super) start: DVec2,
    pub(super) from: DVec2,
    pub(super) kind: ElementKind,
    pub(super) lo: DVec2,
    pub(super) hi: DVec2,
    /// The point of that box that stays ([`skraft_model::Element::held_own`]).
    pub(super) by: PaperAnchor,
    pub(super) line: Option<DimLine>,
    /// The bubble taken, and where its view stands.
    pub(super) mark: Option<(skraft_model::PartMark, DVec2)>,
}

/// The handles of element `el` (`frame`: its box as last drawn), in its own axes; `zoom`: the
/// points of a millimetre of paper.
pub(super) fn handles(
    e: &Editor,
    d: &Drawing,
    views: &mut ViewsCache,
    el: &skraft_model::Element,
    frame: Option<(DVec2, DVec2)>,
    projection: Projection,
    zoom: f64,
) -> Vec<(Handle, DVec2)> {
    let mut out = reshaping(e, d, views, el, frame, projection);
    if let Some((lo, hi)) = frame.filter(|_| el.kind.takes_turn()) {
        out.push((Handle::Turn, DVec2::new((lo.x + hi.x) / 2.0, hi.y + TURN_GAP / zoom)));
    }
    out
}

/// Those that change its shape.
fn reshaping(
    e: &Editor,
    d: &Drawing,
    views: &mut ViewsCache,
    el: &skraft_model::Element,
    frame: Option<(DVec2, DVec2)>,
    projection: Projection,
) -> Vec<(Handle, DVec2)> {
    let pick = |s: i8, lo: f64, hi: f64| match s {
        -1 => lo,
        0 => (lo + hi) / 2.0,
        _ => hi,
    };
    match &el.kind {
        ElementKind::Rect { min, max } | ElementKind::Image { min, max, .. } => {
            let mut out = Vec::new();
            for sy in [-1i8, 0, 1] {
                for sx in [-1i8, 0, 1] {
                    if sx != 0 || sy != 0 {
                        out.push((Handle::Side(sx, sy), DVec2::new(pick(sx, min.x, max.x), pick(sy, min.y, max.y))));
                    }
                }
            }
            out
        }
        ElementKind::Line { from, to } => vec![(Handle::End(0), *from), (Handle::End(1), *to)],
        ElementKind::Circle { center, radius } => [(1i8, 0i8), (0, 1), (-1, 0), (0, -1)]
            .into_iter()
            .map(|(x, y)| (Handle::Round(x, y), *center + DVec2::new(x as f64, y as f64) * *radius))
            .collect(),
        ElementKind::View(View { kind: ViewKind::Base { .. }, .. }) => frame.map_or_else(Vec::new, |(lo, hi)| {
            [(-1i8, -1i8), (1, -1), (1, 1), (-1, 1)]
                .into_iter()
                .map(|(sx, sy)| (Handle::Scale(sx, sy), DVec2::new(pick(sx, lo.x, hi.x), pick(sy, lo.y, hi.y))))
                .collect()
        }),
        ElementKind::Text { .. } | ElementKind::PartsTable(_) => frame.map_or_else(Vec::new, |(lo, hi)| {
            let way = el.held_own().inward();
            let (sx, sy) = (way.x as i8, way.y as i8);
            vec![(Handle::Size(sx, sy), DVec2::new(pick(sx, lo.x, hi.x), pick(sy, lo.y, hi.y)))]
        }),
        ElementKind::Dimension(dim) => view_map(e, d, views, dim.view, projection)
            .map_or_else(Vec::new, |(r, c)| vec![(Handle::Dim, skraft_model::drawing::dims::shape(e.document(), &r, c, dim).grip)]),
        _ => Vec::new(),
    }
}

/// Box `min`–`max` with handle (`sx`, `sy`) at `p`: the sides it holds move there, the others
/// stay; `keep` (a corner): its proportions kept, the opposite corner fixed.
pub(super) fn resized(min: DVec2, max: DVec2, sx: i8, sy: i8, p: DVec2, keep: bool) -> (DVec2, DVec2) {
    if keep && sx != 0 && sy != 0 {
        let o = DVec2::new(if sx < 0 { max.x } else { min.x }, if sy < 0 { max.y } else { min.y });
        let size = (max - min).max(DVec2::splat(1e-9));
        let d = p - o;
        let k = (d.x.abs() / size.x).max(d.y.abs() / size.y);
        let c = o + DVec2::new(d.x.signum() * size.x * k, d.y.signum() * size.y * k);
        return (o.min(c), o.max(c));
    }
    let (mut lo, mut hi) = (min, max);
    match sx {
        -1 => lo.x = p.x,
        1 => hi.x = p.x,
        _ => {}
    }
    match sy {
        -1 => lo.y = p.y,
        1 => hi.y = p.y,
        _ => {}
    }
    (lo.min(hi), lo.max(hi))
}

/// The least side a perspective view's frame is cropped to (paper millimetres).
const MIN_VIEW_MM: f64 = 5.0;

/// The least radius a circle's handle leaves it (paper millimetres).
const MIN_RADIUS: f64 = 0.01;

/// Linear dimension `dim`, its line dragged by `by`: across itself, `normal` the way its offset
/// goes ([`dim_normal`]).
pub(super) fn line_moved(dim: &Dimension, normal: DVec2, by: DVec2) -> ElementKind {
    let offset = dim.kind.line().map_or(0.0, |(_, o)| o) + by.dot(normal);
    ElementKind::Dimension(Dimension { kind: dim.kind.with_offset(offset), ..dim.clone() })
}

/// The element of grip `g` with its handle at `p` (in its axes); `shift` keeps a box's
/// proportions.
pub(super) fn regrip(g: &Grip, p: DVec2, shift: bool) -> ElementKind {
    match (&g.kind, g.handle) {
        (ElementKind::Rect { min, max }, Handle::Side(sx, sy)) => {
            let (min, max) = resized(*min, *max, sx, sy, p, shift);
            ElementKind::Rect { min, max }
        }
        (ElementKind::Image { asset, min, max }, Handle::Side(sx, sy)) => {
            let (min, max) = resized(*min, *max, sx, sy, p, shift);
            ElementKind::Image { asset: asset.clone(), min, max }
        }
        (ElementKind::Line { to, .. }, Handle::End(0)) => ElementKind::Line { from: p, to: *to },
        (ElementKind::Line { from, .. }, Handle::End(_)) => ElementKind::Line { from: *from, to: p },
        (ElementKind::Circle { center, .. }, Handle::Round(..)) => {
            ElementKind::Circle { center: *center, radius: center.distance(p).max(MIN_RADIUS) }
        }
        // With Shift, a parallel view's scale: as far out as the pointer is from its middle.
        (ElementKind::View(v), Handle::Scale(sx, sy)) => match &v.kind {
            ViewKind::Base { subject, look, scale, at } if shift && look.frame().1.is_none() => {
                // From the point that stays; taken by that very corner, from the middle.
                let corner = opposite(g.lo, g.hi, -sx, -sy);
                let held = g.by.of_box(g.lo, g.hi);
                let from = if held.distance(corner) < 1e-9 { (g.lo + g.hi) / 2.0 } else { held };
                let (now, was) = ((p - from).abs(), (corner - from).abs());
                let k = [(now.x, was.x), (now.y, was.y)].iter().filter(|(_, w)| *w > 1e-9).map(|(n, w)| n / w).fold(0.0, f64::max);
                let new = round_scale(scale * k);
                let kind = ViewKind::Base { subject: subject.clone(), look: look.clone(), scale: new, at: *at };
                ElementKind::View(View { kind, crop: v.crop.map(|c| c.scaled(new / scale)), ..v.clone() })
            }
            // Its frame: this corner moved, the opposite one and the picture still (decision 0052).
            ViewKind::Base { at, .. } => {
                let (lo, hi) = resized(g.lo, g.hi, sx, sy, p, false);
                let hi = hi.max(lo + DVec2::splat(MIN_VIEW_MM));
                ElementKind::View(View { crop: Some(skraft_model::Crop { lo: lo - *at, hi: hi - *at }), ..v.clone() })
            }
            ViewKind::Projected { .. } => g.kind.clone(),
        },
        // A text's height, its corner as high as the pointer; a parts list's, as far across.
        (kind @ (ElementKind::Text { .. } | ElementKind::PartsTable(_)), Handle::Size(sx, sy)) => {
            // `opposite` of the corner opposite: that corner.
            let (held, corner) = (g.by.of_box(g.lo, g.hi), opposite(g.lo, g.hi, -sx, -sy));
            let (old, range, k) = match kind {
                ElementKind::PartsTable(t) => (t.text_mm(), skraft_model::DIM_TEXT_RANGE, (p.x - held.x) / (corner.x - held.x)),
                ElementKind::Text { size, .. } => (*size, skraft_model::TEXT_RANGE, (p.y - held.y) / (corner.y - held.y)),
                _ => unreachable!(),
            };
            let k = if k.is_finite() { k } else { 1.0 };
            let size = ((old * k).clamp(*range.start(), *range.end()) * 10.0).round() / 10.0;
            kind.with_text_size(Some(size), held)
        }
        // A linear dimension's line across itself, as far as the pointer went that way.
        (ElementKind::Dimension(dim), Handle::Dim) if let Some(l) = &g.line => line_moved(dim, l.normal, p - g.start),
        (kind @ ElementKind::Dimension(_), Handle::Dim) => kind.dragged(p - g.start),
        (ElementKind::Marks(m), Handle::Mark) if let Some((mark, origin)) = &g.mark => ElementKind::Marks(m.with_moved(mark, p - *origin)),
        (kind, _) => kind.clone(),
    }
}

/// [`regrip`], a view at another scale growing from the point it is held by.
pub(super) fn regripped(e: &Editor, g: &Grip, p: DVec2, shift: bool) -> ElementKind {
    let kind = regrip(g, p, shift);
    if shift { held(e, g, kind) } else { kind }
}

/// What grip `g` of a view's scale makes of it, `kind`, the point it is held by staying
/// ([`framer::held`]); any other, as it is.
pub(super) fn held(e: &Editor, g: &Grip, kind: ElementKind) -> ElementKind {
    match (&g.kind, kind, g.handle) {
        (ElementKind::View(was), ElementKind::View(next), Handle::Scale(..)) => ElementKind::View(framer::held(e, g.element, was, next)),
        (_, kind, _) => kind,
    }
}

/// The element of grip `g` with its handle at `p` (in its axes), its level turned by `level` on the
/// sheet: turned, or [`regripped`]. None once it is gone.
pub(super) fn gripped(e: &Editor, g: &Grip, p: DVec2, shift: bool, level: f64) -> Option<skraft_model::Element> {
    let el = e.document().drawing().element(g.element)?;
    Some(match g.handle {
        Handle::Turn => {
            let c = (g.lo + g.hi) / 2.0;
            let seen = g.rotation + (g.start - c).angle_to(p - c) + level;
            let step = (seen / SNAP_STEP).round() * SNAP_STEP;
            let fine = (seen / TURN_FINE).round() * TURN_FINE;
            let to = if shift || (seen - step).abs() < TURN_NEAR { step } else { fine };
            el.turned(to - level, (g.lo, g.hi))
        }
        _ => skraft_model::Element { kind: regripped(e, g, p, shift), ..el.clone() },
    })
}

/// What makes of its element what it became, `el`, by grip `g`.
pub(super) fn change(g: &Grip, el: skraft_model::Element) -> Operation {
    let (element, kind) = (el.id, el.kind);
    match g.handle {
        Handle::Turn => Operation::TurnElement { element, rotation: el.rotation, kind },
        _ => Operation::SetElement { element, kind },
    }
}

/// An element, its box in its own axes, its handles there.
pub(super) type Picked = (skraft_model::Element, (DVec2, DVec2), Vec<(Handle, DVec2)>);

/// The element picked alone, its box as last drawn and its handles — none on a locked element
/// (not in `frames`).
pub(super) fn picked_handles(e: &Editor, st: &mut SheetState) -> Option<Picked> {
    let el = selected_element(e, st)?.clone();
    st.frames.iter().find(|(id, _)| *id == el.id)?;
    let frame = st.box_of(el.id)?;
    let d = e.document().drawing();
    let projection = st.projection(d);
    let mut hs = handles(e, d, &mut st.views, &el, Some(frame), projection, st.zoom);
    // The mouse is turning what it shows.
    if st.oriented().is_some() {
        hs.retain(|(h, _)| *h != Handle::Turn);
    }
    Some((el, frame, hs))
}

/// The handle of the element picked alone under `p` (screen points), the nearest.
pub(super) fn handle_at(e: &Editor, st: &mut SheetState, pv: &Paperview, p: egui::Pos2) -> Option<Grip> {
    let (el, (lo, hi), hs) = picked_handles(e, st)?;
    let (by, axes, rotation) = (el.held_own(), e.document().drawing().box_axes_of(el.id), el.turn());
    let pv = pv.within(axes);
    let (handle, start, _) = hs
        .into_iter()
        .map(|(h, q)| (h, q, pv.to_screen(q).distance(p)))
        .filter(|(_, _, dist)| *dist <= GRIP_PT)
        .min_by(|a, b| a.2.total_cmp(&b.2))?;
    Some(Grip { element: el.id, handle, axes, rotation, start, from: pv.to_sheet(p), kind: el.kind, lo, hi, by, line: None, mark: None })
}

/// The handle of the linear dimension picked alone, taken by its body at `p` (screen points): its
/// line goes as by its handle.
pub(super) fn line_at(e: &Editor, st: &mut SheetState, pv: &Paperview, p: egui::Pos2) -> Option<Grip> {
    let (el, (lo, hi), hs) = picked_handles(e, st)?;
    let ElementKind::Dimension(dim) = &el.kind else { return None };
    dim.kind.line()?;
    let (handle, start) = hs.into_iter().next()?;
    let axes = e.document().drawing().axes_of(el.id);
    Some(Grip {
        element: el.id,
        handle,
        axes,
        rotation: 0.0,
        start,
        from: pv.within(axes).to_sheet(p),
        kind: el.kind,
        lo,
        hi,
        by: PaperAnchor::BottomLeft,
        line: None,
        mark: None,
    })
}

/// The bubble of part marks under `p` (screen points), theirs picked or not.
pub(super) fn mark_at(e: &Editor, st: &mut SheetState, pv: &Paperview, p: egui::Pos2) -> Option<Grip> {
    let element = st.frame_at(p)?;
    let d = e.document().drawing();
    let ElementKind::Marks(m) = &d.element(element)?.kind else { return None };
    let projection = st.projection(d);
    let shown = st.views.marks(e, d, m, projection)?;
    let axes = d.axes_of(element);
    let from = pv.within(axes).to_sheet(p);
    let mark = shown.marks.into_iter().rev().find(|x| x.holds(from - shown.origin))?;
    let start = shown.origin + mark.at;
    let kind = ElementKind::Marks(m.clone());
    Some(Grip {
        element,
        handle: Handle::Mark,
        axes,
        rotation: 0.0,
        start,
        from,
        kind,
        lo: start,
        hi: start,
        by: PaperAnchor::BottomLeft,
        line: None,
        mark: Some((mark, shown.origin)),
    })
}

impl Grip {
    /// Where its handle goes for the pointer at `p` (in its axes): as far from where it
    /// was as the pointer from where it took it.
    pub(super) fn target(&self, p: DVec2) -> DVec2 {
        self.start + (p - self.from)
    }

    /// Does its handle snap (a box's side or corner, a line's end)? The point the line's other
    /// end is, to align with.
    pub(super) fn snaps(&self) -> Option<Option<DVec2>> {
        match (&self.kind, self.handle) {
            (_, Handle::Side(..)) => Some(None),
            (ElementKind::Line { to, .. }, Handle::End(0)) => Some(Some(*to)),
            (ElementKind::Line { from, .. }, Handle::End(_)) => Some(Some(*from)),
            (ElementKind::Circle { center, .. }, Handle::Round(..)) => Some(Some(*center)),
            _ => None,
        }
    }
}

/// What the measurements box takes for grip `g` (docs/ui/drawing.md#measurements): lengths
/// (paper millimetres, shown and typed in the document's unit), an angle, or a view's scale.
pub(super) enum Measure {
    Lengths(Vcb),
    Scale(f64),
}

/// A box's corner its handle (`sx`, `sy`) does not move: where a typed size starts.
pub(super) fn opposite(min: DVec2, max: DVec2, sx: i8, sy: i8) -> DVec2 {
    DVec2::new(if sx < 0 { max.x } else { min.x }, if sy < 0 { max.y } else { min.y })
}

/// The handle's other end for a line's end `k`, and its own.
fn line_ends(from: DVec2, to: DVec2, k: u8) -> (DVec2, DVec2) {
    if k == 0 { (to, from) } else { (from, to) }
}

/// What the measurements box measures for grip `g` (its element as `g.kind` is, turned by
/// `g.rotation`), signed as the gesture goes; a turn as seen on the sheet, its level turned by
/// `level`.
pub(super) fn measure_of(g: &Grip, level: f64) -> Option<Measure> {
    let lengths = |label: String, v: Vec<f64>| Some(Measure::Lengths(Vcb::new(label, VcbKind::Lengths(v))));
    match (&g.kind, g.handle) {
        (_, Handle::Turn) => Some(Measure::Lengths(Vcb::new(
            t!("panel.entity_info.rotation"),
            VcbKind::Angle(skraft_model::kernel::profile::wrapped(g.rotation + level)),
        ))),
        (ElementKind::Rect { min, max } | ElementKind::Image { min, max, .. }, Handle::Side(sx, sy)) => {
            let size = *max - *min;
            let (w, h) = (sx as f64 * size.x, sy as f64 * size.y);
            match (sx, sy) {
                (0, _) => lengths(t!("drawing.vcb.height"), vec![h]),
                (_, 0) => lengths(t!("drawing.vcb.width"), vec![w]),
                _ => lengths(t!("drawing.vcb.size"), vec![w, h]),
            }
        }
        (ElementKind::Line { from, to }, Handle::End(k)) => {
            let (o, end) = line_ends(*from, *to, k);
            let mut vcb = Vcb::new(t!("drawing.vcb.length"), VcbKind::Lengths(vec![o.distance(end)]));
            vcb.point = Some(skraft_tools::vcb::PointRef { from: o.extend(0.0), to: end.extend(0.0) });
            Some(Measure::Lengths(vcb))
        }
        (ElementKind::Circle { radius, .. }, Handle::Round(..)) => lengths(t!("drawing.vcb.radius"), vec![*radius]),
        (ElementKind::View(View { kind: ViewKind::Base { scale, look, .. }, .. }), Handle::Scale(..)) if look.frame().1.is_none() => {
            Some(Measure::Scale(*scale))
        }
        (ElementKind::Text { size, .. }, Handle::Size(..)) => lengths(t!("drawing.vcb.height"), vec![*size]),
        (ElementKind::PartsTable(t), Handle::Size(..)) => lengths(t!("drawing.vcb.text_height"), vec![t.text_mm()]),
        (ElementKind::Dimension(dim), Handle::Dim) => match &dim.kind {
            DimKind::Linear { offset, .. } | DimKind::Run { offset, .. } | DimKind::Rise { offset, .. } => {
                lengths(t!("drawing.vcb.distance"), vec![*offset])
            }
            DimKind::Radius { at, .. } | DimKind::Chamfer { at, .. } | DimKind::Note { at, .. } => {
                lengths(t!("drawing.vcb.distance"), vec![at.length()])
            }
            DimKind::Angle { at, .. } => lengths(t!("drawing.vcb.radius"), vec![at.length()]),
        },
        _ => None,
    }
}

/// A scale typed: `1:20`, `2:1`, `1/20` or a ratio (`0.05`).
pub(crate) fn parse_scale(text: &str) -> Option<f64> {
    let t = text.trim().replace(',', ".");
    let ratio = match t.split_once([':', '/']) {
        Some((a, b)) => a.trim().parse::<f64>().ok()? / b.trim().parse::<f64>().ok()?,
        None => t.parse::<f64>().ok()?,
    };
    (ratio.is_finite() && ratio > 0.0).then_some(ratio)
}

/// Grip `g`'s element with `text` typed for it: the box's size from its fixed corner, the
/// line's length along it (or its end at a point), the view's scale, the text's height, the
/// dimension's distance. The error is the status bar's.
pub(super) fn typed_kind(g: &Grip, text: &str, units: &skraft_model::Units) -> Result<ElementKind, String> {
    let refused = || t!("drawing.vcb.refused", text = text.trim());
    let lengths = |vcb: &Vcb| match skraft_tools::vcb::read(vcb, text, units, &glam::DAffine3::IDENTITY)? {
        VcbValue::Lengths(v) => Ok(v),
        _ => Err(refused()),
    };
    let measure = measure_of(g, 0.0).ok_or_else(refused)?;
    let vcb = match &measure {
        Measure::Lengths(v) => Some(v),
        Measure::Scale(_) => None,
    };
    match (&g.kind, g.handle, vcb) {
        (ElementKind::Rect { min, max } | ElementKind::Image { min, max, .. }, Handle::Side(sx, sy), Some(vcb)) => {
            let v = lengths(vcb)?;
            let o = opposite(*min, *max, sx, sy);
            let (mut lo, mut hi) = (*min, *max);
            let mut k = 0;
            if sx != 0 {
                (lo.x, hi.x) = (o.x.min(o.x + v[k]), o.x.max(o.x + v[k]));
                k += 1;
            }
            if sy != 0 {
                (lo.y, hi.y) = (o.y.min(o.y + v[k]), o.y.max(o.y + v[k]));
            }
            if hi.x - lo.x <= 0.0 || hi.y - lo.y <= 0.0 {
                return Err(refused());
            }
            Ok(match &g.kind {
                ElementKind::Image { asset, .. } => ElementKind::Image { asset: asset.clone(), min: lo, max: hi },
                _ => ElementKind::Rect { min: lo, max: hi },
            })
        }
        (ElementKind::Line { from, to }, Handle::End(k), Some(vcb)) => {
            let (o, end) = line_ends(*from, *to, k);
            let new = match skraft_tools::vcb::read(vcb, text, units, &glam::DAffine3::IDENTITY)? {
                VcbValue::Point(p) => p.truncate(),
                VcbValue::Lengths(v) => o + (end - o).normalize_or(DVec2::X) * v[0],
                _ => return Err(refused()),
            };
            if new.distance(o) <= 0.0 {
                return Err(refused());
            }
            Ok(if k == 0 { ElementKind::Line { from: new, to: o } } else { ElementKind::Line { from: o, to: new } })
        }
        (ElementKind::Circle { center, .. }, Handle::Round(..), Some(vcb)) => {
            let radius = lengths(vcb)?[0].abs();
            if radius <= 0.0 {
                return Err(refused());
            }
            Ok(ElementKind::Circle { center: *center, radius })
        }
        (ElementKind::View(v), Handle::Scale(..), None) => match &v.kind {
            ViewKind::Base { subject, look, at, scale: old } => {
                let scale = parse_scale(text).ok_or_else(refused)?;
                let kind = ViewKind::Base { subject: subject.clone(), look: look.clone(), scale, at: *at };
                Ok(ElementKind::View(View { kind, crop: v.crop.map(|c| c.scaled(scale / old)), ..v.clone() }))
            }
            ViewKind::Projected { .. } => Err(refused()),
        },
        (kind @ ElementKind::Text { .. }, Handle::Size(..), Some(vcb)) => {
            let size = lengths(vcb)?[0].abs();
            if !(0.5..=200.0).contains(&size) {
                return Err(refused());
            }
            Ok(kind.with_text_size(Some(size), g.by.of_box(g.lo, g.hi)))
        }
        (kind @ ElementKind::PartsTable(_), Handle::Size(..), Some(vcb)) => {
            let size = lengths(vcb)?[0].abs();
            if !skraft_model::DIM_TEXT_RANGE.contains(&size) {
                return Err(refused());
            }
            Ok(kind.with_text_size(Some(size), g.by.of_box(g.lo, g.hi)))
        }
        (ElementKind::Dimension(dim), Handle::Dim, Some(vcb)) => {
            let d = lengths(vcb)?[0];
            let mut kind = dim.kind.clone();
            match kind.place_mut() {
                skraft_model::DimAt::Line(_, offset) => *offset = d,
                skraft_model::DimAt::Point(at) => *at = at.normalize_or(DVec2::X) * d.abs(),
            }
            Ok(ElementKind::Dimension(skraft_model::Dimension { kind, ..dim.clone() }))
        }
        _ => Err(refused()),
    }
}

/// The turn typed as `text` for grip `g` (radians), as seen on the sheet.
pub(super) fn typed_turn(g: &Grip, text: &str, units: &skraft_model::Units, level: f64) -> Result<f64, String> {
    let refused = || t!("drawing.vcb.refused", text = text.trim());
    let Some(Measure::Lengths(vcb)) = measure_of(g, level) else { return Err(refused()) };
    match skraft_tools::vcb::read(&vcb, text, units, &glam::DAffine3::IDENTITY)? {
        VcbValue::Angle(a) => Ok(a),
        _ => Err(refused()),
    }
}

/// The shape being drawn from `from` to `to` (a rectangle, a circle from its centre, a line), as
/// a grip on its moving corner, edge or end — what the measurements box measures and a value typed makes.
pub(super) fn sketch_grip(tool: SheetTool, from: DVec2, to: DVec2) -> Grip {
    let sign = |v: f64| if v < 0.0 { -1i8 } else { 1 };
    let (kind, handle) = match tool {
        SheetTool::Rect => {
            (ElementKind::Rect { min: from.min(to), max: from.max(to) }, Handle::Side(sign(to.x - from.x), sign(to.y - from.y)))
        }
        SheetTool::Circle => (ElementKind::Circle { center: from, radius: from.distance(to) }, Handle::Round(1, 0)),
        _ => (ElementKind::Line { from, to }, Handle::End(1)),
    };
    Grip {
        element: Id(0),
        handle,
        axes: DAffine2::IDENTITY,
        rotation: 0.0,
        start: to,
        from: to,
        kind,
        lo: from.min(to),
        hi: from.max(to),
        by: PaperAnchor::BottomLeft,
        line: None,
        mark: None,
    }
}
