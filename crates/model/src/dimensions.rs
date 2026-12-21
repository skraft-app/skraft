//! A drawing's dimensions (docs/ui/drawing.md#dimensions, decision 0048): measured on the
//! model through a view, hooked on a part's vertices, edges and turned faces (their
//! silhouettes) — by the names of the faces
//! around them when the part's shape has names (a single body: its recipe's, a node's map;
//! several: the map the kernel gave with the shape), else by the point picked, in the part's
//! axes; one gone is an orphan.

use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};
use skraft_kernel::names::{FaceMap, FaceTag};
use skraft_kernel::topo::{ChamferSize, EdgeShape, Turned};

use crate::{Document, Id, Part, PlacedPart, Subject};

/// A dimension's text height when the drawing gives none (paper millimetres).
pub const DIM_TEXT_MM: f64 = 3.5;

/// The text heights a dimension or the drawing may take (paper millimetres).
pub const DIM_TEXT_RANGE: std::ops::RangeInclusive<f64> = 0.5..=50.0;

/// A dimension on a sheet, measuring through view `view`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dimension {
    pub view: Id,
    pub kind: DimKind,
    /// Its text height (paper millimetres); none: the drawing's (`Drawing::dim_text`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<f64>,
    /// Where a linear one's text goes along its line; automatic: between its arrows when it
    /// fits there, else after them.
    #[serde(default, skip_serializing_if = "DimPlace::is_auto")]
    pub place: DimPlace,
    /// Which way a linear one's arrows point; automatic: inside when they fit there.
    #[serde(default, skip_serializing_if = "DimArrows::is_auto")]
    pub arrows: DimArrows,
}

impl Dimension {
    /// A dimension of its drawing's text, its text and arrows placed automatically.
    pub fn new(view: Id, kind: DimKind) -> Dimension {
        Dimension { view, kind, text: None, place: DimPlace::Auto, arrows: DimArrows::Auto }
    }
}

/// Where a linear dimension's text goes along its line, in the text's reading direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DimPlace {
    #[default]
    Auto,
    /// Before its line, on the line extended.
    Before,
    Middle,
    /// After its line, on the line extended.
    After,
}

impl DimPlace {
    pub fn is_auto(&self) -> bool {
        *self == DimPlace::Auto
    }
}

/// Which way a linear dimension's arrows point: inside its extension lines, or outside them
/// pointing in, the line extended past them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DimArrows {
    #[default]
    Auto,
    Inside,
    Outside,
}

impl DimArrows {
    pub fn is_auto(&self) -> bool {
        *self == DimArrows::Auto
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DimKind {
    /// The distance between two points, along the sheet's x (horizontal), y (vertical), an
    /// axis of the view's subject (x, y, z: in an oblique view) or between them (aligned: as
    /// the view shows them, their true distance in an oblique view); its line `offset`
    /// millimetres of paper off the points (on the side of its line's normal turned left) —
    /// in an oblique view along `across`, when it has one: the direction its extension lines
    /// take in the subject's axes, square to what it measures (one of the subject's axes, or
    /// its part square to it), as a drawing in axonometry has them. A `diameter` one, between
    /// a cylinder's two silhouettes, reads « Ø 24 ».
    Linear {
        a: Anchor,
        b: Anchor,
        orient: Orient,
        offset: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        across: Option<DVec3>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        diameter: bool,
    },
    /// A circular edge's radius (or diameter), its text at `at` millimetres of paper from the
    /// circle's centre on the sheet; or, on a straight edge along a cylinder (a round seen
    /// across its axis), that cylinder's, its text `at` from the edge's point picked.
    Radius { edge: Anchor, diameter: bool, at: DVec2 },
    /// The size of the chamfer an edge bounds (« 5 × 45° »), its text at `at` millimetres of
    /// paper from the edge's point picked, at the end of a leader.
    Chamfer { edge: Anchor, at: DVec2 },
    /// The angle between two straight edges as the view shows them, its arc through the point
    /// `at` millimetres of paper from where they meet (which sector, how far).
    Angle { a: Anchor, b: Anchor, at: DVec2 },
}

/// Along what a linear dimension measures: the sheet's axes in a view looking along an axis
/// of its subject, the subject's axes in an oblique one (an iso view: docs/ui/drawing.md#dimensions).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Orient {
    Horizontal,
    Vertical,
    Aligned,
    X,
    Y,
    Z,
}

impl Orient {
    /// The subject's axis it measures along (x, y, z).
    pub fn axis(self) -> Option<DVec3> {
        match self {
            Orient::X => Some(DVec3::X),
            Orient::Y => Some(DVec3::Y),
            Orient::Z => Some(DVec3::Z),
            _ => None,
        }
    }
}

/// What an anchor points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Entity {
    Vertex,
    Edge,
    /// A turned face (a cylinder, a cone): its silhouette nearest the point picked, as the
    /// view sees it.
    Face,
    /// A circle's or a regular polygon's centre (`Solid::centres`).
    Centre,
}

/// A vertex, an edge, a turned face or a centre of a part placed in a view's subject.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Anchor {
    /// The part placed: its occurrences from the subject down (`PlacedPart::path`'s chain).
    pub path: Vec<Id>,
    /// Its part (component).
    pub part: Id,
    pub entity: Entity,
    /// The names of the faces around it (each face's tags), when the part's shape has them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub names: Vec<Vec<FaceTag>>,
    /// The point picked (the vertex, a point of the edge or of the silhouette, the centre), in
    /// the part's axes.
    pub at: DVec3,
}

/// An anchor found again, in the view's subject's axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Found {
    Point(DVec3),
    Edge(EdgeShape),
    /// A turned face, and the point picked on its silhouette.
    Silhouette {
        face: Turned,
        near: DVec3,
    },
}

impl Found {
    /// A point of it: the vertex, an edge's middle (a circle's centre), the point picked on a
    /// silhouette.
    pub fn point(&self) -> DVec3 {
        match *self {
            Found::Point(p) => p,
            Found::Silhouette { near, .. } => near,
            Found::Edge(EdgeShape::Circle { centre, .. }) => centre,
            Found::Edge(e) => {
                let (a, b) = e.ends();
                (a + b) / 2.0
            }
        }
    }
}

impl Found {
    /// The straight line it is seen as along `forward`: a straight edge, the silhouette
    /// nearest the point picked (none seen end on).
    pub fn line(&self, forward: DVec3) -> Option<(DVec3, DVec3)> {
        match *self {
            Found::Edge(EdgeShape::Line { a, b }) => Some((a, b)),
            Found::Silhouette { face, near } => nearest_line(face.silhouettes(forward), near),
            _ => None,
        }
    }
}

/// Of `lines`, the one whose line passes nearest `p`.
fn nearest_line(lines: Vec<(DVec3, DVec3)>, p: DVec3) -> Option<(DVec3, DVec3)> {
    let off = |(a, b): &(DVec3, DVec3)| (p - *a).cross((*b - *a).normalize_or_zero()).length();
    lines.into_iter().min_by(|x, y| off(x).total_cmp(&off(y)))
}

/// A placed part's chain of occurrences.
fn chain(p: &PlacedPart) -> Vec<Id> {
    p.path.chain().collect()
}

/// The names of `part`'s faces by record index, when its shape has them ([`Part::face_names`]).
pub fn part_names(part: &Part) -> Option<FaceMap> {
    part.face_names()
}

/// Do the faces `cand` (each its tags) carry every face of `names` (one tag of each, at least)?
fn carries(names: &[Vec<FaceTag>], cand: &[Vec<FaceTag>]) -> bool {
    names.iter().all(|n| cand.iter().any(|c| c.iter().any(|t| n.iter().any(|x| same_face(x, t)))))
}

/// Are two tags one face, a node wrapped around its body since (or taken off): the same name,
/// one's path of bodies ending with the other's — a body's id is unique in its part.
fn same_face(a: &FaceTag, b: &FaceTag) -> bool {
    a.face == b.face && (a.path.ends_with(&b.path) || b.path.ends_with(&a.path))
}

impl Document {
    /// An anchor on vertex, edge, face or centre `index` (`entity` saying which; a centre's of
    /// `Solid::centres`) of `placed`'s part,
    /// `at` (in the part's axes) the point picked.
    pub fn anchor(&self, placed: &PlacedPart, entity: Entity, index: u32, at: DVec3) -> Option<Anchor> {
        let part = self.part(placed.part).ok()?;
        let shape = part.shape();
        let faces = match entity {
            Entity::Vertex => shape.vertex_faces(index),
            Entity::Edge => shape.edge_faces(index),
            Entity::Face => vec![index],
            Entity::Centre => shape.centre_faces(shape.centres().get(index as usize)?),
        };
        let names = part_names(part).map_or_else(Vec::new, |map| faces.iter().filter_map(|f| map.get(*f as usize).cloned()).collect());
        Some(Anchor { path: chain(placed), part: placed.part, entity, names, at })
    }

    /// Anchor `a` found again in `subject` as the model is now (its subject's axes): the vertex
    /// or edge of its names nearest its point, else (no names) the nearest of its kind within
    /// a hundredth of the part's size; none: an orphan.
    pub fn find(&self, subject: &Subject, a: &Anchor) -> Option<Found> {
        let (t, part, index) = self.locate(subject, a)?;
        let shape = part.shape();
        Some(match a.entity {
            Entity::Vertex => Found::Point(t.transform_point3(*shape.vertex_points().get(index as usize)?)),
            Entity::Edge => Found::Edge(placed_shape(shape.edge_shape(index)?, &t)),
            Entity::Face => Found::Silhouette { face: shape.face_turned(index)?.placed(&t), near: t.transform_point3(a.at) },
            Entity::Centre => Found::Point(t.transform_point3(shape.centres().get(index as usize)?.point)),
        })
    }

    /// Face anchor `a`'s other silhouette seen along `forward` (the subject's axes): the anchor
    /// of a diameter's other side.
    pub fn silhouette_across(&self, subject: &Subject, a: &Anchor, forward: DVec3) -> Option<Anchor> {
        let (t, part, index) = self.locate(subject, a).filter(|_| a.entity == Entity::Face)?;
        let local = t.inverse().transform_vector3(forward);
        let lines = part.shape().face_turned(index)?.silhouettes(local);
        let mine = nearest_line(lines.clone(), a.at)?;
        let (p, q) = lines.into_iter().find(|l| *l != mine)?;
        // Level with the point picked along the axis.
        let d = (q - p).normalize_or_zero();
        Some(Anchor { at: p + d * (a.at - p).dot(d), ..a.clone() })
    }

    /// The radius of the cylinder beside edge anchor `a`'s straight edge, its axis along it (a
    /// round's tangent line), and the edge's point nearest the one picked (the subject's axes).
    pub fn find_cylinder(&self, subject: &Subject, a: &Anchor) -> Option<(f64, DVec3)> {
        let (t, part, index) = self.locate(subject, a).filter(|_| a.entity == Entity::Edge)?;
        let shape = part.shape();
        let radius = shape.edge_cylinder(index)?;
        Some((radius, t.transform_point3(foot(&shape.edge_shape(index)?, a.at))))
    }

    /// The size of the chamfer edge anchor `a` bounds, and the edge's point nearest the one
    /// picked (the subject's axes).
    pub fn find_chamfer(&self, subject: &Subject, a: &Anchor) -> Option<(ChamferSize, DVec3)> {
        let (t, part, index) = self.locate(subject, a).filter(|_| a.entity == Entity::Edge)?;
        let shape = part.shape();
        let size = shape.edge_chamfer(index)?;
        Some((size, t.transform_point3(foot(&shape.edge_shape(index)?, a.at))))
    }

    /// Where anchor `a` is in `subject`: its part's placement, its part, its vertex, edge, face
    /// or centre.
    fn locate(&self, subject: &Subject, a: &Anchor) -> Option<(glam::DAffine3, &Part, u32)> {
        let placed = self.subject_parts(subject).into_iter().find(|p| p.part == a.part && chain(p) == a.path)?;
        let part = self.part(a.part).ok()?;
        let shape = part.shape();
        let points = shape.vertex_points();
        let (lo, hi) = points.iter().fold((DVec3::MAX, DVec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
        let tolerance = 0.1 + 0.01 * (hi - lo).length().max(0.0);
        let map = if a.names.is_empty() { None } else { part_names(part) };
        let names_of = |faces: &[u32]| map.as_ref().map(|m| faces.iter().filter_map(|f| m.get(*f as usize).cloned()).collect::<Vec<_>>());
        let t = placed.transform;
        match a.entity {
            Entity::Vertex => {
                let best = (0..points.len() as u32)
                    .filter(|&v| match names_of(&shape.vertex_faces(v)) {
                        Some(cand) => carries(&a.names, &cand),
                        None => true,
                    })
                    .map(|v| (v, points[v as usize].distance(a.at)))
                    .min_by(|x, y| x.1.total_cmp(&y.1))?;
                (map.is_some() || best.1 <= tolerance).then_some((t, part, best.0))
            }
            Entity::Edge => {
                let near = |s: &EdgeShape| match *s {
                    EdgeShape::Circle { centre, normal, radius, .. } => {
                        let d = a.at - centre;
                        let along = d.dot(normal);
                        ((d - normal * along).length() - radius).hypot(along)
                    }
                    EdgeShape::Line { a: p, b: q } | EdgeShape::Other { a: p, b: q } => {
                        let ab = q - p;
                        let k = ((a.at - p).dot(ab) / ab.length_squared().max(1e-300)).clamp(0.0, 1.0);
                        (p + ab * k).distance(a.at)
                    }
                };
                let best = (0..shape.edge_count() as u32)
                    .filter(|&e| match names_of(&shape.edge_faces(e)) {
                        Some(cand) => carries(&a.names, &cand),
                        None => true,
                    })
                    .filter_map(|e| shape.edge_shape(e).map(|s| (near(&s), e)))
                    .min_by(|x, y| x.0.total_cmp(&y.0))?;
                (map.is_some() || best.0 <= tolerance).then_some((t, part, best.1))
            }
            Entity::Face => {
                // How far the point is off the face's surface.
                let near = |f: &Turned| {
                    let d = a.at - f.origin;
                    let v = d.dot(f.axis);
                    ((d - f.axis * v).length() - (f.radius + v * f.slope)).abs()
                };
                let best = (0..shape.face_count() as u32)
                    .filter(|&f| match names_of(&[f]) {
                        Some(cand) => carries(&a.names, &cand),
                        None => true,
                    })
                    .filter_map(|f| shape.face_turned(f).map(|t| (near(&t), f)))
                    .min_by(|x, y| x.0.total_cmp(&y.0))?;
                (map.is_some() || best.0 <= tolerance).then_some((t, part, best.1))
            }
            Entity::Centre => {
                let best = shape
                    .centres()
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| match names_of(&shape.centre_faces(c)) {
                        Some(cand) => carries(&a.names, &cand),
                        None => true,
                    })
                    .map(|(i, c)| (c.point.distance(a.at), i as u32))
                    .min_by(|x, y| x.0.total_cmp(&y.0))?;
                (map.is_some() || best.0 <= tolerance).then_some((t, part, best.1))
            }
        }
    }
}

/// The point of a straight edge nearest `p` (another edge's: its start).
fn foot(s: &EdgeShape, p: DVec3) -> DVec3 {
    match *s {
        EdgeShape::Line { a, b } => {
            let ab = b - a;
            a + ab * ((p - a).dot(ab) / ab.length_squared().max(1e-300)).clamp(0.0, 1.0)
        }
        other => other.ends().0,
    }
}

/// An edge's shape placed by `t` (rigid, or a mirror).
fn placed_shape(s: EdgeShape, t: &glam::DAffine3) -> EdgeShape {
    let p = |v: DVec3| t.transform_point3(v);
    match s {
        EdgeShape::Line { a, b } => EdgeShape::Line { a: p(a), b: p(b) },
        EdgeShape::Other { a, b } => EdgeShape::Other { a: p(a), b: p(b) },
        EdgeShape::Circle { centre, normal, radius, a, b } => {
            EdgeShape::Circle { centre: p(centre), normal: t.transform_vector3(normal).normalize_or_zero(), radius, a: p(a), b: p(b) }
        }
    }
}
