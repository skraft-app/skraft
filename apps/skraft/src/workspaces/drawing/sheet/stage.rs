//! The stage: the board on screen, its camera, and what the pointer does on it.

use super::*;
use crate::kit::scroll::Reversed;

/// The least room (points, each way) the sheet is framed in.
const MIN_FIT_ROOM: f32 = 160.0;

/// Above the board's top when it is framed: the presentations' and the first sheets' names.
const NAMES_PT: f32 = 54.0;

/// A sheet's name needs this much gap above it (points).
pub(super) const SHEET_NAME_PT: f32 = 18.0;

/// How far above its column's top a presentation's name stands, past the first sheet's name.
pub(super) const COLUMN_NAME_PT: f32 = 28.0;

/// A sheet with less than this share of it in the room counts as off screen.
const REVEAL_SHARE: f32 = 0.25;

/// The camera keeps the active sheet where it is on screen when the layout moves it; a sheet
/// made active otherwise than by a click on it (a new one, the last one deleted) is brought on
/// screen.
pub(super) fn follow_active(st: &mut SheetState, board: &Board, active: Option<Id>) {
    let now = active.and_then(|id| board.sheet(id)).map(|s| (s.id, s.origin));
    match (st.follow, now) {
        (Some((was, from)), Some((id, to))) if was == id => st.pan += to - from,
        (_, Some((id, _))) if st.framing.is_none() => st.framing = Some(Framing::Reveal(id)),
        _ => {}
    }
    st.follow = now;
}

/// What was asked to be framed, in `room` (what the panels leave of `stage`); asked again while
/// that room is not `known` yet.
fn apply_framing(st: &mut SheetState, board: &Board, known: bool, room: egui::Rect, stage: egui::Rect) {
    let Some(framing) = st.framing else { return };
    let (target, names) = match framing {
        Framing::Board => (board.bounds(), true),
        Framing::Sheet(id) => (board.sheet(id).map(|s| (s.origin, s.max())), false),
        Framing::Column(id) => (board.column(id).map(Column::bounds), true),
        Framing::Reveal(id) => {
            let Some(s) = board.sheet(id) else {
                st.framing = None;
                return;
            };
            let page = Paperview::new(stage.center(), st.pan, st.zoom).rect(s.origin, s.max());
            let seen = page.intersect(room);
            if st.zoom > 0.0 && seen.is_positive() && seen.area() >= page.area() * REVEAL_SHARE {
                st.framing = None;
                return;
            }
            (Some((s.origin, s.max())), false)
        }
    };
    if known {
        st.framing = None;
    }
    let Some((lo, hi)) = target else { return };
    let room = if names { egui::Rect::from_min_max(room.min + egui::vec2(0.0, NAMES_PT.min(room.height() / 2.0)), room.max) } else { room };
    let size = (hi - lo).max(DVec2::splat(1.0));
    st.zoom = (room.width() as f64 / (size.x * FIT_MARGIN)).min(room.height() as f64 / (size.y * FIT_MARGIN));
    // Its centre at the room's.
    let shift = room.center() - stage.center();
    st.pan = (lo + hi) / 2.0 - DVec2::new(shift.x as f64, -shift.y as f64) / st.zoom;
}

/// The middle or right button's drag and a trackpad's two fingers pan the board, the wheel (or a
/// trackpad's pinch) zooms about the pointer; on a touch screen, two fingers pan it and pinch it
/// about their middle, one from nothing with the select tool pans it.
fn move_camera(
    ui: &egui::Ui,
    response: &egui::Response,
    st: &mut SheetState,
    centre: egui::Pos2,
    pinch: Option<crate::kit::touch::Pinch>,
    reversed: Reversed,
) {
    if st.zoom <= 0.0 {
        return;
    }
    let scroll = crate::kit::scroll::stage_scroll(ui.ctx(), reversed);
    // The board follows a move of `d` points.
    let pan_by = |st: &mut SheetState, d: egui::Vec2| st.pan -= DVec2::new(d.x as f64, -d.y as f64) / st.zoom;
    // The board's point under `at` stays there as the zoom changes by `factor`.
    let zoom_about = |st: &mut SheetState, at: egui::Pos2, factor: f64| {
        let under = Paperview::new(centre, st.pan, st.zoom).to_sheet(at);
        st.zoom = (st.zoom * factor).clamp(0.01, 200.0);
        st.pan = under - DVec2::new((at.x - centre.x) as f64, (centre.y - at.y) as f64) / st.zoom;
    };
    if let Some(p) = pinch {
        pan_by(st, p.translation);
        zoom_about(st, p.center, p.zoom as f64);
        return;
    }
    if st.finger_pan && !response.dragged_by(egui::PointerButton::Primary) {
        st.finger_pan = false;
    }
    let buttons = [egui::PointerButton::Middle, egui::PointerButton::Secondary];
    if buttons.into_iter().any(|b| response.dragged_by(b)) || (st.finger_pan && response.dragged_by(egui::PointerButton::Primary)) {
        pan_by(st, response.drag_delta());
    }
    // A touch's zoom is the pinch's, above.
    if ui.input(|i| i.any_touches()) {
        return;
    }
    if let Some(at) = response.hover_pos() {
        pan_by(st, scroll.fingers);
        let pinch = crate::kit::scroll::zoom(ui.ctx(), reversed);
        let factor = (scroll.wheel as f64 * 0.002).exp() * pinch as f64;
        if factor != 1.0 {
            zoom_about(st, at, factor);
        }
    }
}

/// A click on another sheet makes it active, the camera still, and a double click frames it
/// (docs/ui/drawing.md#the-active-sheet); a drag from it makes it active and goes on there. Not
/// while a tool is under way, nor over what the active sheet shows past its paper. Was the click
/// taken?
pub(super) fn activate(response: &egui::Response, st: &mut SheetState, board: &Board, centre: egui::Pos2, active: Option<Id>) -> bool {
    if st.zoom <= 0.0 {
        return false;
    }
    let view = Paperview::new(centre, st.pan, st.zoom);
    let under_way = st.sketch.is_some() || !st.picks.is_empty() || matches!(st.tool, SheetTool::Project { .. });
    let other = |st: &SheetState, p: egui::Pos2| {
        if st.frames.iter().any(|(_, r)| r.expand(GRIP_PT).contains(p)) {
            return None;
        }
        board.sheet_at(view.to_sheet(p)).filter(|s| Some(*s) != active)
    };
    if response.clicked() {
        let first = st.activated.take();
        let at = response.interact_pointer_pos();
        let under = if under_way { None } else { at.and_then(|p| other(st, p)) };
        if response.double_clicked() {
            // Its first click made it active; or both came within one frame.
            if first.is_some() && at.and_then(|p| board.sheet_at(view.to_sheet(p))) == first {
                st.framing = first.map(Framing::Sheet);
                return true;
            }
            if let Some(id) = under {
                make_active(st, board, id);
                st.framing = Some(Framing::Sheet(id));
                return true;
            }
        }
        if let Some(id) = under {
            make_active(st, board, id);
            st.activated = Some(id);
            return true;
        }
    } else if response.drag_started_by(egui::PointerButton::Primary)
        && !under_way
        && let Some(id) = response.ctx.input(|i| i.pointer.press_origin()).and_then(|p| other(st, p))
    {
        make_active(st, board, id);
    }
    false
}

/// The stage: the board of every sheet over `rect`, the active one edited, panned (a drag, a
/// trackpad's two fingers) and zoomed (the wheel, about the pointer); what is framed is framed in `fit`, what the ribbon and
/// the side panels leave free: none while it is not known yet. `nav`: the navigation
/// preferences.
#[allow(clippy::too_many_arguments)]
pub fn ui(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    fit: Option<egui::Rect>,
    e: &mut Editor,
    st: &mut SheetState,
    lines: &mut crate::workspaces::drawing::sheet::lines::LinesCache,
    theme: &Theme,
    ready: &HashMap<ViewSlot, crate::workspaces::drawing::sheet::ReadyPicture>,
    title: &str,
    nav: &crate::prefs::Navigation,
) -> Vec<Wanted> {
    let mut wanted = Vec::new();
    let ink = crate::kit::style::color(theme.ui.view_text);
    let aids = Aids::of(theme);
    ui.painter().rect_filled(rect, 0.0, crate::kit::style::color(theme.ui.view));
    crate::kit::handles::publish(|| "sheet".into(), rect);
    let paper_room = rect;
    let centre = paper_room.center();
    if let Some(ask) = st.asked.take() {
        run_ask(ui.ctx(), e, st, ask, centre);
    }
    // Framed in what the panels leave; if they leave next to nothing, in the whole stage.
    let fit_room = fit.filter(|r| r.width() >= MIN_FIT_ROOM && r.height() >= MIN_FIT_ROOM).unwrap_or(rect);
    let board = Board::of(e.document().drawing());
    // Two fingers navigate: the stage's tools sense nothing of them (docs/ui/touch.md).
    let (fingers, pinch) = st.touch.update(ui, paper_room);
    let sense = if fingers { egui::Sense::hover() } else { egui::Sense::click_and_drag() };
    let response = ui.interact(paper_room, egui::Id::unique("sheet_stage"), sense);
    if st.zoom <= 0.0 {
        st.framing = Some(Framing::Board);
    }
    let active = st.shown(e.document().drawing()).map(|s| s.id);
    follow_active(st, &board, active);
    apply_framing(st, &board, fit.is_some(), fit_room, paper_room);
    // Two fingers over the view active are its own.
    let on_view = |p: &crate::kit::touch::Pinch| st.oriented().is_some_and(|f| f.window.contains(p.center));
    let (view_pinch, pinch) = if pinch.as_ref().is_some_and(on_view) { (pinch, None) } else { (None, pinch) };
    let hand = framer::Hand { nav, fingers, pinch: view_pinch };
    move_camera(ui, &response, st, centre, pinch, nav.zoom_reversed());
    // A click that made another sheet active, or framed it, is not the tool's.
    let taken = activate(&response, st, &board, centre, active);
    let (clicked, double) = (response.clicked() && !taken, response.double_clicked() && !taken);
    let shown = st.shown(e.document().drawing()).map(|s| (s.id, s.paper));
    let painter = ui.painter().with_clip_rect(paper_room);
    let marked = st.presentation(e.document().drawing()).map(|p| p.id);
    // What the other sheets ask for, after what the active one does.
    let mut others = Vec::new();
    let stage = Stage {
        painter: &painter,
        response: &response,
        board: &board,
        theme,
        aids,
        ready,
        title,
        paper_room,
        fit_room,
        hand,
        centre,
        clicked,
        double,
    };
    if let Some((id, paper)) = shown {
        let mut out = Asks { lines: &mut *lines, wanted: &mut wanted, others: &mut others };
        active_sheet(ui, e, st, stage, (id, paper), &mut out);
    } else {
        framer::close(e, st);
        let view = Paperview::new(centre, st.pan, st.zoom);
        draw_other_sheets(&painter, view, &board, aids, None, e, e.document().drawing(), title, ready, lines, &mut st.views, &mut others);
        carry_composition(ui, e, st, paper_room, &board, view, None);
        if board.columns.is_empty() {
            // Wrapped in a narrow stage (a phone's), centred line by line.
            let room = fit.unwrap_or(rect);
            let mut job =
                egui::text::LayoutJob::simple(t!("drawing.no_sheet_hint"), egui::FontId::proportional(14.0), ink, room.width() - 32.0);
            job.halign = egui::Align::Center;
            let galley = ui.painter().layout_job(job);
            ui.painter().galley(room.center() - egui::vec2(0.0, galley.size().y / 2.0), galley, ink);
        }
        if double {
            st.refit();
        }
    }
    wanted.append(&mut others);
    // The lines of views gone forgotten; those asked for this frame started, the active sheet's
    // first.
    let views: HashSet<Id> = e.document().drawing().view_ids().collect();
    lines.retain(&views);
    lines.start();
    // Asked during this frame (a double click): done at the next, with no input to wake it.
    if st.framing.is_some() {
        ui.ctx().request_repaint();
    }
    draw_names(&painter, Paperview::new(centre, st.pan, st.zoom), &board, aids, e.document().drawing(), shown.map(|s| s.0), marked);
    wanted
}

/// What a frame of the stage draws with.
#[derive(Clone, Copy)]
struct Stage<'a> {
    painter: &'a egui::Painter,
    response: &'a egui::Response,
    board: &'a Board,
    theme: &'a Theme,
    aids: Aids,
    ready: &'a HashMap<ViewSlot, crate::workspaces::drawing::sheet::ReadyPicture>,
    title: &'a str,
    paper_room: egui::Rect,
    /// What the panels leave of it.
    fit_room: egui::Rect,
    /// The gestures, for the view active.
    hand: framer::Hand<'a>,
    centre: egui::Pos2,
    /// A click or a double click that is the tool's (not one that made a sheet active).
    clicked: bool,
    double: bool,
}

/// What the frame asks for: the views' lines, the pictures of the active sheet and the others'.
struct Asks<'a> {
    lines: &'a mut crate::workspaces::drawing::sheet::lines::LinesCache,
    wanted: &'a mut Vec<Wanted>,
    others: &'a mut Vec<Wanted>,
}

/// The active sheet at this frame.
#[derive(Clone, Copy)]
struct OnSheet<'a> {
    stage: Stage<'a>,
    id: Id,
    paper: Paper,
    /// The level open, and what takes its axes to the sheet.
    to: Container,
    place: DAffine2,
    projection: Projection,
    pv: Paperview,
    /// In the axes of the level open: what is picked, moved and drawn there.
    lv: Paperview,
    pointer: Option<egui::Pos2>,
    shift: bool,
    grid: f64,
}

impl OnSheet<'_> {
    /// How much the level open is turned on the sheet.
    fn turn(&self) -> f64 {
        self.place.matrix2.x_axis.to_angle()
    }

    /// A handle's point, in its element's axes: where it aims, else as far as the pointer went.
    fn grip_to(&self, aim: Option<Aim>, g: &Grip, p: egui::Pos2) -> DVec2 {
        aim.map_or_else(
            || {
                let q = g.target(self.lv.within(g.axes).to_sheet(p));
                if matches!(g.handle, Handle::Size(..)) { top_on_grid(q, self.place * g.axes, self.grid) } else { q }
            },
            |a| a.at,
        )
    }
}

/// The drawing as shown: `preview` while something is dragged.
fn shown_drawing<'a>(preview: &'a Option<Drawing>, e: &'a Editor) -> &'a Drawing {
    preview.as_ref().unwrap_or_else(|| e.document().drawing())
}

/// A frame of the active sheet: what the pointer did, then what is drawn, then the tool.
fn active_sheet(ui: &mut egui::Ui, e: &mut Editor, st: &mut SheetState, stage: Stage<'_>, (id, paper): (Id, Paper), out: &mut Asks<'_>) {
    let Stage { painter, response, board, aids, ready, title, paper_room, centre, .. } = stage;
    let origin = board.sheet(id).map_or(DVec2::ZERO, |s| s.origin);
    st.current = Some(id);
    let (to, place, projection) = open_level(e, st, id);
    let pv = Paperview::new(centre, st.pan, st.zoom).at(origin);
    // In the axes of the level open: what is picked, moved and drawn there.
    let lv = pv.placed(place);
    framer::steer(ui, e, st, lv, paper_room, stage.fit_room, stage.hand);
    // A press with Select on an element drags the selection (it alone when it was not in
    // it), elsewhere draws a selection rectangle; with Rectangle, Circle or Line it starts
    // the shape. The middle or right button's drag pans.
    let pointer = response.interact_pointer_pos().or(response.hover_pos());
    let shift = ui.input(|i| i.modifiers.shift);
    st.pointer = pointer;
    let paper_grid = e.document().drawing().sheet(id).map_or(0.0, |s| s.grid);
    let s = OnSheet { stage, id, paper, to, place, projection, pv, lv, pointer, shift, grid: paper_grid };
    start_drag(ui, e, st, &s);
    let aim = aim_now(e, st, &s);
    measure_now(e, st, &s, aim);
    let (drop_on, offset, move_aim) = drag_offset(ui, e, st, &s);
    end_drags(ui, e, st, &s, aim, (drop_on, offset));
    finish_sketch(e, st, &s, aim);
    escape_step(ui, e, st);
    let page = pv.rect(DVec2::ZERO, paper.size());
    draw_paper(painter, page, Some(aids.board));
    // Its grid, faint, while its lines are 6 points apart at least (not printed).
    let grid = e.document().drawing().sheet(id).map_or(0.0, |s| s.grid);
    draw_sheet_grid(painter, &pv, page, grid);
    // The element dragged drawn where it goes (a view's projections with it).
    let preview = previewed(e, st, &s, aim, offset);
    let drawing = shown_drawing(&preview, e);
    // The others as printed, under what the active sheet shows past its paper; from the
    // drawing as previewed, a composition being edited showing there too.
    let view = Paperview::new(centre, st.pan, st.zoom);
    draw_other_sheets(painter, view, board, aids, Some(id), e, drawing, title, ready, out.lines, &mut st.views, out.others);
    // The sheet the selection would land on.
    if let Some(s) = drop_on.filter(|_| st.moving.is_some()).and_then(|s| board.sheet(s)) {
        let target = view.at(s.origin).rect(DVec2::ZERO, s.size);
        painter.rect_stroke(target, 0.0, egui::Stroke::new(2.0, aids.board.gamma_multiply(0.6)), egui::StrokeKind::Outside);
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    }
    let placed = drawing.placed(id);
    let fields = fields_of(e, drawing, id, title, &placed);
    // What the pointer is over, as a press would land on it (last frame's boxes): the select
    // tool on, nothing being dragged.
    let idle = st.tool == SheetTool::Select && st.moving.is_none() && st.marquee.is_none() && st.grip.is_none();
    let hovered = response.hover_pos().filter(|_| idle).and_then(|p| st.frame_at(p));
    let tied = st.tied(e.document());
    // The view oriented and what follows it: the rest under a veil, its parts list too, which no
    // gesture changes.
    let follows = |id: &Id| drawing.element(*id).is_some_and(|el| !matches!(el.kind, ElementKind::PartsTable(_)));
    let clear: Option<Vec<Id>> = st.oriented().map(|_| st.selected.iter().chain(&tied).copied().filter(follows).collect());
    let level = Level { open: &st.open, place, printed: false, accent: aids.paper, hovered, tied: &tied, clear: clear.as_deref() };
    let mut asked = HashSet::new();
    let drawn = draw_elements(
        painter,
        &pv,
        e,
        drawing,
        id,
        &placed,
        level,
        &st.selected,
        ready,
        out.lines,
        &mut st.views,
        out.wanted,
        &mut asked,
        fields.as_ref(),
    );
    out.others.retain(|w| !asked.contains(&w.slot));
    (st.frames, st.turned) = (drawn.frames, drawn.turned);
    (st.boxes, st.own, st.open_box) = (drawn.boxes, drawn.own, drawn.level_box);
    draw_aids(ui, e, st, &s, drawing, aim, move_aim);
    tool_frame(ui, e, st, &s, &preview, aim, out.lines);
    carry_composition(ui, e, st, paper_room, board, Paperview::new(centre, st.pan, st.zoom), Some((id, to, lv)));
}

/// The level open, as far as it still leads somewhere, and what is picked in it.
fn open_level(e: &mut Editor, st: &mut SheetState, id: Id) -> (Container, DAffine2, Projection) {
    // The level open, as far as it still leads somewhere; what is picked: in it, neither
    // hidden nor locked. A composition left empty goes (as an empty module, data-model.md).
    let (to, place, projection) = {
        let d = e.document().drawing();
        st.presentation = d.presentation_of(id).map(|p| p.id);
        while !st.open.is_empty() && d.opened(id, &st.open).is_none() {
            st.open.pop();
        }
        let (to, place) = d.opened(id, &st.open).unwrap_or((Container::Sheet(id), DAffine2::IDENTITY));
        if let Some(list) = d.elements_in(to) {
            st.selected.retain(|v| list.iter().any(|el| el.id == *v && !el.hidden && !el.locked));
        }
        (to, place, st.projection(d))
    };
    let compositions: Vec<Id> =
        st.open.iter().filter_map(|i| e.document().drawing().element(*i)?.kind.occurrence().map(|i| i.composition)).collect();
    for b in std::mem::replace(&mut st.was_open, compositions.clone()) {
        if !compositions.contains(&b) && e.document().drawing().composition(b).is_some_and(|x| x.elements.is_empty()) {
            let _ = e.apply(Operation::DeleteComposition { composition: b });
        }
    }
    if let Some(b) = st.place_composition.take() {
        place_composition(e, st, b);
    }
    (to, place, projection)
}

/// A press with the primary button: a handle, a move, a selection rectangle, a shape.
fn start_drag(ui: &egui::Ui, e: &mut Editor, st: &mut SheetState, s: &OnSheet<'_>) {
    let OnSheet { stage, id, to, place, pv, lv, shift, .. } = *s;
    let Stage { response, .. } = stage;
    // From where the button went down, not where the drag was recognised.
    if response.drag_started_by(egui::PointerButton::Primary)
        && let Some(p) = ui.input(|i| i.pointer.press_origin()).or(response.interact_pointer_pos())
    {
        // A handle of the element picked alone first.
        let select = st.tool == SheetTool::Select;
        // A bubble is dragged alone, its marks picked with it.
        let grip = if select { handle_at(e, st, &lv, p).or_else(|| mark_at(e, st, &lv, p).filter(|_| !shift)) } else { None };
        match st.tool {
            SheetTool::Select if let Some(g) = grip => {
                let line = dim_line(e, st, id, &g);
                if g.mark.is_some() {
                    st.selected = vec![g.element];
                }
                st.grip = Some(Grip { line, ..g });
            }
            SheetTool::Select => match st.frame_at(p) {
                Some(v) => {
                    if !st.selected.contains(&v) {
                        if !shift {
                            st.selected.clear();
                        }
                        st.selected.push(v);
                    }
                    // A linear dimension alone: its line, as by its handle.
                    if let Some(g) = line_at(e, st, &lv, p) {
                        let line = dim_line(e, st, id, &g);
                        st.grip = Some(Grip { line, ..g });
                    } else {
                        st.moving = Some(start_moving(e, st, id, to, place, lv.to_sheet(p)));
                    }
                }
                // A finger pans the board, as it turns the 3D view (docs/ui/touch.md).
                None if ui.input(|i| i.any_touches()) => st.finger_pan = true,
                None => st.marquee = Some(p),
            },
            // A drag from where the button went down (the first click's point, if made).
            SheetTool::Rect | SheetTool::Circle | SheetTool::Line if st.sketch.is_none() => {
                st.sketch = Some(aim_for(e, st, id, place, pv.zoom, lv.to_sheet(p), None, None, false).at);
            }
            _ => {}
        }
    }
}

/// Where the pointer aims, snapped (docs/ui/drawing.md#snapping): while a shape or a text
/// is put, or a box's or a line's handle dragged; Shift keeps a line horizontal or
/// vertical.
fn aim_now(e: &mut Editor, st: &mut SheetState, s: &OnSheet<'_>) -> Option<Aim> {
    let OnSheet { id, pv, lv, pointer, shift, .. } = *s;
    let grip = st.grip.clone();
    let line_end = grip.as_ref().is_some_and(|g| matches!(g.handle, Handle::End(_)));
    match (pointer, grip.as_ref()) {
        // A linear dimension's line: across itself, on its neighbours' lines or the grid.
        (Some(p), Some(g)) if let Some(l) = &g.line => {
            Some(l.aim(g.start, g.target(lv.within(g.axes).to_sheet(p)), s.place * g.axes, SNAP_PT as f64 / pv.zoom, s.grid))
        }
        (Some(p), Some(g)) => {
            let to = g.target(lv.within(g.axes).to_sheet(p));
            g.snaps().map(|from| aim_for(e, st, id, s.place * g.axes, pv.zoom, to, Some(g.element), from, shift && line_end))
        }
        (Some(p), None)
            if matches!(
                st.tool,
                SheetTool::Rect | SheetTool::Circle | SheetTool::Line | SheetTool::Text | SheetTool::PartsTable { .. }
            ) =>
        {
            let lock = shift && st.tool == SheetTool::Line && st.sketch.is_some();
            Some(aim_for(e, st, id, s.place, pv.zoom, lv.to_sheet(p), None, st.sketch, lock))
        }
        _ => None,
    }
}

/// The measurements box, and a value typed in it.
fn measure_now(e: &mut Editor, st: &mut SheetState, s: &OnSheet<'_>, aim: Option<Aim>) {
    let OnSheet { stage, to, pointer, shift, .. } = *s;
    let response = stage.response;
    if response.clicked() || response.drag_started() {
        st.info = InfoOn::Sheet;
    }
    // The measurements box (docs/ui/drawing.md#measurements): the shape being drawn, the
    // handle dragged, else the shape last made or the handle last let go, while its element
    // is as it was left and picked alone.
    let stands = |a: &Grip| e.document().drawing().element(a.element).is_some_and(|el| el.kind == a.kind && el.turn() == a.rotation);
    if st.amend.as_ref().is_some_and(|a| st.selected != [a.element] || !stands(a)) {
        st.amend = None;
    }
    if let Some(a) = &aim {
        st.sketch_to = Some(a.at);
    }
    let measured = match (st.sketch, &st.grip, pointer) {
        (Some(from), _, _) if matches!(st.tool, SheetTool::Rect | SheetTool::Circle | SheetTool::Line) => {
            Some(sketch_grip(st.tool, from, st.sketch_to.unwrap_or(from)))
        }
        (_, Some(g), Some(p)) => {
            gripped(e, g, s.grip_to(aim, g, p), shift, s.turn()).map(|el| Grip { rotation: el.turn(), kind: el.kind, ..g.clone() })
        }
        _ => st.amend.clone().or_else(|| st.oriented().map(|f| f.grip(e.document().drawing()))),
    };
    let units = e.document().settings().units.clone();
    st.measure = measured.as_ref().and_then(|g| measure_of(g, s.turn())).map(|m| match m {
        Measure::Lengths(v) => (v.label.clone(), skraft_tools::vcb::display(&v, &units)),
        Measure::Scale(s) => (t!("drawing.vcb.scale"), scale_label(s)),
    });
    // A value typed: the shape drawn so, or the element changed so (one operation).
    if let Some(text) = st.typed.take()
        && let Some(g) = &measured
    {
        if g.handle == Handle::Turn {
            // From as it is, its box as drawn.
            let el = e.document().drawing().element(g.element).cloned();
            match typed_turn(g, &text, &units, s.turn()) {
                Ok(to) => {
                    if let Some((el, b)) = el.zip(st.grip.as_ref().map(|g| (g.lo, g.hi)).or_else(|| st.box_of(g.element))) {
                        let el = el.turned(to - s.turn(), b);
                        let amend = Grip { rotation: el.turn(), kind: el.kind.clone(), ..g.clone() };
                        if e.apply(change(g, el)).is_ok() {
                            (st.grip, st.amend) = (None, Some(amend));
                        }
                    }
                }
                Err(m) => e.refuse(m),
            }
            return;
        }
        match typed_kind(g, &text, &units).map(|kind| held(e, g, kind)) {
            Ok(kind) if g.element == Id(0) => {
                st.sketch = None;
                if let Ok(Some(o)) = e.apply(Operation::AddElement { to, anchor: None, element: kind.clone() }) {
                    st.selected = o.element.into_iter().collect();
                    st.amend = o.element.map(|element| Grip { element, kind, ..g.clone() });
                }
            }
            Ok(kind) => {
                if e.apply(Operation::SetElement { element: g.element, kind: kind.clone() }).is_ok() {
                    st.grip = None;
                    st.amend = Some(Grip { kind, ..g.clone() });
                }
            }
            Err(m) => e.refuse(m),
        }
    }
}

/// How far what is moved goes: the sheet it would land on, its offset, what it snaps on.
fn drag_offset(ui: &egui::Ui, e: &Editor, st: &SheetState, s: &OnSheet<'_>) -> (Option<Id>, DVec2, Option<Aim>) {
    let OnSheet { stage, id, place, pv, lv, pointer, grid, .. } = *s;
    let Stage { board, paper_room, centre, .. } = stage;
    let dragged = match (&st.moving, pointer) {
        (Some(m), Some(p)) => lv.to_sheet(p) - m.from,
        _ => DVec2::ZERO,
    };
    // The sheet the selection would move to, let go here.
    let drop_on = match (&st.moving, pointer) {
        (Some(_), Some(p))
            if st.open.is_empty() && on_stage(ui.ctx(), paper_room, p) && can_leave_sheet(e.document().drawing(), &st.selected) =>
        {
            board.sheet_at(Paperview::new(centre, st.pan, st.zoom).to_sheet(p)).filter(|s| *s != id)
        }
        _ => None,
    };
    // Snapped on this sheet (docs/ui/drawing.md#snapping); carried over another, as it goes.
    let (offset, move_aim) = match &st.moving {
        Some(m) if pointer.is_some() && drop_on.is_none() => m.aim(place, dragged, SNAP_PT as f64 / pv.zoom, grid),
        _ => (dragged, None),
    };
    (drop_on, offset, move_aim)
}

/// A drag let go: a handle, a move, a selection rectangle.
fn end_drags(
    ui: &egui::Ui,
    e: &mut Editor,
    st: &mut SheetState,
    s: &OnSheet<'_>,
    aim: Option<Aim>,
    (drop_on, offset): (Option<Id>, DVec2),
) {
    let OnSheet { stage, id, pointer, shift, .. } = *s;
    let Stage { response, board, .. } = stage;
    // A handle let go: its element changed (one `SetElement`).
    if response.drag_stopped()
        && let Some(g) = st.grip.take()
        && let Some(p) = pointer
        && let Some(mut el) = gripped(e, &g, s.grip_to(aim, &g, p), shift, s.turn())
    {
        el.kind = settled(e, st, el.kind);
        let amend = Grip { rotation: el.turn(), kind: el.kind.clone(), ..g.clone() };
        if (&amend.kind, amend.rotation) != (&g.kind, g.rotation) {
            let _ = e.apply(change(&g, el));
        }
        st.amend = Some(amend);
    }
    if response.drag_stopped()
        && let Some(m) = st.moving.take()
        && offset != DVec2::ZERO
    {
        if let Some(to) = drop_on {
            drop_on_sheet(e, st, board, id, to, offset);
            ui.ctx().request_repaint();
        } else {
            let mut ops: Vec<Operation> = moves(e.document().drawing(), &st.selected, offset, &m.normals)
                .into_iter()
                .map(|(element, kind)| Operation::SetElement { element, kind: settled(e, st, kind) })
                .collect();
            let _ = match ops.len() {
                0 => Ok(None),
                1 => e.apply(ops.remove(0)),
                _ => e.apply(Operation::Batch(ops)),
            };
        }
    }
    // The selection rectangle: left to right the elements it holds whole, right to left
    // those it touches (docs/tools/interaction.md#selection); Shift adds or removes them.
    if response.drag_stopped()
        && let Some(from) = st.marquee.take()
        && let Some(p) = pointer
    {
        let r = egui::Rect::from_two_pos(from, p);
        let window = p.x >= from.x;
        // Marks have a frame a bubble: all of them in the window, one touched.
        let mut hit: Vec<Id> = Vec::new();
        for (id, _) in &st.frames {
            let mut own = st.frames.iter().filter(|(i, _)| i == id).map(|(_, f)| f);
            let held = if window { own.all(|f| r.contains_rect(*f)) } else { own.any(|f| r.intersects(*f)) };
            if held && !hit.contains(id) {
                hit.push(*id);
            }
        }
        if shift {
            for id in hit {
                match st.selected.iter().position(|x| *x == id) {
                    Some(i) => {
                        st.selected.remove(i);
                    }
                    None => st.selected.push(id),
                }
            }
        } else {
            st.selected = hit;
        }
    }
}

/// A shape's point given, by a click or the end of a drag.
fn finish_sketch(e: &mut Editor, st: &mut SheetState, s: &OnSheet<'_>, aim: Option<Aim>) {
    let OnSheet { stage, to, lv, pointer, .. } = *s;
    let Stage { response, clicked, .. } = stage;
    // A rectangle, a circle or a line: two clicks (its corners, its centre and a point of it,
    // its ends) or a drag, as the 3D view's shapes (docs/tools/interaction.md); under 0.5 mm,
    // the second point still to come.
    if matches!(st.tool, SheetTool::Rect | SheetTool::Circle | SheetTool::Line)
        && let Some(p) = pointer
        && (clicked || response.drag_stopped_by(egui::PointerButton::Primary))
    {
        let end = aim.map_or_else(|| lv.to_sheet(p), |a| a.at);
        match st.sketch {
            None => st.sketch = Some(end),
            Some(from) if from.distance(end) > 0.5 => {
                st.sketch = None;
                let element = sketch_grip(st.tool, from, end).kind;
                if let Ok(Some(o)) = e.apply(Operation::AddElement { to, anchor: None, element }) {
                    st.selected = o.element.into_iter().collect();
                    st.amend = o.element.map(|element| Grip { element, ..sketch_grip(st.tool, from, end) });
                }
            }
            Some(_) => {}
        }
    }
}

fn escape_step(ui: &egui::Ui, e: &mut Editor, st: &mut SheetState) {
    // Esc goes back one step of the tool: the shape or rectangle drawn dropped, the picks;
    // with Select the selection cleared; a tool stays (Space, `tool.select`, ends it), as in
    // the 3D view (docs/tools/interaction.md#selection). Not while a field is typed in.
    let esc = ui.input(|i| i.key_pressed(egui::Key::Escape)) && ui.ctx().memory(|m| m.focused().is_none()) && st.picker.is_none();
    if std::mem::take(&mut st.esc_eaten) {
    } else if esc {
        st.amend = None;
        if st.sketch.take().is_some() || st.marquee.take().is_some() || st.moving.take().is_some() || st.grip.take().is_some() {
        } else if st.oriented().is_some() {
            framer::close(e, st);
        } else if !st.picks.is_empty() {
            st.drop_picks();
        } else if matches!(st.tool, SheetTool::Place | SheetTool::PartsTable { .. }) {
            st.set_tool(SheetTool::Select);
        } else if st.tool == SheetTool::Select {
            // The selection first, then one level up.
            if st.selected.is_empty() {
                st.leave();
            } else {
                st.selected.clear();
            }
        }
    }
}

/// The sheet's grid, faint, while its lines are 6 points apart at least (not printed).
fn draw_sheet_grid(painter: &egui::Painter, pv: &Paperview, page: egui::Rect, grid: f64) {
    if grid > 0.0 && grid * pv.zoom >= 6.0 {
        let stroke = egui::Stroke::new(1.0, egui::Color32::from_gray(232));
        let clip = painter.clip_rect().intersect(page);
        let (lo, hi) = (pv.to_sheet(clip.left_bottom()), pv.to_sheet(clip.right_top()));
        let mut x = (lo.x / grid).ceil() * grid;
        while x <= hi.x {
            let sx = pv.to_screen(DVec2::new(x, 0.0)).x;
            painter.line_segment([egui::pos2(sx, clip.top()), egui::pos2(sx, clip.bottom())], stroke);
            x += grid;
        }
        let mut y = (lo.y / grid).ceil() * grid;
        while y <= hi.y {
            let sy = pv.to_screen(DVec2::new(0.0, y)).y;
            painter.line_segment([egui::pos2(clip.left(), sy), egui::pos2(clip.right(), sy)], stroke);
            y += grid;
        }
    }
}

/// The drawing with what is dragged where it goes; none while nothing is.
fn previewed(e: &Editor, st: &SheetState, s: &OnSheet<'_>, aim: Option<Aim>, offset: DVec2) -> Option<Drawing> {
    let OnSheet { pointer, shift, .. } = *s;
    let taken = match (&st.grip, pointer) {
        (Some(g), Some(p)) => gripped(e, g, s.grip_to(aim, g, p), shift, s.turn()),
        _ => None,
    };
    match &st.moving {
        _ if let Some(new) = taken => {
            let mut d = e.document().drawing().clone();
            if let Some(el) = d.element_mut(new.id) {
                *el = new;
            }
            Some(d)
        }
        _ if let Some((id, kind)) = st.tried() => {
            let mut d = e.document().drawing().clone();
            if let Some(el) = d.element_mut(id) {
                el.kind = kind;
            }
            Some(d)
        }
        Some(m) if offset != DVec2::ZERO => {
            let mut d = e.document().drawing().clone();
            for (v, kind) in moves(&d, &st.selected, offset, &m.normals) {
                if let Some(el) = d.element_mut(v) {
                    el.kind = kind;
                }
            }
            Some(d)
        }
        _ => None,
    }
}

/// What is drawn over the elements: handles, the selection rectangle, snaps, the shape drawn.
fn draw_aids(ui: &egui::Ui, e: &Editor, st: &mut SheetState, s: &OnSheet<'_>, drawing: &Drawing, aim: Option<Aim>, move_aim: Option<Aim>) {
    let OnSheet { stage, projection, pv, lv, pointer, .. } = *s;
    let Stage { painter, theme, aids, .. } = stage;
    // The handles of the element picked alone (Select), as it is drawn; the pointer over one
    // shows what it does.
    if st.tool == SheetTool::Select && st.moving.is_none() && st.marquee.is_none() {
        let shown = match &st.grip {
            Some(g) => drawing.element(g.element).cloned().map(|el| {
                let frame = st.box_of(el.id);
                (el.id, handles(e, drawing, &mut st.views, &el, frame, projection, pv.zoom))
            }),
            None => picked_handles(e, st).map(|(el, _, hs)| (el.id, hs)),
        };
        let held = st.grip.as_ref().map(|g| g.mark.is_some());
        if let Some(p) = pointer
            && held.unwrap_or_else(|| mark_at(e, st, &lv, p).is_some())
        {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
        }
        let stroke = egui::Stroke::new(1.0, aids.paper);
        let (id, shown) = shown.unwrap_or((Id(0), Vec::new()));
        let own = lv.within(drawing.box_axes_of(id));
        for (h, q) in shown {
            let at = own.to_screen(q);
            if h == Handle::Turn {
                // On a stem from its box.
                if let Some((_, hi)) = st.box_of(id) {
                    painter.line_segment([own.to_screen(DVec2::new(q.x, hi.y)), at], stroke);
                }
                overlay::grip(painter, at, overlay::Grip::Round, GRIP_SIDE / 2.0 + 0.5, egui::Color32::WHITE, stroke);
                let zone = egui::Rect::from_center_size(at, egui::Vec2::splat(2.0 * GRIP_PT));
                crate::kit::handles::publish(|| format!("sheet_turn:{}", id.0), zone);
            } else {
                overlay::square_grip(painter, at, GRIP_SIDE, egui::Color32::WHITE, stroke);
            }
            let over = st.grip.as_ref().map(|g| g.handle == h).unwrap_or_else(|| pointer.is_some_and(|p| p.distance(at) <= GRIP_PT));
            if over {
                match h.cursor(-own.angle() as f64) {
                    Some(icon) => ui.ctx().set_cursor_icon(icon),
                    None => crate::kit::cursors::ask(ui.ctx(), Cursor::Rotate),
                }
            }
        }
    }
    // What the position of the elements picked is measured between, once their handles are drawn:
    // one alone anchored by itself too, its entity info giving that position.
    if st.tool == SheetTool::Select {
        let alone = st.selected.len() == 1;
        for el in st.selected.iter().filter_map(|id| drawing.element(*id)) {
            if !el.kind.takes_anchor() || (el.anchor.is_none() && !alone) {
                continue;
            }
            let Some((lo, hi)) = st.place_of(drawing, el.id) else { continue };
            let to = pv.to_screen(el.held_by().on(s.paper));
            let held = lv.within(drawing.box_axes_of(el.id)).to_screen(el.held_own().of_box(lo, hi));
            overlay::anchored(painter, to, held, aids.paper, el.anchor.is_some());
        }
    }
    // The selection rectangle being drawn: solid left to right, dashed right to left.
    if let (Some(from), Some(p)) = (st.marquee, pointer) {
        overlay::marquee(painter, egui::Rect::from_two_pos(from, p), p.x < from.x, theme);
    }
    // What the pointer snaps on.
    if let Some(a) = aim.as_ref().or(move_aim.as_ref()) {
        draw_aim(painter, &pv, a, theme);
    }
    // The shape being drawn.
    if let (Some(from), Some(p)) = (st.sketch, pointer) {
        let stroke = egui::Stroke::new(1.5, aids.paper);
        let end = aim.map_or_else(|| lv.to_sheet(p), |a| a.at);
        if st.tool == SheetTool::Rect {
            painter.add(egui::Shape::closed_line(lv.quad(from, end).to_vec(), stroke));
        } else if st.tool == SheetTool::Circle {
            let (c, q) = (lv.to_screen(from), lv.to_screen(end));
            painter.circle_stroke(c, c.distance(q), stroke);
            overlay::dashed(painter, &[c, q], egui::Stroke::new(1.0, stroke.color), overlay::ALIGNMENT);
        } else {
            painter.line_segment([lv.to_screen(from), lv.to_screen(end)], stroke);
        }
    }
}

/// What the active tool does with this frame's pointer.
#[allow(clippy::too_many_arguments)]
fn tool_frame(
    ui: &egui::Ui,
    e: &mut Editor,
    st: &mut SheetState,
    s: &OnSheet<'_>,
    preview: &Option<Drawing>,
    aim: Option<Aim>,
    lines: &mut crate::workspaces::drawing::sheet::lines::LinesCache,
) {
    match st.tool {
        SheetTool::Select => select_tool(e, st, s, preview),
        SheetTool::Text => text_tool(ui, e, st, s, aim),
        SheetTool::Rect => tool_cursor(ui, s, Cursor::PencilSheetRect),
        SheetTool::Circle => tool_cursor(ui, s, Cursor::PencilSheetCircle),
        SheetTool::Line => tool_cursor(ui, s, Cursor::PencilSheetLine),
        tool @ (SheetTool::Linear
        | SheetTool::Radius
        | SheetTool::Diameter
        | SheetTool::Rise
        | SheetTool::Angle
        | SheetTool::Chamfer
        | SheetTool::Note) => dimension_tool(ui, e, st, s, preview, tool, lines),
        SheetTool::Run => run_tool(ui, e, st, s, preview, lines),
        SheetTool::Place => place_tool(ui, e, st, s, preview),
        SheetTool::PartsTable { view } => parts_table_tool(ui, e, st, s, aim, view),
        SheetTool::Project { base } => project_tool(ui, e, st, s, preview, base),
    }
}

/// The sheet tool's cursor while the pointer is over the board (docs/ui/cursors.md).
fn tool_cursor(ui: &egui::Ui, s: &OnSheet<'_>, cursor: Cursor) {
    if s.stage.response.hovered() {
        crate::kit::cursors::ask(ui.ctx(), cursor);
    }
}

fn select_tool(e: &mut Editor, st: &mut SheetState, s: &OnSheet<'_>, preview: &Option<Drawing>) {
    let OnSheet { stage, id, paper, pv, lv, shift, .. } = *s;
    let Stage { response, clicked, double, .. } = stage;
    let drawing = shown_drawing(preview, e);
    let at = response.interact_pointer_pos();
    let hit = at.and_then(|p| st.frame_at(p));
    // A double click enters an occurrence; on the sheet's void it frames the sheet, off
    // its paper the whole board.
    if double {
        let occurrence = hit.filter(|v| drawing.element(*v).is_some_and(|el| el.kind.occurrence().is_some()));
        match (occurrence, hit) {
            (Some(i), _) => st.enter(i),
            // A view: oriented where it is (decision 0098).
            (None, Some(v)) if drawing.element(v).is_some_and(|el| matches!(el.kind, ElementKind::View(_))) => {
                if let Err(why) = framer::open(e, st, v) {
                    e.refuse(why);
                }
            }
            (None, None) if st.open.is_empty() => {
                let on_paper = at.map(|p| pv.to_sheet(p)).is_some_and(|q| q.cmpge(DVec2::ZERO).all() && q.cmple(paper.size()).all());
                if on_paper {
                    st.frame_sheet(id);
                } else {
                    st.refit();
                }
            }
            _ => {}
        }
    } else if clicked
        && hit.is_none()
        && !shift
        && !st.open.is_empty()
        && !at.is_some_and(|p| {
            let q = lv.to_sheet(p);
            st.open_box.is_some_and(|(lo, hi)| q.cmpge(lo).all() && q.cmple(hi).all())
        })
    {
        // Off the box of the composition edited: one level up, as in the 3D view
        // (docs/tools/interaction.md#selection).
        st.leave();
    } else if clicked {
        // A click picks what is under it (the last drawn first), elsewhere nothing;
        // with Shift it adds it or takes it off.
        match (shift, hit) {
            (true, Some(v)) => match st.selected.iter().position(|x| *x == v) {
                Some(i) => {
                    st.selected.remove(i);
                }
                None => st.selected.push(v),
            },
            (true, None) => {}
            (false, hit) => st.selected = hit.into_iter().collect(),
        }
    }
}

fn text_tool(ui: &egui::Ui, e: &mut Editor, st: &mut SheetState, s: &OnSheet<'_>, aim: Option<Aim>) {
    let OnSheet { stage, to, lv, .. } = *s;
    let Stage { response, clicked, .. } = stage;
    tool_cursor(ui, s, Cursor::Text);
    // A text there, picked, to be written in the entity info.
    if clicked
        && let Some(p) = response.interact_pointer_pos()
        && let Ok(Some(o)) = e.apply(Operation::AddElement {
            to,
            anchor: None,
            element: ElementKind::Text {
                at: aim.map_or_else(|| lv.to_sheet(p), |a| a.at),
                text: t!("drawing.text_default"),
                size: 3.5,
                by: PaperAnchor::BottomLeft,
            },
        })
    {
        st.selected = o.element.into_iter().collect();
        st.tool = SheetTool::Select;
    }
}

fn dimension_tool(
    ui: &egui::Ui,
    e: &mut Editor,
    st: &mut SheetState,
    s: &OnSheet<'_>,
    preview: &Option<Drawing>,
    tool: SheetTool,
    lines: &mut crate::workspaces::drawing::sheet::lines::LinesCache,
) {
    let OnSheet { stage, to, projection, pv, lv, .. } = *s;
    let Stage { painter, response, clicked, theme, .. } = stage;
    let drawing = shown_drawing(preview, e);
    let cursor = match tool {
        SheetTool::Radius => Cursor::DimRadius,
        SheetTool::Diameter => Cursor::DimDiameter,
        SheetTool::Rise => Cursor::DimRise,
        SheetTool::Angle => Cursor::DimAngle,
        SheetTool::Chamfer => Cursor::DimChamfer,
        SheetTool::Note => Cursor::DimNote,
        _ => Cursor::DimLinear,
    };
    tool_cursor(ui, s, cursor);
    if let Some(p) = response.hover_pos() {
        let at = lv.to_sheet(p);
        let mark = egui::Stroke::new(2.0, crate::kit::style::color(Inks::LIGHT.pick));
        if st.picks.len() < picks_needed(tool) {
            // A vertex or an edge to pick, of the first pick's view once there is one.
            let first = st.picks.first().cloned();
            let list = drawing.elements_in(to).unwrap_or(&[]);
            let hit = hit_at(ui, e, drawing, st, lines, (list, projection), tool, (at, 8.0 / pv.zoom), first.as_ref());
            st.dim_lines = None;
            // The first pick kept marked; from its vertex, a dashed line to the second.
            if let Some(first) = st.picks.first().and_then(|f| pick_mark(e, drawing, &mut st.views, projection, f)) {
                match first.as_slice() {
                    [q] => {
                        // To the vertex under the pointer, the foot on the edge's line.
                        let to = match hit.as_ref().map(|h| h.2.as_slice()) {
                            Some([v]) => *v,
                            Some([s0, s1]) => {
                                let d = (*s1 - *s0).normalize_or_zero();
                                *s0 + d * (*q - *s0).dot(d)
                            }
                            _ => at,
                        };
                        let ghost = egui::Stroke::new(1.0, GHOST_INK);
                        overlay::dashed(painter, &[lv.to_screen(*q), lv.to_screen(to)], ghost, overlay::GHOST);
                        overlay::marker(painter, lv.to_screen(*q), snap_marker(point_kind(&st.picks[0].1), theme), theme);
                    }
                    line => {
                        painter.add(egui::Shape::line(line.iter().map(|q| lv.to_screen(*q)).collect(), mark));
                    }
                }
            }
            if let Some((_, anchor, marker)) = &hit {
                match marker.as_slice() {
                    // A vertex an end, a centre a centre, as the other snaps mark them.
                    [q] => overlay::marker(painter, lv.to_screen(*q), snap_marker(point_kind(anchor), theme), theme),
                    line => {
                        painter.add(egui::Shape::line(line.iter().map(|q| lv.to_screen(*q)).collect(), mark));
                    }
                }
            }
            if clicked && let Some((v, a, _)) = hit {
                if apart_from_first(e, drawing, st, projection, v, &a) {
                    e.refuse(t!("drawing.dim.apart_refused"));
                } else {
                    st.picks.push((v, a));
                }
            }
        } else if let Some(mut dim) = dimension_of(e, drawing, &mut st.views, tool, &st.picks, None, at, projection) {
            snap_line(e, st, s, &mut dim, at);
            // Where a click puts it.
            if let Some((r, c)) = view_map(e, drawing, &mut st.views, dim.view, projection) {
                let shape = skraft_model::drawing::dims::shape(e.document(), &r, c, &dim);
                if shape.drawn() {
                    draw_dim(painter, &lv.within(drawing.axes_of(dim.view)), &shape);
                }
            }
            if clicked {
                st.drop_picks();
                let written = matches!(dim.kind, DimKind::Note { text: Some(_), .. });
                if let Ok(Some(o)) = e.apply(Operation::AddElement { to, anchor: None, element: ElementKind::Dimension(dim) }) {
                    st.selected = o.element.into_iter().collect();
                    // A text there, picked, to be written in the entity info.
                    if written {
                        st.tool = SheetTool::Select;
                    }
                }
            }
        }
    }
}

/// What `tool` picks at `at`, `reach` around it, among the elements of `list`; drawn again soon when a
/// view's lines, on their way, may tell more.
#[allow(clippy::too_many_arguments)]
fn hit_at(
    ui: &egui::Ui,
    e: &Editor,
    drawing: &Drawing,
    st: &mut SheetState,
    lines: &mut crate::workspaces::drawing::sheet::lines::LinesCache,
    (list, projection): (&[skraft_model::Element], Projection),
    tool: SheetTool,
    (at, reach): (DVec2, f64),
    first: Option<&(Id, skraft_model::Anchor)>,
) -> Option<(Id, skraft_model::Anchor, Vec<DVec2>)> {
    let mut waiting = false;
    let hit = pick_at(e, drawing, &mut st.views, lines, &mut waiting, list, projection, tool, at, reach, first);
    if waiting {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
    }
    hit
}

/// Is `a`, in view `v`, on a part the view moves apart from the first pick's?
fn apart_from_first(e: &Editor, d: &Drawing, st: &SheetState, projection: Projection, v: Id, a: &skraft_model::Anchor) -> bool {
    let first = st.picks.first();
    d.resolve_as(v, projection).zip(first).is_some_and(|(r, (_, first))| e.document().moved_apart(&r, first, a))
}

/// The line of `dim`, being placed with the pointer at `at` on it, snapped as its handle's: on a
/// neighbour's line, else on the grid.
fn snap_line(e: &Editor, st: &mut SheetState, s: &OnSheet<'_>, dim: &mut Dimension, at: DVec2) {
    let OnSheet { stage, id, place, pv, grid, .. } = *s;
    let Some((_, offset)) = dim.kind.line() else { return };
    let Some(normal) = dim_normal(e, st, dim) else { return };
    let others = match st.dim_lines.take() {
        Some(lines) => lines,
        None => dim_lines(e, st, id, st.taken.as_ref().map(|t| t.0)),
    };
    let axes = e.document().drawing().axes_of(dim.view);
    let at = axes.inverse().transform_point2(at);
    let line = DimLine { normal, offset, others };
    let aim = line.aim(at, at, place * axes, SNAP_PT as f64 / pv.zoom, grid);
    draw_aim(stage.painter, &pv, &aim, stage.theme);
    dim.kind = dim.kind.with_offset(offset + (aim.at - at).dot(normal));
    st.dim_lines = Some(line.others);
}

/// « Cotes cumulées »: an origin, then points, one there taken off, then off any point the line; with
/// nothing picked, a click on a run takes it up again (docs/ui/drawing.md#running-dimensions).
fn run_tool(
    ui: &egui::Ui,
    e: &mut Editor,
    st: &mut SheetState,
    s: &OnSheet<'_>,
    preview: &Option<Drawing>,
    lines: &mut crate::workspaces::drawing::sheet::lines::LinesCache,
) {
    let OnSheet { stage, to, projection, pv, lv, .. } = *s;
    let Stage { painter, response, clicked, theme, .. } = stage;
    // Taken off since, by an undo.
    if st.taken.as_ref().is_some_and(|(id, _)| e.document().drawing().element(*id).is_none()) {
        st.drop_picks();
    }
    tool_cursor(ui, s, Cursor::DimRun);
    let Some(p) = response.hover_pos() else { return };
    let at = lv.to_sheet(p);
    let drawing = shown_drawing(preview, e);
    let list = drawing.elements_in(to).unwrap_or(&[]);
    let first = st.picks.first().cloned();
    let hit = hit_at(ui, e, drawing, st, lines, (list, projection), SheetTool::Run, (at, 8.0 / pv.zoom), first.as_ref());
    // A run there, to take up again.
    if st.picks.is_empty() && hit.is_none() {
        // Whatever other dimension is over it.
        let run = |id: Id| match &list.iter().find(|el| el.id == id && !el.locked)?.kind {
            ElementKind::Dimension(dim) => match &dim.kind {
                DimKind::Run { from, points, steps: false, .. } => Some((id, dim, from, points)),
                _ => None,
            },
            _ => None,
        };
        let Some((id, dim, from, points)) = st.frames_at(p).find_map(run) else { return };
        let Some((r, c)) = view_map(e, drawing, &mut st.views, dim.view, projection) else { return };
        let shape = skraft_model::drawing::dims::shape(e.document(), &r, c, dim);
        let mark = egui::Stroke::new(2.0, crate::kit::style::color(Inks::LIGHT.pick));
        let axes = drawing.axes_of(dim.view);
        let own = lv.within(axes);
        for [a, b] in shape.lines.iter().chain(&shape.fine) {
            painter.line_segment([own.to_screen(*a), own.to_screen(*b)], mark);
        }
        if clicked {
            st.picks = std::iter::once(from).chain(points).map(|a| (dim.view, a.clone())).collect();
            st.run_to = Some(axes.transform_point2(shape.grip));
            st.dim_lines = None;
            st.selected.clear();
            st.taken = Some((id, dim.clone()));
        }
        return;
    }
    // The lines it goes on are taken as they are once it has a point.
    if st.picks.len() < 2 && st.taken.is_none() {
        st.dim_lines = None;
    }
    let settled = st.taken.as_ref().and_then(|(_, dim)| dim.kind.line()).map(|(orient, _)| orient);
    // As a click there would leave it.
    let mut picks = st.picks.clone();
    if let Some((v, a, _)) = &hit {
        toggle_point(e, drawing, &mut st.views, projection, &mut picks, settled, (*v, a.clone()));
    } else {
        st.run_to = Some(at);
    }
    let made = st.run_to.and_then(|q| Some((q, dimension_of(e, drawing, &mut st.views, SheetTool::Run, &picks, settled, q, projection)?)));
    let mut dim = made.map(|(q, mut dim)| {
        snap_line(e, st, s, &mut dim, q);
        dim
    });
    // What it is taken up from keeps its text's height.
    if let (Some((_, was)), Some(dim)) = (&mut st.taken, &mut dim) {
        *dim = Dimension { kind: dim.kind.clone(), ..was.clone() };
        if *was != *dim {
            *was = dim.clone();
            ui.ctx().request_repaint();
        }
    } else if let Some(dim) = &dim
        && let Some((r, c)) = view_map(e, drawing, &mut st.views, dim.view, projection)
    {
        let own = lv.within(drawing.axes_of(dim.view));
        draw_dim(painter, &own, &skraft_model::drawing::dims::shape(e.document(), &r, c, dim));
    }
    for x in &st.picks {
        if let Some([q]) = pick_mark(e, drawing, &mut st.views, projection, x).as_deref() {
            overlay::marker(painter, lv.to_screen(*q), snap_marker(point_kind(&x.1), theme), theme);
        }
    }
    if let Some((_, a, line)) = &hit
        && let [q] = line.as_slice()
    {
        overlay::marker(painter, lv.to_screen(*q), snap_marker(point_kind(a), theme), theme);
    }
    if !clicked {
        return;
    }
    if let Some((v, a, _)) = hit {
        if apart_from_first(e, drawing, st, projection, v, &a) {
            e.refuse(t!("drawing.dim.apart_refused"));
        } else {
            st.picks = picks;
        }
    } else if let Some(dim) = dim {
        let kind = ElementKind::Dimension(dim);
        let taken = st.taken.as_ref().map(|t| t.0);
        st.drop_picks();
        let done = match taken {
            Some(element) => e.apply(Operation::SetElement { element, kind }),
            None => e.apply(Operation::AddElement { to, anchor: None, element: kind }),
        };
        if let Ok(o) = done {
            st.selected = taken.or(o.and_then(|o| o.element)).into_iter().collect();
        }
    }
}

fn place_tool(ui: &egui::Ui, e: &mut Editor, st: &mut SheetState, s: &OnSheet<'_>, preview: &Option<Drawing>) {
    let OnSheet { stage, id, paper, to, lv, .. } = *s;
    let Stage { painter, response, board, centre, clicked, .. } = stage;
    let drawing = shown_drawing(preview, e);
    let board_view = Paperview::new(centre, st.pan, st.zoom);
    let over = response.hover_pos().filter(|p| board.sheet_at(board_view.to_sheet(*p)) == Some(id));
    match (st.placing.clone(), over) {
        (None, _) => st.tool = SheetTool::Select,
        (Some(placing), Some(p)) => {
            // Its frame where a click puts it, at the largest scale fitting half the paper.
            let at = lv.to_sheet(p);
            let scale = placing.size.map_or(1.0, |s| scale_to_fit(s, paper.size() / 2.0));
            let half = placing.size.map_or(DVec2::splat(10.0), |s| s * scale / 2.0) + skraft_model::VIEW_MARGIN;
            let q = lv.quad(at - half, at + half);
            overlay::dashed_quad(painter, q, egui::Stroke::new(1.0, GHOST_INK), overlay::GHOST);
            tool_cursor(ui, s, Cursor::PlaceView);
            if clicked {
                let n = drawing.elements_in(to).unwrap_or(&[]).iter().filter(|e| matches!(e.kind, ElementKind::View(_))).count() + 1;
                let look = Look::Standard(Direction::Front);
                let kind = ViewKind::Base { subject: placing.subject, look, scale, at };
                let view = View {
                    name: t!("drawing.view_name", n = n),
                    kind,
                    style: ViewStyle::Lines,
                    crop: None,
                    transparent: false,
                    tangent_edges: Default::default(),
                    centre_lines: false,
                    explode: DVec3::ZERO,
                    margin: skraft_model::VIEW_MARGIN,
                    border: None,
                    size: None,
                };
                if let Ok(Some(o)) = e.apply(Operation::AddElement { to, anchor: None, element: ElementKind::View(view) }) {
                    st.selected = o.element.into_iter().collect();
                }
                st.set_tool(SheetTool::Select);
            }
        }
        _ => {}
    }
}

/// The parts list of `view` where a click puts its top left corner.
fn parts_table_tool(ui: &egui::Ui, e: &mut Editor, st: &mut SheetState, s: &OnSheet<'_>, aim: Option<Aim>, view: Id) {
    let OnSheet { stage, to, lv, .. } = *s;
    let Stage { painter, response, clicked, .. } = stage;
    if e.document().drawing().container_of(view) != Some(to) {
        st.set_tool(SheetTool::Select);
    } else if let Some(p) = response.hover_pos() {
        let table = skraft_model::PartsTable::new(view, aim.map_or_else(|| lv.to_sheet(p), |a| a.at));
        let (lo, hi) = st.views.parts.table(ui.ctx(), e, e.document().drawing(), &table).bounds(&table);
        overlay::dashed_quad(painter, lv.quad(lo, hi), egui::Stroke::new(1.0, GHOST_INK), overlay::GHOST);
        tool_cursor(ui, s, Cursor::PartsTable);
        if clicked {
            if let Ok(Some(o)) = e.apply(add_numbered(e, to, ElementKind::PartsTable(table), &st.parts_defaults)) {
                st.selected = o.element.into_iter().collect();
            }
            st.set_tool(SheetTool::Select);
        }
    }
}

fn project_tool(ui: &egui::Ui, e: &mut Editor, st: &mut SheetState, s: &OnSheet<'_>, preview: &Option<Drawing>, base: Id) {
    let OnSheet { stage, to, projection, lv, .. } = *s;
    let Stage { painter, response, clicked, .. } = stage;
    let drawing = shown_drawing(preview, e);
    let own = lv.within(drawing.axes_of(base));
    if drawing.resolve_as(base, projection).is_none() || drawing.container_of(base) != Some(to) {
        st.tool = SheetTool::Select;
    } else if let Some(p) = response.hover_pos()
        && let Some((side, distance)) = projection_at(e, drawing, base, own.to_sheet(p), projection)
    {
        // Its frame where a click puts it.
        let r = drawing.resolve_as(base, projection).unwrap();
        let ghost = Resolved { frame: r.frame.projected(side, projection), at: r.at + side.dir() * distance, crop: None, ..r.clone() };
        let (lo, hi) = view_frame(e, &ghost);
        let q = own.quad(lo, hi);
        overlay::dashed_quad(painter, q, egui::Stroke::new(1.0, GHOST_INK), overlay::GHOST);
        tool_cursor(ui, s, Cursor::ProjectView);
        if clicked {
            let n = drawing.elements_in(to).unwrap_or(&[]).iter().filter(|e| matches!(e.kind, ElementKind::View(_))).count() + 1;
            // Its base's style, ground, tangent edges, center lines, margin and border.
            let (style, transparent, tangent_edges, centre_lines, margin, border) = match drawing.element(base).map(|el| &el.kind) {
                Some(ElementKind::View(v)) => (v.style, v.transparent, v.tangent_edges, v.centre_lines, v.margin, v.border),
                _ => Default::default(),
            };
            let view = View {
                name: t!("drawing.view_name", n = n),
                kind: ViewKind::Projected { base, side, distance },
                style,
                crop: None,
                transparent,
                tangent_edges,
                centre_lines,
                explode: DVec3::ZERO,
                margin,
                border,
                size: None,
            };
            if let Ok(Some(o)) = e.apply(Operation::AddElement { to, anchor: None, element: ElementKind::View(view) }) {
                st.selected = o.element.into_iter().collect();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The board after a wheel event of `delta` in `unit` at (300, 200), the stage's middle at
    /// (400, 300): its pan and zoom, from none and 2 points a millimetre.
    fn scrolled(unit: egui::MouseWheelUnit, delta: egui::Vec2, modifiers: egui::Modifiers, reversed: Reversed) -> (DVec2, f64) {
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let ctx = egui::Context::default();
        let mut st = SheetState { zoom: 2.0, pan: DVec2::ZERO, ..Default::default() };
        let wheel =
            egui::Event::MouseWheel { unit, delta, phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown, modifiers };
        // The pointer is over the stage once it has been laid out.
        for (n, events) in [vec![egui::Event::PointerMoved(egui::pos2(300.0, 200.0))], vec![], vec![wheel]].into_iter().enumerate() {
            let input = egui::RawInput { screen_rect: Some(rect), time: Some(n as f64 * 0.016), events, ..Default::default() };
            ctx.run_ui(input, |ui| {
                let response = ui.interact(rect, egui::Id::unique("stage_test"), egui::Sense::click_and_drag());
                move_camera(ui, &response, &mut st, rect.center(), None, reversed);
            })
            .textures_delta
            .clear();
        }
        (st.pan, st.zoom)
    }

    /// A frame of a stage 1000 × 800 at each call, what the user did before it.
    fn frames() -> impl FnMut(&mut Editor, &mut SheetState, Vec<egui::Event>) {
        let ctx = crate::kit::paper::tests::context();
        let (theme, nav) = (Theme::default(), crate::prefs::Navigation::default());
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 800.0));
        let mut lines = Default::default();
        let mut time = 0.0;
        move |e, st, events| {
            time += 0.03;
            let input = egui::RawInput { screen_rect: Some(rect), time: Some(time), events, ..Default::default() };
            let run = |ui: &mut egui::Ui| {
                super::ui(ui, rect, Some(rect), e, st, &mut lines, &theme, &HashMap::new(), "T", &nav);
            };
            ctx.run_ui(input, run).textures_delta.clear();
        }
    }

    fn button(pos: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE }
    }

    /// A machined part 200 × 100 seen from above at full size on an A3 sheet: the sheet, where it
    /// is on screen.
    fn seen_from_above(frame: &mut impl FnMut(&mut Editor, &mut SheetState, Vec<egui::Event>)) -> (Editor, SheetState, Id, Paperview) {
        let pocket = (DVec3::new(100.0, 70.0, 10.0), DVec3::new(130.0, 90.0, 30.0));
        let holes = [(50.0, 40.0, 5.0, 6.0), (90.0, 60.0, 5.0, 6.0), (150.0, 40.0, 5.0, 6.0)];
        let (_, mut e, part) =
            crate::workspaces::drawing::sheet::lay_out::tests::machined(DVec3::new(200.0, 100.0, 18.0), &holes, &[pocket]);
        let sheet = e.apply(Operation::AddPresentation { name: None, paper: Some(Paper::A3) }).unwrap().unwrap().sheet.unwrap();
        let view = View {
            name: "V".into(),
            kind: ViewKind::Base {
                subject: skraft_model::Subject::Component(part),
                look: Look::Camera { forward: -DVec3::Z, up: DVec3::Y, perspective: None },
                scale: 1.0,
                at: DVec2::new(210.0, 148.0),
            },
            style: ViewStyle::Lines,
            crop: None,
            transparent: false,
            tangent_edges: Default::default(),
            centre_lines: false,
            explode: DVec3::ZERO,
            margin: 2.0,
            border: None,
            size: None,
        };
        let add = Operation::AddElement { to: Container::Sheet(sheet), anchor: None, element: ElementKind::View(view) };
        let id = e.apply(add).unwrap().unwrap().element.unwrap();
        let mut st = SheetState { zoom: 2.0, pan: DVec2::new(210.0, 148.0), ..Default::default() };
        st.show_sheet(sheet);
        for _ in 0..3 {
            frame(&mut e, &mut st, vec![]);
        }
        assert_eq!(st.parts_shown(&e, id), 1);
        let origin = Board::of(e.document().drawing()).sheet(sheet).unwrap().origin;
        let pv = Paperview::new(egui::pos2(500.0, 400.0), st.pan, st.zoom).at(origin);
        (e, st, sheet, pv)
    }

    /// A view turned by its handle turns about its middle, on the steps near one, with what hangs on
    /// it; a dimension picked on it then is the one picked upright.
    #[test]
    fn a_view_turns_by_its_handle() {
        let mut frame = frames();
        let (mut e, mut st, _, pv) = seen_from_above(&mut frame);
        let id = e.document().drawing().sheets().next().unwrap().elements[0].id;
        st.selected = vec![id];
        frame(&mut e, &mut st, vec![]);
        let (lo, hi) = st.box_of(id).unwrap();
        let c = (lo + hi) / 2.0;
        let handle = DVec2::new(c.x, hi.y + 22.0 / st.zoom);
        let arm = handle.y - c.y;
        // A quarter turn clockwise, two degrees short of it.
        let to = c + DVec2::from_angle(2f64.to_radians()) * arm;
        let (from, to) = (pv.to_screen(handle), pv.to_screen(to));
        for events in [
            vec![egui::Event::PointerMoved(from)],
            vec![button(from, true)],
            vec![egui::Event::PointerMoved(from + (to - from) / 2.0)],
            vec![egui::Event::PointerMoved(to)],
            vec![button(to, false)],
            vec![],
            vec![],
        ] {
            frame(&mut e, &mut st, events);
        }
        let d = e.document().drawing();
        let turn = d.element(id).unwrap().rotation;
        assert!((turn + std::f64::consts::FRAC_PI_2).abs() < 1e-9, "{turn}");
        let (lo, hi) = st.box_of(id).unwrap();
        assert!(d.axes_of(id).transform_point2((lo + hi) / 2.0).distance(c) < 1e-6, "about its middle");
        // Turned askew, a press lands in its own box, not in the corners of the one around.
        let quarter = d.element(id).unwrap().clone();
        let el = quarter.turned(0.5, (lo, hi));
        e.apply(Operation::TurnElement { element: id, rotation: el.rotation, kind: el.kind }).unwrap();
        frame(&mut e, &mut st, vec![]);
        let around = st.frames.iter().find(|(f, _)| *f == id).unwrap().1;
        assert_eq!(st.frame_at(around.center()), Some(id));
        assert_eq!(st.frame_at(around.min + egui::vec2(5.0, 5.0)), None);
        e.apply(Operation::TurnElement { element: id, rotation: quarter.rotation, kind: quarter.kind }).unwrap();
        frame(&mut e, &mut st, vec![]);
        // The long side, now upright, by its ends, its dimension beside it.
        let on = |x: f64, y: f64| pv.to_screen(c + DVec2::new(y, -x));
        st.set_tool(SheetTool::Linear);
        for at in [on(-100.0, -50.0), on(100.0, -50.0), on(0.0, -70.0)] {
            for events in [vec![egui::Event::PointerMoved(at)], vec![button(at, true)], vec![button(at, false)], vec![]] {
                frame(&mut e, &mut st, events);
            }
        }
        let [dim] = st.selected[..] else { panic!("{:?}", st.selected) };
        let d = e.document().drawing();
        assert!((d.axes_of(dim).matrix2.x_axis - d.axes_of(id).matrix2.x_axis).length() < 1e-12, "turned with it");
        match &d.element(dim).unwrap().kind {
            ElementKind::Dimension(Dimension { kind: DimKind::Linear { offset, .. }, .. }) => {
                assert!((offset.abs() - 20.0).abs() < 0.5, "{offset}")
            }
            other => panic!("{other:?}"),
        }
    }

    /// A slanted dimension dragged by its body goes across its line, alone as by its handle, and
    /// with another picked.
    #[test]
    fn a_slanted_dimension_dragged_goes_across_its_line() {
        let mut frame = frames();
        let (mut e, mut st, sheet, pv) = seen_from_above(&mut frame);
        let on = |x: f64, y: f64| pv.to_screen(DVec2::new(110.0 + x, 98.0 + y));
        st.set_tool(SheetTool::Linear);
        for at in [on(0.0, 0.0), on(200.0, 100.0), on(100.0, 130.0)] {
            for events in [vec![egui::Event::PointerMoved(at)], vec![button(at, true)], vec![button(at, false)], vec![]] {
                frame(&mut e, &mut st, events);
            }
        }
        let [id] = st.selected[..] else { panic!("{:?}", st.selected) };
        let of = |e: &Editor, id: Id| match e.document().drawing().element(id).map(|el| el.kind.clone()) {
            Some(ElementKind::Dimension(dim)) => dim,
            other => panic!("{other:?}"),
        };
        let mut dim = of(&e, id);
        let DimKind::Linear { orient, offset, .. } = &mut dim.kind else { panic!("{:?}", dim.kind) };
        (*orient, *offset) = (Orient::Aligned, 20.0);
        let slanted = ElementKind::Dimension(dim.clone());
        e.apply(Operation::SetElement { element: id, kind: slanted.clone() }).unwrap();
        st.set_tool(SheetTool::Select);
        let shape = dim_shape(&e, &dim, Projection::default()).unwrap();
        let [from, to] = *shape.lines.last().unwrap();
        let along = (to - from).normalize();
        let across = along.perp();
        // By its body, away from its handle.
        let body = shape.grip + along * 30.0;
        let mut dragged = |e: &mut Editor, picked: &[Id], from: DVec2, by: DVec2| {
            e.apply(Operation::SetElement { element: id, kind: slanted.clone() }).unwrap();
            st.selected = picked.to_vec();
            let (from, to) = (pv.to_screen(from), pv.to_screen(from + by));
            use egui::Event::PointerMoved;
            for events in
                [vec![], vec![PointerMoved(from)], vec![button(from, true)], vec![PointerMoved(to)], vec![button(to, false)], vec![]]
            {
                frame(e, &mut st, events);
            }
            picked.iter().map(|id| of(e, *id).kind.line().unwrap().1).collect::<Vec<_>>()
        };
        // Its way: what is along the line counts for nothing, whichever way the pointer goes.
        for by in [across * 10.0, across * 10.0 + along * 15.0, across * -10.0 - along * 15.0] {
            let want = 20.0 + by.dot(across);
            for at in [shape.grip, body] {
                let offset = dragged(&mut e, &[id], at, by)[0];
                assert!((offset - want).abs() < 1e-3, "{by}: {offset}");
            }
        }
        let other = ElementKind::Dimension(Dimension { kind: dim.kind.with_offset(40.0), ..dim.clone() });
        let other =
            e.apply(Operation::AddElement { to: Container::Sheet(sheet), anchor: None, element: other }).unwrap().unwrap().element.unwrap();
        let both = dragged(&mut e, &[id, other], body, across * 10.0 + along * 15.0);
        assert!((both[0] - 30.0).abs() < 1e-3 && (both[1] - 50.0).abs() < 1e-3, "both: {both:?}");
    }

    /// A run from a corner through points clicked, taken up again to add one and take one off; a
    /// note, a hole's telling it, an edge's to write.
    #[test]
    fn a_run_and_notes_are_made_by_clicks() {
        let mut frame = frames();
        let (mut e, mut st, _, pv) = seen_from_above(&mut frame);
        // Where a point of the part's top is on screen.
        let on = |x: f64, y: f64| pv.to_screen(DVec2::new(110.0 + x, 98.0 + y));
        let mut click = |e: &mut Editor, st: &mut SheetState, at: egui::Pos2| {
            frame(e, st, vec![egui::Event::PointerMoved(at)]);
            frame(e, st, vec![button(at, true)]);
            frame(e, st, vec![button(at, false)]);
            frame(e, st, vec![]);
        };
        let shown = |e: &Editor, st: &SheetState| {
            let [id] = st.selected[..] else { panic!("{:?}", st.selected) };
            let Some(ElementKind::Dimension(dim)) = e.document().drawing().element(id).map(|el| el.kind.clone()) else { panic!() };
            let mut texts: Vec<String> = dim_shape(e, &dim, Projection::default()).unwrap().texts().map(|t| t.text).collect();
            texts.sort();
            (id, dim, texts.join("|"))
        };
        st.set_tool(SheetTool::Run);
        // The first hole by its rim, where its circle closes: its centre.
        for at in [on(0.0, 0.0), on(52.5, 40.0), on(150.0, 40.0), on(0.0, 0.0)] {
            click(&mut e, &mut st, at);
        }
        assert_eq!(st.picks.len(), 3, "its origin stays");
        click(&mut e, &mut st, on(100.0, -20.0));
        let (run, dim, texts) = shown(&e, &st);
        assert_eq!(texts, "150|50");
        assert!(matches!(dim.kind, DimKind::Run { orient: Orient::Horizontal, offset, .. } if offset < -15.0), "{:?}", dim.kind);
        // From under the part, a fine line over it to each hole's center, 40 up.
        let fine = dim_shape(&e, &dim, Projection::default()).unwrap().fine;
        for x in [50.0, 150.0] {
            let own = || fine.iter().flatten().filter(|q| (q.x - 110.0 - x).abs() < 1e-3).map(|q| q.y - 98.0);
            assert!((own().fold(f64::MIN, f64::max) - 40.0).abs() < 1e-3, "{x}: up to its center");
            assert!((own().fold(f64::MAX, f64::min) + 1.0).abs() < 1e-3, "{x}: from its extension line");
        }
        // Taken up by its line, off its points: one more, one less, its line on the other side.
        let revision = e.history().revision();
        click(&mut e, &mut st, on(100.0, -20.0));
        assert!(st.taken.is_some() && st.picks.len() == 3);
        click(&mut e, &mut st, on(90.0, 60.0));
        click(&mut e, &mut st, on(50.0, 40.0));
        assert!(e.history().revision() == revision, "not yet in the document");
        click(&mut e, &mut st, on(230.0, 120.0));
        let (again, dim, texts) = shown(&e, &st);
        assert!(again == run && st.taken.is_none() && e.history().revision() == revision + 1);
        assert_eq!(texts, "150|90");
        assert!(matches!(dim.kind, DimKind::Run { orient: Orient::Horizontal, offset, .. } if offset > 100.0), "still across");
        // On its right: up.
        for at in [on(0.0, 0.0), on(50.0, 40.0), on(90.0, 60.0), on(230.0, 50.0)] {
            click(&mut e, &mut st, at);
        }
        let (up, dim, texts) = shown(&e, &st);
        assert!(up != run && matches!(dim.kind, DimKind::Run { orient: Orient::Vertical, .. }));
        let fine = dim_shape(&e, &dim, Projection::default()).unwrap().fine;
        assert!(fine.iter().flatten().all(|q| q.x > 110.0 + 50.0 - 1e-3), "no farther than its points: {fine:?}");
        assert_eq!(texts, "40|60");
        // From the top down: as far, without a sign; from between them, one below it.
        for at in [on(0.0, 100.0), on(50.0, 40.0), on(90.0, 60.0), on(230.0, 50.0)] {
            click(&mut e, &mut st, at);
        }
        assert_eq!(shown(&e, &st).2, "40|60");
        for at in [on(90.0, 60.0), on(0.0, 100.0), on(50.0, 40.0), on(230.0, 50.0)] {
            click(&mut e, &mut st, at);
        }
        assert_eq!(shown(&e, &st).2, "-20|40");
        // Placed 1.5 mm off another's line: on it, the one just placed too.
        for (x, on_line) in [(260.0, None), (261.5, Some(260.0)), (228.5, Some(230.0))] {
            for at in [on(0.0, 0.0), on(50.0, 40.0), on(x, 50.0)] {
                click(&mut e, &mut st, at);
            }
            let (_, offset) = shown(&e, &st).1.kind.line().unwrap();
            assert!((offset - on_line.unwrap_or(x)).abs() < 1e-3, "{x}: {offset}");
        }

        st.set_tool(SheetTool::Note);
        click(&mut e, &mut st, on(50.0, 40.0));
        click(&mut e, &mut st, on(60.0, 20.0));
        let (_, dim, texts) = shown(&e, &st);
        assert!(matches!(dim.kind, DimKind::Note { text: None, .. }), "{:?}", dim.kind);
        assert_eq!(texts, "3 × Ø5 prof. 12");
        let written = dim_shape(&e, &dim, Projection::default()).unwrap().text_at;
        assert!(pv.to_screen(written).distance(on(60.0, 20.0)) < 0.1, "its text where the click was");
        assert_eq!(st.tool, SheetTool::Note, "the tool goes on");
        // A pocket by its edge as seen from above, where it opens.
        click(&mut e, &mut st, on(115.0, 90.0));
        click(&mut e, &mut st, on(115.0, 110.0));
        assert_eq!(shown(&e, &st).2, "Poche 30 × 20 prof. 8");
        // A pocket's corner tells the pocket, the part's is to write as its edges are.
        click(&mut e, &mut st, on(100.0, 90.0));
        click(&mut e, &mut st, on(80.0, 85.0));
        let (_, dim, texts) = shown(&e, &st);
        assert!(matches!(&dim.kind, DimKind::Note { on, text: None, .. } if on.entity == Entity::Vertex), "{:?}", dim.kind);
        assert_eq!(texts, "Poche 30 × 20 prof. 8");
        click(&mut e, &mut st, on(200.0, 100.0));
        click(&mut e, &mut st, on(210.0, 112.0));
        let (_, dim, _) = shown(&e, &st);
        assert!(matches!(&dim.kind, DimKind::Note { on, text: Some(_), .. } if on.entity == Entity::Vertex), "{:?}", dim.kind);
        st.set_tool(SheetTool::Note);
        click(&mut e, &mut st, on(20.0, 100.0));
        click(&mut e, &mut st, on(20.0, 112.0));
        let (_, dim, texts) = shown(&e, &st);
        assert!(matches!(dim.kind, DimKind::Note { text: Some(_), .. }) && texts == t!("drawing.text_default"));
        assert_eq!(st.tool, SheetTool::Select, "to be written");
        // On two lines: about its middle, its line under both.
        let DimKind::Note { on, at, .. } = dim.kind.clone() else { panic!() };
        let one = dim_shape(&e, &dim, Projection::default()).unwrap();
        let two = Dimension { kind: DimKind::Note { on, at, text: Some("Chant plaqué\nchêne".into()) }, ..dim };
        let two = dim_shape(&e, &two, Projection::default()).unwrap();
        let lines: Vec<_> = two.texts().map(|t| (t.text, t.at.y - one.text_at.y)).collect();
        assert!(lines.len() == 2 && lines[0].1 > 0.0 && (lines[0].1 + lines[1].1).abs() < 1e-9, "{lines:?}");
        assert!((one.lines[0][0].y - two.lines[0][0].y - lines[0].1).abs() < 1e-9 && two.grip == one.text_at);
    }

    /// A click picks a view, its bar with it and a drag moving it; a double click gives it the
    /// mouse, a drag turning it; Escape gives it back, the view still picked.
    #[test]
    fn a_view_is_picked_then_oriented_then_let_go() {
        use egui::Event;
        let mut h = skraft_model::History::new(skraft_model::Document::new());
        let (context, size) = (h.document().root(), DVec3::new(900.0, 300.0, 500.0));
        let primitive = skraft_model::Primitive::Box { origin: DVec3::ZERO, size };
        let add = Operation::AddPrimitive { context, primitive, placement: glam::DAffine3::IDENTITY, material: None };
        h.apply(add).unwrap();
        let hold = skraft_kernel::Held::default();
        let mut e = Editor::new(h.document().clone(), Box::new(hold.clone()));
        hold.settle(|| e.poll());
        let sheet = e.apply(Operation::AddPresentation { name: None, paper: Some(Paper::A3) }).unwrap().unwrap().sheet.unwrap();
        let add = |e: &mut Editor, at| {
            let subject = skraft_model::Subject::Model;
            let view = View {
                name: "V".into(),
                kind: ViewKind::Base { subject, look: Look::Standard(Direction::Front), scale: 0.1, at },
                style: ViewStyle::Lines,
                crop: None,
                transparent: false,
                tangent_edges: Default::default(),
                centre_lines: false,
                explode: DVec3::ZERO,
                margin: 2.0,
                border: Some(0.25),
                size: None,
            };
            let add = Operation::AddElement { to: Container::Sheet(sheet), anchor: None, element: ElementKind::View(view) };
            e.apply(add).unwrap().unwrap().element.unwrap()
        };
        let (id, other) = (add(&mut e, DVec2::new(100.0, 150.0)), add(&mut e, DVec2::new(300.0, 150.0)));
        let mut st = SheetState { zoom: 2.0, pan: DVec2::new(210.0, 148.0), ..Default::default() };
        st.show_sheet(sheet);
        let mut frame = frames();
        for _ in 0..3 {
            frame(&mut e, &mut st, vec![]);
        }
        let of = |st: &SheetState, id: Id| st.frames.iter().find(|(f, _)| *f == id).unwrap().1;
        let shown = of(&st, id);
        assert!((shown.width() / shown.height() - 94.0 / 54.0).abs() < 1e-3, "its margin around it: {shown:?}");
        let at = shown.center();
        frame(&mut e, &mut st, vec![Event::PointerMoved(at)]);
        frame(&mut e, &mut st, vec![button(at, true)]);
        frame(&mut e, &mut st, vec![button(at, false)]);
        frame(&mut e, &mut st, vec![]);
        assert!(st.selected == [id] && st.framer.is_some() && st.oriented().is_none(), "its bar, the mouse the sheet's");
        frame(&mut e, &mut st, vec![button(at, true)]);
        frame(&mut e, &mut st, vec![button(at, false)]);
        frame(&mut e, &mut st, vec![]);
        assert!(st.oriented().is_some(), "a double click");
        let look = |e: &Editor| e.document().drawing().resolve(id).unwrap().frame;
        let (before, revision) = (look(&e), e.history().revision());
        frame(&mut e, &mut st, vec![button(at, true)]);
        for k in 1..6 {
            frame(&mut e, &mut st, vec![Event::PointerMoved(at + egui::vec2(8.0, 4.0) * k as f32)]);
        }
        frame(&mut e, &mut st, vec![button(at + egui::vec2(40.0, 20.0), false)]);
        frame(&mut e, &mut st, vec![]);
        assert!(look(&e) != before && e.history().revision() == revision + 1, "turned, one step to undo");
        assert_eq!(of(&st, id).center().round(), at.round(), "in place");
        let key =
            |pressed| Event::Key { key: egui::Key::Escape, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE };
        frame(&mut e, &mut st, vec![key(true)]);
        frame(&mut e, &mut st, vec![key(false)]);
        assert!(st.selected == [id] && st.framer.is_some() && st.oriented().is_none(), "the mouse the sheet's again");
        // Moved, it aligns by what it shows, as others align with it; by its frame once it has a border.
        let level = (Container::Sheet(sheet), glam::DAffine2::IDENTITY);
        for (border, size) in [(None, DVec2::new(90.0, 50.0)), (Some(0.25), DVec2::new(94.0, 54.0))] {
            let Some(ElementKind::View(v)) = e.document().drawing().element(other).map(|el| el.kind.clone()) else { panic!() };
            e.apply(Operation::SetElement { element: other, kind: ElementKind::View(View { border, ..v }) }).unwrap();
            let mut st = SheetState { selected: vec![other], own: st.own.clone(), ..Default::default() };
            let (lo, hi) = start_moving(&e, &mut st, sheet, level.0, level.1, DVec2::ZERO).bounds.unwrap();
            assert!((hi - lo - size).length() < 1e-6, "{lo} {hi}");
            let (_, align) = snap_points(&e, e.document().drawing(), &mut st.views, sheet, &[], &[id]);
            assert!(align.iter().any(|q| q.distance(lo) < 1e-6) && align.iter().any(|q| q.distance(hi) < 1e-6));
        }
        let to = of(&st, other).center();
        frame(&mut e, &mut st, vec![Event::PointerMoved(to)]);
        frame(&mut e, &mut st, vec![button(to, true)]);
        frame(&mut e, &mut st, vec![button(to, false)]);
        frame(&mut e, &mut st, vec![]);
        assert!(st.selected == [other] && st.framer.is_some(), "another view's bar");
    }

    #[test]
    fn a_trackpad_pans_the_board_and_the_wheel_zooms_it() {
        use egui::{Modifiers, MouseWheelUnit::*};
        // The board follows the fingers: right and down, what is seen goes left and up.
        assert_eq!(scrolled(Point, egui::vec2(20.0, 10.0), Modifiers::NONE, Reversed::default()), (DVec2::new(-10.0, 5.0), 2.0));
        for (unit, mods) in [(Line, Modifiers::NONE), (Point, Modifiers::COMMAND)] {
            let (pan, zoom) = scrolled(unit, egui::vec2(0.0, 5.0), mods, Reversed::default());
            assert!(zoom > 2.0, "{unit:?} {mods:?}");
            // The point under the pointer, 50 mm left and up of the middle, stays there.
            assert!((pan + DVec2::new(-100.0, 100.0) / zoom - DVec2::new(-50.0, 50.0)).length() < 1e-9);
        }
    }

    #[test]
    fn the_wheel_and_the_fingers_zoom_are_reversed_apart() {
        use egui::{Modifiers, MouseWheelUnit::*};
        let d = egui::vec2(0.0, 5.0);
        let (wheel, fingers) = (Reversed { wheel: true, fingers: false }, Reversed { wheel: false, fingers: true });
        for (unit, mods, its, other) in [
            (Line, Modifiers::NONE, wheel, fingers),
            (Line, Modifiers::COMMAND, wheel, fingers),
            (Point, Modifiers::COMMAND, fingers, wheel),
        ] {
            assert!(scrolled(unit, d, mods, its).1 < 2.0, "{unit:?} {mods:?}");
            assert_eq!(scrolled(unit, d, mods, other), scrolled(unit, d, mods, Reversed::default()), "{unit:?} {mods:?}");
        }
        // The pan follows the fingers, whatever is reversed.
        let both = Reversed { wheel: true, fingers: true };
        assert_eq!(scrolled(Point, d, Modifiers::NONE, both), scrolled(Point, d, Modifiers::NONE, Reversed::default()));
    }
}
