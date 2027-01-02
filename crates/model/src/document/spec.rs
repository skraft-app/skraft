//! What an item of the catalog is, by family then by type, each type with its own fields
//! (docs/decisions/0064-material-standards-and-parts-list-groups.md): a material's or a
//! covering's standards, allowances and direction, a coat's blend, a sequence's coats.

use serde::{Deserialize, Serialize};

use super::{Core, Family, Id, MaterialKind, Rates, Texture};

/// Allowances along a length and a width (mm): what is added to a part to cut it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Allowance2 {
    #[serde(default)]
    pub length: f64,
    #[serde(default)]
    pub width: f64,
}

impl Allowance2 {
    fn is_zero(&self) -> bool {
        *self == Allowance2::default()
    }

    fn is_valid(&self) -> bool {
        allowance(self.length) && allowance(self.width)
    }
}

/// Allowances along a length, a width and a thickness (mm).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Allowance3 {
    #[serde(default)]
    pub length: f64,
    #[serde(default)]
    pub width: f64,
    #[serde(default)]
    pub thickness: f64,
}

impl Allowance3 {
    pub(crate) fn is_zero(&self) -> bool {
        *self == Allowance3::default()
    }

    pub(crate) fn is_valid(&self) -> bool {
        self.to_array().into_iter().all(allowance)
    }

    /// Along the length, the width and the thickness.
    pub fn to_array(self) -> [f64; 3] {
        [self.length, self.width, self.thickness]
    }
}

impl From<[f64; 3]> for Allowance3 {
    fn from([length, width, thickness]: [f64; 3]) -> Self {
        Allowance3 { length, width, thickness }
    }
}

fn is_zero(x: &f64) -> bool {
    *x == 0.0
}

fn allowance(x: f64) -> bool {
    x.is_finite() && x >= 0.0
}

fn length(x: f64) -> bool {
    x.is_finite() && x > 0.0
}

/// `values` sorted, each once: lengths, or pairs (a format: length × width; a section:
/// width × thickness). False when one is not a length.
fn standards<const N: usize>(values: &mut Vec<[f64; N]>) -> bool {
    if !values.iter().flatten().all(|x| length(*x)) {
        return false;
    }
    values.sort_by(|a, b| a.iter().zip(b).map(|(x, y)| x.total_cmp(y)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
    values.dedup();
    true
}

fn lengths(values: &mut Vec<f64>) -> bool {
    let mut pairs: Vec<[f64; 1]> = values.iter().map(|x| [*x]).collect();
    let ok = standards(&mut pairs);
    *values = pairs.into_iter().map(|[x]| x).collect();
    ok
}

/// A material's type and what it holds (« Matériaux »).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MaterialSpec {
    /// Listed by the piece, without a stock to cut it from (« Générique »).
    Generic,
    /// A rough board (« Bois massif »): cut at the smallest standard thickness at least the
    /// part's plus its thickness allowance.
    Solid {
        /// Rough thicknesses (mm).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        thicknesses: Vec<f64>,
        #[serde(default, skip_serializing_if = "Allowance3::is_zero")]
        allowances: Allowance3,
        /// Its parts have a direction along their length (a grain).
        #[serde(default)]
        directed: bool,
    },
    /// A plate (« Panneau »): plywood, a steel sheet, an acrylic.
    Sheet {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        thicknesses: Vec<f64>,
        /// Its formats, length × width (mm).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        formats: Vec<[f64; 2]>,
        #[serde(default, skip_serializing_if = "Allowance2::is_zero")]
        allowances: Allowance2,
        #[serde(default)]
        directed: bool,
    },
    /// A bar (« Profilé »): timber, a tube, an extrusion.
    Profile {
        /// Its sections, width × thickness (mm).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        sections: Vec<[f64; 2]>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        lengths: Vec<f64>,
        /// Along the length (mm).
        #[serde(default, skip_serializing_if = "is_zero")]
        allowance: f64,
    },
}

/// A covering's type and what it holds (« Revêtements »).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CoveringSpec {
    /// A laminate, a fabric, a leather (« Générique »).
    Generic,
    /// A veneer (« Placage »): a sheet of one thickness.
    Veneer {
        /// Its one thickness (mm; 0: not given).
        #[serde(default, skip_serializing_if = "is_zero")]
        thickness: f64,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        formats: Vec<[f64; 2]>,
        #[serde(default, skip_serializing_if = "Allowance2::is_zero")]
        allowances: Allowance2,
        #[serde(default)]
        directed: bool,
    },
    /// An edge banding (« Chant »): a bar of one thickness.
    Edge {
        #[serde(default, skip_serializing_if = "is_zero")]
        thickness: f64,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        widths: Vec<f64>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        lengths: Vec<f64>,
        #[serde(default, skip_serializing_if = "Allowance2::is_zero")]
        allowances: Allowance2,
    },
}

/// How a coat lays its colour over what is under it (docs/decisions/0057-materials-on-the-definition-typed-sources.md).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlendMode {
    /// Laid over it, its intensity its opacity (« Couvrant »): a paint.
    #[default]
    Cover,
    /// Multiplying it, its intensity its strength (« Teintant »): a stain, a tinted varnish.
    Tint,
}

impl BlendMode {
    fn is_cover(&self) -> bool {
        *self == BlendMode::Cover
    }
}

fn is_full(x: &f32) -> bool {
    *x == 1.0
}

fn full() -> f32 {
    1.0
}

/// A finish's type and what it holds (« Finitions »): never a texture.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FinishSpec {
    /// A colour of its own (« Couche »).
    Coat {
        #[serde(default, skip_serializing_if = "BlendMode::is_cover")]
        blend: BlendMode,
        /// Its opacity, or its strength when it tints, from 0 to 1.
        #[serde(default = "full", skip_serializing_if = "is_full")]
        intensity: f32,
    },
    /// Coats of the catalog, from the bottom up, referred to (« Séquence »; a coat may come
    /// twice).
    Sequence {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        coats: Vec<Id>,
    },
}

/// An item by family, then by type: a material's or a covering's texture and its prices and
/// densities beside its type (kept when its type changes, its keys its standards), a finish
/// without them.
#[derive(Clone, Debug, PartialEq)]
pub enum Spec {
    /// `core`: what a sheet or solid wood shows where it is cut ([`MaterialKind::has_core`]).
    Material {
        texture: Option<Texture>,
        core: Option<Core>,
        kind: MaterialSpec,
        rates: Rates,
    },
    Covering {
        texture: Option<Texture>,
        kind: CoveringSpec,
        rates: Rates,
    },
    Finish(FinishSpec),
}

/// What an item's type holds, its texture aside: what an operation gives a new item or sets
/// on one ([`crate::Operation::AddMaterial`], [`crate::Operation::SetMaterialSpec`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeSpec {
    Material(MaterialSpec),
    Covering(CoveringSpec),
    Finish(FinishSpec),
}

impl TypeSpec {
    /// `kind`'s, empty: no standards, no allowances; a direction for solid wood and veneers
    /// (OpenCutList's), a coat covering fully.
    pub fn of_kind(kind: MaterialKind) -> TypeSpec {
        match kind {
            MaterialKind::Generic => TypeSpec::Material(MaterialSpec::Generic),
            MaterialKind::Solid => {
                TypeSpec::Material(MaterialSpec::Solid { thicknesses: Vec::new(), allowances: Allowance3::default(), directed: true })
            }
            MaterialKind::Sheet => TypeSpec::Material(MaterialSpec::Sheet {
                thicknesses: Vec::new(),
                formats: Vec::new(),
                allowances: Allowance2::default(),
                directed: false,
            }),
            MaterialKind::Profile => {
                TypeSpec::Material(MaterialSpec::Profile { sections: Vec::new(), lengths: Vec::new(), allowance: 0.0 })
            }
            MaterialKind::GenericCovering => TypeSpec::Covering(CoveringSpec::Generic),
            MaterialKind::Veneer => TypeSpec::Covering(CoveringSpec::Veneer {
                thickness: 0.0,
                formats: Vec::new(),
                allowances: Allowance2::default(),
                directed: true,
            }),
            MaterialKind::Edge => TypeSpec::Covering(CoveringSpec::Edge {
                thickness: 0.0,
                widths: Vec::new(),
                lengths: Vec::new(),
                allowances: Allowance2::default(),
            }),
            MaterialKind::Coat => TypeSpec::Finish(FinishSpec::Coat { blend: BlendMode::Cover, intensity: 1.0 }),
            MaterialKind::Sequence => TypeSpec::Finish(FinishSpec::Sequence { coats: Vec::new() }),
        }
    }

    /// OpenCutList's workshop defaults for `kind` (its `materials_material_attributes`), in
    /// millimetres or, `imperial`, in inches and feet: the user's defaults until they set their
    /// own (docs/decisions/0064-material-standards-and-parts-list-groups.md). A finish's: empty.
    pub fn workshop(kind: MaterialKind, imperial: bool) -> TypeSpec {
        const IN: f64 = 25.4;
        let mm = |v: &[f64]| v.to_vec();
        let inch = |v: &[f64]| v.iter().map(|x| x * IN).collect::<Vec<f64>>();
        let pairs_in = |v: &[[f64; 2]]| v.iter().map(|[a, b]| [a * IN, b * IN]).collect::<Vec<[f64; 2]>>();
        match (kind, imperial) {
            (MaterialKind::Solid, false) => TypeSpec::Material(MaterialSpec::Solid {
                thicknesses: mm(&[18.0, 27.0, 35.0, 45.0, 64.0, 80.0, 100.0]),
                allowances: Allowance3 { length: 50.0, width: 5.0, thickness: 5.0 },
                directed: true,
            }),
            (MaterialKind::Solid, true) => TypeSpec::Material(MaterialSpec::Solid {
                thicknesses: inch(&[0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0]),
                allowances: Allowance3 { length: 1.5 * IN, width: 0.25 * IN, thickness: 0.25 * IN },
                directed: true,
            }),
            (MaterialKind::Sheet, false) => TypeSpec::Material(MaterialSpec::Sheet {
                thicknesses: mm(&[8.0, 10.0, 15.0, 18.0, 19.0, 22.0]),
                formats: vec![[2440.0, 1220.0], [2500.0, 1250.0], [2800.0, 2070.0]],
                allowances: Allowance2::default(),
                directed: true,
            }),
            (MaterialKind::Sheet, true) => TypeSpec::Material(MaterialSpec::Sheet {
                thicknesses: inch(&[0.25, 0.5, 0.625, 0.75, 1.0, 1.125]),
                formats: pairs_in(&[[47.75, 23.75], [96.0, 48.0]]),
                allowances: Allowance2::default(),
                directed: true,
            }),
            (MaterialKind::Profile, false) => TypeSpec::Material(MaterialSpec::Profile {
                sections: vec![[30.0, 40.0], [40.0, 50.0]],
                lengths: mm(&[2400.0, 6000.0, 13000.0]),
                allowance: 50.0,
            }),
            (MaterialKind::Profile, true) => TypeSpec::Material(MaterialSpec::Profile {
                sections: pairs_in(&[[1.5, 0.75], [3.5, 1.5], [5.5, 1.5], [7.5, 1.5]]),
                lengths: inch(&[72.0, 96.0, 120.0, 144.0, 168.0, 192.0, 216.0, 240.0, 264.0, 288.0]),
                allowance: IN,
            }),
            (MaterialKind::Veneer, false) => TypeSpec::Covering(CoveringSpec::Veneer {
                thickness: 1.0,
                formats: vec![[2800.0, 2070.0]],
                allowances: Allowance2::default(),
                directed: true,
            }),
            (MaterialKind::Veneer, true) => TypeSpec::Covering(CoveringSpec::Veneer {
                thickness: 0.018 * IN,
                formats: pairs_in(&[[96.0, 48.0]]),
                allowances: Allowance2::default(),
                directed: true,
            }),
            (MaterialKind::Edge, false) => TypeSpec::Covering(CoveringSpec::Edge {
                thickness: 2.0,
                widths: mm(&[19.0, 23.0, 28.0, 33.0, 35.0, 43.0]),
                lengths: mm(&[75000.0]),
                allowances: Allowance2::default(),
            }),
            (MaterialKind::Edge, true) => TypeSpec::Covering(CoveringSpec::Edge {
                thickness: 0.018 * IN,
                widths: inch(&[0.625, 0.75, 0.875, 0.9375, 1.3125, 1.625, 1.75]),
                lengths: inch(&[3000.0]),
                allowances: Allowance2::default(),
            }),
            (kind, _) => TypeSpec::of_kind(kind),
        }
    }

    pub fn kind(&self) -> MaterialKind {
        match self {
            TypeSpec::Material(m) => m.kind(),
            TypeSpec::Covering(c) => c.kind(),
            TypeSpec::Finish(f) => f.kind(),
        }
    }

    pub fn family(&self) -> Family {
        self.kind().family()
    }

    /// Its standards sorted, each once; `None` when a value is not one (a length not positive
    /// nor finite, an allowance negative, an intensity out of 0 to 1).
    pub fn normalized(mut self) -> Option<TypeSpec> {
        let ok = match &mut self {
            TypeSpec::Material(MaterialSpec::Generic) | TypeSpec::Covering(CoveringSpec::Generic) => true,
            TypeSpec::Material(MaterialSpec::Solid { thicknesses, allowances, .. }) => lengths(thicknesses) && allowances.is_valid(),
            TypeSpec::Material(MaterialSpec::Sheet { thicknesses, formats, allowances, .. }) => {
                lengths(thicknesses) && standards(formats) && allowances.is_valid()
            }
            TypeSpec::Material(MaterialSpec::Profile { sections, lengths: l, allowance: a }) => {
                standards(sections) && lengths(l) && allowance(*a)
            }
            TypeSpec::Covering(CoveringSpec::Veneer { thickness, formats, allowances, .. }) => {
                allowance(*thickness) && standards(formats) && allowances.is_valid()
            }
            TypeSpec::Covering(CoveringSpec::Edge { thickness, widths, lengths: l, allowances }) => {
                allowance(*thickness) && lengths(widths) && lengths(l) && allowances.is_valid()
            }
            TypeSpec::Finish(FinishSpec::Coat { intensity, .. }) => (0.0..=1.0).contains(intensity),
            TypeSpec::Finish(FinishSpec::Sequence { .. }) => true,
        };
        ok.then_some(self)
    }

    /// Turned into `kind`, of the same family, from its empty values: see
    /// [`TypeSpec::converted_onto`].
    pub fn converted(&self, kind: MaterialKind) -> Option<TypeSpec> {
        self.converted_onto(TypeSpec::of_kind(kind))
    }

    /// Turned into `base`'s type, of the same family: `base`'s values (the user's defaults for
    /// it), over which what means the same in both types and is given here is kept
    /// (thicknesses, formats, the direction, the allowances they share), the rest dropped
    /// (docs/decisions/0064-material-standards-and-parts-list-groups.md). `None` for another
    /// family.
    pub fn converted_onto(&self, base: TypeSpec) -> Option<TypeSpec> {
        if base.family() != self.family() {
            return None;
        }
        let mut out = base;
        match (self, &mut out) {
            (TypeSpec::Material(from), TypeSpec::Material(to)) => {
                let (t, f, a, d) = from.shared();
                to.take(t, f, a, d);
            }
            (TypeSpec::Covering(from), TypeSpec::Covering(to)) => {
                let (t, f, a, d) = from.shared();
                to.take(t, f, a, d);
            }
            _ => {}
        }
        Some(out)
    }
}

/// What two types may share: thicknesses, formats, allowances (length, width, thickness) and a
/// direction, each when the type has it and it is given (a list not empty, an allowance not
/// zero).
type Shared = (Option<Vec<f64>>, Option<Vec<[f64; 2]>>, [Option<f64>; 3], Option<bool>);

fn given<T: Clone>(values: &[T]) -> Option<Vec<T>> {
    (!values.is_empty()).then(|| values.to_vec())
}

fn nonzero(x: f64) -> Option<f64> {
    (x != 0.0).then_some(x)
}

fn set<T>(to: &mut T, value: Option<T>) {
    if let Some(v) = value {
        *to = v;
    }
}

impl MaterialSpec {
    pub fn kind(&self) -> MaterialKind {
        match self {
            MaterialSpec::Generic => MaterialKind::Generic,
            MaterialSpec::Solid { .. } => MaterialKind::Solid,
            MaterialSpec::Sheet { .. } => MaterialKind::Sheet,
            MaterialSpec::Profile { .. } => MaterialKind::Profile,
        }
    }

    fn shared(&self) -> Shared {
        match self {
            MaterialSpec::Generic => (None, None, [None; 3], None),
            MaterialSpec::Solid { thicknesses, allowances: a, directed } => {
                (given(thicknesses), None, [nonzero(a.length), nonzero(a.width), nonzero(a.thickness)], Some(*directed))
            }
            MaterialSpec::Sheet { thicknesses, formats, allowances: a, directed } => {
                (given(thicknesses), given(formats), [nonzero(a.length), nonzero(a.width), None], Some(*directed))
            }
            MaterialSpec::Profile { allowance, .. } => (None, None, [nonzero(*allowance), None, None], None),
        }
    }

    fn take(&mut self, t: Option<Vec<f64>>, f: Option<Vec<[f64; 2]>>, a: [Option<f64>; 3], d: Option<bool>) {
        match self {
            MaterialSpec::Generic => {}
            MaterialSpec::Solid { thicknesses, allowances, directed } => {
                set(thicknesses, t);
                set(&mut allowances.length, a[0]);
                set(&mut allowances.width, a[1]);
                set(&mut allowances.thickness, a[2]);
                set(directed, d);
            }
            MaterialSpec::Sheet { thicknesses, formats, allowances, directed } => {
                set(thicknesses, t);
                set(formats, f);
                set(&mut allowances.length, a[0]);
                set(&mut allowances.width, a[1]);
                set(directed, d);
            }
            MaterialSpec::Profile { allowance, .. } => set(allowance, a[0]),
        }
    }
}

impl CoveringSpec {
    pub fn kind(&self) -> MaterialKind {
        match self {
            CoveringSpec::Generic => MaterialKind::GenericCovering,
            CoveringSpec::Veneer { .. } => MaterialKind::Veneer,
            CoveringSpec::Edge { .. } => MaterialKind::Edge,
        }
    }

    fn shared(&self) -> Shared {
        match self {
            CoveringSpec::Generic => (None, None, [None; 3], None),
            CoveringSpec::Veneer { thickness, allowances: a, .. } | CoveringSpec::Edge { thickness, allowances: a, .. } => {
                (nonzero(*thickness).map(|t| vec![t]), None, [nonzero(a.length), nonzero(a.width), None], None)
            }
        }
    }

    fn take(&mut self, t: Option<Vec<f64>>, _: Option<Vec<[f64; 2]>>, a: [Option<f64>; 3], _: Option<bool>) {
        if let CoveringSpec::Veneer { thickness, allowances, .. } | CoveringSpec::Edge { thickness, allowances, .. } = self {
            set(thickness, t.and_then(|t| t.first().copied()));
            set(&mut allowances.length, a[0]);
            set(&mut allowances.width, a[1]);
        }
    }
}

impl FinishSpec {
    pub fn kind(&self) -> MaterialKind {
        match self {
            FinishSpec::Coat { .. } => MaterialKind::Coat,
            FinishSpec::Sequence { .. } => MaterialKind::Sequence,
        }
    }
}

impl Spec {
    /// `spec`, without a texture.
    pub fn new(spec: TypeSpec) -> Spec {
        match spec {
            TypeSpec::Material(kind) => Spec::Material { texture: None, core: None, kind, rates: Rates::default() },
            TypeSpec::Covering(kind) => Spec::Covering { texture: None, kind, rates: Rates::default() },
            TypeSpec::Finish(f) => Spec::Finish(f),
        }
    }

    pub fn kind(&self) -> MaterialKind {
        match self {
            Spec::Material { kind, .. } => kind.kind(),
            Spec::Covering { kind, .. } => kind.kind(),
            Spec::Finish(f) => f.kind(),
        }
    }

    pub fn family(&self) -> Family {
        match self {
            Spec::Material { .. } => Family::Material,
            Spec::Covering { .. } => Family::Covering,
            Spec::Finish(_) => Family::Finish,
        }
    }

    /// What its type holds, its texture aside.
    pub fn type_spec(&self) -> TypeSpec {
        match self {
            Spec::Material { kind, .. } => TypeSpec::Material(kind.clone()),
            Spec::Covering { kind, .. } => TypeSpec::Covering(kind.clone()),
            Spec::Finish(f) => TypeSpec::Finish(f.clone()),
        }
    }

    /// Sets what its type holds, its texture kept, its core too unless its type changes (a
    /// chipboard's is no end grain); false (nothing changed) for another family.
    pub fn set_type(&mut self, spec: TypeSpec) -> bool {
        match (self, spec) {
            (Spec::Material { kind, core, .. }, TypeSpec::Material(k)) => {
                if k.kind() != kind.kind() {
                    *core = None;
                }
                *kind = k;
            }
            (Spec::Covering { kind, .. }, TypeSpec::Covering(k)) => *kind = k,
            (Spec::Finish(f), TypeSpec::Finish(k)) => *f = k,
            _ => return false,
        }
        true
    }

    /// A material's or a covering's prices and densities.
    pub fn rates(&self) -> Option<&Rates> {
        match self {
            Spec::Material { rates, .. } | Spec::Covering { rates, .. } => Some(rates),
            Spec::Finish(_) => None,
        }
    }

    /// Sets them; false (nothing changed) for a finish.
    pub fn set_rates(&mut self, r: Rates) -> bool {
        match self {
            Spec::Material { rates, .. } | Spec::Covering { rates, .. } => *rates = r,
            Spec::Finish(_) => return false,
        }
        true
    }

    pub fn texture(&self) -> Option<&Texture> {
        match self {
            Spec::Material { texture, .. } | Spec::Covering { texture, .. } => texture.as_ref(),
            Spec::Finish(_) => None,
        }
    }

    /// Sets its texture; false (nothing changed) for a finish given one.
    pub fn set_texture(&mut self, t: Option<Texture>) -> bool {
        match self {
            Spec::Material { texture, .. } | Spec::Covering { texture, .. } => *texture = t,
            Spec::Finish(_) => return t.is_none(),
        }
        true
    }

    /// What it shows where it is cut (docs/render/look.md#cores).
    pub fn core(&self) -> Option<&Core> {
        match self {
            Spec::Material { core, .. } => core.as_ref(),
            _ => None,
        }
    }

    /// Sets its core; false (nothing changed) for a type without one given one.
    pub fn set_core(&mut self, c: Option<Core>) -> bool {
        if c.is_some() && !self.kind().has_core() {
            return false;
        }
        if let Spec::Material { core, .. } = self {
            *core = c;
        }
        true
    }
}

/// The dimension a part is grouped by in the parts list
/// (docs/decisions/0064-material-standards-and-parts-list-groups.md): none (a generic
/// material: the material alone), a thickness (a sheet's; solid wood's rough one), a section
/// (a profile's, width × thickness as the standard is declared).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StdDim {
    None,
    Thickness(f64),
    Section([f64; 2]),
}

impl StdDim {
    /// Is it `other`, each measure `tol` near at most (mm)?
    pub fn close(&self, other: &StdDim, tol: f64) -> bool {
        let near = |x: f64, y: f64| (x - y).abs() <= tol;
        match (*self, *other) {
            (StdDim::None, StdDim::None) => true,
            (StdDim::Thickness(x), StdDim::Thickness(y)) => near(x, y),
            (StdDim::Section([a, b]), StdDim::Section([c, d])) => near(a, c) && near(b, d),
            _ => false,
        }
    }
}

/// How a part's dimension fits its material's standards.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fit {
    /// One of them (or no dimension to fit).
    Standard,
    /// None of them: the part's group at its real dimension, flagged.
    Off,
    /// The material declares none: grouped by the real dimension, not flagged.
    Undeclared,
}

impl MaterialSpec {
    /// What it adds to its parts to cut them, a zero where it adds nothing.
    pub fn allowances(&self) -> Allowance3 {
        match self {
            MaterialSpec::Solid { allowances, .. } => *allowances,
            MaterialSpec::Sheet { allowances: a, .. } => Allowance3 { length: a.length, width: a.width, thickness: 0.0 },
            MaterialSpec::Profile { allowance, .. } => Allowance3 { length: *allowance, ..Default::default() },
            MaterialSpec::Generic => Allowance3::default(),
        }
    }

    /// Along which of a part's length, width and thickness an allowance counts: a sheet's
    /// thickness and a profile's section are bought as they are, a generic material is not cut.
    pub fn takes_allowance(&self) -> [bool; 3] {
        match self {
            MaterialSpec::Solid { .. } => [true, true, true],
            MaterialSpec::Sheet { .. } => [true, true, false],
            MaterialSpec::Profile { .. } => [true, false, false],
            MaterialSpec::Generic => [false; 3],
        }
    }

    /// Do its parts have a direction along their length (a grain) they could run across? A
    /// profile's length is its bar's.
    pub fn is_directed(&self) -> bool {
        matches!(self, MaterialSpec::Solid { directed: true, .. } | MaterialSpec::Sheet { directed: true, .. })
    }

    /// Is what is cut from it glued up in layers, over one another in the part's thickness?
    pub fn takes_layers(&self) -> bool {
        matches!(self, MaterialSpec::Solid { .. } | MaterialSpec::Sheet { .. })
    }

    /// The standard a part of `dims` (length, width, thickness along its axes, mm) is cut
    /// from, `tolerance` near (mm: the document's precision), and how it fits: a sheet's
    /// thickness among its thicknesses; a profile's section among its sections, either way
    /// round; solid wood's smallest rough thickness at least the part's plus the thickness
    /// allowances, its own and the part's (`own`) — off past its largest.
    pub fn standard(&self, dims: [f64; 3], own: Allowance3, tolerance: f64) -> (StdDim, Fit) {
        let [_, width, thickness] = dims;
        let near = |a: f64, b: f64| (a - b).abs() <= tolerance;
        match self {
            MaterialSpec::Generic => (StdDim::None, Fit::Standard),
            MaterialSpec::Sheet { thicknesses, .. } => match thicknesses.iter().find(|t| near(**t, thickness)) {
                Some(t) => (StdDim::Thickness(*t), Fit::Standard),
                None if thicknesses.is_empty() => (StdDim::Thickness(thickness), Fit::Undeclared),
                None => (StdDim::Thickness(thickness), Fit::Off),
            },
            MaterialSpec::Solid { thicknesses, allowances, .. } => {
                let rough = thickness + allowances.thickness + own.thickness;
                match thicknesses.iter().find(|t| **t >= rough - tolerance) {
                    Some(t) => (StdDim::Thickness(*t), Fit::Standard),
                    None if thicknesses.is_empty() => (StdDim::Thickness(rough), Fit::Undeclared),
                    None => (StdDim::Thickness(rough), Fit::Off),
                }
            }
            MaterialSpec::Profile { sections, .. } => {
                let fits = |[w, t]: &[f64; 2]| (near(*w, width) && near(*t, thickness)) || (near(*w, thickness) && near(*t, width));
                match sections.iter().find(|s| fits(s)) {
                    Some(s) => (StdDim::Section(*s), Fit::Standard),
                    None if sections.is_empty() => (StdDim::Section([width, thickness]), Fit::Undeclared),
                    None => (StdDim::Section([width, thickness]), Fit::Off),
                }
            }
        }
    }

    /// Itself with `dim` among its standards (a thickness, a section), as « Ajouter » does for
    /// an off-standard group; unchanged for a dimension it does not hold.
    pub fn with_standard(&self, dim: StdDim) -> MaterialSpec {
        let mut out = self.clone();
        match (&mut out, dim) {
            (MaterialSpec::Sheet { thicknesses, .. } | MaterialSpec::Solid { thicknesses, .. }, StdDim::Thickness(t)) => {
                thicknesses.push(t)
            }
            (MaterialSpec::Profile { sections, .. }, StdDim::Section(s)) => sections.push(s),
            _ => {}
        }
        out
    }
}
