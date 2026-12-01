//! The parts list, the stage of the « Liste des pièces » workspace (docs/ui/parts-list.md): one
//! row per part made and component bought placed in the model, its material, its dimensions (its
//! final B-rep's box along its red, green and blue axes) and how many are placed; grouped by
//! material and standard dimension, each group folded or not, its total and, off standard, its
//! flag and « Ajouter » (docs/decisions/0064-material-standards-and-parts-list-groups.md);
//! sorted within its group by a column's header; a row chosen selects its occurrences in the
//! view, one selected in the view lights its row.

use std::cmp::Ordering;
use std::sync::Arc;

use egui::{Align, Layout, Sense, vec2};
use egui_extras::{Column as TableColumn, TableBuilder};
use glam::DVec3;
use skraft_i18n::t;
use skraft_model::kernel::Solid;
use skraft_model::{
    ComponentKind, Document, EntityPath, FastMap, FastSet, Fit, Id, MaterialSpec, Operation, Spec, StdDim, TypeSpec, Units,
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

/// A group of rows, in the order shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub kind: GroupKind,
    pub rows: Vec<Row>,
    /// What it takes, its stock's measure: a sheet's area, solid wood's volume (at its rough
    /// thickness), a profile's length (mm², mm³, mm); none for what is counted by the piece.
    pub total: Option<Total>,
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
        let measure = total_of(spec.map(|(_, s)| s), &kind, &row);
        match out.iter_mut().find(|g| same(&g.kind)) {
            Some(g) => {
                g.total = add(g.total, measure);
                g.rows.push(row);
            }
            None => out.push(Group { kind, rows: vec![row], total: measure }),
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

/// A row's share of its group's total: its occurrences' area, volume or length.
fn total_of(spec: Option<&Spec>, kind: &GroupKind, row: &Row) -> Option<Total> {
    let [l, w, t] = row.dims?;
    let n = row.quantity() as f64;
    let rough = match kind {
        GroupKind::Material { dim: StdDim::Thickness(x), .. } => *x,
        _ => t,
    };
    match spec? {
        Spec::Material { kind: MaterialSpec::Sheet { .. }, .. } => Some(Total::Area(n * l * w)),
        Spec::Material { kind: MaterialSpec::Solid { .. }, .. } => Some(Total::Volume(n * l * w * rough)),
        Spec::Material { kind: MaterialSpec::Profile { .. }, .. } => Some(Total::Length(n * l)),
        _ => None,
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

/// A total in the document's system: m², m³, m — ft², ft³, ft in inches or feet.
fn total_text(total: Total, units: &Units) -> String {
    let imperial = matches!(units.length, skraft_model::LengthUnit::Inch | skraft_model::LengthUnit::Foot);
    let (unit, mm) = if imperial { ("ft", 304.8) } else { ("m", 1000.0) };
    let (value, power) = match total {
        Total::Area(a) => (a / (mm * mm), "²"),
        Total::Volume(v) => (v / (mm * mm * mm), "³"),
        Total::Length(l) => (l / mm, ""),
    };
    format!("{} {unit}{power}", skraft_i18n::number(&format!("{value:.2}")))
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

/// The columns, in their order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Column {
    #[default]
    Name,
    Material,
    Length,
    Width,
    Thickness,
    Quantity,
}

impl Column {
    const ALL: [Column; 6] = [Column::Name, Column::Material, Column::Length, Column::Width, Column::Thickness, Column::Quantity];

    fn label(self) -> String {
        match self {
            Column::Name => t!("parts_list.column.name"),
            Column::Material => t!("parts_list.column.material"),
            Column::Length => t!("parts_list.column.length"),
            Column::Width => t!("parts_list.column.width"),
            Column::Thickness => t!("parts_list.column.thickness"),
            Column::Quantity => t!("parts_list.column.quantity"),
        }
    }

    /// Its header: a length's says the unit when the document shows it.
    fn header(self, units: &Units) -> String {
        match self {
            Column::Length | Column::Width | Column::Thickness if units.symbol => {
                t!("parts_list.column.with_unit", name = self.label(), unit = units.length.symbol())
            }
            _ => self.label(),
        }
    }

    fn numeric(self) -> bool {
        !matches!(self, Column::Name | Column::Material)
    }

    /// `a` before `b` by this column, ascending; equal ones by name, then as placed.
    fn order(self, a: &Row, b: &Row) -> Ordering {
        let dim = |r: &Row, k: usize| r.dims.map_or(f64::NEG_INFINITY, |d| d[k]);
        // As the navigator sorts names (docs/ui/interface.md#sorting): case and accents ignored,
        // numbers as numbers.
        let text = skraft_tools::search::NameKey::new;
        let by = match self {
            Column::Name => Ordering::Equal,
            Column::Material => {
                // No material last.
                match (&a.material_name, &b.material_name) {
                    (Some(x), Some(y)) => text(x).cmp(&text(y)),
                    (Some(_), None) => Ordering::Less,
                    (None, Some(_)) => Ordering::Greater,
                    (None, None) => Ordering::Equal,
                }
            }
            Column::Length => dim(a, 0).total_cmp(&dim(b, 0)),
            Column::Width => dim(a, 1).total_cmp(&dim(b, 1)),
            Column::Thickness => dim(a, 2).total_cmp(&dim(b, 2)),
            Column::Quantity => a.quantity().cmp(&b.quantity()),
        };
        by.then_with(|| text(&a.name).cmp(&text(&b.name)))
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

/// A document's parts list as shown: its sort, its groups folded, and its groups kept for the
/// history's revision (built again while a shape is not known yet: the kernel is computing it).
#[derive(Default)]
pub struct PartsListState {
    pub sort: Sort,
    folded: FastSet<egui::Id>,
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

/// A line of the table: a group's header, or a row of it.
#[derive(Clone, Copy)]
enum Line {
    Head(usize),
    Row(usize, usize),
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

/// The parts list of the shown document, filling `ui`. With `sideways` (a phone's,
/// docs/ui/touch.md), or narrower than its columns, at least as wide as them, the whole table
/// scrolled both ways (its header then scrolled too).
pub fn ui(ui: &mut egui::Ui, editor: &Editor, state: &mut PartsListState, sideways: bool, actions: &mut Vec<Action>) {
    let units = editor.document().settings().units.clone();
    let mut sort = state.sort;
    let mut folded = std::mem::take(&mut state.folded);
    let groups = state.groups(editor);
    if groups.is_empty() {
        ui.centered_and_justified(|ui| ui.weak(t!("parts_list.empty")));
        return;
    }
    let length = |mm: f64| units.number(mm);
    let font = egui::TextStyle::Body.resolve(ui.style());
    let width = |text: String| ui.painter().layout_no_wrap(text, font.clone(), egui::Color32::WHITE).size().x;
    // The widest number at these decimals, rounded; not measured on the rows, at every frame.
    let numbers = width(format!("{}00000,{}", skraft_model::APPROX, "0".repeat(units.decimals.max(1) as usize)));
    // A header's room: its text and the sort's chevron.
    let dim_width = |c: Column| numbers.max(width(c.header(&units)) + 16.0).max(64.0) + 12.0;
    let dim_widths = [Column::Length, Column::Width, Column::Thickness].map(dim_width);
    // The columns' least widths: the name's, the material's, the dimensions', the quantity's.
    let least = 120.0 + 80.0 + dim_widths.iter().sum::<f32>() + 56.0 + 5.0 * ui.spacing().item_spacing.x;
    let sideways = sideways || ui.available_width() < least;
    let mut draw = |ui: &mut egui::Ui| {
        let mut table = TableBuilder::new(ui)
            .vscroll(!sideways)
            // Sideways, the drag of a finger is the outer area's.
            .drag_to_scroll(if sideways { egui::scroll_area::DragScroll::Never } else { egui::scroll_area::DragScroll::OnTouch })
            .striped(true)
            .resizable(false)
            .sense(Sense::click())
            .cell_layout(Layout::left_to_right(Align::Center))
            .column(TableColumn::remainder().at_least(120.0).clip(true))
            .column(TableColumn::initial(130.0).at_least(80.0).clip(true));
        for w in dim_widths {
            table = table.column(TableColumn::exact(w));
        }
        table = table.column(TableColumn::exact(56.0));
        table
            .header(ROW_HEIGHT + 2.0, |mut header| {
                for c in Column::ALL {
                    header.col(|ui| {
                        let layout = if c.numeric() { Layout::right_to_left(Align::Center) } else { Layout::left_to_right(Align::Center) };
                        ui.with_layout(layout, |ui| {
                            let shown = sort.column == c;
                            let ink = if shown { ui.visuals().strong_text_color() } else { ui.visuals().text_color() };
                            let label = egui::Label::new(egui::RichText::new(c.header(&units)).color(ink).strong())
                                .sense(Sense::click())
                                .selectable(false);
                            let response = ui.add(label);
                            crate::kit::handles::publish(|| format!("parts_list_header:{c:?}").to_lowercase(), response.rect);
                            if shown {
                                let (rect, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                                // Up: ascending.
                                let angle = if sort.ascending { std::f32::consts::PI } else { 0.0 };
                                crate::kit::icons::chevron(ui, rect.center(), 10.0, ink, angle);
                            }
                            if response.clicked() {
                                sort = if shown {
                                    Sort { ascending: !sort.ascending, ..sort }
                                } else {
                                    Sort { column: c, ascending: !c.numeric() }
                                };
                            }
                        });
                    });
                }
            })
            .body(|body| {
                let lines: Vec<Line> = groups
                    .iter()
                    .enumerate()
                    .flat_map(|(k, g)| {
                        let open = !folded.contains(&g.key());
                        std::iter::once(Line::Head(k)).chain((0..if open { g.rows.len() } else { 0 }).map(move |i| Line::Row(k, i)))
                    })
                    .collect();
                body.rows(ROW_HEIGHT, lines.len(), |mut row| {
                    let (k, i) = match lines[row.index()] {
                        Line::Head(k) => {
                            head(&mut row, editor, &groups[k], k, &units, &mut folded, actions);
                            return;
                        }
                        Line::Row(k, i) => (k, i),
                    };
                    let r = &groups[k].rows[i];
                    row.set_selected(lit(editor, r));
                    let dim = |k: usize| r.dims.map_or_else(|| "—".to_owned(), |d| length(d[k]));
                    let right = |ui: &mut egui::Ui, text: String| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.add(egui::Label::new(text).selectable(false)));
                    };
                    row.col(|ui| {
                        // Under its group's header, its fold's width in.
                        ui.add_space(ui.spacing().indent);
                        if r.suspect {
                            let (rect, response) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                            egui::Image::new(crate::kit::icons::WARNING).tint(ui.visuals().warn_fg_color).paint_at(ui, rect);
                            response.on_hover_text(t!("parts_list.suspect_tip"));
                        }
                        ui.add(egui::Label::new(&r.name).selectable(false).truncate());
                    });
                    row.col(|ui| match &r.material_name {
                        Some(m) => {
                            ui.add(egui::Label::new(m).selectable(false).truncate());
                        }
                        None if r.article => {
                            ui.add(egui::Label::new(egui::RichText::new("—").weak()).selectable(false));
                        }
                        None => {
                            ui.add(egui::Label::new(egui::RichText::new(t!("panel.materials.none_material")).weak()).selectable(false));
                        }
                    });
                    row.col(|ui| right(ui, dim(0)));
                    row.col(|ui| right(ui, dim(1)));
                    row.col(|ui| right(ui, dim(2)));
                    row.col(|ui| right(ui, r.quantity().to_string()));
                    let response = row.response();
                    crate::kit::handles::publish(|| format!("parts_list_row:{}", r.component.0), response.rect);
                    if response.clicked() {
                        actions.push(Action::SelectParts(r.paths.clone()));
                    }
                });
            });
    };
    // Narrower than its columns (a phone's): the whole table scrolled both ways, the drag of a
    // finger reaching it (a table's own scroll would take it).
    if sideways {
        let area = egui::ScrollArea::both().id_salt("parts_list_sideways").auto_shrink(false);
        area.scroll_source(egui::scroll_area::ScrollSource::ALL).show(ui, |ui| {
            ui.set_width(least.max(ui.available_width()));
            draw(ui)
        });
    } else {
        draw(ui);
    }
    state.sort = sort;
    state.folded = folded;
}

/// A group's header line: its fold, its title (« CP Bouleau · 18 mm »), its flag and
/// « Ajouter » off standard, else its total; how many parts it holds.
fn head(
    row: &mut egui_extras::TableRow<'_, '_>,
    editor: &Editor,
    g: &Group,
    k: usize,
    units: &Units,
    folded: &mut FastSet<egui::Id>,
    actions: &mut Vec<Action>,
) {
    let title = match &g.kind {
        GroupKind::Material { name, dim, .. } => match dim_text(*dim, units) {
            Some(d) => t!("parts_list.group.title", material = name, dim = d),
            None => name.clone(),
        },
        GroupKind::Bought => t!("parts_list.group.bought"),
        GroupKind::None => t!("panel.materials.none_material"),
    };
    let key = g.key();
    let open = !folded.contains(&key);
    row.col(|ui| {
        // The kit's chevron, as the panels' title bars: down open, right folded.
        let (rect, _) = ui.allocate_exact_size(vec2(ui.spacing().indent, ui.spacing().icon_width), Sense::hover());
        let angle = if open { 0.0 } else { -std::f32::consts::FRAC_PI_2 };
        crate::kit::icons::chevron(ui, rect.center(), 12.0, ui.visuals().text_color(), angle);
        let r = ui.add(egui::Label::new(egui::RichText::new(title).strong()).selectable(false).truncate());
        crate::kit::handles::publish(|| format!("parts_list_group:{k}"), r.rect);
    });
    row.col(|ui| match &g.kind {
        GroupKind::Material { material, dim, fit: Fit::Off, name } => {
            let (flag, tip) = match dim {
                StdDim::Section(_) => (
                    t!("parts_list.group.off_section"),
                    t!("parts_list.group.add_section_tip", dim = dim_text(*dim, units).unwrap_or_default(), material = name),
                ),
                _ => (
                    t!("parts_list.group.off_thickness"),
                    t!("parts_list.group.add_thickness_tip", dim = dim_text(*dim, units).unwrap_or_default(), material = name),
                ),
            };
            // The flag, its words in its tip: the column holds the mark and « Ajouter ».
            let (rect, mark) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
            egui::Image::new(crate::kit::icons::WARNING).tint(ui.visuals().warn_fg_color).paint_at(ui, rect);
            mark.on_hover_text(flag);
            let spec = editor.document().material(*material).ok().and_then(|m| match &m.spec {
                Spec::Material { kind, .. } => Some(kind.with_standard(*dim)),
                _ => None,
            });
            if let Some(spec) = spec {
                let add = crate::kit::widgets::TextButton::new(t!("parts_list.group.add")).small().show(ui).tip(tip);
                crate::kit::handles::publish(|| format!("parts_list_add:{k}"), add.rect);
                if add.clicked() {
                    actions.push(Action::Apply(Operation::SetMaterialSpec { material: *material, spec: TypeSpec::Material(spec) }));
                }
            }
        }
        _ => {
            if let Some(total) = g.total {
                ui.add(egui::Label::new(egui::RichText::new(total_text(total, units)).weak()).selectable(false));
            }
        }
    });
    for _ in 0..3 {
        row.col(|_| {});
    }
    row.col(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(egui::Label::new(egui::RichText::new(g.quantity().to_string()).strong()).selectable(false))
        });
    });
    // A click on the header, anywhere but « Ajouter », folds or unfolds the group.
    if row.response().clicked() {
        if open {
            folded.insert(key);
        } else {
            folded.remove(&key);
        }
    }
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
        assert_eq!(total_text(Total::Area(2.5e6), &Units::default()), format!("{} m²", skraft_i18n::number("2.50")));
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
        sort(&mut rows, Sort { column: Column::Material, ascending: true });
        assert_eq!(names(&rows), ["c", "b", "A"], "no material last");
        sort(&mut rows, Sort { column: Column::Quantity, ascending: true });
        assert_eq!(names(&rows), ["b", "c", "A"]);
        // Accents ignored, numbers as numbers (docs/ui/interface.md#sorting).
        let mut rows = vec![row("Pièce#10", [1.0; 3], 1, None), row("Étagère", [1.0; 3], 1, None), row("piece#2", [1.0; 3], 1, None)];
        sort(&mut rows, Sort::default());
        assert_eq!(names(&rows), ["Étagère", "piece#2", "Pièce#10"]);
    }
}
