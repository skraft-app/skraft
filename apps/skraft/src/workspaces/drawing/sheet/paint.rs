//! Painting the board and its sheets, their elements and aids.

use super::*;

/// Sheet millimetres (y up) to screen points, and back; drawing in the axes of what `place`
/// puts on the sheet (an occurrence's content).
#[derive(Clone, Copy)]
pub(super) struct Paperview {
    pub(super) centre: egui::Pos2,
    /// The board point at `centre`.
    pub(super) pan: DVec2,
    pub(super) zoom: f64,
    /// The sheet's origin on the board.
    pub(super) origin: DVec2,
    pub(super) place: DAffine2,
}

impl Paperview {
    pub(super) fn new(centre: egui::Pos2, pan: DVec2, zoom: f64) -> Self {
        Paperview { centre, pan, zoom, origin: DVec2::ZERO, place: DAffine2::IDENTITY }
    }
    /// This view drawing a sheet whose origin lies at `origin` on the board.
    pub(super) fn at(self, origin: DVec2) -> Self {
        Paperview { origin, ..self }
    }
    /// This view drawing in the axes `place` puts on the sheet.
    pub(super) fn placed(self, place: DAffine2) -> Self {
        Paperview { place, ..self }
    }
    /// This view drawing in axes `axes` of those it draws in.
    pub(super) fn within(self, axes: DAffine2) -> Self {
        self.placed(self.place * axes)
    }
    pub(super) fn to_screen(self, p: DVec2) -> egui::Pos2 {
        let d = (self.place.transform_point2(p) + self.origin - self.pan) * self.zoom;
        egui::pos2(self.centre.x + d.x as f32, self.centre.y - d.y as f32)
    }
    /// A screen point in the axes it draws in.
    pub(super) fn to_sheet(self, p: egui::Pos2) -> DVec2 {
        let on_sheet = self.pan - self.origin + DVec2::new((p.x - self.centre.x) as f64, (self.centre.y - p.y) as f64) / self.zoom;
        self.place.inverse().transform_point2(on_sheet)
    }
    /// The corners of box `a`–`b` on screen: its top left first, then clockwise.
    pub(super) fn quad(self, a: DVec2, b: DVec2) -> [egui::Pos2; 4] {
        let (lo, hi) = (a.min(b), a.max(b));
        [DVec2::new(lo.x, hi.y), hi, DVec2::new(hi.x, lo.y), lo].map(|p| self.to_screen(p))
    }
    /// What box `a`–`b` covers on screen.
    pub(super) fn rect(self, a: DVec2, b: DVec2) -> egui::Rect {
        egui::Rect::from_points(&self.quad(a, b))
    }
    /// Is what it draws turned?
    pub(super) fn turned(self) -> bool {
        self.place.matrix2.x_axis.y.abs() > 1e-12 || self.place.matrix2.x_axis.x < 0.0
    }
    /// How much what it draws is turned on screen (radians, the screen's y down); 0 when not.
    pub(super) fn angle(self) -> f32 {
        if self.turned() { -self.place.matrix2.x_axis.y.atan2(self.place.matrix2.x_axis.x) as f32 } else { 0.0 }
    }
}

/// A dimension that lost what it measures, on the paper.
pub(super) const PAPER_ERROR: egui::Color32 = egui::Color32::from_rgb(210, 40, 40);

/// A frame showing where a click would place a view.
pub(super) const GHOST_INK: egui::Color32 = egui::Color32::from_gray(120);

/// The colours of the sheet's aids, by the ground they stand on (docs/ui/drawing.md#the-board).
#[derive(Clone, Copy)]
pub(super) struct Aids {
    /// On the board, the view's ground of the mode: the active sheet's outline and name.
    pub(super) board: egui::Color32,
    /// A text on a fill of `board`.
    on_board: egui::Color32,
    /// A text right on the board.
    pub(super) text: egui::Color32,
    /// On the paper, white in either mode: what is picked, handles, what is being drawn.
    pub(super) paper: egui::Color32,
}

impl Aids {
    pub(super) fn of(theme: &Theme) -> Self {
        Aids {
            board: crate::kit::style::color(theme.ui.accent),
            on_board: crate::kit::style::color(theme.ui.panel),
            text: crate::kit::style::color(theme.ui.view_text),
            paper: crate::kit::style::color(theme.ui.paper_accent),
        }
    }
}

/// A sheet's white paper with its shadow, the active one outlined.
pub(super) fn draw_paper(painter: &egui::Painter, page: egui::Rect, active: Option<egui::Color32>) {
    painter.rect_filled(page.translate(egui::vec2(3.0, 4.0)), 0.0, egui::Color32::from_black_alpha(40));
    painter.rect_filled(page, 0.0, egui::Color32::WHITE);
    let stroke = active.map_or(egui::Stroke::new(1.0, egui::Color32::from_gray(160)), |accent| egui::Stroke::new(2.0, accent));
    painter.rect_stroke(page, 0.0, stroke, egui::StrokeKind::Outside);
}

/// The sheets other than `active`, as printed: clipped to their paper, without their views'
/// frames and names (docs/ui/drawing.md#the-active-sheet); those off the stage skipped. The
/// columns without a sheet say how to make one.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_other_sheets(
    painter: &egui::Painter,
    view: Paperview,
    board: &Board,
    aids: Aids,
    active: Option<Id>,
    e: &Editor,
    d: &Drawing,
    title: &str,
    ready: &HashMap<ViewSlot, crate::workspaces::drawing::sheet::ReadyPicture>,
    lines: &mut crate::workspaces::drawing::sheet::lines::LinesCache,
    views: &mut ViewsCache,
    wanted: &mut Vec<Wanted>,
) {
    let clip = painter.clip_rect();
    let mut asked = HashSet::new();
    for column in &board.columns {
        if column.sheets.is_empty() {
            let (lo, hi) = column.bounds();
            let r = view.rect(lo, hi);
            let ink = egui::Color32::from_gray(140);
            overlay::dashed_rect(painter, r, egui::Stroke::new(1.0, ink), overlay::FRAME);
            if r.width() >= 120.0 && r.height() >= 60.0 {
                let galley = painter.layout(t!("drawing.no_sheet_hint"), egui::FontId::proportional(12.0), ink, r.width() - 24.0);
                painter.galley(r.center() - galley.size() / 2.0, galley, ink);
            }
        }
        for s in &column.sheets {
            let pv = view.at(s.origin);
            let page = pv.rect(DVec2::ZERO, s.size);
            crate::kit::handles::publish(|| format!("sheet_paper:{}", s.id.0), page);
            if Some(s.id) == active || !clip.intersects(page) {
                continue;
            }
            draw_paper(painter, page, None);
            let on_paper = painter.with_clip_rect(clip.intersect(page));
            let placed = d.placed(s.id);
            let fields = fields_of(e, d, s.id, title, &placed);
            let level =
                Level { open: &[], place: DAffine2::IDENTITY, printed: true, accent: aids.paper, hovered: None, tied: &[], clear: None };
            draw_elements(&on_paper, &pv, e, d, s.id, &placed, level, &[], ready, lines, views, wanted, &mut asked, fields.as_ref());
        }
    }
}

/// A name centred above `bottom`, cut at `max` points wide.
fn board_name(painter: &egui::Painter, bottom: egui::Pos2, text: &str, size: f32, color: egui::Color32, max: f32) {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), egui::FontId::proportional(size), color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(max.max(1.0));
    let galley = painter.layout_job(job);
    painter.galley(bottom - egui::vec2(galley.size().x / 2.0, galley.size().y), galley, color);
}

/// The height of a marked presentation's name.
const COLUMN_PILL_PT: f32 = 22.0;

/// A marked column: its name on the selection colour, where an unmarked one stands, and a dotted
/// frame broken around it, whose sides stay within half the gap to the next column.
fn draw_marked_column(
    painter: &egui::Painter,
    view: Paperview,
    board: &Board,
    aids: Aids,
    column: &crate::workspaces::drawing::sheet::board::Column,
    name: &str,
    (above, room): (f32, f32),
) {
    let (lo, hi) = column.bounds();
    let r = view.rect(lo, hi);
    let zoom = view.zoom as f32;
    let margin = (board.gap as f32 * zoom * 0.5).max(6.0).min(board.column_gap as f32 * zoom * 0.45);
    let mut job = egui::text::LayoutJob::simple_singleline(name.to_owned(), egui::FontId::proportional(14.0), aids.on_board);
    job.wrap = egui::text::TextWrapping::truncate_at_width((room - 16.0).max(1.0));
    let galley = painter.layout_job(job);
    let middle = r.top() - above - galley.size().y / 2.0;
    let frame = egui::Rect::from_min_max(egui::pos2(r.left() - margin, middle), egui::pos2(r.right() + margin, r.bottom() + margin));
    let pill = egui::Rect::from_center_size(egui::pos2(frame.center().x, middle), egui::vec2(galley.size().x + 16.0, COLUMN_PILL_PT));
    let (left, right) = (pill.left().max(frame.left()), pill.right().min(frame.right()));
    let path = [
        egui::pos2(right, middle),
        frame.right_top(),
        frame.right_bottom(),
        frame.left_bottom(),
        frame.left_top(),
        egui::pos2(left, middle),
    ];
    overlay::dashed(painter, &path, egui::Stroke::new(1.5, aids.board), overlay::SELECTION);
    painter.rect_filled(pill, 4.0, aids.board);
    painter.galley(pill.center() - galley.size() / 2.0, galley, aids.on_board);
}

/// The presentations' names on top of their columns, the one of `marked` standing out, and the
/// sheets' above them while their gap has room.
pub(super) fn draw_names(
    painter: &egui::Painter,
    view: Paperview,
    board: &Board,
    aids: Aids,
    d: &Drawing,
    active: Option<Id>,
    marked: Option<Id>,
) {
    if view.zoom <= 0.0 {
        return;
    }
    let with_sheets = (board.gap * view.zoom) as f32 >= SHEET_NAME_PT;
    let zoom = view.zoom as f32;
    for column in &board.columns {
        if with_sheets {
            for s in &column.sheets {
                let Some(sheet) = d.sheet(s.id) else { continue };
                let top = view.to_screen(DVec2::new(s.origin.x + s.size.x / 2.0, s.max().y));
                let color = if Some(s.id) == active { aids.board } else { aids.text.gamma_multiply(0.7) };
                board_name(painter, top - egui::vec2(0.0, 3.0), &sheet.name, 11.0, color, s.size.x as f32 * zoom);
            }
        }
        let Some(p) = d.presentation(column.presentation) else { continue };
        let top = view.to_screen(DVec2::new(column.centre, 0.0));
        let above = if with_sheets { COLUMN_NAME_PT } else { 4.0 };
        let room = (column.width + board.column_gap) as f32 * zoom;
        if Some(column.presentation) == marked {
            draw_marked_column(painter, view, board, aids, column, &p.name, (above, room));
        } else {
            board_name(painter, top - egui::vec2(0.0, above), &p.name, 14.0, aids.text, room);
        }
    }
}

/// The outline of the box on `quad`, turned or not.
fn stroke_box(painter: &egui::Painter, pv: &Paperview, quad: [egui::Pos2; 4], stroke: egui::Stroke) {
    if pv.turned() {
        painter.add(egui::Shape::closed_line(quad.to_vec(), stroke));
    } else {
        painter.rect_stroke(egui::Rect::from_points(&quad), 0.0, stroke, egui::StrokeKind::Middle);
    }
}

/// The box of `text`, `size` millimetres high, in the app's fonts (paper millimetres): measured
/// large, where the rounding to pixels does not show, so that it is the same on the sheet at any
/// zoom and in the PDF.
pub fn text_box(ctx: &egui::Context, text: &str, size: f64) -> DVec2 {
    const LARGE: f32 = 100.0;
    let font = egui::FontId::proportional(LARGE);
    let r = ctx.fonts_mut(|f| f.layout_no_wrap(text.to_owned(), font, egui::Color32::BLACK).size());
    DVec2::new(r.x as f64, r.y as f64) * size / LARGE as f64
}

/// The line of a sheet's border or a view's, `width` millimetres wide, a point at least.
fn border_stroke(pv: &Paperview, width: f64, ink: egui::Color32) -> egui::Stroke {
    egui::Stroke::new((width * pv.zoom).max(1.0) as f32, ink)
}

/// The level edited: the occurrences entered, what takes their last composition's axes to the sheet.
#[derive(Clone, Copy)]
pub(super) struct Level<'a> {
    pub(super) open: &'a [Id],
    pub(super) place: DAffine2,
    /// A sheet drawn as printed: without its views' frames and names, nothing to pick.
    pub(super) printed: bool,
    /// Its views' frames and what is picked ([`Aids::paper`]).
    pub(super) accent: egui::Color32,
    /// What the pointer is over, right in the level: a view shows its frame dashed and its name.
    pub(super) hovered: Option<Id>,
    /// What is tied to the elements picked ([`SheetState::tied`]), outlined as if hovered.
    pub(super) tied: &'a [Id],
    /// What alone stays clear of the veil in the level, while a view is oriented.
    pub(super) clear: Option<&'a [Id]>,
}

impl Level<'_> {
    /// Is something under the veil?
    fn veiled(&self) -> bool {
        !self.open.is_empty() || self.clear.is_some()
    }

    /// Is `p` over it?
    fn above(&self, p: &skraft_model::Placed<'_>) -> bool {
        p.under(self.open).is_some_and(|id| self.clear.is_none_or(|c| c.contains(&id)))
    }
}

/// What [`draw_elements`] leaves for the pointer.
#[derive(Default)]
pub(super) struct Drawn {
    /// What a press lands on, bottom first: what is right in the level open, on screen.
    pub(super) frames: Vec<(Id, egui::Rect)>,
    /// The same in the level's axes, and in their own ([`Drawing::box_axes_of`]).
    pub(super) boxes: HashMap<Id, (DVec2, DVec2)>,
    pub(super) own: HashMap<Id, (DVec2, DVec2)>,
    /// Their own boxes on screen, of those turned on the sheet: their frame is the upright one around.
    pub(super) turned: HashMap<Id, [egui::Pos2; 4]>,
    /// All it shows there, a little wider: the box a click off leaves it.
    pub(super) level_box: Option<(DVec2, DVec2)>,
}

/// How far the box of the composition edited stands off what it shows (paper millimetres).
const LEVEL_MARGIN: f64 = 2.0;

/// What a sheet shows through its occurrences (docs/ui/drawing.md#compositions), bottom first: views as
/// their frames, named; texts, lines, rectangles; images as their frames for now. With a composition
/// entered (or a view oriented: it and what follows it are inside), what lies outside it first,
/// faded under a veil of the paper's white, then what it shows in its grey box. A press lands on what is right in the level, an occurrence whole by the
/// box of what it shows.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_elements(
    painter: &egui::Painter,
    pv: &Paperview,
    e: &Editor,
    d: &Drawing,
    sheet: Id,
    placed: &[skraft_model::Placed<'_>],
    level: Level<'_>,
    selected: &[Id],
    ready: &HashMap<ViewSlot, crate::workspaces::drawing::sheet::ReadyPicture>,
    lines: &mut crate::workspaces::drawing::sheet::lines::LinesCache,
    views: &mut ViewsCache,
    wanted: &mut Vec<Wanted>,
    // The views asked for so far: one placed twice asks for its picture once per slot.
    asked: &mut HashSet<ViewSlot>,
    fields: Option<&Fields<'_>>,
) -> Drawn {
    let mut out = Drawn::default();
    let Some(s) = d.sheet(sheet) else { return out };
    let ppp = painter.ctx().pixels_per_point();
    let paper_ink = egui::Color32::from_gray(30);
    let frame_ink = level.accent;
    let thin = egui::Stroke::new((super::THIN_MM * pv.zoom).max(1.0) as f32, paper_ink);
    let accent = egui::Stroke::new(2.0, frame_ink);
    let ink = Ink { painter, e, d, level, ready, fields, paper_ink, frame_ink, thin, accent, ppp };
    let mut pictures = Pictures { lines, views, wanted, asked };
    // Its frame, under what it holds.
    if let Some(b) = s.border {
        let m = DVec2::splat(b.margin);
        let stroke = border_stroke(pv, b.width, paper_ink);
        painter.rect_stroke(pv.rect(m, s.paper.size() - m), 0.0, stroke, egui::StrokeKind::Middle);
    }
    let list = d.opened(sheet, level.open).and_then(|(c, _)| d.elements_in(c)).unwrap_or(&[]);
    let tops: HashMap<Id, &skraft_model::Element> = list.iter().map(|el| (el.id, el)).collect();
    let to_level = level.place.inverse();
    let (outside, inside): (Vec<_>, Vec<_>) = placed.iter().partition(|p| !level.above(p));
    let mut boxes: Vec<(Id, egui::Rect)> = Vec::new();
    // What is outside, the veil (`None`), what is inside.
    for shown in outside.iter().map(|p| Some(*p)).chain([None]).chain(inside.iter().map(|p| Some(*p))) {
        let Some(shown) = shown else {
            if level.veiled() {
                painter.rect_filled(pv.rect(DVec2::ZERO, s.paper.size()), 0.0, egui::Color32::from_white_alpha(190));
            }
            continue;
        };
        // Hidden, itself or by an occurrence above it.
        if shown.hidden {
            continue;
        }
        let el = shown.element;
        let under = shown.under(level.open);
        // Picked: only what is right in the level (an occurrence is outlined whole, below).
        let alone = !level.printed && under.is_some() && shown.path.len() == level.open.len();
        let picked = alone && selected.contains(&el.id);
        let pv = pv.placed(shown.transform);
        let mark = Mark { alone, picked, hovered: alone && (level.hovered == Some(el.id) || level.tied.contains(&el.id)) };
        let drawn = match &el.kind {
            ElementKind::View(v) => draw_view(&ink, &mut pictures, &pv, shown, v, mark),
            ElementKind::Dimension(dim) => draw_dimension(&ink, pictures.views, &pv, shown, dim, mark),
            ElementKind::PartsTable(t) => Some(draw_parts_table(&ink, pictures.views, &pv, shown, t, mark)),
            ElementKind::Marks(m) => {
                let bubbles = draw_marks(&ink, pictures.views, &pv, shown, m, mark);
                // Each bubble picks them, not what is between them.
                if alone {
                    boxes.extend(bubbles.iter().map(|(r, _)| (el.id, *r)));
                    let all = Extent(bubbles.into_iter().flat_map(|(_, b)| b.0).collect());
                    out.own.extend(all.through(DAffine2::IDENTITY).map(|b| (el.id, b)));
                    out.boxes.extend(all.through(to_level * shown.transform).map(|b| (el.id, b)));
                    None
                } else {
                    bubbles.into_iter().reduce(|(r, a), (q, b)| (r.union(q), Extent([a.0, b.0].concat())))
                }
            }
            // `placed` goes through them.
            ElementKind::Occurrence(_) => None,
            other => Some(draw_figure(&ink, &pv, shown, other, mark)),
        };
        let Some((rect, extent)) = drawn else { continue };
        let Some(top) = under else { continue };
        // What one occurrence shows comes in a row.
        match boxes.last_mut() {
            Some((id, r)) if *id == top => *r = r.union(rect),
            _ => boxes.push((top, rect)),
        }
        // Its box in its own axes, and in the level's.
        let rel = to_level * shown.transform;
        let own = match tops.get(&top) {
            Some(el) if el.kind.occurrence().is_some() => extent.through(el.box_axes().inverse() * rel),
            _ => extent.through(DAffine2::IDENTITY),
        };
        let Some((own, b)) = own.zip(extent.through(rel)) else { continue };
        out.own.entry(top).and_modify(|b| *b = around(*b, own)).or_insert(own);
        out.boxes.entry(top).and_modify(|x| *x = around(*x, b)).or_insert(b);
        out.level_box = Some(out.level_box.map_or(b, |x| around(x, b)));
    }
    for (id, (lo, hi)) in &out.own {
        let own = pv.within(level.place * d.box_axes_of(*id));
        let boxed = tops.get(id).is_some_and(|el| el.kind.takes_turn() || matches!(el.kind, ElementKind::View(_)));
        if boxed && own.turned() {
            out.turned.insert(*id, own.quad(*lo, *hi));
        }
    }
    close_level(&ink, pv, selected, &tops, boxes, &mut out);
    out
}

/// After the elements, from the boxes of what the level's occurrences show (`boxes`): those
/// occurrences picked and named by them, the composition edited in its grey box; what a press
/// lands on, but the locked ones (drawn, not picked).
fn close_level(
    k: &Ink<'_>,
    pv: &Paperview,
    selected: &[Id],
    tops: &HashMap<Id, &skraft_model::Element>,
    mut boxes: Vec<(Id, egui::Rect)>,
    out: &mut Drawn,
) {
    let Ink { painter, level, accent, .. } = *k;
    for (id, r) in &boxes {
        if !level.printed && tops.get(id).is_some_and(|el| el.kind.occurrence().is_some()) {
            if selected.contains(id) {
                // The box its handle and its point are on, not its frame, a little wider for the press.
                if let Some((el, (lo, hi))) = tops.get(id).zip(out.own.get(id)) {
                    let own = pv.within(level.place * el.box_axes());
                    stroke_box(painter, &own, own.quad(*lo, *hi), accent);
                }
            }
            crate::kit::handles::publish(|| format!("sheet_element:{}", id.0), *r);
        }
    }
    if level.open.is_empty() {
        out.level_box = None;
    } else if let Some((lo, hi)) = out.level_box {
        let m = DVec2::splat(LEVEL_MARGIN);
        out.level_box = Some((lo - m, hi + m));
        let q = pv.placed(level.place).quad(lo - m, hi + m);
        overlay::dashed_quad(painter, q, egui::Stroke::new(1.0, egui::Color32::from_gray(130)), overlay::LEVEL);
    }
    boxes.retain(|(id, _)| tops.get(id).is_some_and(|el| !el.locked));
    out.frames = boxes;
}

/// What a sheet's elements are drawn with.
#[derive(Clone, Copy)]
struct Ink<'a> {
    painter: &'a egui::Painter,
    e: &'a Editor,
    d: &'a Drawing,
    level: Level<'a>,
    ready: &'a HashMap<ViewSlot, crate::workspaces::drawing::sheet::ReadyPicture>,
    fields: Option<&'a Fields<'a>>,
    /// What is drawn on the paper.
    paper_ink: egui::Color32,
    /// The views' frames and names.
    frame_ink: egui::Color32,
    thin: egui::Stroke,
    /// What is picked.
    accent: egui::Stroke,
    ppp: f32,
}

/// What a view's picture reads and asks for.
struct Pictures<'a> {
    lines: &'a mut crate::workspaces::drawing::sheet::lines::LinesCache,
    views: &'a mut ViewsCache,
    wanted: &'a mut Vec<Wanted>,
    /// The views asked for so far: one placed twice asks for its picture once per slot.
    asked: &'a mut HashSet<ViewSlot>,
}

/// How an element is marked on the active sheet.
#[derive(Clone, Copy)]
struct Mark {
    /// Right in the level open: it can be picked.
    alone: bool,
    /// It is.
    picked: bool,
    /// The pointer is over it, the select tool on, or it is tied to what is picked.
    hovered: bool,
}

/// A view: its picture as last drawn (asking for a new one when it is on screen), and on the
/// active sheet (docs/ui/drawing.md#views): picked, its frame solid, named with its scale;
/// hovered, its frame dashed, named; empty, its frame dashed and pale; else bare. Its rect on
/// screen and its box, none when it cannot be resolved.
fn draw_view(
    k: &Ink<'_>,
    p: &mut Pictures<'_>,
    pv: &Paperview,
    shown: &skraft_model::Placed<'_>,
    v: &skraft_model::View,
    Mark { alone, picked, hovered }: Mark,
) -> Option<(egui::Rect, Extent)> {
    let Ink { painter, e, d, level, ready, frame_ink, ppp, .. } = *k;
    let Pictures { lines, views, wanted, asked } = p;
    let el = shown.element;
    let r = d.resolve_as(el.id, shown.projection)?;
    let data = views.get(e, el.id, &r);
    let (lo, hi) = frame_of(&r, data.bx3.map(|(lo, hi)| (lo.truncate(), hi.truncate())));
    let quad = pv.quad(lo, hi);
    let rect = egui::Rect::from_points(&quad);
    // Its picture — its parts rendered, its lines over them, as the style says — as
    // last drawn, under its frame.
    let slot = slot_of(el.id, v, shown.projection);
    if let Some(got) = ready.get(&slot) {
        // As large as the frame it was drawn for, past it by its margin.
        let (middle, half) = ((lo + hi) / 2.0, got.frame / 2.0 + DVec2::splat(got.margin));
        draw_picture(painter, got.texture, pv.quad(middle - half, middle + half));
    }
    let seen = painter.clip_rect().intersects(rect);
    // Its lines: none while they are on their way. Under a gesture, computed with it.
    // A view without lines needs them all the same to tell the holes it shows.
    let got = if !seen || !(v.style.lines() || v.centre_lines) {
        None
    } else if !std::ptr::eq(d, e.document().drawing()) {
        lines.now(slot, data.lines.as_ref())
    } else {
        let (got, busy) = lines.get(slot, data.lines.as_ref(), !level.printed);
        if busy {
            painter.ctx().request_repaint_after(std::time::Duration::from_millis(50));
        }
        got
    };
    let (known, got) = (got.clone(), got.filter(|_| v.style.lines()));
    let size = (hi - lo) * pv.zoom;
    let frame = egui::vec2(size.x as f32, size.y as f32);
    // Its picture stretched past its largest: its lines drawn on screen, sharp, instead.
    let on_screen = stretched(frame, ppp);
    if seen
        && asked.insert(slot)
        && let Some(w) = wanted_picture(slot, v.style, v.transparent, v.tangent_edges, &r, &data, got.clone(), on_screen, frame, ppp)
    {
        wanted.push(w);
    }
    if let (true, Some(l), Some(centre)) = (on_screen && v.style.lines(), &got, data.centre()) {
        let sight = skraft_model::drawing::dims::Sight::of(&r, centre);
        draw_lines(painter, pv, &sight, (lo, hi), l, v.style.hidden_lines(), v.tangent_edges);
    }
    if let (true, Some(centre)) = (seen && v.centre_lines, data.centre()) {
        let axes = data.axes.get_or_init(|| super::centre_lines::axes_of(&data.placed, &r));
        let sight = skraft_model::drawing::dims::Sight::of(&r, centre);
        let clip = r.crop.map(|_| (lo, hi));
        let look = crate::workspaces::drawing::sheet::StrokeLook::of(skraft_tools::hidden_lines::Stroke::Thin);
        let pen = egui::Stroke::new(screen_widths(pv.zoom).1, egui::Color32::from_gray(look.grey()));
        for s in super::centre_lines::strokes(axes, &sight, v.style.hidden_lines(), known.as_deref(), clip) {
            painter.line_segment(s.map(|q| pv.to_screen(q)), pen);
        }
    }
    // Its border, on its frame.
    if let Some(width) = v.border.filter(|_| data.bx3.is_some()) {
        stroke_box(painter, pv, quad, border_stroke(pv, width, k.paper_ink));
    }
    if !level.printed {
        let empty = data.bx3.is_none();
        if picked {
            stroke_box(painter, pv, quad, egui::Stroke::new(2.0, frame_ink));
        } else if hovered {
            overlay::dashed_quad(painter, quad, egui::Stroke::new(1.0, frame_ink), overlay::FRAME);
        } else if empty {
            // Nothing to show: a trace to find it by.
            overlay::dashed_quad(painter, quad, egui::Stroke::new(1.0, frame_ink.gamma_multiply(0.35)), overlay::FRAME);
        }
        if picked || hovered {
            let angle = pv.angle();
            let label = quad[0] + egui::emath::Rot2::from_angle(angle) * egui::vec2(0.0, -2.0);
            let name = if picked {
                let shown_scale = if r.perspective.is_some() { t!("drawing.no_scale") } else { scale_label(r.scale) };
                format!("{} · {}", v.name, shown_scale)
            } else {
                v.name.clone()
            };
            overlay::turned_text(painter, label, angle, name, egui::FontId::proportional(11.0), frame_ink);
        }
    }
    if alone {
        crate::kit::handles::publish(|| format!("sheet_view:{}", el.id.0), rect);
    }
    Some((rect, Extent::boxed((lo, hi))))
}

/// A view's lines (`lines`, `sight` putting them on the sheet) drawn on screen over its picture,
/// within its frame `lo`–`hi` (sheet millimetres) and the painter's clip: the visible ones nearly
/// black, its tangent joins as `tangent` says, the hidden ones (`hidden`: *Lines*) grey and
/// dashed, as its picture draws them, their widths capped on screen (`screen_widths`).
#[allow(clippy::too_many_arguments)]
fn draw_lines(
    painter: &egui::Painter,
    pv: &Paperview,
    sight: &skraft_model::drawing::dims::Sight,
    (lo, hi): (DVec2, DVec2),
    lines: &skraft_tools::hidden_lines::ViewLines,
    hidden: bool,
    tangent: skraft_model::TangentEdges,
) {
    let (width, hidden_width) = screen_widths(pv.zoom);
    let [on, off] = hidden_dash(hidden_width as f64).map(|l| l as f32);
    let clip = painter.clip_rect().expand(2.0);
    // Each polyline's runs within the frame and the clip, on screen.
    let runs = |line: &[DVec2], out: &mut Vec<Vec<egui::Pos2>>| {
        let mut run: Vec<egui::Pos2> = Vec::new();
        for w in line.windows(2) {
            let kept = clip_segment(sight.line_point(w[0]), sight.line_point(w[1]), lo, hi)
                .map(|(a, b)| (pv.to_screen(a), pv.to_screen(b)))
                .filter(|(a, b)| clip.intersects(egui::Rect::from_two_pos(*a, *b)));
            match kept {
                Some((a, b)) if run.last().is_some_and(|l| l.distance(a) < 1e-3) => run.push(b),
                Some((a, b)) => {
                    if run.len() > 1 {
                        out.push(std::mem::take(&mut run));
                    }
                    run = vec![a, b];
                }
                None => {
                    if run.len() > 1 {
                        out.push(std::mem::take(&mut run));
                    }
                    run.clear();
                }
            }
        }
        if run.len() > 1 {
            out.push(run);
        }
    };
    let mut out = Vec::new();
    for (stroke, line) in lines.strokes(tangent, hidden) {
        let look = crate::workspaces::drawing::sheet::StrokeLook::of(stroke);
        let pen = egui::Stroke::new(if look.thin { hidden_width } else { width }, egui::Color32::from_gray(look.grey()));
        runs(line, &mut out);
        for run in out.drain(..) {
            if look.dashed {
                overlay::dashed(painter, &run, pen, overlay::Dash { on, off });
            } else {
                painter.add(egui::Shape::line(run, pen));
            }
        }
    }
}

/// The part of segment `a`–`b` within the box `lo`–`hi` (Liang–Barsky); none outside.
pub(super) fn clip_segment(a: DVec2, b: DVec2, lo: DVec2, hi: DVec2) -> Option<(DVec2, DVec2)> {
    let d = b - a;
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for k in 0..2 {
        for (p, q) in [(-d[k], a[k] - lo[k]), (d[k], hi[k] - a[k])] {
            if p == 0.0 {
                if q < 0.0 {
                    return None;
                }
            } else {
                let t = q / p;
                if p < 0.0 {
                    t0 = t0.max(t);
                } else {
                    t1 = t1.min(t);
                }
            }
        }
    }
    (t0 < t1).then(|| (a + d * t0, a + d * t1))
}

/// A dimension, read on its view; not drawn when a point it measures is behind a perspective's
/// eye.
fn draw_dimension(
    k: &Ink<'_>,
    views: &mut ViewsCache,
    pv: &Paperview,
    shown: &skraft_model::Placed<'_>,
    dim: &skraft_model::Dimension,
    Mark { alone, picked, .. }: Mark,
) -> Option<(egui::Rect, Extent)> {
    let Ink { painter, e, d, accent, .. } = *k;
    let el = shown.element;
    let r = d.resolve_as(dim.view, shown.projection)?;
    let shape = views.dim(e, el.id, dim, &r)?;
    if !shape.drawn() {
        return None;
    }
    let rect = draw_dim(painter, pv, &shape);
    if picked {
        painter.rect_stroke(rect, 0.0, accent, egui::StrokeKind::Middle);
    }
    if alone {
        crate::kit::handles::publish(|| format!("sheet_element:{}", el.id.0), rect);
    }
    Some((rect, Extent::points(shape.points())))
}

/// A view's parts list; picked, outlined on its box.
fn draw_parts_table(
    k: &Ink<'_>,
    views: &mut ViewsCache,
    pv: &Paperview,
    shown: &skraft_model::Placed<'_>,
    t: &skraft_model::PartsTable,
    Mark { alone, picked, hovered }: Mark,
) -> (egui::Rect, Extent) {
    let Ink { painter, e, d, accent, .. } = *k;
    let laid = views.parts.table(painter.ctx(), e, d, t);
    laid.draw(&mut SheetCanvas { painter, pv: *pv, at: laid.top_left(t), scale: laid.scale });
    let (lo, hi) = laid.bounds(t);
    let r = pv.rect(lo, hi);
    if picked {
        stroke_box(painter, pv, pv.quad(lo, hi), accent);
    } else if hovered {
        overlay::dashed_quad(painter, pv.quad(lo, hi), egui::Stroke::new(1.0, accent.color), overlay::SELECTION);
    }
    if alone {
        crate::kit::handles::publish(|| format!("sheet_element:{}", shown.element.id.0), r);
    }
    (r, Extent::boxed((lo, hi)))
}

/// A view's part marks: each bubble's box, on screen and in its axes; picked, the bubbles
/// outlined.
fn draw_marks(
    k: &Ink<'_>,
    views: &mut ViewsCache,
    pv: &Paperview,
    shown: &skraft_model::Placed<'_>,
    m: &skraft_model::Marks,
    Mark { alone, picked, hovered }: Mark,
) -> Vec<(egui::Rect, Extent)> {
    let Ink { painter, e, d, accent, .. } = *k;
    let Some(marks) = views.marks(e, d, m, shown.projection) else { return Vec::new() };
    marks.draw(&mut SheetCanvas { painter, pv: *pv, at: marks.origin, scale: marks.scale() }, e);
    let mut out = Vec::new();
    for (n, x) in marks.marks.iter().enumerate() {
        let (at, half) = (marks.origin + x.at, x.size / 2.0);
        let b = (at - half, at + half);
        let r = pv.rect(b.0, b.1);
        if picked || hovered {
            let stroke = if picked { accent } else { egui::Stroke::new(1.0, accent.color) };
            if x.round {
                painter.circle_stroke(pv.to_screen(at), (half.x * pv.zoom) as f32, stroke);
            } else {
                stroke_box(painter, pv, pv.quad(b.0, b.1), stroke);
            }
        }
        if alone {
            crate::kit::handles::publish(|| format!("sheet_mark:{}:{n}", shown.element.id.0), r);
        }
        out.push((r, mark_extent(marks.origin, x)));
    }
    out
}

/// A text, a line, a rectangle, a circle, an image (its frame for now); picked, outlined on
/// its box as a view's frame.
fn draw_figure(
    k: &Ink<'_>,
    pv: &Paperview,
    shown: &skraft_model::Placed<'_>,
    kind: &ElementKind,
    Mark { alone, picked, .. }: Mark,
) -> (egui::Rect, Extent) {
    let Ink { painter, fields, paper_ink, thin, accent, .. } = *k;
    let (r, b) = match kind {
        ElementKind::Text { at, text, size, by } => {
            let words = fields.map_or_else(|| text.clone(), |f| f.fill(text, &shown.path));
            let font = egui::FontId::proportional((size * pv.zoom).max(1.0) as f32);
            // Not its size on screen, rounded to pixels: its place would read otherwise at each zoom.
            let on_paper = text_box(painter.ctx(), &words, *size);
            let at = *at - by.of_box(DVec2::ZERO, on_paper);
            let (r, _) = overlay::turned_text(painter, pv.to_screen(at), pv.angle(), words, font, paper_ink);
            (r, (at, at + on_paper))
        }
        ElementKind::Line { from, to } => {
            let (a, b) = (pv.to_screen(*from), pv.to_screen(*to));
            painter.line_segment([a, b], thin);
            (egui::Rect::from_two_pos(a, b).expand(3.0), (from.min(*to), from.max(*to)))
        }
        ElementKind::Rect { min, max } => {
            let quad = pv.quad(*min, *max);
            stroke_box(painter, pv, quad, thin);
            (egui::Rect::from_points(&quad), (*min, *max))
        }
        ElementKind::Circle { center, radius } => {
            let (c, r) = (pv.to_screen(*center), (*radius * pv.zoom) as f32);
            painter.circle_stroke(c, r, thin);
            let half = DVec2::splat(*radius);
            (egui::Rect::from_center_size(c, egui::Vec2::splat(2.0 * r)), (*center - half, *center + half))
        }
        ElementKind::Image { min, max, .. } => {
            let quad = pv.quad(*min, *max);
            stroke_box(painter, pv, quad, thin);
            painter.line_segment([quad[0], quad[2]], thin);
            painter.line_segment([quad[3], quad[1]], thin);
            (egui::Rect::from_points(&quad), (*min, *max))
        }
        ElementKind::View(_)
        | ElementKind::Dimension(_)
        | ElementKind::PartsTable(_)
        | ElementKind::Marks(_)
        | ElementKind::Occurrence(_) => {
            unreachable!()
        }
    };
    if picked {
        stroke_box(painter, pv, pv.quad(b.0, b.1), accent);
    }
    if alone {
        crate::kit::handles::publish(|| format!("sheet_element:{}", shown.element.id.0), r);
    }
    (r, Extent::of_figure(kind, b))
}
