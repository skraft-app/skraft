//! A cutting diagram on paper (docs/io/printing.md#cutting-diagrams): its summary first, then
//! each layout, identical sheets or bars once with their count, drawn as on the screen
//! ([`Bins::paint`] on a PDF page) with its parts listed under it. A sheet starts a page; bars
//! follow one another while they fit. Every page headed by the diagram's title, the document
//! and the date, numbered at its foot.

use egui::{Color32, FontId, Pos2, Rect, Stroke, Vec2, pos2, vec2};
use skraft_i18n::{t, tp};
use skraft_packing::Reason;

use super::draw::{self, Frame, Look, mm};
use super::{Bins, Ctx, Lit, Summary, alike, bin_group, bin_name, copies, dim, percent};
use crate::kit::paper::{Canvas, Inks, PdfDocument, TABLE_ROW, Table, TableCell, text};

/// The pages' heading.
pub struct Heading {
    pub title: String,
    pub document: String,
    pub date: String,
}

/// The room around the page, its heading's and its foot's height (points).
const MARGIN: f32 = 32.0;
const HEAD: f32 = 40.0;
const FOOT: f32 = 18.0;
/// A section's title, a caption's height, the room between blocks.
const SECTION: f32 = 22.0;
const CAPTION: f32 = 20.0;
const GAP: f32 = 12.0;
/// A bar's height on paper.
const BAR: f32 = 22.0;
/// The share of the page's height a sheet may take, its parts' table under it.
const SHEET_SHARE: f32 = 0.62;

/// What a page shows, from its top.
enum Item {
    /// A section's title, in the error's colour when `error`.
    Section(String, bool),
    /// The summary's efficiency and how many sheets or bars, large.
    Headline,
    /// Rows of a table.
    Table(usize, std::ops::Range<usize>),
    /// A layout: the identical bins `sets[i]`, their caption then their drawing.
    Bin(usize),
}

/// `bins` laid out on pages `page` large (points), drawn as a PDF.
pub fn pdf(egui_ctx: &egui::Context, bins: &dyn Bins, ctx: &Ctx, heading: &Heading, page: Vec2, colours: bool) -> Result<Vec<u8>, String> {
    let look = Look::paper(colours);
    let summary = Summary::of(bins, ctx);
    let sets = alike((0..bins.count()).map(|k| bins.signature(k)));
    let copy = copies((0..bins.count()).map(|k| bins.items(k).into_iter()));
    let content = Rect::from_min_max(pos2(MARGIN, MARGIN + HEAD), pos2(page.x - MARGIN, page.y - MARGIN - FOOT));
    let sheets = bins.stocks().first().is_some_and(|s| s.1.is_some());
    // One scale for all, as on the screen: their sizes compare.
    let side = draw::STOCK_DIMS;
    let longest = (0..bins.count()).map(|k| bins.stock(k).0).max().unwrap_or(1).max(1);
    let widest = (0..bins.count()).filter_map(|k| bins.stock(k).1).max();
    let mut scale = (content.width() - 2.0 * side) / mm(longest) as f32;
    if let Some(w) = widest {
        scale = scale.min((content.height() * SHEET_SHARE - 2.0 * side) / mm(w) as f32);
    }
    let bin_height = |k: usize| {
        let (_, width, _) = bins.stock(k);
        // Its size outside it on one side, its length's figures under a bar.
        width.map_or(BAR + 14.0 + side, |w| mm(w) as f32 * scale + side + 4.0)
    };

    // The tables: the summary's, then each layout's parts.
    let mut tables = summary_tables(&summary, ctx);
    let first_parts = tables.len();
    for set in &sets {
        tables.push(parts_table(bins, ctx, &look, set, &copy));
    }

    // Laid out page by page.
    let mut pages: Vec<Vec<(f32, Item)>> = vec![Vec::new()];
    let mut y = content.top();
    let new_page = |pages: &mut Vec<Vec<(f32, Item)>>, y: &mut f32| {
        pages.push(Vec::new());
        *y = content.top();
    };
    let put = |pages: &mut Vec<Vec<(f32, Item)>>, y: &mut f32, h: f32, item: Item| {
        if *y + h > content.bottom() && !pages.last().is_some_and(Vec::is_empty) {
            new_page(pages, y);
        }
        pages.last_mut().expect("a page").push((*y, item));
        *y += h;
    };
    // A table under its section's title, broken across pages; the title kept with its first rows.
    let put_table = |pages: &mut Vec<Vec<(f32, Item)>>, y: &mut f32, title: Option<(String, bool)>, i: usize, tables: &[Table]| {
        let table = &tables[i];
        let n = table.rows.len();
        let least = n.min(3);
        let head = title.as_ref().map_or(0.0, |_| SECTION);
        if *y + head + table.height(least) > content.bottom() && !pages.last().is_some_and(Vec::is_empty) {
            new_page(pages, y);
        }
        if let Some((t, error)) = title {
            pages.last_mut().expect("a page").push((*y, Item::Section(t, error)));
            *y += SECTION;
        }
        let mut from = 0;
        while from < n {
            let room = ((content.bottom() - *y) / TABLE_ROW).floor() as usize;
            let mut fit = room.saturating_sub(1).min(n - from);
            if fit == 0 {
                if pages.last().is_some_and(Vec::is_empty) {
                    // A page too short for a row: one anyway, never an endless break.
                    fit = 1;
                } else {
                    new_page(pages, y);
                    continue;
                }
            }
            pages.last_mut().expect("a page").push((*y, Item::Table(i, from..from + fit)));
            *y += table.height(fit);
            from += fit;
        }
        *y += GAP;
    };

    // The summary.
    put(&mut pages, &mut y, 44.0, Item::Headline);
    put_table(&mut pages, &mut y, Some((t!("parts_list.diagram.stock"), false)), 0, &tables);
    put_table(&mut pages, &mut y, Some((t!("parts_list.diagram.result"), false)), 1, &tables);
    if !summary.unplaced.is_empty() {
        put_table(&mut pages, &mut y, Some((t!("parts_list.diagram.unplaced"), true)), 2, &tables);
    }
    // Each layout: a sheet on a page of its own, bars one after the other.
    for (i, set) in sets.iter().enumerate() {
        let block = CAPTION + bin_height(set[0]) + GAP;
        let keep = block + SECTION + tables[first_parts + i].height(tables[first_parts + i].rows.len().min(3));
        if sheets || y + keep > content.bottom() {
            new_page(&mut pages, &mut y);
        }
        put(&mut pages, &mut y, block, Item::Bin(i));
        put_table(&mut pages, &mut y, Some((t!("parts_list.diagram.pieces"), false)), first_parts + i, &tables);
    }
    pages.retain(|p| !p.is_empty());

    let mut doc = PdfDocument::new(egui_ctx)?;
    let count = pages.len();
    for (n, items) in pages.iter().enumerate() {
        doc.page(page, |c| {
            head(c, heading, page, n + 1, count);
            for (y, item) in items {
                match item {
                    Item::Section(title, error) => {
                        let ink = if *error { look.error } else { Inks::PAPER.ink };
                        text(c, pos2(content.left(), *y + 4.0), egui::Align2::LEFT_TOP, title, crate::kit::style::semibold(11.0), ink);
                    }
                    Item::Headline => headline(c, &summary, &look, pos2(content.left(), *y)),
                    Item::Table(i, rows) => {
                        let widths = tables[*i].layout(c, content.width());
                        tables[*i].draw(c, pos2(content.left(), *y), &widths, rows.clone(), Inks::PAPER);
                    }
                    Item::Bin(i) => {
                        bin(c, bins, ctx, &look, &sets[*i], *i, scale, Rect::from_x_y_ranges(content.x_range(), *y..=content.bottom()))
                    }
                }
            }
        })?;
    }
    doc.finish()
}

/// A page's heading — the diagram's title, the document and the date — and its number at its foot.
fn head(c: &mut dyn Canvas, heading: &Heading, page: Vec2, n: usize, count: usize) {
    let ink = Inks::PAPER;
    text(c, pos2(MARGIN, MARGIN), egui::Align2::LEFT_TOP, &heading.title, crate::kit::style::semibold(13.0), ink.ink);
    let under = format!("{} · {}", heading.document, heading.date);
    text(c, pos2(MARGIN, MARGIN + 18.0), egui::Align2::LEFT_TOP, under, FontId::proportional(9.0), ink.weak);
    let rule = MARGIN + HEAD - 10.0;
    c.line(&[pos2(MARGIN, rule), pos2(page.x - MARGIN, rule)], Stroke::new(0.8, ink.rule));
    let foot = format!("{n} / {count}");
    text(c, pos2(page.x - MARGIN, page.y - MARGIN), egui::Align2::RIGHT_BOTTOM, foot, FontId::proportional(8.0), ink.weak);
}

/// The summary's efficiency, large, and how many sheets or bars.
fn headline(c: &mut dyn Canvas, summary: &Summary, look: &Look, at: Pos2) {
    let efficiency = summary.efficiency.map_or_else(|| "—".to_owned(), |e| percent(e, 1));
    let r = text(c, at, egui::Align2::LEFT_TOP, efficiency, crate::kit::style::semibold(24.0), Color32::BLACK);
    let count = if summary.sheets { tp!("parts_list.diagram.sheets", summary.bins) } else { tp!("parts_list.diagram.bars", summary.bins) };
    let ink = if summary.unplaced.is_empty() { Inks::PAPER.weak } else { look.error };
    text(c, pos2(r.right() + 10.0, r.bottom() - 4.0), egui::Align2::LEFT_BOTTOM, count, FontId::proportional(11.0), ink);
}

/// The summary's tables: the stock, the figures, the parts not placed.
fn summary_tables(summary: &Summary, ctx: &Ctx) -> Vec<Table> {
    let count = |c: Option<u32>, f: &dyn Fn(u32) -> String| c.map_or_else(|| "—".to_owned(), f);
    let stock = Table {
        headers: vec![
            t!("parts_list.diagram.format"),
            t!("parts_list.diagram.available"),
            t!("parts_list.diagram.used"),
            t!("parts_list.diagram.left"),
        ],
        rows: summary
            .stock
            .iter()
            .map(|(name, copies, used)| {
                let cell = |s: String| if *used == 0 { TableCell::weak(s) } else { TableCell::new(s) };
                vec![
                    cell(name.clone()),
                    cell(count(*copies, &|c| c.to_string())),
                    cell(used.to_string()),
                    cell(count(*copies, &|c| (c as usize).saturating_sub(*used).to_string())),
                ]
            })
            .collect(),
        right: vec![false, true, true, true],
        fill: 0,
    };
    let figures = Table {
        headers: vec![String::new(), String::new()],
        rows: summary.figures.iter().map(|(label, value)| vec![TableCell::weak(label.clone()), TableCell::new(value.clone())]).collect(),
        right: vec![false, true],
        fill: 0,
    };
    let unplaced = Table {
        headers: vec![t!("parts_list.column.name"), t!("parts_list.column.quantity"), t!("parts_list.diagram.reason")],
        rows: summary
            .unplaced
            .iter()
            .map(|(row, n, reason)| {
                let row = &ctx.group.rows[*row];
                let why = match reason {
                    Reason::TooLarge => t!("parts_list.diagram.too_large"),
                    Reason::OutOfStock => t!("parts_list.diagram.out_of_stock"),
                };
                vec![TableCell::new(format!("{} · {}", row.letter(), row.name)), TableCell::new(n.to_string()), TableCell::weak(why)]
            })
            .collect(),
        right: vec![false, true, false],
        fill: 0,
    };
    vec![stock, figures, unplaced]
}

/// The parts of the bins `set`, a row per part, its quantity on one of them, in their letters'
/// order; the list's columns, the letter on its colour.
fn parts_table(bins: &dyn Bins, ctx: &Ctx, look: &Look, set: &[usize], copy: &[Vec<usize>]) -> Table {
    use crate::workspaces::parts::table::{Column, columns};
    let (mut group, _) = bin_group(bins, ctx, set, copy);
    group.rows.sort_by_key(|r| r.number);
    let cols = columns(&group);
    Table {
        headers: cols.iter().map(|c| c.header(ctx.units)).collect(),
        rows: group
            .rows
            .iter()
            .map(|r| {
                cols.iter()
                    .map(|c| {
                        let mut cell = TableCell::new(c.cell(r, group.cut, ctx.units));
                        if *c == Column::Number {
                            cell.chip = Some(look.part(r.number));
                        }
                        cell
                    })
                    .collect()
            })
            .collect(),
        right: cols.iter().map(|c| c.numeric()).collect(),
        fill: cols.iter().position(|c| *c == Column::Name).unwrap_or(0),
    }
}

/// The `i`-th layout, the bins `set`, at `scale` within `room` (its top): its caption — its
/// number, name and count at the left, its efficiency at the right —, then its drawing centred,
/// its size outside it on the origin's sides.
#[allow(clippy::too_many_arguments)]
fn bin(c: &mut dyn Canvas, bins: &dyn Bins, ctx: &Ctx, look: &Look, set: &[usize], i: usize, scale: f32, room: Rect) {
    let k = set[0];
    let stock = bins.stock(k);
    let (length, width, _) = stock;
    let name = bin_name(stock, ctx.units);
    let name = if set.len() > 1 { format!("{} · {name} · × {}", i + 1, set.len()) } else { format!("{} · {name}", i + 1) };
    let ink = Inks::PAPER;
    text(c, room.left_top(), egui::Align2::LEFT_TOP, name, crate::kit::style::semibold(11.0), ink.ink);
    let efficiency = format!("{} {}", t!("parts_list.diagram.efficiency"), percent(bins.efficiency(k), 1));
    text(c, room.right_top(), egui::Align2::RIGHT_TOP, efficiency, FontId::proportional(10.0), ink.weak);
    let size = vec2(mm(length) as f32 * scale, width.map_or(BAR, |w| mm(w) as f32 * scale));
    let side = draw::STOCK_DIMS;
    let below = width.is_some() && ctx.settings.origin.bottom();
    let top = room.top() + CAPTION + if below { 4.0 } else { side };
    let rect = Rect::from_min_size(pos2(room.center().x - size.x / 2.0, top), size);
    let frame = Frame { rect, scale, length, width, origin: ctx.settings.origin };
    c.rect(rect, look.ground, Stroke::NONE);
    bins.paint(c, look, &frame, ctx, k, Lit::default());
    c.rect(rect.expand(0.5), Color32::TRANSPARENT, Stroke::new(1.0, look.ink));
    draw::origin_mark(c, look, &frame);
    let width_text = width.map(|w| dim(ctx.units, w));
    draw::stock_size(c, look, &frame, &dim(ctx.units, length), width_text.as_deref());
}

#[cfg(test)]
mod tests {
    use skraft_model::cutlist::{Category, Group, GroupKind, Row};
    use skraft_model::cutting::CuttingSettings;
    use skraft_model::{EntityPath, Fit, Id, StdDim, Units};
    use skraft_packing::linear::{Linear, LinearItem, LinearStock};
    use skraft_packing::sheet::guillotine::Guillotine;
    use skraft_packing::sheet::{RectItem, SheetStock};

    use super::super::{Ctx, Solved, bins_of, solve};
    use crate::presets::Preset as _;

    /// A group of parts `sizes` (length, width, copies), its letters in order.
    fn group(sizes: &[(f64, f64, usize)]) -> Group {
        let rows = sizes
            .iter()
            .enumerate()
            .map(|(i, &(l, w, n))| Row {
                component: Id(i as u64 + 1),
                mirrored: false,
                material: Some(Id(100)),
                name: format!("Pièce {}", i + 1),
                material_name: Some("CP Bouleau".into()),
                article: false,
                dims: Some([l, w, 18.0]),
                paths: (0..n).map(|k| EntityPath::root(Id(1000 + 10 * i as u64 + k as u64))).collect(),
                suspect: false,
                number: i,
            })
            .collect();
        let kind = GroupKind::Material { material: Id(100), name: "CP Bouleau".into(), dim: StdDim::Thickness(18.0), fit: Fit::Standard };
        Group { kind, category: Category::Sheet, cut: None, rows, total: None, mass: None, cost: None }
    }

    /// The diagram's PDF of `solved` for `g`: its pages counted; written where
    /// `SKRAFT_PRINT_SAMPLE` says (a folder), to be looked at.
    fn printed(g: &Group, solved: &Solved, name: &str, page: egui::Vec2, colours: bool) -> usize {
        let units = Units::default();
        let settings = CuttingSettings::origin(&units);
        let ctx = Ctx { group: g, units: &units, settings: &settings, currency: "€", lit: None };
        let heading =
            super::Heading { title: "Calepinage · CP Bouleau / 18".into(), document: "Buffet.skraft".into(), date: "11/12/2026".into() };
        let egui_ctx = crate::kit::paper::tests::context();
        let bins = bins_of(solved).unwrap();
        let bytes = super::pdf(&egui_ctx, bins.as_ref(), &ctx, &heading, page, colours).unwrap();
        assert!(bytes.starts_with(b"%PDF"));
        if let Ok(dir) = std::env::var("SKRAFT_PRINT_SAMPLE") {
            std::fs::write(std::path::Path::new(&dir).join(name), &bytes).unwrap();
        }
        bytes.windows(10).filter(|w| w == b"/Type /Page" || *w == *b"/Type/Page").count()
    }

    #[test]
    fn a_sheets_diagram_prints_its_summary_then_a_page_per_layout() {
        let g = group(&[(720.0, 560.0, 4), (1200.0, 400.0, 3), (560.0, 380.0, 6), (2000.0, 600.0, 2)]);
        let instance = skraft_packing::Instance {
            stock: vec![SheetStock::format(25000, 12500)],
            spacing: 32,
            margin: 100,
            keep: Some((0, 0)),
            items: g
                .rows
                .iter()
                .map(|r| {
                    let d = r.dims.unwrap();
                    RectItem { length: (d[0] * 10.0) as i64, width: (d[1] * 10.0) as i64, copies: r.quantity() as u32, rotate: true }
                })
                .collect(),
            rules: Guillotine::default(),
        };
        let solved = solve(skraft_model::cutting::Instance::Sheets { instance, rows: vec![0, 1, 2, 3] });
        let layouts = match &solved {
            Solved::Sheets { solution, .. } => {
                let bins = bins_of(&solved).unwrap();
                super::alike((0..solution.bins.len()).map(|k| bins.signature(k))).len()
            }
            _ => panic!("solved"),
        };
        let a4 = crate::kit::paper::Paper::A4;
        let pages = printed(&g, &solved, "sheets.pdf", a4.points(true), true);
        assert!(pages > layouts, "the summary, then at least a page per layout: {pages} pages, {layouts} layouts");
        printed(&g, &solved, "sheets-portrait-mono.pdf", a4.points(false), false);
    }

    #[test]
    fn bars_follow_one_another_on_a_page() {
        let mut g = group(&[(900.0, 40.0, 5), (450.0, 40.0, 8), (1300.0, 40.0, 3)]);
        g.category = Category::Profile;
        let instance = skraft_packing::Instance {
            stock: vec![LinearStock::format(24000)],
            spacing: 32,
            margin: 0,
            keep: None,
            items: g.rows.iter().map(|r| LinearItem { length: (r.dims.unwrap()[0] * 10.0) as i64, copies: r.quantity() as u32 }).collect(),
            rules: Linear,
        };
        let solved = solve(skraft_model::cutting::Instance::Bars { instance, rows: vec![0, 1, 2] });
        let pages = printed(&g, &solved, "bars.pdf", crate::kit::paper::Paper::A4.points(true), true);
        assert!(pages <= 3, "bars grouped: {pages} pages");
    }
}
