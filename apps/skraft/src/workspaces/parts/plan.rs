//! A group's cutting plan (docs/decisions/0066-cutting-plans-in-the-parts-list.md): it slides
//! over the parts list, as OpenCutList's; computed off the UI thread from the solver's instance
//! of the group, cached under that instance; a summary, then each sheet or bar drawn, its parts
//! by their letter, identical ones once with their count.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use egui::{Sense, vec2};
use skraft_i18n::t;
use skraft_model::cutlist::{Group, GroupKind};
use skraft_model::cutting::{CuttingSettings, Instance, NoPlan, instance};
use skraft_model::{FastMap, Units};
use skraft_packing::linear::{self, LinearInstance, LinearPlan};
use skraft_packing::rectangle::{self, RectangleInstance, RectanglePlan};
use skraft_packing::sheet::{self, Offcut, Placement, SheetInstance, SheetItem, SheetPlan, SheetStock};
use skraft_tools::Editor;

use crate::commands::Action;
use crate::kit::style::Tip;

/// A plan computed, or why not.
pub enum Solved {
    Sheets { instance: SheetInstance, plan: SheetPlan, rows: Vec<usize> },
    Rectangle { instance: RectangleInstance, plan: RectanglePlan, rows: Vec<usize> },
    Bars { instance: LinearInstance, plan: LinearPlan, rows: Vec<usize> },
    Failed(String),
}

fn solve(instance: Instance) -> Solved {
    match instance {
        Instance::Sheets { instance, rows } => match sheet::solve(&instance) {
            Ok(plan) => Solved::Sheets { instance, plan, rows },
            Err(e) => Solved::Failed(format!("{e:?}")),
        },
        Instance::Rectangle { instance, rows } => match rectangle::solve(&instance) {
            Ok(plan) => Solved::Rectangle { instance, plan, rows },
            Err(e) => Solved::Failed(format!("{e:?}")),
        },
        Instance::Bars { instance, rows } => match linear::solve(&instance) {
            Ok(plan) => Solved::Bars { instance, plan, rows },
            Err(e) => Solved::Failed(format!("{e:?}")),
        },
    }
}

/// The key of an instance: what a plan was computed from.
fn key(instance: &Instance) -> u64 {
    let mut h = DefaultHasher::new();
    format!("{instance:?}").hash(&mut h);
    h.finish()
}

/// A document's plans: those computed, by their instance's key, and the one being computed.
#[derive(Default)]
pub struct Plans {
    cache: FastMap<u64, Arc<Solved>>,
    #[cfg(not(target_arch = "wasm32"))]
    running: Option<(u64, std::sync::mpsc::Receiver<Solved>)>,
}

impl Plans {
    /// The plan of `instance`: the cached one, else none while it is computed (started here when
    /// it is not, the plan computed before for another instance given up).
    fn get(&mut self, instance: Instance, ctx: &egui::Context) -> Option<Arc<Solved>> {
        let k = key(&instance);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some((rk, rx)) = &self.running {
            match rx.try_recv() {
                Ok(solved) => {
                    self.cache.insert(*rk, Arc::new(solved));
                    self.running = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.running = None,
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(solved) = self.cache.get(&k) {
            return Some(solved.clone());
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if self.running.as_ref().is_none_or(|(rk, _)| *rk != k) {
                let (tx, rx) = std::sync::mpsc::channel();
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(solve(instance));
                    ctx.request_repaint();
                });
                self.running = Some((k, rx));
            }
            None
        }
        // The web: no thread, computed at once (the kernel worker's later, decision 0066).
        #[cfg(target_arch = "wasm32")]
        {
            let _ = ctx;
            let solved = Arc::new(solve(instance));
            self.cache.insert(k, solved.clone());
            Some(solved)
        }
    }
}

/// The title of the plan of `group`, in its face's title bar (« Calepinage · CP Bouleau / 18 »).
pub fn title(group: &Group, units: &Units) -> String {
    let GroupKind::Material { name, dim, .. } = &group.kind else { return String::new() };
    let shown = super::table::dim_text(*dim, units).map_or(String::new(), |d| format!(" / {d}"));
    t!("parts_list.plan.title", group = format!("{name}{shown}"))
}

/// The tools of the plan's title bar, laid from its right end: « Fermer », then « Calepinage »
/// (its box again), its material's box. Whether to close it.
pub fn tools(ui: &mut egui::Ui, group: &Group, actions: &mut Vec<Action>) -> bool {
    let r = crate::kit::widgets::TextButton::new(t!("parts_list.plan.close")).small().show(ui).tip(t!("parts_list.plan.close_tip"));
    crate::kit::handles::publish(|| "parts_list_plan:close".to_owned(), r.rect);
    let close = r.clicked();
    // Computed again: its box, on the settings it was computed with (decision 0067).
    if let GroupKind::Material { material, dim, .. } = &group.kind {
        let r = crate::kit::widgets::TextButton::new(format!("{}…", t!("parts_list.plan.open")))
            .small()
            .show(ui)
            .tip(t!("parts_list.plan.again_tip"));
        crate::kit::handles::publish(|| "parts_list_plan:again".to_owned(), r.rect);
        if r.clicked() {
            actions.push(Action::OpenCutting(*material, *dim));
        }
    }
    super::table::edit(ui, group, "parts_list_plan:edit".to_owned(), None, actions);
    close
}

/// The plan of `group`, on the face sliding over the list (its title bar drawn).
pub fn show(
    ui: &mut egui::Ui,
    editor: &Editor,
    group: &Group,
    plans: &mut Plans,
    units: &Units,
    defaults: &CuttingSettings,
    actions: &mut Vec<Action>,
) {
    let doc = editor.document();
    let GroupKind::Material { material, dim, .. } = &group.kind else { return };
    // The rows in their group's order: one instance, one key, whatever the list's sort.
    let mut ordered = group.clone();
    ordered.rows.sort_by_key(|r| r.number);
    // The group's settings, else the user's defaults (decision 0067).
    let settings = doc.cutting(*material, *dim).cloned().unwrap_or_else(|| defaults.clone());
    let tolerance = skraft_model::cutlist::tolerance(units);
    let inst = match instance(doc, &ordered, &settings, tolerance) {
        Ok(i) => i,
        Err(why) => {
            let text = match why {
                NoPlan::NoStock => t!("parts_list.plan.no_stock"),
                NoPlan::Pending => t!("parts_list.plan.pending"),
                NoPlan::NotCut => t!("parts_list.plan.not_cut"),
            };
            ui.weak(text);
            return;
        }
    };
    let Some(solved) = plans.get(inst, ui.ctx()) else {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.weak(t!("parts_list.plan.computing"));
        });
        return;
    };
    let color = doc.material(*material).map_or([200, 200, 200], |m| m.color);
    let currency = doc.settings().currency.symbol().to_owned();
    crate::kit::style::card_scroll_bar(ui);
    egui::ScrollArea::vertical().id_salt("parts_list_plan").auto_shrink(false).show(ui, |ui| match solved.as_ref() {
        Solved::Sheets { instance, plan, rows } => {
            let laid: Vec<_> = plan.sheets.iter().map(|s| (s.stock, s.placements())).collect();
            let kept = sheet::kept_offcuts(instance, plan);
            let cuts: Vec<_> = plan.sheets.iter().flat_map(|s| s.cut.cuts()).collect();
            let cuts = (cuts.len(), cuts.iter().map(|c| mm(c.length)).sum::<f64>());
            let sheets = Sheets { stock: &instance.stock, items: &instance.items, laid, kept: Some(kept), cuts: Some(cuts) };
            sheets.show(ui, &ordered, rows, units, color, &currency, actions)
        }
        // Laid freely: no cut tree, so neither cuts nor offcuts (`skraft-packing`'s decision 0003).
        Solved::Rectangle { instance, plan, rows } => {
            let laid = plan.sheets.iter().map(|s| (s.stock, s.placements.clone())).collect();
            let sheets = Sheets { stock: &instance.stock, items: &instance.items, laid, kept: None, cuts: None };
            sheets.show(ui, &ordered, rows, units, color, &currency, actions)
        }
        Solved::Bars { instance, plan, rows } => bars(ui, &ordered, instance, plan, rows, units, color, &currency, actions),
        Solved::Failed(e) => {
            ui.weak(t!("parts_list.plan.failed", error = e));
        }
    });
}

/// The solver's lengths (tenths of a millimetre) in mm.
fn mm(x: i64) -> f64 {
    x as f64 / 10.0
}

/// A line of the summary.
fn line(ui: &mut egui::Ui, label: String, value: String) {
    ui.label(egui::RichText::new(label).weak());
    ui.label(value);
    ui.end_row();
}

/// The plan's cost when every stock used has a price: hundredths of the currency.
fn money(cents: i64, currency: &str) -> String {
    format!("{} {currency}", skraft_i18n::number(&format!("{:.2}", cents as f64 / 100.0)))
}

/// Sheets drawn: the colour of the parts, lighter.
fn part_fill(color: [u8; 3]) -> egui::Color32 {
    let [r, g, b] = color.map(|c| ((c as u16 + 255 * 2) / 3) as u8);
    egui::Color32::from_rgb(r, g, b)
}

/// Sheets laid, by a guillotine plan or freely: each its stock and its pieces; the offcuts kept
/// and the cuts (how many, their length in mm), when the plan knows them.
struct Sheets<'a> {
    stock: &'a [SheetStock],
    items: &'a [SheetItem],
    laid: Vec<(usize, Vec<Placement>)>,
    kept: Option<Vec<Offcut>>,
    cuts: Option<(usize, f64)>,
}

impl Sheets<'_> {
    #[allow(clippy::too_many_arguments)]
    fn show(
        &self,
        ui: &mut egui::Ui,
        group: &Group,
        rows: &[usize],
        units: &Units,
        color: [u8; 3],
        currency: &str,
        actions: &mut Vec<Action>,
    ) {
        let Sheets { stock, items, laid, kept, cuts } = self;
        // The summary: the sheets per stock, the efficiency, the offcuts kept, the cuts, the cost.
        let area = |l: i64, w: i64| mm(l) * mm(w);
        let mut per_stock: Vec<(usize, usize)> = Vec::new();
        for (s, _) in laid {
            match per_stock.iter_mut().find(|(k, _)| k == s) {
                Some((_, n)) => *n += 1,
                None => per_stock.push((*s, 1)),
            }
        }
        let stock_area: f64 = laid.iter().map(|(s, _)| area(stock[*s].length, stock[*s].width)).sum();
        let parts_area: f64 = laid.iter().flat_map(|(_, p)| p).map(|p| area(items[p.item].length, items[p.item].width)).sum();
        // An offcut of the shelf is free; a format without a price, no cost at all.
        let cost: Option<i64> = laid.iter().map(|(s, _)| if stock[*s].offcut { Some(0) } else { stock[*s].cost }).sum();
        egui::Grid::new("plan_summary").num_columns(2).spacing(vec2(16.0, 4.0)).show(ui, |ui| {
            for (k, n) in &per_stock {
                let s = &stock[*k];
                let what = if s.offcut { t!("parts_list.plan.offcut") } else { t!("parts_list.plan.sheet") };
                line(ui, format!("{what} {} x {}", units.format(mm(s.length)), units.format(mm(s.width))), format!("× {n}"));
            }
            if stock_area > 0.0 {
                line(
                    ui,
                    t!("parts_list.plan.efficiency"),
                    format!("{} %", skraft_i18n::number(&format!("{:.1}", parts_area / stock_area * 100.0))),
                );
            }
            if let Some(kept) = kept {
                let kept_area: f64 = kept.iter().map(|o| area(o.length, o.width)).sum::<f64>() / 1e6;
                line(ui, t!("parts_list.plan.kept"), format!("{} · {} m²", kept.len(), skraft_i18n::number(&format!("{kept_area:.2}"))));
            }
            if let Some((n, length)) = cuts {
                let metres = length / 1000.0;
                line(ui, t!("parts_list.plan.cuts"), format!("{n} · {} m", skraft_i18n::number(&format!("{metres:.2}"))));
            }
            if let Some(c) = cost {
                line(ui, t!("parts_list.plan.cost"), money(c, currency));
            }
        });
        ui.add_space(10.0);
        // Each sheet, identical ones once with their count.
        let mut seen: Vec<(String, usize, usize)> = Vec::new();
        for (k, (s, placements)) in laid.iter().enumerate() {
            let sig = format!("{s}:{placements:?}");
            match seen.iter_mut().find(|(g, _, _)| *g == sig) {
                Some((_, _, n)) => *n += 1,
                None => seen.push((sig, k, 1)),
            }
        }
        for (_, k, n) in seen {
            let (s, placements) = &laid[k];
            let stock = &stock[*s];
            let what = if stock.offcut { t!("parts_list.plan.offcut") } else { t!("parts_list.plan.sheet") };
            let size = format!("{} x {}", units.format(mm(stock.length)), units.format(mm(stock.width)));
            ui.label(egui::RichText::new(if n > 1 { format!("{what} {size} · × {n}") } else { format!("{what} {size}") }).strong());
            let width = ui.available_width().max(100.0);
            let scale = width / mm(stock.length) as f32;
            let (rect, _) = ui.allocate_exact_size(vec2(width, mm(stock.width) as f32 * scale), Sense::hover());
            let to = |x: i64, y: i64| egui::pos2(rect.left() + mm(x) as f32 * scale, rect.top() + mm(y) as f32 * scale);
            let painter = ui.painter_at(rect.expand(1.0));
            let v = ui.visuals();
            let stroke = egui::Stroke::new(1.0, v.text_color());
            painter.rect_filled(rect, 0.0, v.faint_bg_color);
            painter.rect_stroke(rect, 0.0, stroke, egui::StrokeKind::Inside);
            // The kept offcuts, hatched.
            for o in kept.iter().flatten().filter(|o| o.sheet == k) {
                let r = egui::Rect::from_min_max(to(o.x, o.y), to(o.x + o.length, o.y + o.width));
                hatch(&painter, r, v.weak_text_color());
                if r.width() > 60.0 && r.height() > 14.0 {
                    let text = format!("{} x {}", units.format(mm(o.length)), units.format(mm(o.width)));
                    painter.text(r.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(10.0), v.weak_text_color());
                }
            }
            // The parts, by their letter.
            for p in placements {
                let item = &items[p.item];
                let (l, w) = item.size(p.turned);
                let r = egui::Rect::from_min_max(to(p.x, p.y), to(p.x + l, p.y + w));
                let row = &group.rows[rows[p.item]];
                let hover = ui.interact(r, ui.scope_id().with(("plan_part", k, p.x, p.y)), Sense::click());
                let fill = if hover.hovered() { v.selection.bg_fill } else { part_fill(color) };
                painter.rect(r, 0.0, fill, stroke, egui::StrokeKind::Inside);
                let letter = row.letter();
                if r.height() > 26.0 && r.width() > 50.0 {
                    painter.text(
                        r.center() - vec2(0.0, 7.0),
                        egui::Align2::CENTER_CENTER,
                        &letter,
                        egui::FontId::proportional(13.0),
                        v.strong_text_color(),
                    );
                    let dims = format!("{} x {}", units.format(mm(item.length)), units.format(mm(item.width)));
                    painter.text(
                        r.center() + vec2(0.0, 7.0),
                        egui::Align2::CENTER_CENTER,
                        dims,
                        egui::FontId::proportional(10.0),
                        v.text_color(),
                    );
                } else {
                    painter.text(r.center(), egui::Align2::CENTER_CENTER, &letter, egui::FontId::proportional(11.0), v.strong_text_color());
                }
                if p.turned {
                    painter.text(
                        r.left_top() + vec2(3.0, 2.0),
                        egui::Align2::LEFT_TOP,
                        "↻",
                        egui::FontId::proportional(10.0),
                        v.text_color(),
                    );
                }
                let hover = hover.on_hover_text(format!("{letter} · {}", row.name));
                if hover.clicked() {
                    actions.push(Action::EditComponent(row.component));
                }
            }
            ui.add_space(12.0);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn bars(
    ui: &mut egui::Ui,
    group: &Group,
    instance: &LinearInstance,
    plan: &LinearPlan,
    rows: &[usize],
    units: &Units,
    color: [u8; 3],
    currency: &str,
    actions: &mut Vec<Action>,
) {
    let mut per_stock: Vec<(usize, usize)> = Vec::new();
    for b in &plan.bars {
        match per_stock.iter_mut().find(|(k, _)| *k == b.stock) {
            Some((_, n)) => *n += 1,
            None => per_stock.push((b.stock, 1)),
        }
    }
    let stock_length: f64 = plan.bars.iter().map(|b| mm(instance.stock[b.stock].length)).sum();
    let parts_length: f64 = plan.bars.iter().flat_map(|b| &b.pieces).map(|p| mm(instance.items[p.item].length)).sum();
    let kept = linear::kept_offcuts(instance, plan);
    let cost: Option<i64> =
        plan.bars.iter().map(|b| if instance.stock[b.stock].offcut { Some(0) } else { instance.stock[b.stock].cost }).sum();
    egui::Grid::new("plan_summary").num_columns(2).spacing(vec2(16.0, 4.0)).show(ui, |ui| {
        for (k, n) in &per_stock {
            let s = &instance.stock[*k];
            let what = if s.offcut { t!("parts_list.plan.offcut") } else { t!("parts_list.plan.bar") };
            line(ui, format!("{what} {}", units.format(mm(s.length))), format!("× {n}"));
        }
        if stock_length > 0.0 {
            line(
                ui,
                t!("parts_list.plan.efficiency"),
                format!("{} %", skraft_i18n::number(&format!("{:.1}", parts_length / stock_length * 100.0))),
            );
        }
        let kept_length: f64 = kept.iter().map(|o| mm(o.length)).sum::<f64>() / 1000.0;
        line(ui, t!("parts_list.plan.kept"), format!("{} · {} m", kept.len(), skraft_i18n::number(&format!("{kept_length:.2}"))));
        let cuts: usize = plan.bars.iter().map(|b| b.pieces.len()).sum();
        line(ui, t!("parts_list.plan.cuts"), cuts.to_string());
        if let Some(c) = cost {
            line(ui, t!("parts_list.plan.cost"), money(c, currency));
        }
    });
    ui.add_space(10.0);
    let mut seen: Vec<(String, usize, usize)> = Vec::new();
    for (k, b) in plan.bars.iter().enumerate() {
        let sig = format!("{}:{:?}", b.stock, b.pieces.iter().map(|p| (p.item, p.offset)).collect::<Vec<_>>());
        match seen.iter_mut().find(|(g, _, _)| *g == sig) {
            Some((_, _, n)) => *n += 1,
            None => seen.push((sig, k, 1)),
        }
    }
    let longest = plan.bars.iter().map(|b| instance.stock[b.stock].length).max().unwrap_or(1).max(1);
    for (_, k, n) in seen {
        let b = &plan.bars[k];
        let stock = &instance.stock[b.stock];
        let what = if stock.offcut { t!("parts_list.plan.offcut") } else { t!("parts_list.plan.bar") };
        let size = units.format(mm(stock.length));
        ui.label(egui::RichText::new(if n > 1 { format!("{what} {size} · × {n}") } else { format!("{what} {size}") }).strong());
        // Bars at one scale, the longest across the width.
        let scale = ui.available_width().max(100.0) / mm(longest) as f32;
        let (rect, _) = ui.allocate_exact_size(vec2(mm(stock.length) as f32 * scale, 28.0), Sense::hover());
        let painter = ui.painter_at(rect.expand(1.0));
        let v = ui.visuals();
        let stroke = egui::Stroke::new(1.0, v.text_color());
        painter.rect_filled(rect, 0.0, v.faint_bg_color);
        painter.rect_stroke(rect, 0.0, stroke, egui::StrokeKind::Inside);
        for o in kept.iter().filter(|o| o.bar == k) {
            let r = egui::Rect::from_min_max(
                egui::pos2(rect.left() + mm(o.offset) as f32 * scale, rect.top()),
                egui::pos2(rect.left() + mm(o.offset + o.length) as f32 * scale, rect.bottom()),
            );
            hatch(&painter, r, v.weak_text_color());
        }
        for p in &b.pieces {
            let length = instance.items[p.item].length;
            let r = egui::Rect::from_min_max(
                egui::pos2(rect.left() + mm(p.offset) as f32 * scale, rect.top()),
                egui::pos2(rect.left() + mm(p.offset + length) as f32 * scale, rect.bottom()),
            );
            let row = &group.rows[rows[p.item]];
            let hover = ui.interact(r, ui.scope_id().with(("plan_piece", k, p.offset)), Sense::click());
            let fill = if hover.hovered() { v.selection.bg_fill } else { part_fill(color) };
            painter.rect(r, 0.0, fill, stroke, egui::StrokeKind::Inside);
            let letter = row.letter();
            let text = if r.width() > 70.0 { format!("{letter} · {}", units.format(mm(length))) } else { letter.clone() };
            painter.text(r.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(11.0), v.strong_text_color());
            let hover = hover.on_hover_text(format!("{letter} · {}", row.name));
            if hover.clicked() {
                actions.push(Action::EditComponent(row.component));
            }
        }
        ui.add_space(10.0);
    }
}

/// An offcut kept: hatched within `r`.
fn hatch(painter: &egui::Painter, r: egui::Rect, ink: egui::Color32) {
    let p = painter.with_clip_rect(r);
    let stroke = egui::Stroke::new(1.0, ink.gamma_multiply(0.6));
    let step = 7.0;
    let mut x = r.left() - r.height();
    while x < r.right() {
        p.line_segment([egui::pos2(x, r.bottom()), egui::pos2(x + r.height(), r.top())], stroke);
        x += step;
    }
    p.rect_stroke(r, 0.0, egui::Stroke::new(1.0, ink), egui::StrokeKind::Inside);
}
