//! The parts list on paper (docs/io/printing.md#the-parts-list): what the screen shows — the
//! selection's parts when it holds some, the groups not hidden, sorted as shown —, its summary
//! first, then each group's table, its title in its frame; the groups one after the other, a
//! group kept whole on a page when it fits, or each on a page of its own. The first page headed
//! by the list's title, the document, the date and the unit; every page numbered at its foot.

use egui::{Align, Color32, Vec2};
use skraft_i18n::{t, tp};
use skraft_model::Units;
use skraft_model::cutlist::{Group, GroupKind};
use skraft_tools::Editor;

use super::{Column, columns, summary_columns, title, title_text, total_kind, total_value};
use crate::kit::paper::{self, Edges, Mark, PdfDocument, Table, TableCell, Title};

/// The groups `groups` (as the list shows them) on pages `page` large, as a PDF: `document`, the
/// document's name, `date` today's, in the heading; `per_group`, each group on a page of its
/// own; `summary`, the summary first (not when it is hidden).
#[allow(clippy::too_many_arguments)]
pub fn pdf(
    egui_ctx: &egui::Context,
    editor: &Editor,
    groups: &[Group],
    document: &str,
    date: &str,
    page: Vec2,
    per_group: bool,
    summary: bool,
) -> Result<Vec<u8>, String> {
    if groups.is_empty() {
        return Err(t!("parts_list.empty"));
    }
    let units = editor.document().settings().units.clone();
    let mut tables = vec![summary_table(editor, groups, &units)];
    tables.extend(groups.iter().map(|g| group_table(editor, g, &units)));

    // Laid out page by page: a table broken across pages, its title and headers again on each.
    let mut pages = paper::Pages::new(page);
    if summary {
        pages.put_table(&tables[0], true, |rows, on| (0, rows, on));
    }
    for k in 0..groups.len() {
        if per_group {
            pages.new_page();
        }
        pages.put_table(&tables[k + 1], true, |rows, on| (k + 1, rows, on));
    }
    let pages = pages.finish();

    let title = t!("parts_list.title");
    let meta = [document.to_owned(), date.to_owned(), units.length.name()];
    let mut doc = PdfDocument::new(egui_ctx)?;
    let count = pages.len();
    for (n, items) in pages.iter().enumerate() {
        doc.page(page, |c| {
            if n == 0 {
                paper::heading(c, page, &title, &meta);
            }
            paper::footer(c, page, &[document.to_owned(), title.clone(), date.to_owned()], n + 1, count);
            let content = paper::content(page, n == 0);
            for (y, (i, rows, on)) in items {
                let widths = tables[*i].layout(c, content.width());
                tables[*i].draw(c, egui::pos2(content.left(), *y), &widths, rows.clone(), *on, Edges::Framed);
            }
        })?;
    }
    doc.finish()
}

/// A group's material's colour, its chip on paper: none for the bought items nor without
/// material.
fn chip(editor: &Editor, g: &Group) -> Option<Color32> {
    let GroupKind::Material { material, .. } = &g.kind else { return None };
    let [r, g, b] = editor.document().material(*material).ok()?.color;
    Some(Color32::from_rgb(r, g, b))
}

/// The summary: a row per group (its chip, its title), its count, its total in its column, its
/// mass and cost; their sums in a last row when there are some.
fn summary_table(editor: &Editor, groups: &[Group], units: &Units) -> Table {
    let (kinds, extra) = summary_columns(editor, groups, units);
    let has_mass = groups.iter().any(|g| g.mass.is_some());
    let has_cost = groups.iter().any(|g| g.cost.is_some());
    let money = |x: f64| skraft_i18n::number(&format!("{x:.2}"));
    let mut headers = vec![t!("parts_list.summary_column.group"), t!("parts_list.column.quantity")];
    headers.extend(kinds.iter().map(|(_, h)| h.clone()));
    headers.extend(extra.iter().cloned());
    let mut rows: Vec<Vec<TableCell>> = groups
        .iter()
        .map(|g| {
            let (name, dim) = title(g, units);
            let (name, from) = title_text(&name, dim.as_deref());
            let mut first = TableCell::strong_from(name, from);
            first.chip = chip(editor, g);
            let mut cells = vec![first, TableCell::new(g.quantity().to_string())];
            cells.extend(kinds.iter().map(|(kind, _)| {
                TableCell::new(g.total.filter(|t| total_kind(*t) == *kind).map_or(String::new(), |t| total_value(t, units).0))
            }));
            if has_mass {
                cells.push(TableCell::new(g.mass.map_or(String::new(), money)));
            }
            if has_cost {
                cells.push(TableCell::new(g.cost.map_or(String::new(), money)));
            }
            cells
        })
        .collect();
    let total = has_mass || has_cost;
    if total {
        let sum = |f: fn(&Group) -> Option<f64>| groups.iter().filter_map(f).sum::<f64>();
        let mut cells = vec![TableCell::strong(t!("parts_list.summary_total")), TableCell::new("")];
        cells.extend(kinds.iter().map(|_| TableCell::new("")));
        if has_mass {
            cells.push(TableCell::strong(money(sum(|g| g.mass))));
        }
        if has_cost {
            cells.push(TableCell::strong(money(sum(|g| g.cost))));
        }
        rows.push(cells);
    }
    let n = headers.len();
    Table {
        title: Some(Title::strong(t!("parts_list.summary"))),
        headers,
        rows,
        align: (0..n).map(|i| if i == 0 { Align::Min } else { Align::Max }).collect(),
        fill: 0,
        total,
    }
}

/// A group's table: its title (its material's chip, its name, its dimension in bold; its count
/// and total at the right), its columns (the screen's, by its category), a row per part in the
/// list's order, a mirrored part's mark at its name's end.
fn group_table(editor: &Editor, g: &Group, units: &Units) -> Table {
    let cols = columns(g);
    let (name, dim) = title(g, units);
    let (text, from) = title_text(&name, dim.as_deref());
    let count = tp!("print.parts", g.quantity());
    let side = match g.total {
        Some(total) => {
            let (value, unit) = total_value(total, units);
            format!("{count}{}{value} {unit}", paper::SEP)
        }
        None => count,
    };
    let title = Title { text, strong_from: dim.is_some().then_some(from), chip: chip(editor, g), side: Some(side), ..Title::default() };
    Table {
        title: Some(title),
        headers: cols.iter().map(|c| c.header(units)).collect(),
        rows: g
            .rows
            .iter()
            .map(|r| {
                cols.iter()
                    .map(|c| {
                        let text = c.cell(r, g.cut, units);
                        match c {
                            Column::Number => TableCell::strong(text),
                            Column::Name if r.mirrored => TableCell { marks: vec![Mark::Mirror], ..TableCell::new(text) },
                            _ => TableCell::new(text),
                        }
                    })
                    .collect()
            })
            .collect(),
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

#[cfg(test)]
mod tests {
    use skraft_model::cutlist::{Category, Group, GroupKind, Row, Total};
    use skraft_model::{EntityPath, Fit, Id, StdDim};

    /// A group of `sizes` (length, width, thickness, copies) in `material`, at `dim`.
    fn group(material: &str, dim: f64, category: Category, sizes: &[(f64, f64, f64, usize)]) -> Group {
        let rows = sizes
            .iter()
            .enumerate()
            .map(|(i, &(l, w, t, n))| Row {
                component: Id(i as u64 + 1),
                mirrored: i == 1,
                material: Some(Id(100)),
                name: format!("Pièce {}", i + 1),
                material_name: Some(material.into()),
                article: false,
                dims: Some([l, w, t]),
                paths: (0..n).map(|k| EntityPath::root(Id(1000 + 10 * i as u64 + k as u64))).collect(),
                suspect: false,
                number: i,
            })
            .collect();
        let kind = GroupKind::Material { material: Id(100), name: material.into(), dim: StdDim::Thickness(dim), fit: Fit::Standard };
        Group { kind, category, cut: None, rows, total: Some(Total::Area(1.2e6)), mass: Some(8.5), cost: Some(42.0) }
    }

    /// The list's PDF: its pages counted; written where `SKRAFT_PRINT_SAMPLE` says (a folder).
    fn printed(groups: &[Group], name: &str, per_group: bool) -> usize {
        printed_with(groups, name, per_group, true)
    }

    /// [`printed`], its summary or not.
    fn printed_with(groups: &[Group], name: &str, per_group: bool, summary: bool) -> usize {
        let editor = skraft_tools::Editor::new(skraft_model::Document::new(), Box::new(skraft_kernel::Inline::default()));
        let ctx = crate::kit::paper::tests::context();
        let page = crate::kit::paper::Paper::A4.points(false);
        let bytes = super::pdf(&ctx, &editor, groups, "Buffet.skraft", "11/12/2026", page, per_group, summary).unwrap();
        assert!(bytes.starts_with(b"%PDF"));
        if let Ok(dir) = std::env::var("SKRAFT_PRINT_SAMPLE") {
            std::fs::write(std::path::Path::new(&dir).join(name), &bytes).unwrap();
        }
        crate::kit::paper::tests::pages(&bytes)
    }

    #[test]
    fn the_list_prints_its_summary_then_its_groups() {
        let sheet =
            group("CP Bouleau", 18.0, Category::Sheet, &[(720.0, 560.0, 18.0, 4), (1200.0, 400.0, 18.0, 3), (560.0, 380.0, 18.0, 6)]);
        let solid = group("Chêne", 27.0, Category::Solid, &[(900.0, 60.0, 27.0, 4), (450.0, 45.0, 27.0, 8)]);
        let groups = [sheet, solid];
        assert_eq!(printed(&groups, "list.pdf", false), 1, "two small groups on one page");
        assert_eq!(printed(&groups, "list-per-group.pdf", true), 3, "the summary, then a page per group");
        assert_eq!(printed_with(&groups, "list-no-summary.pdf", true, false), 2, "the summary hidden: a page per group");
        assert!(
            super::pdf(
                &crate::kit::paper::tests::context(),
                &skraft_tools::Editor::new(skraft_model::Document::new(), Box::new(skraft_kernel::Inline::default())),
                &[],
                "D",
                "",
                crate::kit::paper::Paper::A4.points(false),
                false,
                true
            )
            .is_err(),
            "nothing to print"
        );
    }

    #[test]
    fn a_long_group_goes_on_across_pages() {
        let sizes: Vec<(f64, f64, f64, usize)> = (0..80).map(|i| (300.0 + i as f64, 200.0, 18.0, 1)).collect();
        let long = group("MDF", 19.0, Category::Sheet, &sizes);
        assert!(printed(&[long], "list-long.pdf", false) >= 2, "80 rows break across pages");
    }
}
