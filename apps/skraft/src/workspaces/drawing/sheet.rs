//! The « Mise en plan » workspace's stage (docs/ui/drawing.md, decisions 0048 and 0050): the
//! board of every sheet of the document's drawing, panned and zoomed, one of them active with its
//! views' frames and its elements to edit; the navigator (`drawing::cards::navigator`) choosing it.

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use glam::{DAffine2, DAffine3, DMat4, DVec2, DVec3};
use skraft_i18n::t;
use skraft_model::drawing::dims::{LINE_STEP_EM, text_width};
use skraft_model::{
    Container, DimKind, Dimension, Direction, Drawing, ElementKind, Entity, EntityPath, Found, Id, Look, Operation, Orient, Paper,
    PaperAnchor, Place, Projection, Resolved, SeenBoard, Sheet, Side, Subject, View, ViewKind, ViewStyle,
};
use skraft_theme::{Inks, Theme};
use skraft_tools::{Cursor, Editor};

use crate::kit::overlay::{self, Marker};
use crate::workspaces::drawing::dialogs::view_picker::{Purpose, ViewPicker, subject_of_paths};
use crate::workspaces::drawing::sheet::board::{Board, Column};

/// Line widths on paper (millimetres), the sheet's on screen and the PDF's: a view's visible and
/// hidden lines, a free line's (lines, rectangles, circles, the border), a dimension's; the
/// hidden lines' dash and gap ([`hidden_dash`]).
pub const LINE_MM: f64 = 0.35;
pub const HIDDEN_MM: f64 = 0.18;
pub const THIN_MM: f64 = 0.25;
pub const DIM_MM: f64 = 0.18;

/// A hidden line's dash and gap for its width `width` as drawn (in the same unit): ISO 128's
/// dashed line, a dash of 12 widths and a gap of 3 — 2.16 / 0.54 mm on paper; on screen, its
/// width capped, as fine (docs/ui/drawing.md#lines).
pub fn hidden_dash(width: f64) -> [f64; 2] {
    [12.0 * width, 3.0 * width]
}

/// How a view's line of stroke `s` looks, on the board, in its picture and in the PDF alike
/// (docs/ui/drawing.md#lines): its ink (a linear grey), whether it takes the hidden lines' thin
/// width ([`HIDDEN_MM`]) rather than [`LINE_MM`], whether it is dashed ([`hidden_dash`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrokeLook {
    pub ink: f32,
    pub thin: bool,
    pub dashed: bool,
}

impl StrokeLook {
    pub fn of(s: skraft_tools::hidden_lines::Stroke) -> Self {
        use skraft_tools::hidden_lines::Stroke;
        match s {
            Stroke::Bold => StrokeLook { ink: 0.01, thin: false, dashed: false },
            Stroke::Thin => StrokeLook { ink: 0.25, thin: true, dashed: false },
            Stroke::Dashed => StrokeLook { ink: 0.25, thin: true, dashed: true },
        }
    }

    /// Its ink as an sRGB byte (egui's, the PDF's).
    pub fn grey(self) -> u8 {
        skraft_theme::srgb_byte(self.ink)
    }

    /// Its width on paper (millimetres).
    pub fn mm(self) -> f64 {
        if self.thin { HIDDEN_MM } else { LINE_MM }
    }
}

/// A document's sheet shown and how it is seen (the sheet and the camera kept in its file,
/// [`skraft_model::SeenBoard`]).
#[derive(Clone, Debug, Default)]
pub struct SheetState {
    /// An element as a setting being dragged in its info shows it, not in the document yet.
    pub trying: Option<(Id, ElementKind)>,
    /// What is anchored, kept in place as it changes size.
    holding: hold::Holding,
    /// The view whose exploding is set axis by axis in its info.
    pub explode_apart: Option<Id>,
    /// The sheet shown: none, the first of the presentation shown.
    pub current: Option<Id>,
    /// Two fingers pan and pinch the board (docs/ui/touch.md).
    pub touch: crate::kit::touch::TwoFingers,
    /// A finger dragged from nothing with the select tool pans the board, until lifted.
    pub finger_pan: bool,
    /// The presentation shown: the sheet's, kept while it has none (docs/ui/drawing.md#navigator).
    presentation: Option<Id>,
    /// The navigator's rows unfolded, and the sheet they were last unfolded for.
    pub tree_open: skraft_model::FastSet<egui::Id>,
    pub tree_shown: Option<Id>,
    /// The board point at the stage's centre, in millimetres.
    pan: DVec2,
    /// Points per millimetre of paper.
    zoom: f64,
    /// What the camera is to frame at the next frame (docs/ui/drawing.md#framing).
    framing: Option<Framing>,
    /// The active sheet and its place on the board last frame: the camera follows it when the
    /// layout changes.
    follow: Option<(Id, DVec2)>,
    /// The sheet the last click made active: a double click then frames it.
    activated: Option<Id>,
    /// The elements picked on the sheet (a click, Shift+click, a rectangle), what the commands
    /// change.
    pub selected: Vec<Id>,
    /// What a click on the sheet does.
    pub tool: SheetTool,
    /// The selection being dragged.
    moving: Option<Moving>,
    /// Where the selection rectangle being drawn starts (screen points).
    marquee: Option<egui::Pos2>,
    /// The pointer over the sheet last frame (screen points), for the status bar.
    pointer: Option<egui::Pos2>,
    /// The handle being dragged.
    grip: Option<Grip>,
    /// The shape last made or the handle last let go, which a value typed changes
    /// (docs/ui/drawing.md#measurements); dropped once the element is changed otherwise.
    amend: Option<Grip>,
    /// What the measurements box shows: its label and the current value.
    measure: Option<(String, String)>,
    /// Where the shape being drawn last went: a value is typed with the pointer anywhere.
    sketch_to: Option<DVec2>,
    /// A value typed in the measurements box, to apply (the app puts it).
    pub typed: Option<String>,
    /// Esc was taken by the measurements box this frame (what was typed dropped).
    pub esc_eaten: bool,
    /// The views' frames on screen last frame, bottom first: what a press lands on.
    frames: Vec<(Id, egui::Rect)>,
    /// The boxes of those turned, within their frames: a press lands in them.
    turned: HashMap<Id, [egui::Pos2; 4]>,
    /// Their boxes in the axes of the level open, last frame, and in their own, turned with them
    /// ([`Drawing::box_axes_of`]).
    boxes: HashMap<Id, (DVec2, DVec2)>,
    own: HashMap<Id, (DVec2, DVec2)>,
    /// The occurrences entered, from the sheet down (docs/ui/drawing.md#compositions): what they place
    /// is edited, the rest faded.
    pub open: Vec<Id>,
    /// The box of what the level open shows, in its axes: a click off it leaves it.
    open_box: Option<(DVec2, DVec2)>,
    /// The compositions entered last frame: one left empty goes.
    was_open: Vec<Id>,
    /// A definition to place on the sheet shown (the navigator's menu).
    pub place_composition: Option<Id>,
    /// What the navigator or the clipboard ask of the stage, done at its next frame (it has the
    /// editor, and the pointer in the level open).
    pub asked: Option<SheetAsk>,
    /// The library's compositions: search, rows and outlines.
    pub library: crate::workspaces::drawing::cards::library::CompositionsState,
    /// The composition being dragged from that card, placed where it is let go.
    pub carried: Option<Id>,
    /// The dialog choosing what a view shows, while open.
    pub picker: Option<ViewPicker>,
    /// The view being placed by [`SheetTool::Place`].
    placing: Option<Placing>,
    /// The base view picked alone, or oriented by the mouse ([`SheetState::oriented`]).
    pub framer: Option<framer::ViewFramer>,
    /// What the entity info shows while nothing is picked.
    pub info: InfoOn,
    /// What each view shows, for the document's revision and the meshes' generation.
    views: ViewsCache,
    /// The user's parts list options, a document's taking them with its first numbers shown.
    pub parts_defaults: skraft_model::cutlist::PartsOptions,
    /// Where the rectangle or line being drawn starts (sheet millimetres).
    sketch: Option<DVec2>,
    /// What a dimension's tool picked so far: the view, the anchors.
    picks: Vec<(Id, skraft_model::Anchor)>,
    /// The run taken up again, as the points picked and the pointer make it.
    taken: Option<(Id, Dimension)>,
    /// Where the pointer last put the line of the run being made.
    run_to: Option<DVec2>,
    /// The sheet's linear dimensions' lines a linear one being placed snaps on, taken once its
    /// points are picked.
    dim_lines: Option<Vec<(DVec2, DVec2)>>,
    /// The navigator's anchor of a range and arrow keys' row (docs/ui/interface.md#selecting-in-a-list).
    pub tree_marks: crate::kit::list_select::Marks<crate::workspaces::drawing::cards::navigator::ElementKey>,
}

/// What the camera is asked to frame.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Framing {
    /// Every sheet.
    Board,
    /// A sheet whole.
    Sheet(Id),
    /// The column of a presentation without a sheet.
    Column(Id),
    /// A sheet, only if it is off screen.
    Reveal(Id),
}

/// The element picked on the sheet shown, if it is still there.
pub fn selected_element<'a>(e: &'a Editor, st: &SheetState) -> Option<&'a skraft_model::Element> {
    match selection(e, st).as_slice() {
        [one] => Some(*one),
        _ => None,
    }
}

/// The elements picked on the sheet shown that are still there.
pub fn selection<'a>(e: &'a Editor, st: &SheetState) -> Vec<&'a skraft_model::Element> {
    let d = e.document().drawing();
    let Some(list) = st.container(d).and_then(|c| d.elements_in(c)) else { return Vec::new() };
    list.iter().filter(|el| st.selected.contains(&el.id)).collect()
}

/// What is picked, as a fragment to paste, with the box it covers in the level open.
pub fn copy_selected(e: &Editor, st: &SheetState) -> Option<(Arc<skraft_model::Document>, (DVec2, DVec2))> {
    let ids: Vec<Id> = selection(e, st).iter().map(|el| el.id).collect();
    let to = st.container(e.document().drawing())?;
    let fragment = e.document().elements_fragment(to, &ids).ok()?;
    let bounds = ids.iter().filter_map(|id| st.boxes.get(id).copied()).reduce(around).unwrap_or((DVec2::ZERO, DVec2::ZERO));
    Some((Arc::new(fragment), bounds))
}

/// Everything in the level open picked, but what is hidden or locked.
pub fn select_all(e: &Editor, st: &mut SheetState) {
    let d = e.document().drawing();
    let list = st.container(d).and_then(|c| d.elements_in(c)).unwrap_or(&[]);
    st.selected = list.iter().filter(|el| !el.hidden && !el.locked).map(|el| el.id).collect();
}

/// How far box `lo`–`hi` must move to lie on `paper`; too large for it, centred on it.
fn offset_into(lo: DVec2, hi: DVec2, paper: Paper) -> DVec2 {
    let along = |lo: f64, hi: f64, room: f64| {
        if hi - lo > room {
            (room - lo - hi) / 2.0
        } else if lo < 0.0 {
            -lo
        } else if hi > room {
            room - hi
        } else {
            0.0
        }
    };
    DVec2::new(along(lo.x, hi.x, paper.width), along(lo.y, hi.y, paper.height))
}

/// What something drawn covers, measured alike in any axes: discs, a point's without a radius. A
/// box would grow as it turns, and a composition's with it.
#[derive(Clone, Debug, Default)]
struct Extent(Vec<(DVec2, f64)>);

impl Extent {
    fn boxed((lo, hi): (DVec2, DVec2)) -> Self {
        Self::points(skraft_model::corners_through(DAffine2::IDENTITY, (lo, hi)))
    }

    fn points(points: impl IntoIterator<Item = DVec2>) -> Self {
        Extent(points.into_iter().map(|q| (q, 0.0)).collect())
    }

    fn disc(center: DVec2, radius: f64) -> Self {
        Extent(vec![(center, radius)])
    }

    /// A line's, a circle's, the box `bounds` of any other figure.
    fn of_figure(kind: &ElementKind, bounds: (DVec2, DVec2)) -> Self {
        match kind {
            ElementKind::Line { from, to } => Self::points([*from, *to]),
            ElementKind::Circle { center, radius } => Self::disc(*center, *radius),
            _ => Self::boxed(bounds),
        }
    }

    /// The upright box around it taken by `t`, which keeps the lengths.
    fn through(&self, t: DAffine2) -> Option<(DVec2, DVec2)> {
        let of = |(q, r): &(DVec2, f64)| {
            let q = t.transform_point2(*q);
            (q - DVec2::splat(*r), q + DVec2::splat(*r))
        };
        self.0.iter().map(of).reduce(around)
    }
}

/// What the bubble of `mark` covers, its view's marks counted from `origin`.
fn mark_extent(origin: DVec2, mark: &skraft_model::PartMark) -> Extent {
    let (at, half) = (origin + mark.at, mark.size / 2.0);
    if mark.round { Extent::disc(at, half.x) } else { Extent::boxed((at - half, at + half)) }
}

/// What `el` covers, in its own axes; an occurrence nothing of its own.
fn extent_of(
    ctx: &egui::Context,
    e: &Editor,
    views: &mut ViewsCache,
    el: &skraft_model::Element,
    projection: Projection,
) -> Option<Extent> {
    Some(Extent::boxed(match &el.kind {
        ElementKind::Rect { min, max } | ElementKind::Image { min, max, .. } => (*min, *max),
        kind @ (ElementKind::Line { .. } | ElementKind::Circle { .. }) => return Some(Extent::of_figure(kind, Default::default())),
        ElementKind::Text { at, text, size, by } => {
            let longest = text.lines().max_by_key(|l| l.chars().count()).unwrap_or("x");
            let width = text_width(longest, *size);
            let rows = text.lines().count().max(1) as f64;
            let size = DVec2::new(width, rows * size * LINE_STEP_EM);
            let lo = *at - by.of_box(DVec2::ZERO, size);
            (lo, lo + size)
        }
        ElementKind::View(_) => view_frame(e, &e.document().drawing().resolve_as(el.id, projection)?),
        ElementKind::Dimension(dim) => return Some(Extent::points(dim_shape(e, dim, projection)?.points())),
        ElementKind::PartsTable(t) => views.table(ctx, e, e.document().drawing(), t).bounds(t),
        ElementKind::Marks(m) => {
            let marks = views.marks(e, e.document().drawing(), m, projection)?;
            return Some(Extent(marks.marks.iter().flat_map(|x| mark_extent(marks.origin, x).0).collect()));
        }
        ElementKind::Occurrence(_) => return None,
    }))
}

/// The box around both.
fn around(a: (DVec2, DVec2), b: (DVec2, DVec2)) -> (DVec2, DVec2) {
    (a.0.min(b.0), a.1.max(b.1))
}

/// The box on its sheet of what `shown` shows.
fn shown_box(ctx: &egui::Context, e: &Editor, views: &mut ViewsCache, shown: &skraft_model::drawing::Placed) -> Option<(DVec2, DVec2)> {
    extent_of(ctx, e, views, shown.element, shown.projection)?.through(shown.transform)
}

/// Is element `id` held to a point of the paper, which it follows by itself?
fn is_anchored(d: &Drawing, id: Id) -> bool {
    d.element(id).is_some_and(|el| el.anchor.is_some())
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

/// Is point `p` on the stage itself, no card over it?
fn on_stage(ctx: &egui::Context, room: egui::Rect, p: egui::Pos2) -> bool {
    room.contains(p) && ctx.layer_id_at(p).is_none_or(|l| crate::kit::depth::lets_through(l.order))
}

/// Sheet `id` made active, the camera staying where it is.
fn make_active(st: &mut SheetState, board: &Board, id: Id) {
    st.show_sheet(id);
    st.info = InfoOn::Sheet;
    st.follow = board.sheet(id).map(|s| (id, s.origin));
}

/// May the elements `picked` leave their sheet? Not what hangs on a view (a projected view, a
/// dimension, a parts list) without it (docs/ui/drawing.md#moving-between-sheets).
fn can_leave_sheet(d: &Drawing, picked: &[Id]) -> bool {
    !picked.is_empty()
        && picked
            .iter()
            .all(|id| d.element(*id).is_some_and(|el| el.kind.hung_on().is_none() || follows(d, *id, picked, ElementKind::hung_on)))
}

/// The selection, dragged by `offset` on sheet `from`, let go over sheet `to`: it moves there, where
/// it was let go on the board, what moved picked, that sheet active, in one step.
fn drop_on_sheet(e: &mut Editor, st: &mut SheetState, board: &Board, from: Id, to: Id, offset: DVec2) {
    let (Some(a), Some(b)) = (board.sheet(from), board.sheet(to)) else { return };
    let offset = a.origin + offset - b.origin;
    // A failure is the editor's toast already.
    if let Ok(Some(o)) = e.apply(Operation::MoveElements { elements: st.selected.clone(), to, offset, copy: false }) {
        make_active(st, board, to);
        st.selected = o.elements;
    }
}

/// The box on sheet `sheet` of the elements `ids` with their families, those anchored to the
/// paper left out (they keep their corner on any paper).
fn free_bounds(ctx: &egui::Context, e: &Editor, sheet: Id, ids: &[Id]) -> Option<(DVec2, DVec2)> {
    let doc = e.document();
    let d = doc.drawing();
    let members = doc.families(Container::Sheet(sheet), ids).ok()?;
    let free = d.placed(sheet).into_iter().filter(|shown| members.contains(&shown.top()) && !is_anchored(d, shown.top()));
    let mut views = ViewsCache::default();
    free.filter_map(|shown| shown_box(ctx, e, &mut views, &shown)).reduce(around)
}

/// Does what was asked of the stage; `centre`: the stage's on screen.
fn run_ask(ctx: &egui::Context, e: &mut Editor, st: &mut SheetState, ask: SheetAsk, centre: egui::Pos2) {
    match ask {
        SheetAsk::NewSheet(presentation) => {
            st.show_presentation(e.document().drawing(), presentation);
            new_sheet(e, st);
        }
        SheetAsk::SheetFrom { template, sheet, name, presentation } => {
            st.show_presentation(e.document().drawing(), presentation);
            sheet_from(e, st, template, sheet, name);
        }
        SheetAsk::PresentationFrom(template) => {
            presentation_from(e, st, template);
        }
        SheetAsk::Paste { fragment, bounds, in_place, linked } => {
            let d = e.document().drawing();
            let Some(sheet) = st.shown(d).map(|s| s.id) else { return };
            let (to, place) = d.opened(sheet, &st.open).unwrap_or((Container::Sheet(sheet), DAffine2::IDENTITY));
            let aside = DVec2::new(10.0, -10.0);
            let offset = match (in_place, st.pointer) {
                (true, _) => DVec2::ZERO,
                // At the pointer while it is on the active sheet's paper.
                (false, Some(p)) => {
                    let origin = Board::of(d).sheet(sheet).map_or(DVec2::ZERO, |s| s.origin);
                    let pv = Paperview::new(centre, st.pan, st.zoom).at(origin);
                    let (on, paper) = (pv.to_sheet(p), d.sheet(sheet).map_or(DVec2::ZERO, |s| s.paper.size()));
                    if on.cmpge(DVec2::ZERO).all() && on.cmple(paper).all() {
                        pv.placed(place).to_sheet(p) - (bounds.0 + bounds.1) / 2.0
                    } else {
                        aside
                    }
                }
                (false, None) => aside,
            };
            // A failure is the editor's toast already.
            if let Ok(Some(o)) = e.apply(Operation::PasteElements { fragment, to, offset, linked }) {
                st.selected = o.elements;
                st.amend = None;
            }
        }
        SheetAsk::CopySheet { sheet, presentation, index } => {
            // A failure is the editor's toast already.
            if let Ok(Some(o)) = e.apply(Operation::CopySheet { sheet, presentation, index })
                && let Some(s) = o.sheet
            {
                st.show_sheet(s);
                st.info = InfoOn::Sheet;
            }
        }
        SheetAsk::Drop { elements, to, copy } => {
            let d = e.document().drawing();
            let Some(Container::Sheet(from)) = elements.first().and_then(|id| d.container_of(*id)) else { return };
            let Some(paper) = d.sheet(to).map(|s| s.paper) else { return };
            let offset = if from == to {
                DVec2::new(5.0, -5.0)
            } else {
                free_bounds(ctx, e, from, &elements).map_or(DVec2::ZERO, |(lo, hi)| offset_into(lo, hi, paper))
            };
            // A failure is the editor's toast already.
            if let Ok(Some(o)) = e.apply(Operation::MoveElements { elements, to, offset, copy }) {
                st.show_sheet(to);
                st.selected = o.elements;
            }
        }
    }
}

/// The views among them.
pub fn selected_views<'a>(e: &'a Editor, st: &SheetState) -> Vec<(Id, &'a View)> {
    selection(e, st)
        .into_iter()
        .filter_map(|el| match &el.kind {
            ElementKind::View(v) => Some((el.id, v)),
            _ => None,
        })
        .collect()
}

/// Is element `id` carried by another of `moved` (a view projected from one, a dimension
/// through one), so that it is not moved itself?
fn carried(d: &Drawing, id: Id, moved: &[Id]) -> bool {
    follows(d, id, moved, ElementKind::carried_by)
}

/// Does `id` hang, by what `on` names and at any depth, on one of `others`?
fn follows(d: &Drawing, id: Id, others: &[Id], on: fn(&ElementKind) -> Option<Id>) -> bool {
    let Some(by) = d.element(id).and_then(|el| on(&el.kind)) else { return false };
    others.contains(&by) || follows(d, by, others, on)
}

/// The elements of `moved` that move themselves, and what they become moved by `offset`; `normals`:
/// the way the linear dimensions' offsets go ([`Moving::normals`]).
fn moves(d: &Drawing, moved: &[Id], offset: DVec2, normals: &HashMap<Id, DVec2>) -> Vec<(Id, ElementKind)> {
    let to = |el: &skraft_model::Element| {
        let offset = d.axes_of(el.id).inverse().transform_vector2(offset);
        match (&el.kind, normals.get(&el.id)) {
            (ElementKind::Dimension(dim), Some(n)) => line_moved(dim, *n, offset),
            (kind, _) => kind.dragged(offset),
        }
    };
    let own = moved.iter().filter(|id| !carried(d, **id, moved)).filter_map(|id| d.element(*id));
    // Marks go by themselves nowhere.
    own.map(|el| (el.id, el, to(el))).filter(|(_, el, kind)| el.kind != *kind).map(|(id, _, kind)| (id, kind)).collect()
}

/// What is asked of the stage for its next frame.
#[derive(Clone, Debug)]
pub enum SheetAsk {
    /// What was copied, at the pointer or `in_place`; `linked`: from this document, in a state
    /// it still knows.
    Paste { fragment: Arc<skraft_model::Document>, bounds: (DVec2, DVec2), in_place: bool, linked: bool },
    /// A blank sheet in presentation `.0`.
    NewSheet(Id),
    /// A sheet of `template` (`sheet`: none, its first) in `presentation`.
    SheetFrom { template: Arc<skraft_model::Document>, sheet: Option<Id>, name: Option<String>, presentation: Id },
    /// A presentation from a template.
    PresentationFrom(Arc<skraft_model::Document>),
    /// Elements dragged in the navigator onto sheet `to`, moved or copied.
    Drop { elements: Vec<Id>, to: Id, copy: bool },
    /// A copy of sheet `sheet` at `index` of `presentation`, made active.
    CopySheet { sheet: Id, presentation: Id, index: usize },
}

/// What the entity info shows while nothing is picked (docs/ui/drawing.md#entity-info).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InfoOn {
    #[default]
    Sheet,
    Presentation,
    Document,
}

/// What a click on the sheet does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetTool {
    /// Picks a view; a drag moves it, elsewhere pans.
    #[default]
    Select,
    /// Places views projected from `base` on the side the pointer is (« Vue projetée »).
    Project {
        base: Id,
    },
    /// A click places the new view chosen in the dialog (« Nouvelle vue »).
    Place,
    /// A click places the parts list of `view` (« Nomenclature »).
    PartsTable {
        view: Id,
    },
    /// A click puts a text there (« Texte »).
    Text,
    /// A drag draws a rectangle (« Rectangle »), a circle from its centre (« Cercle »), a line
    /// (« Trait »).
    Rect,
    Circle,
    Line,
    /// Dimensions (docs/ui/drawing.md#dimensions): linear (two vertices, then its line),
    /// radius and diameter (a circular edge or a round's straight edge, then its text), angle
    /// (two straight edges, then its arc), rise (an arc, then its line), chamfer (an edge of a chamfer, then its text).
    Linear,
    Radius,
    Diameter,
    Rise,
    Angle,
    Chamfer,
    /// Several points from one origin on one line (an origin, points, then its line).
    Run,
    /// What is written of a vertex, of a centre, of an edge or of an outline (it, then its text).
    Note,
}

impl SheetTool {
    /// The tool a command (`drawing.tool_*`) starts.
    pub fn of(id: &str) -> Option<SheetTool> {
        match id {
            "drawing.tool_text" => Some(SheetTool::Text),
            "drawing.tool_rect" => Some(SheetTool::Rect),
            "drawing.tool_circle" => Some(SheetTool::Circle),
            "drawing.tool_line" => Some(SheetTool::Line),
            "drawing.dim_linear" => Some(SheetTool::Linear),
            "drawing.dim_radius" => Some(SheetTool::Radius),
            "drawing.dim_diameter" => Some(SheetTool::Diameter),
            "drawing.dim_rise" => Some(SheetTool::Rise),
            "drawing.dim_angle" => Some(SheetTool::Angle),
            "drawing.dim_chamfer" => Some(SheetTool::Chamfer),
            "drawing.dim_run" => Some(SheetTool::Run),
            "drawing.dim_note" => Some(SheetTool::Note),
            _ => None,
        }
    }
}

/// The paper's margin around a sheet framed whole, as a share of its size.
const FIT_MARGIN: f64 = 1.08;
/// Standard scales, paper over model, largest first.
pub const SCALES: &[f64] = &[
    10.0,
    5.0,
    2.0,
    1.0,
    1.0 / 2.0,
    1.0 / 5.0,
    1.0 / 10.0,
    1.0 / 20.0,
    1.0 / 25.0,
    1.0 / 50.0,
    1.0 / 100.0,
    1.0 / 200.0,
    1.0 / 500.0,
    1.0 / 1000.0,
    1.0 / 2000.0,
    1.0 / 5000.0,
];

use skraft_tools::vcb::{Vcb, VcbKind, VcbValue};

/// Is `p` in the convex `quad`, drawn clockwise on screen?
fn encloses(quad: &[egui::Pos2; 4], p: egui::Pos2) -> bool {
    (0..4).all(|k| {
        let (a, b) = (quad[k], quad[(k + 1) % 4]);
        (b - a).rot90().dot(p - a) <= 0.0
    })
}

impl SheetState {
    /// What a press at `p` (on screen) lands on: the topmost element right in the level open,
    /// by its frame drawn last frame.
    pub(super) fn frame_at(&self, p: egui::Pos2) -> Option<Id> {
        self.frames_at(p).next()
    }

    /// Every one there, the topmost first.
    fn frames_at(&self, p: egui::Pos2) -> impl Iterator<Item = Id> {
        let within = move |(id, r): &&(Id, egui::Rect)| r.contains(p) && self.turned.get(id).is_none_or(|q| encloses(q, p));
        self.frames.iter().rev().filter(within).map(|(id, _)| *id)
    }

    /// What is anchored put back as it changed size by itself ([`hold::Holding::hold`]), the drawing
    /// `shown` or not.
    pub fn hold_anchored(&mut self, ctx: &egui::Context, e: &mut Editor, shown: bool) {
        self.holding.hold(ctx, e, shown, &mut self.views);
    }

    /// Element `id`'s box in its own axes ([`Drawing::box_axes_of`]), as drawn last frame.
    pub fn box_of(&self, id: Id) -> Option<(DVec2, DVec2)> {
        self.own.get(&id).copied()
    }

    /// The box that places it: [`Self::box_of`], without what nothing shows of a view's frame
    /// ([`View::aligned`]).
    pub fn place_of(&self, d: &Drawing, id: Id) -> Option<(DVec2, DVec2)> {
        let frame = self.box_of(id)?;
        Some(d.view(id).map_or(frame, |v| v.aligned(frame)))
    }

    /// An element as a gesture or a setting under way shows it, not in the document yet.
    pub fn tried(&self) -> Option<(Id, ElementKind)> {
        self.framer
            .as_ref()
            .and_then(|f| f.under_way())
            .or_else(|| self.trying.clone())
            .or_else(|| self.taken.clone().map(|(id, dim)| (id, ElementKind::Dimension(dim))))
    }

    /// The presentation shown: the sheet's, else the one last shown, else the first.
    pub fn presentation<'a>(&self, d: &'a Drawing) -> Option<&'a skraft_model::Presentation> {
        self.current
            .and_then(|s| d.presentation_of(s))
            .or_else(|| self.presentation.and_then(|p| d.presentation(p)))
            .or_else(|| d.presentations.first())
    }

    /// The sheet shown: `current` if it still is, else the first of the presentation shown.
    pub fn shown<'a>(&self, d: &'a Drawing) -> Option<&'a Sheet> {
        self.current.and_then(|id| d.sheet(id)).or_else(|| self.presentation(d)?.sheets.first())
    }

    /// Where its projected views go: the presentation shown's.
    pub fn projection(&self, d: &Drawing) -> Projection {
        self.presentation(d).map_or_else(Projection::default, |p| p.projection)
    }

    /// What holds what is edited now: the composition of the last occurrence entered, else the sheet
    /// shown.
    pub fn container(&self, d: &Drawing) -> Option<Container> {
        let s = self.shown(d)?;
        Some(d.opened(s.id, &self.open).map_or(Container::Sheet(s.id), |(c, _)| c))
    }

    /// What is tied to the elements picked, not picked itself: a view, those projected from it, its
    /// dimensions, its marks, its parts lists (docs/ui/drawing.md#tied-elements).
    pub fn tied(&self, doc: &skraft_model::Document) -> Vec<Id> {
        if self.selected.is_empty() {
            return Vec::new();
        }
        let mut out = self.container(doc.drawing()).and_then(|c| doc.families(c, &self.selected).ok()).unwrap_or_default();
        out.retain(|id| !self.selected.contains(id));
        out
    }

    /// Sheet `id` shown, what was being drawn on the other one dropped.
    pub fn show_sheet(&mut self, id: Id) {
        if self.current != Some(id) {
            self.current = Some(id);
            self.amend = None;
            self.drop_picks();
            self.sketch = None;
            self.selected.clear();
            self.open.clear();
            // What the pointer landed on was the other sheet's.
            self.frames.clear();
            self.boxes.clear();
            self.own.clear();
            self.open_box = None;
            self.grip = None;
            self.moving = None;
            self.marquee = None;
        }
    }

    /// Occurrence `id`, in the level open, entered.
    pub fn enter(&mut self, id: Id) {
        self.open.push(id);
        self.selected.clear();
        self.amend = None;
        self.drop_picks();
        self.sketch = None;
    }

    /// One level up, nothing picked, as leaving a level in Modelling
    /// (docs/model/opening-a-part.md#opening-and-closing).
    pub fn leave(&mut self) {
        if self.open.pop().is_some() {
            self.selected.clear();
            self.amend = None;
            self.drop_picks();
            self.sketch = None;
        }
    }

    /// The levels open moved to `path`: kept as far as they agree with it, the others left, then
    /// its occurrences entered, down to the first hidden or locked (not entered).
    pub fn open_to(&mut self, d: &Drawing, path: &[Id]) {
        let k = self.open.iter().zip(path).take_while(|(a, b)| a == b).count();
        if k < self.open.len() {
            self.open.truncate(k);
            self.selected.clear();
            self.amend = None;
            self.drop_picks();
            self.sketch = None;
        }
        for &id in &path[k..] {
            if d.element(id).is_none_or(|el| el.hidden || el.locked) {
                break;
            }
            self.enter(id);
        }
    }

    /// Presentation `id` shown, at its first sheet (none while it has none).
    pub fn show_presentation(&mut self, d: &Drawing, id: Id) {
        if self.presentation(d).is_some_and(|p| p.id == id) {
            return;
        }
        self.presentation = Some(id);
        match d.presentation(id).and_then(|p| p.sheets.first()) {
            Some(s) => self.show_sheet(s.id),
            None => {
                self.current = None;
                self.selected.clear();
                self.open.clear();
            }
        }
    }

    /// Is the camera still to frame something?
    pub fn framing_asked(&self) -> bool {
        self.framing.is_some()
    }

    /// What a file keeps of it; none while the board was never shown.
    pub fn seen(&self) -> Option<SeenBoard> {
        (self.zoom > 0.0).then_some(SeenBoard { sheet: self.current, presentation: self.presentation, pan: self.pan, zoom: self.zoom })
    }

    /// Back to what a file kept (it is untrusted): a sheet or presentation gone is left out, a
    /// camera that cannot be one leaves the board to be framed.
    pub fn restore(&mut self, d: &Drawing, seen: &SeenBoard) {
        if !seen.pan.is_finite() || !seen.zoom.is_finite() || seen.zoom <= 0.0 {
            return;
        }
        self.current = seen.sheet.filter(|id| d.sheet(*id).is_some());
        self.presentation = seen.presentation.filter(|id| d.presentation(*id).is_some());
        self.pan = seen.pan;
        self.zoom = seen.zoom.clamp(0.01, 200.0);
        // Already followed: else it would be brought on screen, the view kept lost.
        let board = Board::of(d);
        self.follow = self.shown(d).and_then(|s| board.sheet(s.id)).map(|s| (s.id, s.origin));
    }

    /// Frames the whole board at the next frame.
    pub fn refit(&mut self) {
        self.framing = Some(Framing::Board);
    }

    /// Frames sheet `id` whole at the next frame.
    pub fn frame_sheet(&mut self, id: Id) {
        self.framing = Some(Framing::Sheet(id));
    }

    /// Brings sheet `id` on screen at the next frame, if it is not.
    pub fn reveal_sheet(&mut self, id: Id) {
        self.framing = Some(Framing::Reveal(id));
    }

    /// Frames the sheet shown of presentation `id`, or its column while it has none.
    pub fn frame_presentation(&mut self, d: &Drawing, id: Id) {
        let shown = self.shown(d).filter(|s| d.presentation_of(s.id).is_some_and(|p| p.id == id));
        self.framing = Some(shown.map_or(Framing::Column(id), |s| Framing::Sheet(s.id)));
    }

    /// The view the mouse orients ([`framer::open`]).
    pub fn oriented(&self) -> Option<&framer::ViewFramer> {
        self.framer.as_ref().filter(|f| f.active)
    }

    /// The status bar's hint on the sheet (docs/ui/drawing.md#placing-views): what the tool
    /// does at its step.
    pub fn status(&self) -> String {
        if let Some(f) = self.oriented().filter(|_| self.grip.is_none()) {
            return if f.turns() { t!("drawing.hint.frame_view") } else { t!("drawing.hint.frame_straight_view") };
        }
        let back = || t!("drawing.hint.back");
        match self.tool {
            SheetTool::Select if self.grip.is_some() => t!("drawing.hint.grip"),
            SheetTool::Select => match (self.marquee, self.pointer) {
                (Some(from), Some(p)) if p.x < from.x => t!("tool.select.hint.crossing"),
                (Some(_), _) => t!("tool.select.hint.window"),
                _ if self.moving.is_some() => t!("drawing.hint.moving"),
                _ if self.framer.is_some() => t!("drawing.hint.select_view"),
                _ if !self.open.is_empty() => t!("drawing.hint.select_open"),
                _ => t!("drawing.hint.select"),
            },
            SheetTool::Project { .. } => t!("drawing.hint.project"),
            SheetTool::Place => t!("drawing.hint.place_view"),
            SheetTool::PartsTable { .. } => t!("drawing.hint.place_parts_table"),
            SheetTool::Text => t!("drawing.hint.text"),
            SheetTool::Rect if self.sketch.is_some() => t!("drawing.hint.rect_second"),
            SheetTool::Circle if self.sketch.is_some() => t!("drawing.hint.circle_second"),
            SheetTool::Line if self.sketch.is_some() => t!("drawing.hint.line_second"),
            SheetTool::Rect => t!("drawing.hint.rect"),
            SheetTool::Circle => t!("drawing.hint.circle"),
            SheetTool::Line => t!("drawing.hint.line"),
            SheetTool::Linear => match self.picks.len() {
                0 => t!("drawing.hint.linear_first"),
                1 => format!("{} · {}", t!("drawing.hint.linear_second"), back()),
                _ => format!("{} · {}", t!("drawing.hint.linear_place"), back()),
            },
            SheetTool::Radius | SheetTool::Diameter => match self.picks.len() {
                0 if self.tool == SheetTool::Diameter => t!("drawing.hint.diameter_pick"),
                0 => t!("drawing.hint.circle_pick"),
                _ => format!("{} · {}", t!("drawing.hint.dim_place"), back()),
            },
            SheetTool::Rise => match self.picks.len() {
                0 => t!("drawing.hint.rise_pick"),
                _ => format!("{} · {}", t!("drawing.hint.dim_place"), back()),
            },
            SheetTool::Chamfer => match self.picks.len() {
                0 => t!("drawing.hint.chamfer_pick"),
                _ => format!("{} · {}", t!("drawing.hint.dim_place"), back()),
            },
            SheetTool::Run => match self.picks.len() {
                0 => t!("drawing.hint.run_origin"),
                1 => format!("{} · {}", t!("drawing.hint.run_point"), back()),
                _ => format!("{} · {}", t!("drawing.hint.run_place"), back()),
            },
            SheetTool::Note => match self.picks.len() {
                0 => t!("drawing.hint.note_pick"),
                _ => format!("{} · {}", t!("drawing.hint.note_place"), back()),
            },
            SheetTool::Angle => match self.picks.len() {
                0 => t!("drawing.hint.angle_first"),
                1 => format!("{} · {}", t!("drawing.hint.angle_second"), back()),
                _ => format!("{} · {}", t!("drawing.hint.dim_place"), back()),
            },
        }
    }

    /// What the measurements box shows (its label, the current value), if it takes a value.
    pub fn vcb(&self) -> Option<(String, String)> {
        self.measure.clone()
    }

    /// What a dimension's tool picked dropped, a run taken up left as it was.
    fn drop_picks(&mut self) {
        self.picks.clear();
        self.taken = None;
        self.run_to = None;
        self.dim_lines = None;
    }

    /// How many parts view `id` shows.
    pub fn parts_shown(&mut self, e: &Editor, id: Id) -> usize {
        let d = e.document().drawing();
        d.resolve(id).map_or(0, |r| self.views.get(e, id, &r).placed.len())
    }

    /// `tool` started, what the last one was doing dropped.
    pub fn set_tool(&mut self, tool: SheetTool) {
        self.amend = None;
        self.tool = tool;
        self.drop_picks();
        self.sketch = None;
        self.placing = None;
    }
}

/// The largest standard scale showing a subject of `size` (model units) within `room` (paper
/// millimetres); the smallest when even that is too large.
fn scale_to_fit(size: DVec2, room: DVec2) -> f64 {
    let fit = (room.x / size.x.max(1e-9)).min(room.y / size.y.max(1e-9));
    SCALES.iter().copied().find(|s| *s <= fit).unwrap_or(*SCALES.last().unwrap())
}

/// What a new view of the editor's selection shows: the part open, else the one occurrence
/// selected (its component, in its own axes), else the occurrences selected where they stand,
/// else the model.
fn subject_of_selection(e: &Editor) -> Subject {
    if let Some(part) = e.open_part() {
        return Subject::Component(part);
    }
    let paths: Vec<EntityPath> = e.selection().iter().map(|id| EntityPath::new(e.context().to_vec(), *id)).collect();
    subject_of_paths(e.document(), &paths)
}

/// A new sheet in the presentation shown, on the paper of its sheet made last (none: A4
/// landscape), shown.
pub fn new_sheet(e: &mut Editor, st: &mut SheetState) {
    let shown = st.presentation(e.document().drawing());
    let (presentation, paper) = (shown.map(|p| p.id), shown.map_or(Paper::DEFAULT, |p| p.next_paper()));
    if let Ok(Some(o)) = e.apply(Operation::AddSheet { presentation, name: None, paper })
        && let Some(s) = o.sheet
    {
        st.show_sheet(s);
    }
}

/// A sheet from `template`'s `sheet` (none: its first) in the presentation shown, « Feuille n »
/// unless `name` is given and free there, shown. Was it made?
pub fn sheet_from(
    e: &mut Editor,
    st: &mut SheetState,
    template: Arc<skraft_model::Document>,
    sheet: Option<Id>,
    name: Option<String>,
) -> bool {
    let shown = st.presentation(e.document().drawing());
    // A name its presentation already has: « Feuille n » instead.
    let name = name.filter(|n| !shown.is_some_and(|p| p.sheets.iter().any(|s| s.name == *n)));
    let presentation = shown.map(|p| p.id);
    match e.apply(Operation::AddSheetFrom { template, sheet, presentation, name }) {
        Ok(Some(o)) => {
            if let Some(s) = o.sheet {
                st.show_sheet(s);
            }
            true
        }
        _ => false,
    }
}

/// A presentation from `template`, shown. Was it made?
pub fn presentation_from(e: &mut Editor, st: &mut SheetState, template: Arc<skraft_model::Document>) -> bool {
    match e.apply(Operation::AddPresentationFrom { template, name: None }) {
        Ok(Some(o)) => {
            if let Some(p) = o.presentation {
                st.show_presentation(e.document().drawing(), p);
            }
            true
        }
        _ => false,
    }
}

/// A new presentation with a first sheet, A4 landscape, shown.
pub fn new_presentation(e: &mut Editor, st: &mut SheetState) {
    if let Ok(Some(o)) = e.apply(Operation::AddPresentation { name: None, paper: Some(Paper::DEFAULT) }) {
        st.presentation = o.presentation;
        if let Some(s) = o.sheet {
            st.show_sheet(s);
        }
    }
}

/// A new view being placed: what it shows, the size of its box seen from the front (model units).
#[derive(Clone, Debug)]
pub struct Placing {
    subject: Subject,
    size: Option<DVec2>,
}

/// « Nouvelle vue »: the dialog asking what it shows, the 3D selection ticked in advance
/// (decision 0051).
pub fn add_view(e: &mut Editor, st: &mut SheetState) -> Result<(), String> {
    st.shown(e.document().drawing()).ok_or_else(|| t!("drawing.no_sheet"))?;
    let subject = subject_of_selection(e);
    st.picker = Some(ViewPicker::new(e.document(), Purpose::New, subject));
    Ok(())
}

/// The dialog's answer: a new view to place, or view `id` showing `subject`, its scale, its place
/// and its frame, when it is free, kept.
pub fn picked(e: &mut Editor, st: &mut SheetState, purpose: Purpose, subject: Subject) -> Result<(), String> {
    match purpose {
        Purpose::New => {
            let (frame, perspective) = Look::Standard(Direction::Front).frame();
            let probe = Resolved {
                subject: &subject,
                frame,
                perspective,
                scale: 1.0,
                at: DVec2::ZERO,
                crop: None,
                margin: 0.0,
                explode: DVec3::ZERO,
            };
            let size = subject_box(e, &probe).map(|(lo, hi)| hi - lo);
            st.set_tool(SheetTool::Place);
            st.placing = Some(Placing { subject, size });
            Ok(())
        }
        Purpose::Change(id) => {
            let Some(ElementKind::View(view)) = e.document().drawing().element(id).map(|el| el.kind.clone()) else { return Ok(()) };
            if matches!(&view.kind, ViewKind::Base { subject: was, .. } if *was == subject) {
                return Ok(());
            }
            let (next, moved) = showing(e, id, view.clone(), subject);
            let view = framer::held(e, id, &view, next);
            // The bubbles put by hand stay on the paper as the picture does.
            let d = e.document().drawing();
            let marks = st.container(d).and_then(|c| d.elements_in(c)).into_iter().flatten().filter_map(|el| match &el.kind {
                ElementKind::Marks(m) if m.view == id && moved != DVec2::ZERO && !m.moved.is_empty() => {
                    let mut m = m.clone();
                    m.moved.iter_mut().for_each(|b| b.at -= moved);
                    Some(Operation::SetElement { element: el.id, kind: ElementKind::Marks(m) })
                }
                _ => None,
            });
            let mut all: Vec<Operation> = marks.collect();
            let set = Operation::SetElement { element: id, kind: ElementKind::View(view) };
            if all.is_empty() {
                return e.apply(set).map(|_| ());
            }
            all.insert(0, set);
            e.apply(Operation::Batch(all)).map(|_| ())
        }
    }
}

/// Base view `id`, `view`, showing `subject`, and how far on the paper what it hangs on moves. A free
/// frame stays where it is: what it showed and still shows does not move in it, else the new
/// subject comes at its middle. An automatic one is the new subject's box, its middle kept.
fn showing(e: &Editor, id: Id, view: View, subject: Subject) -> (View, DVec2) {
    let ViewKind::Base { subject: was, look, scale, at } = view.kind.clone() else { return (view, DVec2::ZERO) };
    let (frame, perspective) = look.frame();
    if perspective.is_some() {
        // Its eye stands from the subject's middle: a free frame alone is kept.
        let next = View { kind: ViewKind::Base { subject, look, scale, at }, ..view.clone() };
        let next = framer::following(e, id, &view, next);
        let to = if let ViewKind::Base { at, .. } = &next.kind { *at } else { at };
        return (next, to - at);
    }
    let resolved =
        |subject| Resolved { subject, frame, perspective, scale, at, crop: view.crop, margin: view.margin, explode: view.explode };
    let (mut to, mut crop) = (at, view.crop);
    if let Some(c) = view.crop {
        // A component is seen in its own axes, the other subjects in the model's.
        let alike = !matches!(was, Subject::Component(_)) && !matches!(subject, Subject::Component(_));
        let boxes = alike.then(|| subject_box(e, &resolved(&was)).zip(subject_box(e, &resolved(&subject)))).flatten();
        let held = boxes.and_then(|((lo, hi), (new_lo, new_hi))| {
            let by = ((new_lo + new_hi) - (lo + hi)) / 2.0 * scale;
            let half = (new_hi - new_lo) * scale / 2.0;
            // In sight still?
            ((by - half).cmplt(c.hi).all() && (by + half).cmpgt(c.lo).all()).then_some(by)
        });
        to = at + held.unwrap_or_else(|| c.middle());
        crop = Some(skraft_model::Crop { lo: c.lo + at - to, hi: c.hi + at - to });
    }
    (View { kind: ViewKind::Base { subject, look, scale, at: to }, crop, ..view }, to - at)
}

/// The view picked on the sheet shown, if it is still there.
pub fn selected_view<'a>(e: &'a Editor, st: &SheetState) -> Option<(Id, &'a View)> {
    selected_element(e, st).and_then(|el| match &el.kind {
        ElementKind::View(v) => Some((el.id, v)),
        _ => None,
    })
}

/// « Orienter la vue » on the view picked.
pub fn frame_view(e: &Editor, st: &mut SheetState) -> Result<(), String> {
    let id = selected_view(e, st).map(|(id, _)| id).ok_or_else(|| t!("drawing.no_view_selected"))?;
    framer::open(e, st, id)
}

/// Can a view be projected from the view picked, one along an axis?
pub fn can_project(e: &Editor, st: &SheetState) -> bool {
    selected_view(e, st).is_some_and(|(id, _)| e.document().drawing().resolve(id).is_some_and(|r| r.is_straight()))
}

/// « Vue projetée » from the view picked.
pub fn project_view(e: &Editor, st: &mut SheetState) -> Result<(), String> {
    if !can_project(e, st) {
        return Err(t!("drawing.no_view_selected"));
    }
    let base = selected_view(e, st).map_or(Id(0), |(id, _)| id);
    st.set_tool(SheetTool::Project { base });
    Ok(())
}

/// Deletes the elements picked (a view: with the views projected from it).
pub fn delete_selected(e: &mut Editor, st: &mut SheetState) -> Result<(), String> {
    let elements: Vec<Id> = selection(e, st).iter().map(|el| el.id).collect();
    if elements.is_empty() {
        return Err(t!("drawing.no_view_selected"));
    }
    st.selected.clear();
    e.apply(Operation::DeleteElements { elements }).map(|_| ())
}

/// Where a view projected from `base` goes for the pointer at `p` (in its axes): the
/// side it is on, past the base view's frame, and the distance between the frames' centres.
fn projection_at(e: &Editor, d: &Drawing, base: Id, p: DVec2, projection: Projection) -> Option<(Side, f64)> {
    let r = d.resolve_as(base, projection)?;
    let (lo, hi) = view_frame(e, &r);
    let half = ((hi - lo) / 2.0).max(DVec2::ONE);
    let off = p - r.at;
    if off.x.abs() <= half.x && off.y.abs() <= half.y {
        return None;
    }
    Some(if off.x.abs() / half.x >= off.y.abs() / half.y {
        (if off.x > 0.0 { Side::Right } else { Side::Left }, off.x.abs())
    } else {
        (if off.y > 0.0 { Side::Above } else { Side::Below }, off.y.abs())
    })
}

/// The style command `id` (`drawing.style_lines`, `_visible_lines`, `_rendered`, `_hybrid`) stands for.
pub fn style_of(id: &str) -> Option<ViewStyle> {
    match id {
        "drawing.style_lines" => Some(ViewStyle::Lines),
        "drawing.style_visible_lines" => Some(ViewStyle::VisibleLines),
        "drawing.style_rendered" => Some(ViewStyle::Rendered),
        "drawing.style_hybrid" => Some(ViewStyle::Hybrid),
        _ => None,
    }
}

/// The view picked drawn in `style`.
pub fn set_style(e: &mut Editor, st: &SheetState, style: ViewStyle) -> Result<(), String> {
    let views = selected_views(e, st);
    if views.is_empty() {
        return Err(t!("drawing.no_view_selected"));
    }
    let ops: Vec<Operation> = views
        .into_iter()
        .filter(|(_, v)| v.style != style)
        .map(|(id, v)| Operation::SetElement { element: id, kind: ElementKind::View(View { style, ..v.clone() }) })
        .collect();
    match ops.len() {
        0 => Ok(()),
        1 => e.apply(ops.into_iter().next().unwrap()).map(|_| ()),
        _ => e.apply(Operation::Batch(ops)).map(|_| ()),
    }
}

/// The scales a gesture stays within (paper over model).
const SCALE_RANGE: (f64, f64) = (1e-5, 100.0);

/// `s` with three significant digits as it is written (« 1:3.74 », « 2.35:1 »): what is measured on
/// the paper with the scale written is exact.
pub fn round_scale(s: f64) -> f64 {
    let three = |v: f64| {
        let step = 10f64.powi(v.log10().floor() as i32 - 2);
        // Multiplied by a whole number, or divided by one: no digit of its own added.
        if step < 1.0 { (v / step).round() / (1.0 / step).round() } else { (v / step).round() * step }
    };
    let s = s.clamp(SCALE_RANGE.0, SCALE_RANGE.1);
    if s >= 1.0 { three(s) } else { 1.0 / three(1.0 / s) }
}

/// The largest scale of three significant digits not above `s`.
fn round_scale_down(s: f64) -> f64 {
    let r = round_scale(s);
    if r <= s * (1.0 + 1e-12) { r } else { round_scale(s * (1.0 - 0.006)) }
}

/// « 1:10 », « 2:1 », « 1:3,74 ».
pub fn scale_label(scale: f64) -> String {
    let n = |v: f64| skraft_i18n::number(format!("{v:.3}").trim_end_matches('0').trim_end_matches('.'));
    if scale >= 1.0 { format!("{}:1", n(scale)) } else { format!("1:{}", n(1.0 / scale)) }
}

mod board;
mod centre_lines;
mod compositions;
mod dimensions;
mod fields;
pub(crate) mod framer;
mod grips;
mod hold;
mod lay_out;
pub(crate) mod lines;
mod paint;
mod parts;
mod pictures;
pub(crate) mod repaper;
mod snap;
mod stage;
#[cfg(test)]
mod tests;
mod view_cache;
mod visible;

pub(crate) use compositions::*;
pub(crate) use dimensions::*;
pub(crate) use fields::*;
pub(crate) use grips::*;
pub(crate) use lay_out::*;
pub use paint::text_box;
use paint::*;
pub(crate) use parts::*;
pub(crate) use pictures::*;
use snap::*;
pub(crate) use stage::*;
pub(crate) use view_cache::*;
use visible::*;
