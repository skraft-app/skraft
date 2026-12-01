//! The cutting plan's box (docs/ui/parts-list.md#a-groups-cutting-plan, decisions 0066, 0067):
//! a group's settings asked before its plan is computed — its problem type, then « Coupe » (the
//! saw's kerf, the trim, the type's own) and « Stock » (the material's formats offered and how
//! many, a sheet's strips' bars, the offcuts on the shelf) —, its presets in its header.
//! « Calculer » keeps them as the group's and shows its plan; the plan's « Relancer » opens it
//! again.

use skraft_i18n::t;
use skraft_model::cutting::{Bars, CuttingSettings, FirstCuts, FormatUse, Guillotine, Problem, ShelfOffcut, problem_of, problems};
use skraft_model::{Document, Id, MaterialSpec, Spec, StdDim, Units, measure};

use crate::docs::DocId;
use crate::kit::handles;
use crate::kit::style::Tip;
use crate::kit::widgets::{
    ActionBox, BoxAnswer, BoxPart, Form, FormColumn, FormField, FormNumber, FormTable, FormValue, PresetMenu, Segment, TableEvent, Tick,
    form, form_number, tick,
};
use crate::presets::{Preset, PresetEvent};

impl Preset for CuttingSettings {
    const DICTIONARY: &'static str = "cutting";
    /// A group's stock is the project's: its material's formats, its strips' bars, its shelf.
    const PROJECT_KEYS: &'static [&'static str] = &["formats", "lengths", "offcuts"];

    /// A panel saw's (decision 0063): a 3.2 mm kerf and a 10 mm trim, or ⅛″ and ½″.
    fn origin(units: &Units) -> Self {
        if crate::presets::imperial(units) {
            CuttingSettings { kerf: 3.175, trim: 12.7, ..CuttingSettings::default() }
        } else {
            CuttingSettings::default()
        }
    }
}

/// The handles' prefix (docs/control-protocol.md).
const ID: &str = "cutting";

/// What the group is cut from: a sheet's formats, a profile's lengths (mm).
enum Stock {
    Sheets(Vec<[f64; 2]>),
    Profile(Vec<f64>),
}

/// The texts of the box's fields, as typed: numbers in the document's unit.
#[derive(Default)]
struct Texts {
    kerf: String,
    trim: String,
    guillotine_keep: [String; 2],
    bars_keep: String,
    /// How the offcuts are kept, as chosen: « Au moins » stays chosen at 0.
    keep_modes: [Keep; 2],
    /// Per format of the material, in its order: how many (empty: as many as needed).
    copies: Vec<String>,
    /// A sheet's strips' bars: length, how many.
    lengths: Vec<[String; 2]>,
    /// The shelf: length, width (a sheet's), how many.
    offcuts: Vec<[String; 3]>,
}

/// The box open on a group.
pub struct Dialog {
    pub doc: DocId,
    pub material: Id,
    pub dim: StdDim,
    subject: String,
    stock: Stock,
    /// The types the group can take.
    problems: &'static [Problem],
    /// The choices of the box (the problem type, each type's lists), and its last settings read.
    settings: CuttingSettings,
    texts: Texts,
    menu: PresetMenu,
}

/// What the user did in the box this frame.
pub enum Answer {
    Open,
    Cancel,
    /// Compute the plan on these settings.
    Run(CuttingSettings),
    /// « Modifier la matière »: the box closes, the material chosen.
    EditMaterial,
    /// The presets' menu decided this, on the box's settings now.
    Preset(PresetEvent, CuttingSettings),
}

impl Dialog {
    /// The box on the group of `material` at `dim`, on `settings` (the group's, else the user's
    /// defaults); `subject`, the group's name. None for a material no plan cuts.
    pub fn new(doc: DocId, document: &Document, material: Id, dim: StdDim, subject: String, settings: CuttingSettings) -> Option<Dialog> {
        let m = document.material(material).ok()?;
        let Spec::Material { kind, .. } = &m.spec else { return None };
        let stock = match kind {
            MaterialSpec::Sheet { formats, .. } => Stock::Sheets(formats.clone()),
            MaterialSpec::Profile { lengths, .. } => Stock::Profile(lengths.clone()),
            _ => return None,
        };
        let problems = problems(kind);
        let mut d = Dialog {
            doc,
            material,
            dim,
            subject,
            stock,
            problems,
            settings: settings.clone(),
            texts: Texts::default(),
            menu: PresetMenu::default(),
        };
        d.problem_of(kind);
        d.fill(settings, &document.settings().units);
        Some(d)
    }

    /// The type asked, one the group can take.
    fn problem_of(&mut self, kind: &MaterialSpec) {
        if let Some(p) = problem_of(kind, self.settings.problem) {
            self.settings.problem = p;
        }
    }

    /// The box filled with `settings` (opened, a preset restored).
    pub fn fill(&mut self, settings: CuttingSettings, units: &Units) {
        let n = |x: f64| units.exact_number(x);
        let copies = |c: Option<u32>| c.map_or(String::new(), |c| c.to_string());
        let formats: Vec<[f64; 2]> = match &self.stock {
            Stock::Sheets(f) => f.clone(),
            Stock::Profile(l) => l.iter().map(|l| [*l, 0.0]).collect(),
        };
        let use_of = |f: &[f64; 2]| settings.formats.iter().find(|u| same(u.size, *f)).copied();
        let g = settings.guillotine.keep.unwrap_or([0.0, 0.0]);
        self.texts = Texts {
            kerf: n(settings.kerf),
            trim: n(settings.trim),
            guillotine_keep: [n(g[0]), n(g[1])],
            bars_keep: n(settings.bars.keep.unwrap_or(0.0)),
            keep_modes: [keep_mode(settings.guillotine.keep.map(|[a, b]| a.max(b))), keep_mode(settings.bars.keep)],
            copies: formats.iter().map(|f| copies(use_of(f).and_then(|u| u.copies))).collect(),
            lengths: settings.lengths.iter().map(|l| [n(l.size[0]), copies(l.copies)]).collect(),
            offcuts: settings.offcuts.iter().map(|o| [n(o.size[0]), n(o.size[1]), o.copies.to_string()]).collect(),
        };
        let problem = if self.problems.contains(&settings.problem) { settings.problem } else { self.settings.problem };
        self.settings = CuttingSettings { problem, ..settings };
    }

    /// The material's formats (a profile's lengths as `[length, 0]`).
    fn formats(&self) -> Vec<[f64; 2]> {
        match &self.stock {
            Stock::Sheets(f) => f.clone(),
            Stock::Profile(l) => l.iter().map(|l| [*l, 0.0]).collect(),
        }
    }

    fn sheets(&self) -> bool {
        matches!(self.stock, Stock::Sheets(_))
    }

    /// The settings the box says, when every field reads.
    fn read(&self, units: &Units) -> Option<CuttingSettings> {
        let length = |text: &str| length(text, units);
        let positive = |text: &str| positive(text, units);
        let s = &self.settings;
        let t = &self.texts;
        let guillotine = Guillotine {
            keep: match t.keep_modes[0] {
                Keep::None => None,
                Keep::All => Some([0.0, 0.0]),
                Keep::AtLeast => Some([length(&t.guillotine_keep[0])?, length(&t.guillotine_keep[1])?]),
            },
            ..s.guillotine.clone()
        };
        let bars = Bars {
            keep: match t.keep_modes[1] {
                Keep::None => None,
                Keep::All => Some(0.0),
                Keep::AtLeast => Some(length(&t.bars_keep)?),
            },
        };
        let mut formats = Vec::new();
        for (f, text) in self.formats().iter().zip(&t.copies) {
            let off = s.formats.iter().any(|u| same(u.size, *f) && u.off);
            let copies = copies(text)?;
            if off || copies.is_some() {
                formats.push(FormatUse { size: *f, off, copies });
            }
        }
        let lengths = t
            .lengths
            .iter()
            .map(|[l, c]| Some(FormatUse { size: [positive(l)?, 0.0], off: false, copies: copies(c)? }))
            .collect::<Option<Vec<_>>>()?;
        // A sheet's offcuts keep their width while it is cut as bars (its strips use their length).
        let sheets = self.sheets();
        let offcuts = t
            .offcuts
            .iter()
            .map(|[l, w, c]| {
                let width = if sheets { positive(w)? } else { 0.0 };
                Some(ShelfOffcut { size: [positive(l)?, width], copies: copies(c)?.unwrap_or(1) })
            })
            .collect::<Option<Vec<_>>>()?;
        let read = CuttingSettings {
            problem: s.problem,
            kerf: length(&t.kerf)?,
            trim: length(&t.trim)?,
            guillotine,
            bars,
            formats,
            lengths,
            offcuts,
        };
        read.is_valid().then_some(read)
    }

    /// The box's settings now: as read, else as last read (a preset saved from a box whose
    /// field does not read keeps the value before it).
    pub fn current(&self, units: &Units) -> CuttingSettings {
        self.read(units).unwrap_or_else(|| self.settings.clone())
    }

    /// Draws the box; `names`, the named presets of a cutting plan.
    pub fn show(&mut self, ctx: &egui::Context, units: &Units, names: &[String]) -> Answer {
        let read = self.read(units);
        let unit = units.length.symbol().to_owned();
        let tabs = vec![t!("cutting.tab.cut"), t!("cutting.tab.stock")];
        let mut menu = std::mem::take(&mut self.menu);
        let (answer, event) = ActionBox::new(ID, t!("cutting.title"), t!("cutting.run"))
            .subject(self.subject.clone())
            .side(t!("cutting.edit_material"))
            .guide("parts")
            .tabs(tabs)
            .run_enabled(read.is_some())
            .message(read.is_none().then(|| t!("cutting.bad_value")))
            .show(ctx, Some((&mut menu, names)), |ui, part| match part {
                BoxPart::Top => self.problem_row(ui),
                BoxPart::Tab(tab) => {
                    if tab == 0 {
                        self.cut_tab(ui, units, &unit);
                    } else {
                        self.stock_tab(ui, units);
                    }
                }
            });
        self.menu = menu;
        if let Some(event) = event {
            return Answer::Preset(event, self.current(units));
        }
        match answer {
            BoxAnswer::Open => Answer::Open,
            BoxAnswer::Cancel => Answer::Cancel,
            BoxAnswer::Side => Answer::EditMaterial,
            BoxAnswer::Run => match read {
                Some(s) => Answer::Run(s),
                None => Answer::Open,
            },
        }
    }

    /// The problem type, the types the group cannot take greyed.
    fn problem_row(&mut self, ui: &mut egui::Ui) {
        const ALL: [Problem; 2] = [Problem::Guillotine, Problem::Bars];
        let labels = [t!("cutting.problem.guillotine"), t!("cutting.problem.bars")];
        let tips = [t!("cutting.problem.guillotine_tip"), t!("cutting.problem.bars_tip")];
        let segments: Vec<Segment> = ALL
            .iter()
            .zip(labels.iter().zip(&tips))
            .map(|(p, (label, tip))| {
                let can = self.problems.contains(p);
                let tip = if can { tip.clone() } else { t!("cutting.problem.cannot") };
                Segment::new(label, &tip, None, *p == self.settings.problem).enabled(can)
            })
            .collect();
        let id = egui::Id::unique("cutting.problem");
        if let Some(k) = form(ui, |f| f.choice(id, &t!("cutting.problem.label"), &segments, |k| format!("{ID}:problem:{k}"))) {
            self.settings.problem = ALL[k];
        }
    }

    /// « Coupe »: the saw's kerf and trim, then the plan's settings, the type's own.
    fn cut_tab(&mut self, ui: &mut egui::Ui, units: &Units, unit: &str) {
        let number = |f: &mut Form, salt: &str, label: String, text: &mut String| {
            let id = egui::Id::unique("cutting.field").with(salt);
            let handle = format!("{ID}:{salt}");
            let bad = length(text, units).is_none();
            f.number(id, text, FormField { label: &label, unit, lit: false, bad, handle: &handle });
        };
        let Dialog { settings, texts, .. } = self;
        form(ui, |f| {
            f.section(&t!("cutting.section.saw"));
            number(f, "kerf", t!("cutting.kerf"), &mut texts.kerf);
            number(f, "trim", t!("cutting.trim"), &mut texts.trim);
            f.section(&t!("cutting.section.plan"));
            match settings.problem {
                Problem::Guillotine => {
                    let g = &mut settings.guillotine;
                    const STAGES: [Option<u32>; 3] = [Some(2), Some(3), None];
                    let stages = [t!("cutting.stages_2"), t!("cutting.stages_3"), t!("cutting.stages_any")].map(|label| FormValue {
                        label,
                        help: t!("cutting.stages_tip"),
                        enabled: true,
                    });
                    let at = STAGES.iter().position(|s| *s == g.stages).unwrap_or(1);
                    if let Some(k) = f.list(&t!("cutting.stages"), &stages, at, "cutting:stages") {
                        g.stages = STAGES[k];
                    }
                    const FIRST: [FirstCuts; 3] = [FirstCuts::Any, FirstCuts::AcrossLength, FirstCuts::AcrossWidth];
                    let first = [
                        (t!("cutting.first_any"), t!("cutting.first_any_tip")),
                        (t!("cutting.first_across_length"), t!("cutting.first_across_length_tip")),
                        (t!("cutting.first_across_width"), t!("cutting.first_across_width_tip")),
                    ]
                    .map(|(label, help)| FormValue { label, help, enabled: true });
                    let at = FIRST.iter().position(|f| *f == g.first_cuts).unwrap_or(0);
                    if let Some(k) = f.list(&t!("cutting.first_cuts"), &first, at, "cutting:first_cuts") {
                        g.first_cuts = FIRST[k];
                    }
                    keep_choice(f, &mut texts.keep_modes[0]);
                    if texts.keep_modes[0] == Keep::AtLeast {
                        let [l, w] = &mut texts.guillotine_keep;
                        f.under(|f| {
                            number(f, "keep_length", t!("cutting.keep_length"), l);
                            number(f, "keep_width", t!("cutting.keep_width"), w);
                        });
                    }
                }
                Problem::Bars => {
                    keep_choice(f, &mut texts.keep_modes[1]);
                    if texts.keep_modes[1] == Keep::AtLeast {
                        f.under(|f| number(f, "keep_length", t!("cutting.keep_length"), &mut texts.bars_keep));
                    }
                }
            }
        });
    }

    /// « Stock »: the material's formats, or a sheet's strips' bars; then the shelf.
    fn stock_tab(&mut self, ui: &mut egui::Ui, units: &Units) {
        let formats = self.formats();
        let all_sheets = self.sheets();
        let strips = all_sheets && self.settings.problem == Problem::Bars;
        let sheets = all_sheets && !strips;
        let Dialog { settings, texts, .. } = self;
        let size = |title: String| FormColumn::number(title, SIZE);
        let quantity = || FormColumn::number(t!("cutting.column.quantity"), QUANTITY);
        form(ui, |f| {
            if strips {
                f.section(&t!("cutting.lengths"));
                let columns = [size(t!("cutting.column.length")), FormColumn::rest(""), quantity()];
                let table = FormTable::new("cutting:lengths", &columns).editable(t!("cutting.length_add"), t!("cutting.remove"));
                let rows = texts.lengths.len();
                let event = f.across(|ui| {
                    table.show(ui, rows, |ui, k, c| match c {
                        0 => length_cell(ui, format!("length:{k}"), &mut texts.lengths[k][0], units),
                        2 => count_cell(ui, format!("length_copies:{k}"), &mut texts.lengths[k][1]),
                        _ => {}
                    })
                });
                match event {
                    Some(TableEvent::Add) => {
                        let first = formats.first().map_or(2440.0, |f| f[0]);
                        texts.lengths.push([units.exact_number(first), String::new()]);
                    }
                    Some(TableEvent::Remove(k)) => {
                        texts.lengths.remove(k);
                    }
                    None => {}
                }
            } else {
                f.section(&t!("cutting.formats"));
                let columns = [FormColumn::rest(t!("cutting.column.format")), quantity()];
                let table = FormTable::new("cutting:formats", &columns).empty(t!("cutting.no_formats"));
                f.across(|ui| {
                    table.show(ui, formats.len(), |ui, k, c| {
                        let size = formats[k];
                        if c == 1 {
                            count_cell(ui, format!("format_copies:{k}"), &mut texts.copies[k]);
                            return;
                        }
                        let off = settings.formats.iter().any(|u| same(u.size, size) && u.off);
                        let r = tick(ui, if off { Tick::No } else { Tick::Yes }).tip(t!("cutting.format_tip"));
                        handles::publish(|| format!("{ID}:format:{k}"), r.rect);
                        if r.clicked() {
                            set_off(&mut settings.formats, size, !off);
                        }
                        let n = if all_sheets { 2 } else { 1 };
                        ui.label(size[..n].iter().map(|x| units.format(*x)).collect::<Vec<_>>().join(" x "));
                    })
                });
            }
            f.section(&t!("cutting.shelf"));
            let mut columns = vec![size(t!("cutting.column.length"))];
            if sheets {
                columns.push(size(t!("cutting.column.width")));
            }
            columns.extend([FormColumn::rest(""), quantity()]);
            let last = columns.len() - 1;
            let table = FormTable::new("cutting:offcuts", &columns).editable(t!("cutting.offcut_add"), t!("cutting.remove"));
            let rows = texts.offcuts.len();
            let event = f.across(|ui| {
                table.show(ui, rows, |ui, k, c| {
                    let [l, w, n] = &mut texts.offcuts[k];
                    match c {
                        0 => length_cell(ui, format!("offcut_length:{k}"), l, units),
                        _ if c == last => count_cell(ui, format!("offcut_copies:{k}"), n),
                        1 if sheets => length_cell(ui, format!("offcut_width:{k}"), w, units),
                        _ => {}
                    }
                })
            });
            match event {
                Some(TableEvent::Add) => {
                    // Half the first format, to be typed over.
                    let f = formats.first().copied().unwrap_or([1000.0, 500.0]);
                    let w = if sheets { units.exact_number(f[1] / 2.0) } else { "0".into() };
                    texts.offcuts.push([units.exact_number(f[0] / 2.0), w, "1".into()]);
                }
                Some(TableEvent::Remove(k)) => {
                    texts.offcuts.remove(k);
                }
                None => {}
            }
        });
    }
}

/// The width of the stock's tables' lengths, and of their quantities (points).
const SIZE: f32 = 100.0;
const QUANTITY: f32 = 72.0;

/// A length typed, 0 or more (mm).
fn length(text: &str, units: &Units) -> Option<f64> {
    measure::length(text, units, 0.0).ok().filter(|x| x.is_finite() && *x >= 0.0)
}

/// A length typed, more than 0 (mm).
fn positive(text: &str, units: &Units) -> Option<f64> {
    length(text, units).filter(|x| *x > 0.0)
}

/// How many typed: Some(None) for as many as needed (empty).
fn copies(text: &str) -> Option<Option<u32>> {
    let t = text.trim();
    if t.is_empty() { Some(None) } else { t.parse::<u32>().ok().filter(|c| *c >= 1).map(Some) }
}

/// A quantity's cell in a stock's table.
fn count_cell(ui: &mut egui::Ui, salt: String, text: &mut String) {
    let (hint, tip) = (t!("cutting.copies_hint"), t!("cutting.copies_tip"));
    let id = egui::Id::unique("cutting.count").with(&salt);
    let bad = copies(text).is_none();
    let n = FormNumber { hint: Some(&hint), tip: Some(&tip), bad, handle: format!("{ID}:{salt}"), ..FormNumber::default() };
    form_number(ui, id, text, n);
}

/// A length's cell in a stock's table.
fn length_cell(ui: &mut egui::Ui, salt: String, text: &mut String, units: &Units) {
    let id = egui::Id::unique("cutting.length").with(&salt);
    let bad = positive(text, units).is_none();
    let n = FormNumber { unit: units.length.symbol(), bad, handle: format!("{ID}:{salt}"), ..FormNumber::default() };
    form_number(ui, id, text, n);
}

/// How the offcuts are kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Keep {
    #[default]
    None,
    All,
    AtLeast,
}

fn keep_mode(keep: Option<f64>) -> Keep {
    match keep {
        None => Keep::None,
        Some(x) if x <= 0.0 => Keep::All,
        Some(_) => Keep::AtLeast,
    }
}

/// « Chutes gardées »: every one, at least a size, none.
fn keep_choice(f: &mut Form, mode: &mut Keep) {
    const MODES: [Keep; 3] = [Keep::All, Keep::AtLeast, Keep::None];
    let labels = [t!("cutting.keep_all"), t!("cutting.keep_at_least"), t!("cutting.keep_none")];
    let segments: Vec<Segment> =
        MODES.iter().zip(&labels).map(|(m, l)| Segment::new(l, &t!("cutting.keep_tip"), None, m == mode)).collect();
    let id = egui::Id::unique("cutting.keep");
    if let Some(k) = f.choice(id, &t!("cutting.keep"), &segments, |k| format!("{ID}:keep:{k}")) {
        *mode = MODES[k];
    }
}

fn same(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6
}

/// A format offered or not, its quantity kept.
fn set_off(formats: &mut Vec<FormatUse>, size: [f64; 2], off: bool) {
    match formats.iter_mut().find(|u| same(u.size, size)) {
        Some(u) => u.off = off,
        None => formats.push(FormatUse { size, off, copies: None }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::{Handled, Presets, Source};

    #[test]
    fn a_preset_keeps_the_saw_not_the_stock() {
        let units = Units::default();
        let mut p = Presets::default();
        let mine = CuttingSettings {
            problem: Problem::Bars,
            kerf: 4.0,
            offcuts: vec![ShelfOffcut { size: [900.0, 400.0], copies: 1 }],
            ..CuttingSettings::default()
        };
        p.handle(PresetEvent::New("Scie".into()), &mine, &units);
        let group =
            CuttingSettings { lengths: vec![FormatUse { size: [2000.0, 0.0], off: false, copies: None }], ..CuttingSettings::default() };
        let Handled::Fill(s) = p.handle(PresetEvent::Restore(Source::Named("Scie".into())), &group, &units) else { panic!() };
        assert_eq!((s.problem, s.kerf), (Problem::Bars, 4.0));
        assert!(s.offcuts.is_empty(), "the group's shelf, not the preset's");
        assert_eq!(s.lengths, group.lengths);
        let inches = Units { length: skraft_model::LengthUnit::Inch, ..units };
        assert_eq!(p.mine::<CuttingSettings>(&inches).trim, 12.7);
    }
}
