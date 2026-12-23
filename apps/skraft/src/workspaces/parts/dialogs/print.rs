//! The box before a cutting diagram or the parts list is printed or written as a PDF
//! (docs/io/printing.md): the paper, its orientation; for a diagram, colours or black and
//! white; for the list, a group per page. An action box (decision 0067): each its choice kept as the last run's in
//! the preferences, and in its presets ([`Choice`], [`ListChoice`]).

use serde::{Deserialize, Serialize};
use skraft_i18n::t;

use crate::commands::Action;
use crate::docs::DocId;
use crate::kit::paper::Paper;
use crate::kit::style::Tip;
use crate::kit::widgets::{ActionBox, BoxAnswer, BoxPart, FormValue, PresetMenu, form};
use crate::presets::{Preset, PresetEvent};

/// The paper and how a diagram is drawn on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Choice {
    pub paper: Paper,
    pub landscape: bool,
    pub colours: bool,
}

impl Default for Choice {
    fn default() -> Choice {
        Choice { paper: Paper::A4, landscape: true, colours: true }
    }
}

impl Preset for Choice {
    const DICTIONARY: &'static str = "print";

    /// A4 landscape — US Letter when the document is in inches —, in colours: sheets and bars
    /// are longer than wide.
    fn origin(units: &skraft_model::Units) -> Self {
        Choice { paper: paper_for(units), ..Choice::default() }
    }
}

/// The paper and how the parts list is laid on it: a list's settings apart from a diagram's.
/// No colours: the list's letters have none (docs/io/printing.md#the-parts-list).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ListChoice {
    pub paper: Paper,
    pub landscape: bool,
    /// Each group on a page of its own.
    pub per_group: bool,
}

impl Default for ListChoice {
    fn default() -> ListChoice {
        ListChoice { paper: Paper::A4, landscape: false, per_group: false }
    }
}

impl Preset for ListChoice {
    const DICTIONARY: &'static str = "print_list";

    /// A4 portrait — US Letter in inches —, the groups one after the other.
    fn origin(units: &skraft_model::Units) -> Self {
        ListChoice { paper: paper_for(units), ..ListChoice::default() }
    }
}

/// A4, or US Letter when the document is in inches.
fn paper_for(units: &skraft_model::Units) -> Paper {
    if units.is_imperial() { Paper::Letter } else { Paper::A4 }
}

/// Printed, or written as a PDF.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output {
    Print,
    Pdf,
}

/// What is printed, and its choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Printed {
    Diagram(Choice),
    List(ListChoice),
}

impl Printed {
    /// The page's size, its paper turned as chosen.
    pub fn page(self) -> egui::Vec2 {
        match self {
            Printed::Diagram(c) => c.paper.points(c.landscape),
            Printed::List(c) => c.paper.points(c.landscape),
        }
    }

    /// Its paper, orientation and, a diagram's, colours, as one's.
    fn common(&mut self) -> (&mut Paper, &mut bool, Option<&mut bool>) {
        match self {
            Printed::Diagram(c) => (&mut c.paper, &mut c.landscape, Some(&mut c.colours)),
            Printed::List(c) => (&mut c.paper, &mut c.landscape, None),
        }
    }
}

/// The box open on a document's diagram or list.
pub struct Dialog {
    pub doc: DocId,
    pub output: Output,
    pub printed: Printed,
    /// What is printed (« Calepinage · CP Bouleau / 18 », « Liste des pièces »).
    subject: String,
    menu: PresetMenu,
}

/// What the user did in the box this frame.
pub enum Answer {
    Open,
    Cancel,
    Run(Printed),
    /// The presets' menu decided this, on the box's choice.
    Preset(PresetEvent, Printed),
}

impl Dialog {
    pub fn new(doc: DocId, output: Output, printed: Printed, subject: String) -> Dialog {
        Dialog { doc, output, printed, subject, menu: PresetMenu::default() }
    }

    /// Draws the box; `names`, the named presets of what it prints.
    pub fn show(&mut self, ctx: &egui::Context, names: &[String]) -> Answer {
        let mut menu = std::mem::take(&mut self.menu);
        let (title, run) = match self.output {
            Output::Print => (t!("print.title"), t!("print.print")),
            Output::Pdf => (t!("print.title_pdf"), t!("print.pdf")),
        };
        let (answer, event) = ActionBox::new("print", title, run).subject(self.subject.clone()).guide("parts").show(
            ctx,
            Some((&mut menu, names)),
            |ui, part| {
                if part == BoxPart::Tab(0) {
                    form(ui, |f| self.body(f));
                }
            },
        );
        self.menu = menu;
        if let Some(event) = event {
            return Answer::Preset(event, self.printed);
        }
        match answer {
            BoxAnswer::Open | BoxAnswer::Side => Answer::Open,
            BoxAnswer::Cancel => Answer::Cancel,
            BoxAnswer::Run => Answer::Run(self.printed),
        }
    }

    /// The paper, its orientation; for a diagram, the colours; for the list, a group per page.
    fn body(&mut self, f: &mut crate::kit::widgets::Form) {
        let v = |label: String, help: String| FormValue { label, help, enabled: true };
        let (paper, landscape, colours) = self.printed.common();
        let papers: Vec<FormValue> = Paper::ALL.iter().map(|p| v(p.name().to_owned(), t!("print.paper_tip"))).collect();
        let at = Paper::ALL.iter().position(|p| p == paper).unwrap_or(0);
        if let Some(i) = f.list(&t!("print.paper"), &papers, at, "print:paper") {
            *paper = Paper::ALL[i];
        }
        let sides = [v(t!("print.landscape"), t!("print.landscape_tip")), v(t!("print.portrait"), t!("print.portrait_tip"))];
        if let Some(i) = f.list(&t!("print.orientation"), &sides, usize::from(!*landscape), "print:orientation") {
            *landscape = i == 0;
        }
        if let Some(colours) = colours {
            let looks = [v(t!("print.colours"), t!("print.colours_tip")), v(t!("print.mono"), t!("print.mono_tip"))];
            if let Some(i) = f.list(&t!("print.look"), &looks, usize::from(!*colours), "print:look") {
                *colours = i == 0;
            }
        }
        if let Printed::List(c) = &mut self.printed {
            let (clicked, rect) = f.row(&t!("print.per_group"), false, |ui| {
                let tick = if c.per_group { crate::kit::widgets::Tick::Yes } else { crate::kit::widgets::Tick::No };
                crate::kit::widgets::tick(ui, tick).tip(t!("print.per_group_tip")).clicked()
            });
            crate::kit::handles::publish(|| "print:per_group".to_owned(), rect);
            if clicked {
                c.per_group = !c.per_group;
            }
        }
    }
}

/// The printer's and the export's icons, laid from the right in a title bar: each asks
/// `action` with its output (its box first). `tips`, the printer's and the export's;
/// `handles`, their handles' prefix (`<handles>:print`, `<handles>:pdf`).
pub fn buttons(ui: &mut egui::Ui, tips: [String; 2], handles: &str, action: impl Fn(Output) -> Action, actions: &mut Vec<Action>) {
    let [print_tip, pdf_tip] = tips;
    if button(ui, crate::kit::icons::PRINT, &format!("{print_tip}…"), format!("{handles}:print")).clicked() {
        actions.push(action(Output::Print));
    }
    if button(ui, crate::kit::icons::EXPORT, &format!("{pdf_tip}…"), format!("{handles}:pdf")).clicked() {
        actions.push(action(Output::Pdf));
    }
}

/// An icon of a title bar's.
pub fn button(ui: &mut egui::Ui, icon: egui::ImageSource<'static>, tip: &str, handle: String) -> egui::Response {
    let r = crate::kit::widgets::IconButton::new(icon, 18.0, 14.0).show(ui).tip(tip);
    crate::kit::handles::publish(|| handle, r.rect);
    r
}
