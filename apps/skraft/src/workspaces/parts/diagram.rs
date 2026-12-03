//! A group's cutting diagram (docs/decisions/0066-cutting-plans-in-the-parts-list.md): it slides
//! over the parts list, as OpenCutList's; computed off the UI thread from the solver's instance
//! of the group, cached under that instance; a summary, then each sheet or bar drawn, its parts
//! by their letter, identical ones once with their count.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

mod draw;

use egui::{Sense, vec2};
use skraft_i18n::t;
use skraft_model::cutlist::{Group, GroupKind};
use skraft_model::cutting::{CuttingSettings, Instance, NoDiagram, Problem, instance};
use skraft_model::{FastMap, Spec, Units};
use skraft_packing::Solution;
use skraft_packing::linear::{self, Linear};
use skraft_packing::sheet::guillotine::{self, Guillotine, Offcut, SawCut};
use skraft_packing::sheet::rectangle::Rectangle;
use skraft_packing::sheet::{Placement, RectItem, SheetStock};
use skraft_tools::Editor;

use crate::commands::Action;
use crate::kit::style::Tip;
use draw::{Frame, Kerf, Look, mm};

/// A solution computed, or why not.
pub enum Solved {
    Sheets { instance: skraft_packing::Instance<Guillotine>, solution: Solution<Guillotine>, rows: Vec<usize> },
    Rectangle { instance: skraft_packing::Instance<Rectangle>, solution: Solution<Rectangle>, rows: Vec<usize> },
    Bars { instance: skraft_packing::Instance<Linear>, solution: Solution<Linear>, rows: Vec<usize> },
    Failed(String),
}

/// `instance` solved here (desktop: on a thread; the web solves in its worker).
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn solve(instance: Instance) -> Solved {
    match instance {
        Instance::Sheets { instance, rows } => match skraft_packing::solve(&instance) {
            Ok(solution) => Solved::Sheets { instance, solution, rows },
            Err(e) => Solved::Failed(format!("{e:?}")),
        },
        Instance::Rectangle { instance, rows } => match skraft_packing::solve(&instance) {
            Ok(solution) => Solved::Rectangle { instance, solution, rows },
            Err(e) => Solved::Failed(format!("{e:?}")),
        },
        Instance::Bars { instance, rows } => match skraft_packing::solve(&instance) {
            Ok(solution) => Solved::Bars { instance, solution, rows },
            Err(e) => Solved::Failed(format!("{e:?}")),
        },
    }
}

/// The key of an instance: what a solution was computed from.
fn key(instance: &Instance) -> u64 {
    let mut h = DefaultHasher::new();
    format!("{instance:?}").hash(&mut h);
    h.finish()
}

/// A document's solutions: those computed, by their instance's key, and the one being computed:
/// on a thread (desktop), in the solvers' web worker (the web, docs/model/packing.md#in-skraft).
#[derive(Default)]
pub struct Solutions {
    cache: FastMap<u64, Arc<Solved>>,
    running: Option<(u64, Running)>,
    #[cfg(target_arch = "wasm32")]
    packer: crate::system::packing::Packer,
}

/// What is being computed: the thread's answer to come.
#[cfg(not(target_arch = "wasm32"))]
type Running = std::sync::mpsc::Receiver<Solved>;

/// What is being computed: the worker's diagram, and its instance, which the answer is read
/// against.
#[cfg(target_arch = "wasm32")]
struct Running {
    id: u32,
    instance: Instance,
}

impl Solutions {
    /// The solution of `instance`: the cached one, else none while it is computed (started here
    /// when it is not, the solution computed before for another instance given up).
    fn get(&mut self, instance: Instance, ctx: &egui::Context) -> Option<Arc<Solved>> {
        let k = key(&instance);
        self.receive();
        if let Some(solved) = self.cache.get(&k) {
            return Some(solved.clone());
        }
        if self.running.as_ref().is_none_or(|(rk, _)| *rk != k) {
            self.running = Some((k, self.start(instance, ctx)));
        }
        None
    }

    /// Caches the solution being computed once it has come.
    #[cfg(not(target_arch = "wasm32"))]
    fn receive(&mut self) {
        let Some((rk, rx)) = &self.running else { return };
        match rx.try_recv() {
            Ok(solved) => {
                self.cache.insert(*rk, Arc::new(solved));
                self.running = None;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => self.running = None,
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn receive(&mut self) {
        for (id, answer) in self.packer.take() {
            if let Some((rk, running)) = self.running.take_if(|(_, r)| r.id == id) {
                self.cache.insert(rk, Arc::new(answered(running.instance, answer)));
            }
        }
    }

    /// Computes `instance` on a thread; what it computed before goes on, its solution dropped.
    #[cfg(not(target_arch = "wasm32"))]
    fn start(&mut self, instance: Instance, ctx: &egui::Context) -> Running {
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(solve(instance));
            ctx.request_repaint();
        });
        rx
    }

    /// Sends `instance` to the worker, which gives up what it computed before.
    #[cfg(target_arch = "wasm32")]
    fn start(&mut self, instance: Instance, ctx: &egui::Context) -> Running {
        self.packer.stop();
        let (name, bytes) = request(&instance);
        Running { id: self.packer.solve(ctx, name, &bytes), instance }
    }
}

/// What the solvers' worker is sent for `instance` (the protocol of `apps/packing-worker`): its
/// problem's name, its solver's instance in MessagePack.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn request(instance: &Instance) -> (&'static str, Vec<u8>) {
    let (name, bytes) = match instance {
        Instance::Sheets { instance, .. } => ("guillotine", rmp_serde::to_vec(instance)),
        Instance::Rectangle { instance, .. } => ("rectangle", rmp_serde::to_vec(instance)),
        Instance::Bars { instance, .. } => ("linear", rmp_serde::to_vec(instance)),
    };
    // Plain data: it always encodes.
    (name, bytes.unwrap_or_default())
}

/// The solution of `instance` the worker answered (`Err`: why it gave none).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn answered(instance: Instance, answer: Result<Vec<u8>, String>) -> Solved {
    fn read<P: skraft_packing::Problem>(answer: Result<Vec<u8>, String>) -> Result<Solution<P>, String>
    where
        Solution<P>: serde::de::DeserializeOwned,
    {
        rmp_serde::from_slice::<Result<Solution<P>, String>>(&answer?).map_err(|e| format!("answer: {e}"))?
    }
    let solved = match instance {
        Instance::Sheets { instance, rows } => read(answer).map(|solution| Solved::Sheets { instance, solution, rows }),
        Instance::Rectangle { instance, rows } => read(answer).map(|solution| Solved::Rectangle { instance, solution, rows }),
        Instance::Bars { instance, rows } => read(answer).map(|solution| Solved::Bars { instance, solution, rows }),
    };
    solved.unwrap_or_else(Solved::Failed)
}

/// A part's colours on the diagrams (its fill, its outline), by its number in its group: the
/// list's « N° » column shows them too.
pub fn part_colors(ui: &egui::Ui, number: usize) -> (egui::Color32, egui::Color32) {
    Look::of(ui).part(number)
}

/// The icon of the problem type `group` is cut by (its settings', else the user's defaults,
/// its material's when they ask one it cannot take): the cutting box's type bar's.
pub fn problem_icon(doc: &skraft_model::Document, group: &Group, defaults: &CuttingSettings) -> Option<egui::ImageSource<'static>> {
    let GroupKind::Material { material, dim, .. } = &group.kind else { return None };
    let Spec::Material { kind, .. } = &doc.material(*material).ok()?.spec else { return None };
    let asked = doc.cutting(*material, *dim).map_or(defaults.problem, |s| s.problem);
    Some(match skraft_model::cutting::problem_of(kind, asked)? {
        Problem::Bars => crate::kit::icons::CUTTING_BARS,
        Problem::Guillotine => crate::kit::icons::CUTTING_GUILLOTINE,
        Problem::Rectangle => crate::kit::icons::CUTTING_RECTANGLE,
    })
}

/// The title of the diagram of `group`, in its face's title bar (« Calepinage · CP Bouleau / 18 »).
pub fn title(group: &Group, units: &Units) -> String {
    let GroupKind::Material { name, dim, .. } = &group.kind else { return String::new() };
    let shown = super::table::dim_text(*dim, units).map_or(String::new(), |d| format!(" / {d}"));
    t!("parts_list.diagram.title", group = format!("{name}{shown}"))
}

/// The tools of the diagram's title bar, laid from its right end: « Fermer », then « Calepinage »
/// (its box again), its material's box. Whether to close it.
pub fn tools(ui: &mut egui::Ui, group: &Group, actions: &mut Vec<Action>) -> bool {
    let r = crate::kit::widgets::TextButton::new(t!("parts_list.diagram.close")).small().show(ui).tip(t!("parts_list.diagram.close_tip"));
    crate::kit::handles::publish(|| "parts_list_diagram:close".to_owned(), r.rect);
    let close = r.clicked();
    // Computed again: its box, on the settings it was computed with (decision 0067).
    if let GroupKind::Material { material, dim, .. } = &group.kind {
        let r = crate::kit::widgets::TextButton::new(format!("{}…", t!("parts_list.diagram.open")))
            .small()
            .show(ui)
            .tip(t!("parts_list.diagram.again_tip"));
        crate::kit::handles::publish(|| "parts_list_diagram:again".to_owned(), r.rect);
        if r.clicked() {
            actions.push(Action::OpenCutting(*material, *dim));
        }
    }
    super::table::edit(ui, group, "parts_list_diagram:edit".to_owned(), None, actions);
    close
}

/// The diagram of `group`, on the face sliding over the list (its title bar drawn).
#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut egui::Ui,
    editor: &Editor,
    group: &Group,
    solutions: &mut Solutions,
    units: &Units,
    defaults: &CuttingSettings,
    hovered: &mut Option<Vec<skraft_model::EntityPath>>,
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
                NoDiagram::NoStock => t!("parts_list.diagram.no_stock"),
                NoDiagram::Pending => t!("parts_list.diagram.pending"),
                NoDiagram::NotCut => t!("parts_list.diagram.not_cut"),
            };
            ui.weak(text);
            return;
        }
    };
    let Some(solved) = solutions.get(inst, ui.ctx()) else {
        computing(ui);
        return;
    };
    let currency = doc.settings().currency.symbol().to_owned();
    crate::kit::style::card_scroll_bar(ui);
    egui::ScrollArea::vertical().id_salt("parts_list_diagram").auto_shrink(false).show(ui, |ui| match solved.as_ref() {
        Solved::Sheets { instance, solution, rows } => {
            let laid: Vec<_> = solution.bins.iter().map(|s| (s.stock, s.placements())).collect();
            let kept = guillotine::kept_offcuts(instance, solution);
            let saw: Vec<Vec<SawCut>> = solution.bins.iter().map(|s| s.layout.cuts()).collect();
            // Counted as drawn: the origin's trims, the tree's cuts.
            let kerfs: Vec<Kerf> = solution
                .bins
                .iter()
                .zip(&saw)
                .flat_map(|(s, saw)| {
                    let stock = &instance.stock[s.stock];
                    draw::sheet_kerfs(saw, stock.length, stock.width, instance.margin, instance.spacing, settings.guillotine.first_cuts)
                })
                .collect();
            let cuts = (kerfs.len(), kerfs.iter().map(|c| mm(c.length)).sum::<f64>());
            let sheets = Sheets {
                stock: &instance.stock,
                items: &instance.items,
                laid,
                kept: Some(kept),
                cuts: Some(cuts),
                saw: Some(saw),
                spacing: instance.spacing,
                margin: instance.margin,
            };
            sheets.show(ui, &ordered, rows, units, &settings, &currency, hovered, actions)
        }
        // Laid freely: no cut tree, so neither cuts nor offcuts (`skraft-packing`'s decision 0003).
        Solved::Rectangle { instance, solution, rows } => {
            let laid = solution.bins.iter().map(|s| (s.stock, s.layout.clone())).collect();
            let sheets = Sheets {
                stock: &instance.stock,
                items: &instance.items,
                laid,
                kept: None,
                cuts: None,
                saw: None,
                spacing: instance.spacing,
                margin: instance.margin,
            };
            sheets.show(ui, &ordered, rows, units, &settings, &currency, hovered, actions)
        }
        Solved::Bars { instance, solution, rows } => {
            bars(ui, &ordered, instance, solution, rows, units, &settings, &currency, hovered, actions)
        }
        Solved::Failed(e) => {
            ui.weak(t!("parts_list.diagram.failed", error = e));
        }
    });
}

/// « Calcul du calepinage » and its spinner, in the middle of the face.
fn computing(ui: &mut egui::Ui) {
    let text = t!("parts_list.diagram.computing");
    let font = egui::TextStyle::Body.resolve(ui.style());
    let width = ui.painter().layout_no_wrap(text.clone(), font, egui::Color32::WHITE).size().x;
    let spinner = ui.spacing().interact_size.y;
    let area = ui.available_rect_before_wrap();
    let size = vec2(spinner + ui.spacing().item_spacing.x + width, spinner);
    let rect = egui::Rect::from_center_size(area.center(), size);
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
        ui.spinner();
        ui.weak(text);
    });
    ui.allocate_rect(area, Sense::hover());
}

/// A dimension on a diagram: its value without the « ~ » of a rounded one (OpenCutList's).
fn dim(units: &Units, x: i64) -> String {
    units.format(mm(x)).trim_start_matches('~').trim().to_owned()
}

/// The sheets or bars alike, by their signature: each kind's indices, in the diagram's order.
fn alike(signatures: impl Iterator<Item = String>) -> Vec<Vec<usize>> {
    let mut seen: Vec<(String, Vec<usize>)> = Vec::new();
    for (k, sig) in signatures.enumerate() {
        match seen.iter_mut().find(|(g, _)| *g == sig) {
            Some((_, ks)) => ks.push(k),
            None => seen.push((sig, vec![k])),
        }
    }
    seen.into_iter().map(|(_, ks)| ks).collect()
}

/// Which copy of its item each piece is, sheet by sheet (or bar by bar) in the diagram's order:
/// the n-th piece of an item laid is its row's n-th occurrence, as OpenCutList numbers its
/// instances (`position_in_batch`). The copies of an item are alike, the solver never tells
/// them apart: dealt in order, a piece of the diagram is one occurrence of the model.
fn copies<I: Iterator<Item = usize>>(stocks: impl Iterator<Item = I>) -> Vec<Vec<usize>> {
    let mut next: FastMap<usize, usize> = FastMap::default();
    stocks
        .map(|items| {
            items
                .map(|item| {
                    let n = next.entry(item).or_insert(0);
                    *n += 1;
                    *n - 1
                })
                .collect()
        })
        .collect()
}

/// A line of the summary.
fn line(ui: &mut egui::Ui, label: String, value: String) {
    ui.label(egui::RichText::new(label).weak());
    ui.label(value);
    ui.end_row();
}

/// The solution's cost when every stock used has a price: hundredths of the currency.
fn money(cents: i64, currency: &str) -> String {
    format!("{} {currency}", skraft_i18n::number(&format!("{:.2}", cents as f64 / 100.0)))
}

/// Sheets laid, by a guillotine solution or freely: each its stock and its pieces; the offcuts
/// kept, the cuts (how many, their length in mm) and each sheet's cuts, when the solution knows
/// them.
struct Sheets<'a> {
    stock: &'a [SheetStock],
    items: &'a [RectItem],
    laid: Vec<(usize, Vec<Placement>)>,
    kept: Option<Vec<Offcut>>,
    cuts: Option<(usize, f64)>,
    saw: Option<Vec<Vec<SawCut>>>,
    spacing: i64,
    margin: i64,
}

impl Sheets<'_> {
    #[allow(clippy::too_many_arguments)]
    fn show(
        &self,
        ui: &mut egui::Ui,
        group: &Group,
        rows: &[usize],
        units: &Units,
        settings: &CuttingSettings,
        currency: &str,
        hovered: &mut Option<Vec<skraft_model::EntityPath>>,
        actions: &mut Vec<Action>,
    ) {
        let Sheets { stock, items, laid, kept, cuts, .. } = self;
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
        egui::Grid::new("diagram_summary").num_columns(2).spacing(vec2(16.0, 4.0)).show(ui, |ui| {
            per_stock.sort_by_key(|(k, _)| (stock[*k].offcut, std::cmp::Reverse(stock[*k].length), std::cmp::Reverse(stock[*k].width)));
            for (k, n) in &per_stock {
                let s = &stock[*k];
                let what = if s.offcut { t!("parts_list.diagram.offcut") } else { t!("parts_list.diagram.sheet") };
                line(ui, format!("{what} {} x {}", units.format(mm(s.length)), units.format(mm(s.width))), format!("× {n}"));
            }
            if stock_area > 0.0 {
                line(
                    ui,
                    t!("parts_list.diagram.efficiency"),
                    format!("{} %", skraft_i18n::number(&format!("{:.1}", parts_area / stock_area * 100.0))),
                );
            }
            if let Some(kept) = kept {
                let kept_area: f64 = kept.iter().map(|o| area(o.length, o.width)).sum::<f64>() / 1e6;
                line(ui, t!("parts_list.diagram.kept"), format!("{} · {} m²", kept.len(), skraft_i18n::number(&format!("{kept_area:.2}"))));
            }
            if let Some((n, length)) = cuts {
                let metres = length / 1000.0;
                line(ui, t!("parts_list.diagram.cuts"), format!("{n} · {} m", skraft_i18n::number(&format!("{metres:.2}"))));
            }
            if let Some(c) = cost {
                line(ui, t!("parts_list.diagram.cost"), money(c, currency));
            }
        });
        ui.add_space(10.0);
        // Each sheet, identical ones once with their count.
        let mut seen = alike(laid.iter().map(|(s, placements)| format!("{s}:{placements:?}")));
        // By format: the standard ones, the largest first, then the shelf's offcuts; each in the
        // diagram's order.
        let order = |s: usize| (stock[s].offcut, std::cmp::Reverse(stock[s].length), std::cmp::Reverse(stock[s].width));
        seen.sort_by_key(|sheets| order(laid[sheets[0]].0));
        let copy = copies(laid.iter().map(|(_, p)| p.iter().map(|p| p.item)));
        let look = Look::of(ui);
        let origin = settings.origin;
        let cut = group.cut.unwrap_or([0.0, 0.0]);
        let longest = laid.iter().map(|(s, _)| stock[*s].length).max().unwrap_or(1).max(1);
        for sheets in seen {
            let (k, n) = (sheets[0], sheets.len());
            let (s, placements) = &laid[k];
            let stock = &stock[*s];
            let what = if stock.offcut { t!("parts_list.diagram.offcut") } else { t!("parts_list.diagram.sheet") };
            let size = format!("{} x {}", units.format(mm(stock.length)), units.format(mm(stock.width)));
            ui.label(egui::RichText::new(if n > 1 { format!("{what} {size} · × {n}") } else { format!("{what} {size}") }).strong());
            // Room around for the origin's cross.
            ui.add_space(4.0);
            // One scale for every sheet of the diagram, the longest across the width: their
            // proportions kept from one to the next, as the bars'.
            let scale = (ui.available_width() - 8.0).max(100.0) / mm(longest) as f32;
            let size = vec2(mm(stock.length) as f32 * scale, mm(stock.width) as f32 * scale);
            let (area, _) = ui.allocate_exact_size(size + vec2(8.0, 8.0), Sense::hover());
            let rect = area.shrink(4.0);
            let frame = Frame { rect, scale, length: stock.length, width: Some(stock.width), origin };
            let painter = ui.painter_at(area);
            painter.rect_filled(rect, 0.0, look.ground);
            painter.rect_stroke(rect, 0.0, egui::Stroke::new(1.0, look.ink), egui::StrokeKind::Outside);
            draw::trim_frame(&painter, &look, &frame, self.margin);
            // The kept offcuts, hatched, their sizes.
            for o in kept.iter().flatten().filter(|o| o.sheet == k) {
                let r = frame.rect(o.x, o.y, o.length, o.width);
                draw::hatch(&painter, r, look.weak);
                let (l, w) = (dim(units, o.length), dim(units, o.width));
                draw::dimensions(&painter, &look, r, [(&l, false), (&w, false)], None, look.weak, origin);
            }
            // The parts in their letter's colour, their letter, their cutting dimensions.
            for (j, p) in placements.iter().enumerate() {
                let item = &items[p.item];
                let (l, w) = item.size(p.turned);
                let r = frame.rect(p.x, p.y, l, w);
                let row = &group.rows[rows[p.item]];
                let hover = ui.interact(r, ui.scope_id().with(("diagram_part", k, p.x, p.y)), Sense::click());
                let (fill, outline) = look.part(row.number);
                let fill = if hover.hovered() { look.hover } else { fill };
                painter.rect(r, 0.0, fill, egui::Stroke::new(1.0, outline), egui::StrokeKind::Inside);
                let letter = row.letter();
                let at = draw::label(&painter, &look, r, &letter);
                // Along the screen's x, its length, or its width when turned.
                let (x_cut, y_cut) = if p.turned { (cut[1] != 0.0, cut[0] != 0.0) } else { (cut[0] != 0.0, cut[1] != 0.0) };
                let (x_text, y_text) = (dim(units, l), dim(units, w));
                draw::dimensions(&painter, &look, r, [(&x_text, x_cut), (&y_text, y_cut)], Some(at), look.ink, origin);
                if p.turned {
                    draw::turned(&painter, &look, r, origin);
                }
                let hover = hover.on_hover_text(format!("{letter} · {}", row.name));
                // Hovered: its occurrence marked in the view, on each identical sheet.
                if hover.hovered() {
                    *hovered = Some(sheets.iter().filter_map(|s| row.paths.get(copy[*s][j]).cloned()).collect());
                }
                if hover.clicked() {
                    actions.push(Action::EditComponent(row.component));
                }
            }
            // The saw's cuts, over the parts: a guillotine solution's.
            if let Some(saw) = &self.saw {
                let kerfs =
                    draw::sheet_kerfs(&saw[k], stock.length, stock.width, self.margin, self.spacing, settings.guillotine.first_cuts);
                let highlight = settings.guillotine.highlight_first_cuts;
                show_kerfs(ui, &painter, &look, &frame, &kerfs, true, highlight, self.spacing, units, k);
            }
            draw::origin_mark(&painter, &look, &frame);
            ui.add_space(12.0);
        }
    }
}

/// A sheet's or a bar's cuts (`k`, which), at their kerf: lit when hovered, the first ones
/// when `highlight` (`firsts`: a guillotine's, its first stage told apart), each told in its tip.
#[allow(clippy::too_many_arguments)]
fn show_kerfs(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    look: &Look,
    frame: &Frame,
    kerfs: &[Kerf],
    firsts: bool,
    highlight: bool,
    spacing: i64,
    units: &Units,
    k: usize,
) {
    for (i, c) in kerfs.iter().enumerate() {
        let r = if c.across_x { frame.rect(c.x, c.y, c.thickness, c.length) } else { frame.rect(c.x, c.y, c.length, c.thickness) };
        // Easy to hover however thin.
        let hover = ui.interact(draw::at_least(r, 7.0), ui.scope_id().with(("diagram_cut", k, i)), Sense::hover());
        let lit = hover.hovered() || (highlight && firsts && c.stage == 1);
        draw::kerf(painter, look, r, lit.then(|| draw::kerf_color(look, c, firsts)));
        if hover.hovered() {
            let title = match c.stage {
                0 => t!("parts_list.diagram.cut_trim"),
                _ if !firsts => t!("parts_list.diagram.cut"),
                1 => t!("parts_list.diagram.cut_first"),
                s => t!("parts_list.diagram.cut_stage", stage = s),
            };
            // From the origin: the solver's own corner, the diagram mirrored to it.
            let at = if c.across_x { c.x } else { c.y };
            let mut more = format!("{} : {}", t!("parts_list.diagram.cut_at"), units.format(mm(at)));
            if c.length > 0 {
                more += &format!("\n{} : {}", t!("parts_list.diagram.cut_length"), units.format(mm(c.length)));
            }
            more += &format!("\n{} : {}", t!("parts_list.diagram.cut_kerf"), units.format(mm(spacing)));
            hover.tip_more(&title, &more);
        }
    }
}

/// A bar's height on the diagram, and the band under it for its pieces' lengths (points).
const BAR: f32 = 26.0;
const BAR_DIMS: f32 = 14.0;

#[allow(clippy::too_many_arguments)]
fn bars(
    ui: &mut egui::Ui,
    group: &Group,
    instance: &skraft_packing::Instance<Linear>,
    solution: &Solution<Linear>,
    rows: &[usize],
    units: &Units,
    settings: &CuttingSettings,
    currency: &str,
    hovered: &mut Option<Vec<skraft_model::EntityPath>>,
    actions: &mut Vec<Action>,
) {
    let mut per_stock: Vec<(usize, usize)> = Vec::new();
    for b in &solution.bins {
        match per_stock.iter_mut().find(|(k, _)| *k == b.stock) {
            Some((_, n)) => *n += 1,
            None => per_stock.push((b.stock, 1)),
        }
    }
    let stock_length: f64 = solution.bins.iter().map(|b| mm(instance.stock[b.stock].length)).sum();
    let parts_length: f64 = solution.bins.iter().flat_map(|b| &b.layout).map(|p| mm(instance.items[p.item].length)).sum();
    let kept = linear::kept_offcuts(instance, solution);
    let cost: Option<i64> =
        solution.bins.iter().map(|b| if instance.stock[b.stock].offcut { Some(0) } else { instance.stock[b.stock].cost }).sum();
    egui::Grid::new("diagram_summary").num_columns(2).spacing(vec2(16.0, 4.0)).show(ui, |ui| {
        per_stock.sort_by_key(|(k, _)| (instance.stock[*k].offcut, std::cmp::Reverse(instance.stock[*k].length)));
        for (k, n) in &per_stock {
            let s = &instance.stock[*k];
            let what = if s.offcut { t!("parts_list.diagram.offcut") } else { t!("parts_list.diagram.bar") };
            line(ui, format!("{what} {}", units.format(mm(s.length))), format!("× {n}"));
        }
        if stock_length > 0.0 {
            line(
                ui,
                t!("parts_list.diagram.efficiency"),
                format!("{} %", skraft_i18n::number(&format!("{:.1}", parts_length / stock_length * 100.0))),
            );
        }
        let kept_length: f64 = kept.iter().map(|o| mm(o.length)).sum::<f64>() / 1000.0;
        line(ui, t!("parts_list.diagram.kept"), format!("{} · {} m", kept.len(), skraft_i18n::number(&format!("{kept_length:.2}"))));
        // Counted as drawn: the origin's trim, a cut past each piece short of the far margin.
        let cuts: usize = solution
            .bins
            .iter()
            .map(|b| {
                let pieces: Vec<(i64, i64)> = b.layout.iter().map(|p| (p.offset, instance.items[p.item].length)).collect();
                draw::bar_kerfs(&pieces, instance.stock[b.stock].length, instance.margin, instance.spacing).len()
            })
            .sum();
        line(ui, t!("parts_list.diagram.cuts"), cuts.to_string());
        if let Some(c) = cost {
            line(ui, t!("parts_list.diagram.cost"), money(c, currency));
        }
    });
    ui.add_space(10.0);
    let mut seen =
        alike(solution.bins.iter().map(|b| format!("{}:{:?}", b.stock, b.layout.iter().map(|p| (p.item, p.offset)).collect::<Vec<_>>())));
    // By length: the standard ones, the longest first, then the shelf's offcuts.
    let order = |s: usize| (instance.stock[s].offcut, std::cmp::Reverse(instance.stock[s].length));
    seen.sort_by_key(|bars| order(solution.bins[bars[0]].stock));
    let copy = copies(solution.bins.iter().map(|b| b.layout.iter().map(|p| p.item)));
    let look = Look::of(ui);
    let origin = settings.origin;
    let cut = group.cut.unwrap_or([0.0, 0.0]);
    let longest = solution.bins.iter().map(|b| instance.stock[b.stock].length).max().unwrap_or(1).max(1);
    for bars in seen {
        let (k, n) = (bars[0], bars.len());
        let b = &solution.bins[k];
        let stock = &instance.stock[b.stock];
        let what = if stock.offcut { t!("parts_list.diagram.offcut") } else { t!("parts_list.diagram.bar") };
        let size = units.format(mm(stock.length));
        ui.label(egui::RichText::new(if n > 1 { format!("{what} {size} · × {n}") } else { format!("{what} {size}") }).strong());
        ui.add_space(4.0);
        // Bars at one scale, the longest across the width; under each, its pieces' lengths.
        let scale = (ui.available_width() - 8.0).max(100.0) / mm(longest) as f32;
        let (area, _) = ui.allocate_exact_size(vec2(mm(stock.length) as f32 * scale + 8.0, BAR + BAR_DIMS + 4.0), Sense::hover());
        let rect = egui::Rect::from_min_size(area.min + vec2(4.0, 4.0), vec2(mm(stock.length) as f32 * scale, BAR));
        let frame = Frame { rect, scale, length: stock.length, width: None, origin };
        let painter = ui.painter_at(area);
        painter.rect_filled(rect, 0.0, look.ground);
        painter.rect_stroke(rect, 0.0, egui::Stroke::new(1.0, look.ink), egui::StrokeKind::Outside);
        draw::trim_frame(&painter, &look, &frame, instance.margin);
        // A length under its rectangle, when it fits.
        let under = |r: egui::Rect, text: String, color: egui::Color32| {
            let galley = painter.layout_no_wrap(text, egui::FontId::proportional(10.0), color);
            if galley.size().x <= r.width() {
                painter.galley(egui::pos2(r.center().x - galley.size().x / 2.0, rect.bottom() + 2.0), galley, color);
            }
        };
        for o in kept.iter().filter(|o| o.bar == k) {
            let r = frame.rect(o.offset, 0, o.length, 0);
            draw::hatch(&painter, r, look.weak);
            under(r, dim(units, o.length), look.weak);
        }
        for (j, p) in b.layout.iter().enumerate() {
            let length = instance.items[p.item].length;
            let r = frame.rect(p.offset, 0, length, 0);
            let row = &group.rows[rows[p.item]];
            let hover = ui.interact(r, ui.scope_id().with(("diagram_piece", k, p.offset)), Sense::click());
            let (fill, outline) = look.part(row.number);
            let fill = if hover.hovered() { look.hover } else { fill };
            painter.rect(r, 0.0, fill, egui::Stroke::new(1.0, outline), egui::StrokeKind::Inside);
            let letter = row.letter();
            draw::label(&painter, &look, r, &letter);
            under(r, dim(units, length), if cut[0] != 0.0 { look.error } else { look.ink });
            let hover = hover.on_hover_text(format!("{letter} · {}", row.name));
            if hover.hovered() {
                *hovered = Some(bars.iter().filter_map(|b| row.paths.get(copy[*b][j]).cloned()).collect());
            }
            if hover.clicked() {
                actions.push(Action::EditComponent(row.component));
            }
        }
        let pieces: Vec<(i64, i64)> = b.layout.iter().map(|p| (p.offset, instance.items[p.item].length)).collect();
        let kerfs = draw::bar_kerfs(&pieces, stock.length, instance.margin, instance.spacing);
        show_kerfs(ui, &painter, &look, &frame, &kerfs, false, false, instance.spacing, units, k);
        draw::origin_mark(&painter, &look, &frame);
        ui.add_space(10.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_piece_is_one_occurrence_dealt_in_order() {
        // Two sheets: A, B, A then A, A.
        let copy = copies([vec![0, 1, 0], vec![0, 0]].into_iter().map(Vec::into_iter));
        assert_eq!(copy, [vec![0, 0, 1], vec![2, 3]]);
        let seen = alike(["x", "y", "x"].into_iter().map(String::from));
        assert_eq!(seen, [vec![0, 2], vec![1]], "identical sheets together, in order");
    }

    /// What the web sends its solvers' worker reads there, and its answer here: the worker's
    /// own `run`, natively, in between.
    #[test]
    fn the_worker_answers_what_it_is_sent() {
        use skraft_packing::linear::{LinearItem, LinearStock};
        let sheets = skraft_packing::Instance {
            stock: vec![SheetStock::format(25000, 12500)],
            spacing: 40,
            margin: 100,
            keep: Some((0, 0)),
            items: vec![RectItem { length: 8000, width: 4000, copies: 3, rotate: true }],
            rules: Guillotine::default(),
        };
        let bars = skraft_packing::Instance {
            stock: vec![LinearStock::format(24000)],
            spacing: 40,
            margin: 0,
            keep: None,
            items: vec![LinearItem { length: 7000, copies: 4 }],
            rules: Linear,
        };
        let cases = [
            Instance::Rectangle {
                instance: skraft_packing::Instance {
                    stock: sheets.stock.clone(),
                    spacing: sheets.spacing,
                    margin: sheets.margin,
                    keep: sheets.keep,
                    items: sheets.items.clone(),
                    rules: Rectangle,
                },
                rows: vec![0],
            },
            Instance::Sheets { instance: sheets, rows: vec![0] },
            Instance::Bars { instance: bars, rows: vec![0] },
        ];
        for instance in cases.clone() {
            let (name, bytes) = request(&instance);
            let here = solve(instance.clone());
            let there = answered(instance, skraft_packing_worker::run(name, &bytes));
            match (here, there) {
                (Solved::Sheets { solution: a, .. }, Solved::Sheets { solution: b, .. }) => assert_eq!(a, b),
                (Solved::Rectangle { solution: a, .. }, Solved::Rectangle { solution: b, .. }) => assert_eq!(a, b),
                (Solved::Bars { solution: a, .. }, Solved::Bars { solution: b, .. }) => assert_eq!(a, b),
                _ => panic!("{name}: not the same answer"),
            }
        }
        let failed = answered(cases[2].clone(), Err("trap".into()));
        assert!(matches!(failed, Solved::Failed(why) if why == "trap"));
    }
}
