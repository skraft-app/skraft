//! A group's cutting diagram (docs/decisions/0066-cutting-plans-in-the-parts-list.md): it slides
//! over the parts list, as OpenCutList's; computed off the UI thread from the solver's instance
//! of the group, cached under that instance; its summary's tile heading its sheets or bars as
//! thumbnails, identical ones once with their count, beside the one chosen, drawn large, its
//! parts by their letter and listed under it.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

mod draw;
pub mod flat;
mod print;

use egui::{Sense, vec2};
use glam::DVec2;
use skraft_i18n::t;
use skraft_model::cutlist::{Group, GroupKind, Row, RowKey, Total};
use skraft_model::cutting::{CuttingSettings, Instance, NoDiagram, PartShapes, instance};
use skraft_model::{FastMap, Id, Money, Units};
use skraft_packing::linear::{self, Linear};
use skraft_packing::sheet::guillotine::{self, Guillotine, Offcut, SawCut};
use skraft_packing::sheet::rectangle::Rectangle;
use skraft_packing::sheet::{Placement, RectItem, SheetStock};
use skraft_packing::{Reason, Solution, Unplaced};
use skraft_tools::{Editor, FlatPart};

use super::table::{Cell, total_value};
use crate::commands::Action;
use crate::kit::paper::Canvas;
use crate::kit::style::Tip;
use crate::kit::widgets::MenuEntry;
use crate::kit::widgets::title_button;
use crate::workspaces::common::parts_table::made_marks;
use crate::workspaces::parts::dialogs::print::Output;
use draw::{Frame, Kerf, Look, mm};
use skraft_model::kernel::flat_file::FlatFormat;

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
    instance.hash(&mut h);
    h.finish()
}

/// A solution's diagram: its bins, and what is derived from them once, not at each frame it is
/// shown — the bins alike ([`alike`]), each piece's copy ([`copies`]), the summary.
struct Diagram {
    bins: Box<dyn Bins>,
    sets: Vec<Vec<usize>>,
    copy: Vec<Vec<usize>>,
    /// The summary, and what its texts were written with.
    summary: Option<(Written, Summary)>,
}

/// What a summary's texts depend on besides its solution: the language, the units, the
/// settings (the cuts drawn), how money is written.
#[derive(PartialEq)]
struct Written {
    locale: String,
    units: Units,
    settings: CuttingSettings,
    money: Money,
}

impl Written {
    fn of(ctx: &Ctx) -> Written {
        let (units, settings, money) = (ctx.units.clone(), ctx.settings.clone(), ctx.money.clone());
        Written { locale: skraft_i18n::locale(), units, settings, money }
    }

    fn is_for(&self, ctx: &Ctx) -> bool {
        self.units == *ctx.units && self.settings == *ctx.settings && self.money == *ctx.money && self.locale == skraft_i18n::locale()
    }
}

impl Diagram {
    /// The diagram of `solved`, or why there is none.
    fn of(solved: Solved) -> Result<Diagram, String> {
        let bins = bins_of(solved)?;
        let sets = alike((0..bins.count()).map(|k| bins.signature(k)));
        let copy = copies((0..bins.count()).map(|k| bins.items(k).into_iter()));
        Ok(Diagram { bins, sets, copy, summary: None })
    }

    /// Its bins, the bins alike, each piece's copy, and its summary written as `ctx` asks
    /// (written again only when that changed).
    #[allow(clippy::type_complexity)]
    fn parts(&mut self, ctx: &Ctx) -> (&dyn Bins, &[Vec<usize>], &[Vec<usize>], &Summary) {
        if !self.summary.as_ref().is_some_and(|(w, _)| w.is_for(ctx)) {
            self.summary = Some((Written::of(ctx), Summary::of(self.bins.as_ref(), ctx)));
        }
        let summary = &self.summary.as_ref().expect("written above").1;
        (self.bins.as_ref(), &self.sets, &self.copy, summary)
    }
}

/// A document's solutions: those computed, by their instance's key, and the one being computed:
/// on a thread (desktop), in the solvers' web worker (the web, docs/model/packing.md#in-skraft).
/// Each with its instance, compared whole: two instances of one key are told apart.
#[derive(Default)]
pub struct Solutions {
    /// Each solution's instance and diagram, or why the solver gave none.
    cache: FastMap<u64, (Instance, Result<Diagram, String>)>,
    running: Option<(Instance, Running)>,
    #[cfg(target_arch = "wasm32")]
    packer: crate::system::packing::Packer,
}

/// What is being computed: the thread's answer to come.
#[cfg(not(target_arch = "wasm32"))]
type Running = std::sync::mpsc::Receiver<Solved>;

/// What is being computed: the worker's diagram.
#[cfg(target_arch = "wasm32")]
struct Running {
    id: u32,
}

impl Solutions {
    /// The diagram of `instance`'s solution, or why there is none: the cached one, else none
    /// while it is computed (started here when it is not, the solution computed before for
    /// another instance given up).
    fn get(&mut self, instance: Instance, ctx: &egui::Context) -> Option<&mut Result<Diagram, String>> {
        let k = key(&instance);
        self.receive();
        let cached = self.cache.get(&k).is_some_and(|(of, _)| *of == instance);
        if !cached && self.running.as_ref().is_none_or(|(of, _)| *of != instance) {
            let running = self.start(&instance, ctx);
            self.running = Some((instance, running));
        }
        self.cache.get_mut(&k).filter(|_| cached).map(|(_, d)| d)
    }

    /// The diagram of `instance`'s solution, computed already; else why there is none.
    fn solved(&mut self, instance: Instance, ctx: &egui::Context) -> Result<&mut Diagram, String> {
        let solved = self.get(instance, ctx).ok_or_else(|| t!("parts_list.diagram.computing"))?;
        solved.as_mut().map_err(|e| t!("parts_list.diagram.failed", error = e))
    }

    /// Caches the solution being computed once it has come.
    #[cfg(not(target_arch = "wasm32"))]
    fn receive(&mut self) {
        let Some((_, rx)) = &self.running else { return };
        match rx.try_recv() {
            Ok(solved) => {
                if let Some((of, _)) = self.running.take() {
                    self.cache.insert(key(&of), (of, Diagram::of(solved)));
                }
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => self.running = None,
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn receive(&mut self) {
        for (id, answer) in self.packer.take() {
            if let Some((of, _)) = self.running.take_if(|(_, r)| r.id == id) {
                let diagram = Diagram::of(answered(of.clone(), answer));
                self.cache.insert(key(&of), (of, diagram));
            }
        }
    }

    /// Computes `instance` on a thread; what it computed before goes on, its solution dropped.
    #[cfg(not(target_arch = "wasm32"))]
    fn start(&mut self, instance: &Instance, ctx: &egui::Context) -> Running {
        let (tx, rx) = std::sync::mpsc::channel();
        let (ctx, instance) = (ctx.clone(), instance.clone());
        std::thread::spawn(move || {
            let _ = tx.send(solve(instance));
            ctx.request_repaint();
        });
        rx
    }

    /// Sends `instance` to the worker, which gives up what it computed before.
    #[cfg(target_arch = "wasm32")]
    fn start(&mut self, instance: &Instance, ctx: &egui::Context) -> Running {
        self.packer.stop();
        let (name, bytes) = request(instance);
        Running { id: self.packer.solve(ctx, name, &bytes) }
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

/// The title of the diagram of `group`, in its face's title bar (« Calepinage · CP Bouleau / 18 »).
pub fn title(group: &Group, units: &Units, checked: usize) -> String {
    let GroupKind::Material { name, dim, .. } = &group.kind else { return String::new() };
    // As the parts list writes a group's title (its catalog's « %{material} / %{dim} »).
    let dim = crate::workspaces::common::parts_table::dim_text(*dim, units);
    let group = crate::workspaces::common::parts_table::title_text(name, dim.as_deref()).0;
    if checked > 0 {
        skraft_i18n::tp!("parts_list.diagram.title_checked", checked, group = group)
    } else {
        t!("parts_list.diagram.title", group = group)
    }
}

/// The tools of the diagram's title bar, laid from its right end: « Fermer », then « Calepinage »
/// (its box again), its material's box. Whether to close it.
pub fn tools(
    ui: &mut egui::Ui,
    doc: &skraft_model::Document,
    group: &Group,
    defaults: &CuttingSettings,
    actions: &mut Vec<Action>,
) -> bool {
    let r = crate::kit::widgets::TextButton::new(t!("parts_list.diagram.close")).small().show(ui).tip(t!("parts_list.diagram.close_tip"));
    crate::kit::handles::publish(|| "parts_list_diagram:close".to_owned(), r.rect);
    let close = r.clicked();
    // Computed again: its box, on the settings it was computed with (decision 0067).
    if let GroupKind::Material { material, dim, .. } = &group.kind {
        let r = crate::kit::widgets::TextButton::new(format!("{}…", t!("parts_list.diagram.open")))
            .icon(crate::kit::icons::CUTTING_DIAGRAM)
            .small()
            .show(ui)
            .tip(t!("parts_list.diagram.again_tip"));
        crate::kit::handles::publish(|| "parts_list_diagram:again".to_owned(), r.rect);
        if r.clicked() {
            actions.push(Action::OpenCutting(*material, *dim));
        }
    }
    // Printed, its box first (docs/io/printing.md#cutting-diagrams).
    let print_tip = format!("{}…", t!("parts_list.diagram.print_tip"));
    if title_button(ui, crate::kit::icons::PRINT, &print_tip, "parts_list_diagram:print".to_owned()).clicked() {
        actions.push(Action::PrintCutting(Output::Print));
    }
    // Exported: as a PDF, or its sheets as DXF or SVG files (docs/io/flat-export.md#a-diagrams-sheets),
    // each its box first.
    let export = title_button(ui, crate::kit::icons::EXPORT, &t!("parts_list.diagram.export_tip"), "parts_list_diagram:export".to_owned());
    egui::Popup::menu(&export).style(crate::kit::style::menu).show(|ui| {
        let entry = |label: String, handle: &str| MenuEntry::new(format!("{label}…")).handle(format!("parts_list_diagram:{handle}"));
        if entry(t!("parts_list.diagram.export_pdf"), "pdf").show(ui) {
            actions.push(Action::PrintCutting(Output::Pdf));
        }
        let bars = (!flat::has_sheets(doc, group, defaults)).then(|| t!("parts_list.diagram.flat_bars"));
        for (label, format) in [(t!("flat_layers.dxf"), FlatFormat::Dxf), (t!("flat_layers.svg"), FlatFormat::Svg)] {
            if entry(label, format.extension()).refused(bars.clone()).show(ui) {
                actions.push(Action::ExportSheets(format));
            }
        }
    });
    super::table::edit(ui, group, "parts_list_diagram:edit".to_owned(), None, actions);
    close
}

/// The diagram of `group`, on the face sliding over the list (its title bar drawn).
#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut egui::Ui,
    editor: &Editor,
    mut group: Group,
    solutions: &mut Solutions,
    units: &Units,
    defaults: &CuttingSettings,
    hovered: &mut Option<Vec<skraft_model::EntityPath>>,
    actions: &mut Vec<Action>,
) {
    let doc = editor.document();
    let GroupKind::Material { material, dim, .. } = group.kind else { return };
    // The rows in their group's order: one instance, one key, whatever the list's sort.
    group.rows.sort_by_key(|r| r.number);
    // The group's settings, else the user's defaults (decision 0067).
    let settings = doc.cutting(material, dim).cloned().unwrap_or_else(|| defaults.clone());
    let tolerance = skraft_model::cutlist::tolerance(units);
    let inst = match instance(doc, &group, &settings, tolerance) {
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
    let shapes = shapes(editor, &group, &inst, settings.shapes);
    if !shapes.missing.is_empty() {
        actions.push(Action::SeeFlat(shapes.missing.clone(), settings.shapes));
    }
    if !shapes.missing_behind.is_empty() {
        actions.push(Action::SeeFlat(shapes.missing_behind.clone(), settings.shapes.behind()));
    }
    let Some(solved) = solutions.get(inst, ui.ctx()) else {
        computing(ui);
        return;
    };
    let ctx = Ctx { group: &group, units, settings: &settings, money: &doc.settings().money, shapes: &shapes, lit: None };
    match solved {
        Ok(diagram) => browse(ui, diagram, ctx, hovered, actions),
        Err(e) => {
            ui.weak(t!("parts_list.diagram.failed", error = e));
        }
    }
}

/// The shapes a diagram draws its parts by.
#[derive(Default)]
struct Shapes {
    /// By the group's row; none: its rectangle.
    flat: Vec<Option<Arc<FlatPart>>>,
    /// Those of which something is not drawn, by the group's row.
    untold: Vec<bool>,
    /// Those in layers with something left to make once they are glued up, not drawn: no depth in
    /// it is one layer's, by the group's row.
    glued: Vec<bool>,
    /// Those machined from their other side too, by the group's row.
    behind: Vec<bool>,
    /// The parts not seen from their other side yet.
    missing_behind: Vec<Id>,
    /// The parts not seen flat yet.
    missing: Vec<Id>,
}

/// How far a part seen flat may be from its cutting dimensions (mm): past it something of it was
/// not seen, and its rectangle is drawn.
const SAME_SIZE: f64 = 0.5;

/// The shapes of `group`'s parts seen from `side`; none for bars.
fn shapes(editor: &Editor, group: &Group, instance: &Instance, side: PartShapes) -> Shapes {
    let mut out = Shapes::default();
    if side == PartShapes::Rectangle || matches!(instance, Instance::Bars { .. }) {
        return out;
    }
    for r in &group.rows {
        let flat = editor.flat_part(r.component, side);
        if flat.is_none() {
            out.missing.push(r.component);
        }
        let behind = editor.flat_part(r.component, side.behind());
        if behind.is_none() {
            out.missing_behind.push(r.component);
        }
        let behind = behind.flatten().is_some_and(|f| f.machined);
        let layered = r.layers > 1;
        out.behind.push(behind && !layered);
        let whole = |f: &&Arc<FlatPart>| r.dims.is_some_and(|[l, w, _]| f.size.abs_diff_eq(DVec2::new(l, w), SAME_SIZE));
        let drawn = flat.flatten().filter(whole).cloned();
        // The layers of a bent part are longer than it is: rectangles, trimmed once glued up.
        let laminated = layered && r.bent.is_some_and(|b| b.flat) && drawn.is_none();
        let left = flat.flatten().is_some_and(|f| behind || f.has_depths() || (laminated && !f.is_rectangle()));
        out.glued.push(layered && left);
        out.untold.push(flat.is_some() && !laminated && drawn.as_ref().is_none_or(|f| f.partial));
        out.flat.push(drawn);
    }
    out
}

/// A solution's bins as the diagram shows them, or why there is none.
fn bins_of(solved: Solved) -> Result<Box<dyn Bins>, String> {
    Ok(match solved {
        Solved::Sheets { instance, solution, rows } => Box::new(Sheets {
            laid: solution.bins.iter().map(|s| (s.stock, s.placements())).collect(),
            kept: Some(guillotine::kept_offcuts(&instance, &solution)),
            unplaced: skraft_packing::unplaced(&instance, &solution),
            saw: Some(solution.bins.iter().map(|s| s.layout.cuts()).collect()),
            spacing: instance.spacing,
            margin: instance.margin,
            stock: instance.stock,
            items: instance.items,
            rows,
        }),
        // Laid freely: no cut tree, so neither cuts nor offcuts (`skraft-packing`'s decision 0003).
        Solved::Rectangle { instance, solution, rows } => Box::new(Sheets {
            unplaced: skraft_packing::unplaced(&instance, &solution),
            laid: solution.bins.into_iter().map(|s| (s.stock, s.layout)).collect(),
            kept: None,
            saw: None,
            spacing: instance.spacing,
            margin: instance.margin,
            stock: instance.stock,
            items: instance.items,
            rows,
        }),
        Solved::Bars { instance, solution, rows } => {
            let kept = linear::kept_offcuts(&instance, &solution);
            Box::new(Bars { instance, solution, rows, kept })
        }
        Solved::Failed(e) => return Err(e),
    })
}

/// What the diagram of `group`, its rows put in their order, is computed from; or why there is
/// none.
fn asked(editor: &Editor, group: &mut Group, defaults: &CuttingSettings) -> Result<(CuttingSettings, Instance), String> {
    let doc = editor.document();
    let not_cut = || t!("parts_list.diagram.not_cut");
    let GroupKind::Material { material, dim, .. } = group.kind else { return Err(not_cut()) };
    group.rows.sort_by_key(|r| r.number);
    let settings = doc.cutting(material, dim).cloned().unwrap_or_else(|| defaults.clone());
    let tolerance = skraft_model::cutlist::tolerance(&doc.settings().units);
    let instance = instance(doc, group, &settings, tolerance).map_err(|_| not_cut())?;
    Ok((settings, instance))
}

/// The diagram of `group` printed (docs/io/printing.md#cutting-diagrams): its solution
/// computed already, else `Err`. `document`, the document's name in the pages' heading.
#[allow(clippy::too_many_arguments)]
pub fn pdf(
    egui_ctx: &egui::Context,
    editor: &Editor,
    mut group: Group,
    solutions: &mut Solutions,
    defaults: &CuttingSettings,
    document: &str,
    page: egui::Vec2,
    colours: bool,
    checked: usize,
) -> Result<Vec<u8>, String> {
    let doc = editor.document();
    let units = &doc.settings().units;
    let (settings, inst) = asked(editor, &mut group, defaults)?;
    // What is printed is what the diagram will show: its shapes waited for as its solution.
    let shapes = shapes(editor, &group, &inst, settings.shapes);
    let diagram = solutions.solved(inst, egui_ctx)?;
    if !(shapes.missing.is_empty() && shapes.missing_behind.is_empty()) {
        return Err(t!("parts_list.diagram.computing"));
    }
    let ctx = Ctx { group: &group, units, settings: &settings, money: &doc.settings().money, shapes: &shapes, lit: None };
    let heading = crate::kit::paper::Heading {
        title: title(&group, units, checked),
        document: document.to_owned(),
        date: crate::system::dates::today(),
        unit: units.length.name(),
    };
    print::pdf(egui_ctx, diagram, &ctx, &heading, page, colours)
}

/// What a diagram draws with: its group (its rows in their order), the settings it was
/// computed with, and the row hovered in its sheet's parts.
struct Ctx<'a> {
    group: &'a Group,
    units: &'a Units,
    settings: &'a CuttingSettings,
    money: &'a Money,
    /// Its rows' shapes, in their order.
    shapes: &'a Shapes,
    /// The component of the row hovered under the sheet shown (the frame before): its pieces lit.
    lit: Option<RowKey>,
}

impl Ctx<'_> {
    /// The shape row `row` is drawn by, `turned` in its sheet; none: its rectangle.
    fn shape(&self, row: usize, turned: bool, floors: bool) -> Option<draw::Shape<'_>> {
        let flat = self.shapes.flat.get(row)?.as_deref()?;
        let r = &self.group.rows[row];
        Some(draw::Shape { flat, turned, mirrored: r.mirrored, floors, depths: r.layers == 1 })
    }

    /// Is something of row `row` not drawn?
    fn untold(&self, row: usize) -> bool {
        self.shapes.untold.get(row).is_some_and(|u| *u)
    }

    /// Is something of row `row` to be made once its layers are glued up, and not drawn?
    fn glued(&self, row: usize) -> bool {
        self.shapes.glued.get(row).is_some_and(|g| *g)
    }

    /// Is row `row` machined from its other side too, which its drawing does not show?
    fn behind(&self, row: usize) -> bool {
        self.shapes.behind.get(row).is_some_and(|b| *b)
    }

    /// The shape of row `row`, when it has places hatched or borders dashed.
    fn hatched(&self, row: usize) -> Option<&FlatPart> {
        let flat = self.shapes.flat.get(row)?.as_deref()?;
        let drawn = flat.shaped_on(self.group.rows[row].layers > 1).next().is_some();
        (drawn || !flat.borders.is_empty()).then_some(flat)
    }

    /// What its drawing says that a glance does not: what its hatches are, and how deep; what is
    /// not drawn.
    fn notes(&self, row: usize) -> Vec<String> {
        let mut out: Vec<String> = super::table::made_told(&self.group.rows[row], self.units).into_iter().map(|(_, told)| told).collect();
        if let Some(flat) = self.hatched(row) {
            out.push(if flat.laid_flat { t!("parts_list.diagram.shaped_bent") } else { t!("parts_list.diagram.shaped") });
            let mut depths: Vec<String> = Vec::new();
            for s in flat.shaped_on(self.group.rows[row].layers > 1).filter(|s| !s.steep) {
                let [lo, hi] = s.depths.map(|d| self.units.format((d * 10.0).round() / 10.0));
                let told = match (s.through, lo == hi) {
                    (true, _) => t!("parts_list.diagram.shaped_through"),
                    (_, true) => hi,
                    _ => t!("parts_list.diagram.shaped_range", from = lo, to = hi),
                };
                if !depths.contains(&told) {
                    depths.push(told);
                }
            }
            if !depths.is_empty() {
                let more = if depths.len() > SHAPED_TOLD { ", …" } else { "" };
                depths.truncate(SHAPED_TOLD);
                out.push(format!("{} : {}{more}", t!("parts_list.diagram.shaped_depths"), depths.join(", ")));
            }
        }
        if self.behind(row) {
            out.push(t!("parts_list.diagram.behind"));
        }
        if self.glued(row) {
            out.push(t!("parts_list.diagram.glued"));
        }
        if self.untold(row) {
            out.push(t!("parts_list.diagram.untold"));
        }
        out
    }
}

/// A solution's bins, sheets or bars, as the diagram shows them.
trait Bins {
    /// How many the solution uses.
    fn count(&self) -> usize;
    /// Bin `k`'s stock: its length, its width (none: a bar), whether an offcut of the shelf.
    fn stock(&self, k: usize) -> (i64, Option<i64>, bool);
    /// The items laid on bin `k`, in its order.
    fn items(&self, k: usize) -> Vec<usize>;
    /// Each stock that may be used: its length, its width, whether an offcut, how many there
    /// are (none: as many as needed).
    fn stocks(&self) -> Vec<(i64, Option<i64>, bool, Option<u32>)>;
    /// Which of them bin `k` is.
    fn stock_of(&self, k: usize) -> usize;
    /// The pieces the stock could not hold, item by item, with why (`skraft-packing`'s decision
    /// 0006: a short stock places what it can).
    fn unplaced(&self) -> Vec<Unplaced>;
    /// The parts' share of the stock used; none when none is.
    fn total_efficiency(&self) -> Option<f64>;
    /// The group's row of an item.
    fn row(&self, item: usize) -> usize;
    /// What tells identical bins apart.
    fn signature(&self, k: usize) -> String;
    /// The parts' share of bin `k`'s stock.
    fn efficiency(&self, k: usize) -> f64;
    /// The summary's figures after the stock used: the efficiency, the offcuts kept, the cuts,
    /// the cost.
    fn figures(&self, ctx: &Ctx) -> Vec<(String, String)>;
    /// Bin `k` small, on its ground: its pieces in their colours.
    fn thumb(&self, c: &mut dyn Canvas, look: &Look, frame: &Frame, ctx: &Ctx, k: usize);
    /// Bin `k`'s pieces in its order: where each is drawn, its group's row.
    fn pieces_at(&self, frame: &Frame, k: usize) -> Vec<(egui::Rect, usize)>;
    /// Bin `k`'s cuts as drawn, and whether a guillotine's (its first stage told apart); none
    /// when laid freely.
    fn cuts(&self, k: usize, settings: &CuttingSettings) -> Option<(Vec<Kerf>, bool)>;
    /// The saw's kerf.
    fn spacing(&self) -> i64;
    /// Bin `k` drawn on its ground: what its margins leave, its offcuts kept, its pieces in their
    /// colours (`lit.piece` and the row `ctx.lit` lit), its cuts (`lit.cut` lit).
    fn paint(&self, c: &mut dyn Canvas, look: &Look, frame: &Frame, ctx: &Ctx, k: usize, lit: Lit);
    /// Sheet `k` as a flat file lays it; none for a bar.
    fn flat(&self, _k: usize, _settings: &CuttingSettings) -> Option<flat::SheetLaid> {
        None
    }
}

/// What is lit on a bin drawn: the piece hovered (its index in the bin), the cut hovered.
#[derive(Clone, Copy, Default)]
struct Lit {
    piece: Option<usize>,
    cut: Option<usize>,
}

/// A cut's rectangle on a bin drawn.
fn kerf_rect(frame: &Frame, c: &Kerf) -> egui::Rect {
    if c.across_x { frame.rect(c.x, c.y, c.thickness, c.length) } else { frame.rect(c.x, c.y, c.length, c.thickness) }
}

/// Bin `set[0]` drawn on the screen (`set`, the identical bins it stands for; `copy`, each
/// piece's occurrence, `copies`): its pieces and cuts hovered — lit, told in their tips, a
/// piece's occurrences marked in the view — and a piece clicked, its part's box.
#[allow(clippy::too_many_arguments)]
fn draw_bin(
    ui: &mut egui::Ui,
    painter: &mut egui::Painter,
    bins: &dyn Bins,
    look: &Look,
    frame: &Frame,
    ctx: &Ctx,
    set: &[usize],
    copy: &[Vec<usize>],
    hovered: &mut Option<Vec<skraft_model::EntityPath>>,
    actions: &mut Vec<Action>,
) {
    let k = set[0];
    let mut lit = Lit::default();
    let pieces: Vec<(egui::Response, usize)> = bins
        .pieces_at(frame, k)
        .into_iter()
        .enumerate()
        .map(|(j, (r, row))| (ui.interact(r, ui.scope_id().with(("diagram_part", k, j)), Sense::click()), row))
        .collect();
    lit.piece = pieces.iter().position(|(r, _)| r.hovered());
    let cuts = bins.cuts(k, ctx.settings);
    // Easy to hover however thin.
    let cut_hovers: Vec<egui::Response> = cuts
        .iter()
        .flat_map(|(kerfs, _)| kerfs.iter().enumerate())
        .map(|(i, c)| ui.interact(draw::at_least(kerf_rect(frame, c), 7.0), ui.scope_id().with(("diagram_cut", k, i)), Sense::hover()))
        .collect();
    lit.cut = cut_hovers.iter().position(egui::Response::hovered);
    bins.paint(painter, look, frame, ctx, k, lit);
    for (j, (response, row)) in pieces.into_iter().enumerate() {
        let notes = if response.hovered() { ctx.notes(row) } else { Vec::new() };
        let row = &ctx.group.rows[row];
        let name = format!("{} · {}", row.number_text(), row.name);
        let response = if notes.is_empty() { response.on_hover_text(name) } else { response.tip_more(&name, &notes.join("\n")) };
        // Hovered: its occurrence marked in the view, on each identical bin.
        if response.hovered() {
            *hovered = Some(set.iter().filter_map(|s| row.occurrence_of(copy[*s][j]).cloned()).collect());
        }
        if response.clicked() {
            actions.push(Action::EditComponent(row.component));
        }
    }
    if let (Some((kerfs, firsts)), Some(i)) = (&cuts, lit.cut) {
        let c = &kerfs[i];
        let title = match c.stage {
            0 => t!("parts_list.diagram.cut_trim"),
            _ if !firsts => t!("parts_list.diagram.cut"),
            1 => t!("parts_list.diagram.cut_first"),
            s => t!("parts_list.diagram.cut_stage", stage = s),
        };
        // From the origin: the solver's own corner, the diagram mirrored to it.
        let units = ctx.units;
        let at = if c.across_x { c.x } else { c.y };
        let mut more = format!("{} : {}", t!("parts_list.diagram.cut_at"), units.format(mm(at)));
        if c.length > 0 {
            more += &format!("\n{} : {}", t!("parts_list.diagram.cut_length"), units.format(mm(c.length)));
        }
        more += &format!("\n{} : {}", t!("parts_list.diagram.cut_kerf"), units.format(mm(bins.spacing())));
        cut_hovers[i].clone().tip_more(&title, &more);
    }
}

/// How many depths of a part's hatched places its tip tells.
const SHAPED_TOLD: usize = 4;

/// A bin's cuts drawn, `lit` lit, the first ones when `highlight` (`firsts`: a guillotine's).
fn paint_kerfs(c: &mut dyn Canvas, look: &Look, frame: &Frame, kerfs: &[Kerf], firsts: bool, highlight: bool, lit: Option<usize>) {
    for (i, k) in kerfs.iter().enumerate() {
        let on = lit == Some(i) || (highlight && firsts && k.stage == 1);
        draw::kerf(c, look, kerf_rect(frame, k), on.then(|| draw::kerf_color(look, k, firsts)));
    }
}

/// The thumbnails' column, and under it the card too narrow for it: they go to a strip.
const COLUMN: f32 = 112.0;
const NARROW: f32 = 480.0;
/// A thumbnail's picture's width for the longest stock, its margin within its tile, a bar's
/// height in it (points).
const THUMB: f32 = 96.0;
const THUMB_PAD: f32 = 5.0;
const THUMB_BAR: f32 = 8.0;
/// The highest a thumbnail's picture goes: a sheet higher than long kept small.
const THUMB_HIGH: f32 = 120.0;
/// The room around the tables of the large column, on top and on the sides (points).
const TABLE_PAD: f32 = 4.0;
/// The room between the thumbnails and the sheet shown.
const SPLIT: f32 = 12.0;

/// A bin's name: « Panneau 2440 x 1220 », « Barre 2500 », « Chute … ».
fn bin_name((length, width, offcut): (i64, Option<i64>, bool), units: &Units) -> String {
    let what = match (offcut, width) {
        (true, _) => t!("parts_list.diagram.offcut"),
        (false, Some(_)) => t!("parts_list.diagram.sheet"),
        (false, None) => t!("parts_list.diagram.bar"),
    };
    match width {
        Some(w) => format!("{what} {} x {}", units.format(mm(length)), units.format(mm(w))),
        None => format!("{what} {}", units.format(mm(length))),
    }
}

/// A share as a percentage, `decimals` after the point.
fn percent(share: f64, decimals: usize) -> String {
    format!("{} %", skraft_i18n::number(&format!("{:.*}", decimals, share * 100.0)))
}

/// The diagram (docs/ui/parts-list.md#a-groups-cutting-diagram): its summary's tile, then the
/// bins' thumbnails, identical ones once, in a column (a strip when the card is narrow) beside
/// what is chosen, large: the summary, or a bin drawn, its parts listed under it; all the bins
/// at one scale.
fn browse(
    ui: &mut egui::Ui,
    diagram: &mut Diagram,
    mut ctx: Ctx,
    hovered: &mut Option<Vec<skraft_model::EntityPath>>,
    actions: &mut Vec<Action>,
) {
    let (bins, sets, copy, summary) = diagram.parts(&ctx);
    // What is chosen, per group, kept while the diagram is computed again: 0 the summary, then
    // the bins; the summary when there are fewer.
    let id = egui::Id::unique(("parts_list_diagram_bin", title(ctx.group, ctx.units, 0)));
    let lit_id = id.with("lit");
    let mut chosen = ui.data(|d| d.get_temp::<usize>(id)).unwrap_or(0);
    if chosen > sets.len() {
        chosen = 0;
    }
    ctx.lit = ui.data(|d| d.get_temp::<Option<RowKey>>(lit_id)).flatten();
    let whole = ui.available_rect_before_wrap();
    // The arrows go from one to the next while the pointer is over the diagram, nothing typed.
    let mut moved = false;
    if ui.rect_contains_pointer(whole) && ui.memory(|m| m.focused().is_none()) {
        let none = egui::Modifiers::NONE;
        let (back, on) = ui.input_mut(|i| {
            let back = i.consume_key(none, egui::Key::ArrowUp) | i.consume_key(none, egui::Key::ArrowLeft);
            let on = i.consume_key(none, egui::Key::ArrowDown) | i.consume_key(none, egui::Key::ArrowRight);
            (back, on)
        });
        let was = chosen;
        if back {
            chosen = chosen.saturating_sub(1);
        }
        if on {
            chosen = (chosen + 1).min(sets.len());
        }
        moved = chosen != was;
    }
    let look = Look::of(ui);
    // One scale for every bin, the thumbnails' and the large one's: their proportions kept
    // from one to the next, the longest across, the widest (a sheet higher than long too) at
    // most as high as given.
    let longest = (0..bins.count()).map(|k| bins.stock(k).0).max().unwrap_or(1).max(1);
    let widest = (0..bins.count()).filter_map(|k| bins.stock(k).1).max();
    let scale_for = |across: f32, high: f32| {
        let fit = across / mm(longest) as f32;
        widest.map_or(fit, |w| fit.min(high / mm(w) as f32))
    };
    let scale = scale_for(THUMB, THUMB_HIGH);
    let inner = crate::kit::style::card_scroll_bar(ui);
    let mut thumbs = |ui: &mut egui::Ui| {
        let r = summary_tile(ui, summary, &look, chosen == 0);
        if r.clicked() {
            chosen = 0;
        }
        if moved && chosen == 0 {
            r.scroll_to_me(None);
        }
        for (i, set) in sets.iter().enumerate() {
            let r = thumb(ui, bins, &ctx, &look, i, set, scale, chosen == i + 1);
            if r.clicked() {
                chosen = i + 1;
            }
            if moved && chosen == i + 1 {
                r.scroll_to_me(None);
            }
        }
    };
    let strip = whole.width() < NARROW;
    let detail_rect = if strip {
        // The thumbnails in a strip on top, the sheet across the whole width.
        let source = crate::kit::touch::scroll(ui.ctx());
        egui::ScrollArea::horizontal().id_salt("parts_list_diagram_bins").scroll_source(source).show(ui, |ui| {
            ui.spacing_mut().scroll = inner;
            ui.horizontal_top(|ui| thumbs(ui));
        });
        ui.add_space(4.0);
        let r = ui.available_rect_before_wrap();
        ui.painter().hline(r.x_range(), r.top(), ui.visuals().widgets.noninteractive.bg_stroke);
        r.with_min_y(r.top() + 6.0)
    } else {
        let column = egui::Rect::from_min_size(whole.min, vec2(COLUMN, whole.height()));
        let mut left = ui.new_child(egui::UiBuilder::new().max_rect(column).layout(egui::Layout::top_down(egui::Align::Min)));
        left.spacing_mut().scroll = inner;
        let area = egui::ScrollArea::vertical().id_salt("parts_list_diagram_bins").auto_shrink(false);
        area.scroll_source(crate::kit::touch::scroll(ui.ctx())).show(&mut left, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            thumbs(ui)
        });
        let x = column.right() + SPLIT / 2.0;
        ui.painter().vline(x, whole.y_range(), ui.visuals().widgets.noninteractive.bg_stroke);
        whole.with_min_x(column.right() + SPLIT)
    };
    ui.advance_cursor_after_rect(whole);
    ui.data_mut(|d| d.insert_temp(id, chosen));
    let mut right = ui.new_child(egui::UiBuilder::new().max_rect(detail_rect).layout(egui::Layout::top_down(egui::Align::Min)));
    // Across the column, the widest seen whole with its name under it.
    let side = draw::STOCK_DIMS;
    let large = scale_for((detail_rect.width() - 2.0 * side).max(100.0), (detail_rect.height() - 48.0 - side).max(120.0));
    // Under a finger both ways, the pieces' block as wide as its columns (docs/ui/touch.md#lists).
    let finger = crate::kit::touch::finger(ui.ctx());
    let area = if finger { egui::ScrollArea::both() } else { egui::ScrollArea::vertical() };
    let lit = area
        .id_salt(("parts_list_diagram", chosen))
        .auto_shrink(false)
        .scroll_source(crate::kit::touch::scroll(ui.ctx()))
        .show(&mut right, |ui| match chosen {
            0 => {
                summary.show(ui, &ctx);
                None
            }
            i => detail(ui, bins, &ctx, &look, &sets[i - 1], copy, large, hovered, actions),
        })
        .inner;
    ui.data_mut(|d| d.insert_temp(lit_id, lit));
}

/// The diagram's summary, as OpenCutList's: the stock, each format or offcut available, how
/// many used and left; the figures; the parts the stock could not hold.
struct Summary {
    /// Each stock's name, how many there are (none: as many as needed), how many used.
    stock: Vec<(String, Option<u32>, usize)>,
    figures: Vec<(String, String)>,
    /// The parts' efficiency, and how many bins.
    efficiency: Option<f64>,
    bins: usize,
    sheets: bool,
    /// Each part not placed, its row, how many and why.
    unplaced: Vec<(usize, usize, Reason)>,
}

impl Summary {
    fn of(bins: &dyn Bins, ctx: &Ctx) -> Summary {
        let mut used = vec![0usize; bins.stocks().len()];
        for k in 0..bins.count() {
            used[bins.stock_of(k)] += 1;
        }
        let stock = bins
            .stocks()
            .into_iter()
            .zip(used)
            .map(|((l, w, offcut, copies), n)| (bin_name((l, w, offcut), ctx.units), copies, n))
            .collect();
        // The solvers' pieces left out, by row and reason (a row's items may be several).
        let mut unplaced: Vec<(usize, usize, Reason)> = Vec::new();
        for u in bins.unplaced() {
            let row = bins.row(u.item);
            match unplaced.iter_mut().find(|(r, _, why)| *r == row && *why == u.reason) {
                Some((_, m, _)) => *m += u.copies as usize,
                None => unplaced.push((row, u.copies as usize, u.reason)),
            }
        }
        Summary {
            stock,
            figures: bins.figures(ctx),
            efficiency: bins.total_efficiency(),
            bins: bins.count(),
            sheets: bins.stocks().first().is_some_and(|s| s.1.is_some()),
            unplaced,
        }
    }

    /// In the large column: its blocks, the stock, the figures, the parts not placed.
    fn show(&self, ui: &mut egui::Ui, ctx: &Ctx) {
        let margin = egui::Margin::symmetric(TABLE_PAD as i8, 0);
        use crate::kit::style::bold;
        egui::Frame::NONE.inner_margin(margin).show(ui, |ui| {
            ui.add_space(TABLE_PAD);
            let r = crate::kit::widgets::band_block(
                ui,
                None,
                crate::kit::widgets::BlockLook::Plain,
                |ui| {
                    ui.label(bold(ui, t!("parts_list.diagram.stock")));
                },
                |ui| {
                    let headers = [
                        t!("parts_list.diagram.format"),
                        t!("parts_list.diagram.available"),
                        t!("parts_list.diagram.used"),
                        t!("parts_list.diagram.left"),
                    ];
                    let count = |c: Option<u32>, f: &dyn Fn(u32) -> String| c.map_or_else(|| "—".to_owned(), f);
                    let rows: Vec<Vec<Cell>> = self
                        .stock
                        .iter()
                        .map(|(name, copies, used)| {
                            let weak = *used == 0;
                            vec![
                                Cell { text: name.clone(), weak },
                                Cell { text: count(*copies, &|c| c.to_string()), weak },
                                Cell { text: used.to_string(), weak },
                                Cell { text: count(*copies, &|c| (c as usize).saturating_sub(*used).to_string()), weak },
                            ]
                        })
                        .collect();
                    super::table::text_table(ui, "parts_list_diagram_stock", ctx.units, &headers, &rows);
                },
            );
            crate::kit::handles::publish(|| "parts_list_diagram_stock".to_owned(), r.rect);
            ui.add_space(10.0);
            let r = crate::kit::widgets::band_block(
                ui,
                None,
                crate::kit::widgets::BlockLook::Plain,
                |ui| {
                    ui.label(bold(ui, t!("parts_list.diagram.result")));
                },
                |ui| {
                    let rows: Vec<Vec<Cell>> = self
                        .figures
                        .iter()
                        .map(|(label, value)| vec![Cell { text: label.clone(), weak: true }, Cell { text: value.clone(), weak: false }])
                        .collect();
                    super::table::text_table(ui, "parts_list_diagram_figures", ctx.units, &[String::new(), String::new()], &rows);
                },
            );
            crate::kit::handles::publish(|| "parts_list_diagram_figures".to_owned(), r.rect);
            if !self.unplaced.is_empty() {
                ui.add_space(10.0);
                let error = ui.visuals().error_fg_color;
                crate::kit::widgets::band_block(
                    ui,
                    Some(error),
                    crate::kit::widgets::BlockLook::Plain,
                    |ui| {
                        ui.label(bold(ui, t!("parts_list.diagram.unplaced")).color(error));
                    },
                    |ui| {
                        let headers = [t!("parts_list.column.name"), t!("parts_list.column.quantity"), t!("parts_list.diagram.reason")];
                        let rows: Vec<Vec<Cell>> = self
                            .unplaced
                            .iter()
                            .map(|(row, n, reason)| {
                                let row = &ctx.group.rows[*row];
                                let name = format!("{} · {}", row.number_text(), row.name);
                                vec![
                                    Cell { text: name, weak: false },
                                    Cell { text: n.to_string(), weak: false },
                                    Cell { text: reason_text(reason), weak: true },
                                ]
                            })
                            .collect();
                        super::table::text_table(ui, "parts_list_diagram_unplaced", ctx.units, &headers, &rows);
                    },
                );
            }
        });
    }
}

/// The summary's tile, heading the thumbnails: the efficiency, how many bins, « Récapitulatif »
/// under it (in the error's colour when parts could not be placed).
fn summary_tile(ui: &mut egui::Ui, summary: &Summary, look: &Look, chosen: bool) -> egui::Response {
    let small = egui::TextStyle::Small.resolve(ui.style());
    let tile = vec2(THUMB + 2.0 * THUMB_PAD, 52.0);
    let (rect, response) = ui.allocate_exact_size(tile + vec2(0.0, small.size + 4.0), Sense::click());
    let tile = egui::Rect::from_min_size(rect.min, tile);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let big = crate::kit::style::semibold(18.0);
        let efficiency = summary.efficiency.map_or_else(|| "—".to_owned(), |e| percent(e, 1));
        painter.text(tile.center() - vec2(0.0, 8.0), egui::Align2::CENTER_CENTER, efficiency, big, look.strong);
        let count = if summary.sheets {
            skraft_i18n::tp!("parts_list.diagram.sheets", summary.bins)
        } else {
            skraft_i18n::tp!("parts_list.diagram.bars", summary.bins)
        };
        painter.text(tile.center() + vec2(0.0, 12.0), egui::Align2::CENTER_CENTER, count, small.clone(), look.weak);
        crate::kit::widgets::tile_outline(ui, tile, chosen, response.hovered());
        let ink = if !summary.unplaced.is_empty() {
            look.error
        } else if chosen {
            look.strong
        } else {
            look.weak
        };
        let at = egui::pos2(tile.center().x, tile.bottom() + 2.0);
        ui.painter().text(at, egui::Align2::CENTER_TOP, t!("parts_list.summary"), small, ink);
    }
    crate::kit::handles::publish(|| "parts_list_diagram_summary".to_owned(), tile);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The `i`-th thumbnail, of the bins `set` (identical ones, their count on its corner), at
/// `scale` (one for all: their sizes compare), its number and efficiency under it.
#[allow(clippy::too_many_arguments)]
fn thumb(ui: &mut egui::Ui, bins: &dyn Bins, ctx: &Ctx, look: &Look, i: usize, set: &[usize], scale: f32, chosen: bool) -> egui::Response {
    let k = set[0];
    let stock = bins.stock(k);
    let (length, width, _) = stock;
    let picture = vec2(mm(length) as f32 * scale, width.map_or(THUMB_BAR, |w| mm(w) as f32 * scale));
    let tile = vec2(THUMB + 2.0 * THUMB_PAD, picture.y.max(THUMB_BAR) + 2.0 * THUMB_PAD);
    let small = egui::TextStyle::Small.resolve(ui.style());
    let caption = small.size + 4.0;
    let (rect, response) = ui.allocate_exact_size(tile + vec2(0.0, caption), Sense::click());
    let tile = egui::Rect::from_min_size(rect.min, tile);
    if ui.is_rect_visible(rect) {
        let r = egui::Rect::from_center_size(tile.center(), picture);
        let mut painter = ui.painter_at(tile);
        painter.rect_filled(r, 0.0, look.ground);
        let frame = Frame { rect: r, scale, length, width, origin: ctx.settings.origin };
        bins.thumb(&mut painter, look, &frame, ctx, k);
        painter.rect_stroke(r, 0.0, egui::Stroke::new(1.0, look.weak), egui::StrokeKind::Outside);
        crate::kit::widgets::tile_outline(ui, tile, chosen, response.hovered());
        if set.len() > 1 {
            crate::kit::widgets::count_badge(ui, tile, set.len() as u64, look.weak);
        }
        let text = format!("{} · {}", i + 1, percent(bins.efficiency(k), 0));
        let ink = if chosen { look.strong } else { look.weak };
        let at = egui::pos2(tile.center().x, tile.bottom() + 2.0);
        ui.painter().text(at, egui::Align2::CENTER_TOP, text, small, ink);
    }
    crate::kit::handles::publish(|| format!("parts_list_diagram_bin:{i}"), tile);
    response.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(bin_name(stock, ctx.units))
}

/// The bins `set` chosen, drawn large at `scale` (the diagram's), centred across the column,
/// its name, count and efficiency under it, its parts listed under them. The component of the row hovered there.
#[allow(clippy::too_many_arguments)]
fn detail(
    ui: &mut egui::Ui,
    bins: &dyn Bins,
    ctx: &Ctx,
    look: &Look,
    set: &[usize],
    copy: &[Vec<usize>],
    scale: f32,
    hovered: &mut Option<Vec<skraft_model::EntityPath>>,
    actions: &mut Vec<Action>,
) -> Option<RowKey> {
    let k = set[0];
    let stock = bins.stock(k);
    let (length, width, _) = stock;
    let size = vec2(mm(length) as f32 * scale, width.map_or(BAR, |w| mm(w) as f32 * scale));
    let under = if width.is_none() { BAR_DIMS } else { 0.0 };
    // Across the column, centred, its size outside it on the origin's sides: the same room on
    // both sides, the parts' table and the caption within it too.
    let side = draw::STOCK_DIMS;
    let below = width.is_some() && ctx.settings.origin.bottom();
    let (above, beneath) = if below { (4.0, side) } else { (side, 4.0) };
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), above + size.y + under + beneath), Sense::hover());
    let rect = egui::Rect::from_min_size(egui::pos2(row.center().x - size.x / 2.0, row.top() + above), size);
    let frame = Frame { rect, scale, length, width, origin: ctx.settings.origin };
    let mut painter = ui.painter_at(row);
    painter.rect_filled(rect, 0.0, look.ground);
    painter.rect_stroke(rect, 0.0, egui::Stroke::new(1.0, look.ink), egui::StrokeKind::Outside);
    draw_bin(ui, &mut painter, bins, look, &frame, ctx, set, copy, hovered, actions);
    draw::origin_mark(&mut painter, look, &frame);
    let width_text = width.map(|w| dim(ctx.units, w));
    draw::stock_size(&mut painter, look, &frame, &dim(ctx.units, length), width_text.as_deref());
    let area = rect;
    crate::kit::handles::publish(|| "parts_list_diagram_shown".to_owned(), area);
    // Under it, across the column: its name and count at the left, its efficiency at the right;
    // one under the other when both do not fit.
    let n = set.len();
    let name = bin_name(stock, ctx.units);
    let name = if n > 1 { format!("{name} · × {n}") } else { name };
    let efficiency = format!("{} {}", t!("parts_list.diagram.efficiency"), percent(bins.efficiency(k), 1));
    let body = egui::TextStyle::Body.resolve(ui.style());
    let strong = crate::kit::style::semibold(body.size);
    let name_job = ui.painter().layout_no_wrap(name.clone(), strong.clone(), look.strong);
    let efficiency_job = ui.painter().layout_no_wrap(efficiency.clone(), body, look.weak);
    let room = ui.available_width() - 2.0 * side;
    let name = egui::Label::new(egui::RichText::new(name).font(strong)).selectable(false).truncate();
    let efficiency = egui::Label::new(egui::RichText::new(efficiency).weak()).selectable(false);
    if name_job.size().x + efficiency_job.size().x + 16.0 <= room {
        ui.horizontal(|ui| {
            ui.add_space(side);
            ui.add(name);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(side);
                ui.add(efficiency);
            });
        });
    } else {
        ui.horizontal(|ui| {
            ui.add_space(side);
            ui.add(name);
        });
        ui.horizontal(|ui| {
            ui.add_space(side);
            ui.add(efficiency);
        });
    }
    ui.add_space(12.0);
    let margin = egui::Margin::symmetric(TABLE_PAD as i8, 0);
    egui::Frame::NONE.inner_margin(margin).show(ui, |ui| pieces(ui, bins, ctx, set, copy, hovered, actions)).inner
}

/// The parts of the bins `set`, a row per part, its quantity on one of them; hovered, its pieces
/// on them all marked in the view. The component of the row hovered.
#[allow(clippy::too_many_arguments)]
fn pieces(
    ui: &mut egui::Ui,
    bins: &dyn Bins,
    ctx: &Ctx,
    set: &[usize],
    copy: &[Vec<usize>],
    hovered: &mut Option<Vec<skraft_model::EntityPath>>,
    actions: &mut Vec<Action>,
) -> Option<RowKey> {
    let (mut group, marks) = bin_group(bins, ctx, set, copy);
    // In the strategy's order: its letters' (decision 0081).
    group.rows.sort_by_key(|r| r.number);
    let marks = |r: &Row| marks.iter().find(|(k, _)| *k == r.key()).map(|(_, m)| m.clone()).unwrap_or_default();
    super::table::pieces_block(ui, &group, &t!("parts_list.diagram.pieces"), ctx.units, &marks, hovered, actions)
}

/// The parts of the bins `set` as a group of their own, a row per part, its quantity on one of
/// them; and each row's pieces on them all.
#[allow(clippy::type_complexity)]
fn bin_group(bins: &dyn Bins, ctx: &Ctx, set: &[usize], copy: &[Vec<usize>]) -> (Group, Vec<(RowKey, Vec<skraft_model::EntityPath>)>) {
    let k = set[0];
    let mut group = ctx.group.clone();
    group.rows.clear();
    let mut marks: Vec<(RowKey, Vec<skraft_model::EntityPath>)> = Vec::new();
    for (j, item) in bins.items(k).into_iter().enumerate() {
        let row = &ctx.group.rows[bins.row(item)];
        let i = match group.rows.iter().position(|r| r.key() == row.key()) {
            Some(i) => i,
            None => {
                group.rows.push(Row { paths: Vec::new(), counted: Some(0), ..row.clone() });
                marks.push((row.key(), Vec::new()));
                group.rows.len() - 1
            }
        };
        let r = &mut group.rows[i];
        r.counted = r.counted.map(|n| n + 1);
        // Two layers of one occurrence: it once.
        if let Some(p) = row.occurrence_of(copy[k][j]).filter(|p| !r.paths.contains(p)) {
            r.paths.push(p.clone());
        }
        marks[i].1.extend(set.iter().filter_map(|s| row.occurrence_of(copy[*s][j]).cloned()));
    }
    (group, marks)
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
    let mut seen: Vec<Vec<usize>> = Vec::new();
    let mut index: FastMap<String, usize> = FastMap::default();
    for (k, sig) in signatures.enumerate() {
        let i = *index.entry(sig).or_insert_with(|| {
            seen.push(Vec::new());
            seen.len() - 1
        });
        seen[i].push(k);
    }
    seen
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

/// Sheets laid, by a guillotine solution or freely: each its stock and its pieces; the offcuts
/// kept and each sheet's cuts, when the solution knows them.
struct Sheets {
    stock: Vec<SheetStock>,
    items: Vec<RectItem>,
    /// The group's row of each item.
    rows: Vec<usize>,
    laid: Vec<(usize, Vec<Placement>)>,
    kept: Option<Vec<Offcut>>,
    saw: Option<Vec<Vec<SawCut>>>,
    unplaced: Vec<Unplaced>,
    spacing: i64,
    margin: i64,
}

impl Sheets {
    /// Sheet `k`'s cuts as drawn: the origin's trims, the tree's cuts.
    fn kerfs(&self, k: usize, settings: &CuttingSettings) -> Option<Vec<Kerf>> {
        let saw = self.saw.as_ref()?;
        let stock = &self.stock[self.laid[k].0];
        Some(draw::sheet_kerfs(&saw[k], stock.length, stock.width, self.margin, self.spacing, settings.guillotine.first_cuts))
    }
}

/// An area in mm².
fn area(l: i64, w: i64) -> f64 {
    mm(l) * mm(w)
}

impl Bins for Sheets {
    fn count(&self) -> usize {
        self.laid.len()
    }

    fn stock(&self, k: usize) -> (i64, Option<i64>, bool) {
        let s = &self.stock[self.laid[k].0];
        (s.length, Some(s.width), s.offcut)
    }

    fn items(&self, k: usize) -> Vec<usize> {
        self.laid[k].1.iter().map(|p| p.item).collect()
    }

    fn stocks(&self) -> Vec<(i64, Option<i64>, bool, Option<u32>)> {
        self.stock.iter().map(|s| (s.length, Some(s.width), s.offcut, s.copies)).collect()
    }

    fn stock_of(&self, k: usize) -> usize {
        self.laid[k].0
    }

    fn unplaced(&self) -> Vec<Unplaced> {
        self.unplaced.clone()
    }

    fn total_efficiency(&self) -> Option<f64> {
        let stock: f64 = self.laid.iter().map(|(s, _)| area(self.stock[*s].length, self.stock[*s].width)).sum();
        let parts: f64 = self.laid.iter().flat_map(|(_, p)| p).map(|p| area(self.items[p.item].length, self.items[p.item].width)).sum();
        (stock > 0.0).then(|| parts / stock)
    }

    fn row(&self, item: usize) -> usize {
        self.rows[item]
    }

    fn signature(&self, k: usize) -> String {
        let (s, placements) = &self.laid[k];
        format!("{s}:{placements:?}")
    }

    fn efficiency(&self, k: usize) -> f64 {
        let (s, placements) = &self.laid[k];
        let parts: f64 = placements.iter().map(|p| area(self.items[p.item].length, self.items[p.item].width)).sum();
        parts / area(self.stock[*s].length, self.stock[*s].width).max(1.0)
    }

    fn figures(&self, ctx: &Ctx) -> Vec<(String, String)> {
        let mut out = Vec::new();
        let stock_area: f64 = self.laid.iter().map(|(s, _)| area(self.stock[*s].length, self.stock[*s].width)).sum();
        let parts_area: f64 =
            self.laid.iter().flat_map(|(_, p)| p).map(|p| area(self.items[p.item].length, self.items[p.item].width)).sum();
        if stock_area > 0.0 {
            out.push((t!("parts_list.diagram.efficiency"), percent(parts_area / stock_area, 1)));
        }
        if let Some(kept) = &self.kept {
            // In the document's system, as the parts list's totals (docs/ui/parts-list.md).
            let (value, unit) = total_value(Total::Area(kept.iter().map(|o| area(o.length, o.width)).sum()), ctx.units);
            out.push((t!("parts_list.diagram.kept"), format!("{} · {value} {unit}", kept.len())));
        }
        // Counted as drawn: the origin's trims, the tree's cuts.
        if self.saw.is_some() {
            let kerfs: Vec<Kerf> = (0..self.count()).flat_map(|k| self.kerfs(k, ctx.settings).unwrap_or_default()).collect();
            let (value, unit) = total_value(Total::Length(kerfs.iter().map(|c| mm(c.length)).sum()), ctx.units);
            out.push((t!("parts_list.diagram.cuts"), format!("{} · {value} {unit}", kerfs.len())));
        }
        // An offcut of the shelf is free; a format without a price, no cost at all.
        let cost: Option<i64> = self.laid.iter().map(|(s, _)| if self.stock[*s].offcut { Some(0) } else { self.stock[*s].cost }).sum();
        if let Some(c) = cost {
            out.push((t!("parts_list.diagram.cost"), ctx.money.cost(c as f64 / 100.0)));
        }
        out
    }

    fn thumb(&self, c: &mut dyn Canvas, look: &Look, frame: &Frame, ctx: &Ctx, k: usize) {
        for p in &self.laid[k].1 {
            let (l, w) = self.items[p.item].size(p.turned);
            let row = self.rows[p.item];
            let colors = look.part(ctx.group.rows[row].number);
            draw::part(c, frame.rect(p.x, p.y, l, w), ctx.shape(row, p.turned, false), frame.scale, 0.5, colors);
        }
    }

    fn pieces_at(&self, frame: &Frame, k: usize) -> Vec<(egui::Rect, usize)> {
        let at = |p: &Placement| {
            let (l, w) = self.items[p.item].size(p.turned);
            (frame.rect(p.x, p.y, l, w), self.rows[p.item])
        };
        self.laid[k].1.iter().map(at).collect()
    }

    fn cuts(&self, k: usize, settings: &CuttingSettings) -> Option<(Vec<Kerf>, bool)> {
        self.kerfs(k, settings).map(|kerfs| (kerfs, true))
    }

    fn spacing(&self) -> i64 {
        self.spacing
    }

    fn paint(&self, c: &mut dyn Canvas, look: &Look, frame: &Frame, ctx: &Ctx, k: usize, lit: Lit) {
        let units = ctx.units;
        let origin = ctx.settings.origin;
        draw::trim_frame(c, look, frame, self.margin);
        // The kept offcuts, hatched, their sizes.
        for o in self.kept.iter().flatten().filter(|o| o.sheet == k) {
            let r = frame.rect(o.x, o.y, o.length, o.width);
            draw::hatch(c, r, look.weak, look.line);
            let (l, w) = (dim(units, o.length), dim(units, o.width));
            draw::dimensions(c, look, r, [(&l, false), (&w, false)], None, look.weak, origin);
        }
        // The parts in their letter's colour, their letter, their cutting dimensions.
        for (j, p) in self.laid[k].1.iter().enumerate() {
            let (l, w) = self.items[p.item].size(p.turned);
            let r = frame.rect(p.x, p.y, l, w);
            let row = &ctx.group.rows[self.rows[p.item]];
            let (fill, outline) = look.part(row.number);
            draw::part(c, r, ctx.shape(self.rows[p.item], p.turned, true), frame.scale, look.line, (fill, outline));
            if lit.piece == Some(j) || ctx.lit == Some(row.key()) {
                draw::lit(c, look, r);
            }
            let at = draw::label(c, look, r, &row.number_text());
            // Along the screen's x, its length, or its width when turned.
            let [along, across] = row.cut_larger();
            let (x_cut, y_cut) = if p.turned { (across, along) } else { (along, across) };
            let (x_text, y_text) = (dim(units, l), dim(units, w));
            draw::dimensions(c, look, r, [(&x_text, x_cut), (&y_text, y_cut)], Some(at), look.ink, origin);
            if p.turned {
                draw::turned(c, look, r, origin);
            }
            draw::marks(c, look, r, origin, ctx.untold(self.rows[p.item]) || ctx.glued(self.rows[p.item]), made_marks(row));
        }
        // The saw's cuts, over the parts: a guillotine solution's.
        if let Some(kerfs) = self.kerfs(k, ctx.settings) {
            paint_kerfs(c, look, frame, &kerfs, true, ctx.settings.guillotine.highlight_first_cuts, lit.cut);
        }
    }

    fn flat(&self, k: usize, settings: &CuttingSettings) -> Option<flat::SheetLaid> {
        let (stock, placements) = &self.laid[k];
        let stock = &self.stock[*stock];
        let on = flat::OnSheet { size: (stock.length, stock.width), origin: settings.origin };
        let pieces = placements.iter().map(|p| {
            let (at, size) = on.rect((p.x, p.y), self.items[p.item].size(p.turned));
            flat::Piece { row: self.rows[p.item], middle: at + size / 2.0, turned: p.turned, size }
        });
        let offcuts = self.kept.iter().flatten().filter(|o| o.sheet == k).map(|o| on.rect((o.x, o.y), (o.length, o.width)));
        let kerfs = self.kerfs(k, settings).unwrap_or_default();
        Some(flat::SheetLaid {
            size: DVec2::new(mm(stock.length), mm(stock.width)),
            pieces: pieces.collect(),
            offcuts: offcuts.collect(),
            cuts: kerfs.iter().map(|c| on.cut(c)).collect(),
        })
    }
}

/// A bar's height on the diagram, and the band under it for its pieces' lengths (points).
const BAR: f32 = 26.0;
const BAR_DIMS: f32 = 14.0;

/// Bars cut: each its stock and its pieces, the offcuts kept.
struct Bars {
    instance: skraft_packing::Instance<Linear>,
    solution: Solution<Linear>,
    /// The group's row of each item.
    rows: Vec<usize>,
    kept: Vec<linear::Offcut>,
}

impl Bars {
    /// Bar `k`'s cuts as drawn: the origin's trim, a cut past each piece short of the far margin.
    fn kerfs(&self, k: usize) -> Vec<Kerf> {
        let b = &self.solution.bins[k];
        let pieces: Vec<(i64, i64)> = b.layout.iter().map(|p| (p.offset, self.instance.items[p.item].length)).collect();
        draw::bar_kerfs(&pieces, self.instance.stock[b.stock].length, self.instance.margin, self.instance.spacing)
    }
}

impl Bins for Bars {
    fn count(&self) -> usize {
        self.solution.bins.len()
    }

    fn stock(&self, k: usize) -> (i64, Option<i64>, bool) {
        let s = &self.instance.stock[self.solution.bins[k].stock];
        (s.length, None, s.offcut)
    }

    fn items(&self, k: usize) -> Vec<usize> {
        self.solution.bins[k].layout.iter().map(|p| p.item).collect()
    }

    fn stocks(&self) -> Vec<(i64, Option<i64>, bool, Option<u32>)> {
        self.instance.stock.iter().map(|s| (s.length, None, s.offcut, s.copies)).collect()
    }

    fn stock_of(&self, k: usize) -> usize {
        self.solution.bins[k].stock
    }

    fn unplaced(&self) -> Vec<Unplaced> {
        skraft_packing::unplaced(&self.instance, &self.solution)
    }

    fn total_efficiency(&self) -> Option<f64> {
        let bins = &self.solution.bins;
        let stock: i64 = bins.iter().map(|b| self.instance.stock[b.stock].length).sum();
        let parts: i64 = bins.iter().flat_map(|b| &b.layout).map(|p| self.instance.items[p.item].length).sum();
        (stock > 0).then(|| parts as f64 / stock as f64)
    }

    fn row(&self, item: usize) -> usize {
        self.rows[item]
    }

    fn signature(&self, k: usize) -> String {
        let b = &self.solution.bins[k];
        format!("{}:{:?}", b.stock, b.layout.iter().map(|p| (p.item, p.offset)).collect::<Vec<_>>())
    }

    fn efficiency(&self, k: usize) -> f64 {
        let b = &self.solution.bins[k];
        let parts: i64 = b.layout.iter().map(|p| self.instance.items[p.item].length).sum();
        parts as f64 / self.instance.stock[b.stock].length.max(1) as f64
    }

    fn figures(&self, ctx: &Ctx) -> Vec<(String, String)> {
        let (instance, solution) = (&self.instance, &self.solution);
        let mut out = Vec::new();
        let stock_length: f64 = solution.bins.iter().map(|b| mm(instance.stock[b.stock].length)).sum();
        let parts_length: f64 = solution.bins.iter().flat_map(|b| &b.layout).map(|p| mm(instance.items[p.item].length)).sum();
        if stock_length > 0.0 {
            out.push((t!("parts_list.diagram.efficiency"), percent(parts_length / stock_length, 1)));
        }
        let (value, unit) = total_value(Total::Length(self.kept.iter().map(|o| mm(o.length)).sum()), ctx.units);
        out.push((t!("parts_list.diagram.kept"), format!("{} · {value} {unit}", self.kept.len())));
        let cuts: usize = (0..self.count()).map(|k| self.kerfs(k).len()).sum();
        out.push((t!("parts_list.diagram.cuts"), cuts.to_string()));
        let cost: Option<i64> =
            solution.bins.iter().map(|b| if instance.stock[b.stock].offcut { Some(0) } else { instance.stock[b.stock].cost }).sum();
        if let Some(c) = cost {
            out.push((t!("parts_list.diagram.cost"), ctx.money.cost(c as f64 / 100.0)));
        }
        out
    }

    fn thumb(&self, c: &mut dyn Canvas, look: &Look, frame: &Frame, ctx: &Ctx, k: usize) {
        for p in &self.solution.bins[k].layout {
            let r = frame.rect(p.offset, 0, self.instance.items[p.item].length, 0);
            let (fill, outline) = look.part(ctx.group.rows[self.rows[p.item]].number);
            c.rect(r.shrink(0.25), fill, egui::Stroke::new(0.5, outline));
        }
    }

    fn pieces_at(&self, frame: &Frame, k: usize) -> Vec<(egui::Rect, usize)> {
        let layout = &self.solution.bins[k].layout;
        layout.iter().map(|p| (frame.rect(p.offset, 0, self.instance.items[p.item].length, 0), self.rows[p.item])).collect()
    }

    fn cuts(&self, k: usize, _settings: &CuttingSettings) -> Option<(Vec<Kerf>, bool)> {
        Some((self.kerfs(k), false))
    }

    fn spacing(&self) -> i64 {
        self.instance.spacing
    }

    fn paint(&self, c: &mut dyn Canvas, look: &Look, frame: &Frame, ctx: &Ctx, k: usize, lit: Lit) {
        let units = ctx.units;
        let rect = frame.rect;
        draw::trim_frame(c, look, frame, self.instance.margin);
        // A length under its rectangle, when it fits.
        let under = |c: &mut dyn Canvas, r: egui::Rect, text: String, cut: bool, color: egui::Color32| {
            let size = 10.0 * look.dims;
            let font = if cut { crate::kit::style::semibold(size) } else { egui::FontId::proportional(size) };
            let galley = c.layout(text, font, color);
            if galley.size().x <= r.width() {
                c.galley(egui::pos2(r.center().x - galley.size().x / 2.0, rect.bottom() + 2.0), galley, color, 0.0);
            }
        };
        for o in self.kept.iter().filter(|o| o.bar == k) {
            let r = frame.rect(o.offset, 0, o.length, 0);
            draw::hatch(c, r, look.weak, look.line);
            under(c, r, dim(units, o.length), false, look.weak);
        }
        for (j, p) in self.solution.bins[k].layout.iter().enumerate() {
            let length = self.instance.items[p.item].length;
            let r = frame.rect(p.offset, 0, length, 0);
            let row = &ctx.group.rows[self.rows[p.item]];
            let (fill, outline) = look.part(row.number);
            c.rect(r.shrink(look.line / 2.0), fill, egui::Stroke::new(look.line, outline));
            if lit.piece == Some(j) || ctx.lit == Some(row.key()) {
                draw::lit(c, look, r);
            }
            draw::label(c, look, r, &row.number_text());
            under(c, r, dim(units, length), row.cut_larger()[0], look.ink);
        }
        paint_kerfs(c, look, frame, &self.kerfs(k), false, false, lit.cut);
    }
}

/// Why a part is left out of the diagram, on screen and on paper.
fn reason_text(reason: &Reason) -> String {
    match reason {
        Reason::TooLarge => t!("parts_list.diagram.too_large"),
        Reason::OutOfStock => t!("parts_list.diagram.out_of_stock"),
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

    /// A frame of the diagram of 150 parts of one plywood, 4 of each, its solution computed:
    /// what showing it costs while it stays on screen (ignored; run with
    /// `cargo nextest run --workspace --run-ignored only bench_diagram_frame --no-capture`).
    #[test]
    #[ignore]
    fn bench_diagram_frame() {
        use glam::DVec3;
        use skraft_model::cutlist::{groups, rows};
        use skraft_model::{Document, EntityPath, Family, History, MaterialSpec, Operation, Primitive, Scope, TypeSpec};
        let mut h = History::new(Document::new());
        let root = h.document().root();
        let spec = TypeSpec::Material(MaterialSpec::Sheet {
            thicknesses: vec![18.0],
            formats: vec![[2800.0, 2070.0]],
            allowances: Default::default(),
            directed: false,
        });
        let op = Operation::AddMaterial { name: "CP Bouleau".into(), color: [1, 2, 3], kind: None, spec: Some(spec) };
        let birch = h.apply(op).unwrap().material.unwrap();
        for i in 0..150 {
            let size = DVec3::new(200.0 + 5.0 * i as f64, 150.0 + 7.0 * (i % 11) as f64, 18.0);
            let primitive = Primitive::Box { origin: DVec3::new(1000.0 * i as f64, 0.0, 0.0), size };
            let op = Operation::AddPrimitive { context: root, primitive, placement: glam::DAffine3::IDENTITY, material: None };
            let part = h.apply(op).unwrap().created[0];
            let targets = vec![EntityPath::new(Vec::new(), part)];
            h.apply(Operation::PaintParts { targets, layer: Family::Material, material: Some(birch), scope: Scope::All }).unwrap();
            for k in 1..4 {
                let transform = glam::DAffine3::from_translation(DVec3::Z * 100.0 * k as f64);
                h.apply(Operation::Duplicate { context: root, entities: vec![part], transform }).unwrap();
            }
        }
        let doc = h.document().clone();
        let units = doc.settings().units.clone();
        let tolerance = skraft_model::cutlist::tolerance(&units);
        let group = groups(&doc, rows(&doc, |s| s.vertex_bounds()), tolerance).into_iter().next().unwrap();
        assert_eq!(group.rows.iter().map(Row::quantity).sum::<usize>(), 600);
        let mut editor = Editor::new(doc, Box::new(skraft_kernel::Inline::default()));
        let ctx = crate::kit::paper::tests::context();
        let defaults = CuttingSettings::default();
        let mut solutions = Solutions::default();
        let mut frame = |solutions: &mut Solutions| {
            let mut asked = Vec::new();
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1200.0, 900.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let (mut hovered, mut actions) = (None, Vec::new());
                show(ui, &editor, group.clone(), solutions, &units, &defaults, &mut hovered, &mut actions);
                asked = actions;
            });
            out.textures_delta.clear();
            for a in asked {
                if let Action::SeeFlat(parts, side) = a {
                    editor.see_flat(&parts, side);
                    editor.poll();
                }
            }
        };
        // Solved first, on its thread.
        let start = std::time::Instant::now();
        while solutions.cache.is_empty() {
            frame(&mut solutions);
            std::thread::sleep(std::time::Duration::from_millis(5));
            assert!(start.elapsed().as_secs() < 120, "solved");
        }
        let solved = start.elapsed().as_secs_f64();
        let n = 200;
        let t = std::time::Instant::now();
        for _ in 0..n {
            frame(&mut solutions);
        }
        eprintln!("diagram frame: {:>8.3} ms (solved in {solved:.1} s)", t.elapsed().as_secs_f64() * 1e3 / n as f64);
    }
}
