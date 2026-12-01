//! The export box (docs/io/export.md, docs/decisions/0059-exporters-step-exact-skp-meshed.md):
//! the format — STEP; SKP with its release; STL or 3MF for a printer — and, for the meshed ones,
//! how fine curved faces are cut; what goes out — the whole model or the selection —, and how
//! many parts that makes; « Exporter » then asks where to save the file. An action box
//! (decision 0067): the format and its options are kept as the last run's in the preferences, and
//! in its presets ([`Choice`]).

use serde::{Deserialize, Serialize};
use skraft_i18n::{t, tp};
use skraft_model::ExportFormat;
use skraft_model::kernel::{Facets, SkpRelease};

use crate::docs::DocId;
use crate::kit::widgets::{ActionBox, BoxAnswer, BoxPart, FormValue, PresetMenu, form_list};
use crate::presets::{Preset, PresetEvent};

/// A format of the box, in its list's order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    Step,
    Skp,
    Stl,
    ThreeMf,
}

const KINDS: [Kind; 4] = [Kind::Step, Kind::Skp, Kind::Stl, Kind::ThreeMf];

/// The format and its options: the last run's, the next box opens on them; a preset's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Choice {
    pub kind: Kind,
    pub release: SkpRelease,
    pub facets: Facets,
}

impl Preset for Choice {
    const DICTIONARY: &'static str = "export";

    /// STEP, exact (decision 0059).
    fn origin(_units: &skraft_model::Units) -> Self {
        Choice::default()
    }
}

impl Choice {
    pub fn format(self) -> ExportFormat {
        let facets = self.facets;
        match self.kind {
            Kind::Step => ExportFormat::Step,
            Kind::Skp => ExportFormat::Skp { release: self.release, facets },
            Kind::Stl => ExportFormat::Stl { facets },
            Kind::ThreeMf => ExportFormat::ThreeMf { facets },
        }
    }
}

/// The box open on a document, the parts each content would write counted when it opened.
pub struct Dialog {
    pub doc: DocId,
    pub choice: Choice,
    /// The selection rather than the whole model.
    pub selection: bool,
    /// The parts the whole model writes; none: no visible solid.
    model: Option<usize>,
    /// The parts the selection writes; none: nothing selected, or no solid in it.
    selected: Option<usize>,
    menu: PresetMenu,
}

/// What the user did in the box this frame.
pub enum Answer {
    Open,
    Cancel,
    /// Export, the selection or the whole model, as the choice says.
    Export {
        selection: bool,
        choice: Choice,
    },
    /// The presets' menu decided this, on the box's choice.
    Preset(PresetEvent, Choice),
}

impl Dialog {
    /// The box for `doc` on the last `choice`, the parts of each content counted: the selection
    /// chosen when it holds something.
    pub fn new(doc: DocId, choice: Choice, model: Option<usize>, selected: Option<usize>) -> Dialog {
        Dialog { doc, choice, selection: selected.is_some(), model, selected, menu: PresetMenu::default() }
    }

    fn parts(&self) -> Option<usize> {
        if self.selection { self.selected } else { self.model }
    }

    /// Draws the box; `names`, the export's named presets.
    pub fn show(&mut self, ctx: &egui::Context, names: &[String]) -> Answer {
        let parts = self.parts();
        let mut menu = std::mem::take(&mut self.menu);
        let (answer, event) = ActionBox::new("export", t!("export.title"), t!("export.export"))
            .width(380.0)
            .guide("files")
            .run_enabled(parts.is_some())
            .show(ctx, Some((&mut menu, names)), |ui, part| {
                if part == BoxPart::Tab(0) {
                    self.body(ui);
                }
            });
        self.menu = menu;
        if let Some(event) = event {
            return Answer::Preset(event, self.choice);
        }
        match answer {
            BoxAnswer::Open | BoxAnswer::Side => Answer::Open,
            BoxAnswer::Cancel => Answer::Cancel,
            BoxAnswer::Run => Answer::Export { selection: self.selection, choice: self.choice },
        }
    }

    /// The format, its options, the content, and the parts that makes.
    fn body(&mut self, ui: &mut egui::Ui) {
        let v = |label: String, help: String, enabled: bool| FormValue { label, help, enabled };
        let c = &mut self.choice;
        let formats = [
            v(t!("export.step"), t!("export.step_tip"), true),
            v(t!("export.skp"), t!("export.skp_tip"), true),
            v(t!("export.stl"), t!("export.stl_tip"), true),
            v(t!("export.3mf"), t!("export.3mf_tip"), true),
        ];
        let at = KINDS.iter().position(|k| *k == c.kind).unwrap_or(0);
        if let Some(i) = form_list(ui, egui::Id::unique("export.format"), &t!("export.format"), &formats, at) {
            c.kind = KINDS[i];
        }
        if c.kind == Kind::Skp {
            ui.add_space(4.0);
            const RELEASES: [SkpRelease; 2] = [SkpRelease::R2017, SkpRelease::R2026];
            let releases = [v(t!("export.r2017"), t!("export.r2017_tip"), true), v(t!("export.r2026"), t!("export.r2026_tip"), true)];
            let at = RELEASES.iter().position(|r| *r == c.release).unwrap_or(0);
            if let Some(i) = form_list(ui, egui::Id::unique("export.release"), &t!("export.release"), &releases, at) {
                c.release = RELEASES[i];
            }
        }
        if c.kind != Kind::Step {
            ui.add_space(4.0);
            const FACETS: [Facets; 3] = [Facets::Coarse, Facets::Normal, Facets::Fine];
            let facets = [t!("export.coarse"), t!("export.normal"), t!("export.fine")].map(|l| v(l, t!("export.facets_tip"), true));
            let at = FACETS.iter().position(|f| *f == c.facets).unwrap_or(1);
            if let Some(i) = form_list(ui, egui::Id::unique("export.facets"), &t!("export.facets"), &facets, at) {
                c.facets = FACETS[i];
            }
        }
        ui.add_space(4.0);
        let selection_tip = if self.selected.is_some() { t!("export.selection_tip") } else { t!("export.selection_none") };
        let contents = [
            v(t!("export.model"), t!("export.model_tip"), self.model.is_some()),
            v(t!("export.selection"), selection_tip, self.selected.is_some()),
        ];
        if let Some(i) = form_list(ui, egui::Id::unique("export.content"), &t!("export.content"), &contents, usize::from(self.selection)) {
            self.selection = i == 1;
        }
        ui.add_space(6.0);
        let summary = match self.parts() {
            Some(count) => tp!("export.parts", count),
            None => t!("export.nothing"),
        };
        // One line high: a right-to-left layout alone would take all the height left.
        let line = egui::vec2(ui.available_width(), ui.text_style_height(&egui::TextStyle::Small));
        ui.allocate_ui_with_layout(line, egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(crate::kit::style::caption(summary))
        });
    }
}
