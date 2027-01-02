//! The document's drawing (docs/ui/drawing.md, decisions 0048 and 0049): a tree of presentations
//! holding sheets of paper holding elements — views of the model, free elements, occurrences of
//! the compositions, the definitions all presentations share. Changed by operations, as the rest of
//! the document.

mod clipboard;
pub mod dims;
mod explode;
pub mod machinings;
pub mod marks;
mod ops;
mod overall;
mod parts;
mod routes;
mod template;
mod view;

use std::collections::{BTreeMap, BTreeSet};

use glam::{DAffine2, DVec2, DVec3};
use serde::{Deserialize, Serialize};

pub use explode::{EXPLODE_MAX, Shown};
pub use marks::{MARK_TEXT_MM, Marks, MovedMark, PartMark};
pub use ops::FieldOn;
pub use parts::{PartsTable, TABLE_TEXT_MM, TableColumn};
pub use view::{
    Crop, Direction, Frame, GroupPick, Look, PartsGroup, Perspective, Projection, Side, Subject, VIEW_MARGIN, View, ViewKind, ViewStyle,
};

use crate::{DimAt, Dimension, Id, Orient, Props};

/// The presentations, in their order, and the definitions they share.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Drawing {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub presentations: Vec<Presentation>,
    /// The definitions, by id (docs/ui/drawing.md#compositions).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub compositions: BTreeMap<Id, ElementComposition>,
    /// Its dimensions' text height (paper millimetres), where one has none of its own; none:
    /// [`crate::DIM_TEXT_MM`] (docs/ui/drawing.md#dimensions).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dim_text: Option<f64>,
}

impl Drawing {
    /// The text height of dimension `dim` (paper millimetres): its own, else the drawing's.
    pub fn dim_text_of(&self, dim: &crate::Dimension) -> f64 {
        dim.text.or(self.dim_text).unwrap_or(crate::DIM_TEXT_MM)
    }
}

pub(crate) fn is_default<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

fn is_zero(x: &f64) -> bool {
    *x == 0.0
}

/// The corners of box `lo`–`hi` taken by `t`, from its low one, counterclockwise.
pub fn corners_through(t: DAffine2, (lo, hi): (DVec2, DVec2)) -> [DVec2; 4] {
    [lo, DVec2::new(hi.x, lo.y), hi, DVec2::new(lo.x, hi.y)].map(|q| t.transform_point2(q))
}

/// The upright box around [`corners_through`].
pub fn box_through(t: DAffine2, bounds: (DVec2, DVec2)) -> (DVec2, DVec2) {
    corners_through(t, bounds).into_iter().fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(a, z), q| (a.min(q), z.max(q)))
}

/// The quarter turn nearest `angle`.
fn quarters(angle: f64) -> i32 {
    (angle / std::f64::consts::FRAC_PI_2).round() as i32
}

fn no_grid(g: &f64) -> bool {
    *g <= 0.0
}

/// A document of sheets for someone (« Atelier », « Client »): numbered, valued and exported on
/// its own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Presentation {
    pub id: Id,
    pub name: String,
    /// Where its projected views go.
    #[serde(default, skip_serializing_if = "is_default")]
    pub projection: Projection,
    /// The values its fields take (docs/ui/drawing.md#fields).
    #[serde(default, skip_serializing_if = "Props::is_empty")]
    pub props: Props,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sheets: Vec<Sheet>,
}

impl Presentation {
    /// The paper of a blank sheet added to it: that of its sheet made last (the highest id, its
    /// paper as it is now), else the default (docs/ui/drawing.md#presentations).
    pub fn next_paper(&self) -> Paper {
        self.sheets.iter().max_by_key(|s| s.id).map_or(Paper::DEFAULT, |s| s.paper)
    }
}

/// A sheet of paper: its size and its elements, in the order they are drawn.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sheet {
    pub id: Id,
    pub name: String,
    pub paper: Paper,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub elements: Vec<Element>,
    /// Its grid's step, paper millimetres, the points drawn snap to when nothing else is near
    /// (docs/ui/drawing.md#snapping); 0: none.
    #[serde(default, skip_serializing_if = "no_grid")]
    pub grid: f64,
    /// Its frame, drawn from its paper.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border: Option<Border>,
    /// The values its fields take.
    #[serde(default, skip_serializing_if = "Props::is_empty")]
    pub props: Props,
}

/// A line `width` millimetres wide around a sheet, `margin` inside its paper.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Border {
    pub margin: f64,
    pub width: f64,
}

impl Border {
    /// Well formed on `paper`: a line of 0.05 to 10 mm, leaving some paper inside.
    fn fits(self, paper: Paper) -> bool {
        self.margin >= 0.0 && 2.0 * self.margin < paper.width.min(paper.height) && BORDER_WIDTHS.contains(&self.width)
    }
}

/// How wide a sheet's border or a view's may be (paper millimetres).
const BORDER_WIDTHS: std::ops::RangeInclusive<f64> = 0.05..=10.0;

/// A paper's size in millimetres, landscape when wider than high.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Paper {
    pub width: f64,
    pub height: f64,
}

impl Paper {
    /// ISO 216 A sizes, landscape.
    pub const A4: Paper = Paper { width: 297.0, height: 210.0 };
    pub const A3: Paper = Paper { width: 420.0, height: 297.0 };
    pub const A2: Paper = Paper { width: 594.0, height: 420.0 };
    pub const A1: Paper = Paper { width: 841.0, height: 594.0 };
    pub const A0: Paper = Paper { width: 1189.0, height: 841.0 };
    /// A blank sheet's paper when nothing gives another (docs/ui/drawing.md#presentations).
    pub const DEFAULT: Paper = Paper::A4;

    /// The sizes offered, by their names, landscape.
    pub const SIZES: [(&'static str, Paper); 5] =
        [("A4", Paper::A4), ("A3", Paper::A3), ("A2", Paper::A2), ("A1", Paper::A1), ("A0", Paper::A0)];

    pub fn size(self) -> DVec2 {
        DVec2::new(self.width, self.height)
    }

    /// Is it higher than wide?
    pub fn is_portrait(self) -> bool {
        self.height > self.width
    }

    /// It in portrait, or in landscape.
    pub fn oriented(self, portrait: bool) -> Paper {
        if self.is_portrait() == portrait { self } else { Paper { width: self.height, height: self.width } }
    }

    fn is_valid(self) -> bool {
        (1.0..=10_000.0).contains(&self.width) && (1.0..=10_000.0).contains(&self.height)
    }
}

/// A composition: elements in axes of its own, placed by occurrences; made from a selection with an
/// automatic name (decision 0049).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ElementComposition {
    pub id: Id,
    pub name: String,
    /// Named by the user: it stays while placed nowhere.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub named: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub elements: Vec<Element>,
    /// The template's definition it comes from: brought in once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// Something on a sheet or in a composition. Coordinates are millimetres of paper in its container's
/// axes: a sheet's from its bottom left corner, y up.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Element {
    pub id: Id,
    /// Not drawn (nor printed), nor what it holds.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    /// Drawn, but neither picked nor changed on the sheet, nor what it holds.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub locked: bool,
    /// The point of the paper it stays as far from when the paper changes; none: its place is
    /// worked out (docs/ui/drawing.md#changing-the-paper). In a composition, which has no paper,
    /// only the point it is held by ([`Element::held_by`]). Only right on what has a place of its
    /// own ([`ElementKind::takes_anchor`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<PaperAnchor>,
    /// Radians, counterclockwise: the coordinates of `kind` are in its container's axes turned so
    /// about their origin ([`Element::axes`]). Only on what takes one ([`ElementKind::takes_turn`]);
    /// an occurrence's is its place's.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotation: f64,
    pub kind: ElementKind,
}

impl Element {
    /// How much it is turned in its container (radians, counterclockwise).
    pub fn turn(&self) -> f64 {
        self.kind.occurrence().map_or(self.rotation, |i| i.place.rotation)
    }

    /// From the axes of its kind's coordinates to its container's; what hangs on a view is in
    /// that view's ([`Drawing::axes_of`]).
    pub fn axes(&self) -> DAffine2 {
        DAffine2::from_angle(self.rotation)
    }

    /// From the axes its box is square to, turned with it, to its container's: its own
    /// ([`Self::axes`]), but an occurrence's.
    pub fn box_axes(&self) -> DAffine2 {
        DAffine2::from_angle(self.turn())
    }

    /// The point of its own box seen nearest where `by` is on an upright one.
    fn own(&self, by: PaperAnchor) -> PaperAnchor {
        by.turned(-quarters(self.turn()))
    }

    /// [`Self::held_by`], on its own box ([`Self::box_axes`]).
    pub fn held_own(&self) -> PaperAnchor {
        self.own(self.held_by())
    }

    /// Its kind placed by the point of its box `bounds` ([`Self::box_axes`]) seen where `by` says
    /// ([`ElementKind::held_at`]).
    pub fn held_at(&self, by: PaperAnchor, bounds: (DVec2, DVec2)) -> ElementKind {
        self.kind.held_at(self.own(by), bounds)
    }

    /// It turned to `rotation` about the middle of its box `lo`–`hi` ([`Self::box_axes`]), held
    /// by the point seen where the one that held it was.
    pub fn turned(&self, rotation: f64, (lo, hi): (DVec2, DVec2)) -> Element {
        let rotation = skraft_kernel::profile::wrapped(rotation);
        let middle = self.box_axes().transform_point2((lo + hi) / 2.0);
        if let ElementKind::Occurrence(i) = &self.kind {
            let i = Occurrence { place: i.place.turned_about(middle, rotation), hold: None, ..i.clone() };
            return Element { kind: ElementKind::Occurrence(i), ..self.clone() };
        }
        let by = self.held_by();
        let moved = DAffine2::from_angle(-rotation).transform_point2(middle) - (lo + hi) / 2.0;
        let mut out = Element { rotation, kind: self.kind.dragged(moved), ..self.clone() };
        out.kind = out.held_at(by, (lo + moved, hi + moved));
        out
    }

    /// It as its container's axes become `t`'s, turned by `rotation`; what hangs on a view moves
    /// with it.
    fn placed_by(&mut self, t: DAffine2, rotation: f64) {
        let quarter = quarters(self.turn());
        if self.kind.takes_turn() && self.kind.occurrence().is_none() {
            self.rotation = skraft_kernel::profile::wrapped(self.rotation + rotation);
            self.kind = self.kind.dragged(self.axes().inverse().transform_vector2(t.translation));
        } else {
            self.kind = self.kind.placed_by(t, rotation);
        }
        // The same point of it, seen elsewhere.
        self.anchor = self.anchor.map(|a| a.turned(quarters(self.turn()) - quarter));
    }

    /// Anchored by `anchor` from now on: what its size is told by is to be taken again
    /// ([`View::size`], [`Occurrence::hold`]).
    pub(crate) fn set_anchor(&mut self, anchor: Option<PaperAnchor>) {
        self.anchor = anchor;
        match &mut self.kind {
            ElementKind::View(v) => v.size = None,
            ElementKind::Occurrence(i) => i.hold = None,
            _ => {}
        }
    }

    /// The point of its box that stays where it is when its size changes, its position is given of
    /// and the grid takes (docs/ui/drawing.md#the-point-an-element-is-held-by): the one it is
    /// anchored by, else a view's middle, the one a text or a parts list is placed by, and the
    /// bottom left corner of the others. As seen on the paper: on a turned one, the point of its
    /// box nearest there ([`Self::held_own`]).
    pub fn held_by(&self) -> PaperAnchor {
        self.anchor.unwrap_or(match &self.kind {
            ElementKind::View(_) => PaperAnchor::Center,
            ElementKind::Text { by, .. } => by.turned(quarters(self.rotation)),
            ElementKind::PartsTable(t) => t.by.turned(quarters(self.rotation)),
            _ => PaperAnchor::BottomLeft,
        })
    }

    /// An element shown and free.
    pub(crate) fn new(id: Id, kind: ElementKind) -> Self {
        Element { id, hidden: false, locked: false, anchor: None, rotation: 0.0, kind }
    }

    /// It on paper `to` after `from`, as far from its anchor.
    pub(crate) fn follow(&mut self, from: Paper, to: Paper) {
        if let Some(a) = self.anchor {
            self.placed_by(DAffine2::from_translation(a.on(to) - a.on(from)), 0.0);
        }
    }
}

/// A sheet to add with what it holds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DrawnSheet {
    /// « Feuille n » when none.
    pub name: Option<String>,
    /// In their order: what hangs on a view gives it by its place among them (`Id(0)`: the first).
    pub elements: Vec<DrawnElement>,
}

/// An element to add, and its anchor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DrawnElement {
    pub kind: ElementKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<PaperAnchor>,
}

impl From<ElementKind> for DrawnElement {
    fn from(kind: ElementKind) -> Self {
        DrawnElement { kind, anchor: None }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ElementKind {
    View(View),
    /// A text, the point `by` of its box at `at`; `{…}` fields filled when drawn.
    Text {
        at: DVec2,
        text: String,
        size: f64,
        /// The point of its box `at` is: it stays there whatever its fields hold.
        #[serde(default = "bottom_left", skip_serializing_if = "is_bottom_left")]
        by: PaperAnchor,
    },
    Line {
        from: DVec2,
        to: DVec2,
    },
    Rect {
        min: DVec2,
        max: DVec2,
    },
    Circle {
        center: DVec2,
        radius: f64,
    },
    /// An image of the document's assets (`Document::assets`), stretched over the rectangle.
    Image {
        asset: String,
        min: DVec2,
        max: DVec2,
    },
    /// A dimension measured through a view (docs/ui/drawing.md#dimensions).
    Dimension(crate::Dimension),
    /// The parts a view shows, as a table (docs/ui/drawing.md#parts-lists).
    PartsTable(PartsTable),
    /// The parts a view shows, each marked with its number (docs/ui/drawing.md#part-marks).
    Marks(Marks),
    /// A composition placed.
    Occurrence(Occurrence),
}

/// A composition placed in a sheet or another composition.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Occurrence {
    pub composition: Id,
    pub place: Place,
    /// The values its fields take here, before the sheet's.
    #[serde(default, skip_serializing_if = "Props::is_empty")]
    pub props: Props,
    /// Anchored, where the point it is held by was from its place when it was put there: what it
    /// shows changed size, that point is elsewhere and the occurrence moves to keep it in place
    /// (docs/ui/drawing.md#the-point-an-element-is-held-by). None: not taken yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold: Option<DVec2>,
}

impl Occurrence {
    /// Composition `composition` at `place`, its fields without a value of their own.
    pub fn new(composition: Id, place: Place) -> Self {
        Occurrence { composition, place, props: Props::default(), hold: None }
    }
}

/// Where an occurrence puts its composition's origin, and how it turns it: never a scale (a view at
/// 1:10 stays true).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub at: DVec2,
    /// Radians, counterclockwise, about the composition's origin.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotation: f64,
}

impl Place {
    /// At `at` in its container, upright.
    pub fn at(at: DVec2) -> Self {
        Place { at, rotation: 0.0 }
    }

    /// From the composition's axes to its container's.
    pub fn transform(&self) -> DAffine2 {
        DAffine2::from_angle_translation(self.rotation, self.at)
    }

    /// It turned to `rotation` about point `c` of its container.
    pub fn turned_about(self, c: DVec2, rotation: f64) -> Place {
        Place { at: c + DVec2::from_angle(rotation - self.rotation).rotate(self.at - c), rotation }
    }

    fn is_valid(&self) -> bool {
        self.at.is_finite() && self.rotation.is_finite()
    }
}

/// A point of the paper: a corner, the middle of a side, its center.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaperAnchor {
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

fn bottom_left() -> PaperAnchor {
    PaperAnchor::BottomLeft
}

fn is_bottom_left(by: &PaperAnchor) -> bool {
    *by == PaperAnchor::BottomLeft
}

impl PaperAnchor {
    /// Row by row, from the top.
    pub const ALL: [PaperAnchor; 9] = [
        PaperAnchor::TopLeft,
        PaperAnchor::Top,
        PaperAnchor::TopRight,
        PaperAnchor::Left,
        PaperAnchor::Center,
        PaperAnchor::Right,
        PaperAnchor::BottomLeft,
        PaperAnchor::Bottom,
        PaperAnchor::BottomRight,
    ];

    /// Where it is on `paper`.
    pub fn on(self, paper: Paper) -> DVec2 {
        self.of_box(DVec2::ZERO, paper.size())
    }

    /// The one where it goes as its box turns by `quarters` of a turn, counterclockwise.
    pub fn turned(self, quarters: i32) -> PaperAnchor {
        let at = self.of_box(-DVec2::ONE, DVec2::ONE);
        let to = (0..quarters.rem_euclid(4)).fold(at, |q, _| q.perp());
        Self::ALL.into_iter().find(|a| a.of_box(-DVec2::ONE, DVec2::ONE) == to).unwrap_or(self)
    }

    /// The same point of box `lo`–`hi`.
    pub fn of_box(self, lo: DVec2, hi: DVec2) -> DVec2 {
        let share = match self {
            PaperAnchor::TopLeft => DVec2::new(0.0, 1.0),
            PaperAnchor::Top => DVec2::new(0.5, 1.0),
            PaperAnchor::TopRight => DVec2::new(1.0, 1.0),
            PaperAnchor::Left => DVec2::new(0.0, 0.5),
            PaperAnchor::Center => DVec2::new(0.5, 0.5),
            PaperAnchor::Right => DVec2::new(1.0, 0.5),
            PaperAnchor::BottomLeft => DVec2::new(0.0, 0.0),
            PaperAnchor::Bottom => DVec2::new(0.5, 0.0),
            PaperAnchor::BottomRight => DVec2::new(1.0, 0.0),
        };
        lo + share * (hi - lo)
    }

    /// The way a distance from it is counted along x and y: into the paper from an edge, to the
    /// right and up from a middle.
    pub fn inward(self) -> DVec2 {
        let far = self.of_box(DVec2::ZERO, DVec2::ONE);
        DVec2::new(if far.x == 1.0 { -1.0 } else { 1.0 }, if far.y == 1.0 { -1.0 } else { 1.0 })
    }

    /// How far `at` is from it on `paper`, each way as [`Self::inward`] counts it.
    pub fn distance_to(self, paper: Paper, at: DVec2) -> DVec2 {
        (at - self.on(paper)) * self.inward()
    }
}

/// The names of the `{…}` fields of `text`, as written.
pub fn text_fields(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        let open = rest.find('{')?;
        let tail = &rest[open + 1..];
        let close = tail.find('}')?;
        rest = &tail[close + 1..];
        Some(&tail[..close])
    })
}

/// The property a field reads: `client` is the user's, `user.client`; a name with a namespace
/// is that key.
pub fn field_key(name: &str) -> String {
    if name.contains('.') { name.to_owned() } else { format!("user.{name}") }
}

/// What holds elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Container {
    Sheet(Id),
    Composition(Id),
}

/// An element as a sheet shows it, through the occurrences leading to it.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed<'a> {
    pub element: &'a Element,
    /// The occurrences from the sheet down to it, outermost first; empty on the sheet itself.
    pub path: Vec<Id>,
    /// From its container's axes to the sheet's.
    pub transform: DAffine2,
    /// It or an occurrence above it is hidden.
    pub hidden: bool,
    /// It or an occurrence above it is locked.
    pub locked: bool,
    /// Its presentation's: how a projected view in a composition is drawn here.
    pub projection: Projection,
}

impl Placed<'_> {
    /// What is right on the sheet for it: the outermost occurrence, else itself. What a click
    /// on the sheet picks.
    pub fn top(&self) -> Id {
        self.path.first().copied().unwrap_or(self.element.id)
    }

    /// What a click picks for it with the occurrences `open` entered: the element right in the
    /// last one, itself or the occurrence leading to it; none when it is not in there.
    pub fn under(&self, open: &[Id]) -> Option<Id> {
        let rest = self.path.strip_prefix(open)?;
        Some(rest.first().copied().unwrap_or(self.element.id))
    }
}

/// A view as it is drawn: its own, or its base's for a projected one.
#[derive(Clone, Debug, PartialEq)]
pub struct Resolved<'a> {
    pub subject: &'a Subject,
    pub frame: Frame,
    pub perspective: Option<Perspective>,
    pub scale: f64,
    /// Where the centre of the subject's box seen in `frame` is drawn in its container.
    pub at: DVec2,
    /// Its frame around `at`, when it is not the whole subject (a base view's alone).
    pub crop: Option<Crop>,
    /// What its frame leaves around its subject when it has no `crop`.
    pub margin: f64,
    /// How far apart its base view moves its parts ([`Shown`]).
    pub explode: DVec3,
}

impl Resolved<'_> {
    /// Drawn in parallel along an axis ([`Frame::is_straight`]).
    pub fn is_straight(&self) -> bool {
        self.perspective.is_none() && self.frame.is_straight()
    }
}

/// The most nested projections (a projected view of a projected view…).
const MAX_CHAIN: usize = 16;

impl Drawing {
    /// Nothing to keep in a file: no presentation, no composition, no text height of its own.
    pub fn is_empty(&self) -> bool {
        self.presentations.is_empty() && self.compositions.is_empty() && self.dim_text.is_none()
    }

    pub fn presentation(&self, id: Id) -> Option<&Presentation> {
        self.presentations.iter().find(|p| p.id == id)
    }

    /// Every sheet, presentation by presentation.
    pub fn sheets(&self) -> impl Iterator<Item = &Sheet> {
        self.presentations.iter().flat_map(|p| &p.sheets)
    }

    pub fn sheet(&self, id: Id) -> Option<&Sheet> {
        self.sheets().find(|s| s.id == id)
    }

    /// The paper of `container`, when it is a sheet.
    fn container_paper(&self, container: Container) -> Option<Paper> {
        match container {
            Container::Sheet(s) => self.sheet(s).map(|s| s.paper),
            Container::Composition(_) => None,
        }
    }

    /// The presentation sheet `id` is in.
    pub fn presentation_of(&self, sheet: Id) -> Option<&Presentation> {
        self.presentations.iter().find(|p| p.sheets.iter().any(|s| s.id == sheet))
    }

    /// Sheet `id`'s number in its presentation, from 1, and how many it has.
    pub fn sheet_number(&self, sheet: Id) -> Option<(usize, usize)> {
        let p = self.presentation_of(sheet)?;
        Some((p.sheets.iter().position(|s| s.id == sheet)? + 1, p.sheets.len()))
    }

    pub fn composition(&self, id: Id) -> Option<&ElementComposition> {
        self.compositions.get(&id)
    }

    /// Everything holding elements, with them.
    pub fn containers(&self) -> impl Iterator<Item = (Container, &[Element])> {
        self.sheets()
            .map(|s| (Container::Sheet(s.id), s.elements.as_slice()))
            .chain(self.compositions.values().map(|b| (Container::Composition(b.id), b.elements.as_slice())))
    }

    pub(crate) fn lists_mut(&mut self) -> impl Iterator<Item = &mut Vec<Element>> {
        let Drawing { presentations, compositions, .. } = self;
        presentations
            .iter_mut()
            .flat_map(|p| p.sheets.iter_mut().map(|s| &mut s.elements))
            .chain(compositions.values_mut().map(|b| &mut b.elements))
    }

    /// What `container` holds.
    pub fn elements_in(&self, container: Container) -> Option<&[Element]> {
        match container {
            Container::Sheet(s) => self.sheet(s).map(|s| s.elements.as_slice()),
            Container::Composition(b) => self.composition(b).map(|b| b.elements.as_slice()),
        }
    }

    fn elements_in_mut(&mut self, container: Container) -> Option<&mut Vec<Element>> {
        match container {
            Container::Sheet(id) => self.presentations.iter_mut().flat_map(|p| &mut p.sheets).find(|s| s.id == id).map(|s| &mut s.elements),
            Container::Composition(b) => self.compositions.get_mut(&b).map(|b| &mut b.elements),
        }
    }

    /// The container holding element `id`.
    pub fn container_of(&self, id: Id) -> Option<Container> {
        self.containers().find(|(_, list)| list.iter().any(|e| e.id == id)).map(|(c, _)| c)
    }

    /// The element `id`, on a sheet or in a composition.
    pub fn element(&self, id: Id) -> Option<&Element> {
        self.containers().flat_map(|(_, list)| list).find(|e| e.id == id)
    }

    /// From the axes of element `id`'s coordinates to its container's: turned with it, or with the
    /// view it hangs on.
    pub fn axes_of(&self, id: Id) -> DAffine2 {
        let list = self.containers().map(|(_, list)| list).find(|list| list.iter().any(|e| e.id == id)).unwrap_or(&[]);
        list.iter().find(|e| e.id == id).map_or(DAffine2::IDENTITY, |e| axes_in(list, e))
    }

    /// From the axes the box of element `id` is square to, to its container's ([`Element::box_axes`]).
    pub fn box_axes_of(&self, id: Id) -> DAffine2 {
        match self.element(id) {
            Some(e) if e.kind.occurrence().is_some() => e.box_axes(),
            _ => self.axes_of(id),
        }
    }

    /// The element `id`, to change (a preview: the document's change through operations).
    pub fn element_mut(&mut self, id: Id) -> Option<&mut Element> {
        self.lists_mut().flat_map(|l| l.iter_mut()).find(|e| e.id == id)
    }

    /// View `id`.
    pub fn view(&self, id: Id) -> Option<&View> {
        match &self.element(id)?.kind {
            ElementKind::View(v) => Some(v),
            _ => None,
        }
    }

    /// The projection view `id` is drawn with: its presentation's, for one in a composition the
    /// first presentation placing it (a sheet's walk knows its own, [`Placed::projection`]).
    pub fn projection_of(&self, id: Id) -> Projection {
        match self.container_of(id) {
            Some(Container::Sheet(s)) => self.presentation_of(s).map_or_else(Projection::default, |p| p.projection),
            Some(Container::Composition(b)) => self
                .presentations
                .iter()
                .find(|p| p.sheets.iter().flat_map(|s| &s.elements).any(|e| self.reaches_element(e, b)))
                .map_or_else(Projection::default, |p| p.projection),
            None => Projection::default(),
        }
    }

    /// How the view `id` is drawn, following its bases; `None` when one is gone or the chain
    /// loops.
    pub fn resolve(&self, id: Id) -> Option<Resolved<'_>> {
        self.resolve_with(id, || self.projection_of(id))
    }

    /// How the view `id` is drawn in a presentation of projection `projection`.
    pub fn resolve_as(&self, id: Id, projection: Projection) -> Option<Resolved<'_>> {
        self.resolve_with(id, || projection)
    }

    fn resolve_with(&self, id: Id, projection: impl FnOnce() -> Projection) -> Option<Resolved<'_>> {
        let mut chain = Vec::new();
        let mut view = self.view(id)?;
        let (crop, margin) = (view.crop, view.margin);
        loop {
            match &view.kind {
                ViewKind::Base { subject, look, scale, at } => {
                    let (mut frame, perspective) = look.frame();
                    let mut at = *at;
                    let crop = if chain.is_empty() { crop } else { None };
                    if !chain.is_empty() {
                        let projection = projection();
                        for (side, distance) in chain.into_iter().rev() {
                            frame = frame.projected(side, projection);
                            at += Side::dir(side) * distance;
                        }
                    }
                    return Some(Resolved { subject, frame, perspective, scale: *scale, at, crop, margin, explode: view.explode });
                }
                ViewKind::Projected { base, side, distance } => {
                    if chain.len() >= MAX_CHAIN {
                        return None;
                    }
                    chain.push((*side, *distance));
                    view = self.view(*base)?;
                }
            }
        }
    }

    /// What hangs on view `id`, at any depth: the views projected from it, the dimensions
    /// measured through them,
    /// their parts lists and marks. They are all in its container.
    pub fn projections_of(&self, id: Id) -> Vec<Id> {
        let Some(list) = self.container_of(id).and_then(|c| self.elements_in(c)) else { return Vec::new() };
        let views: Vec<(Id, Id)> = list.iter().filter_map(|e| e.kind.hung_on().map(|base| (e.id, base))).collect();
        let mut out = Vec::new();
        let mut todo = vec![id];
        while let Some(b) = todo.pop() {
            for (v, base) in &views {
                if *base == b && !out.contains(v) {
                    out.push(*v);
                    todo.push(*v);
                }
            }
        }
        out
    }

    /// Its views, on sheets and in compositions.
    pub fn view_ids(&self) -> impl Iterator<Item = Id> + '_ {
        self.containers().flat_map(|(_, list)| list).filter(|e| matches!(e.kind, ElementKind::View(_))).map(|e| e.id)
    }

    /// The images its elements show.
    pub fn images(&self) -> impl Iterator<Item = &str> {
        self.containers().flat_map(|(_, list)| list).filter_map(|e| match &e.kind {
            ElementKind::Image { asset, .. } => Some(asset.as_str()),
            _ => None,
        })
    }

    /// The occurrences of composition `id`, wherever they are.
    pub fn occurrences_of(&self, composition: Id) -> Vec<Id> {
        self.containers()
            .flat_map(|(_, list)| list)
            .filter(|e| matches!(&e.kind, ElementKind::Occurrence(i) if i.composition == composition))
            .map(|e| e.id)
            .collect()
    }

    /// The names of the fields the texts of `list` hold, through its occurrences.
    pub fn field_names(&self, list: &[Element]) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        self.gather_fields(list, &mut Vec::new(), &mut out);
        out
    }

    fn gather_fields(&self, list: &[Element], seen: &mut Vec<Id>, out: &mut BTreeSet<String>) {
        for e in list {
            match &e.kind {
                ElementKind::Text { text, .. } => out.extend(text_fields(text).map(str::to_owned)),
                ElementKind::Occurrence(i) if !seen.contains(&i.composition) => {
                    seen.push(i.composition);
                    if let Some(b) = self.composition(i.composition) {
                        self.gather_fields(&b.elements, seen, out);
                    }
                }
                _ => {}
            }
        }
    }

    /// The names of the fields of every text of the drawing.
    pub fn all_field_names(&self) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for (_, list) in self.containers() {
            for e in list {
                if let ElementKind::Text { text, .. } = &e.kind {
                    out.extend(text_fields(text).map(str::to_owned));
                }
            }
        }
        out
    }

    /// How many occurrences each composition has, wherever they are (a composition without any: none).
    pub fn composition_uses(&self) -> BTreeMap<Id, usize> {
        let mut uses = BTreeMap::new();
        for e in self.containers().flat_map(|(_, list)| list) {
            if let Some(i) = e.kind.occurrence() {
                *uses.entry(i.composition).or_insert(0) += 1;
            }
        }
        uses
    }

    /// How many times each composition shows on the sheets, those inside another counted once
    /// per occurrence of it. One that is not there is unused, even if an unused one places it.
    pub fn counts_on_sheets(&self) -> BTreeMap<Id, usize> {
        fn walk(d: &Drawing, list: &[Element], out: &mut BTreeMap<Id, usize>) {
            for i in list.iter().filter_map(|e| e.kind.occurrence()) {
                *out.entry(i.composition).or_insert(0) += 1;
                if let Some(c) = d.composition(i.composition) {
                    walk(d, &c.elements, out);
                }
            }
        }
        let mut out = BTreeMap::new();
        for s in self.sheets() {
            walk(self, &s.elements, &mut out);
        }
        out
    }

    /// Does composition `from` hold composition `to`, or is it `to`, at any depth?
    pub fn reaches(&self, from: Id, to: Id) -> bool {
        let mut seen = Vec::new();
        let mut todo = vec![from];
        while let Some(b) = todo.pop() {
            if b == to {
                return true;
            }
            if seen.contains(&b) {
                continue;
            }
            seen.push(b);
            if let Some(composition) = self.composition(b) {
                todo.extend(composition.elements.iter().filter_map(|e| e.kind.occurrence().map(|i| i.composition)));
            }
        }
        false
    }

    fn reaches_element(&self, e: &Element, composition: Id) -> bool {
        e.kind.occurrence().is_some_and(|i| self.reaches(i.composition, composition))
    }

    /// What sheet `id` shows, bottom first, through its occurrences: every element but the
    /// occurrences themselves, each with what takes it to the sheet.
    pub fn placed(&self, sheet: Id) -> Vec<Placed<'_>> {
        let mut out = Vec::new();
        let Some(s) = self.sheet(sheet) else { return out };
        let projection = self.presentation_of(sheet).map_or_else(Projection::default, |p| p.projection);
        let start = Walk { path: Vec::new(), transform: DAffine2::IDENTITY, hidden: false, locked: false, projection };
        self.walk(&s.elements, &start, &mut out);
        out
    }

    /// What composition `id` holds, bottom first, through its occurrences, as [`Self::placed`]:
    /// each with what takes it to the composition's axes; `projection` how its projected views
    /// are drawn (their presentation's, which a composition has not).
    pub fn placed_in(&self, id: Id, projection: Projection) -> Vec<Placed<'_>> {
        let mut out = Vec::new();
        let Some(c) = self.composition(id) else { return out };
        let start = Walk { path: Vec::new(), transform: DAffine2::IDENTITY, hidden: false, locked: false, projection };
        self.walk(&c.elements, &start, &mut out);
        out
    }

    /// What the occurrences `path`, from sheet `sheet` down, open: the container the last one
    /// places and what takes its axes to the sheet's; none when the path does not lead there.
    pub fn opened(&self, sheet: Id, path: &[Id]) -> Option<(Container, DAffine2)> {
        let s = self.sheet(sheet)?;
        let (mut list, mut container, mut t) = (s.elements.as_slice(), Container::Sheet(sheet), DAffine2::IDENTITY);
        for id in path {
            let i = list.iter().find(|e| e.id == *id)?.kind.occurrence()?;
            let b = self.composition(i.composition)?;
            t *= i.place.transform();
            (list, container) = (b.elements.as_slice(), Container::Composition(b.id));
        }
        Some((container, t))
    }

    fn walk<'a>(&'a self, list: &'a [Element], at: &Walk, out: &mut Vec<Placed<'a>>) {
        let turned = list.iter().any(|e| e.rotation != 0.0);
        for e in list {
            let (hidden, locked) = (at.hidden || e.hidden, at.locked || e.locked);
            let ElementKind::Occurrence(i) = &e.kind else {
                let transform = if turned { at.transform * axes_in(list, e) } else { at.transform };
                out.push(Placed { element: e, path: at.path.clone(), transform, hidden, locked, projection: at.projection });
                continue;
            };
            // Compositions never hold themselves (refused, and checked in a file).
            let Some(composition) = self.composition(i.composition).filter(|_| at.path.len() < MAX_NESTING) else { continue };
            let mut path = at.path.clone();
            path.push(e.id);
            let inner = Walk { path, transform: at.transform * i.place.transform(), hidden, locked, projection: at.projection };
            self.walk(&composition.elements, &inner, out);
        }
    }
}

/// [`Drawing::axes_of`] `e`, among the elements `list` of its container.
fn axes_in(list: &[Element], e: &Element) -> DAffine2 {
    let base = |e: &&Element| e.kind.carried_by().and_then(|id| list.iter().find(|x| x.id == id));
    std::iter::successors(Some(e), base).take(MAX_CHAIN + 2).last().unwrap_or(e).axes()
}

/// How deep occurrences may nest in [`Drawing::placed`] and [`Drawing::placed_in`].
const MAX_NESTING: usize = 64;

/// Where [`Drawing::walk`] is.
struct Walk {
    path: Vec<Id>,
    transform: DAffine2,
    hidden: bool,
    locked: bool,
    projection: Projection,
}

impl ElementKind {
    /// The view it hangs on, in its container and gone with it: a projected view's base, a
    /// dimension's or a parts list's view.
    pub fn hung_on(&self) -> Option<Id> {
        match self {
            ElementKind::View(View { kind: ViewKind::Projected { base, .. }, .. }) => Some(*base),
            ElementKind::Dimension(d) => Some(d.view),
            ElementKind::PartsTable(t) => Some(t.view),
            ElementKind::Marks(m) => Some(m.view),
            _ => None,
        }
    }

    /// The view whose place gives it its own: what it hangs on, but a parts list's, which
    /// stands on the sheet by itself.
    pub fn carried_by(&self) -> Option<Id> {
        self.hung_on().filter(|_| !matches!(self, ElementKind::PartsTable(_)))
    }

    /// The view it hangs on, to change.
    pub(crate) fn hung_on_mut(&mut self) -> Option<&mut Id> {
        match self {
            ElementKind::View(View { kind: ViewKind::Projected { base, .. }, .. }) => Some(base),
            ElementKind::Dimension(d) => Some(&mut d.view),
            ElementKind::PartsTable(t) => Some(&mut t.view),
            ElementKind::Marks(m) => Some(&mut m.view),
            _ => None,
        }
    }

    pub fn occurrence(&self) -> Option<&Occurrence> {
        match self {
            ElementKind::Occurrence(i) => Some(i),
            _ => None,
        }
    }

    /// May it be anchored: has it a place of its own?
    pub fn takes_anchor(&self) -> bool {
        self.carried_by().is_none()
    }

    /// May it be turned? Not what hangs on a view, turned with it, nor what its points place: a line,
    /// a circle.
    pub fn takes_turn(&self) -> bool {
        self.takes_anchor() && !matches!(self, ElementKind::Line { .. } | ElementKind::Circle { .. })
    }

    /// A text, a parts list where it is, its box `bounds`, placed by the point `by` of it from now
    /// on; any other, unchanged.
    pub fn held_at(&self, by: PaperAnchor, bounds: (DVec2, DVec2)) -> ElementKind {
        match self {
            ElementKind::Text { text, size, .. } => {
                ElementKind::Text { at: by.of_box(bounds.0, bounds.1), text: text.clone(), size: *size, by }
            }
            ElementKind::PartsTable(t) => ElementKind::PartsTable(t.placed_by(by, bounds)),
            _ => self.clone(),
        }
    }

    /// A text, a parts list, its text `size` high (None: a parts list's default), the point
    /// `held` of its box staying where it is; any other, unchanged.
    pub fn with_text_size(&self, size: Option<f64>, held: DVec2) -> ElementKind {
        // Its box grows as its text, from `at`.
        let moved = |at: DVec2, old: f64, new: f64| held + (at - held) * (new / old.max(1e-9));
        match (self, size) {
            (ElementKind::Text { at, text, size: old, by }, Some(size)) => {
                ElementKind::Text { at: moved(*at, *old, size), text: text.clone(), size, by: *by }
            }
            (ElementKind::PartsTable(t), text) => {
                let sized = PartsTable { text, ..t.clone() };
                ElementKind::PartsTable(PartsTable { at: moved(t.at, t.text_mm(), sized.text_mm()), ..sized })
            }
            _ => self.clone(),
        }
    }

    /// It dragged by `offset` on its sheet (sheet millimetres), as the pointer moves it — not
    /// as its composition's axes place it ([`ElementKind::placed_by`]): a dimension dragged
    /// itself moves its line across itself, its text or its arc; a projected view slides along
    /// its side.
    pub fn dragged(&self, offset: DVec2) -> ElementKind {
        match self {
            ElementKind::View(v) => ElementKind::View(View { kind: v.kind.dragged(offset), ..v.clone() }),
            ElementKind::Text { at, text, size, by } => ElementKind::Text { at: *at + offset, text: text.clone(), size: *size, by: *by },
            ElementKind::Line { from, to } => ElementKind::Line { from: *from + offset, to: *to + offset },
            ElementKind::Rect { min, max } => ElementKind::Rect { min: *min + offset, max: *max + offset },
            ElementKind::Circle { center, radius } => ElementKind::Circle { center: *center + offset, radius: *radius },
            ElementKind::Image { asset, min, max } => ElementKind::Image { asset: asset.clone(), min: *min + offset, max: *max + offset },
            // A dimension's line moved across itself, its text or arc with the pointer.
            ElementKind::Dimension(dim) => {
                let mut kind = dim.kind.clone();
                match kind.place_mut() {
                    DimAt::Line(Orient::Vertical, o) => *o += offset.x,
                    DimAt::Line(_, o) => *o += offset.y,
                    DimAt::Point(at) => *at += offset,
                }
                ElementKind::Dimension(Dimension { kind, ..dim.clone() })
            }
            ElementKind::PartsTable(t) => ElementKind::PartsTable(PartsTable { at: t.at + offset, ..t.clone() }),
            // Around their view, each bubble moved by itself.
            ElementKind::Marks(m) => ElementKind::Marks(m.clone()),
            ElementKind::Occurrence(i) => {
                let mut i = i.clone();
                i.place.at += offset;
                ElementKind::Occurrence(i)
            }
        }
    }

    /// What its points place, or an occurrence, as it is once its container's axes are `t`'s, turned by
    /// `rotation`; any other, unchanged ([`Element::placed_by`]).
    fn placed_by(&self, t: DAffine2, rotation: f64) -> ElementKind {
        let mut out = self.clone();
        match &mut out {
            ElementKind::Circle { center, .. } => *center = t.transform_point2(*center),
            ElementKind::Line { from, to } => (*from, *to) = (t.transform_point2(*from), t.transform_point2(*to)),
            ElementKind::Occurrence(i) => {
                i.place.at = t.transform_point2(i.place.at);
                i.place.rotation += rotation;
            }
            _ => {}
        }
        out
    }
}

impl ViewKind {
    /// It dragged by `offset` on its sheet: a base view anywhere, a projected one along its side
    /// only (it stays aligned).
    pub fn dragged(&self, offset: DVec2) -> ViewKind {
        match self {
            ViewKind::Base { subject, look, scale, at } => {
                ViewKind::Base { subject: subject.clone(), look: look.clone(), scale: *scale, at: *at + offset }
            }
            ViewKind::Projected { base, side, distance } => {
                ViewKind::Projected { base: *base, side: *side, distance: (distance + offset.dot(side.dir())).max(0.0) }
            }
        }
    }
}
