//! The box before a cutting diagram is printed or written as a PDF
//! (docs/io/printing.md#cutting-diagrams): the paper, its orientation, colours or black and
//! white. An action box (decision 0067): the choice kept as the last run's in the preferences,
//! and in its presets ([`Choice`]).

use serde::{Deserialize, Serialize};
use skraft_i18n::t;

use crate::docs::DocId;
use crate::kit::paper::Paper;
use crate::kit::widgets::{ActionBox, BoxAnswer, BoxPart, FormValue, PresetMenu, form};
use crate::presets::{Preset, PresetEvent};

/// The paper and how the diagram is drawn on it.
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
        let paper = if crate::presets::imperial(units) { Paper::Letter } else { Paper::A4 };
        Choice { paper, ..Choice::default() }
    }
}

/// Printed, or written as a PDF.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output {
    Print,
    Pdf,
}

/// The box open on a document's diagram.
pub struct Dialog {
    pub doc: DocId,
    pub output: Output,
    pub choice: Choice,
    /// What is printed (« Calepinage · CP Bouleau / 18 »).
    subject: String,
    menu: PresetMenu,
}

/// What the user did in the box this frame.
pub enum Answer {
    Open,
    Cancel,
    Run(Choice),
    /// The presets' menu decided this, on the box's choice.
    Preset(PresetEvent, Choice),
}

impl Dialog {
    pub fn new(doc: DocId, output: Output, choice: Choice, subject: String) -> Dialog {
        Dialog { doc, output, choice, subject, menu: PresetMenu::default() }
    }

    /// Draws the box; `names`, the named presets.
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
            return Answer::Preset(event, self.choice);
        }
        match answer {
            BoxAnswer::Open | BoxAnswer::Side => Answer::Open,
            BoxAnswer::Cancel => Answer::Cancel,
            BoxAnswer::Run => Answer::Run(self.choice),
        }
    }

    /// The paper, its orientation, the colours.
    fn body(&mut self, f: &mut crate::kit::widgets::Form) {
        let v = |label: String, help: String| FormValue { label, help, enabled: true };
        let c = &mut self.choice;
        let papers: Vec<FormValue> = Paper::ALL.iter().map(|p| v(p.name().to_owned(), t!("print.paper_tip"))).collect();
        let at = Paper::ALL.iter().position(|p| *p == c.paper).unwrap_or(0);
        if let Some(i) = f.list(&t!("print.paper"), &papers, at, "print:paper") {
            c.paper = Paper::ALL[i];
        }
        let sides = [v(t!("print.landscape"), t!("print.landscape_tip")), v(t!("print.portrait"), t!("print.portrait_tip"))];
        if let Some(i) = f.list(&t!("print.orientation"), &sides, usize::from(!c.landscape), "print:orientation") {
            c.landscape = i == 0;
        }
        let looks = [v(t!("print.colours"), t!("print.colours_tip")), v(t!("print.mono"), t!("print.mono_tip"))];
        if let Some(i) = f.list(&t!("print.look"), &looks, usize::from(!c.colours), "print:look") {
            c.colours = i == 0;
        }
    }
}
