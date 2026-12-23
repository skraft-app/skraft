//! The box of the flat files' layers (docs/io/flat-export.md#the-layers,
//! docs/decisions/0095-flat-files-laid-out-line-by-line.md): the unit, a DXF's depths in Z, and a
//! row for each kind of line — written or not, its layer's name, its stroke, its fill.
//! An action box (decision 0067), its last ones and its presets apart for each format.

use serde::{Deserialize, Serialize};
use skraft_i18n::t;
use skraft_model::cutting::PartShapes;
use skraft_model::kernel::flat_file::{DEPTH, DIAMETER, FlatFormat, FlatLayout, LineStyle, Rgb};
use skraft_model::{LengthUnit, Units, measure};
use skraft_tools::{Editor, ToolKind};

use crate::docs::DocId;
use crate::kit::handles;
use crate::kit::style::{Tip, caption};
use crate::kit::widgets::color::{CLEAR, optional_color_box};
use crate::kit::widgets::{
    ActionBox, Badge, BoxAnswer, BoxPart, FieldLook, Form, FormField, FormValue, OPTION_HEIGHT, PresetMenu, Reset, Tick, badge_field,
    form_columns, tick,
};
use crate::presets::{Dict, Preset, PresetEvent, Presets};
use crate::workspaces::parts::diagram::flat::FlatSheets;

/// The presets of the files in `format`, its own: only an SVG has fills, only a DXF depths in Z.
pub fn dictionary(format: FlatFormat, units: &Units) -> Dict<'static, FlatLayout> {
    let unit = if units.is_imperial() { LengthUnit::Inch } else { LengthUnit::Millimeter };
    let (name, project_keys): (_, &[&str]) = match format {
        FlatFormat::Dxf => ("flat.dxf", &["format"]),
        FlatFormat::Svg => ("flat.svg", &["format", "depth_to_z"]),
    };
    Dict { name, origin: skraft_tools::flat_layout(format, unit), project_keys }
}

/// Gives `editor` the layouts last used, each format's.
pub fn lay_out(editor: &mut Editor, presets: &Presets) {
    for format in FlatFormat::ALL {
        let layout = presets.last_in(dictionary(format, &editor.document().settings().units));
        editor.set_flat_layout(layout);
    }
}

/// The labels' columns: narrow, for the names to read whole.
const LABELS: f32 = 2.9;
/// A colour's column, its box (points).
const COLOUR_COLUMN: f32 = 49.0;
const COLOUR_BOX: egui::Vec2 = egui::vec2(29.0, 22.0);
/// The check box's column.
const TICK_COLUMN: f32 = 20.0;

/// What the box asks besides, opened on a cutting diagram's sheets
/// (docs/io/flat-export.md#a-diagrams-sheets).
pub struct Sheets {
    pub flat: FlatSheets,
    pub units: Units,
    /// How far an open pocket's tool runs past the part's edge, as typed.
    pub overflow: String,
}

impl Sheets {
    pub fn new(flat: FlatSheets, units: Units, overflow: f64) -> Sheets {
        // At most what lies between two parts: beyond, the tool bites the next one.
        let overflow = units.exact_number(overflow.min(flat.spacing));
        Sheets { flat, units, overflow }
    }

    /// The overflow typed (mm); none when it cannot be.
    pub fn overflow(&self) -> Option<f64> {
        measure::length(&self.overflow, &self.units, 0.0).ok().filter(|x| (0.0..=self.flat.spacing + 1e-6).contains(x))
    }
}

/// The last overflow asked for, kept in the preferences.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SheetsChoice {
    pub overflow: f64,
}

impl Preset for SheetsChoice {
    const DICTIONARY: &'static str = "flat_sheets";

    fn origin(_: &Units) -> Self {
        SheetsChoice::default()
    }
}

/// The box open on a document.
pub struct Dialog {
    pub doc: DocId,
    pub layout: FlatLayout,
    /// None: the tool's.
    pub sheets: Option<Sheets>,
    menu: PresetMenu,
}

/// What the user did in the box this frame.
pub enum Answer {
    Open,
    Cancel,
    Run(FlatLayout),
    /// The presets' menu decided this, on the box's layout.
    Preset(PresetEvent, FlatLayout),
}

impl Dialog {
    pub fn new(doc: DocId, layout: FlatLayout, sheets: Option<Sheets>) -> Dialog {
        Dialog { doc, layout, sheets, menu: PresetMenu::default() }
    }

    /// Draws the box; `names`, the layouts' named presets.
    pub fn show(&mut self, ctx: &egui::Context, names: &[String]) -> Answer {
        let typed = self.sheets.as_ref().is_none_or(|s| s.overflow().is_some());
        let good = typed && rows(&mut self.layout, self.sheets.is_some()).into_iter().all(|r| !r.line.written || name_good(r.line, r.vars));
        let (title, run, subject, guide) = match &self.sheets {
            None => (t!("flat_layers.title"), t!("flat_layers.ok"), tool_name(self.layout.format), "export-flat"),
            Some(s) => (
                t!("flat_layers.sheets_title", format = self.layout.format.extension().to_uppercase()),
                t!("flat_layers.sheets_ok"),
                s.flat.title.clone(),
                "parts",
            ),
        };
        let mut menu = std::mem::take(&mut self.menu);
        let (answer, event) = ActionBox::new("flat_layers", title, run).subject(subject).guide(guide).run_enabled(good).show(
            ctx,
            Some((&mut menu, names)),
            |ui, part| {
                if part == BoxPart::Tab(0) {
                    form_columns(ui, LABELS, |f| self.body(f));
                }
            },
        );
        self.menu = menu;
        if let Some(event) = event {
            return Answer::Preset(event, self.layout.clone());
        }
        match answer {
            BoxAnswer::Open | BoxAnswer::Side => Answer::Open,
            BoxAnswer::Cancel => Answer::Cancel,
            BoxAnswer::Run => Answer::Run(self.layout.clone()),
        }
    }

    fn body(&mut self, f: &mut Form) {
        let v = |label: String, help: String| FormValue { label, help, enabled: true };
        let sheets = self.sheets.is_some();
        let l = &mut self.layout;
        let units = LengthUnit::ALL.map(|u| v(u.name(), String::new()));
        let at = LengthUnit::ALL.iter().position(|u| *u == l.unit).unwrap_or(0);
        if let Some(i) = f.list(&t!("flat_layers.unit"), &units, at, "flat_layers:unit") {
            l.unit = LengthUnit::ALL[i];
        }
        let svg = l.format == FlatFormat::Svg;
        if !svg {
            let depths =
                [v(t!("flat_layers.flat"), t!("flat_layers.flat_tip")), v(t!("flat_layers.depth_to_z"), t!("flat_layers.depth_to_z_tip"))];
            if let Some(i) = f.list(&t!("flat_layers.depths"), &depths, usize::from(l.depth_to_z), "flat_layers:depths") {
                l.depth_to_z = i == 1;
            }
        }
        if let Some(s) = &mut self.sheets
            && s.flat.side != PartShapes::Rectangle
        {
            let bad = s.overflow().is_none();
            let label = t!("tool.export_flat.option.overflow");
            let help = t!("flat_layers.overflow_tip", spacing = s.units.format(s.flat.spacing));
            let field =
                FormField { label: &label, unit: s.units.length.symbol(), lit: false, bad, handle: "flat_layers:overflow", help: &help };
            f.number(egui::Id::unique("flat_layers.overflow"), &mut s.overflow, field);
        }
        f.section(&t!("flat_layers.lines"));
        f.row("", false, |ui| {
            let name = name_width(ui, svg);
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(TICK_COLUMN);
            heading(ui, name, &t!("flat_layers.name"), egui::Align::Min);
            heading(ui, COLOUR_COLUMN, &t!("flat_layers.stroke"), egui::Align::Center);
            if svg {
                heading(ui, COLOUR_COLUMN, &t!("flat_layers.fill"), egui::Align::Center);
            }
        });
        for row in rows(l, sheets) {
            let label = row.label.clone();
            f.row(&label, false, |ui| line(ui, row, svg));
        }
        f.note(t!("flat_layers.variables"));
        if self.sheets.as_ref().is_some_and(|s| s.flat.side == PartShapes::Rectangle) {
            f.note(t!("flat_layers.rectangles_note"));
        }
        if !svg {
            f.note(t!("flat_layers.dxf_note"));
        }
    }
}

/// The name of the tool writing `format`.
fn tool_name(format: FlatFormat) -> String {
    match format {
        FlatFormat::Dxf => ToolKind::ExportDxf.label(),
        FlatFormat::Svg => ToolKind::ExportSvg.label(),
    }
}

/// A row of the table: a kind of line, and what its layer's name may tell.
struct Row<'a> {
    id: &'static str,
    label: String,
    tip: String,
    line: &'a mut LineStyle,
    vars: &'static [&'static str],
    /// Neither a text, its stroke's colour its letters', nor a line has a fill.
    filled: bool,
}

/// The table's rows, the cutting diagram's own with `sheets`.
fn rows(l: &mut FlatLayout, sheets: bool) -> Vec<Row<'_>> {
    let row = |id, label, tip, line, vars| Row { id, label, tip, line, vars, filled: true };
    let mut rows = vec![
        row("outline", t!("flat_layers.line.outline"), t!("flat_layers.line.outline_tip"), &mut l.outline, &[]),
        row("through", t!("flat_layers.line.through"), t!("flat_layers.line.through_tip"), &mut l.through, &[]),
        row(
            "through_bore",
            t!("flat_layers.line.through_bore"),
            t!("flat_layers.line.through_bore_tip"),
            &mut l.through_bore,
            &[DIAMETER, DEPTH],
        ),
        row("bore", t!("flat_layers.line.bore"), t!("flat_layers.line.bore_tip"), &mut l.bore, &[DIAMETER, DEPTH]),
        row("pocket", t!("flat_layers.line.pocket"), t!("flat_layers.line.pocket_tip"), &mut l.pocket, &[DEPTH]),
        row("shaped", t!("flat_layers.line.shaped"), t!("flat_layers.line.shaped_tip"), &mut l.shaped, &[]),
        Row { filled: false, ..row("text", t!("flat_layers.line.text"), t!("flat_layers.line.text_tip"), &mut l.text, &[]) },
    ];
    if sheets {
        rows.insert(0, row("sheet", t!("flat_layers.line.sheet"), t!("flat_layers.line.sheet_tip"), &mut l.sheet, &[]));
        rows.push(row("offcut", t!("flat_layers.line.offcut"), t!("flat_layers.line.offcut_tip"), &mut l.offcut, &[]));
        rows.push(Row { filled: false, ..row("cut", t!("flat_layers.line.cut"), t!("flat_layers.line.cut_tip"), &mut l.cut, &[]) });
    }
    rows
}

/// What the colours leave to the names.
fn name_width(ui: &egui::Ui, svg: bool) -> f32 {
    ui.available_width() - TICK_COLUMN - COLOUR_COLUMN * if svg { 2.0 } else { 1.0 }
}

fn heading(ui: &mut egui::Ui, width: f32, text: &str, align: egui::Align) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, OPTION_HEIGHT), egui::Sense::hover());
    let layout = egui::Layout::left_to_right(egui::Align::Center).with_main_align(align).with_main_justify(true);
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect).layout(layout), |ui| ui.label(caption(text)));
}

fn line(ui: &mut egui::Ui, row: Row, svg: bool) {
    let Row { id, tip, line, vars, filled, .. } = row;
    let name = name_width(ui, svg);
    ui.spacing_mut().item_spacing.x = 0.0;
    ui.allocate_ui(egui::vec2(TICK_COLUMN, OPTION_HEIGHT), |ui| {
        ui.set_min_width(TICK_COLUMN);
        let r = tick(ui, if line.written { Tick::Yes } else { Tick::No }).tip(tip);
        handles::publish(|| format!("flat_layers:{id}:written"), r.rect);
        if r.clicked() {
            line.written = !line.written;
        }
    });
    let written = line.written;
    ui.add_enabled_ui(written, |ui| {
        let bad = written && !name_good(line, vars);
        let why = t!("flat_layers.bad_name");
        let look = FieldLook {
            hint: None,
            tip: bad.then_some(why.as_str()),
            width: name,
            align: egui::Align2::LEFT_CENTER,
            lit: false,
            bad,
            addon: None,
            unit: "",
            handle: Some(format!("flat_layers:{id}:name")),
            reset: Reset::None,
        };
        badge_field(ui, egui::Id::unique(("flat_layers", id)), &mut line.name, &badges(vars), look);
        colour(ui, id, "stroke", &mut line.stroke, written);
        if svg && filled {
            colour(ui, id, "fill", &mut line.fill, written);
        }
    });
}

fn colour(ui: &mut egui::Ui, id: &str, which: &str, color: &mut Option<Rgb>, enabled: bool) {
    ui.add_space(COLOUR_COLUMN - COLOUR_BOX.x - CLEAR);
    if let Some(picked) = optional_color_box(ui, &format!("flat_layers:{id}:{which}"), *color, COLOUR_BOX, enabled) {
        *color = picked;
    }
}

/// The variables' badges, those of `vars` offered.
fn badges(vars: &[&str]) -> [Badge; 2] {
    [(DIAMETER, t!("flat_layers.var_diameter")), (DEPTH, t!("flat_layers.var_depth"))].map(|(key, label)| Badge {
        key,
        label,
        offered: vars.contains(&key),
    })
}

/// Can the layer be so named: a name, no variable but `vars`.
fn name_good(line: &LineStyle, vars: &[&str]) -> bool {
    let bare = vars.iter().fold(line.name.clone(), |name, v| name.replace(v, "0"));
    !bare.trim().is_empty() && !bare.contains(['{', '}'])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_tells_only_what_its_line_has() {
        let line = |name: &str| LineStyle { written: true, name: name.into(), stroke: None, fill: None };
        assert!(name_good(&line("POCHE_{depth}"), &[DEPTH]) && name_good(&line("CNC"), &[]));
        for bad in ["", "  ", "A_{diameter}", "A_{", "A}"] {
            assert!(!name_good(&line(bad), &[DEPTH]), "{bad}");
        }
    }
}
