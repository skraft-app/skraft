//! Components (docs/model/data-model.md): what they are, where they come from, how they stretch,
//! and the guides they hold.

use glam::{DAffine3, DVec3};
use serde::{Deserialize, Serialize};

use crate::props::Props;

use super::{Assembly, Id, Part};

/// A shared, named definition: a part or an assembly (docs/model/data-model.md).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Component {
    pub id: Id,
    pub name: String,
    /// Named by the user (else its name is automatic, docs/model/bodies.md#automatic-names). Named
    /// or not, a component stays when unused, in the library's « Inutilisés », until purged
    /// (docs/ui/components-library.md).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub named: bool,
    pub kind: ComponentKind,
    /// Construction guides, in the component's axes (docs/tools/tape-measure.md).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guides: Vec<Guide>,
    /// How it is stretched: its cutters and locked axes (docs/tools/stretch.md).
    #[serde(default, skip_serializing_if = "Behavior::is_default")]
    pub behavior: Behavior,
    /// Its typed properties (docs/model/properties.md).
    #[serde(default, skip_serializing_if = "Props::is_empty")]
    pub props: Props,
    /// Where it comes from: made, bought or there already (docs/ui/parts-list.md#rows).
    #[serde(default, skip_serializing_if = "Source::is_made")]
    pub source: Source,
}

/// Where a component comes from
/// (docs/decisions/0057-materials-on-the-definition-typed-sources.md): what the parts list
/// counts of it. The model itself has none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// Made in the workshop: a part is a row of the parts list, an assembly is gone through.
    #[default]
    Made,
    /// Bought (hardware, an appliance): one row, part or assembly, not gone through.
    Bought,
    /// There already (a wall, a fridge), drawn to work around it: no row, not gone through.
    Existing,
}

impl Source {
    pub const ALL: [Source; 3] = [Source::Made, Source::Bought, Source::Existing];

    pub fn is_made(&self) -> bool {
        *self == Source::Made
    }
}

/// How a component behaves when stretched (docs/tools/stretch.md, after SketchUp's
/// `Behavior`): the axes it never stretches along, and where its cutters stand. Both follow
/// the component: its copies keep them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Behavior {
    /// The axes (its own) it never stretches along.
    #[serde(default, skip_serializing_if = "StretchMask::is_empty")]
    pub no_stretch: StretchMask,
    /// The cutters along each of its axes, as increasing ratios of its box in ]0, 1[; none:
    /// one in the middle. A locked axis has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cutters: Option<[Vec<f64>; 3]>,
}

impl Behavior {
    pub fn is_default(&self) -> bool {
        *self == Behavior::default()
    }

    /// A known mask, and cutters finite, inside ]0, 1[ and increasing.
    pub fn is_valid(&self) -> bool {
        let increasing = |r: &Vec<f64>| r.iter().all(|x| x.is_finite() && *x > 0.0 && *x < 1.0) && r.windows(2).all(|w| w[0] < w[1]);
        self.no_stretch.0 <= StretchMask::ALL && self.cutters.as_ref().is_none_or(|c| c.iter().all(increasing))
    }

    /// The same, the cutters of its locked axes dropped (the mask is the one truth).
    pub fn normalized(mut self) -> Behavior {
        if let Some(c) = &mut self.cutters {
            for (k, r) in c.iter_mut().enumerate() {
                if self.no_stretch.locks(k) {
                    r.clear();
                }
            }
        }
        self
    }
}

/// The axes a component never stretches along, in its own axes: SketchUp's `no_scale_mask`
/// bits — X 1, Y 2, Z 4; the planes' and the uniform scale's (8 to 64) kept, unused (there is
/// no scaling: stretching is ours).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct StretchMask(pub u8);

impl StretchMask {
    /// Every bit SketchUp knows.
    pub const ALL: u8 = 0b111_1111;

    pub fn is_empty(&self) -> bool {
        self.0 & 0b111 == 0
    }

    /// Is the axis `k` (0 X, 1 Y, 2 Z) locked?
    pub fn locks(self, k: usize) -> bool {
        k < 3 && self.0 & (1 << k) != 0
    }

    /// The same, the axis `k` locked or not.
    pub fn with(self, k: usize, locked: bool) -> StretchMask {
        if locked { StretchMask(self.0 | (1 << k)) } else { StretchMask(self.0 & !(1 << k)) }
    }

    /// Does it lock a stretch along `axis` (unit, in the component's axes)? As soon as the
    /// axis has a component along a locked one.
    pub fn locks_along(self, axis: DVec3) -> bool {
        (0..3).any(|k| self.locks(k) && axis[k].abs() > 1e-9)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentKind {
    Part(Part),
    Assembly(Assembly),
}

impl Component {
    pub fn as_part(&self) -> Option<&Part> {
        match &self.kind {
            ComponentKind::Part(p) => Some(p),
            ComponentKind::Assembly(_) => None,
        }
    }

    pub fn as_assembly(&self) -> Option<&Assembly> {
        match &self.kind {
            ComponentKind::Assembly(a) => Some(a),
            ComponentKind::Part(_) => None,
        }
    }

    pub fn is_part(&self) -> bool {
        self.as_part().is_some()
    }

    pub fn guide(&self, id: Id) -> Option<&Guide> {
        self.guides.iter().find(|g| g.id == id)
    }
}

/// A construction guide of a component (docs/tools/tape-measure.md): drawn and inferred, never cut.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Guide {
    pub id: Id,
    pub shape: GuideShape,
    /// Its typed properties (docs/model/properties.md).
    #[serde(default, skip_serializing_if = "Props::is_empty")]
    pub props: Props,
}

impl Guide {
    /// A copy of it, `id`, its shape moved by `t`: its properties go along.
    pub fn moved(&self, id: Id, t: &DAffine3) -> Guide {
        Guide { id, shape: self.shape.transformed(t), props: self.props.clone() }
    }
}

/// A guide's geometry, in its component's axes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuideShape {
    /// The infinite line through `origin` along `dir` (unit).
    Line { origin: DVec3, dir: DVec3 },
    /// The whole circle of `radius` about `center`, in the plane of `normal` (unit).
    Circle { center: DVec3, normal: DVec3, radius: f64 },
}

impl GuideShape {
    /// The shape moved by the rigid `t`, its directions kept unit.
    pub fn transformed(&self, t: &DAffine3) -> GuideShape {
        match *self {
            GuideShape::Line { origin, dir } => {
                GuideShape::Line { origin: t.transform_point3(origin), dir: t.transform_vector3(dir).normalize_or_zero() }
            }
            GuideShape::Circle { center, normal, radius } => {
                GuideShape::Circle { center: t.transform_point3(center), normal: t.transform_vector3(normal).normalize_or_zero(), radius }
            }
        }
    }

    /// Finite values, unit directions, a positive radius.
    pub fn is_valid(&self) -> bool {
        let unit = |v: DVec3| v.is_finite() && (v.length() - 1.0).abs() < 1e-6;
        match *self {
            GuideShape::Line { origin, dir } => origin.is_finite() && unit(dir),
            GuideShape::Circle { center, normal, radius } => center.is_finite() && unit(normal) && radius.is_finite() && radius > 0.0,
        }
    }
}
