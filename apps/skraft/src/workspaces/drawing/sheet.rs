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

#[cfg(test)]
mod tests {
    use skraft_model::kernel::{Job, JobId, JobResult, KernelService};
    use skraft_model::{Border, Document, Place, drawing::Occurrence};

    use super::*;

    /// No kernel: these sheets hold no solid.
    struct NoKernel;
    impl KernelService for NoKernel {
        fn submit(&mut self, _: JobId, _: Job) {}
        fn poll(&mut self) -> Vec<(JobId, JobResult)> {
            Vec::new()
        }
    }

    /// Hidden lines are dashed as ISO 128's dashed line, from the width drawn: 12 widths, a gap of 3.
    #[test]
    fn hidden_dash_is_iso_from_the_width() {
        let [on, off] = hidden_dash(HIDDEN_MM);
        assert!((on - 2.16).abs() < 1e-9 && (off - 0.54).abs() < 1e-9, "{on} / {off}");
        // On screen, the width capped zoomed in, the dashes stay as fine.
        let (_, capped) = screen_widths(100.0);
        assert_eq!(hidden_dash(capped as f64), [9.0, 2.25]);
    }

    /// The pattern runs on along a polyline: each segment starts where the one before left it, so
    /// that a curve cut into short segments stays dashed.
    #[test]
    fn hidden_dashes_run_on_along_a_polyline() {
        let poly = [DVec2::ZERO, DVec2::new(1.0, 0.0), DVec2::new(1.0, 2.0), DVec2::new(1.0, 10.0)];
        // 2 points a unit, a period of 5 points: 0, then 2, then 2 + 4 = 6 → 1.
        let phases: Vec<f32> = dash_phases(&poly, 2.0, [4.0, 1.0]).collect();
        assert_eq!(phases, [0.0, 2.0, 1.0]);
    }

    /// An A4 sheet holding a composition — a 40 × 20 rectangle left of its origin and a line — placed
    /// at 10 mm from the paper's bottom right corner.
    fn sheet_with_a_composition() -> (Editor, Id, Id) {
        let mut e = Editor::new(Document::new(), Box::new(NoKernel));
        let sheet = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A4 }).unwrap().unwrap().sheet.unwrap();
        let to = Container::Sheet(sheet);
        let mut add = |element| e.apply(Operation::AddElement { to, anchor: None, element }).unwrap().unwrap().element.unwrap();
        let rect = add(ElementKind::Rect { min: DVec2::new(-40.0, 0.0), max: DVec2::new(0.0, 20.0) });
        let line = add(ElementKind::Line { from: DVec2::new(-40.0, 10.0), to: DVec2::new(0.0, 10.0) });
        let group = Operation::GroupElements { elements: vec![rect, line], name: Some("Cartouche".into()) };
        let i = e.apply(group).unwrap().unwrap().element.unwrap();
        let composition = e.document().drawing().element(i).unwrap().kind.occurrence().unwrap().composition;
        let kind = ElementKind::Occurrence(Occurrence::new(composition, Place::at(DVec2::new(287.0, 10.0))));
        e.apply(Operation::SetElement { element: i, kind }).unwrap();
        e.apply(Operation::SetAnchor { element: i, anchor: Some(PaperAnchor::BottomRight) }).unwrap();
        (e, sheet, i)
    }

    /// The stamp of view `id`'s picture in `style`, at a fixed size: what changes it is the model.
    fn picture_stamp(e: &Editor, id: Id, style: ViewStyle) -> u64 {
        let r = e.document().drawing().resolve(id).unwrap();
        let data = ViewsCache::default().get(e, id, &r);
        wanted_picture((id, None), style, false, Default::default(), &r, &data, None, false, egui::vec2(400.0, 300.0), 2.0).unwrap().stamp
    }

    /// A picture grown by its margin sees as far past its frame: the frame's edge, at the
    /// whole picture's edge before, lands `margin` short of it, a line on it drawn whole.
    #[test]
    fn a_picture_grown_by_its_margin_keeps_its_frame_inside() {
        let camera = (glam::DMat4::IDENTITY, glam::Mat4::IDENTITY);
        let (lo, hi) = (DVec2::ZERO, DVec2::new(100.0, 50.0));
        let (_, proj) = super::pictures::grown(camera, (lo, hi), 1.0);
        // The frame's corner (clip 1, 1 before): 50 mm and 25 mm from the middle, the picture
        // now 51 and 26.
        let corner = proj * glam::Vec4::new(1.0, 1.0, 0.0, 1.0);
        assert!((corner.x - 50.0 / 51.0).abs() < 1e-6 && (corner.y - 25.0 / 26.0).abs() < 1e-6, "{corner}");
        assert_eq!(super::pictures::grown(camera, (lo, hi), 0.0).1, glam::Mat4::IDENTITY, "no margin, as it was");
    }

    #[test]
    fn a_view_picture_is_drawn_again_when_the_model_changes() {
        let mut h = skraft_model::History::new(Document::new());
        let root = h.document().root();
        let material = h
            .apply(Operation::AddMaterial { name: "M".into(), color: [200, 40, 40], kind: Default::default(), spec: None })
            .unwrap()
            .material
            .unwrap();
        let other = h
            .apply(Operation::AddMaterial { name: "O".into(), color: [10, 10, 10], kind: Default::default(), spec: None })
            .unwrap()
            .material
            .unwrap();
        let primitive = skraft_model::Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(1000.0, 500.0, 300.0) };
        let made =
            h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: Some(material) }).unwrap();
        let occurrence = made.created[0];
        let hold = skraft_kernel::Held::default();
        let mut e = Editor::new(h.document().clone(), Box::new(hold.clone()));
        hold.settle(|| e.poll());
        let sheet = e.apply(Operation::AddPresentation { name: None, paper: Some(Paper::A3) }).unwrap().unwrap().sheet.unwrap();
        let look = skraft_model::Look::Camera { forward: DVec3::Y, up: DVec3::Z, perspective: None };
        let kind = ViewKind::Base { subject: skraft_model::Subject::Model, look, scale: 0.2, at: DVec2::new(200.0, 150.0) };
        let element = ElementKind::View(View {
            name: "V".into(),
            kind,
            style: ViewStyle::Rendered,
            crop: None,
            transparent: false,
            tangent_edges: Default::default(),
            centre_lines: false,
            explode: DVec3::ZERO,
            margin: 0.0,
            border: None,
            size: None,
        });
        let id = e.apply(Operation::AddElement { to: Container::Sheet(sheet), anchor: None, element }).unwrap().unwrap().element.unwrap();
        hold.settle(|| e.poll());
        let rendered = picture_stamp(&e, id, ViewStyle::Rendered);
        let lines = picture_stamp(&e, id, ViewStyle::Lines);
        // On a clear ground: another picture.
        let r = e.document().drawing().resolve(id).unwrap();
        let data = ViewsCache::default().get(&e, id, &r);
        let clear = wanted_picture(
            (id, None),
            ViewStyle::Rendered,
            true,
            Default::default(),
            &r,
            &data,
            None,
            false,
            egui::vec2(400.0, 300.0),
            2.0,
        )
        .unwrap();
        assert!(clear.clear);
        assert_ne!(clear.stamp, rendered);

        // Its lines 0.35 and 0.18 mm wide on paper, 200 mm here: at 2 points a millimetre, 0.7
        // and a pixel (0.36 is less) on screen; at 10, capped at 1.5 and 0.75 (within a fifth).
        let width = |points: f32| {
            let lines = Some(Arc::new(skraft_tools::hidden_lines::ViewLines::default()));
            let w = wanted_picture(
                (id, None),
                ViewStyle::Lines,
                false,
                Default::default(),
                &r,
                &data,
                lines,
                false,
                egui::vec2(points, points * 0.3),
                2.0,
            )
            .unwrap();
            let l = w.lines.unwrap();
            // In the picture's points, to the screen's.
            (l.width as f64 * (points as f64 * 2.0) / w.size[0] as f64, l.hidden_width as f64 * (points as f64 * 2.0) / w.size[0] as f64)
        };
        let near = |a: f64, b: f64| (a / b - 1.0).abs() < 0.11;
        let (seen, hidden) = width(400.0);
        assert!(near(seen, 0.7) && near(hidden, 0.5), "{seen} {hidden}");
        let (seen, hidden) = width(2000.0);
        assert!(near(seen, 1.5) && near(hidden, 0.75), "{seen} {hidden}");

        // In visible lines: its lines alone, as in lines, but not its hidden ones.
        let ask = |style| {
            let lines = Some(Arc::new(skraft_tools::hidden_lines::ViewLines::default()));
            wanted_picture((id, None), style, false, Default::default(), &r, &data, lines, false, egui::vec2(400.0, 300.0), 2.0).unwrap()
        };
        let (visible, all) = (ask(ViewStyle::VisibleLines), ask(ViewStyle::Lines));
        assert!(visible.parts.is_empty() && all.parts.is_empty());
        assert!(!visible.lines.unwrap().hidden && all.lines.unwrap().hidden);
        assert_ne!(visible.stamp, all.stamp);
        // Until its lines come, its parts white stand in for them, in the styles of lines alone.
        let without = |style| {
            wanted_picture((id, None), style, false, Default::default(), &r, &data, None, false, egui::vec2(400.0, 300.0), 2.0).unwrap()
        };
        let stand_in = without(ViewStyle::VisibleLines);
        assert!(stand_in.white && stand_in.edges && !stand_in.parts.is_empty() && stand_in.stamp != visible.stamp);
        assert!(!visible.white && !without(ViewStyle::Hybrid).white);
        let visible_lines = picture_stamp(&e, id, ViewStyle::VisibleLines);

        // A material it does not use: nothing to draw again.
        e.apply(Operation::EditMaterial { material: other, name: "O".into(), color: [20, 20, 20] }).unwrap();
        hold.settle(|| e.poll());
        assert_eq!(picture_stamp(&e, id, ViewStyle::Rendered), rendered);

        // The one it uses: its picture, not a picture of lines alone.
        e.apply(Operation::EditMaterial { material, name: "M".into(), color: [40, 200, 40] }).unwrap();
        hold.settle(|| e.poll());
        let recoloured = picture_stamp(&e, id, ViewStyle::Rendered);
        assert_ne!(recoloured, rendered);
        assert_eq!(picture_stamp(&e, id, ViewStyle::Lines), lines);
        assert_eq!(picture_stamp(&e, id, ViewStyle::VisibleLines), visible_lines);

        // Its shape, the part keeping its id and place.
        e.apply(Operation::Stretch {
            context: vec![],
            occurrences: vec![occurrence],
            frame: DAffine3::IDENTITY,
            axis: DVec3::X,
            cuts: vec![500.0],
            moves: vec![0.0, 20.0],
            scope: Default::default(),
            cutters: None,
        })
        .unwrap();
        hold.settle(|| e.poll());
        assert_ne!(picture_stamp(&e, id, ViewStyle::Rendered), recoloured);
        assert_ne!(picture_stamp(&e, id, ViewStyle::Lines), lines, "its frame moved");
    }

    #[test]
    fn a_view_lists_the_texture_images_it_shows() {
        let mut h = skraft_model::History::new(Document::new());
        let root = h.document().root();
        let textured = |h: &mut skraft_model::History, byte: u8| {
            let material = h
                .apply(Operation::AddMaterial {
                    name: format!("M{byte}"),
                    color: [9, 9, 9],
                    kind: Some(skraft_model::MaterialKind::Solid),
                    spec: None,
                })
                .unwrap()
                .material
                .unwrap();
            let image = skraft_model::Asset::new([&b"\x89PNG\r\n\x1a\n"[..], &[byte]].concat()).unwrap();
            let texture = skraft_model::Texture { image: image.id(), size: [100.0, 100.0], rotation: 0.0 };
            let id = texture.image.clone();
            h.apply(Operation::SetTexture { material, texture: Some(texture), image: Some(image), color: None }).unwrap();
            (material, id)
        };
        let (shown, image) = textured(&mut h, 1);
        textured(&mut h, 2);
        let primitive = skraft_model::Primitive::Box { origin: DVec3::ZERO, size: DVec3::splat(100.0) };
        h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: Some(shown) }).unwrap();
        let hold = skraft_kernel::Held::default();
        let mut e = Editor::new(h.document().clone(), Box::new(hold.clone()));
        hold.settle(|| e.poll());
        let placed = e.document().subject_parts(&skraft_model::Subject::Model);
        let parts: Vec<(Id, Vec<Placed>)> = placed.iter().map(|p| (p.part, vec![(p.transform, p.shown())])).collect();
        assert_eq!(&*images_of(&e, &parts), &[image], "the material it shows, not the other");
    }

    /// What a press lands on, the sheet drawn at a point per millimetre about the screen's origin.
    fn frames_of(e: &Editor, sheet: Id) -> Vec<(Id, egui::Rect)> {
        let ctx = egui::Context::default();
        let mut out = Vec::new();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let painter = ui.ctx().layer_painter(egui::LayerId::background());
            let pv = Paperview::new(egui::Pos2::ZERO, DVec2::ZERO, 1.0);
            let d = e.document().drawing();
            let placed = d.placed(sheet);
            let (mut lines, mut views, mut wanted) = (Default::default(), ViewsCache::default(), Vec::new());
            let level = Level {
                open: &[],
                place: DAffine2::IDENTITY,
                printed: false,
                accent: egui::Color32::BLUE,
                hovered: None,
                tied: &[],
                clear: None,
            };
            out = draw_elements(
                &painter,
                &pv,
                e,
                d,
                sheet,
                &placed,
                level,
                &[],
                &HashMap::new(),
                &mut lines,
                &mut views,
                &mut wanted,
                &mut HashSet::new(),
                None,
            )
            .frames;
        });
        // No renderer to take the font atlas.
        output.textures_delta.clear();
        out
    }

    #[test]
    fn an_occurrence_is_picked_whole_where_it_shows_its_composition() {
        let (mut e, sheet, i) = sheet_with_a_composition();
        // Its origin at (287, 10): the rectangle from (247, 10) to (287, 30), y down on screen,
        // and 3 points on each side for its line's reach.
        let frames = frames_of(&e, sheet);
        assert_eq!(frames.len(), 1, "one box for what it shows");
        assert_eq!(frames[0].0, i);
        let want = egui::Rect::from_min_max(egui::pos2(244.0, -30.0), egui::pos2(290.0, -10.0));
        assert!(frames[0].1.min.distance(want.min) < 1e-3 && frames[0].1.max.distance(want.max) < 1e-3, "{:?}", frames[0].1);
        // Locked: drawn, not picked. Hidden: neither.
        e.apply(Operation::SetElementState { elements: vec![i], hidden: None, locked: Some(true) }).unwrap();
        assert!(frames_of(&e, sheet).is_empty());
        e.apply(Operation::SetElementState { elements: vec![i], hidden: Some(true), locked: Some(false) }).unwrap();
        assert!(frames_of(&e, sheet).is_empty());
    }

    #[test]
    fn a_point_snaps_on_what_an_occurrence_shows() {
        let (e, sheet, i) = sheet_with_a_composition();
        let d = e.document().drawing();
        let (on, align) = snap_points(&e, d, &mut ViewsCache::default(), sheet, &[], &[]);
        for q in [DVec2::new(247.0, 10.0), DVec2::new(287.0, 30.0), DVec2::new(247.0, 20.0)] {
            assert!(on.iter().any(|p| p.0.distance(q) < 1e-9) && align.iter().any(|p| p.distance(q) < 1e-9), "{q}");
        }
        // The line's middle and the rectangle's sides', snapped on and aligned with.
        for q in [DVec2::new(267.0, 20.0), DVec2::new(267.0, 10.0), DVec2::new(287.0, 20.0)] {
            assert!(on.iter().any(|p| p.0.distance(q) < 1e-9 && p.1 == SnapKind::Midpoint), "{q}");
            assert!(align.iter().any(|p| p.distance(q) < 1e-9), "{q}");
        }
        // Not on the occurrence being dragged.
        assert!(snap_points(&e, d, &mut ViewsCache::default(), sheet, &[], &[i]).0.is_empty());
    }

    #[test]
    fn a_point_snaps_on_the_paper_and_its_border() {
        let mut e = Editor::new(Document::new(), Box::new(NoKernel));
        let sheet = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A4 }).unwrap().unwrap().sheet.unwrap();
        let s = e.document().drawing().sheet(sheet).unwrap().clone();
        let border = Some(Border { margin: 10.0, width: 0.5 });
        e.apply(Operation::SetSheet { sheet, name: s.name, paper: s.paper, grid: 0.0, border }).unwrap();
        let s = e.document().drawing().sheet(sheet).unwrap();
        let on = paper_points(s, true);
        let align: Vec<DVec2> = on.iter().map(|q| q.0).collect();
        let aim = |p: DVec2| aim_at(&on, &align, p, 2.0, None, 0.0);
        // The paper's centre, a side's middle, a corner; the border's corner and middle.
        let a = aim(DVec2::new(149.0, 104.0));
        assert_eq!((a.at, a.point), (DVec2::new(148.5, 105.0), Some(SnapKind::Center)));
        assert_eq!(aim(DVec2::new(147.0, 209.0)).point, Some(SnapKind::Midpoint));
        assert_eq!(aim(DVec2::new(296.0, 1.0)).at, DVec2::new(297.0, 0.0));
        let a = aim(DVec2::new(11.0, 199.0));
        assert_eq!((a.at, a.point), (DVec2::new(10.0, 200.0), Some(SnapKind::End)));
        assert_eq!(aim(DVec2::new(286.5, 104.0)).at, DVec2::new(287.0, 105.0));
        // Far from them, aligned with the centre: a title centred on the sheet.
        let a = aim(DVec2::new(149.2, 170.0));
        assert_eq!((a.at, a.point), (DVec2::new(148.5, 170.0), None));
        // A box moved takes the corners alone, the centre by its middle (`Moving::centre`).
        let corners = paper_points(s, false);
        assert_eq!(corners.len(), 8);
        assert!(corners.iter().all(|q| q.1 == SnapKind::End));
    }

    #[test]
    fn a_composition_entered_is_what_a_press_lands_on_in_its_own_axes() {
        let (mut e, sheet, i) = sheet_with_a_composition();
        // Something else on the sheet: faded, out of reach.
        e.apply(Operation::AddElement {
            to: Container::Sheet(sheet),
            anchor: None,
            element: ElementKind::Rect { min: DVec2::ZERO, max: DVec2::ONE },
        })
        .unwrap();
        let d = e.document().drawing();
        let (to, place) = d.opened(sheet, &[i]).unwrap();
        let list = d.elements_in(to).unwrap();
        let ctx = egui::Context::default();
        let mut drawn = Drawn::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let painter = ui.ctx().layer_painter(egui::LayerId::background());
            let pv = Paperview::new(egui::Pos2::ZERO, DVec2::ZERO, 1.0);
            let placed = d.placed(sheet);
            let (mut lines, mut views, mut wanted) = (Default::default(), ViewsCache::default(), Vec::new());
            let level = Level { open: &[i], place, printed: false, accent: egui::Color32::BLUE, hovered: None, tied: &[], clear: None };
            drawn = draw_elements(
                &painter,
                &pv,
                &e,
                d,
                sheet,
                &placed,
                level,
                &[],
                &HashMap::new(),
                &mut lines,
                &mut views,
                &mut wanted,
                &mut HashSet::new(),
                None,
            );
        });
        output.textures_delta.clear();
        let ids: Vec<Id> = drawn.frames.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids, list.iter().map(|el| el.id).collect::<Vec<_>>(), "what the composition holds, nothing else");
        assert_eq!(drawn.boxes[&list[0].id], (DVec2::new(-40.0, 0.0), DVec2::new(0.0, 20.0)), "in the composition's axes");
        // Its box a little wider than what it shows.
        assert_eq!(drawn.level_box, Some((DVec2::new(-42.0, -2.0), DVec2::new(2.0, 22.0))));
        // The pointer read in its axes: the paper's (287, 10) is its origin.
        let lv = Paperview::new(egui::Pos2::ZERO, DVec2::ZERO, 1.0).placed(place);
        assert!(lv.to_sheet(egui::pos2(287.0, -10.0)).length() < 1e-3);
    }

    /// Marks turned with their view cover their bubbles, not the turned box around them: the
    /// composition that holds them is framed on what it shows.
    #[test]
    fn what_is_turned_covers_no_more_than_it_shows() {
        let (a, b) = (DVec2::new(10.0, 10.0), DVec2::new(110.0, 110.0));
        let bubbles = Extent([Extent::disc(a, 3.0).0, Extent::disc(b, 3.0).0].concat());
        let t = DAffine2::from_angle(std::f64::consts::FRAC_PI_4);
        let (lo, hi) = bubbles.through(t).unwrap();
        let far = b.length();
        assert!(lo.distance(DVec2::new(-3.0, a.length() - 3.0)) < 1e-9 && hi.distance(DVec2::new(3.0, far + 3.0)) < 1e-9, "{lo} {hi}");
        let (lo, hi) = Extent::points([a, b]).through(t).unwrap();
        assert!((hi.x - lo.x).abs() < 1e-9, "a line upright");
    }

    /// A free frame stays on the paper as what its view shows changes, what it still shows not
    /// moving in it, a bubble put by hand neither; nothing left in sight, the new subject at its
    /// middle.
    #[test]
    fn a_free_frame_stays_as_its_subject_changes() {
        use skraft_model::{Crop, EntityPath, Marks, MovedMark, Subject};
        let mut h = skraft_model::History::new(skraft_model::Document::new());
        let context = h.document().root();
        let [a, b, far] = [0.0, 200.0, 9000.0].map(|x| {
            let primitive = skraft_model::Primitive::Box { origin: DVec3::new(x, 0.0, 0.0), size: DVec3::splat(100.0) };
            let add = Operation::AddPrimitive { context, primitive, placement: DAffine3::IDENTITY, material: None };
            EntityPath::new(vec![], h.apply(add).unwrap().created[0])
        });
        let hold = skraft_kernel::Held::default();
        let mut e = Editor::new(h.document().clone(), Box::new(hold.clone()));
        hold.settle(|| e.poll());
        let sheet = e.apply(Operation::AddPresentation { name: None, paper: Some(Paper::A3) }).unwrap().unwrap().sheet.unwrap();
        let (at, crop) = (DVec2::new(200.0, 150.0), Crop { lo: DVec2::splat(-12.0), hi: DVec2::new(20.0, 15.0) });
        let shows = |paths: &[&EntityPath]| Subject::Occurrences(paths.iter().map(|p| (*p).clone()).collect());
        let look = Look::Standard(Direction::Front);
        let view = View {
            name: "V".into(),
            kind: ViewKind::Base { subject: shows(&[&a]), look, scale: 0.1, at },
            style: ViewStyle::Lines,
            crop: Some(crop),
            transparent: false,
            tangent_edges: Default::default(),
            centre_lines: false,
            explode: DVec3::ZERO,
            margin: 0.0,
            border: None,
            size: None,
        };
        let to = Container::Sheet(sheet);
        let add = |e: &mut Editor, element| e.apply(Operation::AddElement { to, anchor: None, element }).unwrap().unwrap().element.unwrap();
        let id = add(&mut e, ElementKind::View(view));
        let moved = vec![MovedMark { of: a.clone(), at: DVec2::new(3.0, 4.0) }];
        let marks = add(&mut e, ElementKind::Marks(Marks { moved, ..Marks::new(id) }));
        let mut st = SheetState::default();
        st.show_sheet(sheet);
        // Where the frame and part `a`'s middle are on the paper.
        let seen = |e: &Editor| {
            let r = e.document().drawing().resolve(id).unwrap();
            let (lo, hi) = subject_box(e, &r).unwrap();
            let middle = r.frame.project(DVec3::splat(50.0)).truncate();
            (view_frame(e, &r), r.at + (middle - (lo + hi) / 2.0) * r.scale, r.at)
        };
        let before = seen(&e);
        picked(&mut e, &mut st, Purpose::Change(id), shows(&[&a, &b])).unwrap();
        let after = seen(&e);
        let same = |a: DVec2, b: DVec2| (a - b).length() < 1e-6;
        assert!(same(before.0.0, after.0.0) && same(before.0.1, after.0.1), "{before:?} {after:?}");
        assert!(same(before.1, after.1) && !same(before.2, after.2), "{before:?} {after:?}");
        let Some(ElementKind::Marks(m)) = e.document().drawing().element(marks).map(|el| el.kind.clone()) else { panic!() };
        assert!(same(after.2 + m.moved[0].at, before.2 + DVec2::new(3.0, 4.0)));
        // Far away: at the frame's middle.
        picked(&mut e, &mut st, Purpose::Change(id), shows(&[&far])).unwrap();
        let last = seen(&e);
        assert!(same(last.0.0, before.0.0) && same(last.0.1, before.0.1) && same(last.2, (before.0.0 + before.0.1) / 2.0));
    }

    #[test]
    fn levels_are_entered_and_left_nothing_picked() {
        let (e, sheet, i) = sheet_with_a_composition();
        let d = e.document().drawing();
        let mut st = SheetState { current: Some(sheet), ..Default::default() };
        assert_eq!(st.container(d), Some(Container::Sheet(sheet)));
        st.selected = vec![i];
        edit_selected(&e, &mut st).unwrap();
        let composition = d.element(i).unwrap().kind.occurrence().unwrap().composition;
        assert_eq!((st.container(d), st.selected.len()), (Some(Container::Composition(composition)), 0));
        st.leave();
        assert_eq!((st.container(d), st.selected.as_slice()), (Some(Container::Sheet(sheet)), &[][..]));
    }

    #[test]
    fn a_definition_placed_on_another_sheet_takes_its_corner() {
        let (mut e, _, i) = sheet_with_a_composition();
        let composition = e.document().drawing().element(i).unwrap().kind.occurrence().unwrap().composition;
        let other = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A3 }).unwrap().unwrap().sheet.unwrap();
        let mut st = SheetState { current: Some(other), ..Default::default() };
        place_composition(&mut e, &mut st, composition);
        let d = e.document().drawing();
        let placed = st.selected[0];
        let el = d.element(placed).unwrap();
        assert_eq!((el.anchor, el.kind.occurrence().unwrap().place.at), (Some(PaperAnchor::BottomRight), DVec2::new(410.0, 10.0)));
        assert_eq!(d.container_of(placed), Some(Container::Sheet(other)));
        // Again on the same sheet: a little aside.
        place_composition(&mut e, &mut st, composition);
        let p = e.document().drawing().element(st.selected[0]).unwrap().kind.occurrence().unwrap().place;
        assert_eq!(p.at, DVec2::new(420.0, 0.0));
    }

    #[test]
    fn the_board_comes_back_from_what_a_file_keeps() {
        let (e, sheet, _) = sheet_with_a_composition();
        let d = e.document().drawing();
        assert_eq!(SheetState::default().seen(), None, "never shown: nothing to keep");
        let seen =
            SeenBoard { sheet: Some(sheet), presentation: d.presentation_of(sheet).map(|p| p.id), pan: DVec2::new(12.0, -3.0), zoom: 2.5 };
        let mut st = SheetState::default();
        st.restore(d, &seen);
        assert_eq!(st.seen(), Some(seen));
        // Kept as it is: the first frame does not bring the sheet back on screen.
        follow_active(&mut st, &Board::of(d), Some(sheet));
        assert_eq!((st.framing, st.pan), (None, seen.pan));

        let mut gone = SheetState::default();
        gone.restore(d, &SeenBoard { sheet: Some(Id(999_999)), presentation: Some(Id(999_998)), ..seen });
        assert_eq!((gone.current, gone.presentation), (None, None));
        let mut bad = SheetState::default();
        bad.restore(d, &SeenBoard { zoom: f64::NAN, ..seen });
        assert_eq!(bad.seen(), None, "left to be framed");
    }

    /// A real click at `at` at time `t` (seconds), through egui: was it taken from the tools?
    fn click_on_stage(ctx: &egui::Context, st: &mut SheetState, board: &Board, d: &Drawing, at: egui::Pos2, t: f64) -> bool {
        let stage = egui::Rect::from_center_size(egui::pos2(500.0, 500.0), egui::Vec2::splat(1000.0));
        let press =
            |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        let mut taken = false;
        for (k, event) in [egui::Event::PointerMoved(at), press(true), press(false)].into_iter().enumerate() {
            let raw = egui::RawInput { time: Some(t + k as f64 * 0.01), events: vec![event], ..Default::default() };
            let mut output = ctx.run_ui(raw, |ui| {
                let r = ui.interact(stage, egui::Id::unique("stage"), egui::Sense::click_and_drag());
                let active = st.shown(d).map(|s| s.id);
                taken |= activate(&r, st, board, stage.center(), active);
            });
            output.textures_delta.clear();
        }
        taken
    }

    #[test]
    fn a_click_makes_another_sheet_active_and_a_double_click_frames_it() {
        let (mut e, a, _) = sheet_with_a_composition();
        let b = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A3 }).unwrap().unwrap().sheet.unwrap();
        let d = e.document().drawing();
        let board = Board::of(d);
        let (lo, hi) = board.bounds().unwrap();
        let mut st = SheetState { current: Some(a), zoom: 1.0, pan: (lo + hi) / 2.0, ..Default::default() };
        let view = Paperview::new(egui::pos2(500.0, 500.0), st.pan, 1.0);
        let middle = |id: Id| {
            let s = board.sheet(id).unwrap();
            view.at(s.origin).to_screen(s.size / 2.0)
        };
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |_| {});
        output.textures_delta.clear();
        let pan = st.pan;
        // A click: active, the camera still, nothing for the tools.
        assert!(click_on_stage(&ctx, &mut st, &board, d, middle(b), 1.0));
        assert_eq!((st.current, st.framing, st.pan), (Some(b), None, pan));
        // The second of a double click frames it, and is not the tools' either.
        assert!(click_on_stage(&ctx, &mut st, &board, d, middle(b), 1.1));
        assert_eq!(st.framing, Some(Framing::Sheet(b)));
        st.framing = None;
        // Later, a click on the active sheet is the tools'.
        assert!(!click_on_stage(&ctx, &mut st, &board, d, middle(b), 3.0));
        assert_eq!((st.current, st.framing), (Some(b), None));
        // While a tool is under way its clicks are its own.
        st.sketch = Some(DVec2::ZERO);
        assert!(!click_on_stage(&ctx, &mut st, &board, d, middle(a), 5.0));
        assert_eq!(st.current, Some(b));
        st.sketch = None;
        // What the active sheet shows past its paper is picked before the sheet under it.
        st.frames = vec![(Id(99), egui::Rect::from_center_size(middle(a), egui::Vec2::splat(20.0)))];
        assert!(!click_on_stage(&ctx, &mut st, &board, d, middle(a), 7.0));
        assert_eq!(st.current, Some(b));
    }

    #[test]
    fn the_camera_follows_the_active_sheet_and_reveals_a_new_one() {
        let (mut e, a, _) = sheet_with_a_composition();
        let b = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A3 }).unwrap().unwrap().sheet.unwrap();
        let board = Board::of(e.document().drawing());
        let at = board.sheet(b).unwrap().origin;
        let mut st = SheetState { current: Some(b), zoom: 1.0, follow: Some((b, at + DVec2::new(0.0, 100.0))), ..Default::default() };
        follow_active(&mut st, &board, Some(b));
        assert_eq!((st.pan, st.framing), (DVec2::new(0.0, -100.0), None), "moved with it");
        // Another one active, not by a click on it: brought on screen if it is not.
        follow_active(&mut st, &board, Some(a));
        assert_eq!(st.framing, Some(Framing::Reveal(a)));
    }

    #[test]
    fn a_projected_view_is_kept_per_projection_and_a_base_view_once() {
        let id = Id(5);
        let view = |kind| View {
            name: String::new(),
            kind,
            style: ViewStyle::Lines,
            crop: None,
            transparent: false,
            tangent_edges: Default::default(),
            centre_lines: false,
            explode: DVec3::ZERO,
            margin: 0.0,
            border: None,
            size: None,
        };
        let projected = view(ViewKind::Projected { base: Id(4), side: Side::Left, distance: 10.0 });
        assert_ne!(slot_of(id, &projected, Projection::FirstAngle), slot_of(id, &projected, Projection::ThirdAngle));
        let base = view(ViewKind::Base { subject: Subject::Model, look: Look::Standard(Direction::Front), scale: 1.0, at: DVec2::ZERO });
        assert_eq!(slot_of(id, &base, Projection::FirstAngle), slot_of(id, &base, Projection::ThirdAngle));
    }

    #[test]
    fn pictures_on_screen_over_the_budget_are_drawn_coarser() {
        let asked = vec![[100, 100], [40, 20], [100, 100]];
        assert_eq!(within_budget(asked.clone(), 83_200), asked, "they fit");
        assert_eq!(within_budget(asked.clone(), 60_000), [[100, 100], [40, 20], [50, 50]], "the last of the largest first");
        assert_eq!(within_budget(asked, 30_000), [[50, 50], [40, 20], [50, 50]]);
        assert_eq!(within_budget(vec![[3, 2]], 0), [[1, 1]], "it ends");
    }

    #[test]
    fn pictures_over_the_budget_go_the_least_recently_seen_first() {
        let pictures = [('a', 40, 3), ('b', 40, 1), ('c', 40, 5), ('d', 40, 2)];
        assert!(over_budget(pictures.into_iter(), 5, 160).is_empty(), "they fit");
        assert_eq!(over_budget(pictures.into_iter(), 5, 100), ['b', 'd']);
        // What is on screen stays, however much it takes.
        assert_eq!(over_budget(pictures.map(|(k, b, _)| (k, b, 5)).into_iter(), 5, 10), Vec::<char>::new());
    }

    #[test]
    fn a_selection_let_go_over_another_sheet_moves_there() {
        let (mut e, a, title_block) = sheet_with_a_composition();
        let b = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A3 }).unwrap().unwrap().sheet.unwrap();
        let min = DVec2::new(10.0, 10.0);
        let kind = ElementKind::Rect { min, max: DVec2::new(50.0, 30.0) };
        let rect =
            e.apply(Operation::AddElement { to: Container::Sheet(a), anchor: None, element: kind }).unwrap().unwrap().element.unwrap();
        let board = Board::of(e.document().drawing());
        let (from, to) = (board.sheet(a).unwrap().origin, board.sheet(b).unwrap().origin);
        let mut st = SheetState { current: Some(a), zoom: 1.0, selected: vec![rect, title_block], ..Default::default() };
        let pan = st.pan;
        drop_on_sheet(&mut e, &mut st, &board, a, b, DVec2::new(5.0, -300.0));
        let d = e.document().drawing();
        assert_eq!((st.current, st.follow, st.pan), (Some(b), Some((b, to)), pan), "active, the camera still");
        assert_eq!(d.container_of(rect), Some(Container::Sheet(b)));
        assert_eq!(st.selected.len(), 2, "what moved picked");
        // Where it was let go on the board.
        let Some(ElementKind::Rect { min: got, .. }) = d.element(rect).map(|el| &el.kind) else { panic!() };
        assert!(got.distance(from + min + DVec2::new(5.0, -300.0) - to) < 1e-9, "{got}");
        // Anchored, it keeps its corner.
        let el = d.element(title_block).unwrap();
        assert_eq!((el.anchor, el.kind.occurrence().unwrap().place.at), (Some(PaperAnchor::BottomRight), DVec2::new(410.0, 10.0)));
        e.undo();
        assert_eq!(e.document().drawing().container_of(rect), Some(Container::Sheet(a)), "one step");
    }

    #[test]
    fn a_projected_view_or_a_dimension_leaves_its_sheet_only_with_its_base() {
        let (mut e, a, title_block) = sheet_with_a_composition();
        let to = Container::Sheet(a);
        let base = View {
            name: "Base".into(),
            kind: ViewKind::Base { subject: Subject::Model, look: Look::Standard(Direction::Front), scale: 1.0, at: DVec2::ZERO },
            style: ViewStyle::Lines,
            crop: None,
            transparent: false,
            tangent_edges: Default::default(),
            centre_lines: false,
            explode: DVec3::ZERO,
            margin: 0.0,
            border: None,
            size: None,
        };
        let base = e.apply(Operation::AddElement { to, anchor: None, element: ElementKind::View(base) }).unwrap().unwrap().element.unwrap();
        let side = View {
            name: "Side".into(),
            kind: ViewKind::Projected { base, side: Side::Right, distance: 100.0 },
            style: ViewStyle::Lines,
            crop: None,
            transparent: false,
            tangent_edges: Default::default(),
            centre_lines: false,
            explode: DVec3::ZERO,
            margin: 0.0,
            border: None,
            size: None,
        };
        let side = e.apply(Operation::AddElement { to, anchor: None, element: ElementKind::View(side) }).unwrap().unwrap().element.unwrap();
        let d = e.document().drawing();
        assert!(!can_leave_sheet(d, &[]));
        assert!(can_leave_sheet(d, &[title_block]));
        assert!(can_leave_sheet(d, &[base]), "with what hangs on it");
        assert!(!can_leave_sheet(d, &[side]), "without its base");
        assert!(!can_leave_sheet(d, &[title_block, side]), "the whole selection stays");
        assert!(can_leave_sheet(d, &[base, side]));
    }

    #[test]
    fn a_sheet_copied_from_the_navigator_becomes_active() {
        let (mut e, sheet, _) = sheet_with_a_composition();
        let o = e.apply(Operation::AddPresentation { name: None, paper: None }).unwrap().unwrap();
        let presentation = o.presentation.unwrap();
        let mut st = SheetState { current: Some(sheet), zoom: 1.0, ..Default::default() };
        run_ask(&egui::Context::default(), &mut e, &mut st, SheetAsk::CopySheet { sheet, presentation, index: 0 }, egui::Pos2::ZERO);
        let d = e.document().drawing();
        let copy = d.presentation(presentation).unwrap().sheets[0].id;
        assert_ne!(copy, sheet);
        assert_eq!(st.current, Some(copy));
    }

    #[test]
    fn a_composition_carried_lands_in_the_level_open_or_right_on_another_sheet() {
        let (mut e, a, i) = sheet_with_a_composition();
        let b = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A3 }).unwrap().unwrap().sheet.unwrap();
        let d = e.document().drawing();
        let board = Board::of(d);
        let composition = d.element(i).unwrap().kind.occurrence().unwrap().composition;
        let view = Paperview::new(egui::Pos2::ZERO, DVec2::ZERO, 1.0);
        let level = Some((a, Container::Composition(composition), view.at(board.sheet(a).unwrap().origin)));
        let (s, to, _) = carry_target(&board, view, level, a).unwrap();
        assert_eq!((s, to), (a, Container::Composition(composition)), "the level open on the active sheet");
        let (s, to, lv) = carry_target(&board, view, level, b).unwrap();
        assert_eq!((s, to, lv.origin), (b, Container::Sheet(b), board.sheet(b).unwrap().origin), "right on another");
    }

    #[test]
    fn a_box_is_brought_onto_a_smaller_paper() {
        let a4 = Paper::A4;
        let at = |x, y| DVec2::new(x, y);
        assert_eq!(offset_into(at(10.0, 10.0), at(50.0, 50.0), a4), DVec2::ZERO, "on it: left where it is");
        assert_eq!(offset_into(at(300.0, 250.0), at(400.0, 280.0), a4), at(-103.0, -70.0));
        assert_eq!(offset_into(at(-5.0, 10.0), at(20.0, 20.0), a4), at(5.0, 0.0));
        assert_eq!(offset_into(at(0.0, 0.0), at(397.0, 10.0), a4), at(-50.0, 0.0), "too wide: centred");
    }

    /// A3 to A4 and back: a frame and its text together, a view with its projection, the anchored
    /// title block by its corner; one step to undo.
    #[test]
    fn a_sheets_elements_keep_their_place_on_another_paper() {
        let (mut e, sheet, title_block) = sheet_with_a_composition();
        let to = Container::Sheet(sheet);
        let ctx = egui::Context::default();
        let mut add = |element| e.apply(Operation::AddElement { to, anchor: None, element }).unwrap().unwrap().element.unwrap();
        // Flush with the top right corner, its text inside.
        let frame = add(ElementKind::Rect { min: DVec2::new(197.0, 180.0), max: DVec2::new(297.0, 210.0) });
        let text = add(ElementKind::Text { at: DVec2::new(200.0, 190.0), text: "A".into(), size: 5.0, by: PaperAnchor::BottomLeft });
        let circle = add(ElementKind::Circle { center: DVec2::new(148.5, 105.0), radius: 20.0 });
        let before = e.document().drawing().sheet(sheet).unwrap().clone();
        let at = |e: &Editor, id: Id| match &e.document().drawing().element(id).unwrap().kind {
            ElementKind::Rect { max, .. } => *max,
            ElementKind::Text { at, .. } => *at,
            ElementKind::Circle { center, .. } => *center,
            ElementKind::Occurrence(i) => i.place.at,
            _ => panic!(),
        };
        let op = repaper::set_paper(&ctx, &e, &before, Paper::A3);
        e.apply(op).unwrap();
        assert!(at(&e, frame).distance(DVec2::new(420.0, 297.0)) < 1e-9, "still in its corner");
        assert!(at(&e, text).distance(DVec2::new(323.0, 277.0)) < 1e-9, "with its frame");
        assert!(at(&e, circle).distance(DVec2::new(210.0, 148.5)) < 1e-9, "still centred");
        assert_eq!(at(&e, title_block), DVec2::new(410.0, 10.0), "by its corner");
        let now = e.document().drawing().sheet(sheet).unwrap().clone();
        let op = repaper::set_paper(&ctx, &e, &now, Paper::A4);
        e.apply(op).unwrap();
        assert!(at(&e, text).distance(DVec2::new(200.0, 190.0)) < 1e-9, "back where it was");
        e.undo();
        e.undo();
        assert_eq!(*e.document().drawing().sheet(sheet).unwrap(), before, "a step each");
    }

    /// A rectangle's anchor holds what is inside it; what is beside goes its own way.
    #[test]
    fn what_an_anchored_rectangle_holds_goes_with_it() {
        let mut e = Editor::new(Document::new(), Box::new(NoKernel));
        let sheet = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A4 }).unwrap().unwrap().sheet.unwrap();
        let to = Container::Sheet(sheet);
        let mut add = |element, anchor| e.apply(Operation::AddElement { to, element, anchor }).unwrap().unwrap().element.unwrap();
        let circle = |x: f64, y: f64| ElementKind::Circle { center: DVec2::new(x, y), radius: 5.0 };
        add(ElementKind::Rect { min: DVec2::new(187.0, 160.0), max: DVec2::new(287.0, 200.0) }, Some(PaperAnchor::TopRight));
        let held = add(circle(230.0, 180.0), None);
        let beside = add(circle(148.5, 105.0), None);
        let now = e.document().drawing().sheet(sheet).unwrap().clone();
        let op = repaper::set_paper(&egui::Context::default(), &e, &now, Paper::A3);
        e.apply(op).unwrap();
        let at = |id: Id| match e.document().drawing().element(id).unwrap().kind {
            ElementKind::Circle { center, .. } => center,
            _ => panic!(),
        };
        assert!(at(held).distance(DVec2::new(353.0, 267.0)) < 1e-9, "{}", at(held));
        assert!(at(beside).distance(DVec2::new(210.0, 148.5)) < 1e-9);
    }

    /// A0 to A4 and back: a view in the middle stays there though its parts list is aside and it is
    /// larger than the A4, where they overlap; each comes back to its place.
    #[test]
    fn a_view_in_the_middle_stays_there_on_a_smaller_paper() {
        let mut e = Editor::new(Document::new(), Box::new(NoKernel));
        let sheet = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A0 }).unwrap().unwrap().sheet.unwrap();
        let to = Container::Sheet(sheet);
        let half = DVec2::new(105.0, 171.0);
        let view = View {
            name: "Vue".into(),
            kind: ViewKind::Base {
                subject: Subject::Model,
                look: Look::Standard(Direction::Front),
                scale: 1.0,
                at: Paper::A0.size() / 2.0,
            },
            style: ViewStyle::Lines,
            crop: Some(skraft_model::Crop { lo: -half, hi: half }),
            transparent: false,
            tangent_edges: Default::default(),
            centre_lines: false,
            explode: DVec3::ZERO,
            margin: 2.0,
            border: None,
            size: None,
        };
        let view = e.apply(Operation::AddElement { to, anchor: None, element: ElementKind::View(view) }).unwrap().unwrap().element.unwrap();
        let table = skraft_model::PartsTable::new(view, DVec2::new(941.0, 526.0));
        let table =
            e.apply(Operation::AddElement { to, anchor: None, element: ElementKind::PartsTable(table) }).unwrap().unwrap().element.unwrap();
        let place = |e: &Editor| {
            let d = e.document().drawing();
            let ElementKind::PartsTable(t) = &d.element(table).unwrap().kind else { panic!() };
            (d.resolve(view).unwrap().at, t.at)
        };
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |_| {}).textures_delta.clear();
        for (paper, back) in [(Paper::A4, false), (Paper::A4.oriented(true), false), (Paper::A0, true)] {
            let now = e.document().drawing().sheet(sheet).unwrap().clone();
            let op = repaper::set_paper(&ctx, &e, &now, paper);
            e.apply(op).unwrap();
            let (at, table) = place(&e);
            assert!(at.distance(paper.size() / 2.0) < 1e-6, "{at} on {paper:?}");
            assert!(!back || table.distance(DVec2::new(941.0, 526.0)) < 1e-6, "{table}");
        }
    }

    #[test]
    fn copying_on_a_sheet_pastes_at_the_pointer_in_the_level_open() {
        let (mut e, sheet, i) = sheet_with_a_composition();
        let mut st = SheetState { current: Some(sheet), zoom: 1.0, ..Default::default() };
        st.selected = vec![i];
        st.frames = vec![(i, egui::Rect::NOTHING)];
        st.boxes.insert(i, (DVec2::new(247.0, 10.0), DVec2::new(287.0, 30.0)));
        let (fragment, bounds) = copy_selected(&e, &st).unwrap();
        // The pointer at the paper's (100, 100), the stage's centre at its origin.
        st.pan = Board::of(e.document().drawing()).sheet(sheet).unwrap().origin;
        st.pointer = Some(egui::pos2(100.0, -100.0));
        run_ask(
            &egui::Context::default(),
            &mut e,
            &mut st,
            SheetAsk::Paste { fragment, bounds, in_place: false, linked: true },
            egui::Pos2::ZERO,
        );
        let d = e.document().drawing();
        assert_eq!(d.sheet(sheet).unwrap().elements.len(), 2);
        let copy = st.selected[0];
        assert_ne!(copy, i);
        let (a, b) = (d.element(i).unwrap().kind.occurrence().unwrap(), d.element(copy).unwrap().kind.occurrence().unwrap());
        assert_eq!(a.composition, b.composition, "the same composition");
        assert!(b.place.at.distance(DVec2::new(120.0, 90.0)) < 1e-9, "its box centred on the pointer");
        select_all(&e, &mut st);
        assert_eq!(st.selected.len(), 2);
    }

    /// Issue #34: a board 200 × 50 × 18, its top front edge rounded 3, its top back edge
    /// chamfered 4, turned a quarter about z; on an A3 sheet, its views looking along `forwards`.
    fn rounded_board_views(forwards: &[(DVec3, DVec3)]) -> (Editor, Vec<Id>) {
        use skraft_model::kernel::names::Blend;
        let mut h = skraft_model::History::new(Document::new());
        let root = h.document().root();
        let primitive = skraft_model::Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(200.0, 50.0, 18.0) };
        let b =
            h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap().created
                [0];
        let target = skraft_model::EntityPath::root(b);
        for (blend, size, pick) in [(Blend::Round, 3.0, DVec3::new(100.0, 0.0, 18.0)), (Blend::Chamfer, 4.0, DVec3::new(100.0, 50.0, 18.0))]
        {
            let bodies = h.document().resolve_part(&target).unwrap().1.children.iter().map(|b| b.id).collect();
            let op =
                Operation::Blend { target: target.clone(), occurrences: bodies, blend, size, picks: vec![pick], scope: Default::default() };
            h.apply(op).unwrap();
        }
        let turn = DAffine3::from_rotation_z(std::f64::consts::FRAC_PI_2);
        h.apply(Operation::Transform { context: root, entities: vec![b], transform: turn }).unwrap();
        let hold = skraft_kernel::Held::default();
        let mut e = Editor::new(h.document().clone(), Box::new(hold.clone()));
        hold.settle(|| e.poll());
        let sheet = e.apply(Operation::AddPresentation { name: None, paper: Some(Paper::A3) }).unwrap().unwrap().sheet.unwrap();
        let mut views = Vec::new();
        for (k, (forward, up)) in forwards.iter().enumerate() {
            let look = skraft_model::Look::Camera { forward: *forward, up: *up, perspective: None };
            let at = DVec2::new(100.0 + 150.0 * k as f64, 150.0);
            let kind = ViewKind::Base { subject: skraft_model::Subject::Model, look, scale: 1.0, at };
            let element = ElementKind::View(View {
                name: format!("V{k}"),
                kind,
                style: ViewStyle::Lines,
                crop: None,
                transparent: false,
                tangent_edges: Default::default(),
                centre_lines: false,
                explode: DVec3::ZERO,
                margin: 0.0,
                border: None,
                size: None,
            });
            views.push(
                e.apply(Operation::AddElement { to: Container::Sheet(sheet), anchor: None, element }).unwrap().unwrap().element.unwrap(),
            );
        }
        (e, views)
    }

    /// Where view `id` shows the edges of its part that `wanted` takes (the part's shape, an edge,
    /// its shape in the part's axes), on the sheet: each one's middle.
    fn edges_shown(
        e: &Editor,
        id: Id,
        wanted: impl Fn(&skraft_model::kernel::Solid, u32, &skraft_model::kernel::topo::EdgeShape) -> bool,
    ) -> Vec<DVec2> {
        let d = e.document().drawing();
        let r = d.resolve(id).unwrap();
        let data = ViewsCache::default().get(e, id, &r);
        let snaps = data.snaps(e, &r);
        let shape = e.document().part(data.placed[0].part).unwrap().shape();
        snaps.edges.iter().filter(|(_, i, s, _, _)| wanted(shape, *i, s)).map(|(_, _, _, _, line)| line[line.len() / 2]).collect()
    }

    /// The dimension tool `tool` makes on the sheet of view `id`, picked at `p` and placed 10 mm
    /// up and right of it, drawn.
    fn dimension_made(e: &Editor, id: Id, tool: SheetTool, p: DVec2) -> Option<(Dimension, skraft_model::drawing::dims::DimShape)> {
        let d = e.document().drawing();
        let list: Vec<_> = d.sheets().next()?.elements.iter().filter(|el| el.id == id).cloned().collect();
        let mut views = ViewsCache::default();
        let mut lines = lines::LinesCache::default();
        let (view, anchor, _) = pick_at(e, d, &mut views, &mut lines, &mut false, &list, Projection::default(), tool, p, 1.0, None)?;
        let dim = dimension_of(e, d, &mut views, tool, &[(view, anchor)], None, p + DVec2::splat(10.0), Projection::default())?;
        let shape = dim_shape(e, &dim, Projection::default())?;
        Some((dim, shape))
    }

    #[test]
    fn a_dimension_picks_what_a_rendered_view_hides_only_in_lines() {
        // A slab 100 × 20 × 100 in front of a cube 20 behind it, seen from the front.
        let mut h = skraft_model::History::new(Document::new());
        let root = h.document().root();
        for (origin, size) in [(DVec3::ZERO, DVec3::new(100.0, 20.0, 100.0)), (DVec3::new(30.0, 50.0, 30.0), DVec3::splat(20.0))] {
            let primitive = skraft_model::Primitive::Box { origin, size };
            h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap();
        }
        // And a cube turned about y behind it, a corner on the slab's right edge, its edges going
        // left, slanted, behind the slab.
        let primitive = skraft_model::Primitive::Box { origin: DVec3::ZERO, size: DVec3::splat(20.0) };
        let turn = DAffine3::from_rotation_y(5.0 * std::f64::consts::FRAC_PI_4);
        let placement = DAffine3::from_translation(DVec3::new(100.0, 50.0, 50.0)) * turn;
        h.apply(Operation::AddPrimitive { context: root, primitive, placement, material: None }).unwrap();
        // And a block behind it, its top 0.1 under the slab's: its top edge along the slab's.
        let primitive = skraft_model::Primitive::Box { origin: DVec3::new(20.0, 50.0, 79.9), size: DVec3::splat(20.0) };
        h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap();
        let hold = skraft_kernel::Held::default();
        let mut e = Editor::new(h.document().clone(), Box::new(hold.clone()));
        hold.settle(|| e.poll());
        let sheet = e.apply(Operation::AddPresentation { name: None, paper: Some(Paper::A3) }).unwrap().unwrap().sheet.unwrap();
        let look = skraft_model::Look::Camera { forward: DVec3::Y, up: DVec3::Z, perspective: None };
        let kind = ViewKind::Base { subject: skraft_model::Subject::Model, look, scale: 1.0, at: DVec2::new(150.0, 150.0) };
        let element = ElementKind::View(View {
            name: "V".into(),
            kind,
            style: ViewStyle::Hybrid,
            crop: None,
            transparent: false,
            tangent_edges: Default::default(),
            centre_lines: false,
            explode: DVec3::ZERO,
            margin: 0.0,
            border: None,
            size: None,
        });
        let id = e.apply(Operation::AddElement { to: Container::Sheet(sheet), anchor: None, element }).unwrap().unwrap().element.unwrap();

        // Where the view shows a point of the model.
        let at = |e: &Editor, w: DVec3| {
            let d = e.document().drawing();
            let r = d.resolve(id).unwrap();
            let data = ViewsCache::default().get(e, id, &r);
            skraft_model::drawing::dims::Sight::of(&r, data.centre().unwrap()).on_sheet(w)
        };
        let (hidden_corner, hidden_edge, seen_corner, on_edge, under_top) = (
            at(&e, DVec3::new(30.0, 50.0, 30.0)),
            at(&e, DVec3::new(40.0, 50.0, 50.0)),
            at(&e, DVec3::new(0.0, 0.0, 100.0)),
            at(&e, DVec3::new(100.0, 50.0, 50.0)),
            at(&e, DVec3::new(30.0, 50.0, 99.9)),
        );
        let hit = |e: &Editor, lines: &mut lines::LinesCache, tool: SheetTool, p: DVec2, waiting: &mut bool| {
            let d = e.document().drawing();
            let list = d.sheets().next().unwrap().elements.clone();
            pick_at(e, d, &mut ViewsCache::default(), lines, waiting, &list, Projection::default(), tool, p, 1.0, None)
        };
        let picks = |e: &Editor, lines: &mut lines::LinesCache, tool: SheetTool, p: DVec2| {
            let mut waiting = false;
            (hit(e, lines, tool, p, &mut waiting).is_some(), waiting)
        };
        // A vertex picked (its mark a point), not an edge (its ends).
        let vertex = |e: &Editor, lines: &mut lines::LinesCache, p: DVec2| {
            hit(e, lines, SheetTool::Linear, p, &mut false).is_some_and(|h| h.2.len() == 1)
        };

        // Hybrid: nothing until its lines come, then only what they show.
        let mut lines = lines::LinesCache::default();
        assert_eq!(picks(&e, &mut lines, SheetTool::Linear, seen_corner), (false, true), "its lines on their way");
        lines.finish();
        assert_eq!(picks(&e, &mut lines, SheetTool::Linear, seen_corner), (true, false));
        assert!(!picks(&e, &mut lines, SheetTool::Linear, hidden_corner).0, "a corner behind the slab");
        assert!(!picks(&e, &mut lines, SheetTool::Angle, hidden_edge).0, "an edge behind the slab");
        assert!(!vertex(&e, &mut lines, on_edge), "a corner behind the slab, on its edge: the edge, not the corner");
        // On the block's top edge, 0.1 under the slab's: the slab's (100 long), not the block's.
        let top = hit(&e, &mut lines, SheetTool::Angle, under_top, &mut false).expect("the slab's top edge");
        assert!((top.2[0].distance(top.2[top.2.len() - 1]) - 100.0).abs() < 1e-6, "{:?}", top.2);

        // Lines: the hidden ones drawn, picked.
        let mut kind = e.document().drawing().element(id).unwrap().kind.clone();
        if let ElementKind::View(v) = &mut kind {
            v.style = ViewStyle::Lines;
        }
        e.apply(Operation::SetElement { element: id, kind }).unwrap();
        let mut lines = lines::LinesCache::default();
        assert_eq!(picks(&e, &mut lines, SheetTool::Linear, hidden_corner), (true, false));
        assert!(picks(&e, &mut lines, SheetTool::Angle, hidden_edge).0);
        assert!(vertex(&e, &mut lines, on_edge));
        let top = hit(&e, &mut lines, SheetTool::Angle, under_top, &mut false).unwrap();
        assert!((top.2[0].distance(top.2[top.2.len() - 1]) - 20.0).abs() < 1e-6, "the block's, nearest: {:?}", top.2);
    }

    #[test]
    fn a_linear_dimension_takes_circles_and_regular_polygons_centres() {
        // A heptagonal prism of radius 50 about the origin, a cylinder of radius 10 at x = 150,
        // seen from the top (issue #60).
        let mut h = skraft_model::History::new(Document::new());
        let root = h.document().root();
        let profile: Vec<skraft_kernel::profile::Corner> = (0..7)
            .map(|i| {
                let a = std::f64::consts::TAU * i as f64 / 7.0;
                skraft_kernel::profile::Corner::new(DVec2::new(a.cos(), a.sin()) * 50.0)
            })
            .collect();
        for primitive in [
            skraft_model::Primitive::Prism { origin: DVec3::ZERO, profile, height: 20.0 },
            skraft_model::Primitive::Cylinder { origin: DVec3::new(150.0, 0.0, 0.0), radius: 10.0, height: 20.0 },
        ] {
            h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap();
        }
        let hold = skraft_kernel::Held::default();
        let mut e = Editor::new(h.document().clone(), Box::new(hold.clone()));
        hold.settle(|| e.poll());
        let sheet = e.apply(Operation::AddPresentation { name: None, paper: Some(Paper::A3) }).unwrap().unwrap().sheet.unwrap();
        let look = skraft_model::Look::Camera { forward: -DVec3::Z, up: DVec3::Y, perspective: None };
        let kind = ViewKind::Base { subject: skraft_model::Subject::Model, look, scale: 1.0, at: DVec2::new(200.0, 150.0) };
        let element = ElementKind::View(View {
            name: "V".into(),
            kind,
            style: ViewStyle::Lines,
            crop: None,
            transparent: false,
            tangent_edges: Default::default(),
            centre_lines: false,
            explode: DVec3::ZERO,
            margin: 0.0,
            border: None,
            size: None,
        });
        let id = e.apply(Operation::AddElement { to: Container::Sheet(sheet), anchor: None, element }).unwrap().unwrap().element.unwrap();

        let d = e.document().drawing();
        let r = d.resolve(id).unwrap();
        let mut views = ViewsCache::default();
        let centre = views.get(&e, id, &r).centre().unwrap();
        let at = |w: DVec3| skraft_model::drawing::dims::Sight::of(&r, centre).on_sheet(w);
        let list = d.sheets().next().unwrap().elements.clone();
        let mut lines = lines::LinesCache::default();
        let mut pick = |p: DVec2| {
            let (view, anchor, mark) =
                pick_at(&e, d, &mut views, &mut lines, &mut false, &list, Projection::default(), SheetTool::Linear, p, 1.0, None).unwrap();
            assert_eq!(mark.len(), 1, "a point");
            (view, anchor)
        };
        let (prism, cylinder, corner) =
            (pick(at(DVec3::Z * 20.0)), pick(at(DVec3::new(150.0, 0.0, 20.0))), pick(at(DVec3::new(50.0, 0.0, 20.0))));
        assert_eq!((prism.1.entity, cylinder.1.entity, corner.1.entity), (Entity::Centre, Entity::Centre, Entity::Vertex));
        // Placed above them: horizontal, the centres' distance, then the polygon's radius.
        let made = |picks: &[(Id, skraft_model::Anchor)], above: DVec2| {
            let dim =
                dimension_of(&e, d, &mut ViewsCache::default(), SheetTool::Linear, picks, None, above, Projection::default()).unwrap();
            dim_shape(&e, &dim, Projection::default()).unwrap()
        };
        for (picks, value) in [([prism.clone(), cylinder], 150.0), ([prism, corner], 50.0)] {
            let s = made(&picks, at(DVec3::new(value / 2.0, 80.0, 20.0)));
            assert!(s.value.is_some_and(|v| (v - value).abs() < 1e-9) && !s.orphan && s.text == format!("{value}"), "{s:?}");
        }
    }

    #[test]
    fn a_rounds_radius_and_a_chamfers_size_are_dimensioned_on_a_turned_part() {
        use skraft_model::kernel::topo::EdgeShape;
        // Looking along the board's length (world y, the board turned): its round's arcs face on.
        let front = (DVec3::Y, DVec3::Z);
        let top = (-DVec3::Z, DVec3::Y);
        let (e, views) = rounded_board_views(&[front, top]);
        // An arc, its normal along x in the part's axes, along y once turned.
        let arcs = edges_shown(&e, views[0], |_, _, s| matches!(s, EdgeShape::Circle { .. }));
        assert!(!arcs.is_empty());
        let (dim, s) = dimension_made(&e, views[0], SheetTool::Radius, arcs[0]).expect("the arc seen face on, through the part's turn");
        assert!(matches!(dim.kind, DimKind::Radius { .. }) && s.value == Some(3.0) && !s.orphan, "{s:?}");

        // Seen from the top: the round's tangent line, its cylinder's radius.
        let lines = edges_shown(&e, views[1], |sh, i, s| matches!(s, EdgeShape::Line { .. }) && sh.edge_cylinder(i).is_some());
        assert!(!lines.is_empty());
        let (_, s) = dimension_made(&e, views[1], SheetTool::Radius, lines[0]).expect("a round's tangent line");
        assert_eq!((s.value, s.text.as_str(), s.orphan), (Some(3.0), "R 3", false));
        let (_, s) = dimension_made(&e, views[1], SheetTool::Diameter, lines[0]).unwrap();
        assert_eq!(s.value, Some(6.0));
        // Its leader: from the text's point down to the edge, its arrow there.
        assert!(s.lines[0][1].distance(lines[0]) < 1e-6 && s.arrows[0][0].distance(lines[0]) < 1e-6, "{s:?}");

        // A chamfer's edge: « 4 × 45° »; the tool takes no other edge.
        let chamfers = edges_shown(&e, views[1], |sh, i, _| sh.edge_chamfer(i).is_some());
        assert!(!chamfers.is_empty());
        let (dim, s) = dimension_made(&e, views[1], SheetTool::Chamfer, chamfers[0]).expect("a chamfer's edge");
        assert!(matches!(dim.kind, DimKind::Chamfer { .. }));
        assert_eq!((s.value, s.text.as_str(), s.orphan), (Some(4.0), "4 × 45°", false));
        assert!(dimension_made(&e, views[1], SheetTool::Chamfer, lines[0]).is_none(), "a round's edge is no chamfer's");
        assert!(dimension_made(&e, views[1], SheetTool::Radius, chamfers[0]).is_none(), "nor a chamfer's a round's");
    }

    #[test]
    fn an_arcs_rise_is_dimensioned_whichever_way_its_chord_goes() {
        use skraft_model::kernel::topo::EdgeShape;
        // The board's round of 3 seen face on, its chord at 45°; the view rolled so that the chord is
        // along the sheet; and an iso view.
        let front = (DVec3::Y, DVec3::Z);
        let rolled = (DVec3::Y, DVec3::new(1.0, 0.0, 1.0).normalize());
        let iso = (DVec3::new(-1.0, 1.0, -1.0).normalize(), DVec3::Z);
        let (e, views) = rounded_board_views(&[front, rolled, iso]);
        let want = 3.0 * (1.0 - std::f64::consts::FRAC_PI_4.cos());
        let d = e.document().drawing();
        for (k, view) in views.iter().enumerate() {
            let arcs = edges_shown(&e, *view, |_, _, s| matches!(s, EdgeShape::Circle { .. }));
            let list: Vec<_> = d.sheets().next().unwrap().elements.iter().filter(|el| el.id == *view).cloned().collect();
            let (mut cache, mut lines) = (ViewsCache::default(), lines::LinesCache::default());
            let proj = Projection::default();
            let (id, anchor, _) =
                pick_at(&e, d, &mut cache, &mut lines, &mut false, &list, proj, SheetTool::Rise, arcs[0], 1.0, None).expect("an arc");
            // Placed on every side: its line under the pointer, its true length.
            for away in [DVec2::new(12.0, 7.0), DVec2::new(-12.0, 7.0), DVec2::new(-12.0, -7.0), DVec2::new(12.0, -7.0)] {
                let p = arcs[0] + away;
                let dim = dimension_of(&e, d, &mut cache, SheetTool::Rise, &[(id, anchor.clone())], None, p, proj).unwrap();
                let s = dim_shape(&e, &dim, proj).unwrap();
                assert!(!s.orphan && s.value.is_some_and(|v| (v - want).abs() < 1e-9), "{k} {s:?}");
                let [from, to] = *s.lines.last().unwrap();
                assert!((p - from).perp_dot((to - from).normalize()).abs() < 1e-6, "{k} {away}: its line through the pointer");
                let DimKind::Rise { orient, .. } = dim.kind else { panic!("{:?}", dim.kind) };
                assert_eq!(orient == Orient::Aligned, k != 1, "{k} {orient:?}");
                // Dragged itself, its line goes as the pointer does along its free axis.
                if k == 1 {
                    let moved = ElementKind::Dimension(dim.clone()).dragged(DVec2::splat(4.0));
                    let ElementKind::Dimension(moved) = moved else { panic!() };
                    let by = dim_shape(&e, &moved, proj).unwrap().grip - s.grip;
                    let along = if orient == Orient::Vertical { DVec2::X } else { DVec2::Y };
                    assert!(by.distance(along * 4.0) < 1e-6, "{by}");
                }
            }
        }
        // Seen edge on, from the top: nothing to measure; nor a straight edge.
        let (e, views) = rounded_board_views(&[(-DVec3::Z, DVec3::Y)]);
        for p in edges_shown(&e, views[0], |_, _, _| true) {
            assert!(dimension_made(&e, views[0], SheetTool::Rise, p).is_none());
        }
    }

    #[test]
    fn what_a_placed_view_draws_turns_with_it() {
        let pv = Paperview::new(egui::pos2(100.0, 100.0), DVec2::ZERO, 2.0);
        assert!(!pv.turned() && pv.angle() == 0.0);
        let turned = pv.placed(DAffine2::from_angle_translation(std::f64::consts::FRAC_PI_2, DVec2::new(10.0, 0.0)));
        assert!(turned.turned());
        assert!((turned.angle() + std::f32::consts::FRAC_PI_2).abs() < 1e-6, "counterclockwise on paper, y down on screen");
        // (1, 0) turned to (0, 1), moved to (10, 1): 20 right of the centre, 2 up.
        assert!(turned.to_screen(DVec2::X).distance(egui::pos2(120.0, 98.0)) < 1e-3);
        // The box's top left corner (0, 1): at (9, 0).
        assert!(turned.quad(DVec2::ZERO, DVec2::new(2.0, 1.0))[0].distance(egui::pos2(118.0, 100.0)) < 1e-3);
        // What it covers on screen, whatever its turn: 2 wide × 4 high… at 2 points a millimetre.
        let r = turned.rect(DVec2::ZERO, DVec2::new(2.0, 1.0));
        assert!((r.size() - egui::vec2(2.0, 4.0)).length() < 1e-3, "{r:?}");
    }

    #[test]
    fn a_box_handle_moves_its_sides_and_a_corner_with_shift_keeps_proportions() {
        let (min, max) = (DVec2::new(0.0, 0.0), DVec2::new(40.0, 20.0));
        // The right side's middle: the width alone.
        assert_eq!(resized(min, max, 1, 0, DVec2::new(60.0, 99.0), false), (min, DVec2::new(60.0, 20.0)));
        // Past the opposite side: the box turned over, still min / max.
        assert_eq!(resized(min, max, 1, 0, DVec2::new(-10.0, 0.0), false), (DVec2::new(-10.0, 0.0), DVec2::new(0.0, 20.0)));
        // The top right corner with Shift: twice as wide, so twice as high.
        assert_eq!(resized(min, max, 1, 1, DVec2::new(80.0, 25.0), true), (min, DVec2::new(80.0, 40.0)));
    }

    #[test]
    fn a_point_snaps_on_a_point_then_aligns_then_takes_the_grid() {
        let corner = DVec2::new(10.0, 10.0);
        let (on, align) = (vec![(corner, SnapKind::End)], vec![corner]);
        // Within reach of the corner: on it.
        let a = aim_at(&on, &align, DVec2::new(11.0, 9.5), 2.0, None, 5.0);
        assert!(a.point == Some(SnapKind::End) && a.at == corner);
        // Far from it but with its x: aligned along y, its y on the grid.
        let a = aim_at(&on, &align, DVec2::new(10.6, 33.0), 2.0, None, 5.0);
        assert_eq!((a.at, a.along_y, a.along_x), (DVec2::new(10.0, 35.0), Some(corner), None));
        // Aligned with where the line started, along x.
        let from = DVec2::new(50.0, 20.0);
        let a = aim_at(&on, &align, DVec2::new(80.3, 21.0), 2.0, Some(from), 0.0);
        assert_eq!((a.at, a.along_x), (DVec2::new(80.3, 20.0), Some(from)));
        // Nothing near, no grid: where the pointer is.
        let p = DVec2::new(73.3, 61.7);
        assert_eq!(aim_at(&on, &align, p, 2.0, None, 0.0).at, p);
    }

    /// What an upright box held by `by` snaps with.
    fn taken((lo, hi): (DVec2, DVec2), by: PaperAnchor) -> ([DVec2; 4], DVec2) {
        (skraft_model::corners_through(DAffine2::IDENTITY, (lo, hi)), by.of_box(lo, hi))
    }

    #[test]
    fn a_box_moved_snaps_on_a_point_then_aligns_then_takes_the_grid() {
        let (lo, hi) = (DVec2::ZERO, DVec2::new(10.0, 20.0));
        let (free, low) = ((true, true), PaperAnchor::BottomLeft);
        let q = DVec2::new(50.0, 50.0);
        // Its top right corner comes on the point.
        let (o, a) = aim_box(&[(q, SnapKind::End)], &[q], None, (lo, hi), taken((lo, hi), low), DVec2::new(39.0, 30.5), 2.0, 5.0, free);
        assert_eq!(a.point, Some(SnapKind::End));
        assert_eq!(o, DVec2::new(40.0, 30.0));
        // Its middle aligned along x, its low side on the grid along y.
        let (o, a) = aim_box(&[], &[q], None, (lo, hi), taken((lo, hi), low), DVec2::new(44.5, 3.2), 2.0, 5.0, free);
        assert_eq!(o, DVec2::new(45.0, 5.0));
        assert_eq!((a.along_y, a.along_x), (Some(q), None));
        // No point, no grid: as the pointer went.
        let free_offset = DVec2::new(3.3, 7.7);
        assert_eq!(aim_box(&[], &[], None, (lo, hi), taken((lo, hi), low), free_offset, 2.0, 0.0, free).0, free_offset);
        // Anchored by its top right corner, that one on the grid.
        let (o, _) = aim_box(
            &[],
            &[],
            None,
            (lo, DVec2::new(11.0, 22.0)),
            taken((lo, DVec2::new(11.0, 22.0)), PaperAnchor::TopRight),
            DVec2::new(3.3, 7.7),
            2.0,
            5.0,
            free,
        );
        assert!(o.distance(DVec2::new(4.0, 8.0)) < 1e-9, "{o}");
        // Along x only: y left alone, and no point can take it.
        let (o, _) =
            aim_box(&[(q, SnapKind::End)], &[q], None, (lo, hi), taken((lo, hi), low), DVec2::new(39.0, 30.5), 2.0, 5.0, (true, false));
        assert_eq!(o, DVec2::new(40.0, 30.5));
    }

    #[test]
    fn a_box_moved_centres_on_the_paper_by_its_middle_only() {
        let (lo, hi) = (DVec2::ZERO, DVec2::new(10.0, 20.0));
        let low = PaperAnchor::BottomLeft;
        let c = Some(DVec2::new(100.0, 100.0));
        // Its middle comes on the centre.
        let (o, a) = aim_box(&[], &[], c, (lo, hi), taken((lo, hi), low), DVec2::new(94.0, 91.0), 2.0, 0.0, (true, true));
        assert_eq!(o, DVec2::new(95.0, 90.0));
        assert_eq!(a.point, Some(SnapKind::Center));
        // Centred along x alone.
        let (o, a) = aim_box(&[], &[], c, (lo, hi), taken((lo, hi), low), DVec2::new(94.0, 40.0), 2.0, 0.0, (true, true));
        assert_eq!(o, DVec2::new(95.0, 40.0));
        assert_eq!((a.along_y, a.along_x), (c, None));
        // Its corner on the centre's line does not snap.
        let free = DVec2::new(99.0, 40.0);
        assert_eq!(aim_box(&[], &[], c, (lo, hi), taken((lo, hi), low), free, 2.0, 0.0, (true, true)).0, free);
    }

    #[test]
    fn a_text_handle_takes_the_grid_by_its_top() {
        let place = DAffine2::from_translation(DVec2::new(0.0, 3.0));
        // On the sheet 21.8 + 3 = 24.8: to 25.
        let q = top_on_grid(DVec2::new(7.0, 21.8), place, 5.0);
        assert!((q.y - 22.0).abs() < 1e-9 && q.x == 7.0);
        let free = DVec2::new(7.0, 21.8);
        assert_eq!(top_on_grid(free, place, 0.0), free);
    }

    #[test]
    fn a_circle_takes_its_radius_from_its_handle_or_a_value() {
        let units = skraft_model::Units::default();
        let g = sketch_grip(SheetTool::Circle, DVec2::new(10.0, 10.0), DVec2::new(13.0, 14.0));
        assert_eq!(g.kind, ElementKind::Circle { center: DVec2::new(10.0, 10.0), radius: 5.0 });
        assert_eq!(regrip(&g, DVec2::new(10.0, 18.0), false), ElementKind::Circle { center: DVec2::new(10.0, 10.0), radius: 8.0 });
        assert_eq!(typed_kind(&g, "12", &units).unwrap(), ElementKind::Circle { center: DVec2::new(10.0, 10.0), radius: 12.0 });
        assert!(typed_kind(&g, "0", &units).is_err());
    }

    #[test]
    fn a_value_typed_sizes_a_shape_the_way_it_goes() {
        let units = skraft_model::Units::default();
        // A rectangle going down and left from (10, 10): 100 × 50 that way.
        let g = sketch_grip(SheetTool::Rect, DVec2::new(10.0, 10.0), DVec2::new(0.0, 5.0));
        let kind = typed_kind(&g, "100;50", &units).unwrap();
        assert_eq!(kind, ElementKind::Rect { min: DVec2::new(-90.0, -40.0), max: DVec2::new(10.0, 10.0) });
        // A line: its length along where it goes, or its end relative to its start.
        let g = sketch_grip(SheetTool::Line, DVec2::ZERO, DVec2::new(3.0, 4.0));
        let ElementKind::Line { to, .. } = typed_kind(&g, "100", &units).unwrap() else { panic!() };
        assert!(to.distance(DVec2::new(60.0, 80.0)) < 1e-9);
        let ElementKind::Line { to, .. } = typed_kind(&g, "<30;40>", &units).unwrap() else { panic!() };
        assert!(to.distance(DVec2::new(30.0, 40.0)) < 1e-9);
        // Nonsense is refused.
        assert!(typed_kind(&g, "abc", &units).is_err());
    }

    #[test]
    fn values_are_in_the_documents_unit() {
        let units = skraft_model::Units { length: skraft_model::LengthUnit::Inch, ..Default::default() };
        let g = sketch_grip(SheetTool::Rect, DVec2::ZERO, DVec2::new(10.0, 10.0));
        let ElementKind::Rect { max, .. } = typed_kind(&g, "2;1", &units).unwrap() else { panic!() };
        assert!(max.distance(DVec2::new(50.8, 25.4)) < 1e-9);
        // An explicit unit wins.
        let ElementKind::Rect { max, .. } = typed_kind(&g, "10mm;1", &units).unwrap() else { panic!() };
        assert!(max.distance(DVec2::new(10.0, 25.4)) < 1e-9);
    }

    #[test]
    fn a_side_handle_takes_one_length_from_the_opposite_side() {
        let units = skraft_model::Units::default();
        let kind = ElementKind::Rect { min: DVec2::ZERO, max: DVec2::new(40.0, 20.0) };
        let g = Grip {
            element: Id(1),
            handle: Handle::Side(-1, 0),
            axes: DAffine2::IDENTITY,
            rotation: 0.0,
            start: DVec2::ZERO,
            from: DVec2::ZERO,
            kind,
            lo: DVec2::ZERO,
            hi: DVec2::ONE,
            by: PaperAnchor::BottomLeft,
            line: None,
            mark: None,
        };
        assert_eq!(typed_kind(&g, "100", &units).unwrap(), ElementKind::Rect { min: DVec2::new(-60.0, 0.0), max: DVec2::new(40.0, 20.0) });
    }

    #[test]
    fn scales_are_typed_as_ratios() {
        assert_eq!(parse_scale("1:20"), Some(0.05));
        assert_eq!(parse_scale("2:1"), Some(2.0));
        assert_eq!(parse_scale("1/4"), Some(0.25));
        assert_eq!(parse_scale("0,5"), Some(0.5));
        assert_eq!(parse_scale("0:1"), None);
        assert_eq!(parse_scale("abc"), None);
    }

    #[test]
    fn a_scale_is_the_one_written() {
        for (s, written) in [(1.0 / 3.738, "1:3,74"), (0.1, "1:10"), (0.0004321, "1:2310"), (2.3456, "2,35:1"), (0.5003, "1:2")] {
            let r = round_scale(s);
            assert_eq!(skraft_i18n::with_separators(',', None, || scale_label(r)), written);
            assert_eq!(parse_scale(written), Some(r), "read back the same");
        }
    }

    #[test]
    fn a_dimension_line_snaps_on_its_neighbours_then_the_grid() {
        // A horizontal dimension's line at y = 20, its offset 5; another's at y = 31.
        let l =
            DimLine { normal: DVec2::Y, offset: 5.0, others: vec![(DVec2::new(80.0, 31.0), DVec2::X), (DVec2::new(0.0, 26.0), DVec2::Y)] };
        let start = DVec2::new(40.0, 20.0);
        let place = DAffine2::IDENTITY;
        // Within reach of the neighbour's line: on it, across only, marked along x.
        let a = l.aim(start, DVec2::new(47.0, 30.2), place, 2.0, 5.0);
        assert!(a.at.distance(DVec2::new(40.0, 31.0)) < 1e-9);
        assert_eq!(a.along_x, Some(DVec2::new(80.0, 31.0)));
        // A vertical line is no neighbour: the grid's line.
        let a = l.aim(start, DVec2::new(40.0, 26.4), place, 2.0, 5.0);
        assert!(a.at.distance(DVec2::new(40.0, 25.0)) < 1e-9);
        assert_eq!(a.along_x, None);
        // No grid: where the pointer went.
        assert!(l.aim(start, DVec2::new(40.0, 26.4), place, 2.0, 0.0).at.distance(DVec2::new(40.0, 26.4)) < 1e-9);
        // A slanted line: its offset a whole number of steps.
        let n = DVec2::new(1.0, 1.0).normalize();
        let slanted = DimLine { normal: n, offset: 3.0, others: Vec::new() };
        let a = slanted.aim(DVec2::ZERO, n * 5.5, place, 2.0, 5.0);
        assert!(a.at.distance(n * 7.0) < 1e-9);
        // The grip's offset follows it.
        let anchor = || skraft_model::Anchor { path: Vec::new(), part: Id(3), entity: Entity::Vertex, names: Vec::new(), at: DVec3::ZERO };
        let kind = ElementKind::Dimension(Dimension::new(
            Id(1),
            DimKind::Linear { a: anchor(), b: anchor(), orient: Orient::Aligned, offset: 3.0, across: None, diameter: false },
        ));
        let g = Grip {
            element: Id(2),
            handle: Handle::Dim,
            axes: DAffine2::IDENTITY,
            rotation: 0.0,
            start: DVec2::ZERO,
            from: DVec2::ZERO,
            kind,
            lo: DVec2::ZERO,
            hi: DVec2::ZERO,
            by: PaperAnchor::BottomLeft,
            line: Some(slanted),
            mark: None,
        };
        let ElementKind::Dimension(Dimension { kind: DimKind::Linear { offset, .. }, .. }) = regrip(&g, a.at, false) else { panic!() };
        assert!((offset - 10.0).abs() < 1e-9);
    }

    #[test]
    fn a_text_grows_from_the_point_it_is_held_by() {
        let e = Editor::new(Document::new(), Box::new(skraft_kernel::Held::default()));
        let ctx = crate::kit::paper::tests::context();
        let bounds_of = |kind| {
            extent_of(
                &ctx,
                &e,
                &mut ViewsCache::default(),
                &skraft_model::Element { id: Id(1), hidden: false, locked: false, anchor: None, rotation: 0.0, kind },
                Projection::FirstAngle,
            )
            .and_then(|x| x.through(DAffine2::IDENTITY))
            .unwrap()
        };
        let at = DVec2::new(200.0, 20.0);
        for by in PaperAnchor::ALL {
            let point = |text: &str| {
                let (lo, hi) = bounds_of(ElementKind::Text { at, text: text.into(), size: 5.0, by });
                (by.of_box(lo, hi), hi.x - lo.x)
            };
            let ((a, short), (b, long)) = (point("Table"), point("Table de la cuisine"));
            assert!(a.distance(at) < 1e-9 && b.distance(at) < 1e-9 && long > 2.0 * short, "{by:?}");
        }
        // Held by another point where it is: nothing moves.
        let text = |by| ElementKind::Text { at, text: "Table".into(), size: 5.0, by };
        let bounds = bounds_of(text(PaperAnchor::BottomLeft));
        let held = text(PaperAnchor::BottomLeft).held_at(PaperAnchor::TopRight, bounds);
        let now = bounds_of(held);
        assert!(now.0.distance(bounds.0) < 1e-9 && now.1.distance(bounds.1) < 1e-9);
    }

    #[test]
    fn a_text_handle_sets_its_height() {
        let kind = ElementKind::Text { at: DVec2::new(10.0, 10.0), text: "T".into(), size: 3.5, by: PaperAnchor::BottomLeft };
        let g = Grip {
            element: Id(1),
            handle: Handle::Size(1, 1),
            axes: DAffine2::IDENTITY,
            rotation: 0.0,
            start: DVec2::ZERO,
            from: DVec2::ZERO,
            kind,
            lo: DVec2::new(10.0, 10.0),
            hi: DVec2::new(20.0, 15.0),
            by: PaperAnchor::BottomLeft,
            line: None,
            mark: None,
        };
        // The box 5 mm high for 3.5: its top at 20, twice as high.
        assert_eq!(
            regrip(&g, DVec2::new(30.0, 20.0), false),
            ElementKind::Text { at: DVec2::new(10.0, 10.0), text: "T".into(), size: 7.0, by: PaperAnchor::BottomLeft }
        );
        // Anchored by its top right, its bottom left taken 5 mm lower: that corner stays.
        let g = Grip { handle: Handle::Size(-1, -1), by: PaperAnchor::TopRight, ..g };
        assert_eq!(
            regrip(&g, DVec2::new(0.0, 5.0), false),
            ElementKind::Text { at: DVec2::new(0.0, 5.0), text: "T".into(), size: 7.0, by: PaperAnchor::BottomLeft }
        );
    }

    #[test]
    fn a_parts_list_grows_from_its_anchor() {
        let t = skraft_model::PartsTable { text: Some(3.0), ..skraft_model::PartsTable::new(Id(9), DVec2::new(100.0, 90.0)) };
        let (lo, hi) = (DVec2::new(100.0, 70.0), DVec2::new(160.0, 90.0));
        for (by, p, at) in [
            (PaperAnchor::TopLeft, DVec2::new(220.0, 0.0), DVec2::new(100.0, 90.0)),
            (PaperAnchor::TopRight, DVec2::new(40.0, 0.0), DVec2::new(40.0, 90.0)),
            (PaperAnchor::BottomRight, DVec2::new(40.0, 0.0), DVec2::new(40.0, 110.0)),
            (PaperAnchor::Top, DVec2::new(190.0, 0.0), DVec2::new(70.0, 90.0)),
        ] {
            let g = Grip {
                element: Id(1),
                handle: Handle::Size(by.inward().x as i8, by.inward().y as i8),
                axes: DAffine2::IDENTITY,
                rotation: 0.0,
                start: DVec2::ZERO,
                from: DVec2::ZERO,
                kind: ElementKind::PartsTable(t.clone()),
                lo,
                hi,
                by,
                line: None,
                mark: None,
            };
            let ElementKind::PartsTable(grown) = regrip(&g, p, false) else { panic!() };
            assert_eq!((grown.at, grown.text), (at, Some(6.0)), "{by:?}");
        }
    }

    #[test]
    fn fields_are_filled_and_unknown_ones_kept() {
        let f = Fields { document: "Table.skraft", sheet: "Plan", number: 2, count: 3, scale: Some(0.1), values: None };
        assert_eq!(f.fill("{document} · {sheet} {sheet.number}/{sheet.count} · {scale}", &[]), "Table.skraft · Plan 2/3 · 1:10");
        assert_eq!(f.fill("{nope} and {", &[]), "{nope} and {");
        assert_eq!(f.fill("{date}", &[]).len(), 10, "dd/mm/yyyy");
    }

    #[test]
    fn a_field_is_filled_from_the_nearest_value() {
        let (mut e, sheet, i) = sheet_with_a_composition();
        let text = |s: &str| Some(skraft_model::Value::Text(s.into()));
        let set = |on, value| Operation::SetField { on, key: "user.client".into(), value };
        let p = e.document().drawing().presentation_of(sheet).unwrap().id;
        e.apply(set(skraft_model::FieldOn::Presentation(p), text("Martin"))).unwrap();
        let fill = |e: &Editor, path: &[Id]| {
            let f = Fields { document: "", sheet: "", number: 1, count: 1, scale: None, values: Some((e.document(), sheet)) };
            f.fill("{client} {autre}", path)
        };
        assert_eq!(fill(&e, &[i]), "Martin {autre}", "from the presentation; one without a value left");
        e.apply(set(skraft_model::FieldOn::Occurrence(i), text("Dupont"))).unwrap();
        assert_eq!(fill(&e, &[i]), "Dupont {autre}");
        assert_eq!(fill(&e, &[]), "Martin {autre}", "not under the occurrence");
        assert_eq!(custom_fields(["client".to_owned(), "scale".to_owned(), "sheet.number".to_owned()]), vec!["client".to_owned()]);
    }

    #[test]
    fn scales_are_standard_and_fit() {
        // A 2 m table in 210 mm: 1:10.
        assert_eq!(scale_to_fit(DVec2::new(2000.0, 750.0), DVec2::new(210.0, 148.0)), 0.1);
        // A 40 mm part in 210 mm: 5:1.
        assert_eq!(scale_to_fit(DVec2::new(40.0, 10.0), DVec2::new(210.0, 148.0)), 5.0);
        assert_eq!(scale_label(0.1), "1:10");
        assert_eq!(scale_label(5.0), "5:1");
        assert_eq!(scale_label(1.0), "1:1");
    }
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
