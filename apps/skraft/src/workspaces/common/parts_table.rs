//! The parts list's columns, titles and tables, as its workspace shows and prints them
//! (docs/ui/parts-list.md) and as a sheet's parts list draws them (docs/ui/drawing.md#parts-lists).

use egui::{Align, Color32};
use skraft_i18n::t;
use skraft_model::cutlist::{Category, Group, GroupKind, Row};
use skraft_model::{PartsGroup, StdDim, Units};
use skraft_tools::Editor;

use crate::kit::paper::{Mark, Table, TableCell};

/// A group's columns, as OpenCutList's per type: a sheet's thickness and a profile's section are
/// its title's; the cutting dimensions (with the allowances) before the part's, when one of
/// its parts has allowances; a bought item counted alone.
pub(crate) fn columns(g: &Group) -> Vec<Column> {
    let mut out = vec![Column::Number, Column::Name, Column::Quantity];
    let cut = g.cut_larger();
    match g.category {
        Category::Bought => {}
        Category::Solid | Category::Sheet => {
            if cut {
                out.extend([Column::CutLength, Column::CutWidth]);
            }
            out.extend([Column::Length, Column::Width]);
            if g.category == Category::Solid {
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

/// The titles over the columns `cols`, each with the columns under it: what is cut and what the
/// part measures, told apart when both are there (OpenCutList's « Débit », « Capable »); none
/// else.
pub(crate) fn spans(cols: &[Column]) -> Vec<(std::ops::Range<usize>, String)> {
    let of = |cut: bool| {
        let is = |c: &Column| c.dim().is_some_and(|(_, with)| with == cut);
        let first = cols.iter().position(is)?;
        Some(first..cols.iter().rposition(is)? + 1)
    };
    match (of(true), of(false)) {
        (Some(cut), Some(own)) => vec![(cut, t!("parts_list.column.cut")), (own, t!("parts_list.column.own"))],
        _ => Vec::new(),
    }
}

/// A standard dimension as shown: `18`, `45 x 70`.
pub(crate) fn dim_text(dim: StdDim, units: &Units) -> Option<String> {
    match dim {
        StdDim::None => None,
        StdDim::Thickness(t) => Some(units.format(t)),
        StdDim::Section([w, t]) => Some(format!("{} x {}", units.format(w), units.format(t))),
    }
}

/// The columns a block may have, in their order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Column {
    /// The row's letter on the diagrams (decision 0066).
    Number,
    #[default]
    Name,
    Quantity,
    /// Its group's: on a sheet's table alone, a block's being its title's.
    Material,
    /// The dimensions to cut: the part's, its material's allowances and its own added.
    CutLength,
    CutWidth,
    Length,
    Width,
    Thickness,
}

impl Column {
    pub(crate) fn label(self) -> String {
        match self {
            Column::Number => t!("parts_list.column.number"),
            Column::Name => t!("parts_list.column.name"),
            Column::Quantity => t!("parts_list.column.quantity"),
            Column::Material => t!("parts_list.column.material"),
            Column::CutLength | Column::Length => t!("parts_list.column.length"),
            Column::CutWidth | Column::Width => t!("parts_list.column.width"),
            Column::Thickness => t!("parts_list.column.thickness"),
        }
    }

    /// Its header, short under a title ([`spans`]): a length's says the unit when the document
    /// shows it.
    pub(crate) fn header(self, titled: bool, units: &Units) -> String {
        let name = match self.dim() {
            Some((0, _)) if titled => t!("parts_list.column.length_short"),
            Some((1, _)) if titled => t!("parts_list.column.width_short"),
            Some(_) if titled => t!("parts_list.column.thickness_short"),
            _ => self.label(),
        };
        match self.dim() {
            Some(_) if units.symbol => t!("parts_list.column.with_unit", name = name, unit = units.length.symbol()),
            _ => name,
        }
    }

    /// What adds to what it shows of `row` when the part has an allowance of its own there: its
    /// material's (0: none), then its own.
    pub(crate) fn own_allowance(self, row: &Row) -> Option<[f64; 2]> {
        let (k, _) = self.dim().filter(|(_, cut)| *cut)?;
        let (all, own) = (row.cut.to_array()[k], row.own_cut.to_array()[k]);
        (own > 0.0).then_some([all - own, own])
    }

    /// Is what it shows of `row` a cutting dimension larger than the part's own?
    pub(crate) fn larger(self, row: &Row) -> bool {
        self.dim().is_some_and(|(k, cut)| cut && row.cut_larger().get(k) == Some(&true))
    }

    pub(crate) fn numeric(self) -> bool {
        !matches!(self, Column::Name | Column::Material)
    }

    /// Which of a part's dimensions it shows, and whether with the allowance.
    pub(crate) fn dim(self) -> Option<(usize, bool)> {
        match self {
            Column::CutLength => Some((0, true)),
            Column::CutWidth => Some((1, true)),
            Column::Length => Some((0, false)),
            Column::Width => Some((1, false)),
            Column::Thickness => Some((2, false)),
            Column::Number | Column::Name | Column::Quantity | Column::Material => None,
        }
    }

    /// The cell of `row`, of group `g`, its allowances added for a cutting dimension.
    pub(crate) fn cell(self, g: &Group, row: &Row, units: &Units) -> String {
        match self.dim() {
            Some((k, with)) => {
                let shown = if with { row.cut_size().map(|d| d[k]) } else { row.dims.map(|d| d[k]) };
                shown.map_or_else(|| "—".to_owned(), |d| units.number(d))
            }
            None if self == Column::Quantity => row.quantity().to_string(),
            None if self == Column::Number => row.number_text(),
            None if self == Column::Material => title(g, units).0,
            None => row.name.clone(),
        }
    }
}

/// A group's title's text in the catalog's order (« %{material} / %{dim} »), and where its
/// dimension starts, after the slash: the part set in bold, on the screen and on paper. Without a
/// dimension, its name alone, nothing bold.
pub(crate) fn title_text(name: &str, dim: Option<&str>) -> (String, usize) {
    match dim {
        Some(d) => {
            let full = t!("parts_list.group.title", material = name, dim = d);
            let at = full.rfind(d).unwrap_or(full.len());
            (full, at)
        }
        None => (name.to_owned(), name.len()),
    }
}

/// The title of group `of` of the parts list, as [`title`]; « — », its material gone.
pub(crate) fn group_name(doc: &skraft_model::Document, of: &PartsGroup) -> String {
    match of {
        PartsGroup::Material { material, dim } => {
            doc.material(*material).map_or_else(|_| "—".into(), |m| title_text(&m.name, dim_text(*dim, &doc.settings().units).as_deref()).0)
        }
        PartsGroup::Bought => t!("parts_list.group.bought"),
        PartsGroup::Bare => t!("parts_list.group.no_material"),
    }
}

/// A group's title: its material and dimension (« CP Bouleau / 18 »), else what it gathers.
pub(crate) fn title(g: &Group, units: &Units) -> (String, Option<String>) {
    match &g.kind {
        GroupKind::Material { name, dim, .. } => (name.clone(), dim_text(*dim, units)),
        GroupKind::Bought => (t!("parts_list.group.bought"), None),
        GroupKind::None => (t!("parts_list.group.no_material"), None),
    }
}

/// A group's material's colour, its chip on paper: none for the bought items nor without
/// material.
pub(crate) fn chip(editor: &Editor, g: &Group) -> Option<Color32> {
    let GroupKind::Material { material, .. } = &g.kind else { return None };
    let [r, g, b] = editor.document().material(*material).ok()?.color;
    Some(Color32::from_rgb(r, g, b))
}

/// A group's title (« CP Bouleau / 25 »), in a summary row and its block's title: the material
/// and the slash in the regular weight, the dimension in bold — off standard, in the warning's
/// colour; faint while the group is hidden. Without a dimension (no material, the bought
/// items), its name alone, regular.
pub(crate) fn group_title(ui: &egui::Ui, name: &str, dim: Option<&str>, off: bool, shown: bool) -> egui::text::LayoutJob {
    let v = ui.visuals();
    let (ink, warn) = if shown { (v.text_color(), v.warn_fg_color) } else { (v.weak_text_color(), v.warn_fg_color.gamma_multiply(0.5)) };
    let regular = egui::TextStyle::Body.resolve(ui.style());
    let bold = crate::kit::style::semibold(regular.size);
    let format = |font_id: &egui::FontId, color| egui::TextFormat { font_id: font_id.clone(), color, ..Default::default() };
    let (full, at) = title_text(name, dim);
    let mut job = egui::text::LayoutJob::default();
    job.append(&full[..at], 0.0, format(&regular, ink));
    if at < full.len() {
        job.append(&full[at..], 0.0, format(&bold, if off { warn } else { ink }));
    }
    job
}

/// A group's mark before its title, its texts lined up: its material's swatch; the « Aucune »
/// swatch without material, its room empty for the bought items (their type's mark says them).
pub(crate) fn swatch(ui: &mut egui::Ui, editor: &Editor, g: &Group) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
    let materials = crate::workspaces::common::cards::materials::paint_material;
    match &g.kind {
        GroupKind::Material { material, .. } => materials(ui, editor.document(), rect, *material, 2.0),
        GroupKind::None => crate::workspaces::common::cards::materials::paint_none(ui, rect, ui.visuals().weak_text_color(), 2.0),
        // No material: its type's mark says it.
        GroupKind::Bought => {}
    }
}

/// The parts of `g` without a title, as the list prints them (a cutting diagram's layout too):
/// its columns (the screen's, by its category), a row per part in `g`'s order.
pub(crate) fn rows_table(g: &Group, units: &Units) -> Table {
    table_of(g.rows.iter().map(|r| (g, r)), &columns(g), units)
}

/// How a part is made, as marks: bent from a sheet, glued up in layers, its grain across.
pub(crate) fn made_marks(r: &Row) -> impl Iterator<Item = Mark> {
    [r.bent.map(|_| Mark::Bent), (r.layers > 1).then_some(Mark::Layers), r.cross_grain.then_some(Mark::CrossGrain)].into_iter().flatten()
}

/// A table of `rows`, each with its group, under the columns `cols`: a part's number in bold, a
/// mirrored part's mark and how it is made ([`made_marks`]) at its name's end; a cutting dimension
/// larger than the part's own in bold, marked when the part has an allowance of its own; the name's
/// column taking the room left.
pub(crate) fn table_of<'a>(rows: impl Iterator<Item = (&'a Group, &'a Row)>, cols: &[Column], units: &Units) -> Table {
    let cell = |g: &Group, r: &Row, c: Column| {
        let text = c.cell(g, r, units);
        match c {
            Column::Number => TableCell::strong(text),
            Column::Name => {
                let mirror = r.mirrored.then_some(Mark::Mirror);
                TableCell { marks: mirror.into_iter().chain(made_marks(r)).collect(), ..TableCell::new(text) }
            }
            _ if c.larger(r) => {
                let marks = c.own_allowance(r).map(|[its, _]| Mark::Allowance { material: its > 0.0 });
                TableCell { marks: marks.into_iter().collect(), ..TableCell::strong(text) }
            }
            _ => TableCell::new(text),
        }
    };
    let spans = spans(cols);
    Table {
        title: None,
        headers: cols.iter().map(|c| c.header(!spans.is_empty(), units)).collect(),
        spans,
        rows: rows.map(|(g, r)| cols.iter().map(|c| cell(g, r, *c)).collect()).collect(),
        align: cols
            .iter()
            .map(|c| match c {
                Column::Number => Align::Center,
                _ if c.numeric() => Align::Max,
                _ => Align::Min,
            })
            .collect(),
        fill: cols.iter().position(|c| *c == Column::Name).unwrap_or(0),
        total: false,
    }
}
