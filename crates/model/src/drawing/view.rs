//! A view of the model on a sheet (docs/ui/drawing.md#views): what it shows, from where, in
//! what style, and the axes it looks along.

use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};
use skraft_i18n::t;

use super::is_default;
use crate::{EntityPath, Id, StdDim, TangentEdges};

/// A view of the model on a sheet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct View {
    pub name: String,
    pub kind: ViewKind,
    #[serde(default, skip_serializing_if = "is_default")]
    pub style: ViewStyle,
    /// A base view's frame when it does not show its whole subject (decision 0052).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<Crop>,
    /// Its picture on a clear ground, what lies under it showing through; else on the paper's
    /// white, hiding it (docs/ui/drawing.md#rendered-views).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub transparent: bool,
    /// How its tangent joins are drawn: as the other edges, thin, or not at all; hidden ones
    /// only as the other edges (docs/ui/drawing.md#tangent-edges).
    #[serde(default, skip_serializing_if = "is_default")]
    pub tangent_edges: TangentEdges,
    /// The axes of its round holes drawn: a cross on one seen from its end, a line along one seen
    /// from its side where the hidden lines are drawn (docs/ui/drawing.md#center-lines).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub centre_lines: bool,
    /// How far apart a base view moves its parts along its subject's axes, those projected from it taking it
    /// ([`super::Shown`], docs/ui/drawing.md#exploded-views).
    #[serde(default, skip_serializing_if = "is_default")]
    pub explode: DVec3,
    /// What an automatic frame leaves around what it shows (paper millimetres,
    /// docs/ui/drawing.md#adjusting-a-view); a `crop` has none.
    #[serde(default, skip_serializing_if = "is_default")]
    pub margin: f64,
    /// The width of the line drawn on its frame, if any (paper millimetres,
    /// docs/ui/drawing.md#view-borders).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border: Option<f64>,
    /// An automatic frame's size when the view was put at its place: the model changed, the frame
    /// has another and the view moves to keep the point it is anchored by in place
    /// (docs/ui/drawing.md#the-point-an-element-is-held-by). None: not taken yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<DVec2>,
}

impl View {
    /// What others align with of its frame `lo`–`hi`: the frame where it shows (its border) or is
    /// held (set by hand, or in perspective); else what it surrounds, without its margin, which
    /// nothing on paper shows.
    pub fn aligned(&self, (lo, hi): (DVec2, DVec2)) -> (DVec2, DVec2) {
        let margin = if self.border.is_none() && self.crop.is_none() { self.margin } else { 0.0 };
        (lo + margin, hi - margin)
    }
}

/// The margin of a new view's frame (paper millimetres).
pub const VIEW_MARGIN: f64 = 2.0;

/// A view's frame on the paper, in millimetres from the point of the sheet its subject hangs on
/// (`ViewKind::Base::at`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Crop {
    pub lo: DVec2,
    pub hi: DVec2,
}

impl Crop {
    pub fn size(self) -> DVec2 {
        self.hi - self.lo
    }

    pub fn middle(self) -> DVec2 {
        (self.lo + self.hi) / 2.0
    }

    /// It with `margin` more on each side.
    pub fn grown(self, margin: f64) -> Crop {
        Crop { lo: self.lo - margin, hi: self.hi + margin }
    }

    /// The same part of the subject at `k` times the scale.
    pub fn scaled(self, k: f64) -> Crop {
        Crop { lo: self.lo * k, hi: self.hi * k }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViewKind {
    /// A view of its own: what it shows, from where, at what scale; the centre of the
    /// subject's box seen there is drawn at `at`.
    Base { subject: Subject, look: Look, scale: f64, at: DVec2 },
    /// A view of a base view's subject, at its scale, seen from the side `side` says and
    /// aligned with it, `distance` from it (between their centres) on the sheet.
    Projected { base: Id, side: Side, distance: f64 },
}

/// What a view shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Subject {
    /// The whole model.
    Model,
    /// A component in its own axes.
    Component(Id),
    /// These occurrences, where they stand in the model.
    Occurrences(Vec<EntityPath>),
    /// The parts any of these picks of the parts list gathers, under one of these occurrences
    /// (none: in the whole model), where they stand, as the model is now.
    Groups { groups: Vec<GroupPick>, within: Vec<EntityPath> },
}

/// What a view takes of a group of the parts list: the whole of it, or one component's parts.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupPick {
    pub group: PartsGroup,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<Id>,
}

impl GroupPick {
    /// All of `group`.
    pub fn whole(group: PartsGroup) -> Self {
        GroupPick { group, component: None }
    }
}

impl From<PartsGroup> for Subject {
    /// The whole of a group, in the whole model.
    fn from(group: PartsGroup) -> Self {
        Subject::Groups { groups: vec![GroupPick::whole(group)], within: Vec::new() }
    }
}

/// A group of the parts list.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartsGroup {
    /// The parts of this material at this standard dimension.
    Material { material: Id, dim: StdDim },
    /// The parts without material.
    Bare,
    /// The components bought.
    Bought,
}

impl PartsGroup {
    /// Is it `other`, their dimensions `tolerance` near (mm)?
    pub fn is(&self, other: &PartsGroup, tolerance: f64) -> bool {
        match (self, other) {
            (PartsGroup::Material { material, dim }, PartsGroup::Material { material: m, dim: d }) => {
                material == m && d.close(dim, tolerance)
            }
            _ => self == other,
        }
    }
}

/// From where a base view looks.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Look {
    /// A standard direction of the model's axes (or the component's).
    Standard(Direction),
    /// Any direction, parallel or in perspective (the 3D camera's when the view was made).
    Camera { forward: DVec3, up: DVec3, perspective: Option<Perspective> },
}

impl Look {
    /// In parallel along an axis ([`Frame::is_straight`]).
    pub fn is_straight(&self) -> bool {
        let (frame, perspective) = self.frame();
        perspective.is_none() && frame.is_straight()
    }

    /// The axes it looks along, and its perspective if any.
    pub fn frame(&self) -> (Frame, Option<Perspective>) {
        match self {
            Look::Standard(d) => (Frame::of(*d), None),
            Look::Camera { forward, up, perspective } => (Frame::looking(*forward, *up), *perspective),
        }
    }
}

/// A perspective view's eye, its opening across its frame's height, and that frame on the paper
/// (millimetres): the subject's box means nothing with the eye inside the model (decision 0051).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Perspective {
    pub eye: DVec3,
    pub fov_y: f64,
    pub size: DVec2,
}

impl Perspective {
    /// Paper millimetres per unit of a direction's tangent off the axis: the lens's length on
    /// the paper, its opening across the frame's height.
    pub fn to_paper(&self) -> f64 {
        self.size.y / (2.0 * (self.fov_y / 2.0).tan())
    }

    /// The direction's tangents off the axis (across the frame's right and up) under the point
    /// `q` of the paper (millimetres from the frame's middle).
    pub fn tangent(&self, q: DVec2) -> DVec2 {
        q / self.to_paper()
    }

    /// The near plane of a picture whose subject's nearest point lies `from_eye` along the view,
    /// `depth` deep: short of it, never at the eye. What the sheet, the PDF and the view's
    /// framing clip by alike.
    pub fn near(from_eye: f64, depth: f64) -> f64 {
        (from_eye * 0.9).max(depth * 1e-3).max(1e-3)
    }
}

impl super::Drawing {
    /// Does a view stand projected right from view `id`?
    pub fn has_projected_views(&self, id: Id) -> bool {
        self.container_of(id).and_then(|c| self.elements_in(c)).is_some_and(|list| {
            list.iter()
                .any(|el| matches!(&el.kind, super::ElementKind::View(View { kind: ViewKind::Projected { base, .. }, .. }) if *base == id))
        })
    }
}

/// A standard direction, as the 3D view's standard views (Z up).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Front,
    Back,
    Left,
    Right,
    Top,
    Bottom,
    Iso,
}

impl Direction {
    /// Every direction, in the order they are offered.
    pub const ALL: [Direction; 7] =
        [Direction::Front, Direction::Back, Direction::Left, Direction::Right, Direction::Top, Direction::Bottom, Direction::Iso];

    /// Its name.
    pub fn label(self) -> String {
        match self {
            Direction::Front => t!("drawing.direction.front"),
            Direction::Back => t!("drawing.direction.back"),
            Direction::Left => t!("drawing.direction.left"),
            Direction::Right => t!("drawing.direction.right"),
            Direction::Top => t!("drawing.direction.top"),
            Direction::Bottom => t!("drawing.direction.bottom"),
            Direction::Iso => t!("drawing.direction.iso"),
        }
    }
}

/// The side of its base a projected view goes to, on the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Left,
    Right,
    Above,
    Below,
}

/// Where projected views go: first-angle (European: the view from the left goes right) or
/// third-angle (American: the view from the left goes left).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Projection {
    #[default]
    FirstAngle,
    ThirdAngle,
}

/// How a view is drawn (decision 0048).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViewStyle {
    /// The visible and hidden edges, as vectors.
    #[default]
    Lines,
    /// The visible edges alone, as vectors: the parts hide what lies behind them.
    VisibleLines,
    /// An image of the 3D renderer.
    Rendered,
    /// The image with the lines over it.
    Hybrid,
}

impl ViewStyle {
    /// Every style, in the order they are offered.
    pub const ALL: [ViewStyle; 4] = [ViewStyle::Lines, ViewStyle::VisibleLines, ViewStyle::Rendered, ViewStyle::Hybrid];

    /// Its parts drawn as a picture of the 3D renderer.
    pub fn picture(self) -> bool {
        matches!(self, ViewStyle::Rendered | ViewStyle::Hybrid)
    }

    /// Its edges drawn as lines.
    pub fn lines(self) -> bool {
        self != ViewStyle::Rendered
    }

    /// Its hidden edges drawn too, thin and dashed.
    pub fn hidden_lines(self) -> bool {
        self == ViewStyle::Lines
    }
}

/// The axes a view looks along, in its subject's axes: `forward` from the eye into the scene,
/// `up` and `right` the sheet's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub right: DVec3,
    pub up: DVec3,
    pub forward: DVec3,
}

impl Frame {
    /// The frame looking along `forward`, `up` as near up as it can be.
    pub fn looking(forward: DVec3, up: DVec3) -> Frame {
        let forward = forward.normalize();
        let right = forward.cross(up).try_normalize().unwrap_or_else(|| forward.any_orthonormal_vector());
        Frame { right, up: right.cross(forward), forward }
    }

    pub fn of(direction: Direction) -> Frame {
        let f = match direction {
            Direction::Front => DVec3::Y,
            Direction::Back => -DVec3::Y,
            Direction::Left => DVec3::X,
            Direction::Right => -DVec3::X,
            Direction::Top => -DVec3::Z,
            Direction::Bottom => DVec3::Z,
            Direction::Iso => DVec3::new(-1.0, 1.0, -1.0),
        };
        let up = match direction {
            Direction::Top => DVec3::Y,
            Direction::Bottom => -DVec3::Y,
            _ => DVec3::Z,
        };
        Frame::looking(f, up)
    }

    /// Does it look along an axis, upright on another: may a view be projected from it?
    pub fn is_straight(&self) -> bool {
        [self.forward, self.up].iter().all(|v| v.abs().max_element() > 1.0 - 1e-9)
    }

    /// The frame of the view projected from this one to `side`.
    pub fn projected(self, side: Side, projection: Projection) -> Frame {
        // Third-angle: the view placed right looks from the right; first-angle from the left.
        let s = match projection {
            Projection::ThirdAngle => 1.0,
            Projection::FirstAngle => -1.0,
        };
        // A view seen from a direction is the same drawing either way, only placed elsewhere:
        // third-angle turns the base view's near side to it, first-angle its far side.
        let (forward, up) = match side {
            Side::Right => (-self.right * s, self.up),
            Side::Left => (self.right * s, self.up),
            Side::Above => (-self.up * s, self.forward * s),
            Side::Below => (self.up * s, -self.forward * s),
        };
        Frame::looking(forward, up)
    }

    /// It looks along none of its subject's axes (an iso view): a length on the sheet is not
    /// the model's, its linear dimensions go along the subject's axes.
    pub fn oblique(&self) -> bool {
        self.forward.abs().max_element() < 1.0 - 1e-9
    }

    /// A point seen in this frame: sheet x, y (model units) and depth.
    pub fn project(&self, p: DVec3) -> DVec3 {
        DVec3::new(p.dot(self.right), p.dot(self.up), p.dot(self.forward))
    }
}

impl Side {
    /// Its direction on the sheet.
    pub fn dir(self) -> DVec2 {
        match self {
            Side::Left => -DVec2::X,
            Side::Right => DVec2::X,
            Side::Above => DVec2::Y,
            Side::Below => -DVec2::Y,
        }
    }
}
