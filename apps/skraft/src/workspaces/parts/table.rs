//! The parts list, the stage of the « Liste des pièces » workspace (docs/ui/parts-list.md): one
//! row per part made and component bought placed in the model, its material, its dimensions (its
//! final B-rep's box along its red, green and blue axes) and how many are placed; grouped by
//! material and standard dimension (docs/decisions/0064-material-standards-and-parts-list-groups.md),
//! as OpenCutList's cut list: a summary of the groups, then each group its own block — its
//! category's band, its title and total, off standard its flag and « Ajouter », its columns its
//! category's, the cutting dimensions when it has allowances —, hidden or not; sorted within
//! each block by a column's header; a row chosen selects its occurrences in the view, one
//! selected in the view lights its row.

use egui::{Align, Layout, Sense, vec2};
use egui_extras::{Column as TableColumn, TableBuilder};
use skraft_i18n::{t, tp};
use skraft_model::{EntityPath, FastSet, Fit, Operation, Settings, Spec, StdDim, TypeSpec, Units};
use skraft_tools::Editor;

use crate::commands::Action;
use crate::kit::paper::Mark;
use crate::kit::style::{Tip, bold};
use crate::workspaces::common::parts_table::{Column, columns, group_title, made_marks, spans, swatch, title};

use skraft_model::cutlist::{BentRow, Category, Group, GroupKind, PartsOptions, Row, RowKey, Total, dim_key, part_of, rows, whole};

mod moved;
pub(crate) mod print;

/// The summary's key in the groups hidden: hidden, its title alone.
fn summary_key() -> egui::Id {
    egui::Id::unique("parts_list_summary")
}

/// A group's key among its document's groups: what it gathers.
fn group_key(g: &Group) -> egui::Id {
    egui::Id::unique("parts_list_group").with(format!("{:?}", g.kind))
}

/// A category's band, OpenCutList's colours of its material types.
fn band(category: Category) -> egui::Color32 {
    match category {
        Category::Solid => egui::Color32::from_rgb(0x4c, 0xaf, 0x50),
        Category::Sheet => egui::Color32::from_rgb(0xed, 0xa2, 0x00),
        Category::Profile => egui::Color32::from_rgb(0xf5, 0x59, 0xac),
        Category::Bought => egui::Color32::from_rgb(0x55, 0x55, 0x55),
        Category::Generic => egui::Color32::from_rgb(0x7f, 0x7f, 0x7f),
    }
}

/// A total in the document's system, its number and its unit apart (the summary's cell and its
/// column's header): m², m³, m — ft², ft³, ft in inches or feet.
pub(super) fn total_value(total: Total, units: &Units) -> (String, String) {
    let (unit, mm) = if units.is_imperial() { ("ft", 304.8) } else { ("m", 1000.0) };
    // A volume in m³ is small: three decimals.
    let (value, power, decimals) = match total {
        Total::Area(a) => (a / (mm * mm), "²", 2),
        Total::Volume(v) => (v / (mm * mm * mm), "³", 3),
        Total::Length(l) => (l / mm, "", 2),
    };
    (skraft_i18n::number(&format!("{value:.decimals$}")), format!("{unit}{power}"))
}

/// A total's kind, its summary column: 0 area, 1 volume, 2 length.
fn total_kind(total: Total) -> usize {
    match total {
        Total::Area(_) => 0,
        Total::Volume(_) => 1,
        Total::Length(_) => 2,
    }
}

/// A document's groups as built: at a revision, a strategy, a selection ([`selection_key`]) and
/// a filter.
struct Built {
    revision: u64,
    /// The scene's, its shapes' displays arriving.
    generation: u64,
    options: PartsOptions,
    selected: u64,
    filter: Filter,
    groups: Vec<Group>,
}

/// What the list keeps of the model's parts, beside the selection
/// (docs/decisions/0082-parts-list-filter.md): for the session, never in the file. The text
/// typed now; edges, badges and attributes join it with their features.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// The words a part's name or its material's must each hold (case and accents ignored).
    pub text: String,
}

impl Filter {
    /// Does it leave anything out?
    pub fn is_active(&self) -> bool {
        !self.text.trim().is_empty()
    }

    /// Does it keep `row`?
    fn keeps(&self, row: &Row) -> bool {
        let names = std::iter::once(row.name.as_str()).chain(row.material_name.as_deref());
        skraft_tools::search::Matcher::new(&self.text).words(names)
    }
}

/// The parts checked in the list (docs/ui/parts-list.md#checked-parts), OpenCutList's selection
/// of parts: in one group at a time, for the session; unchecked when the selection or the search
/// changes, a part gone from its group dropped.
#[derive(Default)]
struct Checked {
    group: Option<egui::Id>,
    rows: Vec<RowKey>,
    /// A row checked hovered, this frame and the last: every row checked lit with it.
    hot: bool,
    lit: bool,
}

impl Checked {
    fn has(&self, group: egui::Id, row: RowKey) -> bool {
        self.group == Some(group) && self.rows.contains(&row)
    }

    /// How many rows of `group` are checked.
    fn count(&self, group: egui::Id) -> usize {
        if self.group == Some(group) { self.rows.len() } else { 0 }
    }

    /// Checks `row` of `g`, or unchecks it; another group's rows unchecked first.
    fn toggle(&mut self, g: &Group, row: RowKey) {
        let key = group_key(g);
        if self.group != Some(key) {
            self.rows.clear();
            self.group = Some(key);
        }
        if self.rows.contains(&row) {
            self.rows.retain(|r| *r != row);
        } else {
            self.rows.push(row);
        }
        if self.rows.is_empty() {
            self.group = None;
        }
    }

    /// Checks every row of `g`, or unchecks them when some are (OpenCutList's).
    fn toggle_group(&mut self, g: &Group) {
        let key = group_key(g);
        if self.count(key) == 0 {
            self.group = Some(key);
            self.rows = g.rows.iter().map(Row::key).collect();
        } else {
            *self = Checked::default();
        }
    }

    /// Keeps the rows still in their group among `groups`.
    fn prune(&mut self, groups: &[Group]) {
        match self.group.and_then(|k| groups.iter().find(|g| group_key(g) == k)) {
            Some(g) => self.rows.retain(|r| g.rows.iter().any(|x| x.key() == *r)),
            None => self.rows.clear(),
        }
        if self.rows.is_empty() {
            self.group = None;
        }
    }
}

/// A document's parts list as shown: its groups hidden,
/// the block to scroll to, and its groups kept for the history's revision (built again while a
/// shape is not known yet: the kernel is computing it).
#[derive(Default)]
pub struct PartsListState {
    /// The user's defaults (« Mes valeurs par défaut » of the options' box), for a document
    /// without options of its own: given by the app each frame.
    pub defaults: PartsOptions,
    hidden: FastSet<egui::Id>,
    scroll_to: Option<egui::Id>,
    /// The block last scrolled to and when (`egui`'s time): lit a moment, to be found at once.
    flash: Option<(egui::Id, f64)>,
    /// The groups built, and whether they are the selection's only.
    groups: Option<Built>,
    filtered: bool,
    /// The search over the list, for the session (decision 0082).
    pub filter: Filter,
    checked: Checked,
    /// The rows changing place as their part is turned.
    moved: moved::Moved,
    /// The group whose cutting diagram slides over the list, and the solutions computed
    /// (docs/decisions/0066-cutting-plans-in-the-parts-list.md).
    slide: Option<egui::Id>,
    /// The group whose diagram is drawn while it slides out, back to the list.
    shown: Option<egui::Id>,
    /// The diagram to show once the list is drawn again: the group of this material at this
    /// dimension, its box just run.
    asked: Option<(skraft_model::Id, skraft_model::StdDim)>,
    solutions: super::diagram::Solutions,
}

impl PartsListState {
    /// Shows the diagram of the group of `material` at `dim` (its box run): it slides in, or is
    /// computed again in place.
    pub fn show_diagram(&mut self, material: skraft_model::Id, dim: skraft_model::StdDim) {
        self.asked = Some((material, dim));
    }

    /// The group of `material` at `dim`, among the list's.
    fn group_of(&mut self, editor: &Editor, material: skraft_model::Id, dim: skraft_model::StdDim) -> Option<egui::Id> {
        let same = |g: &&Group| matches!(&g.kind, GroupKind::Material { material: m, dim: d, .. } if *m == material && dim_key(*d) == dim_key(dim));
        self.groups(editor).iter().find(same).map(group_key)
    }

    /// The options the list follows: the document's, else the user's defaults.
    pub fn options(&self, doc: &skraft_model::Document) -> PartsOptions {
        doc.parts_options().unwrap_or(&self.defaults).clone()
    }

    /// Every part and component bought of the model, in the list's order, whatever it shows.
    pub fn order(&self, editor: &Editor) -> Vec<skraft_model::Id> {
        let doc = editor.document();
        let whole = whole(doc, rows(doc, |shape| editor.scene().box_of(shape)), &self.options(doc));
        let mut out: Vec<skraft_model::Id> = Vec::new();
        for r in whole.iter().flat_map(|g| &g.rows) {
            // Its two hands: one part.
            if !out.contains(&r.component) {
                out.push(r.component);
            }
        }
        out
    }

    fn groups(&mut self, editor: &Editor) -> &[Group] {
        let revision = editor.history().revision();
        let generation = editor.scene().generation();
        let selected = selection_key(editor);
        let options = self.options(editor.document());
        let fresh = self.groups.as_ref().is_some_and(|b| {
            b.revision == revision
                && b.options == options
                && b.selected == selected
                && b.filter == self.filter
                && b.groups.iter().flat_map(|g| &g.rows).all(|r| r.dims.is_some() && (!r.pending || b.generation == generation))
        });
        if !fresh {
            let scene = editor.scene();
            let doc = editor.document();
            let all = rows(doc, |shape| scene.box_of(shape));
            // The whole model's groups, in the strategy's order, numbered (decision 0081).
            let whole = whole(doc, all.clone(), &options);
            // The selection's parts only, as OpenCutList's list of a selection: each row its
            // occurrences selected; a selection holding none, the whole model.
            let chosen: Vec<Row> = all
                .iter()
                .filter_map(|r| {
                    let paths: Vec<EntityPath> = r.paths.iter().filter(|p| selected_path(editor, p)).cloned().collect();
                    (!paths.is_empty()).then(|| Row { paths, ..r.clone() })
                })
                .collect();
            self.filtered = !chosen.is_empty();
            let groups = if self.filtered || self.filter.is_active() {
                // What the selection and the search leave, each part its whole model's number
                // (decision 0082).
                let kept = if self.filtered { chosen } else { all };
                let kept: Vec<Row> = kept.into_iter().filter(|r| self.filter.keeps(r)).collect();
                part_of(doc, kept, &options, &whole)
            } else {
                whole
            };
            // Another selection or search unchecks every part, as OpenCutList's « Générer ».
            if self.groups.as_ref().is_some_and(|b| b.selected != selected || b.filter != self.filter) {
                self.checked = Checked::default();
            } else {
                self.checked.prune(&groups);
            }
            self.groups = Some(Built { revision, generation, options, selected, filter: self.filter.clone(), groups });
        }
        self.groups.as_ref().map_or(&[], |b| &b.groups)
    }
}

/// Is the occurrence `p` (from the root) selected: picked at any depth, itself or a module
/// above it, or under an occurrence selected in the context edited?
fn selected_path(editor: &Editor, p: &EntityPath) -> bool {
    let context = editor.context();
    let (selection, deep) = (editor.selection(), editor.deep_selection());
    // The occurrence of the context's module a part is placed under: the next one of its
    // chain after the context's.
    let under = p.occurrences.starts_with(context).then(|| p.occurrences.get(context.len()).copied().unwrap_or(p.entity));
    deep.iter().any(|d| leads_to(d, p)) || under.is_some_and(|id| selection.contains(&id))
}

/// Does the path `d` lead to `p`: `p` itself, or a module above it (a level of its path
/// picked in the tree drop-up)?
fn leads_to(d: &EntityPath, p: &EntityPath) -> bool {
    let chain = |e: &EntityPath| e.chain().collect::<Vec<_>>();
    chain(p).starts_with(&chain(d))
}

/// What the list's filter depends on: the context, the selection in it and at any depth.
fn selection_key(editor: &Editor) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    editor.context().hash(&mut h);
    editor.selection().hash(&mut h);
    for d in editor.deep_selection() {
        d.occurrences.hash(&mut h);
        d.entity.hash(&mut h);
    }
    h.finish()
}

const ROW_HEIGHT: f32 = 22.0;
/// A table's header row: a little taller than its rows.
const HEADER_HEIGHT: f32 = 28.0;
/// The room between two blocks (points).
const GAP: f32 = 10.0;
const QUANTITY_WIDTH: f32 = 56.0;
/// The « N° » column: a letter or two.
const NUMBER_WIDTH: f32 = 40.0;
/// The side of a summary row's type mark, its icon's square (points).
const KIND_SIDE: f32 = 20.0;
/// A group's type's icon's side (points), in the summary and in its block's title.
const KIND_ICON: f32 = 16.0;
/// The summary's type column's width (points): its mark's, no header text widening it.
const TYPE_WIDTH: f32 = KIND_SIDE + 4.0;
const NAME_WIDTH: f32 = 120.0;
/// The room of a summary row's mini-tools: to its block, its material's box, its eye.
const MINI_TOOLS: f32 = 3.0 * MINI_SIDE + 2.0 * MINI_GAP + 8.0;
/// The room between a number and its column's right border (points).
const CELL_PAD: f32 = 4.0;
/// The room of a mark before a number, the space after it included (points).
const MARK_ROOM: f32 = 16.0;
/// The room in a cell around its contents (`egui_extras`' cell margin): across only, the rows
/// as high as asked, the borders on their edges ([`grid`]); on the table's outer edges too, the
/// block's body having none, so that a row's hover and selection fills reach its frame.
const CELL_MARGIN: egui::Margin = egui::Margin::symmetric(4, 0);

/// A row's mini-tools' side and the room between them (points): close together, as
/// OpenCutList's.
const MINI_SIDE: f32 = 16.0;
const MINI_GAP: f32 = 2.0;

/// A mini-tool's look: a summary row's (`Some`, lit while its row is hovered), else plain.
fn mini_look(row: Option<bool>) -> crate::kit::widgets::Look {
    match row {
        Some(hot) => crate::kit::widgets::Look::Mini { hot },
        None => crate::kit::widgets::Look::Plain,
    }
}

/// The eye that hides a group or shows it again, published as `handle`; a row's mini-tool
/// when `row` is given ([`mini_look`]).
fn eye(ui: &mut egui::Ui, key: egui::Id, hidden: &mut FastSet<egui::Id>, handle: String, row: Option<bool>) {
    let shown = !hidden.contains(&key);
    let (icon, tip) = if shown {
        (crate::kit::icons::EYE, t!("parts_list.group.hide_tip"))
    } else {
        (crate::kit::icons::EYE_OFF, t!("parts_list.group.show_tip"))
    };
    let side = if row.is_some() { MINI_SIDE } else { 18.0 };
    let r = crate::kit::widgets::IconButton::new(icon, side, 14.0).look(mini_look(row)).show(ui).tip(tip);
    crate::kit::handles::publish(|| handle, r.rect);
    if r.clicked() {
        if shown {
            hidden.insert(key);
        } else {
            hidden.remove(&key);
        }
    }
}

/// The pencil that opens the box of a group's material, published as `handle`; none for a
/// group without one (docs/decisions/0069-resource-editors-in-modal-boxes.md). A row's
/// mini-tool when `row` is given ([`mini_look`]).
pub(crate) fn edit(ui: &mut egui::Ui, g: &Group, handle: String, row: Option<bool>, actions: &mut Vec<Action>) {
    let GroupKind::Material { material, name, .. } = &g.kind else { return };
    let side = if row.is_some() { MINI_SIDE } else { 18.0 };
    let r = crate::kit::widgets::IconButton::new(crate::kit::icons::EDIT, side, 14.0)
        .look(mini_look(row))
        .show(ui)
        .tip(format!("{}…", t!("parts_list.group.edit_tip", material = name)));
    crate::kit::handles::publish(|| handle, r.rect);
    if r.clicked() {
        actions.push(Action::EditMaterial(*material));
    }
}

/// What limits a group laid out to some of its parts, and how many.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Limit {
    None,
    /// Those the list shows, a selection or a search leaving others out.
    Shown(usize),
    /// Those checked (decision 0083).
    Checked(usize),
}

impl Limit {
    /// `n` parts checked, none: no limit.
    pub fn checked(n: usize) -> Limit {
        if n > 0 { Limit::Checked(n) } else { Limit::None }
    }
}

impl PartsListState {
    /// Whether a group's diagram is open over the list (decision 0068): the one whose box was just
    /// run, else the one open. Its group is drawn until it has slid out ([`Self::diagram_closed`]).
    pub fn diagram_open(&mut self, editor: &Editor) -> bool {
        if let Some((material, dim)) = self.asked.take()
            && let Some(key) = self.group_of(editor, material, dim)
        {
            self.slide = Some(key);
        }
        if self.slide.is_some() {
            self.shown = self.slide;
        }
        self.slide.is_some()
    }

    /// The diagram has slid out: the list is drawn alone.
    pub fn diagram_closed(&mut self) {
        self.shown = None;
    }

    /// The group whose diagram is drawn, its parts checked only when some are (decision 0083);
    /// None when it is gone (its parts changed): back to the list.
    fn shown_group(&mut self, editor: &Editor) -> Option<Group> {
        let key = self.shown?;
        let group = self.groups(editor).iter().find(|g| group_key(g) == key).cloned();
        if group.is_none() {
            (self.slide, self.shown) = (None, None);
        }
        group.map(|mut g| {
            if self.checked.count(key) > 0 {
                g.rows.retain(|r| self.checked.has(key, r.key()));
            }
            g
        })
    }

    /// How many parts of the group of `material` at `dim` are checked: its diagram theirs alone
    /// (decision 0083).
    pub fn checked_in(&mut self, editor: &Editor, material: skraft_model::Id, dim: skraft_model::StdDim) -> usize {
        self.group_of(editor, material, dim).map_or(0, |k| self.checked.count(k))
    }

    /// What of the list may be laid out on a sheet (docs/ui/parts-list.md#laying-out), and which of
    /// them first: the parts checked, those the list shows when it leaves some out, else the whole
    /// model. A group is laid out from its own button.
    pub fn scopes(&mut self, editor: &Editor) -> (Vec<(String, skraft_model::Subject)>, usize) {
        use skraft_model::Subject;
        let groups = self.groups(editor).to_vec();
        let of = |keep: &dyn Fn(&Group, &Row) -> bool| -> Vec<EntityPath> {
            groups.iter().flat_map(|g| g.rows.iter().filter(move |r| keep(g, r))).flat_map(|r| r.paths.clone()).collect()
        };
        let checked = of(&|g, r| self.checked.has(group_key(g), r.key()));
        let shown = of(&|g, _| !self.hidden.contains(&group_key(g)));
        let mut out = vec![(t!("lay_out.all"), Subject::Model)];
        if self.filtered || self.filter.is_active() || groups.iter().any(|g| self.hidden.contains(&group_key(g))) {
            out.push((t!("lay_out.shown", count = shown.len()), Subject::Occurrences(shown)));
        }
        if !checked.is_empty() {
            out.push((t!("lay_out.checked", count = checked.len()), Subject::Occurrences(checked)));
        }
        let first = out.len() - 1;
        (out, first)
    }

    /// What laying out group `of` shows, and what limits it: its parts checked, else those the
    /// list shows when a selection or a search leaves some out, else the group, as a rule.
    pub fn group_scope(&mut self, editor: &Editor, of: skraft_model::PartsGroup) -> (skraft_model::Subject, Limit) {
        use skraft_model::Subject;
        let Some(g) = self.groups(editor).iter().find(|g| g.kind.group() == of).cloned() else { return (of.into(), Limit::None) };
        let rows: Vec<&Row> = g.rows.iter().filter(|r| self.checked.has(group_key(&g), r.key())).collect();
        let paths = |rows: &[&Row]| rows.iter().flat_map(|r| r.paths.clone()).collect::<Vec<_>>();
        if !rows.is_empty() {
            return (Subject::Occurrences(paths(&rows)), Limit::Checked(rows.len()));
        }
        let whole = Subject::from(of);
        let shown = paths(&g.rows.iter().collect::<Vec<_>>());
        if (self.filtered || self.filter.is_active()) && shown.len() < editor.document().listed_in(&whole).len() {
            return (Subject::Occurrences(shown), Limit::Shown(g.rows.len()));
        }
        (whole, Limit::None)
    }

    /// The tools of the list's title bar, from its right end: its options' (decision 0081), then
    /// the printer's and the export's icons (docs/io/printing.md#the-parts-list).
    pub fn list_tools(&self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let tip = format!("{}…", t!("parts_list.options_tip"));
        if crate::kit::widgets::title_button(ui, crate::kit::icons::SETTINGS, &tip, "parts_list:options".to_owned()).clicked() {
            actions.push(Action::PartsOptions);
        }
        let tip = format!("{}…", t!("parts_list.lay_out_tip"));
        if crate::kit::widgets::title_button(ui, crate::kit::icons::DRAWING, &tip, "parts_list:lay_out".to_owned()).clicked() {
            actions.push(Action::LayOutParts(None));
        }
        let tips = [t!("parts_list.print_tip"), t!("parts_list.pdf_tip")];
        super::dialogs::print::buttons(ui, tips, "parts_list", Action::PrintList, actions);
    }

    /// The list as shown — the selection's parts when it holds some, the summary and the groups
    /// not hidden, in their order — as a PDF of pages `page` large (docs/io/printing.md#the-parts-list).
    pub fn list_pdf(
        &mut self,
        ctx: &egui::Context,
        editor: &Editor,
        document: &str,
        page: egui::Vec2,
        per_group: bool,
    ) -> Result<Vec<u8>, String> {
        let hidden = self.hidden.clone();
        let shown: Vec<Group> = self.groups(editor).iter().filter(|g| !hidden.contains(&group_key(g))).cloned().collect();
        let summary = !hidden.contains(&summary_key());
        print::pdf(ctx, editor, &shown, document, &crate::system::dates::today(), page, per_group, summary)
    }

    /// The diagram shown as a PDF of pages `page` large (docs/io/printing.md#cutting-diagrams):
    /// `Err` while it is computed, or when there is none.
    pub fn diagram_pdf(
        &mut self,
        ctx: &egui::Context,
        editor: &Editor,
        defaults: &skraft_model::cutting::CuttingSettings,
        document: &str,
        page: egui::Vec2,
        colours: bool,
    ) -> Result<Vec<u8>, String> {
        let g = self.shown_group(editor).ok_or_else(|| t!("parts_list.diagram.none"))?;
        let checked = self.shown.map_or(0, |k| self.checked.count(k));
        super::diagram::pdf(ctx, editor, g, &mut self.solutions, defaults, document, page, colours, checked)
    }

    /// The sheets of the diagram shown, for their files: `Err` while it is computed, or when there
    /// is none.
    pub fn flat_sheets(
        &mut self,
        ctx: &egui::Context,
        editor: &Editor,
        defaults: &skraft_model::cutting::CuttingSettings,
    ) -> Result<super::diagram::flat::FlatSheets, String> {
        let g = self.shown_group(editor).ok_or_else(|| t!("parts_list.diagram.none"))?;
        let checked = self.shown.map_or(0, |k| self.checked.count(k));
        super::diagram::flat::sheets(ctx, editor, g, &mut self.solutions, defaults, checked)
    }

    /// The title of the diagram's face (« Calepinage · CP Bouleau / 18 »), and how many parts are
    /// checked when it lays out theirs alone.
    pub fn diagram_title(&mut self, editor: &Editor) -> String {
        let units = &editor.document().settings().units;
        let checked = self.shown.map_or(0, |k| self.checked.count(k));
        self.shown_group(editor).map_or_else(String::new, |g| super::diagram::title(&g, units, checked))
    }

    /// The tools of the diagram's title bar, from its right end; « Fermer » closes it (it then
    /// slides out).
    pub fn diagram_tools(
        &mut self,
        ui: &mut egui::Ui,
        editor: &Editor,
        defaults: &skraft_model::cutting::CuttingSettings,
        actions: &mut Vec<Action>,
    ) {
        if let Some(g) = self.shown_group(editor)
            && super::diagram::tools(ui, editor.document(), &g, defaults, actions)
        {
            self.slide = None;
        }
    }

    /// The diagram of the group shown, under its title bar.
    pub fn diagram(
        &mut self,
        ui: &mut egui::Ui,
        editor: &Editor,
        defaults: &skraft_model::cutting::CuttingSettings,
        actions: &mut Vec<Action>,
    ) {
        let units = editor.document().settings().units.clone();
        // A part hovered in the diagram: its occurrences marked in the view, as a row's.
        let mut hovered = None;
        if let Some(g) = self.shown_group(editor) {
            super::diagram::show(ui, editor, g, &mut self.solutions, &units, defaults, &mut hovered, actions);
        }
        actions.push(Action::HoverParts(hovered.unwrap_or_default()));
    }
}

/// The parts list of the shown document, filling `ui`: the summary of its groups, then a block
/// per group, one narrower than its columns scrolled sideways on its own. With `sideways` (a
/// phone's) or under a finger (docs/ui/touch.md#lists), the whole list as wide as its widest
/// block, scrolled both ways.
pub fn list(ui: &mut egui::Ui, editor: &Editor, state: &mut PartsListState, sideways: bool, actions: &mut Vec<Action>) {
    let units = editor.document().settings().units.clone();
    let mut hidden = std::mem::take(&mut state.hidden);
    let mut scroll_to = state.scroll_to.take();
    let mut flash = state.flash.take();
    // The search over the list, above it, not scrolled (decision 0082).
    crate::kit::search::field(ui, egui::Id::unique("parts_list_search"), "parts_list", &mut state.filter.text, |_, _| {});
    ui.add_space(GAP / 2.0);
    let groups = state.groups(editor).to_vec();
    let (revision, now) = (editor.history().revision(), ui.input(|i| i.time));
    state.moved.look(&groups, revision, editor.busy(), now);
    let asked = actions.len();
    let mut checked = std::mem::take(&mut state.checked);
    checked.lit = std::mem::take(&mut checked.hot);
    let (filtered, searched) = (state.filtered, state.filter.is_active());
    let mut opened = None;
    let mut hovered: Option<Vec<EntityPath>> = None;
    let groups = groups.as_slice();
    let to_turn = all_turned(groups);
    let turning = Turning { all: &to_turn, found: state.moved.found() };
    if groups.is_empty() {
        let empty = if searched { t!("parts_list.search_empty") } else { t!("parts_list.empty") };
        ui.centered_and_justified(|ui| ui.weak(empty));
        state.hidden = hidden;
        state.checked = checked;
        return;
    }
    let dim_width_of = header_width(ui, &units);
    let strong_width = strong_width(ui);
    let dim_width = |g: &Group, c: Column, titled: bool| column_width(&dim_width_of, &strong_width, g, c, titled, &units);
    let spacing = ui.spacing().item_spacing.x;
    let least = |g: &Group| least_width(spacing, g, &dim_width);
    // A phone's, or under a finger (docs/ui/touch.md#lists): the whole list as wide as its
    // widest block, scrolled both ways, the drag of a finger the area's; else each block too
    // wide scrolls on its own.
    let sideways = sideways || crate::kit::touch::finger(ui.ctx());
    let widest = if sideways {
        let (kinds, extra) = summary_columns(editor, groups, &units);
        let summary = summary_least(spacing, &kinds, &extra, &dim_width_of);
        groups.iter().map(&least).fold(summary, f32::max)
    } else {
        0.0
    };
    let area = if sideways { egui::ScrollArea::both() } else { egui::ScrollArea::vertical() };
    let area = area.id_salt("parts_list").auto_shrink(false).scroll_source(crate::kit::touch::scroll(ui.ctx()));
    let inner = crate::kit::style::card_scroll_bar(ui);
    area.show(ui, |ui| {
        // The blocks scrolled sideways keep their bar within them.
        ui.spacing_mut().scroll = inner;
        if sideways {
            ui.set_width(widest.max(ui.available_width()));
        }
        // The selection's parts only, the search's: said first, as OpenCutList's list of a
        // selection.
        if filtered {
            ui.label(crate::kit::style::caption(t!("parts_list.selection_only")));
        }
        if searched {
            ui.label(crate::kit::style::caption(t!("parts_list.search_only")));
        }
        if filtered || searched {
            ui.add_space(GAP / 2.0);
        }
        summary(ui, editor, groups, &units, &dim_width_of, &mut hidden, &mut scroll_to, actions);
        let first = groups.iter().position(|g| !hidden.contains(&group_key(g)));
        for (k, g) in groups.iter().enumerate() {
            ui.add_space(GAP);
            let key = group_key(g);
            let dimmed = hidden.contains(&key);
            let checked_here = checked.count(key);
            // The title's actions apart: both closures cannot hold `actions`.
            let mut added = Vec::new();
            let r = crate::kit::widgets::band_block(
                ui,
                Some(band(g.category)),
                if dimmed { crate::kit::widgets::BlockLook::Dimmed } else { crate::kit::widgets::BlockLook::Plain },
                |ui| block_title(ui, editor, g, k, &units, checked_here, &mut hidden, &mut opened, &mut added),
                |ui| {
                    at_least(ui, ("parts_list_block_scroll", k), least(g), |ui| {
                        block_table(
                            ui,
                            g,
                            "parts_list",
                            Some((k, first == Some(k))),
                            &units,
                            &dim_width,
                            &|r| r.paths.clone(),
                            &mut hovered,
                            Some(&mut checked),
                            &turning,
                            actions,
                        );
                    });
                },
            );
            actions.extend(added);
            crate::kit::handles::publish(|| format!("parts_list_block:{k}"), r.rect);
            if scroll_to == Some(key) {
                r.scroll_to_me(Some(Align::TOP));
                scroll_to = None;
                flash = Some((key, ui.input(|i| i.time)));
            }
            if let Some((lit, since)) = flash
                && lit == key
                && !light_up(ui, r.rect, since)
            {
                flash = None;
            }
        }
        ui.add_space(GAP);
    });
    state.moved.drawn(now, FLASH_HOLD + FLASH_FADE);
    state.moved.ask(groups, &actions[asked..], revision);
    state.hidden = hidden;
    state.checked = checked;
    state.scroll_to = scroll_to;
    state.flash = flash;
    actions.push(Action::HoverParts(hovered.unwrap_or_default()));
    // « Calepinage »: its box first (decision 0067), the diagram once it is run.
    if let Some(key) = opened
        && let Some(GroupKind::Material { material, dim, .. }) = groups.iter().find(|g| group_key(g) == key).map(|g| &g.kind)
    {
        actions.push(Action::OpenCutting(*material, *dim));
    }
}

/// A column's width for its `header`: the widest number at the document's decimals, else the
/// header's text.
fn header_width(ui: &egui::Ui, units: &Units) -> impl Fn(String) -> f32 + use<> {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let painter = ui.painter().clone();
    let width = move |text: String| painter.layout_no_wrap(text, font.clone(), egui::Color32::WHITE).size().x;
    // The widest number at these decimals, rounded; not measured on the rows, at every frame.
    let numbers = width(format!("{}00000,{}", skraft_model::APPROX, "0".repeat(units.decimals.max(1) as usize)));
    move |header: String| numbers.max(width(header)).max(56.0) + 4.0 + CELL_PAD
}

/// A number's width in bold.
fn strong_width(ui: &egui::Ui) -> impl Fn(String) -> f32 + use<> {
    let font = crate::kit::style::semibold(egui::TextStyle::Body.resolve(ui.style()).size);
    let painter = ui.painter().clone();
    move |text: String| painter.layout_no_wrap(text, font.clone(), egui::Color32::WHITE).size().x
}

/// A dimension's column's width in the block of `g`: its header's or its numbers'. A mark goes in
/// the room most numbers leave, the column widened only for one too long for it.
fn column_width(
    width_of: &dyn Fn(String) -> f32,
    strong_width: &dyn Fn(String) -> f32,
    g: &Group,
    c: Column,
    titled: bool,
    units: &Units,
) -> f32 {
    let marked = g.rows.iter().filter(|r| c.own_allowance(r).is_some());
    let needed = marked.map(|r| strong_width(c.cell(g, r, units)) + MARK_ROOM + 4.0 + CELL_PAD);
    needed.fold(width_of(c.header(titled, units)), f32::max)
}

/// The summary's columns after the group's and the quantity: the totals the groups need, each
/// its header with its unit, then the mass and the cost when a group has them.
fn summary_columns(editor: &Editor, groups: &[Group], units: &Units) -> (Vec<(usize, String)>, Vec<String>) {
    // The totals' columns the groups need, each its header with its unit.
    let mut kinds: Vec<(usize, String)> = Vec::new();
    for g in groups {
        if let Some(t) = g.total
            && !kinds.iter().any(|(k, _)| *k == total_kind(t))
        {
            let unit = total_value(t, units).1;
            let header = match t {
                Total::Area(_) => t!("parts_list.summary_column.area", unit = unit),
                Total::Volume(_) => t!("parts_list.summary_column.volume", unit = unit),
                Total::Length(_) => t!("parts_list.summary_column.length", unit = unit),
            };
            kinds.push((total_kind(t), header));
        }
    }
    kinds.sort_by_key(|(k, _)| *k);
    // The mass and the cost, when a group has them; their totals in a last row.
    let has_mass = groups.iter().any(|g| g.mass.is_some());
    let has_cost = groups.iter().any(|g| g.cost.is_some());
    let currency = &editor.document().settings().money.symbol;
    let mut extra: Vec<String> = Vec::new();
    if has_mass {
        extra.push(t!("parts_list.summary_column.mass"));
    }
    if has_cost {
        extra.push(t!("parts_list.summary_column.cost", currency = currency));
    }
    (kinds, extra)
}

/// The summary's least width: its columns', the margins.
fn summary_least(spacing: f32, kinds: &[(usize, String)], extra: &[String], width_of: &dyn Fn(String) -> f32) -> f32 {
    TYPE_WIDTH
        + NAME_WIDTH
        + MINI_TOOLS
        + QUANTITY_WIDTH
        + kinds.iter().map(|(_, h)| h).chain(extra).map(|h| width_of(h.clone())).sum::<f32>()
        + (kinds.len() + extra.len() + 3) as f32 * spacing
        + 16.0
}

/// A block's least width: its columns', the band and the margins.
fn least_width(spacing: f32, g: &Group, dim_width: &dyn Fn(&Group, Column, bool) -> f32) -> f32 {
    let columns = columns(g);
    let titled = !spans(&columns).is_empty();
    let dims: f32 = columns.iter().filter(|c| c.dim().is_some()).map(|c| dim_width(g, *c, titled)).sum();
    NUMBER_WIDTH + NAME_WIDTH + QUANTITY_WIDTH + dims + (columns.len() as f32 + 1.0) * spacing + 16.0
}

/// How long a block scrolled to stays lit, then fades out (seconds).
const FLASH_HOLD: f64 = 0.6;
const FLASH_FADE: f64 = 0.9;

/// Lights `rect` (a block scrolled to, a row that changed place) in the selection's colour since
/// `since` (`egui`'s time): its outline and a faint fill, held a moment then fading out, so that
/// the eye finds it. Whether it is still lit.
fn light_up(ui: &egui::Ui, rect: egui::Rect, since: f64) -> bool {
    let age = ui.input(|i| i.time) - since;
    if age >= FLASH_HOLD + FLASH_FADE {
        return false;
    }
    let alpha = if age < FLASH_HOLD { 1.0 } else { 1.0 - ((age - FLASH_HOLD) / FLASH_FADE) as f32 };
    let accent = ui.visuals().selection.stroke.color;
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, ui.visuals().selection.bg_fill.gamma_multiply(0.15 * alpha));
    painter.rect_stroke(rect, 0.0, egui::Stroke::new(2.0, accent.gamma_multiply(alpha)), egui::StrokeKind::Inside);
    ui.ctx().request_repaint();
    true
}

/// A cutting diagram's sheet or bar's parts (docs/ui/parts-list.md#a-groups-cutting-diagram):
/// a block as a group's, under `title`, `g`'s rows (their quantities on it), sorted as the
/// list's, a row hovered marking `marks` of it in the view; the component of the row hovered.
#[allow(clippy::too_many_arguments)]
pub(super) fn pieces_block(
    ui: &mut egui::Ui,
    g: &Group,
    title: &str,
    units: &Units,
    marks: &dyn Fn(&Row) -> Vec<EntityPath>,
    hovered: &mut Option<Vec<EntityPath>>,
    actions: &mut Vec<Action>,
) -> Option<RowKey> {
    let dim_width_of = header_width(ui, units);
    let strong_width = strong_width(ui);
    let dim_width = |g: &Group, c: Column, titled: bool| column_width(&dim_width_of, &strong_width, g, c, titled, units);
    let least = least_width(ui.spacing().item_spacing.x, g, &dim_width);
    let mut lit = None;
    let heading = |ui: &mut egui::Ui| {
        ui.label(bold(ui, title));
    };
    // Under a finger the diagram's area scrolls both ways (docs/ui/touch.md#lists): the block as
    // wide as its columns, scrolled with it.
    let finger = crate::kit::touch::finger(ui.ctx());
    if finger && ui.available_width() < least {
        ui.set_min_width(least);
    }
    let to_turn = all_turned(std::slice::from_ref(g));
    let body = |ui: &mut egui::Ui| {
        lit = at_least(ui, "parts_list_diagram_pieces_scroll", least, |ui| {
            block_table(
                ui,
                g,
                "parts_list_diagram",
                None,
                units,
                &dim_width,
                marks,
                hovered,
                None,
                &Turning { all: &to_turn, found: None },
                actions,
            )
        });
    };
    // No category's band: the diagram's group says it.
    let r = crate::kit::widgets::band_block(ui, None, crate::kit::widgets::BlockLook::Plain, heading, body);
    crate::kit::handles::publish(|| "parts_list_diagram_pieces".to_owned(), r.rect);
    lit
}

/// `add` at least `least` wide: as it is when the room holds it, else in a sideways scroll of
/// its own (`salt`), the whole as one block (docs/ui/touch.md#lists).
fn at_least<R>(ui: &mut egui::Ui, salt: impl egui::AsIdSalt, least: f32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    if ui.available_width() < least {
        egui::ScrollArea::horizontal()
            .id_salt(salt)
            .scroll_source(crate::kit::touch::nested_scroll(ui.ctx()))
            .show(ui, |ui| {
                ui.set_width(least);
                add(ui)
            })
            .inner
    } else {
        add(ui)
    }
}

/// A cell of a [`text_table`]: its text, faint or not.
pub(super) struct Cell {
    pub text: String,
    pub weak: bool,
}

/// A table of texts drawn as a block's (its borders, its headers; none when they are all
/// empty), its first column the remainder, the others as wide as their header, a number or
/// their widest text, right-aligned.
pub(super) fn text_table(ui: &mut egui::Ui, salt: &str, units: &Units, headers: &[String], rows: &[Vec<Cell>]) {
    let width_of = header_width(ui, units);
    let font = egui::TextStyle::Body.resolve(ui.style());
    let painter = ui.painter().clone();
    let measure = |t: &str| painter.layout_no_wrap(t.to_owned(), font.clone(), egui::Color32::WHITE).size().x;
    let clip = ui.clip_rect();
    let last = headers.len().saturating_sub(1);
    let mut table = TableBuilder::new(ui)
        .id_salt(salt)
        .vscroll(false)
        .striped(false)
        .cell_margin(CELL_MARGIN)
        .resizable(false)
        .cell_layout(Layout::left_to_right(Align::Center))
        .column(TableColumn::remainder().at_least(NAME_WIDTH).clip(true));
    for (i, h) in headers.iter().enumerate().skip(1) {
        let widest = rows.iter().filter_map(|r| r.get(i)).map(|c| measure(&c.text)).fold(0.0, f32::max);
        table = table.column(TableColumn::exact((width_of(h.clone()) - 14.0).max(widest + 2.0 * CELL_PAD + 4.0)));
    }
    let titled = headers.iter().any(|h| !h.is_empty());
    let body = |body: egui_extras::TableBody| {
        body.rows(ROW_HEIGHT, rows.len(), |mut row| {
            let bottom = row.index() + 1 == rows.len();
            for (i, cell) in rows[row.index()].iter().enumerate() {
                row.col(|ui| {
                    grid(ui, clip, i == last, bottom);
                    let text = egui::RichText::new(&cell.text);
                    let text = if cell.weak { text.weak() } else { text };
                    let layout = if i == 0 { Layout::left_to_right(Align::Center) } else { Layout::right_to_left(Align::Center) };
                    ui.with_layout(layout, |ui| {
                        // A number off the right border; the first column's text under its header.
                        if i > 0 {
                            ui.add_space(CELL_PAD);
                        }
                        ui.add(egui::Label::new(text).selectable(false).truncate());
                    });
                });
            }
        });
    };
    if !titled {
        table.body(body);
        return;
    }
    table
        .header(HEADER_HEIGHT, |mut header| {
            for (i, h) in headers.iter().enumerate() {
                header.col(|ui| {
                    grid(ui, clip, i == last, false);
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        if i > 0 {
                            centre(ui, h);
                        }
                        ui.add(egui::Label::new(egui::RichText::new(h).strong()).selectable(false));
                    });
                });
            }
        })
        .body(body);
}

/// The summary: a row per group, its title and at its right its mini-tools (to its block, its
/// material's box, its eye: OpenCutList's), its count, its total in its column (area, volume, length: those the groups have); a
/// click on the row goes to its block, as its first mini-tool.
#[allow(clippy::too_many_arguments)]
fn summary(
    ui: &mut egui::Ui,
    editor: &Editor,
    groups: &[Group],
    units: &Units,
    width_of: &dyn Fn(String) -> f32,
    hidden: &mut FastSet<egui::Id>,
    scroll_to: &mut Option<egui::Id>,
    actions: &mut Vec<Action>,
) {
    // Its eye in its title, as a group's: hidden, its title alone. Its own set: the title and
    // the rows' eyes cannot both hold `hidden`.
    let key = summary_key();
    let mut own: FastSet<egui::Id> = hidden.iter().copied().filter(|k| *k == key).collect();
    let dimmed = own.contains(&key);
    let heading = |ui: &mut egui::Ui| {
        eye(ui, key, &mut own, "parts_list_summary_hide".to_owned(), None);
        ui.label(bold(ui, t!("parts_list.summary")));
    };
    let (kinds, extra) = summary_columns(editor, groups, units);
    let cx = SummaryCx {
        editor,
        groups,
        units,
        width_of,
        has_mass: groups.iter().any(|g| g.mass.is_some()),
        has_cost: groups.iter().any(|g| g.cost.is_some()),
        kinds,
        extra,
    };
    // Its least width: its columns'; narrower, it scrolls sideways on its own, as a block.
    let least = summary_least(ui.spacing().item_spacing.x, &cx.kinds, &cx.extra, width_of);
    let body = |ui: &mut egui::Ui| {
        at_least(ui, "parts_list_summary_scroll", least, |ui| summary_table(ui, &cx, hidden, scroll_to, actions));
    };
    let look = if dimmed { crate::kit::widgets::BlockLook::StrongDimmed } else { crate::kit::widgets::BlockLook::Strong };
    let r = crate::kit::widgets::band_block(ui, None, look, heading, body);
    crate::kit::handles::publish(|| "parts_list_summary".to_owned(), r.rect);
    if own.contains(&key) {
        hidden.insert(key);
    } else {
        hidden.remove(&key);
    }
}

/// What the summary's table draws: the groups, their totals' columns (`kinds`, those the groups
/// have) and the mass's and the cost's (`extra`), whether any group has a mass, a cost.
struct SummaryCx<'a> {
    editor: &'a Editor,
    groups: &'a [Group],
    units: &'a Units,
    width_of: &'a dyn Fn(String) -> f32,
    kinds: Vec<(usize, String)>,
    extra: Vec<String>,
    has_mass: bool,
    has_cost: bool,
}

/// A mass (kg) in the summary.
fn mass(x: f64) -> String {
    skraft_i18n::amount(x, Some(2))
}

/// The summary's cells of group `g` after its title, on screen and on paper: its count, its
/// total in its column of `kinds` (empty in the others), its mass and its cost when the summary
/// has their columns.
fn summary_cells(g: &Group, kinds: &[(usize, String)], settings: &Settings, has_mass: bool, has_cost: bool) -> Vec<String> {
    let mut cells = vec![g.quantity().to_string()];
    cells.extend(
        kinds
            .iter()
            .map(|(kind, _)| g.total.filter(|t| total_kind(*t) == *kind).map_or(String::new(), |t| total_value(t, &settings.units).0)),
    );
    if has_mass {
        cells.push(g.mass.map_or(String::new(), mass));
    }
    if has_cost {
        cells.push(g.cost.map_or(String::new(), |c| settings.money.bare_cost(c)));
    }
    cells
}

/// The summary's totals, on screen and on paper: the groups' masses summed, their costs, those
/// the summary has a column for.
fn summary_sums(groups: &[Group], settings: &Settings, has_mass: bool, has_cost: bool) -> Vec<String> {
    let sum = |f: fn(&Group) -> Option<f64>| groups.iter().filter_map(f).sum::<f64>();
    let mut sums = Vec::new();
    if has_mass {
        sums.push(mass(sum(|g| g.mass)));
    }
    if has_cost {
        sums.push(settings.money.bare_cost(sum(|g| g.cost)));
    }
    sums
}

/// The summary's table: its headers, a row per group, then the totals' row when the groups
/// have a mass or a cost.
fn summary_table(
    ui: &mut egui::Ui,
    cx: &SummaryCx<'_>,
    hidden: &mut FastSet<egui::Id>,
    scroll_to: &mut Option<egui::Id>,
    actions: &mut Vec<Action>,
) {
    let (groups, kinds, extra) = (cx.groups, &cx.kinds, &cx.extra);
    let rows = groups.len() + usize::from(cx.has_mass || cx.has_cost);
    let clip = ui.clip_rect();
    let mut table = TableBuilder::new(ui)
        .id_salt("parts_list_summary")
        .vscroll(false)
        .striped(false)
        .cell_margin(CELL_MARGIN)
        .resizable(false)
        .sense(Sense::click())
        .cell_layout(Layout::left_to_right(Align::Center))
        .column(TableColumn::exact(TYPE_WIDTH))
        .column(TableColumn::remainder().at_least(NAME_WIDTH + MINI_TOOLS).clip(true))
        .column(TableColumn::exact(QUANTITY_WIDTH));
    for header in kinds.iter().map(|(_, h)| h).chain(extra) {
        table = table.column(TableColumn::exact((cx.width_of)(header.clone())));
    }
    let spans = summary_spans(3, kinds.len());
    table
        .header(headers_height(&spans), |mut header| {
            // The type's column untitled: its marks say it.
            let mut titles = vec![String::new(), t!("parts_list.summary_column.group"), t!("parts_list.column.quantity")];
            titles.extend(kinds.iter().map(|(_, h)| h.clone()));
            titles.extend(extra.iter().cloned());
            headers(&mut header, clip, titles.len(), &spans, |ui, i| {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    // Centred but the groups' column, as the blocks' headers.
                    if i != 1 {
                        centre(ui, &titles[i]);
                    }
                    ui.add(egui::Label::new(egui::RichText::new(&titles[i]).strong()).selectable(false));
                });
            });
        })
        .body(|body| {
            body.rows(ROW_HEIGHT, rows, |mut row| {
                let k = row.index();
                if k == groups.len() {
                    summary_totals(&mut row, cx, clip);
                } else {
                    summary_row(&mut row, cx, k, k + 1 == rows, clip, hidden, scroll_to, actions);
                }
            });
        });
}

/// The summary's totals' row: the mass and the cost summed, in bold.
fn summary_totals(row: &mut egui_extras::TableRow<'_, '_>, cx: &SummaryCx<'_>, clip: egui::Rect) {
    let mut cells = vec![(String::new(), false), (t!("parts_list.summary_total"), false), (String::new(), true)];
    cells.extend(cx.kinds.iter().map(|_| (String::new(), true)));
    cells.extend(summary_sums(cx.groups, cx.editor.document().settings(), cx.has_mass, cx.has_cost).into_iter().map(|s| (s, true)));
    let n = cells.len();
    for (i, (text, right)) in cells.into_iter().enumerate() {
        row.col(|ui| {
            grid(ui, clip, i + 1 == n, true);
            let layout = if right { Layout::right_to_left(Align::Center) } else { Layout::left_to_right(Align::Center) };
            ui.with_layout(layout, |ui| {
                ui.add_space(CELL_PAD);
                ui.add(egui::Label::new(bold(ui, &text)).selectable(false));
            });
        });
    }
}

/// The summary's row of the group `k`: its type, its title and its mini-tools, its count, its
/// total in its column, its mass and its cost; faint while it is hidden. A click on the row,
/// but on a mini-tool, goes to its block, as its first mini-tool.
#[allow(clippy::too_many_arguments)]
fn summary_row(
    row: &mut egui_extras::TableRow<'_, '_>,
    cx: &SummaryCx<'_>,
    k: usize,
    bottom: bool,
    clip: egui::Rect,
    hidden: &mut FastSet<egui::Id>,
    scroll_to: &mut Option<egui::Id>,
    actions: &mut Vec<Action>,
) {
    let editor = cx.editor;
    let g = &cx.groups[k];
    let key = group_key(g);
    let shown = !hidden.contains(&key);
    let ink = |text: String| if shown { egui::RichText::new(text) } else { egui::RichText::new(text).weak() };
    // Its type's icon in a column of its own (OpenCutList's), its category's
    // band down its left edge, as its block's; faint while it is hidden.
    row.col(|ui| {
        grid(ui, clip, false, bottom);
        let fade = if shown { 1.0 } else { 0.5 };
        let cell = ui.max_rect() + ui.visuals().table.cell_margin;
        crate::kit::widgets::row_band(ui, cell, band(g.category).gamma_multiply(fade));
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            ui.add_space(((ui.available_height() - KIND_SIDE) / 2.0).max(0.0));
            kind_mark(ui, editor, g, shown);
        });
    });
    row.col(|ui| {
        grid(ui, clip, false, bottom);
        summary_title(ui, cx, k, clip, shown, hidden, scroll_to, actions);
    });
    let cells = summary_cells(g, &cx.kinds, cx.editor.document().settings(), cx.has_mass, cx.has_cost);
    let n = cells.len();
    for (i, text) in cells.into_iter().enumerate() {
        row.col(|ui| {
            grid(ui, clip, i + 1 == n, bottom);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(CELL_PAD);
                ui.add(egui::Label::new(ink(text)).selectable(false));
            });
        });
    }
    // A click on the row, but on a mini-tool: to its block, the default tool.
    let response = row.response().on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.clicked() {
        hidden.remove(&key);
        *scroll_to = Some(key);
    }
}

/// A summary row's title cell, the group `k`'s: its swatch and its title as its block's, at
/// the cell's right end its mini-tools — to its block (lit while the row is hovered, a click on
/// it going there too), its material's box, its eye.
#[allow(clippy::too_many_arguments)]
fn summary_title(
    ui: &mut egui::Ui,
    cx: &SummaryCx<'_>,
    k: usize,
    clip: egui::Rect,
    shown: bool,
    hidden: &mut FastSet<egui::Id>,
    scroll_to: &mut Option<egui::Id>,
    actions: &mut Vec<Action>,
) {
    let g = &cx.groups[k];
    let key = group_key(g);
    // Its mini-tools at the cell's right end: to its block — lit
    // while the row is hovered, a click on it going there too —,
    // its material's box, its eye.
    let hot = row_hovered(ui, clip);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        let spacing = ui.spacing().item_spacing.x;
        ui.spacing_mut().item_spacing.x = MINI_GAP;
        eye(ui, key, hidden, format!("parts_list_eye:{k}"), Some(false));
        edit(ui, g, format!("parts_list_edit:{k}"), Some(false), actions);
        let go = crate::kit::widgets::IconButton::new(crate::kit::icons::ARROW_DOWN, MINI_SIDE, 14.0)
            .look(crate::kit::widgets::Look::Mini { hot })
            .show(ui)
            .tip(t!("parts_list.group.go_tip"));
        crate::kit::handles::publish(|| format!("parts_list_go:{k}"), go.rect);
        // A group hidden is shown again: there would be nothing to go to.
        if go.clicked() {
            hidden.remove(&key);
            *scroll_to = Some(key);
        }
        ui.add_space(spacing - MINI_GAP);
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = spacing;
            // The bought items' swatch is empty, their titles lined up.
            swatch(ui, cx.editor, g);
            // As its block's title: off standard, the dimension in the
            // warning's colour, its mark after it — its room kept, the
            // title cut before it rather than over the tools.
            let off = matches!(g.kind, GroupKind::Material { fit: Fit::Off, .. });
            let (name, dim) = title(g, cx.units);
            let job = group_title(ui, &name, dim.as_deref(), off, shown);
            let room = if off { 14.0 + ui.spacing().item_spacing.x } else { 0.0 };
            let width = (ui.available_width() - room).max(0.0);
            let r =
                ui.allocate_ui(vec2(width, ui.available_height()), |ui| ui.add(egui::Label::new(job).selectable(false).truncate())).inner;
            crate::kit::handles::publish(|| format!("parts_list_summary:{k}"), r.rect);
            if off {
                crate::kit::widgets::warning_mark(ui, t!("parts_list.group.off_tip"));
            }
        });
    });
}

/// A cell's borders, as OpenCutList's tables, rather than striped rows: a line under it but
/// for the last row (`bottom`: the block's frame closes it) and, but for the last column, one
/// at its right, in the outlines' colour, within `clip` (the list's view). Drawn on the cell's
/// outer rect — its `Ui`'s, the table's cell margin around it (`egui_extras` ≥ 0.38) —, where
/// it meets its neighbours' outer rects.
fn grid(ui: &egui::Ui, clip: egui::Rect, last: bool, bottom: bool) {
    let r = ui.max_rect() + ui.visuals().table.cell_margin;
    let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
    let painter = ui.ctx().layer_painter(ui.layer_id()).with_clip_rect(clip);
    if !bottom {
        painter.hline(r.x_range(), r.bottom(), stroke);
    }
    if !last {
        painter.vline(r.right(), r.y_range(), stroke);
    }
}

/// The title over the summary's totals, `kinds` columns from the `first`: they are of what is
/// cut, allowances included (OpenCutList's « Σ Débit »).
fn summary_spans(first: usize, kinds: usize) -> Vec<(std::ops::Range<usize>, String)> {
    if kinds == 0 { Vec::new() } else { vec![(first..first + kinds, t!("parts_list.summary_column.cut"))] }
}

/// The height of a table's headers, those of `spans` under a title of their own.
fn headers_height(spans: &[(std::ops::Range<usize>, String)]) -> f32 {
    if spans.is_empty() { HEADER_HEIGHT } else { 2.0 * ROW_HEIGHT }
}

/// The `n` headers of a table and their borders, each drawn by `add`; those of `spans` under
/// their title, on a second row, the others across both.
fn headers(
    header: &mut egui_extras::TableRow<'_, '_>,
    clip: egui::Rect,
    n: usize,
    spans: &[(std::ops::Range<usize>, String)],
    mut add: impl FnMut(&mut egui::Ui, usize),
) {
    let mut left = 0.0;
    for i in 0..n {
        header.col(|ui| {
            let Some((span, title)) = spans.iter().find(|(s, _)| s.contains(&i)) else {
                grid(ui, clip, i + 1 == n, false);
                add(ui, i);
                return;
            };
            let cell = ui.max_rect() + ui.visuals().table.cell_margin;
            let middle = cell.center().y;
            if i == span.start {
                left = cell.left();
            }
            let mut under = ui.max_rect();
            under.min.y = middle;
            let mut under = ui.new_child(egui::UiBuilder::new().max_rect(under));
            // Its right border not through the title, but under its last column.
            grid(&under, clip, i + 1 == n, false);
            add(&mut under, i);
            let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
            let painter = ui.ctx().layer_painter(ui.layer_id()).with_clip_rect(clip);
            painter.hline(cell.x_range(), middle, stroke);
            if i + 1 == span.end {
                if i + 1 != n {
                    painter.vline(cell.right(), cell.top()..=middle, stroke);
                }
                let font = egui::TextStyle::Body.resolve(ui.style());
                let at = egui::pos2((left + cell.right()) / 2.0, (cell.top() + middle) / 2.0);
                painter.text(at, egui::Align2::CENTER_CENTER, title, font, ui.visuals().strong_text_color());
            }
        });
    }
}

/// The room before a header's `text` that centres it in the cell.
fn centre(ui: &mut egui::Ui, text: &str) {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let width = ui.painter().layout_no_wrap(text.to_owned(), font, egui::Color32::WHITE).size().x;
    ui.add_space(((ui.available_width() - width) / 2.0).max(0.0));
}

/// Is the row of the cell `ui` hovered, the pointer anywhere across `clip` (the table's) on its
/// height, over this layer (not a box above it)?
fn row_hovered(ui: &egui::Ui, clip: egui::Rect) -> bool {
    let row = egui::Rect::from_x_y_ranges(clip.x_range(), ui.max_rect().y_range());
    ui.ctx().pointer_hover_pos().is_some_and(|p| row.contains(p) && ui.ctx().layer_id_at(p) == Some(ui.layer_id()))
}

/// A summary row's type, in its column (OpenCutList's): its material's type's icon, the bought
/// mark for the bought items, none without material; in the text's ink, faint while the group
/// is hidden.
fn kind_mark(ui: &mut egui::Ui, editor: &Editor, g: &Group, shown: bool) {
    let (rect, _) = ui.allocate_exact_size(vec2(KIND_SIDE, KIND_SIDE), Sense::hover());
    let Some(icon) = kind_of(editor, g) else { return };
    let ink = if shown { ui.visuals().text_color() } else { ui.visuals().weak_text_color() };
    let glyph = egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(KIND_ICON));
    egui::Image::new(icon).tint(ink).paint_at(ui, glyph);
}

/// A group's type's icon: its material's type's, the bought mark for the bought items, none
/// without material.
fn kind_of(editor: &Editor, g: &Group) -> Option<egui::ImageSource<'static>> {
    match &g.kind {
        GroupKind::Material { material, .. } => {
            editor.document().material(*material).ok().and_then(|m| crate::workspaces::common::cards::kind_icon(m.kind()))
        }
        GroupKind::Bought => Some(crate::kit::icons::BOUGHT),
        GroupKind::None => None,
    }
}

/// A row's handle: its component, `:mirrored` after it for its mirrored occurrences' row.
fn row_handle(r: &Row) -> String {
    if r.mirrored { format!("{}:mirrored", r.component.0) } else { r.component.0.to_string() }
}

/// The mark of a row of mirrored occurrences (OpenCutList's flipped part): the copy tools'
/// mirror icon, an info mark, at the name's right end before its pencil.
fn mirrored(ui: &mut egui::Ui) {
    if let Some(icon) = crate::kit::icons::option("mirror") {
        crate::kit::widgets::info_mark(ui, icon, t!("parts_list.mirrored_tip"));
    }
}

/// What the mark of a part bent from a sheet says: what its dimensions are, and its box in place.
/// In layers, those tell the dimensions.
fn bent_told(b: &BentRow, layered: bool, units: &Units) -> String {
    let stands = b.stands.map(|d| units.format(d)).join(" x ");
    if b.flat && layered {
        t!("parts_list.bent_layered_tip", dims = stands)
    } else if b.flat {
        t!("parts_list.bent_tip", dims = stands)
    } else {
        t!("parts_list.bent_box_tip", dims = stands)
    }
}

/// How a part is made ([`made_marks`]), told: bent from a sheet, glued up in layers, its grain
/// across.
pub(super) fn made_told(r: &Row, units: &Units) -> Vec<(Mark, String)> {
    let told = |mark| match (mark, &r.bent) {
        (Mark::Bent, Some(b)) => bent_told(b, r.layers > 1, units),
        (Mark::CrossGrain, _) => t!("parts_list.cross_grain_tip"),
        _ => {
            let thickness = r.dims.map_or_else(|| "—".to_owned(), |[_, _, t]| units.format(t));
            let text = t!("parts_list.layers_tip", count = r.layers, thickness = thickness);
            let longest = r.bent.is_some_and(|b| b.flat).then(|| t!("parts_list.layers_bent_tip"));
            std::iter::once(text).chain(longest).collect::<Vec<_>>().join(". ")
        }
    };
    made_marks(r).map(|m| (m, told(m))).collect()
}

/// What the quantity of a part in layers is: its pieces to cut; none when it is its parts'.
fn quantity_told(r: &Row) -> Option<String> {
    let parts = r.placed();
    (r.layers > 1 && r.counted.is_none()).then(|| tp!("parts_list.quantity_layers_tip", parts, layers = r.layers, total = r.quantity()))
}

/// A block's title: its eye first, its swatch, its material and its dimension in bold
/// ([`group_title`]; off standard: « non standard » and « Ajouter »); its count
/// and total are the summary's.
#[allow(clippy::too_many_arguments)]
fn block_title(
    ui: &mut egui::Ui,
    editor: &Editor,
    g: &Group,
    k: usize,
    units: &Units,
    checked: usize,
    hidden: &mut FastSet<egui::Id>,
    opened: &mut Option<egui::Id>,
    actions: &mut Vec<Action>,
) {
    eye(ui, group_key(g), hidden, format!("parts_list_hide:{k}"), None);
    // Its type's icon between its eye and its swatch, as its summary row's.
    if let Some(icon) = kind_of(editor, g) {
        let (rect, _) = ui.allocate_exact_size(vec2(KIND_ICON, KIND_ICON), Sense::hover());
        egui::Image::new(icon).tint(ui.visuals().text_color()).paint_at(ui, rect);
    }
    if g.kind != GroupKind::Bought {
        swatch(ui, editor, g);
    }
    let (name, dim) = title(g, units);
    let off = matches!(g.kind, GroupKind::Material { fit: Fit::Off, .. });
    let job = group_title(ui, &name, dim.as_deref(), off, true);
    let r = ui.add(egui::Label::new(job).selectable(false));
    crate::kit::handles::publish(|| format!("parts_list_group:{k}"), r.rect);
    if let GroupKind::Material { material, dim: std, fit: Fit::Off, name } = &g.kind {
        let (flag, tip) = match std {
            StdDim::Section(_) => (
                t!("parts_list.group.off_section"),
                t!("parts_list.group.add_section_tip", dim = dim.clone().unwrap_or_default(), material = name),
            ),
            _ => (
                t!("parts_list.group.off_thickness"),
                t!("parts_list.group.add_thickness_tip", dim = dim.clone().unwrap_or_default(), material = name),
            ),
        };
        // The warning and its « + », one zone (OpenCutList's).
        let spec = editor.document().material(*material).ok().and_then(|m| match &m.spec {
            Spec::Material { kind, .. } => Some(kind.with_standard(*std)),
            _ => None,
        });
        let add = crate::kit::widgets::warning_flag(ui, &flag, spec.is_some().then_some((crate::kit::icons::ADD, tip)));
        if let (Some(add), Some(spec)) = (add, spec) {
            crate::kit::handles::publish(|| format!("parts_list_add:{k}"), add.rect);
            if add.clicked() {
                actions.push(Action::apply(Operation::SetMaterialSpec { material: *material, spec: TypeSpec::Material(spec) }));
            }
        }
    }
    // At the title's right end, on the parts checked alone when some of the group's are (decision
    // 0083): a sheet's or a profile's cutting diagram, its icon checked then; its laying out.
    // Their icons alone where the title leaves no room for both labels.
    let cuts = matches!(g.category, Category::Sheet | Category::Profile);
    let (cut, lay_out) = (format!("{}…", t!("parts_list.diagram.open")), format!("{}…", t!("lay_out.title")));
    let wide = |label: &str| crate::kit::widgets::TextButton::small_width(ui, label) + ui.spacing().item_spacing.x;
    let bare = ui.available_width() < wide(&lay_out) + if cuts { wide(&cut) } else { 0.0 };
    let button = |label: String, icon| crate::kit::widgets::TextButton::new(label).icon(icon).small().bare(bare);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if cuts {
            let tip = if checked > 0 {
                skraft_i18n::tp!("parts_list.diagram.open_checked_tip", checked)
            } else {
                t!("parts_list.diagram.open_tip")
            };
            let icon = if checked > 0 { crate::kit::icons::CUTTING_DIAGRAM_CHECKED } else { crate::kit::icons::CUTTING_DIAGRAM };
            let r = button(cut, icon).show(ui).tip(tip);
            crate::kit::handles::publish(|| format!("parts_list_diagram:{k}"), r.rect);
            if r.clicked() {
                *opened = Some(group_key(g));
            }
        }
        let tip = if checked > 0 { skraft_i18n::tp!("lay_out.open_checked_tip", checked) } else { t!("lay_out.open_tip") };
        let r = button(lay_out, crate::kit::icons::DRAWING).show(ui).tip(tip);
        crate::kit::handles::publish(|| format!("parts_list_lay_out:{k}"), r.rect);
        if r.clicked() {
            actions.push(Action::LayOutParts(Some(g.kind.group())));
        }
    });
}

/// A block's table: its columns (its category's), its rows in the strategy's order (decision
/// 0081: its headers sort nothing), a cutting dimension larger than the part's own in bold; a row hovered marking
/// `marks` of it in the view. Its handles `<handles>_header:…`, `<handles>_row:…`; `block`, the
/// list's block it is, its headers' handles numbered, the first's (`Some((k, true))`) also
/// published without. In the list, `checked`: each row's check box, a mini-tool at its name's
/// right end, the group's in the name's header; a row checked hovered marks every row checked.
/// The component of the row hovered.
#[allow(clippy::too_many_arguments)]
fn block_table(
    ui: &mut egui::Ui,
    g: &Group,
    handles: &str,
    block: Option<(usize, bool)>,
    units: &Units,
    dim_width: &dyn Fn(&Group, Column, bool) -> f32,
    marks: &dyn Fn(&Row) -> Vec<EntityPath>,
    hovered: &mut Option<Vec<EntityPath>>,
    mut checked: Option<&mut Checked>,
    turning: &Turning<'_>,
    actions: &mut Vec<Action>,
) -> Option<RowKey> {
    let mut lit: Option<RowKey> = None;
    let lit_id = ui.scope_id().with((handles, "lit", block.map(|(k, _)| k)));
    let ctx = ui.ctx().clone();
    let columns = columns(g);
    let cx = BlockCx {
        g,
        gk: group_key(g),
        handles,
        block,
        units,
        clip: ui.clip_rect(),
        last: columns.len() - 1,
        titled: !spans(&columns).is_empty(),
        to_turn: turning.all,
        lit: ui.data(|d| d.get_temp(lit_id)).flatten(),
    };
    let mut moved: Vec<egui::Rect> = Vec::new();
    let mut table = TableBuilder::new(ui)
        .id_salt((handles, "block", block.map(|(k, _)| k)))
        .vscroll(false)
        .striped(false)
        .cell_margin(CELL_MARGIN)
        .resizable(false)
        .sense(Sense::click())
        .cell_layout(Layout::left_to_right(Align::Center));
    for c in &columns {
        table = table.column(match c {
            Column::Name => TableColumn::remainder().at_least(NAME_WIDTH).clip(true),
            Column::Quantity => TableColumn::exact(QUANTITY_WIDTH),
            Column::Number => TableColumn::exact(NUMBER_WIDTH),
            _ => TableColumn::exact(dim_width(g, *c, cx.titled)),
        });
    }
    let spans = spans(&columns);
    table
        .header(headers_height(&spans), |mut header| {
            headers(&mut header, cx.clip, columns.len(), &spans, |ui, i| block_header(ui, &cx, columns[i], checked.as_deref_mut()));
        })
        .body(|body| {
            body.rows(ROW_HEIGHT, g.rows.len(), |mut row| {
                if let Some(key) = block_row(&mut row, &cx, &columns, marks, hovered, checked.as_deref_mut(), actions) {
                    lit = Some(key);
                }
                let r = &g.rows[row.index()];
                if turning.found.is_some_and(|f| f.rows.contains(&r.key())) {
                    moved.push(row.response().rect);
                }
            });
        });
    if let Some(f) = turning.found {
        for rect in moved {
            light_up(ui, rect, f.since);
        }
        // The row to go to, from the table's bottom: out of sight, it is not drawn; and a target set
        // within the table stays in it.
        if let Some(k) = f.reveal.and_then(|key| g.rows.iter().position(|r| r.key() == key)) {
            let table = ui.min_rect();
            let top = table.bottom() - (g.rows.len() - k) as f32 * ROW_HEIGHT;
            ui.scroll_to_rect(egui::Rect::from_x_y_ranges(table.x_range(), top..=top + ROW_HEIGHT), None);
        }
    }
    if lit != cx.lit {
        ctx.data_mut(|d| d.insert_temp(lit_id, lit));
        ctx.request_repaint();
    }
    lit
}

/// The parts turned from the list: what turns all those to check ([`all_turned`]), and those that
/// changed place ([`moved`]).
struct Turning<'a> {
    all: &'a [Operation],
    found: Option<&'a moved::Found>,
}

/// What a block's table draws with ([`block_table`]): its group and its key, its handles'
/// prefix, the list's block it is, the units, the list's view (`clip`) and its last column.
struct BlockCx<'a> {
    g: &'a Group,
    gk: egui::Id,
    handles: &'a str,
    block: Option<(usize, bool)>,
    units: &'a Units,
    clip: egui::Rect,
    last: usize,
    /// Its headers under titles ([`spans`]): short.
    titled: bool,
    /// What turns every part to check of the list ([`all_turned`]).
    to_turn: &'a [Operation],
    /// The row hovered at the last frame: lit, its buttons hovered too.
    lit: Option<RowKey>,
}

/// A block's header of the column `c`, centred but the name's; the name's, in the list,
/// with the group's check box above its rows' (OpenCutList's). Its handles numbered by the
/// block, the first block's also without.
fn block_header(ui: &mut egui::Ui, cx: &BlockCx<'_>, c: Column, checked: Option<&mut Checked>) {
    let (g, handles, block, units) = (cx.g, cx.handles, cx.block, cx.units);
    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
        // Centred but the name.
        if c.numeric() {
            centre(ui, &c.header(cx.titled, units));
        }
        let label = egui::Label::new(egui::RichText::new(c.header(cx.titled, units)).strong()).selectable(false);
        let response = ui.add(label);
        let name = format!("{c:?}").to_lowercase();
        // The group's check box above its rows' (OpenCutList's).
        if c == Column::Name
            && let (Some(checked), Some((k, _))) = (checked, block)
        {
            let count = checked.count(cx.gk);
            let (icon, tip) = match count {
                0 => (crate::kit::icons::CHECK_BOX, t!("parts_list.group_check_tip")),
                n if n == g.rows.len() => (crate::kit::icons::CHECK_BOX_CHECKED, t!("parts_list.group_uncheck_tip")),
                _ => (crate::kit::icons::CHECK_BOX_MIXED, t!("parts_list.group_uncheck_tip")),
            };
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let r = crate::kit::widgets::IconButton::new(icon, MINI_SIDE, 14.0)
                    .look(crate::kit::widgets::Look::Mini { hot: count > 0 })
                    .show(ui)
                    .tip(tip);
                crate::kit::handles::publish(|| format!("{handles}_check:{k}"), r.rect);
                if r.clicked() {
                    checked.toggle_group(g);
                }
            });
        }
        match block {
            Some((k, first)) => {
                crate::kit::handles::publish(|| format!("{handles}_header:{k}:{name}"), response.rect);
                if first {
                    crate::kit::handles::publish(|| format!("{handles}_header:{name}"), response.rect);
                }
            }
            None => crate::kit::handles::publish(|| format!("{handles}_header:{name}"), response.rect),
        }
    });
}

/// A block's row: its cells under `columns`, checked with the selection's fill; a click opens
/// its box, hovered it marks its parts in the view. The key of the row when hovered.
fn block_row(
    row: &mut egui_extras::TableRow<'_, '_>,
    cx: &BlockCx<'_>,
    columns: &[Column],
    marks: &dyn Fn(&Row) -> Vec<EntityPath>,
    hovered: &mut Option<Vec<EntityPath>>,
    mut checked: Option<&mut Checked>,
    actions: &mut Vec<Action>,
) -> Option<RowKey> {
    let (g, gk, units, clip) = (cx.g, cx.gk, cx.units, cx.clip);
    let bottom = row.index() + 1 == g.rows.len();
    let r = &g.rows[row.index()];
    // Checked, the selection's fill; lit with the row checked hovered.
    let on = checked.as_deref().is_some_and(|c| c.has(gk, r.key()));
    // Checked with others: its box edits them all (decision 0083).
    let many = checked.as_deref().filter(|_| on).and_then(|c| checked_components(g, gk, c));
    row.set_selected(on);
    if on && checked.as_deref().is_some_and(|c| c.lit && c.count(gk) > 1) {
        row.set_hovered(true);
    }
    if cx.lit == Some(r.key()) {
        row.set_hovered(true);
    }
    // The pointer on it, its buttons included (the row's own response leaves them out), or on the
    // menu one of them opened.
    let mut over = false;
    for (i, c) in columns.iter().enumerate() {
        let c = *c;
        row.col(|ui| {
            over |= row_hovered(ui, clip);
            grid(ui, clip, i == cx.last, bottom);
            match c {
                // In the list, its letter alone; on a diagram's list, on its colour there,
                // as a chip: the colours are the diagram's.
                Column::Number if cx.block.is_some() => {
                    let text = c.cell(g, r, units);
                    ui.centered_and_justified(|ui| ui.add(egui::Label::new(text).selectable(false)));
                }
                Column::Number => number_chip(ui, r, c.cell(g, r, units)),
                Column::Name => over |= name_cell(ui, cx, r, on, many.as_deref(), checked.as_deref_mut(), actions),
                _ => {
                    let text = c.cell(g, r, units);
                    let text = if c.larger(r) { bold(ui, text) } else { egui::RichText::new(text) };
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(CELL_PAD);
                        let mut shown = ui.add(egui::Label::new(text).selectable(false));
                        if let Some(told) = (c == Column::Quantity).then(|| quantity_told(r)).flatten() {
                            // Computed, OpenCutList's asterisk: before the number, told by both.
                            ui.spacing_mut().item_spacing.x = 1.0;
                            if let Some(icon) = crate::kit::icons::option("calculated") {
                                let ink = crate::kit::widgets::info_ink(ui);
                                shown |= ui.add(egui::Image::new(icon).tint(ink).fit_to_exact_size(egui::Vec2::splat(12.0)));
                            }
                            shown.tip_more(&told, &t!("parts_list.quantity_layers_more_tip"));
                        }
                        if let Some(added) = c.own_allowance(r) {
                            // At the cell's left end: the digits stay under one another.
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| allowance_mark(ui, added, units));
                        }
                    });
                }
            }
        });
    }
    // A click opens its box, as OpenCutList's (decision 0069): the 3D selection
    // filters the list, the list selects nothing; checked with others, theirs all.
    let response = row.response().on_hover_cursor(egui::CursorIcon::PointingHand);
    crate::kit::handles::publish(|| format!("{}_row:{}", cx.handles, row_handle(r)), response.rect);
    if response.clicked() {
        actions.push(edit_action(r, many.as_deref()));
    }
    // Hovered: its parts marked in the view, as the navigator's rows.
    if !over && !response.hovered() {
        return None;
    }
    // Checked, with others: theirs too, as OpenCutList's.
    let many = checked.as_deref().is_some_and(|c| on && c.count(gk) > 1);
    *hovered = Some(if many {
        g.rows.iter().filter(|x| checked.as_deref().is_some_and(|c| c.has(gk, x.key()))).flat_map(marks).collect()
    } else {
        marks(r)
    });
    if let Some(c) = checked {
        c.hot |= many;
    }
    Some(r.key())
}

/// The components of the rows of `g` (its key `gk`) `checked`, each once in their order, when
/// more than one: what a checked row's box edits (decision 0083).
fn checked_components(g: &Group, gk: egui::Id, checked: &Checked) -> Option<Vec<skraft_model::Id>> {
    if checked.count(gk) <= 1 {
        return None;
    }
    let mut ids: Vec<skraft_model::Id> = Vec::new();
    for x in g.rows.iter().filter(|x| checked.has(gk, x.key())) {
        if !ids.contains(&x.component) {
            ids.push(x.component);
        }
    }
    (ids.len() > 1).then_some(ids)
}

/// What a click on the row `r` or its pencil does: open its component's box, or the box of
/// `many` (the components checked with it).
fn edit_action(r: &Row, many: Option<&[skraft_model::Id]>) -> Action {
    match many {
        Some(ids) => Action::EditComponents(ids.to_vec()),
        None => Action::EditComponent(r.component),
    }
}

/// A row's letter `text` on a diagram's list, on its part's colour there, as a chip.
fn number_chip(ui: &mut egui::Ui, r: &Row, text: String) {
    let (fill, outline) = super::diagram::part_colors(ui, r.number);
    let galley = ui.painter().layout_no_wrap(text, egui::TextStyle::Body.resolve(ui.style()), ui.visuals().strong_text_color());
    let size = egui::vec2((galley.size().x + 10.0).max(20.0), ROW_HEIGHT - 6.0);
    let chip = egui::Rect::from_center_size(ui.max_rect().center(), size);
    let p = ui.painter();
    p.rect(chip, 3.0, fill, egui::Stroke::new(1.0, outline), egui::StrokeKind::Inside);
    p.galley(chip.center() - galley.size() / 2.0, galley, ui.visuals().strong_text_color());
}

/// The mark of a cutting dimension the part has an allowance of its own for: with its material's
/// (`its`, 0 when it has none), both told.
fn allowance_mark(ui: &mut egui::Ui, [its, own]: [f64; 2], units: &Units) {
    let part = units.format(own);
    let (icon, tip) = if its > 0.0 {
        ("allowance_both", t!("parts_list.allowance_both_tip", material = units.format(its), part = part))
    } else {
        ("allowance_part", t!("parts_list.allowance_part_tip", part = part))
    };
    if let Some(icon) = crate::kit::icons::option(icon) {
        crate::kit::widgets::info_mark(ui, icon, tip);
    }
}

/// A row's name cell: its name, then at its right end what it is (mirrored, bent, in layers), its
/// orientation's arrow or warning, its pencil — lit while the row is hovered, a click on it
/// opening the box too — and, in the list, its check box (`on`: checked). Is the warning's menu
/// open? The row then stays lit.
fn name_cell(
    ui: &mut egui::Ui,
    cx: &BlockCx<'_>,
    r: &Row,
    on: bool,
    many: Option<&[skraft_model::Id]>,
    checked: Option<&mut Checked>,
    actions: &mut Vec<Action>,
) -> bool {
    let mut menu_open = false;
    let handles = cx.handles;
    // Its pencil at the cell's right end, as a group's (its box): lit
    // while the row is hovered, a click on it opening the box too.
    let hot = row_hovered(ui, cx.clip);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        // Its check box last, OpenCutList's: a double click checks
        // or unchecks the whole group.
        if let Some(checked) = checked {
            let (icon, tip) = if on {
                (crate::kit::icons::CHECK_BOX_CHECKED, t!("parts_list.row_uncheck_tip", part = r.name))
            } else {
                (crate::kit::icons::CHECK_BOX, t!("parts_list.row_check_tip", part = r.name))
            };
            let r_check = crate::kit::widgets::IconButton::new(icon, MINI_SIDE, 14.0)
                .look(crate::kit::widgets::Look::Mini { hot: on })
                .show(ui)
                .tip(tip);
            crate::kit::handles::publish(|| format!("{handles}_row_check:{}", row_handle(r)), r_check.rect);
            if r_check.double_clicked() {
                checked.toggle_group(cx.g);
            } else if r_check.clicked() {
                checked.toggle(cx.g, r.key());
            }
        }
        let tip = match many {
            Some(ids) => skraft_i18n::tp!("parts_list.row_edit_many_tip", ids.len()),
            None => t!("parts_list.row_edit_tip", part = r.name),
        };
        let r_edit = crate::kit::widgets::IconButton::new(crate::kit::icons::EDIT, MINI_SIDE, 14.0)
            .look(crate::kit::widgets::Look::Mini { hot })
            .show(ui)
            .tip(format!("{tip}…"));
        crate::kit::handles::publish(|| format!("{handles}_row_edit:{}", row_handle(r)), r_edit.rect);
        if r_edit.clicked() {
            actions.push(edit_action(r, many));
        }
        // How its axes read it (docs/ui/parts-list.md#orientation): to check, or its length's way.
        if r.suspect {
            menu_open = axes_menu(ui, cx, r, actions);
        } else if !r.article {
            length_toggle(ui, cx, r, hot, actions);
        }
        // What it is, at the right end before the actions, a small
        // separator between (OpenCutList's): mirrored, how it is made.
        let made: Vec<_> = made_told(r, cx.units).into_iter().filter(|(m, _)| *m != Mark::CrossGrain).collect();
        if r.mirrored || !made.is_empty() {
            crate::kit::widgets::info_separator(ui);
        }
        if r.mirrored {
            mirrored(ui);
        }
        for (mark, tip) in made {
            let icon = if mark == Mark::Bent { "bent" } else { "layers" };
            if let Some(icon) = crate::kit::icons::option(icon) {
                crate::kit::widgets::info_mark(ui, icon, tip);
            }
        }
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.add(egui::Label::new(&r.name).selectable(false).truncate());
        });
    });
    menu_open
}

/// Which way a row's length runs, a double arrow: level along its longer side, upright along its
/// shorter one, its tip saying so when the grain is then across. A mini-tool as the others, in
/// their ink: a click swaps its length and its width, a second one puts them back; what else its
/// axes may be is the tool's, in the view (docs/ui/parts-list.md#orientation).
fn length_toggle(ui: &mut egui::Ui, cx: &BlockCx<'_>, r: &Row, hot: bool, actions: &mut Vec<Action>) {
    use crate::kit::widgets::{IconButton, Look};
    use skraft_model::cutlist::TurnKind;
    let Some(turn) = r.turns.first() else { return };
    let upright = turn.kind != TurnKind::Swapped;
    let Some(icon) = crate::kit::icons::option(if upright { "length_upright" } else { "length_across" }) else { return };
    let swap = t!("parts_list.axes_swap_tip");
    let tip = if r.cross_grain { format!("{}\n{swap}", t!("parts_list.cross_grain_tip")) } else { swap };
    let button = IconButton::new(icon, MINI_SIDE, 14.0).look(Look::Mini { hot }).show(ui).tip(tip);
    crate::kit::handles::publish(|| format!("{}_row_axes:{}", cx.handles, row_handle(r)), button.rect);
    if button.clicked() {
        actions.push(Action::apply(turned(r.component, turn)));
    }
}

/// The warning of a row whose axes are to check, and its menu: the axes proposed, by the
/// dimensions they give, the tool, and what puts the warning out
/// (docs/ui/parts-list.md#orientation). Is its menu open?
fn axes_menu(ui: &mut egui::Ui, cx: &BlockCx<'_>, r: &Row, actions: &mut Vec<Action>) -> bool {
    use crate::kit::widgets::{MenuEntry, MenuFace, bar_menu, menu_open};
    use skraft_model::cutlist::TurnKind;
    let handle = |what: &str| format!("{}_axes_{what}", cx.handles);
    let face = MenuFace::Mini { icon: crate::kit::icons::WARNING, glyph: 14.0, ink: Some(ui.visuals().warn_fg_color) };
    let button = bar_menu(ui, face, MINI_SIDE, |ui| {
        for (k, turn) in r.turns.iter().enumerate() {
            let dims = turn.dims.map(|d| cx.units.format(d)).join(" x ");
            let about = match turn.kind {
                TurnKind::BySize => t!("parts_list.axes_by_size"),
                TurnKind::LengthKept => t!("parts_list.axes_length_kept"),
                TurnKind::Swapped => t!("parts_list.axes_swapped"),
            };
            if MenuEntry::new(t!("parts_list.axes_turn", dims = dims)).about(about).handle(handle(&format!("turn:{k}"))).show(ui) {
                actions.push(Action::apply(turned(r.component, turn)));
            }
        }
        if !r.turns.is_empty() {
            ui.separator();
        }
        if MenuEntry::new(t!("parts_list.axes_tool")).handle(handle("tool")).show(ui) {
            actions.push(Action::Command("tool.reorient"));
        }
        if MenuEntry::new(t!("parts_list.axes_keep")).tip(t!("parts_list.axes_keep_tip")).handle(handle("keep")).show(ui) {
            actions.push(Action::apply(Operation::SetAxesKept { part: r.component, kept: true }));
        }
        if cx.to_turn.len() > 1 {
            ui.separator();
            let all = t!("parts_list.axes_all", count = cx.to_turn.len());
            if MenuEntry::new(all).tip(t!("parts_list.axes_all_tip")).handle(handle("all")).show(ui) {
                actions.push(Action::apply(Operation::Batch(cx.to_turn.to_vec())));
            }
        }
    });
    crate::kit::handles::publish(|| format!("{}_row_axes:{}", cx.handles, row_handle(r)), button.rect);
    let open = menu_open(&button);
    button.tip(t!("parts_list.suspect_tip"));
    open
}

/// `component` given the axes `turn` proposes.
fn turned(component: skraft_model::Id, turn: &skraft_model::cutlist::Turn) -> Operation {
    Operation::ChangeAxes { component, axes: glam::DAffine3::from_mat3(turn.axes) }
}

/// What gives every part to check among `groups` the axes its sizes say, each once whatever its
/// hands.
fn all_turned(groups: &[Group]) -> Vec<Operation> {
    let mut seen: Vec<skraft_model::Id> = Vec::new();
    let mut out = Vec::new();
    for r in groups.iter().flat_map(|g| &g.rows).filter(|r| r.suspect) {
        let by_size = r.turns.iter().find(|t| t.kind == skraft_model::cutlist::TurnKind::BySize);
        if let (Some(turn), false) = (by_size, seen.contains(&r.component)) {
            seen.push(r.component);
            out.push(turned(r.component, turn));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use skraft_model::{EntityPath, Id};

    #[test]
    fn a_part_is_selected_by_its_path_or_a_module_above_it() {
        let part = EntityPath::new(vec![Id(1), Id(2)], Id(3));
        assert!(leads_to(&part, &part));
        assert!(leads_to(&EntityPath::new(vec![Id(1)], Id(2)), &part), "its module, from the drop-up");
        assert!(leads_to(&EntityPath::root(Id(1)), &part), "the module at the top");
        assert!(!leads_to(&EntityPath::new(vec![Id(1)], Id(4)), &part), "another branch");
        assert!(!leads_to(&EntityPath::new(vec![Id(1), Id(2), Id(3)], Id(5)), &part), "below it");
    }

    #[test]
    fn a_total_is_its_number_and_its_unit() {
        assert_eq!(total_value(Total::Area(2.5e6), &Units::default()), (skraft_i18n::number("2.50"), "m²".to_owned()));
        assert_eq!(total_value(Total::Volume(1.5e6), &Units::default()).1, "m³");
    }

    #[test]
    fn a_length_header_says_the_unit_when_the_document_shows_it() {
        let mut units = Units { length: skraft_model::LengthUnit::Inch, ..Default::default() };
        assert_eq!(Column::Length.header(false, &units), Column::Length.label());
        units.symbol = true;
        assert!(Column::Length.header(false, &units).ends_with("(in)"));
        assert_eq!(Column::Quantity.header(false, &units), Column::Quantity.label());
    }

    #[test]
    fn parts_are_checked_in_one_group_and_dropped_when_they_leave_it() {
        let row = |c: u64, mirrored: bool| Row {
            component: Id(c),
            material: None,
            name: format!("p{c}"),
            material_name: None,
            article: false,
            dims: Some([100.0, 50.0, 18.0]),
            paths: vec![],
            elsewhere: 0,
            layers: 1,
            counted: None,
            cut: Default::default(),
            own_cut: Default::default(),
            suspect: false,
            cross_grain: false,
            turns: Vec::new(),
            bent: None,
            pending: false,
            mirrored,
            number: 0,
            numbered: Default::default(),
        };
        let group = |thickness: f64, rows: Vec<Row>| Group {
            kind: GroupKind::Material { material: Id(1), name: "CP".into(), dim: StdDim::Thickness(thickness), fit: Fit::Standard },
            category: Category::Sheet,
            rows,
            total: None,
            mass: None,
            cost: None,
        };
        let a = group(18.0, vec![row(1, false), row(1, true), row(2, false)]);
        let b = group(22.0, vec![row(3, false)]);
        let (ka, kb) = (group_key(&a), group_key(&b));
        let mut c = Checked::default();
        // A row and its mirrored hand apart; clicked again, unchecked.
        c.toggle(&a, row(1, true).key());
        c.toggle(&a, row(2, false).key());
        assert!(c.has(ka, row(1, true).key()) && !c.has(ka, row(1, false).key()));
        assert_eq!(c.count(ka), 2);
        c.toggle(&a, row(2, false).key());
        assert_eq!(c.count(ka), 1);
        // Another group's row unchecks the first's.
        c.toggle(&b, row(3, false).key());
        assert_eq!((c.count(ka), c.count(kb)), (0, 1));
        // The header's: all, then none once some are.
        c.toggle_group(&a);
        assert_eq!((c.count(ka), c.count(kb)), (3, 0));
        c.toggle(&a, row(2, false).key());
        c.toggle_group(&a);
        assert_eq!(c.count(ka), 0);
        assert_eq!(c.group, None);
        // A part leaving its group dropped; the group gone, none left.
        c.toggle_group(&a);
        c.prune(&[group(18.0, vec![row(1, false), row(2, false)]), b.clone()]);
        assert_eq!(c.count(ka), 2);
        assert!(!c.has(ka, row(1, true).key()));
        c.prune(std::slice::from_ref(&b));
        assert_eq!((c.count(ka), c.group), (0, None));
    }

    #[test]
    fn the_strategy_orders_the_groups_and_letters_the_rows() {
        use skraft_model::cutlist::{GroupKey, NumberStyle, Numbering, PartKey, PartsOptions, SortKey, arrange};
        let row = |name: &str, dims: [f64; 3], n: usize| Row {
            component: Id(0),
            material: None,
            name: name.into(),
            material_name: None,
            article: false,
            dims: Some(dims),
            paths: vec![EntityPath::new(Vec::new(), Id(1)); n],
            elsewhere: 0,
            layers: 1,
            counted: None,
            cut: Default::default(),
            own_cut: Default::default(),
            suspect: false,
            cross_grain: false,
            turns: Vec::new(),
            bent: None,
            pending: false,
            mirrored: false,
            number: 9,
            numbered: Default::default(),
        };
        let group = |name: &str, dim: StdDim, category: Category, rows: Vec<Row>| Group {
            kind: GroupKind::Material { material: Id(1), name: name.into(), dim, fit: Fit::Standard },
            category,
            rows,
            total: None,
            mass: None,
            cost: None,
        };
        let bought = Group { kind: GroupKind::Bought, category: Category::Bought, rows: vec![], total: None, mass: None, cost: None };
        // Thicknesses equal as shown, at 0.1: the length decides.
        let parts = vec![row("b", [100.0, 50.0, 18.0004], 1), row("a", [300.0, 50.0, 17.9998], 4), row("c", [300.0, 60.0, 18.0], 2)];
        let mut groups = vec![
            bought.clone(),
            group("Pin", StdDim::Thickness(27.0), Category::Solid, vec![]),
            group("CP", StdDim::Thickness(18.0), Category::Sheet, parts),
            group("CP", StdDim::Thickness(22.0), Category::Sheet, vec![]),
        ];
        let title = |g: &Group| match &g.kind {
            GroupKind::Material { name, dim, .. } => format!("{name} {}", dim_key(*dim)[0]),
            _ => "bought".to_owned(),
        };
        // OpenCutList's: by type, name, then the thickest first; the bought items last.
        arrange(&mut groups, &PartsOptions::default(), 0.1);
        assert_eq!(groups.iter().map(title).collect::<Vec<_>>(), ["Pin 27", "CP 22", "CP 18", "bought"]);
        // Its rows the longest first, then the widest; lettered in that order.
        let rows = &groups[2].rows;
        assert_eq!(
            rows.iter().map(|r| (r.name.as_str(), r.number_text())).collect::<Vec<_>>(),
            [("c", "A".to_owned()), ("a", "B".into()), ("b", "C".into())]
        );
        // Another: names first, the thinnest groups first.
        let s = PartsOptions {
            groups: vec![SortKey::new(GroupKey::Thickness, true)],
            parts: vec![SortKey::new(PartKey::Name, true)],
            ..Default::default()
        }
        .complete();
        arrange(&mut groups, &s, 0.1);
        assert_eq!(groups.iter().map(title).collect::<Vec<_>>(), ["CP 18", "CP 22", "Pin 27", "bought"]);
        assert_eq!(groups[0].rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["a", "b", "c"]);
        assert_eq!(groups[0].rows[0].number_text(), "A");
        // By group, the first of each is alike; continuous, the sequence goes on through them.
        groups[1].rows = vec![row("d", [10.0, 10.0, 22.0], 1)];
        let mut numbers = |style, continuous| {
            arrange(&mut groups, &PartsOptions { numbering: Numbering { style, continuous }, ..s.clone() }, 0.1);
            groups.iter().flat_map(|g| &g.rows).map(Row::number_text).collect::<Vec<_>>()
        };
        assert_eq!(numbers(NumberStyle::Letters, false), ["A", "B", "C", "A"]);
        assert_eq!(numbers(NumberStyle::Letters, true), ["A", "B", "C", "D"]);
        assert_eq!(numbers(NumberStyle::Digits, false), ["1", "2", "3", "1"]);
        assert_eq!(numbers(NumberStyle::Digits, true), ["1", "2", "3", "4"]);
    }

    #[test]
    fn a_part_keeps_its_whole_model_letter_when_filtered() {
        let row = |c: u64, name: &str, length: f64| Row {
            component: Id(c),
            material: None,
            name: name.into(),
            material_name: Some("Chêne".into()),
            article: false,
            dims: Some([length, 50.0, 18.0]),
            paths: vec![EntityPath::new(Vec::new(), Id(1))],
            elsewhere: 0,
            layers: 1,
            counted: None,
            cut: Default::default(),
            own_cut: Default::default(),
            suspect: false,
            cross_grain: false,
            turns: Vec::new(),
            bent: None,
            pending: false,
            mirrored: false,
            number: 0,
            numbered: Default::default(),
        };
        let group = |rows: Vec<Row>| Group {
            kind: GroupKind::Material { material: Id(1), name: "Chêne".into(), dim: StdDim::Thickness(18.0), fit: Fit::Standard },
            category: Category::Solid,
            rows,
            total: None,
            mass: None,
            cost: None,
        };
        use skraft_model::cutlist::{arrange, keep_numbers};
        let s = PartsOptions::default();
        let mut whole = vec![group(vec![row(1, "Montant", 800.0), row(2, "Tablette", 600.0), row(3, "Pied", 400.0)])];
        arrange(&mut whole, &s, 0.1);
        // « Tablette » alone: still B, not A.
        let filter = Filter { text: "TABLE".into() };
        let kept: Vec<Row> = whole[0].rows.iter().filter(|r| filter.keeps(r)).cloned().collect();
        let mut left = vec![group(kept)];
        arrange(&mut left, &s, 0.1);
        keep_numbers(&mut left, &whole);
        assert_eq!(left[0].rows.iter().map(|r| (r.name.as_str(), r.number_text())).collect::<Vec<_>>(), [("Tablette", "B".to_owned())]);
        // The material's name is searched too.
        assert!(Filter { text: "chene mont".into() }.keeps(&whole[0].rows[0]));
    }

    /// A group laid out with a part of it selected in the view: that part alone, though none is
    /// checked; all of them selected, or none, the group as a rule.
    #[test]
    fn a_group_laid_out_keeps_to_the_parts_shown() {
        use glam::{DAffine3, DVec3};
        use skraft_model::{Document, History, Operation, Primitive, Subject};
        let mut h = History::new(Document::new());
        let context = h.document().root();
        let mut place = |x: f64| {
            let primitive = Primitive::Box { origin: DVec3::X * x, size: DVec3::new(300.0 + x, 200.0, 18.0) };
            h.apply(Operation::AddPrimitive { context, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap().created[0]
        };
        let (one, two) = (place(0.0), place(500.0));
        let hold = skraft_kernel::Held::default();
        let mut e = Editor::new(h.document().clone(), Box::new(hold.clone()));
        hold.settle(|| e.poll());
        let mut list = PartsListState::default();
        let of = list.groups(&e)[0].kind.group();
        let whole = (Subject::from(of), Limit::None);
        assert_eq!(list.group_scope(&e, of), whole);
        let alone = Subject::Occurrences(vec![EntityPath::root(one)]);
        e.select(vec![one]);
        assert_eq!(list.group_scope(&e, of), (alone.clone(), Limit::Shown(1)));
        e.select(vec![one, two]);
        assert_eq!(list.group_scope(&e, of), whole);
        e.select(vec![]);
        // A search does as the selection.
        let name = list.groups(&e)[0].rows.iter().find(|r| r.paths[0].entity == one).unwrap().name.clone();
        list.filter = Filter { text: name };
        assert_eq!(list.group_scope(&e, of), (alone, Limit::Shown(1)));
    }
}
