//! Compositions on a sheet: made, entered, carried, ungrouped (docs/ui/drawing.md#compositions).

use super::*;

/// Where a composition carried lands on sheet `under`: the level open on the active sheet
/// (`level`: the sheet, what is open, its view), right on the sheet on another.
pub(super) fn carry_target(
    board: &Board,
    view: Paperview,
    level: Option<(Id, Container, Paperview)>,
    under: Id,
) -> Option<(Id, Container, Paperview)> {
    match level {
        Some(l) if l.0 == under => Some(l),
        _ => board.sheet(under).map(|s| (under, Container::Sheet(under), view.at(s.origin))),
    }
}

/// The composition dragged from the card: its outline at the pointer over a sheet, an occurrence
/// there, free, when the button is let go, that sheet becoming active; given up off the papers,
/// over a card, inside itself, or by Esc.
#[allow(clippy::too_many_arguments)]
pub(super) fn carry_composition(
    ui: &egui::Ui,
    e: &mut Editor,
    st: &mut SheetState,
    room: egui::Rect,
    board: &Board,
    view: Paperview,
    level: Option<(Id, Container, Paperview)>,
) {
    let Some(composition) = st.carried else { return };
    let ctx = ui.ctx();
    let (pos, down, esc) = ctx.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down(), i.key_pressed(egui::Key::Escape)));
    let d = e.document().drawing();
    if esc || d.composition(composition).is_none() {
        st.carried = None;
        return;
    }
    let over = pos.filter(|p| on_stage(ctx, room, *p));
    let target = over
        .and_then(|p| board.sheet_at(view.to_sheet(p)))
        .and_then(|under| carry_target(board, view, level, under))
        .filter(|(_, to, _)| !matches!(to, Container::Composition(x) if d.reaches(composition, *x)));
    // Outlined as the presentation it lands in projects its views.
    let projection = target.and_then(|(s, ..)| d.presentation_of(s)).map_or_else(|| st.projection(d), |p| p.projection);
    let Some(sketch) = st.library.sketch(ui.ctx(), e, composition, projection).cloned() else {
        if !down {
            st.carried = None;
        }
        return;
    };
    let at = over.zip(target).map(|(p, (_, _, lv))| lv.to_sheet(p) - (sketch.lo + sketch.hi) / 2.0);
    if let (Some(at), Some((_, _, lv))) = (at, target) {
        let stroke = egui::Stroke::new(1.0, ui.visuals().selection.stroke.color);
        let painter = ui.painter().with_clip_rect(room);
        painter
            .extend(sketch.segments.iter().map(|(a, b)| egui::Shape::line_segment([lv.to_screen(*a + at), lv.to_screen(*b + at)], stroke)));
    }
    if down {
        return;
    }
    st.carried = None;
    if let (Some(at), Some((sheet, to, _))) = (at, target) {
        let place = Place::at(at);
        let element = ElementKind::Occurrence(skraft_model::drawing::Occurrence::new(composition, place));
        // A failure is the editor's toast already.
        if let Ok(Some(o)) = e.apply(Operation::AddElement { to, anchor: None, element }) {
            if level.map(|l| l.0) != Some(sheet) {
                make_active(st, board, sheet);
            }
            st.selected = o.element.into_iter().collect();
        }
    }
}

/// The occurrences among them.
pub fn selected_occurrences<'a>(e: &'a Editor, st: &SheetState) -> Vec<(Id, &'a skraft_model::drawing::Occurrence)> {
    selection(e, st).into_iter().filter_map(|el| el.kind.occurrence().map(|i| (el.id, i))).collect()
}

/// The elements picked gathered into a composition placed there, picked.
pub fn compose_selected(e: &mut Editor, st: &mut SheetState) -> Result<(), String> {
    let elements: Vec<Id> = selection(e, st).iter().map(|el| el.id).collect();
    if elements.is_empty() {
        return Err(t!("drawing.no_view_selected"));
    }
    if let Some(o) = e.apply(Operation::GroupElements { elements, name: None })? {
        st.selected = o.element.into_iter().collect();
    }
    Ok(())
}

/// The occurrences picked replaced by what their compositions hold, picked.
pub fn ungroup_selected(e: &mut Editor, st: &mut SheetState) -> Result<(), String> {
    let ops: Vec<Operation> = selected_occurrences(e, st).iter().map(|(id, _)| Operation::UngroupOccurrence { occurrence: *id }).collect();
    let op = match ops.len() {
        0 => return Err(t!("drawing.no_view_selected")),
        1 => ops.into_iter().next().expect("one"),
        _ => Operation::Batch(ops),
    };
    if let Some(o) = e.apply(op)? {
        st.selected = o.elements;
    }
    Ok(())
}

/// The occurrences picked each given a composition of its own.
pub fn unique_selected(e: &mut Editor, st: &SheetState) -> Result<(), String> {
    let ops: Vec<Operation> =
        selected_occurrences(e, st).iter().map(|(id, _)| Operation::MakeOccurrenceUnique { occurrence: *id }).collect();
    match ops.len() {
        0 => Err(t!("drawing.no_view_selected")),
        1 => e.apply(ops.into_iter().next().expect("one")).map(|_| ()),
        _ => e.apply(Operation::Batch(ops)).map(|_| ()),
    }
}

/// The occurrence picked entered, its composition edited in place.
pub fn edit_selected(e: &Editor, st: &mut SheetState) -> Result<(), String> {
    let Some((id, _)) = selected_occurrences(e, st).first().copied() else { return Err(t!("drawing.no_view_selected")) };
    st.enter(id);
    Ok(())
}

/// Definition `composition` placed on the level open: where its first occurrence on a sheet is (a title
/// block at its corner), a little aside on the sheet already showing it.
pub(super) fn place_composition(e: &mut Editor, st: &mut SheetState, composition: Id) {
    let d = e.document().drawing();
    let Some(s) = st.shown(d) else { return };
    let Some(to) = st.container(d) else { return };
    let on = |list: &[skraft_model::Element]| {
        list.iter().find_map(|el| el.kind.occurrence().filter(|i| i.composition == composition).map(|i| (i.place, el.anchor)))
    };
    let elsewhere = || {
        d.sheets().find_map(|x| {
            let (place, anchor) = on(&x.elements)?;
            // As far from its anchor on this paper.
            let by = anchor.map_or(DVec2::ZERO, |a| a.on(s.paper) - a.on(x.paper));
            Some((Place { at: place.at + by, ..place }, anchor))
        })
    };
    let (place, anchor) = match on(d.elements_in(to).unwrap_or(&[])) {
        Some((p, anchor)) => (Place { at: p.at + DVec2::new(10.0, -10.0), ..p }, anchor),
        None => elsewhere().unwrap_or_else(|| (Place::at(s.paper.size() / 2.0), None)),
    };
    // A composition has no paper.
    let anchor = anchor.filter(|_| matches!(to, Container::Sheet(_)));
    let element = ElementKind::Occurrence(skraft_model::drawing::Occurrence::new(composition, place));
    if let Ok(Some(o)) = e.apply(Operation::AddElement { to, anchor, element }) {
        st.selected = o.element.into_iter().collect();
    }
}

/// A composition's outline in its axes, what stands for it in the card and while it is dragged:
/// its lines, its rectangles, a view's frame, a bar per line of text.
#[derive(Clone, Debug)]
pub struct Sketch {
    pub segments: Vec<(DVec2, DVec2)>,
    pub lo: DVec2,
    pub hi: DVec2,
}

impl Sketch {
    /// Its lines, as large as they fit in the middle of `rect`.
    pub fn paint_in(&self, painter: &egui::Painter, rect: egui::Rect, stroke: egui::Stroke) {
        let size = (self.hi - self.lo).max(DVec2::splat(1e-6));
        let scale = (rect.width() as f64 / size.x).min(rect.height() as f64 / size.y);
        let middle = (self.lo + self.hi) / 2.0;
        let at = |q: DVec2| rect.center() + egui::vec2(((q.x - middle.x) * scale) as f32, ((middle.y - q.y) * scale) as f32);
        painter.extend(self.segments.iter().map(|(a, b)| egui::Shape::line_segment([at(*a), at(*b)], stroke)));
    }
}

/// The outline of composition `id`, what is hidden left out; none when it shows nothing.
pub fn sketch_of(ctx: &egui::Context, e: &Editor, id: Id, projection: Projection) -> Option<Sketch> {
    let d = e.document().drawing();
    let mut views = ViewsCache::default();
    let mut s = Sketch { segments: Vec::new(), lo: DVec2::INFINITY, hi: DVec2::NEG_INFINITY };
    for p in d.placed_in(id, projection).iter().filter(|p| !p.hidden) {
        let (el, to) = (p.element, p.transform);
        let Some(extent) = extent_of(ctx, e, &mut views, el, projection) else { continue };
        let Some(((lo, hi), b)) = extent.through(DAffine2::IDENTITY).zip(extent.through(to)) else { continue };
        let corners = skraft_model::corners_through(to, (lo, hi));
        (s.lo, s.hi) = around((s.lo, s.hi), b);
        match &el.kind {
            ElementKind::Line { from, to: end } => s.segments.push((to.transform_point2(*from), to.transform_point2(*end))),
            ElementKind::Text { text, size, .. } => {
                for (k, line) in text.lines().enumerate() {
                    let y = lo.y + size * (0.5 + LINE_STEP_EM * (text.lines().count() - 1 - k) as f64);
                    let width = text_width(line, *size);
                    s.segments.push((to.transform_point2(DVec2::new(lo.x, y)), to.transform_point2(DVec2::new(lo.x + width, y))));
                }
            }
            ElementKind::Circle { center, radius } => {
                const SIDES: usize = 32;
                let on = |k: usize| {
                    let a = k as f64 / SIDES as f64 * std::f64::consts::TAU;
                    to.transform_point2(*center + DVec2::from_angle(a) * *radius)
                };
                s.segments.extend((0..SIDES).map(|k| (on(k), on(k + 1))));
            }
            ElementKind::Dimension(_) | ElementKind::Marks(_) => {}
            _ => s.segments.extend((0..4).map(|k| (corners[k], corners[(k + 1) % 4]))),
        }
    }
    (s.lo.x <= s.hi.x).then_some(s)
}
