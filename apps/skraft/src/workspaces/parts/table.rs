//! The parts list, the stage of the « Liste des pièces » workspace (docs/ui/parts-list.md): one
//! row per part made and component bought placed in the model, its material, its dimensions (its
//! final B-rep's box along its red, green and blue axes) and how many are placed; grouped by
//! material and standard dimension (docs/decisions/0064-material-standards-and-parts-list-groups.md),
//! as OpenCutList's cut list: a summary of the groups, then each group its own block — its
//! category's band, its title and total, off standard its flag and « Ajouter », its columns its
//! category's, the cutting dimensions when it has allowances —, hidden or not; sorted within
//! each block by a column's header; a row chosen selects its occurrences in the view, one
//! selected in the view lights its row.

use std::cmp::Ordering;
use std::sync::Arc;

use egui::{Align, Layout, Sense, vec2};
use egui_extras::{Column as TableColumn, TableBuilder};
use glam::DVec3;
use skraft_i18n::t;
use skraft_model::kernel::Solid;
use skraft_model::{
    ComponentKind, Document, EntityPath, FastMap, FastSet, Fit, Id, MaterialSpec, Operation, Spec, Std, StdDim, TypeSpec, Units,
};
use skraft_tools::Editor;

use crate::commands::Action;
use crate::kit::style::Tip;

/// A row: a part made, or a component bought, and where it is placed.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub component: Id,
    pub material: Option<Id>,
    pub name: String,
    /// The material's name; none: no material.
    pub material_name: Option<String>,
    /// An assembly bought: no material of its own (« — »).
    pub article: bool,
    /// Length, width, thickness (along its axes); none while its shape is not known yet.
    pub dims: Option<[f64; 3]>,
    /// Its occurrences, from the root, in the model's order.
    pub paths: Vec<EntityPath>,
    /// Its thickness larger than its width: its axes to check (« Réorienter »).
    pub suspect: bool,
}

impl Row {
    pub fn quantity(&self) -> usize {
        self.paths.len()
    }
}

/// The rows of `doc`: one per part made and component bought it counts
/// ([`Document::listed`]), in the order they are first placed. Hidden occurrences count: they
/// are in the model. `bounds`: a shape's box in its part's axes.
pub fn rows(doc: &Document, bounds: impl Fn(&Arc<Solid>) -> Option<(DVec3, DVec3)>) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    let mut index: FastMap<Id, usize> = FastMap::default();
    for listed in doc.listed() {
        let Ok(c) = doc.component(listed.component) else { continue };
        let i = *index.entry(c.id).or_insert_with(|| {
            let (material, article, dims) = match &c.kind {
                ComponentKind::Part(p) => (p.material, false, bounds(p.shape())),
                ComponentKind::Assembly(_) => (None, true, assembly_bounds(doc, c.id, &bounds)),
            };
            let material_name = material.and_then(|m| doc.material(m).ok()).map(|m| m.name.clone());
            let dims = dims.map(|(lo, hi)| (hi - lo).to_array());
            let suspect = !article && dims.is_some_and(|d| d[2] > d[1] + PRECISION);
            out.push(Row { component: c.id, material, name: c.name.clone(), material_name, article, dims, paths: Vec::new(), suspect });
            out.len() - 1
        });
        out[i].paths.push(listed.path);
    }
    out
}

/// Below it, two sizes of a part are equal (mm): its thickness larger than its width only past it.
const PRECISION: f64 = 1e-6;

/// What a group gathers (docs/decisions/0064-material-standards-and-parts-list-groups.md).
#[derive(Clone, Debug, PartialEq)]
pub enum GroupKind {
    /// Parts of one material at one standard dimension (none for a generic one), and how they
    /// fit it.
    Material { material: Id, name: String, dim: StdDim, fit: Fit },
    /// The components bought.
    Bought,
    /// The parts without material.
    None,
}

/// What a group's parts are cut from, as its columns and its band tell
/// (docs/decisions/0064-material-standards-and-parts-list-groups.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Solid,
    Sheet,
    Profile,
    /// A generic material, or none: every dimension.
    Generic,
    Bought,
}

/// A group of rows, in the order shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub kind: GroupKind,
    pub category: Category,
    /// What is added along a part's length and width to cut it (mm): its material's
    /// allowances, none when it has none.
    pub cut: Option<[f64; 2]>,
    pub rows: Vec<Row>,
    /// What it takes, its stock's measure, at the cutting dimensions (the parts and their
    /// allowances, as OpenCutList's cutting totals): a sheet's area, solid wood's volume (at its
    /// rough thickness), a profile's length (mm², mm³, mm); none for what is counted by the piece.
    pub total: Option<Total>,
    /// Its mass (kg) and cost (the document's currency), from its material's densities and
    /// prices at its standard: none without them.
    pub mass: Option<f64>,
    pub cost: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Total {
    Area(f64),
    Volume(f64),
    Length(f64),
}

impl Group {
    pub fn quantity(&self) -> usize {
        self.rows.iter().map(Row::quantity).sum()
    }

    /// Its key among its document's groups: what it gathers.
    fn key(&self) -> egui::Id {
        egui::Id::unique("parts_list_group").with(format!("{:?}", self.kind))
    }
}

/// `rows` grouped by material and standard dimension: the materials by name, each by its
/// dimension; then the components bought, then the parts without material. A dimension is
/// matched `tolerance` near (mm: the document's precision); a row whose size is not known yet
/// goes by its material alone.
pub fn groups(doc: &Document, rows: Vec<Row>, tolerance: f64) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    for row in rows {
        let spec = row.material.and_then(|m| doc.material(m).ok()).map(|m| (m, &m.spec));
        let kind = match (row.article, spec) {
            (true, _) => GroupKind::Bought,
            (false, Some((m, Spec::Material { kind, .. }))) => {
                let (dim, fit) = row.dims.map_or((StdDim::None, Fit::Standard), |d| kind.standard(d, tolerance));
                GroupKind::Material { material: row.material.unwrap_or(Id(0)), name: m.name.clone(), dim, fit }
            }
            _ => GroupKind::None,
        };
        // An off-standard dimension at the precision shown: 17.02 and 16.98 one group.
        let same = |a: &GroupKind| match (a, &kind) {
            (GroupKind::Material { material: m, dim: d, fit: f, .. }, GroupKind::Material { material: n, dim: e, fit: g, .. }) => {
                m == n && f == g && same_dim(*d, *e, tolerance)
            }
            (a, b) => a == b,
        };
        let (category, cut) = category_of(spec.map(|(_, s)| s), row.article);
        let share = share_of(spec.map(|(_, s)| s), &kind, cut, &row, tolerance);
        match out.iter_mut().find(|g| same(&g.kind)) {
            Some(g) => {
                g.total = add(g.total, share.total);
                g.mass = sum(g.mass, share.mass);
                g.cost = sum(g.cost, share.cost);
                g.rows.push(row);
            }
            None => out.push(Group { kind, category, cut, rows: vec![row], total: share.total, mass: share.mass, cost: share.cost }),
        }
    }
    let text = skraft_tools::search::NameKey::new;
    let rank = |g: &Group| match &g.kind {
        GroupKind::Material { .. } => 0,
        GroupKind::Bought => 1,
        GroupKind::None => 2,
    };
    out.sort_by(|a, b| {
        rank(a).cmp(&rank(b)).then_with(|| match (&a.kind, &b.kind) {
            (GroupKind::Material { name: x, dim: d, .. }, GroupKind::Material { name: y, dim: e, .. }) => {
                text(x).cmp(&text(y)).then_with(|| dim_key(*d).partial_cmp(&dim_key(*e)).unwrap_or(Ordering::Equal))
            }
            _ => Ordering::Equal,
        })
    });
    out
}

/// A group's category and allowances (length, width), from its material's type.
fn category_of(spec: Option<&Spec>, article: bool) -> (Category, Option<[f64; 2]>) {
    let given = |l: f64, w: f64| (l != 0.0 || w != 0.0).then_some([l, w]);
    match spec {
        _ if article => (Category::Bought, None),
        Some(Spec::Material { kind: MaterialSpec::Solid { allowances: a, .. }, .. }) => (Category::Solid, given(a.length, a.width)),
        Some(Spec::Material { kind: MaterialSpec::Sheet { allowances: a, .. }, .. }) => (Category::Sheet, given(a.length, a.width)),
        Some(Spec::Material { kind: MaterialSpec::Profile { allowance, .. }, .. }) => (Category::Profile, given(*allowance, 0.0)),
        _ => (Category::Generic, None),
    }
}

impl Group {
    /// Its columns, as OpenCutList's per type: a sheet's thickness and a profile's section are
    /// its title's; the cutting dimensions (with the allowances) before the part's, when it has
    /// allowances; a bought item counted alone.
    pub fn columns(&self) -> Vec<Column> {
        let mut out = vec![Column::Name, Column::Quantity];
        let cut = self.cut.is_some();
        match self.category {
            Category::Bought => {}
            Category::Solid | Category::Sheet => {
                if cut {
                    out.extend([Column::CutLength, Column::CutWidth]);
                }
                out.extend([Column::Length, Column::Width]);
                if self.category == Category::Solid {
                    out.push(Column::Thickness);
                }
            }
            Category::Profile => {
                if cut {
                    out.push(Column::CutLength);
                }
                out.push(Column::Length);
            }
            Category::Generic => out.extend([Column::Length, Column::Width, Column::Thickness]),
        }
        out
    }
}

/// A category's band, OpenCutList's colours of its material types.
fn band(category: Category) -> egui::Color32 {
    match category {
        Category::Solid => egui::Color32::from_rgb(0x4c, 0xaf, 0x50),
        Category::Sheet => egui::Color32::from_rgb(0xed, 0xa2, 0x00),
        Category::Profile => egui::Color32::from_rgb(0xf5, 0x59, 0xac),
        Category::Bought => egui::Color32::from_rgb(0x55, 0x55, 0x55),
        Category::Generic => egui::Color32::from_rgb(0x7f, 0x7f, 0x7f),
    }
}

fn same_dim(a: StdDim, b: StdDim, tolerance: f64) -> bool {
    match (a, b) {
        (StdDim::None, StdDim::None) => true,
        (StdDim::Thickness(x), StdDim::Thickness(y)) => (x - y).abs() <= tolerance,
        (StdDim::Section([a, b]), StdDim::Section([c, d])) => (a - c).abs() <= tolerance && (b - d).abs() <= tolerance,
        _ => false,
    }
}

fn dim_key(d: StdDim) -> [f64; 2] {
    match d {
        StdDim::None => [0.0, 0.0],
        StdDim::Thickness(t) => [t, 0.0],
        StdDim::Section(s) => s,
    }
}

/// What a row adds to its group: its stock measure, mass and cost.
struct Share {
    total: Option<Total>,
    mass: Option<f64>,
    cost: Option<f64>,
}

/// A row's share of its group's totals, its occurrences' (docs/decisions/0064-material-standards-and-parts-list-groups.md):
/// the stock they take at their cutting dimensions (`cut`: the allowances along their length
/// and width) — a sheet's area at its thickness, solid wood's volume at its rough thickness, a
/// profile's length at its section, a generic part's own volume —, its mass and cost from the
/// material's densities and prices at the group's standard, the stock's dimensions bringing
/// each to a value per mm³ (a sheet's first format, a profile's first length, a generic part
/// its own box: a price per piece is a price per part).
fn share_of(spec: Option<&Spec>, kind: &GroupKind, cut: Option<[f64; 2]>, row: &Row, tolerance: f64) -> Share {
    let none = Share { total: None, mass: None, cost: None };
    let (Some([l, w, t]), Some(Spec::Material { kind: material, rates, .. })) = (row.dims, spec) else { return none };
    let n = row.quantity() as f64;
    let [cl, cw] = cut.map_or([l, w], |[a, b]| [l + a, w + b]);
    let std = match kind {
        GroupKind::Material { dim, .. } => *dim,
        _ => StdDim::None,
    };
    // The stock's measure, its key, its dimensions (thickness, width, length), the volume taken.
    let (total, key, stock, volume) = match (material, std) {
        (MaterialSpec::Sheet { formats, .. }, StdDim::Thickness(th)) => {
            let format = formats.first().copied();
            (Some(Total::Area(n * cl * cw)), Std::Thickness(th), [Some(th), format.map(|f| f[1]), format.map(|f| f[0])], n * cl * cw * th)
        }
        (MaterialSpec::Solid { .. }, StdDim::Thickness(rough)) => {
            (Some(Total::Volume(n * cl * cw * rough)), Std::Thickness(rough), [Some(rough), None, None], n * cl * cw * rough)
        }
        (MaterialSpec::Profile { lengths, .. }, StdDim::Section([sw, st])) => {
            (Some(Total::Length(n * cl)), Std::Section([sw, st]), [Some(st), Some(sw), lengths.first().copied()], n * cl * sw * st)
        }
        // A generic material: the part itself, its default value alone.
        _ => (None, Std::Thickness(t), [Some(t), Some(w), Some(l)], n * l * w * t),
    };
    Share {
        total,
        mass: rates.kg_per_mm3(key, None, tolerance, stock).map(|k| k * volume),
        cost: rates.price_per_mm3(key, None, tolerance, stock).map(|p| p * volume),
    }
}

fn sum(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x + y),
        (x, None) => x,
        (None, y) => y,
    }
}

fn add(a: Option<Total>, b: Option<Total>) -> Option<Total> {
    match (a, b) {
        (Some(Total::Area(x)), Some(Total::Area(y))) => Some(Total::Area(x + y)),
        (Some(Total::Volume(x)), Some(Total::Volume(y))) => Some(Total::Volume(x + y)),
        (Some(Total::Length(x)), Some(Total::Length(y))) => Some(Total::Length(x + y)),
        (a, None) => a,
        (None, b) => b,
        (a, _) => a,
    }
}

/// The document's precision, as a tolerance (mm): half its last decimal shown.
fn tolerance(units: &Units) -> f64 {
    0.5 * units.length.mm() / 10f64.powi(units.decimals.min(9) as i32)
}

/// A total in the document's system, its number and its unit apart (the summary's cell and its
/// column's header): m², m³, m — ft², ft³, ft in inches or feet.
fn total_value(total: Total, units: &Units) -> (String, String) {
    let imperial = matches!(units.length, skraft_model::LengthUnit::Inch | skraft_model::LengthUnit::Foot);
    let (unit, mm) = if imperial { ("ft", 304.8) } else { ("m", 1000.0) };
    // A volume in m³ is small: three decimals.
    let (value, power, decimals) = match total {
        Total::Area(a) => (a / (mm * mm), "²", 2),
        Total::Volume(v) => (v / (mm * mm * mm), "³", 3),
        Total::Length(l) => (l / mm, "", 2),
    };
    (skraft_i18n::number(&format!("{value:.decimals$}")), format!("{unit}{power}"))
}

/// A total's kind, its summary column: 0 area, 1 volume, 2 length.
fn total_kind(total: Total) -> usize {
    match total {
        Total::Area(_) => 0,
        Total::Volume(_) => 1,
        Total::Length(_) => 2,
    }
}

/// A standard dimension as shown: `18`, `45 x 70`.
fn dim_text(dim: StdDim, units: &Units) -> Option<String> {
    match dim {
        StdDim::None => None,
        StdDim::Thickness(t) => Some(units.format(t)),
        StdDim::Section([w, t]) => Some(format!("{} x {}", units.format(w), units.format(t))),
    }
}

/// The box of `assembly`'s parts in its axes, each part's box placed (its corners); none while
/// one's shape is not known yet. Empty: a point.
fn assembly_bounds(doc: &Document, assembly: Id, bounds: impl Fn(&Arc<Solid>) -> Option<(DVec3, DVec3)>) -> Option<(DVec3, DVec3)> {
    let (mut lo, mut hi) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
    for pp in doc.parts_below(assembly) {
        let (a, b) = bounds(&pp.shape)?;
        for k in 0..8 {
            let corner =
                DVec3::new(if k & 1 == 0 { a.x } else { b.x }, if k & 2 == 0 { a.y } else { b.y }, if k & 4 == 0 { a.z } else { b.z });
            let p = pp.transform.transform_point3(corner);
            (lo, hi) = (lo.min(p), hi.max(p));
        }
    }
    Some(if lo.x.is_finite() { (lo, hi) } else { (DVec3::ZERO, DVec3::ZERO) })
}

/// The columns a block may have, in their order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Column {
    #[default]
    Name,
    Quantity,
    /// The dimensions to cut: the part's and its material's allowances.
    CutLength,
    CutWidth,
    Length,
    Width,
    Thickness,
}

impl Column {
    fn label(self) -> String {
        match self {
            Column::Name => t!("parts_list.column.name"),
            Column::Quantity => t!("parts_list.column.quantity"),
            Column::CutLength => t!("parts_list.column.cut_length"),
            Column::CutWidth => t!("parts_list.column.cut_width"),
            Column::Length => t!("parts_list.column.length"),
            Column::Width => t!("parts_list.column.width"),
            Column::Thickness => t!("parts_list.column.thickness"),
        }
    }

    /// Its header: a length's says the unit when the document shows it.
    fn header(self, units: &Units) -> String {
        match self {
            Column::Name | Column::Quantity => self.label(),
            _ if units.symbol => t!("parts_list.column.with_unit", name = self.label(), unit = units.length.symbol()),
            _ => self.label(),
        }
    }

    fn numeric(self) -> bool {
        self != Column::Name
    }

    /// Which of a part's dimensions it shows, and whether with the allowance.
    fn dim(self) -> Option<(usize, bool)> {
        match self {
            Column::CutLength => Some((0, true)),
            Column::CutWidth => Some((1, true)),
            Column::Length => Some((0, false)),
            Column::Width => Some((1, false)),
            Column::Thickness => Some((2, false)),
            Column::Name | Column::Quantity => None,
        }
    }

    /// `a` before `b` by this column, ascending; equal ones by name, then as placed (a cutting
    /// dimension as the part's: one allowance for the block).
    fn order(self, a: &Row, b: &Row) -> Ordering {
        let dim = |r: &Row, k: usize| r.dims.map_or(f64::NEG_INFINITY, |d| d[k]);
        // As the navigator sorts names (docs/ui/interface.md#sorting): case and accents ignored,
        // numbers as numbers.
        let text = skraft_tools::search::NameKey::new;
        let by = match self.dim() {
            Some((k, _)) => dim(a, k).total_cmp(&dim(b, k)),
            None if self == Column::Quantity => a.quantity().cmp(&b.quantity()),
            None => Ordering::Equal,
        };
        by.then_with(|| text(&a.name).cmp(&text(&b.name)))
    }

    /// A row's cell, the group's allowances `cut` added for a cutting dimension.
    fn cell(self, row: &Row, cut: Option<[f64; 2]>, units: &Units) -> String {
        match self.dim() {
            Some((k, with)) => {
                row.dims.map_or_else(|| "—".to_owned(), |d| units.number(d[k] + if with { cut.map_or(0.0, |c| c[k]) } else { 0.0 }))
            }
            None if self == Column::Quantity => row.quantity().to_string(),
            None => row.name.clone(),
        }
    }
}

/// How the rows are sorted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort {
    pub column: Column,
    pub ascending: bool,
}

impl Default for Sort {
    fn default() -> Self {
        Sort { column: Column::Name, ascending: true }
    }
}

/// Sorts `rows` (stable: equal rows keep their order).
pub fn sort(rows: &mut [Row], s: Sort) {
    rows.sort_by(|a, b| {
        let o = s.column.order(a, b);
        if s.ascending { o } else { o.reverse() }
    });
}

/// A document's parts list as shown: its sort, its groups hidden, the block to scroll to, and
/// its groups kept for the history's revision (built again while a shape is not known yet: the
/// kernel is computing it).
#[derive(Default)]
pub struct PartsListState {
    pub sort: Sort,
    hidden: FastSet<egui::Id>,
    scroll_to: Option<egui::Id>,
    groups: Option<(u64, Sort, Vec<Group>)>,
}

impl PartsListState {
    fn groups(&mut self, editor: &Editor) -> &[Group] {
        let revision = editor.history().revision();
        let fresh = self.groups.as_ref().is_some_and(|(r, s, groups)| {
            *r == revision && *s == self.sort && groups.iter().flat_map(|g| &g.rows).all(|r| r.dims.is_some())
        });
        if !fresh {
            let scene = editor.scene();
            let doc = editor.document();
            let rows = rows(doc, |shape| scene.bounds_of(shape).or_else(|| shape.vertex_bounds()));
            let mut groups = groups(doc, rows, tolerance(&doc.settings().units));
            for g in &mut groups {
                sort(&mut g.rows, self.sort);
            }
            self.groups = Some((revision, self.sort, groups));
        }
        self.groups.as_ref().map_or(&[], |(_, _, groups)| groups)
    }
}

/// Is any of `row`'s occurrences selected: picked at any depth, or under an occurrence
/// selected in the context edited?
fn lit(editor: &Editor, row: &Row) -> bool {
    let context = editor.context();
    let (selection, deep) = (editor.selection(), editor.deep_selection());
    // The occurrence of the context's assembly a part is placed under: the next one of its
    // chain after the context's.
    let under = |p: &EntityPath| p.occurrences.starts_with(context).then(|| p.occurrences.get(context.len()).copied().unwrap_or(p.entity));
    row.paths.iter().any(|p| {
        deep.iter().any(|d| d.occurrences == p.occurrences && d.entity == p.entity) || under(p).is_some_and(|id| selection.contains(&id))
    })
}

const ROW_HEIGHT: f32 = 22.0;
/// A table's header row: a little taller than its rows.
const HEADER_HEIGHT: f32 = 28.0;
/// The room between two blocks (points).
const GAP: f32 = 10.0;
const QUANTITY_WIDTH: f32 = 56.0;
const NAME_WIDTH: f32 = 120.0;
/// The room between a number and its column's right border (points).
const CELL_PAD: f32 = 4.0;

/// A group's title: its material and dimension (« CP Bouleau / 18 »), else what it gathers.
fn title(g: &Group, units: &Units) -> (String, Option<String>) {
    match &g.kind {
        GroupKind::Material { name, dim, .. } => (name.clone(), dim_text(*dim, units)),
        GroupKind::Bought => (t!("parts_list.group.bought"), None),
        GroupKind::None => (t!("panel.materials.none_material"), None),
    }
}

/// The eye that hides a group or shows it again, published as `handle`.
fn eye(ui: &mut egui::Ui, key: egui::Id, hidden: &mut FastSet<egui::Id>, handle: String) {
    let shown = !hidden.contains(&key);
    let (icon, tip) = if shown {
        (crate::kit::icons::EYE, t!("parts_list.group.hide_tip"))
    } else {
        (crate::kit::icons::EYE_OFF, t!("parts_list.group.show_tip"))
    };
    let r = crate::kit::widgets::IconButton::new(icon, 18.0, 14.0).show(ui).tip(tip);
    crate::kit::handles::publish(|| handle, r.rect);
    if r.clicked() {
        if shown {
            hidden.insert(key);
        } else {
            hidden.remove(&key);
        }
    }
}

/// The parts list of the shown document, filling `ui`: the summary of its groups, then a block
/// per group, one narrower than its columns scrolled sideways on its own. With `sideways` (a
/// phone's, docs/ui/touch.md), the whole list as wide as its widest block, scrolled both ways.
pub fn ui(ui: &mut egui::Ui, editor: &Editor, state: &mut PartsListState, sideways: bool, actions: &mut Vec<Action>) {
    let units = editor.document().settings().units.clone();
    let mut sort = state.sort;
    let mut hidden = std::mem::take(&mut state.hidden);
    let mut scroll_to = state.scroll_to.take();
    let groups = state.groups(editor);
    if groups.is_empty() {
        ui.centered_and_justified(|ui| ui.weak(t!("parts_list.empty")));
        state.hidden = hidden;
        return;
    }
    let font = egui::TextStyle::Body.resolve(ui.style());
    let painter = ui.painter().clone();
    let width = |text: String| painter.layout_no_wrap(text, font.clone(), egui::Color32::WHITE).size().x;
    // The widest number at these decimals, rounded; not measured on the rows, at every frame.
    let numbers = width(format!("{}00000,{}", skraft_model::APPROX, "0".repeat(units.decimals.max(1) as usize)));
    // A header's room: its text and the sort's chevron.
    let dim_width_of = |header: String| numbers.max(width(header) + 14.0).max(56.0) + 4.0 + CELL_PAD;
    let dim_width = |c: Column| dim_width_of(c.header(&units));
    let spacing = ui.spacing().item_spacing.x;
    // A block's least width: its columns', the band and the margins.
    let least = |g: &Group| {
        let columns = g.columns();
        let dims: f32 = columns.iter().filter(|c| c.dim().is_some()).map(|c| dim_width(*c)).sum();
        NAME_WIDTH + QUANTITY_WIDTH + dims + (columns.len() as f32 + 1.0) * spacing + 16.0
    };
    // A phone's (docs/ui/touch.md): the whole list as wide as its widest block, scrolled both
    // ways, the drag of a finger the area's; else each block too wide scrolls on its own.
    let widest = groups.iter().map(&least).fold(0.0, f32::max);
    let area = if sideways { egui::ScrollArea::both() } else { egui::ScrollArea::vertical() };
    let area = area.id_salt("parts_list").auto_shrink(false).scroll_source(egui::scroll_area::ScrollSource::ALL);
    area.show(ui, |ui| {
        if sideways {
            ui.set_width(widest.max(ui.available_width()));
        }
        summary(ui, editor, groups, &units, &dim_width_of, &mut hidden, &mut scroll_to);
        let first = groups.iter().position(|g| !hidden.contains(&g.key()));
        for (k, g) in groups.iter().enumerate() {
            ui.add_space(GAP);
            let key = g.key();
            let dimmed = hidden.contains(&key);
            // The title's actions apart: both closures cannot hold `actions`.
            let mut added = Vec::new();
            let r = crate::kit::widgets::band_block(
                ui,
                Some(band(g.category)),
                if dimmed { crate::kit::widgets::BlockLook::Dimmed } else { crate::kit::widgets::BlockLook::Plain },
                |ui| block_title(ui, editor, g, k, &units, &mut hidden, &mut added),
                |ui| {
                    let least = least(g);
                    if ui.available_width() < least {
                        egui::ScrollArea::horizontal().id_salt(("parts_list_block_scroll", k)).show(ui, |ui| {
                            ui.set_width(least);
                            block_table(ui, editor, g, k, first == Some(k), &units, &dim_width, &mut sort, actions)
                        });
                    } else {
                        block_table(ui, editor, g, k, first == Some(k), &units, &dim_width, &mut sort, actions)
                    }
                },
            );
            actions.extend(added);
            crate::kit::handles::publish(|| format!("parts_list_block:{k}"), r.rect);
            if scroll_to == Some(key) {
                r.scroll_to_me(Some(Align::TOP));
                scroll_to = None;
            }
        }
        ui.add_space(GAP);
    });
    state.sort = sort;
    state.hidden = hidden;
    state.scroll_to = scroll_to;
}

/// The summary: a row per group, its title and at its right its mini-tools (to its block, its
/// eye), its count, its total in its column (area, volume, length: those the groups have); a
/// click on the row goes to its block, as its first mini-tool.
fn summary(
    ui: &mut egui::Ui,
    editor: &Editor,
    groups: &[Group],
    units: &Units,
    width_of: &dyn Fn(String) -> f32,
    hidden: &mut FastSet<egui::Id>,
    scroll_to: &mut Option<egui::Id>,
) {
    let heading = |ui: &mut egui::Ui| {
        ui.label(bold(ui, &t!("parts_list.summary")));
    };
    // The totals' columns the groups need, each its header with its unit.
    let mut kinds: Vec<(usize, String)> = Vec::new();
    for g in groups {
        if let Some(t) = g.total
            && !kinds.iter().any(|(k, _)| *k == total_kind(t))
        {
            let unit = total_value(t, units).1;
            let header = match t {
                Total::Area(_) => t!("parts_list.summary_column.area", unit = unit),
                Total::Volume(_) => t!("parts_list.summary_column.volume", unit = unit),
                Total::Length(_) => t!("parts_list.summary_column.length", unit = unit),
            };
            kinds.push((total_kind(t), header));
        }
    }
    kinds.sort_by_key(|(k, _)| *k);
    // The mass and the cost, when a group has them; their totals in a last row.
    let has_mass = groups.iter().any(|g| g.mass.is_some());
    let has_cost = groups.iter().any(|g| g.cost.is_some());
    let currency = editor.document().settings().currency.symbol().to_owned();
    let mut extra: Vec<String> = Vec::new();
    if has_mass {
        extra.push(t!("parts_list.summary_column.mass"));
    }
    if has_cost {
        extra.push(t!("parts_list.summary_column.cost", currency = currency));
    }
    let totals_row = has_mass || has_cost;
    let rows = groups.len() + usize::from(totals_row);
    let money = |x: f64| skraft_i18n::number(&format!("{x:.2}"));
    let last_col = kinds.len() + extra.len() + 1;
    // Its least width: its columns'; narrower, it scrolls sideways on its own, as a block.
    let spacing = ui.spacing().item_spacing.x;
    let least = NAME_WIDTH
        + 48.0
        + QUANTITY_WIDTH
        + kinds.iter().map(|(_, h)| h).chain(&extra).map(|h| width_of(h.clone())).sum::<f32>()
        + (kinds.len() + extra.len() + 2) as f32 * spacing
        + 16.0;
    let mut table =
        |ui: &mut egui::Ui| {
            let clip = ui.clip_rect();
            let mut table = TableBuilder::new(ui)
                .id_salt("parts_list_summary")
                .vscroll(false)
                .striped(false)
                .resizable(false)
                .sense(Sense::click())
                .cell_layout(Layout::left_to_right(Align::Center))
                .column(TableColumn::remainder().at_least(NAME_WIDTH + 48.0).clip(true))
                .column(TableColumn::exact(QUANTITY_WIDTH));
            for header in kinds.iter().map(|(_, h)| h).chain(&extra) {
                table = table.column(TableColumn::exact(width_of(header.clone())));
            }
            table
                .header(HEADER_HEIGHT, |mut header| {
                    let mut titles = vec![t!("parts_list.summary_column.group"), t!("parts_list.column.quantity")];
                    titles.extend(kinds.iter().map(|(_, h)| h.clone()));
                    titles.extend(extra.iter().cloned());
                    for (i, text) in titles.into_iter().enumerate() {
                        header.col(|ui| {
                            grid(ui, clip, i == last_col, false);
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                // Centred but the groups' column, as the blocks' headers.
                                if i > 0 {
                                    centre(ui, &text, 0.0);
                                }
                                ui.add(egui::Label::new(egui::RichText::new(text).strong()).selectable(false));
                            });
                        });
                    }
                })
                .body(|body| {
                    body.rows(ROW_HEIGHT, rows, |mut row| {
                        let k = row.index();
                        let bottom = k + 1 == rows;
                        // The totals' row: the mass and the cost summed, in bold.
                        if k == groups.len() {
                            let total = |f: fn(&Group) -> Option<f64>| groups.iter().filter_map(f).sum::<f64>();
                            let mut cells = vec![(t!("parts_list.summary_total"), false), (String::new(), true)];
                            cells.extend(kinds.iter().map(|_| (String::new(), true)));
                            if has_mass {
                                cells.push((money(total(|g| g.mass)), true));
                            }
                            if has_cost {
                                cells.push((money(total(|g| g.cost)), true));
                            }
                            let n = cells.len();
                            for (i, (text, right)) in cells.into_iter().enumerate() {
                                row.col(|ui| {
                                    grid(ui, clip, i + 1 == n, true);
                                    let layout =
                                        if right { Layout::right_to_left(Align::Center) } else { Layout::left_to_right(Align::Center) };
                                    ui.with_layout(layout, |ui| {
                                        ui.add_space(CELL_PAD);
                                        ui.add(egui::Label::new(bold(ui, &text)).selectable(false));
                                    });
                                });
                            }
                            return;
                        }
                        let g = &groups[k];
                        let key = g.key();
                        let shown = !hidden.contains(&key);
                        let ink = |text: String| if shown { egui::RichText::new(text) } else { egui::RichText::new(text).weak() };
                        row.col(|ui| {
                            grid(ui, clip, false, bottom);
                            // Its mini-tools at the cell's right end: to its block, its eye.
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                eye(ui, key, hidden, format!("parts_list_eye:{k}"));
                                let go = crate::kit::widgets::IconButton::new(crate::kit::icons::ARROW_DOWN, 18.0, 14.0)
                                    .show(ui)
                                    .tip(t!("parts_list.group.go_tip"));
                                crate::kit::handles::publish(|| format!("parts_list_go:{k}"), go.rect);
                                if go.clicked() {
                                    *scroll_to = Some(key);
                                }
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    swatch(ui, editor, g);
                                    // Before the title, which may be cut: never over the tools.
                                    if matches!(g.kind, GroupKind::Material { fit: Fit::Off, .. }) {
                                        warning(ui, t!("parts_list.group.off_tip"));
                                    }
                                    let (name, dim) = title(g, units);
                                    let text = dim.map_or(name.clone(), |d| t!("parts_list.group.title", material = name, dim = d));
                                    let r = ui.add(egui::Label::new(ink(text)).selectable(false).truncate());
                                    crate::kit::handles::publish(|| format!("parts_list_summary:{k}"), r.rect);
                                });
                            });
                        });
                        let mut cells = vec![g.quantity().to_string()];
                        cells.extend(kinds.iter().map(|(kind, _)| {
                            g.total.filter(|t| total_kind(*t) == *kind).map_or(String::new(), |t| total_value(t, units).0)
                        }));
                        if has_mass {
                            cells.push(g.mass.map_or(String::new(), money));
                        }
                        if has_cost {
                            cells.push(g.cost.map_or(String::new(), money));
                        }
                        let n = cells.len();
                        for (i, text) in cells.into_iter().enumerate() {
                            row.col(|ui| {
                                grid(ui, clip, i + 1 == n, bottom);
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.add_space(CELL_PAD);
                                    ui.add(egui::Label::new(ink(text)).selectable(false));
                                });
                            });
                        }
                        // A click on the row, but on a mini-tool: to its block, the default tool.
                        let response = row.response().on_hover_cursor(egui::CursorIcon::PointingHand);
                        if response.clicked() {
                            *scroll_to = Some(key);
                        }
                    });
                });
        };
    let body = |ui: &mut egui::Ui| {
        if ui.available_width() < least {
            egui::ScrollArea::horizontal().id_salt("parts_list_summary_scroll").show(ui, |ui| {
                ui.set_width(least);
                table(ui)
            });
        } else {
            table(ui)
        }
    };
    let r = crate::kit::widgets::band_block(ui, None, crate::kit::widgets::BlockLook::Strong, heading, body);
    crate::kit::handles::publish(|| "parts_list_summary".to_owned(), r.rect);
}

/// A cell's borders, as OpenCutList's tables, rather than striped rows: a line under it but
/// for the last row (`bottom`: the block's frame closes it) and, but for the last column, one
/// at its right, in the outlines' colour, within `clip` (the list's view).
fn grid(ui: &egui::Ui, clip: egui::Rect, last: bool, bottom: bool) {
    let r = ui.max_rect();
    let gap = ui.spacing().item_spacing / 2.0;
    let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
    let painter = ui.ctx().layer_painter(ui.layer_id()).with_clip_rect(clip);
    let (left, right) = (r.left() - gap.x, r.right() + gap.x);
    let low = r.bottom() + gap.y;
    if !bottom {
        painter.hline(left..=right, low, stroke);
    }
    if !last {
        painter.vline(right, (r.top() - gap.y)..=if bottom { r.bottom() } else { low }, stroke);
    }
}

/// The room before a header's `text` and what follows it (`extra` wide: the sort's chevron)
/// that centres them in the cell.
fn centre(ui: &mut egui::Ui, text: &str, extra: f32) {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let width = ui.painter().layout_no_wrap(text.to_owned(), font, egui::Color32::WHITE).size().x + extra;
    ui.add_space(((ui.available_width() - width) / 2.0).max(0.0));
}

/// `text` in the bold of the titles (the kit's semibold, at the body's size).
fn bold(ui: &egui::Ui, text: &str) -> egui::RichText {
    let size = egui::TextStyle::Body.resolve(ui.style()).size;
    egui::RichText::new(text).font(crate::kit::style::semibold(size))
}

/// A group's mark before its title, its texts lined up: its material's swatch; the « Aucune »
/// swatch without material, the bought mark for the bought items.
fn swatch(ui: &mut egui::Ui, editor: &Editor, g: &Group) {
    let (rect, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
    let materials = crate::workspaces::common::cards::materials::paint_material;
    match &g.kind {
        GroupKind::Material { material, .. } => materials(ui, editor.document(), rect, *material, 2.0),
        GroupKind::None => crate::workspaces::common::cards::materials::paint_none(ui, rect, ui.visuals().weak_text_color(), 2.0),
        GroupKind::Bought => {
            egui::Image::new(crate::kit::icons::BOUGHT).tint(ui.visuals().text_color()).paint_at(ui, rect.expand(1.0));
        }
    }
}

/// The warning mark, `tip` under the pointer.
fn warning(ui: &mut egui::Ui, tip: String) {
    let (rect, mark) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
    egui::Image::new(crate::kit::icons::WARNING).tint(ui.visuals().warn_fg_color).paint_at(ui, rect);
    mark.on_hover_text(tip);
}

/// A block's title: its eye first, its swatch, its material and dimension in bold (off
/// standard: the dimension in the warning's colour, « non standard » and « Ajouter »); its count
/// and total are the summary's.
fn block_title(
    ui: &mut egui::Ui,
    editor: &Editor,
    g: &Group,
    k: usize,
    units: &Units,
    hidden: &mut FastSet<egui::Id>,
    actions: &mut Vec<Action>,
) {
    eye(ui, g.key(), hidden, format!("parts_list_hide:{k}"));
    swatch(ui, editor, g);
    let (name, dim) = title(g, units);
    let r = ui.add(egui::Label::new(bold(ui, &name)).selectable(false));
    crate::kit::handles::publish(|| format!("parts_list_group:{k}"), r.rect);
    let off = matches!(g.kind, GroupKind::Material { fit: Fit::Off, .. });
    if let Some(d) = &dim {
        let text = bold(ui, &format!("/ {d}"));
        ui.label(if off { text.color(ui.visuals().warn_fg_color) } else { text });
    }
    if let GroupKind::Material { material, dim: std, fit: Fit::Off, name } = &g.kind {
        let (flag, tip) = match std {
            StdDim::Section(_) => (
                t!("parts_list.group.off_section"),
                t!("parts_list.group.add_section_tip", dim = dim.clone().unwrap_or_default(), material = name),
            ),
            _ => (
                t!("parts_list.group.off_thickness"),
                t!("parts_list.group.add_thickness_tip", dim = dim.clone().unwrap_or_default(), material = name),
            ),
        };
        ui.label(egui::RichText::new(flag).color(ui.visuals().warn_fg_color).small());
        let spec = editor.document().material(*material).ok().and_then(|m| match &m.spec {
            Spec::Material { kind, .. } => Some(kind.with_standard(*std)),
            _ => None,
        });
        if let Some(spec) = spec {
            let add =
                crate::kit::widgets::TextButton::new(t!("parts_list.group.add")).icon(crate::kit::icons::ADD).small().show(ui).tip(tip);
            crate::kit::handles::publish(|| format!("parts_list_add:{k}"), add.rect);
            if add.clicked() {
                actions.push(Action::Apply(Operation::SetMaterialSpec { material: *material, spec: TypeSpec::Material(spec) }));
            }
        }
    }
}

/// A block's table: its columns (its category's), the sort shared by every block (a header
/// clicked sorts them all), its rows, a cutting dimension in bold.
#[allow(clippy::too_many_arguments)]
fn block_table(
    ui: &mut egui::Ui,
    editor: &Editor,
    g: &Group,
    k: usize,
    first: bool,
    units: &Units,
    dim_width: &dyn Fn(Column) -> f32,
    sort: &mut Sort,
    actions: &mut Vec<Action>,
) {
    let columns = g.columns();
    let clip = ui.clip_rect();
    let last = columns.len() - 1;
    let mut table = TableBuilder::new(ui)
        .id_salt(("parts_list_block", k))
        .vscroll(false)
        .striped(false)
        .resizable(false)
        .sense(Sense::click())
        .cell_layout(Layout::left_to_right(Align::Center));
    for c in &columns {
        table = table.column(match c {
            Column::Name => TableColumn::remainder().at_least(NAME_WIDTH).clip(true),
            Column::Quantity => TableColumn::exact(QUANTITY_WIDTH),
            _ => TableColumn::exact(dim_width(*c)),
        });
    }
    table
        .header(HEADER_HEIGHT, |mut header| {
            for (i, c) in columns.iter().enumerate() {
                let c = *c;
                header.col(|ui| {
                    grid(ui, clip, i == last, false);
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        let shown = sort.column == c;
                        // Centred but the name, the sort's chevron with it.
                        if c.numeric() {
                            centre(ui, &c.header(units), if shown { 12.0 + ui.spacing().item_spacing.x } else { 0.0 });
                        }
                        let ink = if shown { ui.visuals().strong_text_color() } else { ui.visuals().text_color() };
                        let label = egui::Label::new(egui::RichText::new(c.header(units)).color(ink).strong())
                            .sense(Sense::click())
                            .selectable(false);
                        let response = ui.add(label);
                        let name = format!("{c:?}").to_lowercase();
                        crate::kit::handles::publish(|| format!("parts_list_header:{k}:{name}"), response.rect);
                        if first {
                            crate::kit::handles::publish(|| format!("parts_list_header:{name}"), response.rect);
                        }
                        if shown {
                            let (rect, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                            // Up: ascending.
                            let angle = if sort.ascending { std::f32::consts::PI } else { 0.0 };
                            crate::kit::icons::chevron(ui, rect.center(), 10.0, ink, angle);
                        }
                        if response.clicked() {
                            *sort = if shown {
                                Sort { ascending: !sort.ascending, ..*sort }
                            } else {
                                Sort { column: c, ascending: !c.numeric() }
                            };
                        }
                    });
                });
            }
        })
        .body(|body| {
            body.rows(ROW_HEIGHT, g.rows.len(), |mut row| {
                let bottom = row.index() + 1 == g.rows.len();
                let r = &g.rows[row.index()];
                row.set_selected(lit(editor, r));
                for (i, c) in columns.iter().enumerate() {
                    let c = *c;
                    row.col(|ui| {
                        grid(ui, clip, i == last, bottom);
                        if c == Column::Name {
                            if r.suspect {
                                warning(ui, t!("parts_list.suspect_tip"));
                            }
                            ui.add(egui::Label::new(&r.name).selectable(false).truncate());
                            return;
                        }
                        let text = egui::RichText::new(c.cell(r, g.cut, units));
                        let text = if c.dim().is_some_and(|(_, cut)| cut) { text.strong() } else { text };
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add_space(CELL_PAD);
                            ui.add(egui::Label::new(text).selectable(false))
                        });
                    });
                }
                let response = row.response();
                crate::kit::handles::publish(|| format!("parts_list_row:{}", r.component.0), response.rect);
                if response.clicked() {
                    actions.push(Action::SelectParts(r.paths.clone()));
                }
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use skraft_model::{History, Operation, Primitive, Source};

    fn part_row<'a>(rows: &'a [Row], name: &str) -> &'a Row {
        rows.iter().find(|r| r.name == name).unwrap_or_else(|| panic!("no row {name}: {rows:?}"))
    }

    #[test]
    fn one_row_per_part_and_material_its_occurrences_counted() {
        let mut h = History::new(Document::new());
        let root = h.document().root();
        let add = |h: &mut History, p: Primitive| {
            let applied = h
                .apply(Operation::AddPrimitive { context: root, primitive: p, placement: glam::DAffine3::IDENTITY, material: None })
                .unwrap();
            applied.created[0]
        };
        let a = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(18.0, 600.0, 400.0) });
        let _b = add(&mut h, Primitive::Box { origin: DVec3::new(0.0, 0.0, 500.0), size: DVec3::new(50.0, 50.0, 700.0) });
        h.apply(Operation::Duplicate { context: root, entities: vec![a], transform: glam::DAffine3::from_translation(DVec3::X * 100.0) })
            .unwrap();
        let doc = h.document();
        let rows = rows(doc, |s| s.vertex_bounds());
        assert_eq!(rows.len(), 2, "{rows:?}");
        let shelf = &rows[0];
        assert_eq!(shelf.quantity(), 2, "the copy shares its part");
        assert_eq!(shelf.dims, Some([18.0, 600.0, 400.0]), "along its axes");
        assert_eq!(rows[1].quantity(), 1);
        assert_eq!(rows[1].dims, Some([50.0, 50.0, 700.0]));
        let _ = part_row(&rows, &shelf.name);
    }

    #[test]
    fn a_component_bought_is_one_row_an_existing_one_none() {
        let mut h = History::new(Document::new());
        let root = h.document().root();
        let add = |h: &mut History, at: DVec3, size: DVec3| {
            let primitive = Primitive::Box { origin: at, size };
            let op = Operation::AddPrimitive { context: root, primitive, placement: glam::DAffine3::IDENTITY, material: None };
            h.apply(op).unwrap().created[0]
        };
        let shelf = add(&mut h, DVec3::ZERO, DVec3::new(18.0, 600.0, 400.0));
        let rail = add(&mut h, DVec3::new(100.0, 0.0, 0.0), DVec3::new(10.0, 400.0, 40.0));
        let runner = add(&mut h, DVec3::new(110.0, 0.0, 0.0), DVec3::new(5.0, 350.0, 30.0));
        let wall = add(&mut h, DVec3::new(-100.0, 0.0, 0.0), DVec3::new(50.0, 2000.0, 2500.0));
        let slide = h.apply(Operation::MakeAssembly { context: root, entities: vec![rail, runner], name: None }).unwrap().created[0];
        h.apply(Operation::Duplicate {
            context: root,
            entities: vec![slide],
            transform: glam::DAffine3::from_translation(DVec3::Z * 100.0),
        })
        .unwrap();
        let component = |h: &History, o: Id| h.document().assembly(root).unwrap().occurrence(o).unwrap().component;
        let (slide_c, wall_c, shelf_c) = (component(&h, slide), component(&h, wall), component(&h, shelf));
        assert_eq!(rows(h.document(), |s| s.vertex_bounds()).len(), 4, "made: every part");
        h.apply(Operation::SetSource { component: slide_c, source: Source::Bought }).unwrap();
        h.apply(Operation::SetSource { component: wall_c, source: Source::Existing }).unwrap();
        let rows = rows(h.document(), |s| s.vertex_bounds());
        assert_eq!(rows.iter().map(|r| r.component).collect::<Vec<_>>(), [shelf_c, slide_c], "{rows:?}");
        let slide_row = &rows[1];
        assert!(slide_row.article && slide_row.material.is_none());
        assert_eq!(slide_row.quantity(), 2);
        assert_eq!(slide_row.dims, Some([15.0, 400.0, 40.0]), "its parts' box");
        let refused = h.apply(Operation::SetSource { component: root, source: Source::Bought });
        assert!(matches!(refused, Err(skraft_model::Error::Invalid(skraft_model::Refusal::RootSource))));
    }

    #[test]
    fn rows_grouped_by_material_and_standard() {
        use skraft_model::{Allowance2, MaterialKind, Scope};
        let mut h = History::new(Document::new());
        let root = h.document().root();
        let add = |h: &mut History, at: f64, size: DVec3| {
            let primitive = Primitive::Box { origin: DVec3::new(at, 0.0, 0.0), size };
            let op = Operation::AddPrimitive { context: root, primitive, placement: glam::DAffine3::IDENTITY, material: None };
            h.apply(op).unwrap().created[0]
        };
        let shelf = add(&mut h, 0.0, DVec3::new(800.0, 300.0, 18.0));
        let side = add(&mut h, 1000.0, DVec3::new(700.0, 300.0, 17.98));
        let back = add(&mut h, 2000.0, DVec3::new(800.0, 700.0, 10.0));
        let post = add(&mut h, 3000.0, DVec3::new(900.0, 40.0, 45.0));
        let _loose = add(&mut h, 4000.0, DVec3::new(10.0, 10.0, 10.0));
        let birch = h
            .apply(Operation::AddMaterial {
                name: "CP Bouleau".into(),
                color: [1, 2, 3],
                kind: None,
                spec: Some(TypeSpec::Material(MaterialSpec::Sheet {
                    thicknesses: vec![15.0, 18.0],
                    formats: vec![],
                    allowances: Allowance2::default(),
                    directed: false,
                })),
            })
            .unwrap()
            .material
            .unwrap();
        let pine = h
            .apply(Operation::AddMaterial { name: "Tasseau".into(), color: [1, 2, 3], kind: Some(MaterialKind::Profile), spec: None })
            .unwrap()
            .material
            .unwrap();
        let paint = |h: &mut History, o: Id, m: Id| {
            let targets = vec![EntityPath::new(Vec::new(), o)];
            h.apply(Operation::PaintParts { targets, layer: skraft_model::Family::Material, material: Some(m), scope: Scope::All })
                .unwrap();
        };
        for o in [shelf, side, back] {
            paint(&mut h, o, birch);
        }
        paint(&mut h, post, pine);
        let doc = h.document();
        let groups = groups(doc, rows(doc, |s| s.vertex_bounds()), 0.5);
        let shown: Vec<(GroupKind, usize, Option<Total>)> = groups.iter().map(|g| (g.kind.clone(), g.quantity(), g.total)).collect();
        let birch_at = |dim, fit| GroupKind::Material { material: birch, name: "CP Bouleau".into(), dim, fit };
        assert_eq!(
            shown,
            [
                (birch_at(StdDim::Thickness(10.0), Fit::Off), 1, Some(Total::Area(800.0 * 700.0))),
                (birch_at(StdDim::Thickness(18.0), Fit::Standard), 2, Some(Total::Area(800.0 * 300.0 + 700.0 * 300.0))),
                (
                    GroupKind::Material {
                        material: pine,
                        name: "Tasseau".into(),
                        dim: StdDim::Section([40.0, 45.0]),
                        fit: Fit::Undeclared
                    },
                    1,
                    Some(Total::Length(900.0))
                ),
                (GroupKind::None, 1, None),
            ],
            "17.98 within the precision of 18; 10 off; a profile without standards by its section"
        );
        assert!(groups[2].rows[0].suspect, "its thickness, 45, past its width, 40");
        assert_eq!(total_value(Total::Area(2.5e6), &Units::default()), (skraft_i18n::number("2.50"), "m²".to_owned()));
    }

    #[test]
    fn a_length_header_says_the_unit_when_the_document_shows_it() {
        let mut units = Units { length: skraft_model::LengthUnit::Inch, ..Default::default() };
        assert_eq!(Column::Length.header(&units), Column::Length.label());
        units.symbol = true;
        assert!(Column::Length.header(&units).ends_with("(in)"));
        assert_eq!(Column::Quantity.header(&units), Column::Quantity.label());
    }

    #[test]
    fn rows_sort_by_a_column_then_by_name() {
        let row = |name: &str, dims: [f64; 3], n: usize, material: Option<&str>| Row {
            component: Id(0),
            material: None,
            name: name.into(),
            material_name: material.map(str::to_owned),
            article: false,
            dims: Some(dims),
            paths: vec![EntityPath::new(Vec::new(), Id(1)); n],
            suspect: false,
        };
        let mut rows = vec![
            row("b", [100.0, 50.0, 18.0], 1, Some("Pin")),
            row("A", [300.0, 50.0, 18.0], 4, None),
            row("c", [200.0, 60.0, 22.0], 2, Some("Chêne")),
        ];
        let names = |rows: &[Row]| rows.iter().map(|r| r.name.clone()).collect::<Vec<_>>();
        sort(&mut rows, Sort::default());
        assert_eq!(names(&rows), ["A", "b", "c"], "case ignored");
        sort(&mut rows, Sort { column: Column::Length, ascending: false });
        assert_eq!(names(&rows), ["A", "c", "b"]);
        sort(&mut rows, Sort { column: Column::Quantity, ascending: true });
        assert_eq!(names(&rows), ["b", "c", "A"]);
        // Accents ignored, numbers as numbers (docs/ui/interface.md#sorting).
        let mut rows = vec![row("Pièce#10", [1.0; 3], 1, None), row("Étagère", [1.0; 3], 1, None), row("piece#2", [1.0; 3], 1, None)];
        sort(&mut rows, Sort::default());
        assert_eq!(names(&rows), ["Étagère", "piece#2", "Pièce#10"]);
    }
}
