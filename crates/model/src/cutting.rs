//! The cutting diagrams' settings and the solver's instance of a group
//! (docs/decisions/0066-cutting-plans-in-the-parts-list.md): per group — its material and
//! standard dimension —, kept in the document; the instance built from the cut list's group, the
//! material's formats or lengths and prices, and the settings. The solver (`skraft-packing`)
//! never reads the document.

use std::hash::{Hash, Hasher};

use glam::DVec3;
use serde::{Deserialize, Serialize};
use skraft_packing::linear::{Linear, LinearItem, LinearStock};
use skraft_packing::sheet::guillotine::{self, FirstCuts as SolverFirstCuts, StageOrder as SolverStageOrder};
use skraft_packing::sheet::rectangle::Rectangle;
use skraft_packing::sheet::{RectItem, SheetStock};
use skraft_packing::{Cost, Length};

use crate::cutlist::{Group, GroupKind};
use crate::document::{Document, Id, MaterialSpec, Spec, Std, StdDim};
use crate::drawing::is_default;

/// The solver's unit: a tenth of a millimetre (docs/model/packing.md).
const TENTHS: f64 = 10.0;

fn tenths(mm: f64) -> Length {
    (mm * TENTHS).round() as Length
}

/// Which way the first cuts of a sheet run. « Across » is `skraft-packing`'s word: the cuts
/// follow one another across that side, each running the other way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FirstCuts {
    #[default]
    Any,
    /// Cuts along the sheet's width, side by side along its length: vertical on the diagram.
    AcrossLength,
    /// Cuts along the sheet's length, one above the other along its width: horizontal on the
    /// diagram.
    AcrossWidth,
}

/// The order of the parts side by side at each stage of a sheet's cuts (OpenCutList's « levels
/// sorting », PackingSolver's criteria), the offcuts last: the largest first, OpenCutList's
/// default, or the densest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageOrder {
    #[default]
    Size,
    Density,
}

/// A format of the material, as the solver takes it: offered or not, how many when limited.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FormatUse {
    /// The format: a sheet's length × width, a bar's length (`[length, 0]`), mm.
    pub size: [f64; 2],
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub off: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copies: Option<u32>,
}

/// An offcut on the shelf, free: a sheet's length × width, a bar's length (`[length, 0]`), mm.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShelfOffcut {
    pub size: [f64; 2],
    pub copies: u32,
}

/// How a group is cut: its problem type (decision 0067, OpenCutList's `problem_type`).
/// « Imbriqué » comes with its solver.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Problem {
    /// Rectangles on sheets, every cut through the piece, in stages.
    #[default]
    Guillotine,
    /// Rectangles laid freely on sheets, not cut through: a CNC router's, a laser's
    /// (`skraft-packing`'s decision 0003: guillotine solutions in any number of stages for now).
    Rectangle,
    /// Lengths on bars: a profile's, or a sheet's strips.
    Bars,
}

/// The corner of a sheet its diagram is measured from, and drawn from (OpenCutList's
/// `origin_corner`): the solver lays from its own corner, the diagram drawn mirrored to put it
/// there; a bar's, its side (left or right). Only the drawing: no solution is computed again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    #[default]
    TopLeft,
    BottomLeft,
    TopRight,
    BottomRight,
}

impl Origin {
    pub const ALL: [Origin; 4] = [Origin::TopLeft, Origin::BottomLeft, Origin::TopRight, Origin::BottomRight];

    pub fn right(self) -> bool {
        matches!(self, Origin::TopRight | Origin::BottomRight)
    }

    pub fn bottom(self) -> bool {
        matches!(self, Origin::BottomLeft | Origin::BottomRight)
    }

    /// The same corner's row, on the side `right`: a bar's origin chosen.
    pub fn with_right(self, right: bool) -> Origin {
        match (self.bottom(), right) {
            (false, false) => Origin::TopLeft,
            (true, false) => Origin::BottomLeft,
            (false, true) => Origin::TopRight,
            (true, true) => Origin::BottomRight,
        }
    }
}

/// How a diagram draws a sheet's parts (OpenCutList's « Formes des pièces »): the rectangle they
/// are cut in, or, in it, their own shape seen flat from a side
/// (docs/ui/parts-list.md#the-parts-shapes). Only the drawing: no solution is computed again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartShapes {
    Rectangle,
    /// Seen from the top of their thickness.
    #[default]
    Face,
    /// Seen from under it.
    BackFace,
}

impl PartShapes {
    pub const ALL: [PartShapes; 3] = [PartShapes::Rectangle, PartShapes::Face, PartShapes::BackFace];

    /// The side seen, by its normal in the part's axes; none: no shape.
    pub fn normal(self) -> Option<DVec3> {
        match self {
            PartShapes::Rectangle => None,
            PartShapes::Face => Some(DVec3::Z),
            PartShapes::BackFace => Some(DVec3::NEG_Z),
        }
    }
}

/// The settings of « Guillotine ».
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Guillotine {
    /// The stages of cuts; none: no limit.
    pub stages: Option<u32>,
    pub first_cuts: FirstCuts,
    /// The order of each stage's parts.
    #[serde(skip_serializing_if = "is_default")]
    pub stage_order: StageOrder,
    /// The smallest offcut worth keeping, length × width; none: the stock alone counts.
    pub keep: Option<[f64; 2]>,
    /// The first stage's cuts drawn lit, not only when hovered (OpenCutList's
    /// `highlight_primary_cuts`).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub highlight_first_cuts: bool,
}

impl Default for Guillotine {
    /// Three stages, every offcut kept (decision 0063).
    fn default() -> Self {
        Guillotine {
            stages: Some(3),
            first_cuts: FirstCuts::Any,
            stage_order: StageOrder::Size,
            keep: Some([0.0, 0.0]),
            highlight_first_cuts: false,
        }
    }
}

/// The settings of « Barre ».
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bars {
    /// The shortest offcut worth keeping; none: the stock alone counts.
    pub keep: Option<f64>,
}

impl Default for Bars {
    /// Every offcut kept (decision 0063).
    fn default() -> Self {
        Bars { keep: Some(0.0) }
    }
}

/// A group's diagram settings (decision 0063's criteria, decision 0067's problem type): mm. The
/// problem type, the common settings, each type's own — all kept, so that switching back finds
/// them —, then the project's stock.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CuttingSettings {
    /// The type asked; a group that cannot take it is cut by its first ([`problems`]).
    pub problem: Problem,
    /// The least length between two parts, the same for every type: a saw's kerf, a tool's
    /// diameter.
    pub spacing: f64,
    /// The least length between an edge of a sheet, or an end of a bar, and its parts: what a
    /// saw trims off.
    pub margin: f64,
    pub guillotine: Guillotine,
    pub bars: Bars,
    /// The corner the diagram is drawn from.
    pub origin: Origin,
    /// How its parts are drawn; bars', always their rectangle.
    #[serde(skip_serializing_if = "is_default")]
    pub shapes: PartShapes,
    /// The material's formats (or lengths) as the solver takes them; one not listed is offered, as
    /// many as needed.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub formats: Vec<FormatUse>,
    /// The bars a sheet's strips are laid on (`[length, 0]`), cut as « Barre »: a sheet has no
    /// lengths of its own.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lengths: Vec<FormatUse>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub offcuts: Vec<ShelfOffcut>,
}

impl Default for CuttingSettings {
    /// A panel saw's: a spacing (its kerf) of 3.2, a margin of 10 (decision 0063); the user's
    /// presets give a new group's own (decision 0067).
    fn default() -> Self {
        CuttingSettings {
            problem: Problem::Guillotine,
            spacing: 3.2,
            margin: 10.0,
            guillotine: Guillotine::default(),
            bars: Bars::default(),
            origin: Origin::default(),
            shapes: PartShapes::default(),
            formats: Vec::new(),
            lengths: Vec::new(),
            offcuts: Vec::new(),
        }
    }
}

impl CuttingSettings {
    /// Its lengths finite and not negative, its stages one at least, its quantities one at least.
    pub fn is_valid(&self) -> bool {
        let ok = |x: f64| x.is_finite() && x >= 0.0;
        let g = &self.guillotine;
        ok(self.spacing)
            && ok(self.margin)
            && g.stages.is_none_or(|s| s >= 1)
            && g.keep.is_none_or(|[a, b]| ok(a) && ok(b))
            && self.bars.keep.is_none_or(ok)
            && self.formats.iter().chain(&self.lengths).all(|f| f.size.iter().all(|x| ok(*x)) && f.copies.is_none_or(|c| c >= 1))
            && self.lengths.iter().all(|f| f.size[0] > 0.0)
            && self.offcuts.iter().all(|o| o.size.iter().all(|x| ok(*x)) && o.size[0] > 0.0 && o.copies >= 1)
    }

    fn format_use(&self, size: [f64; 2]) -> Option<&FormatUse> {
        self.formats.iter().find(|f| (f.size[0] - size[0]).abs() < 1e-6 && (f.size[1] - size[1]).abs() < 1e-6)
    }
}

/// A group's settings in the document: its material and standard dimension.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupCutting {
    pub material: Id,
    pub dim: StdDim,
    pub settings: CuttingSettings,
}

impl Document {
    /// The diagram settings of the group of `material` at `dim`, when set: matched as the parts
    /// list matches a group's dimension, at the document's precision ([`crate::cutlist::groups`]),
    /// so a group keeps them whichever of its parts gives its dimension.
    pub fn cutting(&self, material: Id, dim: StdDim) -> Option<&CuttingSettings> {
        let tolerance = crate::cutlist::tolerance(&self.settings().units);
        self.cutting.iter().find(|c| c.material == material && c.dim.close(&dim, tolerance)).map(|c| &c.settings)
    }

    /// Sets them, or takes them off (`None`): in place of those of the same group.
    pub(crate) fn set_cutting(&mut self, material: Id, dim: StdDim, settings: Option<CuttingSettings>) {
        let tolerance = crate::cutlist::tolerance(&self.settings().units);
        self.cutting.retain(|c| !(c.material == material && c.dim.close(&dim, tolerance)));
        if let Some(settings) = settings {
            self.cutting.push(GroupCutting { material, dim, settings });
        }
    }
}

/// The problem types a material's group can take, its first the one it falls to: a sheet's
/// « Guillotine », « Rectangle » and « Barre » (strips), a profile's « Barre »; none for the
/// others.
pub fn problems(kind: &MaterialSpec) -> &'static [Problem] {
    match kind {
        MaterialSpec::Sheet { .. } => &[Problem::Guillotine, Problem::Rectangle, Problem::Bars],
        MaterialSpec::Profile { .. } => &[Problem::Bars],
        _ => &[],
    }
}

/// The type a group of `kind` is cut by: the one asked when it can take it, else its first.
pub fn problem_of(kind: &MaterialSpec, asked: Problem) -> Option<Problem> {
    let can = problems(kind);
    if can.contains(&asked) { Some(asked) } else { can.first().copied() }
}

/// What the solver is given for a group, and which of the group's rows each of its items is.
#[derive(Clone, Debug, PartialEq)]
pub enum Instance {
    Sheets { instance: skraft_packing::Instance<guillotine::Guillotine>, rows: Vec<usize> },
    Rectangle { instance: skraft_packing::Instance<Rectangle>, rows: Vec<usize> },
    Bars { instance: skraft_packing::Instance<Linear>, rows: Vec<usize> },
}

/// Hashed field by field, the key a solution is cached under: the solver's types are not
/// `Hash`. Each of them taken apart whole, a field it gains fails the build rather than going
/// unhashed.
impl Hash for Instance {
    fn hash<H: Hasher>(&self, h: &mut H) {
        use std::mem::discriminant;
        fn sheets<H: Hasher>(stock: &[SheetStock], items: &[RectItem], h: &mut H) {
            for &SheetStock { length, width, copies, cost, offcut } in stock {
                (length, width, copies, cost, offcut).hash(h);
            }
            for &RectItem { length, width, copies, rotate } in items {
                (length, width, copies, rotate).hash(h);
            }
        }
        discriminant(self).hash(h);
        match self {
            Instance::Sheets { instance, rows } => {
                let skraft_packing::Instance { stock, spacing, margin, keep, items, rules } = instance;
                sheets(stock, items, h);
                let guillotine::Guillotine { stages, first_cuts, skip_first_stage, order } = rules;
                (spacing, margin, keep, rows, stages, skip_first_stage).hash(h);
                (discriminant(first_cuts), discriminant(order)).hash(h);
            }
            Instance::Rectangle { instance, rows } => {
                let skraft_packing::Instance { stock, spacing, margin, keep, items, rules: Rectangle } = instance;
                sheets(stock, items, h);
                (spacing, margin, keep, rows).hash(h);
            }
            Instance::Bars { instance, rows } => {
                let skraft_packing::Instance { stock, spacing, margin, keep, items, rules: Linear } = instance;
                for &LinearStock { length, copies, cost, offcut } in stock {
                    (length, copies, cost, offcut).hash(h);
                }
                for &LinearItem { length, copies } in items {
                    (length, copies).hash(h);
                }
                (spacing, margin, keep, rows).hash(h);
            }
        }
    }
}

/// Why a group has no diagram.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoDiagram {
    /// Not a sheet's nor a profile's group.
    NotCut,
    /// No format nor offcut to cut from.
    NoStock,
    /// A part's size not known yet: the kernel is computing it.
    Pending,
}

/// The solver's instance for `group` (docs/decisions/0066-cutting-plans-in-the-parts-list.md):
/// its rows at their cutting dimensions, turned only when the material has no direction; the
/// material's formats or lengths offered (as `settings` say), each costing its price per piece
/// in hundredths of the currency, then the offcuts on the shelf, free; lengths in tenths of a
/// millimetre. `tolerance`: the document's precision, the prices' lookup.
pub fn instance(doc: &Document, group: &Group, settings: &CuttingSettings, tolerance: f64) -> Result<Instance, NoDiagram> {
    let GroupKind::Material { material, dim, .. } = &group.kind else { return Err(NoDiagram::NotCut) };
    let Ok(m) = doc.material(*material) else { return Err(NoDiagram::NotCut) };
    let Spec::Material { kind, rates, .. } = &m.spec else { return Err(NoDiagram::NotCut) };
    let cut = group.cut.unwrap_or([0.0, 0.0]);
    // A format's price per piece, in hundredths: its price per mm³ at the key times its volume.
    let cents = |key: Std, then: Std, stock: [f64; 3]| -> Option<Cost> {
        let per = rates.price_per_mm3(key, Some(then), tolerance, stock.map(Some))?;
        Some((per * stock[0] * stock[1] * stock[2] * 100.0).round() as Cost)
    };
    let mut rows = Vec::new();
    let problem = problem_of(kind, settings.problem).ok_or(NoDiagram::NotCut)?;
    match (kind, *dim, problem) {
        (MaterialSpec::Sheet { formats, directed, .. }, StdDim::Thickness(t), Problem::Guillotine | Problem::Rectangle) => {
            let mut items = Vec::new();
            for (k, r) in group.rows.iter().enumerate() {
                let [l, w, _] = r.dims.ok_or(NoDiagram::Pending)?;
                let copies = r.quantity() as u32;
                items.push(RectItem { length: tenths(l + cut[0]), width: tenths(w + cut[1]), copies, rotate: !directed });
                rows.push(k);
            }
            let mut stock: Vec<SheetStock> = formats
                .iter()
                .filter_map(|f| {
                    let u = settings.format_use(*f);
                    (!u.is_some_and(|u| u.off)).then(|| SheetStock {
                        length: tenths(f[0]),
                        width: tenths(f[1]),
                        copies: u.and_then(|u| u.copies),
                        cost: cents(Std::Thickness(t), Std::Format(*f), [t, f[1], f[0]]),
                        offcut: false,
                    })
                })
                .collect();
            stock.extend(settings.offcuts.iter().map(|o| SheetStock {
                length: tenths(o.size[0]),
                width: tenths(o.size[1]),
                copies: Some(o.copies),
                cost: None,
                offcut: true,
            }));
            if stock.is_empty() {
                return Err(NoDiagram::NoStock);
            }
            if problem == Problem::Rectangle {
                // No setting of its own yet: the solution leaving the largest offcut, as the
                // guillotine's default (its offcuts are `skraft-packing`'s decision 0003, step 2).
                let instance = skraft_packing::Instance {
                    stock,
                    spacing: tenths(settings.spacing),
                    margin: tenths(settings.margin),
                    keep: Some((0, 0)),
                    items,
                    rules: Rectangle,
                };
                return Ok(Instance::Rectangle { instance, rows });
            }
            let instance = skraft_packing::Instance {
                stock,
                spacing: tenths(settings.spacing),
                margin: tenths(settings.margin),
                keep: settings.guillotine.keep.map(|[a, b]| (tenths(a), tenths(b))),
                items,
                rules: guillotine::Guillotine {
                    stages: settings.guillotine.stages,
                    first_cuts: match settings.guillotine.first_cuts {
                        FirstCuts::Any => SolverFirstCuts::Any,
                        FirstCuts::AcrossLength => SolverFirstCuts::AcrossLength,
                        FirstCuts::AcrossWidth => SolverFirstCuts::AcrossWidth,
                    },
                    // The first cuts the way asked, not skipped (issue #25).
                    skip_first_stage: false,
                    order: match settings.guillotine.stage_order {
                        StageOrder::Size => SolverStageOrder::Size,
                        StageOrder::Density => SolverStageOrder::Density,
                    },
                },
            };
            Ok(Instance::Sheets { instance, rows })
        }
        (MaterialSpec::Profile { .. } | MaterialSpec::Sheet { .. }, _, Problem::Bars) => {
            let mut items = Vec::new();
            for (k, r) in group.rows.iter().enumerate() {
                let [l, _, _] = r.dims.ok_or(NoDiagram::Pending)?;
                items.push(LinearItem { length: tenths(l + cut[0]), copies: r.quantity() as u32 });
                rows.push(k);
            }
            let mut stock: Vec<LinearStock> = match (kind, *dim) {
                // A profile's lengths, at their prices.
                (MaterialSpec::Profile { lengths, .. }, StdDim::Section([sw, st])) => lengths
                    .iter()
                    .filter_map(|l| {
                        let u = settings.format_use([*l, 0.0]);
                        (!u.is_some_and(|u| u.off)).then(|| LinearStock {
                            length: tenths(*l),
                            copies: u.and_then(|u| u.copies),
                            cost: cents(Std::Section([sw, st]), Std::Length(*l), [st, sw, *l]),
                            offcut: false,
                        })
                    })
                    .collect(),
                // A sheet's strips: the lengths given, without a price.
                (MaterialSpec::Sheet { .. }, _) => settings
                    .lengths
                    .iter()
                    .filter(|f| !f.off)
                    .map(|f| LinearStock { length: tenths(f.size[0]), copies: f.copies, cost: None, offcut: false })
                    .collect(),
                _ => return Err(NoDiagram::NotCut),
            };
            stock.extend(settings.offcuts.iter().map(|o| LinearStock {
                length: tenths(o.size[0]),
                copies: Some(o.copies),
                cost: None,
                offcut: true,
            }));
            if stock.is_empty() {
                return Err(NoDiagram::NoStock);
            }
            let instance = skraft_packing::Instance {
                stock,
                spacing: tenths(settings.spacing),
                margin: tenths(settings.margin),
                keep: settings.bars.keep.map(tenths),
                items,
                rules: Linear,
            };
            Ok(Instance::Bars { instance, rows })
        }
        _ => Err(NoDiagram::NotCut),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cutlist::{groups, rows};
    use crate::{Allowance2, EntityPath, History, Operation, Per, Price, Primitive, Rated, Rates, Scope, TypeSpec};
    use glam::DVec3;

    /// Two shelves 800 × 300 × 18 and a side 700 × 300 × 18 of one plywood, its formats and
    /// prices as given; the plywood's group.
    fn plywood(formats: Vec<[f64; 2]>, directed: bool, allowances: Allowance2, prices: Rated<Price>) -> (History, Id, Group) {
        let mut h = History::new(Document::new());
        let root = h.document().root();
        let add = |h: &mut History, at: f64, size: DVec3| {
            let primitive = Primitive::Box { origin: DVec3::new(at, 0.0, 0.0), size };
            let op = Operation::AddPrimitive { context: root, primitive, placement: glam::DAffine3::IDENTITY, material: None };
            h.apply(op).unwrap().created[0]
        };
        let shelf = add(&mut h, 0.0, DVec3::new(800.0, 300.0, 18.0));
        let side = add(&mut h, 1000.0, DVec3::new(700.0, 300.0, 18.0));
        h.apply(Operation::Duplicate {
            context: root,
            entities: vec![shelf],
            transform: glam::DAffine3::from_translation(DVec3::Z * 100.0),
        })
        .unwrap();
        let spec = TypeSpec::Material(MaterialSpec::Sheet { thicknesses: vec![18.0], formats, allowances, directed });
        let birch = h
            .apply(Operation::AddMaterial { name: "CP Bouleau".into(), color: [1, 2, 3], kind: None, spec: Some(spec) })
            .unwrap()
            .material
            .unwrap();
        h.apply(Operation::SetMaterialRates { material: birch, rates: Rates { prices, ..Default::default() } }).unwrap();
        for o in [shelf, side] {
            let targets = vec![EntityPath::new(Vec::new(), o)];
            h.apply(Operation::PaintParts { targets, layer: crate::Family::Material, material: Some(birch), scope: Scope::All }).unwrap();
        }
        let doc = h.document();
        let group = groups(doc, rows(doc, |s| s.vertex_bounds()), 0.5).into_iter().next().unwrap();
        (h, birch, group)
    }

    #[test]
    fn a_sheet_group_is_an_instance_of_its_parts_formats_and_prices() {
        let price = Rated { default: Some(Price { amount: 20.0, per: Per::M2 }), by_std: Vec::new() };
        let (h, _, group) = plywood(vec![[2500.0, 1250.0], [2440.0, 1220.0]], true, Allowance2 { length: 10.0, width: 5.0 }, price);
        let settings = CuttingSettings::default();
        let Ok(Instance::Sheets { instance, rows }) = instance(h.document(), &group, &settings, 0.5) else { panic!("sheets") };
        // The parts at their cutting dimensions, in tenths; not turned: the plywood has a direction.
        let items: Vec<_> = instance.items.iter().map(|i| (i.length, i.width, i.copies, i.rotate)).collect();
        assert_eq!(items, [(8100, 3050, 2, false), (7100, 3050, 1, false)]);
        assert_eq!(rows, [0, 1]);
        // Each format at its price per piece: 20 €/m² × its area, in cents.
        let stock: Vec<_> = instance.stock.iter().map(|s| (s.length, s.width, s.copies, s.cost, s.offcut)).collect();
        assert_eq!(stock, [(24400, 12200, None, Some(5954), false), (25000, 12500, None, Some(6250), false)], "the formats sorted");
        assert_eq!((instance.spacing, instance.margin, instance.rules.stages, instance.keep), (32, 100, Some(3), Some((0, 0))));
        // The levels by size, OpenCutList's default, not written; by density when asked.
        assert_eq!(instance.rules.order, SolverStageOrder::Size);
        assert!(!serde_json::to_string(&settings).unwrap().contains("stage_order"));
        let dense =
            CuttingSettings { guillotine: Guillotine { stage_order: StageOrder::Density, ..Guillotine::default() }, ..settings.clone() };
        let Ok(Instance::Sheets { instance: sorted, .. }) = super::instance(h.document(), &group, &dense, 0.5) else { panic!("sheets") };
        assert_eq!(sorted.rules.order, SolverStageOrder::Density);
        // The key a solution is cached under: the same instance, the same; another, another.
        let key = |settings: &CuttingSettings| {
            let mut hasher = std::hash::DefaultHasher::new();
            super::instance(h.document(), &group, settings, 0.5).unwrap().hash(&mut hasher);
            hasher.finish()
        };
        assert_eq!(key(&settings), key(&settings.clone()));
        assert_ne!(key(&settings), key(&dense), "the stage order told apart");
        // Cut as « Barre », the same parts by their lengths on the bars given.
        let strips = CuttingSettings {
            problem: Problem::Bars,
            lengths: vec![FormatUse { size: [2440.0, 0.0], off: false, copies: Some(3) }],
            ..CuttingSettings::default()
        };
        let Ok(Instance::Bars { instance: bars, .. }) = super::instance(h.document(), &group, &strips, 0.5) else { panic!("bars") };
        let items: Vec<_> = bars.items.iter().map(|i| (i.length, i.copies)).collect();
        assert_eq!(items, [(8100, 2), (7100, 1)]);
        let stock: Vec<_> = bars.stock.iter().map(|s| (s.length, s.copies, s.cost)).collect();
        assert_eq!(stock, [(24400, Some(3), None)]);
        assert_eq!(bars.keep, Some(0));
        // Laid freely, the same parts and formats, the spacing and the margin.
        let free = CuttingSettings { problem: Problem::Rectangle, ..CuttingSettings::default() };
        let Ok(Instance::Rectangle { instance: rect, .. }) = super::instance(h.document(), &group, &free, 0.5) else { panic!("rectangle") };
        assert_eq!((&rect.items, &rect.stock, rect.spacing, rect.margin), (&instance.items, &instance.stock, 32, 100));
        let solution = skraft_packing::solve(&rect).unwrap();
        skraft_packing::check(&rect, &solution).unwrap();
        assert_eq!(solution.bins.len(), 1);
        let none = CuttingSettings { problem: Problem::Bars, ..CuttingSettings::default() };
        assert_eq!(instance_err(h.document(), &group, &none), Some(NoDiagram::NoStock), "no length given");
        // The solver's solution: one sheet takes the three parts.
        let solution = skraft_packing::solve(&instance).unwrap();
        assert_eq!(solution.bins.len(), 1);
    }

    #[test]
    fn the_settings_choose_the_formats_and_add_the_shelf() {
        let (mut h, birch, group) = plywood(vec![[2500.0, 1250.0], [2440.0, 1220.0]], false, Allowance2::default(), Rated::default());
        let settings = CuttingSettings {
            formats: vec![
                FormatUse { size: [2500.0, 1250.0], off: true, copies: None },
                FormatUse { size: [2440.0, 1220.0], off: false, copies: Some(2) },
            ],
            offcuts: vec![ShelfOffcut { size: [900.0, 400.0], copies: 1 }],
            ..Default::default()
        };
        let Ok(Instance::Sheets { instance, .. }) = instance(h.document(), &group, &settings, 0.5) else { panic!("sheets") };
        let stock: Vec<_> = instance.stock.iter().map(|s| (s.length, s.width, s.copies, s.cost, s.offcut)).collect();
        assert_eq!(stock, [(24400, 12200, Some(2), None, false), (9000, 4000, Some(1), None, true)], "no price: the solver's default");
        assert!(instance.items.iter().all(|i| i.rotate), "no direction: turned at will");
        // Every format off, no offcut: no diagram.
        let none = CuttingSettings {
            formats: vec![
                FormatUse { size: [2500.0, 1250.0], off: true, copies: None },
                FormatUse { size: [2440.0, 1220.0], off: true, copies: None },
            ],
            ..Default::default()
        };
        assert_eq!(instance_err(h.document(), &group, &none), Some(NoDiagram::NoStock));
        // Kept by the document, per group, and by its file.
        let op = Operation::SetCutting { material: birch, dim: StdDim::Thickness(18.0), settings: Some(settings.clone()) };
        h.apply(op).unwrap();
        assert_eq!(h.document().cutting(birch, StdDim::Thickness(18.0)), Some(&settings));
        assert_eq!(h.document().cutting(birch, StdDim::Thickness(15.0)), None);
        // At the document's precision, as its group: the dimension its first part gives may move
        // within it (17.98 then 18.02 at a tenth shown).
        let tolerance = crate::cutlist::tolerance(&h.document().settings().units);
        assert_eq!(h.document().cutting(birch, StdDim::Thickness(18.0 + 0.8 * tolerance)), Some(&settings));
        assert_eq!(h.document().cutting(birch, StdDim::Thickness(18.0 - 0.8 * tolerance)), Some(&settings));
        assert_eq!(h.document().cutting(birch, StdDim::Thickness(18.0 + 3.0 * tolerance)), None);
        let read = Document::from_json(&h.document().to_json().unwrap()).unwrap();
        assert_eq!(read.cutting(birch, StdDim::Thickness(18.0)), Some(&settings));
        // A file of revision 1 named them `kerf` and `trim` (docs/io/file-format.md#revisions).
        let mut file: serde_json::Value = serde_json::from_str(&h.document().to_json().unwrap()).unwrap();
        file["revision"] = 1.into();
        let old = file["document"]["cutting"][0]["settings"].as_object_mut().unwrap();
        for (new, old_name) in [("spacing", "kerf"), ("margin", "trim")] {
            let v = old.remove(new).unwrap();
            old.insert(old_name.to_owned(), v);
        }
        let read = Document::from_json(&file.to_string()).unwrap();
        assert_eq!(read.cutting(birch, StdDim::Thickness(18.0)), Some(&settings));
        let bad = CuttingSettings { spacing: -1.0, ..Default::default() };
        assert!(h.apply(Operation::SetCutting { material: birch, dim: StdDim::Thickness(18.0), settings: Some(bad) }).is_err());
        h.apply(Operation::DeleteMaterial { material: birch }).unwrap();
        assert!(h.document().cutting.is_empty(), "with its material");
    }

    #[test]
    fn a_group_falls_to_a_type_it_can_take() {
        let sheet =
            MaterialSpec::Sheet { thicknesses: Vec::new(), formats: Vec::new(), allowances: Allowance2::default(), directed: false };
        assert_eq!(problem_of(&sheet, Problem::Bars), Some(Problem::Bars));
        let profile = MaterialSpec::Profile { sections: Vec::new(), lengths: Vec::new(), allowance: 0.0 };
        assert_eq!(problem_of(&profile, Problem::Guillotine), Some(Problem::Bars));
        assert_eq!(problem_of(&profile, Problem::Rectangle), Some(Problem::Bars));
        assert_eq!(problem_of(&sheet, Problem::Rectangle), Some(Problem::Rectangle));
        // Older settings without a type nor a type's struct read with their defaults.
        let read: CuttingSettings = serde_json::from_str(r#"{"spacing": 4.0}"#).unwrap();
        assert_eq!((read.problem, read.spacing, read.guillotine.stages), (Problem::Guillotine, 4.0, Some(3)));
    }

    fn instance_err(doc: &Document, group: &Group, settings: &CuttingSettings) -> Option<NoDiagram> {
        instance(doc, group, settings, 0.5).err()
    }
}
