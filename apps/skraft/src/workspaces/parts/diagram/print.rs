//! A cutting diagram on paper (docs/io/printing.md#cutting-diagrams): its figures in a row of
//! cells, the parts not placed, then each layout in its frame — identical sheets or bars once,
//! numbered among all and counted in the frame's corner, drawn as on the screen ([`Bins::paint`]
//! on a PDF page), their parts in the cell beside the drawing (under it on a portrait page),
//! their efficiency at the frame's foot. A sheet on a page of its own; bars one after the other
//! while they fit. The first page headed by the diagram's title, the document, the date and the
//! unit; every page numbered at its foot.

use egui::{Align, Color32, FontId, Rect, Stroke, Vec2, pos2, vec2};
use skraft_i18n::{t, tp};
use skraft_packing::Reason;

use super::draw::{self, Frame, Look, mm};
use super::{Bins, Ctx, Lit, Summary, alike, bin_group, bin_name, copies, dim, percent};
use crate::kit::paper::{self, Canvas, Edges, Inks, Mark, PdfDocument, Run, Table, TableCell, Title};

/// The pages' heading.
pub struct Heading {
    pub title: String,
    pub document: String,
    pub date: String,
    /// The document's unit (« Millimètres »).
    pub unit: String,
}

/// The room around a layout's drawing in its cell; a bar's height on paper.
const PAD: f32 = 8.0;
const BAR: f32 = 22.0;
/// A frame's foot row; the share of a portrait page's height its parts may take.
const FOOT_ROW: f32 = 13.0;
const PARTS_SHARE: f32 = 0.4;

/// What a page shows, from its top.
enum Item {
    /// The figures' row.
    Figures,
    /// Rows of the parts not placed, whether it goes on from a page before.
    Unplaced(std::ops::Range<usize>, bool),
    /// The layout `sets[i]` in its frame.
    Layout(usize),
}

/// `bins` laid out on pages `page` large (points), drawn as a PDF.
pub fn pdf(egui_ctx: &egui::Context, bins: &dyn Bins, ctx: &Ctx, heading: &Heading, page: Vec2, colours: bool) -> Result<Vec<u8>, String> {
    let look = Look::paper(colours);
    let summary = Summary::of(bins, ctx);
    let sets = alike((0..bins.count()).map(|k| bins.signature(k)));
    let copy = copies((0..bins.count()).map(|k| bins.items(k).into_iter()));
    let measure = egui::Painter::new(egui_ctx.clone(), egui::LayerId::background(), Rect::EVERYTHING);
    let full = paper::content(page, false);
    let landscape = page.x > page.y;
    let sheets = bins.stocks().first().is_some_and(|s| s.1.is_some());

    // Each layout's parts, and the width they take beside the drawing on a landscape page.
    let parts: Vec<Table> = sets.iter().map(|set| parts_table(bins, ctx, set, &copy)).collect();
    let parts_width = if landscape {
        let widest = parts.iter().map(|t| t.natural(&measure).iter().sum::<f32>()).fold(0.0, f32::max);
        widest.clamp(full.width() * 0.3, full.width() * 0.45)
    } else {
        full.width()
    };
    let drawing_width = if landscape { full.width() - parts_width } else { full.width() };
    let parts_height = |i: usize| parts[i].height(parts[i].rows.len());

    // One scale for all, as on the screen: their sizes compare. A sheet's drawing as large as a
    // page's frame leaves room for, its parts beside or under it.
    let side = draw::STOCK_DIMS;
    let longest = (0..bins.count()).map(|k| bins.stock(k).0).max().unwrap_or(1).max(1);
    let widest = (0..bins.count()).filter_map(|k| bins.stock(k).1).max();
    let mut scale = (drawing_width - 2.0 * PAD - 2.0 * side) / mm(longest) as f32;
    if let Some(w) = widest {
        let under = if landscape { 0.0 } else { (0..sets.len()).map(parts_height).fold(0.0, f32::max).min(full.height() * PARTS_SHARE) };
        let room = full.height() - paper::TITLE_ROW - FOOT_ROW - 2.0 * PAD - 2.0 * side - under;
        scale = scale.min(room / mm(w) as f32);
    }
    // A drawing's height: its stock's size outside it on the origin's side, a bar's pieces'
    // lengths under it.
    let drawing_height = |k: usize| {
        let (_, width, _) = bins.stock(k);
        width.map_or(side + BAR + 14.0, |w| mm(w) as f32 * scale + side + 4.0) + 2.0 * PAD
    };
    let frame_height = |i: usize| {
        let body = if landscape { drawing_height(sets[i][0]).max(parts_height(i)) } else { drawing_height(sets[i][0]) + parts_height(i) };
        paper::TITLE_ROW + body + FOOT_ROW
    };

    // Laid out page by page: the figures, the parts not placed, then the layouts.
    let unplaced = unplaced_table(&summary, ctx);
    let mut pages = paper::Pages::new(page);
    pages.put(paper::FIGURES_ROW, Item::Figures);
    if !summary.unplaced.is_empty() {
        pages.put_table(&unplaced, true, Item::Unplaced);
    }
    for i in 0..sets.len() {
        if sheets && i > 0 {
            pages.new_page();
        }
        pages.put(frame_height(i), Item::Layout(i));
    }
    let pages = pages.finish();

    // Each layout's numbers among all the bins (« 1 … 2 / 4 »).
    let total = bins.count();
    let mut first = 1;
    let numbers: Vec<String> = sets
        .iter()
        .map(|set| {
            let (a, b) = (first, first + set.len() - 1);
            first = b + 1;
            if a == b { format!("{a} / {total}") } else { format!("{a} … {b} / {total}") }
        })
        .collect();

    let mut doc = PdfDocument::new(egui_ctx)?;
    let count = pages.len();
    let meta = [heading.document.clone(), heading.date.clone(), heading.unit.clone()];
    let foot = [heading.document.clone(), heading.title.clone(), heading.date.clone()];
    for (n, items) in pages.iter().enumerate() {
        doc.page(page, |c| {
            if n == 0 {
                paper::heading(c, page, &heading.title, &meta);
            }
            paper::footer(c, page, &foot, n + 1, count);
            let content = paper::content(page, n == 0);
            for (y, item) in items {
                let at = pos2(content.left(), *y);
                match item {
                    Item::Figures => {
                        paper::figures(c, at, content.width(), &figures(&summary, ctx));
                    }
                    Item::Unplaced(rows, on) => {
                        let widths = unplaced.layout(c, content.width());
                        unplaced.draw(c, at, &widths, rows.clone(), *on, Edges::Framed);
                    }
                    Item::Layout(i) => {
                        let set = &sets[*i];
                        let r = Rect::from_min_size(at, vec2(content.width(), frame_height(*i)));
                        let body = Rect::from_min_max(pos2(r.left(), r.top() + paper::TITLE_ROW), pos2(r.right(), r.bottom() - FOOT_ROW));
                        layout_frame(c, r, &numbers[*i], &bin_name(bins.stock(set[0]), ctx.units), set.len(), bins.efficiency(set[0]));
                        let (drawing, list) = if landscape {
                            let x = body.right() - parts_width;
                            (
                                Rect::from_x_y_ranges(body.left()..=x, body.y_range()),
                                Rect::from_x_y_ranges(x..=body.right(), body.y_range()),
                            )
                        } else {
                            let y = body.top() + drawing_height(set[0]);
                            (
                                Rect::from_x_y_ranges(body.x_range(), body.top()..=y),
                                Rect::from_x_y_ranges(body.x_range(), y..=body.bottom()),
                            )
                        };
                        let grid = Stroke::new(paper::GRID, Inks::PAPER.rule);
                        if landscape {
                            c.line(&[drawing.right_top(), drawing.right_bottom()], grid);
                        } else {
                            c.line(&[drawing.left_bottom(), drawing.right_bottom()], grid);
                        }
                        bin(c, bins, ctx, &look, set[0], scale, drawing.shrink(PAD));
                        let table = &parts[*i];
                        let widths = table.layout(c, list.width());
                        let rows = 0..table.rows.len();
                        table.draw(c, list.left_top(), &widths, rows, false, Edges::Within { bottom: landscape });
                    }
                }
            }
        })?;
    }
    doc.finish()
}

/// A layout's frame within `r`: its title row — its numbers among all, its name, its count in
/// the corner from two on —, its foot row — its efficiency at the right —, its outline.
fn layout_frame(c: &mut dyn Canvas, r: Rect, numbers: &str, name: &str, count: usize, efficiency: f64) {
    let ink = Inks::PAPER;
    let title = Title {
        text: format!("{numbers}{}{name}", paper::SEP),
        strong_from: None,
        badge: (count > 1).then(|| format!("× {count}")),
        ..Title::default()
    };
    // The title as a table's without rows: its row and the rule under it.
    let head = Table { title: Some(title), headers: Vec::new(), rows: Vec::new(), align: Vec::new(), fill: 0, total: false };
    head.draw(c, r.left_top(), &[r.width()], 0..0, false, Edges::Within { bottom: false });
    let foot = r.bottom() - FOOT_ROW;
    c.line(&[pos2(r.left(), foot), pos2(r.right(), foot)], Stroke::new(paper::GRID, ink.rule));
    let runs = [
        Run::new(format!("{} ", t!("parts_list.diagram.efficiency")), FontId::proportional(8.0), ink.ink),
        Run::new(percent(efficiency, 1), crate::kit::style::semibold(8.0), ink.ink),
    ];
    paper::runs(c, pos2(r.right() - 5.0, foot + FOOT_ROW / 2.0), egui::Align2::RIGHT_CENTER, &runs, ink.rule);
    c.rect(r, Color32::TRANSPARENT, Stroke::new(paper::FRAME, ink.ink));
}

/// The summary's figures: the efficiency first, each stock used (how many, of how many when
/// counted), the diagram's figures, the parts (how many, how many not placed).
fn figures(summary: &Summary, ctx: &Ctx) -> Vec<(String, String)> {
    let efficiency = summary.efficiency.map_or_else(|| "—".to_owned(), |e| percent(e, 1));
    let mut out = vec![(t!("parts_list.diagram.efficiency"), efficiency)];
    for (name, copies, used) in &summary.stock {
        if *used > 0 || copies.is_some() {
            let value = match copies {
                Some(n) => format!("{used} / {n}"),
                None => used.to_string(),
            };
            out.push((name.clone(), value));
        }
    }
    let efficiency = t!("parts_list.diagram.efficiency");
    out.extend(summary.figures.iter().filter(|(label, _)| *label != efficiency).cloned());
    let parts: usize = ctx.group.rows.iter().map(|r| r.quantity()).sum();
    let left: usize = summary.unplaced.iter().map(|(_, n, _)| n).sum();
    let value =
        if left > 0 { format!("{parts}{}{}", paper::SEP, tp!("parts_list.diagram.unplaced_count", left)) } else { parts.to_string() };
    out.push((t!("parts_list.diagram.pieces"), value));
    out
}

/// The parts not placed, in the error's colour: their letter, name, count and why.
fn unplaced_table(summary: &Summary, ctx: &Ctx) -> Table {
    Table {
        title: Some(Title { error: true, ..Title::strong(t!("parts_list.diagram.unplaced")) }),
        headers: vec![
            t!("parts_list.column.number"),
            t!("parts_list.column.name"),
            t!("parts_list.column.quantity"),
            t!("parts_list.diagram.reason"),
        ],
        rows: summary
            .unplaced
            .iter()
            .map(|(row, n, reason)| {
                let row = &ctx.group.rows[*row];
                let why = match reason {
                    Reason::TooLarge => t!("parts_list.diagram.too_large"),
                    Reason::OutOfStock => t!("parts_list.diagram.out_of_stock"),
                };
                vec![TableCell::strong(row.letter()), TableCell::new(row.name.clone()), TableCell::new(n.to_string()), TableCell::weak(why)]
            })
            .collect(),
        align: vec![Align::Center, Align::Min, Align::Max, Align::Min],
        fill: 1,
        total: false,
    }
}

/// The parts of the bins `set`, a row per part, its quantity on one of them, in their letters'
/// order; the list's columns, a mirrored part's mark at its name's end.
fn parts_table(bins: &dyn Bins, ctx: &Ctx, set: &[usize], copy: &[Vec<usize>]) -> Table {
    use crate::workspaces::parts::table::{Column, columns};
    let (mut group, _) = bin_group(bins, ctx, set, copy);
    group.rows.sort_by_key(|r| r.number);
    let cols = columns(&group);
    Table {
        title: None,
        headers: cols.iter().map(|c| c.header(ctx.units)).collect(),
        rows: group
            .rows
            .iter()
            .map(|r| {
                cols.iter()
                    .map(|c| {
                        let text = c.cell(r, group.cut, ctx.units);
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

/// The bin `k`, at `scale`, centred across `room` from its top: drawn as on the screen, its size
/// outside it on the origin's sides, the origin's cross.
fn bin(c: &mut dyn Canvas, bins: &dyn Bins, ctx: &Ctx, look: &Look, k: usize, scale: f32, room: Rect) {
    let (length, width, _) = bins.stock(k);
    let size = vec2(mm(length) as f32 * scale, width.map_or(BAR, |w| mm(w) as f32 * scale));
    let side = draw::STOCK_DIMS;
    let below = width.is_some() && ctx.settings.origin.bottom();
    let top = room.top() + if below { 4.0 } else { side };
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
        let heading = super::Heading {
            title: "Calepinage · CP Bouleau / 18".into(),
            document: "Buffet.skraft".into(),
            date: "11/12/2026".into(),
            unit: "Millimètres".into(),
        };
        let egui_ctx = crate::kit::paper::tests::context();
        let bins = bins_of(solved).unwrap();
        let bytes = super::pdf(&egui_ctx, bins.as_ref(), &ctx, &heading, page, colours).unwrap();
        assert!(bytes.starts_with(b"%PDF"));
        if let Ok(dir) = std::env::var("SKRAFT_PRINT_SAMPLE") {
            std::fs::write(std::path::Path::new(&dir).join(name), &bytes).unwrap();
        }
        crate::kit::paper::tests::pages(&bytes)
    }

    #[test]
    fn a_sheets_diagram_prints_a_page_per_layout_its_figures_first() {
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
        assert_eq!(pages, layouts, "a page per layout, the figures over the first");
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
