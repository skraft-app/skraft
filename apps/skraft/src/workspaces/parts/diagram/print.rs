//! A cutting diagram on paper (docs/io/printing.md#cutting-diagrams): its figures in a row of
//! cells, the parts not placed, then each layout in its frame — identical sheets or bars once,
//! numbered among all and counted in the frame's corner, drawn as on the screen ([`Bins::paint`]
//! on a PDF page), their parts in the cell beside the drawing (under it on a portrait page),
//! their efficiency at the frame's foot. A sheet on a page of its own; bars one after the other
//! while they fit. The first page headed by the diagram's title, the document, the date and the
//! unit; every page numbered at its foot.

use egui::{Align, Color32, FontId, Rect, Stroke, Vec2, pos2, vec2};
use skraft_i18n::{t, tp};

use super::draw::{self, Frame, Look, mm};
use super::{Bins, Ctx, Diagram, Lit, Summary, bin_group, bin_name, dim, percent};
use crate::kit::paper::{self, Canvas, Edges, Heading, Inks, Run, Table, TableCell, Title};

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

/// `diagram`'s bins laid out on pages `page` large (points), drawn as a PDF.
pub fn pdf(
    egui_ctx: &egui::Context,
    diagram: &mut Diagram,
    ctx: &Ctx,
    heading: &Heading,
    page: Vec2,
    colours: bool,
) -> Result<Vec<u8>, String> {
    let look = Look::paper(colours);
    let (bins, sets, copy, summary) = diagram.parts(ctx);
    let measure = egui::Painter::new(egui_ctx.clone(), egui::LayerId::background(), Rect::EVERYTHING);
    let full = paper::content(page, false);
    let landscape = page.x > page.y;
    let sheets = bins.stocks().first().is_some_and(|s| s.1.is_some());

    // Each layout's parts, and the width they take beside the drawing on a landscape page.
    let parts: Vec<Table> = sets.iter().map(|set| parts_table(bins, ctx, set, copy)).collect();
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
    let unplaced = unplaced_table(summary, ctx);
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

    paper::print(egui_ctx, page, heading, &pages, |c, at, width, item| match item {
        Item::Figures => {
            paper::figures(c, at, width, &figures(summary, ctx));
        }
        Item::Unplaced(rows, on) => {
            let widths = unplaced.layout(c, width);
            unplaced.draw(c, at, &widths, rows.clone(), *on, Edges::Framed);
        }
        Item::Layout(i) => {
            let set = &sets[*i];
            let r = Rect::from_min_size(at, vec2(width, frame_height(*i)));
            let body = Rect::from_min_max(pos2(r.left(), r.top() + paper::TITLE_ROW), pos2(r.right(), r.bottom() - FOOT_ROW));
            layout_frame(
                c,
                r,
                &numbers[*i],
                &bin_name(bins.stock(set[0]), ctx.units),
                set.len(),
                bins.efficiency(set[0]),
                &legend(bins, ctx, set[0]),
            );
            let (drawing, list) = if landscape {
                let x = body.right() - parts_width;
                (Rect::from_x_y_ranges(body.left()..=x, body.y_range()), Rect::from_x_y_ranges(x..=body.right(), body.y_range()))
            } else {
                let y = body.top() + drawing_height(set[0]);
                (Rect::from_x_y_ranges(body.x_range(), body.top()..=y), Rect::from_x_y_ranges(body.x_range(), y..=body.bottom()))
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
    })
}

/// A layout's frame within `r`: its title row — its numbers among all, its name, its count in
/// the corner from two on —, its foot row — its `legend`, its efficiency at the right —, its outline.
fn layout_frame(c: &mut dyn Canvas, r: Rect, numbers: &str, name: &str, count: usize, efficiency: f64, legend: &str) {
    let ink = Inks::PAPER;
    let title = Title {
        text: format!("{numbers}{}{name}", paper::SEP),
        strong_from: None,
        badge: (count > 1).then(|| format!("× {count}")),
        ..Title::default()
    };
    // The title as a table's without rows: its row and the rule under it.
    let head =
        Table { title: Some(title), headers: Vec::new(), spans: Vec::new(), rows: Vec::new(), align: Vec::new(), fill: 0, total: false };
    head.draw(c, r.left_top(), &[r.width()], 0..0, false, Edges::Within { bottom: false });
    let foot = r.bottom() - FOOT_ROW;
    c.line(&[pos2(r.left(), foot), pos2(r.right(), foot)], Stroke::new(paper::GRID, ink.rule));
    let runs = [
        Run::new(format!("{} ", t!("parts_list.diagram.efficiency")), FontId::proportional(8.0), ink.ink),
        Run::new(percent(efficiency, 1), crate::kit::style::semibold(8.0), ink.ink),
    ];
    paper::runs(c, pos2(r.right() - 5.0, foot + FOOT_ROW / 2.0), egui::Align2::RIGHT_CENTER, &runs, ink.rule);
    if !legend.is_empty() {
        let at = pos2(r.left() + 5.0, foot + FOOT_ROW / 2.0);
        paper::text(c, at, egui::Align2::LEFT_CENTER, legend, FontId::proportional(6.5), ink.ink);
    }
    c.rect(r, Color32::TRANSPARENT, Stroke::new(paper::FRAME, ink.ink));
}

/// What the hatches and the mark on the parts of bin `k` say, and which are machined from their
/// other side, as their tips do on the screen.
fn legend(bins: &dyn Bins, ctx: &Ctx, k: usize) -> String {
    let rows: Vec<usize> = bins.items(k).into_iter().map(|i| bins.row(i)).collect();
    let mut behind: Vec<usize> = rows.iter().copied().filter(|r| ctx.behind(*r)).collect();
    behind.sort_by_key(|r| ctx.group.rows[*r].number);
    behind.dedup();
    let numbers = || behind.iter().map(|r| ctx.group.rows[*r].number_text()).collect::<Vec<_>>().join(", ");
    let told = [
        (!behind.is_empty()).then(|| t!("parts_list.diagram.legend_behind", parts = numbers())),
        rows.iter().any(|r| ctx.hatched(*r).is_some()).then(|| t!("parts_list.diagram.legend_shaped")),
        rows.iter().any(|r| ctx.glued(*r)).then(|| t!("parts_list.diagram.legend_glued")),
        rows.iter().any(|r| ctx.untold(*r)).then(|| t!("parts_list.diagram.legend_untold")),
    ];
    told.into_iter().flatten().collect::<Vec<_>>().join(paper::SEP)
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
        spans: Vec::new(),
        rows: summary
            .unplaced
            .iter()
            .map(|(row, n, reason)| {
                let row = &ctx.group.rows[*row];
                vec![
                    TableCell::strong(row.number_text()),
                    TableCell::new(row.name.clone()),
                    TableCell::new(n.to_string()),
                    TableCell::weak(super::reason_text(reason)),
                ]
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
    let (mut group, _) = bin_group(bins, ctx, set, copy);
    group.rows.sort_by_key(|r| r.number);
    crate::workspaces::common::parts_table::rows_table(&group, ctx.units)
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

    use std::sync::Arc;

    use skraft_tools::{FlatArea, FlatPart, FlatShaped};

    use super::super::{Ctx, Diagram, Shapes, solve};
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
                elsewhere: 0,
                layers: 1,
                counted: None,
                cut: Default::default(),
                own_cut: Default::default(),
                suspect: false,
                cross_grain: false,
                turns: Vec::new(),
                bent: (i == 0).then_some(skraft_model::cutlist::BentRow { stands: [600.0, 200.0, w], flat: true }),
                pending: false,
                number: i,
                numbered: Default::default(),
            })
            .collect();
        let kind = GroupKind::Material { material: Id(100), name: "CP Bouleau".into(), dim: StdDim::Thickness(18.0), fit: Fit::Standard };
        Group { kind, category: Category::Sheet, rows, total: None, mass: None, cost: None }
    }

    /// A part of 720 × 560 seen flat, its corner off, a hole through it, a pocket, a place askew;
    /// something of it not read.
    fn corner_off() -> FlatPart {
        let area = |rings: &[&[[f32; 2]]]| {
            let points: Vec<glam::DVec2> = rings.concat().into_iter().map(|p| glam::Vec2::from(p).as_dvec2()).collect();
            let sizes: Vec<usize> = rings.iter().map(|r| r.len()).collect();
            let triangles = skraft_model::kernel::profile::ring_triangles(&points, &sizes);
            let mut from = 0;
            let rings = sizes.iter().map(|n| (from..from + n, from += n).0).collect();
            let triangles = triangles.into_iter().map(|t| t.map(|i| i as u32)).collect();
            FlatArea { points: points.iter().map(|p| p.as_vec2()).collect(), rings, triangles }
        };
        let outline = [[-360.0, -280.0], [360.0, -280.0], [360.0, 80.0], [160.0, 280.0], [-360.0, 280.0]];
        let hole = [[-300.0, -200.0], [-200.0, -200.0], [-200.0, -100.0], [-300.0, -100.0]];
        let pocket = [[100.0, -200.0], [300.0, -200.0], [300.0, -150.0], [100.0, -150.0]];
        let askew = [[-100.0, -50.0], [40.0, -50.0], [40.0, 60.0], [-100.0, 60.0]];
        let line = |points: &[[f32; 2]]| points.iter().map(|p| glam::Vec2::from(*p)).collect::<Vec<_>>();
        FlatPart {
            size: glam::DVec2::new(720.0, 560.0),
            outline: area(&[&outline, &hole]),
            floors: vec![area(&[&pocket])],
            shaped: vec![FlatShaped { area: area(&[&askew]), depths: [5.0, 8.0], through: false, steep: false }],
            borders: vec![(line(&outline), false), (line(&[outline[4], outline[0]]), true), (line(&hole), true)],
            laid_flat: true,
            partial: true,
            machined: true,
        }
    }

    /// The PDF of `diagram` for `g`: its pages counted; written where `SKRAFT_PRINT_SAMPLE` says
    /// (a folder), to be looked at.
    fn printed(g: &Group, diagram: &mut Diagram, shapes: &Shapes, name: &str, page: egui::Vec2, colours: bool) -> usize {
        let units = Units::default();
        let settings = CuttingSettings::origin(&units);
        let ctx = Ctx { group: g, units: &units, settings: &settings, money: &skraft_model::Money::default(), shapes, lit: None };
        let heading = super::Heading {
            title: "Calepinage · CP Bouleau / 18".into(),
            document: "Buffet.skraft".into(),
            date: "11/12/2026".into(),
            unit: "Millimètres".into(),
        };
        let egui_ctx = crate::kit::paper::tests::context();
        let bytes = super::pdf(&egui_ctx, diagram, &ctx, &heading, page, colours).unwrap();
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
        let mut diagram = Diagram::of(solve(skraft_model::cutting::Instance::Sheets { instance, rows: vec![0, 1, 2, 3] })).unwrap();
        let layouts = diagram.sets.len();
        let a4 = crate::kit::paper::Paper::A4;
        let pages = printed(&g, &mut diagram, &Shapes::default(), "sheets.pdf", a4.points(true), true);
        assert_eq!(pages, layouts, "a page per layout, the figures over the first");
        // The first part's shape, a corner off, a hole through and a pocket; the others' rectangles.
        let shapes = Shapes {
            flat: vec![Some(Arc::new(corner_off())), None, None, None],
            untold: vec![true, false],
            behind: vec![true, true],
            ..Shapes::default()
        };
        assert_eq!(printed(&g, &mut diagram, &shapes, "sheets-shapes.pdf", a4.points(true), true), layouts);
        printed(&g, &mut diagram, &shapes, "sheets-portrait-mono.pdf", a4.points(false), false);
        // Numbered with digits through a long list.
        let mut far = g.clone();
        for r in &mut far.rows {
            (r.number, r.numbered) = (r.number + 116, skraft_model::cutlist::NumberStyle::Digits);
        }
        assert_eq!(printed(&far, &mut diagram, &Shapes::default(), "sheets-digits.pdf", a4.points(true), true), layouts);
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
        let mut diagram = Diagram::of(solve(skraft_model::cutting::Instance::Bars { instance, rows: vec![0, 1, 2] })).unwrap();
        let pages = printed(&g, &mut diagram, &Shapes::default(), "bars.pdf", crate::kit::paper::Paper::A4.points(true), true);
        assert!(pages <= 3, "bars grouped: {pages} pages");
    }
}
