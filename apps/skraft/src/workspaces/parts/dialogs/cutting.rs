//! The cutting diagram's box (docs/ui/parts-list.md#a-groups-cutting-diagram, decisions 0066,
//! 0067): a group's settings asked before its diagram is computed — its problem type, then
//! « Coupe » (the spacing and the margin, the type's own) and « Stock » (the material's formats
//! offered and how many, a sheet's strips' bars, the offcuts on the shelf) —, its presets in its
//! header.
//! « Calepinage » keeps them as the group's and shows its diagram; « Calepinage » in the diagram's
//! title bar opens it again.

use skraft_i18n::t;
use skraft_model::cutting::{
    Bars, CuttingSettings, FirstCuts, FormatUse, Guillotine, Origin, PartShapes, Problem, ShelfOffcut, StageOrder, problem_of, problems,
};
use skraft_model::{Document, Id, MaterialSpec, Spec, StdDim, Units, measure};

use crate::docs::DocId;
use crate::kit::icons;
use crate::kit::widgets::{
    ActionBox, BoxAnswer, BoxPart, Form, FormField, FormValue, Offered, PresetMenu, Segment, SizeEvent, SizeRow, SizeTexts, choice_bar,
    form, move_row, size_input, size_list,
};
use crate::presets::{Preset, PresetEvent};

impl Preset for CuttingSettings {
    const DICTIONARY: &'static str = "cutting";
    /// A group's stock is the project's: its material's formats, its strips' bars, its shelf.
    const PROJECT_KEYS: &'static [&'static str] = &["formats", "lengths", "offcuts"];

    /// A panel saw's (decision 0063): a 3.2 mm spacing (its kerf) and a 10 mm margin, or ⅛″ and ½″.
    fn origin(units: &Units) -> Self {
        if units.is_imperial() {
            CuttingSettings { spacing: 3.175, margin: 12.7, ..CuttingSettings::default() }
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
    spacing: String,
    margin: String,
    guillotine_keep: [String; 2],
    bars_keep: String,
    /// How the offcuts are kept, as chosen: « Au moins » stays chosen at 0.
    keep_modes: [Keep; 2],
    /// The material's formats used, by their index in it, in the rows' order.
    used: Vec<usize>,
    /// Per format of the material, in its order: how many (empty: as many as needed).
    copies: Vec<String>,
    /// A sheet's strips' bars: length, how many.
    lengths: Vec<[String; 2]>,
    /// The shelf: length, width (a sheet's), how many.
    offcuts: Vec<[String; 3]>,
}

/// Where the count of parts goes in the scope's notice, set in bold.
const SCOPE_MARK: &str = "\u{1}";

/// The box open on a group.
pub struct Dialog {
    pub doc: DocId,
    pub material: Id,
    pub dim: StdDim,
    subject: String,
    /// How many of the group's parts are checked: the diagram theirs alone (decision 0083).
    checked: usize,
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
    /// Compute the diagram on these settings.
    Run(CuttingSettings),
    /// « Ajouter une taille » in a format's menu: the box closes, the material chosen.
    EditMaterial,
    /// The presets' menu decided this, on the box's settings now.
    Preset(PresetEvent, CuttingSettings),
}

impl Dialog {
    /// The box on the group of `material` at `dim`, on `settings` (the group's, else the user's
    /// defaults); `subject`, the group's name. None for a material no solver cuts.
    pub fn new(
        doc: DocId,
        document: &Document,
        material: Id,
        dim: StdDim,
        subject: String,
        checked: usize,
        settings: CuttingSettings,
    ) -> Option<Dialog> {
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
            checked,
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
        // Empty for none: its hint shows.
        let some = |x: f64| if x > 0.0 { n(x) } else { String::new() };
        let copies = |c: Option<u32>| c.map_or(String::new(), |c| c.to_string());
        let formats: Vec<[f64; 2]> = match &self.stock {
            Stock::Sheets(f) => f.clone(),
            Stock::Profile(l) => l.iter().map(|l| [*l, 0.0]).collect(),
        };
        let use_of = |f: &[f64; 2]| settings.formats.iter().find(|u| same(u.size, *f)).copied();
        let g = settings.guillotine.keep.unwrap_or([0.0, 0.0]);
        self.texts = Texts {
            spacing: n(settings.spacing),
            margin: n(settings.margin),
            guillotine_keep: g.map(some),
            bars_keep: some(settings.bars.keep.unwrap_or(0.0)),
            keep_modes: [keep_mode(settings.guillotine.keep.map(|[a, b]| a.max(b))), keep_mode(settings.bars.keep)],
            used: (0..formats.len()).filter(|k| !use_of(&formats[*k]).is_some_and(|u| u.off)).collect(),
            copies: formats.iter().map(|f| copies(use_of(f).and_then(|u| u.copies))).collect(),
            lengths: settings.lengths.iter().map(|l| [n(l.size[0]), copies(l.copies)]).collect(),
            offcuts: settings.offcuts.iter().map(|o| [n(o.size[0]), some(o.size[1]), o.copies.to_string()]).collect(),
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

    /// A sheet cut as bars: its strips.
    fn strips(&self) -> bool {
        self.sheets() && self.settings.problem == Problem::Bars
    }

    /// The settings the box says, when every field shown reads: what is not shown (the other
    /// type's, an unused format's quantity) never stops it, as it could not be seen.
    fn read(&self, units: &Units) -> Option<CuttingSettings> {
        let (spacing, margin, guillotine, bars) = self.read_config(units)?;
        let (formats, lengths, offcuts) = self.read_material(units)?;
        let problem = self.settings.problem;
        let (origin, shapes) = (self.settings.origin, self.settings.shapes);
        let read = CuttingSettings { problem, spacing, margin, guillotine, bars, origin, shapes, formats, lengths, offcuts };
        read.is_valid().then_some(read)
    }

    /// « Configuration » as read; the other type's, its last value when it does not read.
    fn read_config(&self, units: &Units) -> Option<(f64, f64, Guillotine, Bars)> {
        let (s, t) = (&self.settings, &self.texts);
        let keep = match t.keep_modes[0] {
            Keep::None => Some(None),
            Keep::All => Some(Some([0.0, 0.0])),
            Keep::AtLeast => length(&t.guillotine_keep[0], units).zip(length(&t.guillotine_keep[1], units)).map(|(l, w)| Some([l, w])),
        };
        let keep = if s.problem == Problem::Guillotine { keep? } else { keep.unwrap_or(s.guillotine.keep) };
        let guillotine = Guillotine { keep, ..s.guillotine.clone() };
        let keep = match t.keep_modes[1] {
            Keep::None => Some(None),
            Keep::All => Some(Some(0.0)),
            Keep::AtLeast => length(&t.bars_keep, units).map(Some),
        };
        let keep = if s.problem == Problem::Bars { keep? } else { keep.unwrap_or(s.bars.keep) };
        Some((length(&t.spacing, units)?, length(&t.margin, units)?, guillotine, Bars { keep }))
    }

    /// « Matériau » as read: the formats, the strips' bars, the shelf.
    #[allow(clippy::type_complexity)]
    fn read_material(&self, units: &Units) -> Option<(Vec<FormatUse>, Vec<FormatUse>, Vec<ShelfOffcut>)> {
        let t = &self.texts;
        let strips = self.strips();
        let mut formats = Vec::new();
        for (k, (size, text)) in self.formats().iter().zip(&t.copies).enumerate() {
            let off = !t.used.contains(&k);
            let copies = if off || strips { copies(text).flatten() } else { copies(text)? };
            if off || copies.is_some() {
                formats.push(FormatUse { size: *size, off, copies });
            }
        }
        let mut lengths = Vec::new();
        for [l, c] in t.lengths.iter().filter(|[l, c]| !blank(&[l, c])) {
            match positive(l, units).zip(copies(c)) {
                Some((l, copies)) => lengths.push(FormatUse { size: [l, 0.0], off: false, copies }),
                None if strips => return None,
                None => {}
            }
        }
        // A sheet's offcuts keep their width, when they have one, while it is cut as bars (its
        // strips use their length).
        let sheets = self.sheets() && !strips;
        let mut offcuts = Vec::new();
        for [l, w, c] in &t.offcuts {
            if blank(&[l, c]) && (!sheets || blank(&[w])) {
                continue;
            }
            let width = if sheets { positive(w, units)? } else { positive(w, units).unwrap_or(0.0) };
            offcuts.push(ShelfOffcut { size: [positive(l, units)?, width], copies: copies(c)?.unwrap_or(1) });
        }
        Some((formats, lengths, offcuts))
    }

    /// The box's settings now: as read, else as last read (a preset saved from a box whose
    /// field does not read keeps the value before it).
    pub fn current(&self, units: &Units) -> CuttingSettings {
        self.read(units).unwrap_or_else(|| self.settings.clone())
    }

    /// Draws the box; `names`, the named presets of a cutting diagram.
    pub fn show(&mut self, ctx: &egui::Context, units: &Units, names: &[String]) -> Answer {
        let read = self.read(units);
        let unit = units.length.symbol().to_owned();
        let tabs = vec![t!("cutting.tab.material"), t!("cutting.tab.config")];
        let mut edit = false;
        let mut menu = std::mem::take(&mut self.menu);
        let (answer, event) = ActionBox::new(ID, t!("cutting.title"), t!("parts_list.diagram.open"))
            .subject(self.subject.clone())
            .scope((self.checked > 0).then(|| {
                let parts = skraft_i18n::tp!("cutting.scope_parts", self.checked);
                crate::kit::widgets::notice_parts(&t!("cutting.scope", parts = SCOPE_MARK), SCOPE_MARK, &parts)
            }))
            .guide("parts")
            .tabs(tabs)
            .command()
            .wrong(vec![self.read_material(units).is_none(), self.read_config(units).is_none()])
            .run_enabled(read.is_some())
            .message(read.is_none().then(|| t!("cutting.bad_value")))
            .show(ctx, Some((&mut menu, names)), |ui, part| match part {
                BoxPart::Command => self.problem_row(ui),
                BoxPart::Tab(tab) => {
                    if tab == 0 {
                        edit |= self.material_tab(ui, units);
                    } else {
                        self.config_tab(ui, units, &unit);
                    }
                }
            });
        self.menu = menu;
        if edit {
            return Answer::EditMaterial;
        }
        if let Some(event) = event {
            return Answer::Preset(event, self.current(units));
        }
        match answer {
            BoxAnswer::Open | BoxAnswer::Side => Answer::Open,
            BoxAnswer::Cancel => Answer::Cancel,
            BoxAnswer::Run => match read {
                Some(s) => Answer::Run(s),
                None => Answer::Open,
            },
        }
    }

    /// The problem type, the types the group cannot take greyed.
    fn problem_row(&mut self, ui: &mut egui::Ui) {
        const ALL: [Problem; 3] = [Problem::Bars, Problem::Guillotine, Problem::Rectangle];
        let labels = [t!("cutting.problem.bars"), t!("cutting.problem.guillotine"), t!("cutting.problem.rectangle")];
        let icons = [icons::CUTTING_BARS, icons::CUTTING_GUILLOTINE, icons::CUTTING_RECTANGLE];
        let tips = [t!("cutting.problem.bars_tip"), t!("cutting.problem.guillotine_tip"), t!("cutting.problem.rectangle_tip")];
        let segments: Vec<Segment> = ALL
            .iter()
            .zip(icons)
            .zip(labels.iter().zip(&tips))
            .map(|((p, icon), (label, tip))| {
                let can = self.problems.contains(p);
                let tip = if can { tip.clone() } else { t!("cutting.problem.cannot") };
                Segment::image(label, &tip, icon, *p == self.settings.problem).enabled(can)
            })
            .collect();
        let id = egui::Id::unique("cutting.problem");
        let label = t!("cutting.problem.label");
        if let Some(k) = choice_bar(ui, id, &label, &segments, |k| format!("{ID}:problem:{k}")) {
            self.settings.problem = ALL[k];
        }
    }

    /// « Configuration »: the spacing and the margin, then the solver's settings, the type's own
    /// (« Rectangle » has none yet), then how the diagram is drawn: its origin, the first cuts lit.
    fn config_tab(&mut self, ui: &mut egui::Ui, units: &Units, unit: &str) {
        let number = |f: &mut Form, salt: &str, label: String, text: &mut String| {
            let id = egui::Id::unique("cutting.field").with(salt);
            let handle = format!("{ID}:{salt}");
            let bad = length(text, units).is_none();
            f.number(id, text, FormField { label: &label, unit, lit: false, bad, handle: &handle, help: "" });
        };
        let Dialog { settings, texts, .. } = self;
        form(ui, |f| {
            f.section(&t!("cutting.section.saw"));
            number(f, "spacing", t!("cutting.spacing"), &mut texts.spacing);
            number(f, "margin", t!("cutting.margin"), &mut texts.margin);
            match settings.problem {
                Problem::Guillotine => {
                    f.divider();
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
                    // Named as the diagram draws them, the sheet's length across (OpenCutList's
                    // « Horizontale » / « Verticale »).
                    const FIRST: [FirstCuts; 3] = [FirstCuts::Any, FirstCuts::AcrossWidth, FirstCuts::AcrossLength];
                    let first = [
                        (t!("cutting.first_any"), t!("cutting.first_any_tip")),
                        (t!("cutting.first_horizontal"), t!("cutting.first_horizontal_tip")),
                        (t!("cutting.first_vertical"), t!("cutting.first_vertical_tip")),
                    ]
                    .map(|(label, help)| FormValue { label, help, enabled: true });
                    let at = FIRST.iter().position(|f| *f == g.first_cuts).unwrap_or(0);
                    if let Some(k) = f.list(&t!("cutting.first_cuts"), &first, at, "cutting:first_cuts") {
                        g.first_cuts = FIRST[k];
                    }
                    // OpenCutList's « Tri des niveaux ».
                    const ORDER: [StageOrder; 2] = [StageOrder::Size, StageOrder::Density];
                    let order = [
                        (t!("cutting.stage_order_size"), t!("cutting.stage_order_size_tip")),
                        (t!("cutting.stage_order_density"), t!("cutting.stage_order_density_tip")),
                    ]
                    .map(|(label, help)| FormValue { label, help, enabled: true });
                    let at = ORDER.iter().position(|o| *o == g.stage_order).unwrap_or(0);
                    if let Some(k) = f.list(&t!("cutting.stage_order"), &order, at, "cutting:stage_order") {
                        g.stage_order = ORDER[k];
                    }
                    keep_choice(f, &mut texts.keep_modes[0]);
                    if texts.keep_modes[0] == Keep::AtLeast {
                        let [l, w] = &mut texts.guillotine_keep;
                        let bad = length(l, units).is_none() || length(w, units).is_none();
                        let (length, width) = (t!("cutting.size.length"), t!("cutting.size.width"));
                        let input = |ui: &mut egui::Ui| size_input(ui, "cutting:keep_size", unit, [&length, &width], vec![l, w], bad);
                        f.under(|f| f.row(&t!("cutting.keep_size"), false, input));
                    }
                }
                Problem::Rectangle => {}
                Problem::Bars => {
                    f.divider();
                    keep_choice(f, &mut texts.keep_modes[1]);
                    if texts.keep_modes[1] == Keep::AtLeast {
                        f.under(|f| number(f, "keep_length", t!("cutting.keep_length"), &mut texts.bars_keep));
                    }
                }
            }
            f.section(&t!("cutting.section.display"));
            let value = |label: String| FormValue { label, help: String::new(), enabled: true };
            if settings.problem == Problem::Bars {
                // A bar's: its side.
                let sides = [t!("cutting.origin_left"), t!("cutting.origin_right")].map(value);
                let at = usize::from(settings.origin.right());
                if let Some(k) = f.list(&t!("cutting.origin"), &sides, at, "cutting:origin") {
                    settings.origin = settings.origin.with_right(k == 1);
                }
            } else {
                let corners = [
                    t!("cutting.origin_top_left"),
                    t!("cutting.origin_bottom_left"),
                    t!("cutting.origin_top_right"),
                    t!("cutting.origin_bottom_right"),
                ]
                .map(value);
                let at = Origin::ALL.iter().position(|o| *o == settings.origin).unwrap_or(0);
                if let Some(k) = f.list(&t!("cutting.origin"), &corners, at, "cutting:origin") {
                    settings.origin = Origin::ALL[k];
                }
                let shapes = [
                    (t!("cutting.shapes_rectangle"), t!("cutting.shapes_rectangle_tip")),
                    (t!("cutting.shapes_face"), t!("cutting.shapes_face_tip")),
                    (t!("cutting.shapes_back_face"), t!("cutting.shapes_back_face_tip")),
                ]
                .map(|(label, help)| FormValue { label, help, enabled: true });
                let at = PartShapes::ALL.iter().position(|s| *s == settings.shapes).unwrap_or(0);
                if let Some(k) = f.list(&t!("cutting.shapes"), &shapes, at, "cutting:shapes") {
                    settings.shapes = PartShapes::ALL[k];
                }
            }
            if settings.problem == Problem::Guillotine {
                let lit = [
                    FormValue { label: t!("cutting.highlight_none"), help: t!("cutting.highlight_none_tip"), enabled: true },
                    FormValue { label: t!("cutting.highlight_first"), help: t!("cutting.highlight_first_tip"), enabled: true },
                ];
                let g = &mut settings.guillotine;
                if let Some(k) = f.list(&t!("cutting.highlight"), &lit, usize::from(g.highlight_first_cuts), "cutting:highlight") {
                    g.highlight_first_cuts = k == 1;
                }
            }
        });
    }

    /// « Matériau »: the material's formats used, or a sheet's strips' bars; then the shelf.
    /// Whether the material is to be edited.
    fn material_tab(&mut self, ui: &mut egui::Ui, units: &Units) -> bool {
        let formats = self.formats();
        let all_sheets = self.sheets();
        let strips = self.strips();
        let sheets = all_sheets && !strips;
        let texts = &mut self.texts;
        let (length_hint, width_hint) = (t!("cutting.size.length"), t!("cutting.size.width"));
        let (quantity, endless, none) = (t!("cutting.size.quantity"), t!("cutting.copies_hint"), t!("cutting.size.none"));
        let (add, remove) = (t!("cutting.size.add"), t!("cutting.remove"));
        let unit = units.length.symbol();
        let size_texts = |hint| SizeTexts {
            unit,
            quantity: &quantity,
            hints: [&length_hint, &width_hint, hint],
            none: &none,
            add: &add,
            remove: &remove,
            help: "",
        };
        let bad_length = |text: &str| positive(text, units).is_none();
        let mut edit = false;
        form(ui, |f| {
            if strips {
                let mut rows: Vec<SizeRow> = texts
                    .lengths
                    .iter_mut()
                    .map(|[l, c]| {
                        let bad = (!blank(&[l, c]) && bad_length(l), copies(c).is_none());
                        SizeRow { dims: vec![l], quantity: Some(c), bad }
                    })
                    .collect();
                let event =
                    f.rows(&t!("cutting.stock.bars"), |ui| size_list(ui, "cutting:lengths", &size_texts(&endless), None, true, &mut rows));
                match event {
                    Some(SizeEvent::Add) => texts.lengths.push(Default::default()),
                    Some(SizeEvent::Remove(k)) => {
                        texts.lengths.remove(k);
                    }
                    Some(SizeEvent::Move(from, to)) => move_row(&mut texts.lengths, from, to),
                    _ => {}
                }
            } else {
                let dims = if all_sheets { 2 } else { 1 };
                let left: Vec<usize> = (0..formats.len()).filter(|k| !texts.used.contains(k)).collect();
                let sizes: Vec<String> =
                    left.iter().map(|k| formats[*k][..dims].iter().map(|x| units.format(*x)).collect::<Vec<_>>().join(" x ")).collect();
                let action = t!("cutting.size.new");
                // As shown: picked, never typed.
                let mut shown: Vec<Vec<String>> =
                    texts.used.iter().map(|k| formats[*k][..dims].iter().map(|x| units.format(*x)).collect()).collect();
                // The quantities, in the rows' order.
                let mut counts: Vec<Option<&mut String>> = texts.copies.iter_mut().map(Some).collect();
                let mut rows: Vec<SizeRow> = texts
                    .used
                    .iter()
                    .zip(&mut shown)
                    .filter_map(|(k, dims)| {
                        let quantity = counts.get_mut(*k)?.take()?;
                        let bad = (false, copies(quantity).is_none());
                        Some(SizeRow { dims: dims.iter_mut().collect(), quantity: Some(quantity), bad })
                    })
                    .collect();
                let label = if all_sheets { t!("cutting.stock.sheets") } else { t!("cutting.stock.bars") };
                let offered = Some(Offered { sizes: &sizes, action: &action });
                let event = f.rows(&label, |ui| size_list(ui, "cutting:formats", &size_texts(&endless), offered, true, &mut rows));
                match event {
                    Some(SizeEvent::Add) => texts.used.extend(left.first()),
                    Some(SizeEvent::Remove(k)) => {
                        texts.used.remove(k);
                    }
                    Some(SizeEvent::Pick(k, i)) => texts.used[k] = left[i],
                    Some(SizeEvent::Action) => edit = true,
                    Some(SizeEvent::Move(from, to)) => move_row(&mut texts.used, from, to),
                    None => {}
                }
            }
            let mut rows: Vec<SizeRow> = texts
                .offcuts
                .iter_mut()
                .map(|[l, w, c]| {
                    let empty = blank(&[l, c]) && (!sheets || blank(&[w]));
                    let bad = (!empty && (bad_length(l) || sheets && bad_length(w)), copies(c).is_none());
                    SizeRow { dims: if sheets { vec![l, w] } else { vec![l] }, quantity: Some(c), bad }
                })
                .collect();
            let label = if sheets { t!("cutting.shelf.sheets") } else { t!("cutting.shelf.bars") };
            let event = f.rows(&label, |ui| size_list(ui, "cutting:offcuts", &size_texts("1"), None, true, &mut rows));
            match event {
                Some(SizeEvent::Add) => texts.offcuts.push(Default::default()),
                Some(SizeEvent::Remove(k)) => {
                    texts.offcuts.remove(k);
                }
                Some(SizeEvent::Move(from, to)) => move_row(&mut texts.offcuts, from, to),
                _ => {}
            }
            f.note(t!("cutting.shelf.note"));
        });
        edit
    }
}

/// Nothing typed in any of `cells`: a row just added, left out.
fn blank(cells: &[&str]) -> bool {
    cells.iter().all(|c| c.trim().is_empty())
}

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
    let values = [t!("cutting.keep_all"), t!("cutting.keep_at_least"), t!("cutting.keep_none")].map(|label| FormValue {
        label,
        help: t!("cutting.keep_tip"),
        enabled: true,
    });
    let at = MODES.iter().position(|m| m == mode).unwrap_or(0);
    if let Some(k) = f.list(&t!("cutting.keep"), &values, at, "cutting:keep") {
        *mode = MODES[k];
    }
}

fn same(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6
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
            spacing: 4.0,
            offcuts: vec![ShelfOffcut { size: [900.0, 400.0], copies: 1 }],
            ..CuttingSettings::default()
        };
        let mine = CuttingSettings { origin: Origin::BottomRight, ..mine };
        p.handle(PresetEvent::New("Scie".into()), &mine, &units);
        let group =
            CuttingSettings { lengths: vec![FormatUse { size: [2000.0, 0.0], off: false, copies: None }], ..CuttingSettings::default() };
        let Handled::Fill(s) = p.handle(PresetEvent::Restore(Source::Named("Scie".into())), &group, &units) else { panic!() };
        assert_eq!((s.problem, s.spacing, s.origin), (Problem::Bars, 4.0, Origin::BottomRight));
        assert!(s.offcuts.is_empty(), "the group's shelf, not the preset's");
        assert_eq!(s.lengths, group.lengths);
        let inches = Units { length: skraft_model::LengthUnit::Inch, ..units };
        assert_eq!(p.mine::<CuttingSettings>(&inches).margin, 12.7);
    }

    /// The box on a sheet of two formats.
    fn sheet_box(problem: Problem) -> (Dialog, Units) {
        let units = Units::default();
        let mut d = Dialog {
            doc: DocId::default(),
            material: Id(1),
            dim: StdDim::Thickness(18.0),
            subject: String::new(),
            checked: 0,
            stock: Stock::Sheets(vec![[2500.0, 1250.0], [2440.0, 1220.0]]),
            problems: &[Problem::Guillotine, Problem::Rectangle, Problem::Bars],
            settings: CuttingSettings::default(),
            texts: Texts::default(),
            menu: PresetMenu::default(),
        };
        d.fill(CuttingSettings { problem, ..CuttingSettings::default() }, &units);
        (d, units)
    }

    #[test]
    fn what_is_not_shown_never_stops_the_box() {
        // An offcut added while the sheet is cut as bars: no width asked.
        let (mut d, units) = sheet_box(Problem::Bars);
        d.texts.offcuts.push(["1850".into(), String::new(), String::new()]);
        assert_eq!(d.read(&units).unwrap().offcuts, vec![ShelfOffcut { size: [1850.0, 0.0], copies: 1 }]);
        // Shown, it is asked; a row left empty is not.
        d.settings.problem = Problem::Guillotine;
        assert!(d.read_material(&units).is_none() && d.read_config(&units).is_some());
        d.texts.offcuts = vec![Default::default()];
        assert!(d.read(&units).unwrap().offcuts.is_empty());
        // The quantity of a format taken off, the strips' bars, the other type's smallest offcut.
        d.texts.copies[1] = "x".into();
        assert!(d.read_material(&units).is_none());
        d.texts.used = vec![0];
        d.texts.lengths.push(["?".into(), String::new()]);
        (d.texts.keep_modes[1], d.texts.bars_keep) = (Keep::AtLeast, "?".into());
        let read = d.read(&units).unwrap();
        assert!(read.formats.iter().any(|f| f.off && f.size == [2440.0, 1220.0]));
        d.settings.problem = Problem::Bars;
        assert!(d.read_material(&units).is_none() && d.read_config(&units).is_none());
    }
}
