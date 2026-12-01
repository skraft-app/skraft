//! The modal dialogs and the command palette.

use super::*;

impl SkraftApp {
    /// The dialog choosing what a view shows (decision 0051), on the shown document.
    pub(super) fn view_picker_dialog(&mut self, ctx: &egui::Context) {
        let Some(d) = self.docs.active_mut() else { return };
        let Some(mut picker) = d.sheet.picker.take() else { return };
        let doc = d.id;
        match picker.show(ctx, &d.editor, &mut self.viewport.thumbnails, doc) {
            crate::workspaces::drawing::dialogs::view_picker::Answer::Open => d.sheet.picker = Some(picker),
            crate::workspaces::drawing::dialogs::view_picker::Answer::Cancel => {}
            crate::workspaces::drawing::dialogs::view_picker::Answer::Done(subject) => {
                if let Err(e) = crate::workspaces::drawing::sheet::picked(&mut d.editor, &mut d.sheet, picker.purpose, subject) {
                    self.toasts.push(Note::error(t!("notice.op_failed", op = t!("operation.set_element")), e));
                }
            }
        }
    }

    /// The dialog naming what was just made (docs/tools/quick-tools.md): opened by an editor (its tool's
    /// « Nommage des pièces ») or by a toast's « Renommer »; gone with its document or what it names.
    pub(super) fn naming_dialog(&mut self, ctx: &egui::Context) {
        for d in self.docs.iter_mut() {
            if let Some(n) = d.editor.take_naming()
                && self.naming.is_none()
            {
                self.naming = Some(crate::workspaces::common::dialogs::naming::Dialog::new(d.id, n));
            }
        }
        let Some(dialog) = &mut self.naming else { return };
        let Some(d) = self.docs.by_id_mut(dialog.doc).filter(|d| d.editor.naming_of(dialog.naming.target).is_some()) else {
            self.naming = None;
            return;
        };
        let editor = &mut d.editor;
        let naming = dialog.naming.clone();
        match dialog.show(ctx, |name| editor.name_refusal(&naming, name)) {
            crate::workspaces::common::dialogs::naming::Answer::Open => {}
            crate::workspaces::common::dialogs::naming::Answer::Cancel => self.naming = None,
            crate::workspaces::common::dialogs::naming::Answer::Name(name) => {
                if let Err(e) = editor.give_name(&naming, &name) {
                    self.toasts.push(Note::error(t!("notice.op_failed", op = t!("operation.rename")), e));
                }
                self.naming = None;
            }
        }
    }

    /// Opens the export box on the shown document (docs/io/export.md), on the last choice, the
    /// parts of the whole model and of the selection counted (the same in every format).
    pub(super) fn open_export(&mut self) {
        let Some(d) = self.docs.active() else { return };
        let model = model_stem(&d.name());
        let count = |selection| d.editor.export_plan(selection, &model, skraft_model::ExportFormat::Step).map(|p| p.parts);
        // The last run's choice, else the user's defaults (decision 0067).
        let choice = self.prefs.presets.last::<crate::workspaces::common::dialogs::export::Choice>(&d.editor.document().settings().units);
        self.export = Some(crate::workspaces::common::dialogs::export::Dialog::new(d.id, choice, count(false), count(true)));
    }

    /// The export box: « Exporter » has the kernel write the file, then asks where to save it.
    pub(super) fn export_dialog(&mut self, ctx: &egui::Context) {
        let Some(dialog) = &mut self.export else { return };
        let Some(d) = self.docs.by_id_mut(dialog.doc) else {
            self.export = None;
            return;
        };
        use crate::workspaces::common::dialogs::export::{Answer, Choice};
        let names = self.prefs.presets.names::<Choice>();
        match dialog.show(ctx, &names) {
            Answer::Open => {}
            Answer::Cancel => self.export = None,
            Answer::Export { selection, choice } => {
                let model = model_stem(&d.name());
                d.editor.export(selection, &model, choice.format());
                self.prefs.presets.set_last(&choice);
                self.export = None;
            }
            Answer::Preset(event, choice) => {
                let units = d.editor.document().settings().units.clone();
                match self.prefs.presets.handle(event, &choice, &units) {
                    crate::presets::Handled::Fill(choice) => dialog.choice = choice,
                    crate::presets::Handled::Changed(said) => self.toasts.push(Note::success(said)),
                    crate::presets::Handled::Refused(why) => self.toasts.push(Note::info(why)),
                }
            }
        }
    }

    /// Opens the cutting plan's box of a group (decision 0067): on its settings, else the user's
    /// defaults.
    pub(super) fn open_cutting(&mut self, material: skraft_model::Id, dim: skraft_model::StdDim) {
        use skraft_model::cutting::CuttingSettings;
        let Some(d) = self.docs.active() else { return };
        let doc = d.editor.document();
        let units = doc.settings().units.clone();
        let settings = doc.cutting(material, dim).cloned().unwrap_or_else(|| self.prefs.presets.mine::<CuttingSettings>(&units));
        let name = doc.material(material).map(|m| m.name.clone()).unwrap_or_default();
        let subject = match crate::workspaces::parts::table::dim_text(dim, &units) {
            Some(dim) => format!("{name} / {dim}"),
            None => name,
        };
        self.cutting = crate::workspaces::parts::dialogs::cutting::Dialog::new(d.id, doc, material, dim, subject, settings);
    }

    /// The cutting plan's box: « Calculer » keeps its settings as the group's and shows its plan;
    /// its presets kept in the preferences.
    pub(super) fn cutting_dialog(&mut self, ctx: &egui::Context) {
        use crate::presets::Handled;
        use crate::workspaces::parts::dialogs::cutting::Answer;
        let Some(dialog) = &mut self.cutting else { return };
        let Some(d) = self.docs.by_id_mut(dialog.doc) else {
            self.cutting = None;
            return;
        };
        let units = d.editor.document().settings().units.clone();
        let names = self.prefs.presets.names::<skraft_model::cutting::CuttingSettings>();
        let (material, dim) = (dialog.material, dialog.dim);
        match dialog.show(ctx, &units, &names) {
            Answer::Open => {}
            Answer::Cancel => self.cutting = None,
            Answer::EditMaterial => {
                d.editor.choose_material(Some(material));
                self.cutting = None;
            }
            Answer::Run(settings) => {
                if d.editor.document().cutting(material, dim) != Some(&settings) {
                    let op = skraft_model::Operation::SetCutting { material, dim, settings: Some(settings) };
                    if let Err(e) = d.editor.apply(op) {
                        self.toasts.push(Note::error(t!("notice.op_failed", op = t!("operation.set_cutting")), e));
                    }
                }
                d.parts_list.show_plan(material, dim);
                self.cutting = None;
            }
            Answer::Preset(event, current) => match self.prefs.presets.handle(event, &current, &units) {
                Handled::Fill(settings) => dialog.fill(settings, &units),
                Handled::Changed(said) => self.toasts.push(Note::success(said)),
                Handled::Refused(why) => self.toasts.push(Note::info(why)),
            },
        }
    }

    /// « Empreindre »: the selection imprinted at once, else the tool; the kernel's answer opens
    /// the confirmation (`imprint_dialog`).
    pub(super) fn start_imprint(&mut self) {
        if let Some(d) = self.docs.active_mut() {
            d.editor.start_imprint();
        }
    }

    pub(super) fn imprint_dialog(&mut self, ctx: &egui::Context) {
        for d in self.docs.iter_mut() {
            let Some(plan) = d.editor.take_imprint_plan() else { continue };
            if plan.link_count() == 0 {
                d.editor.end_imprint();
                self.toasts.push(Note::info(t!("error.model.nothing_to_imprint")));
            } else if self.imprint.is_none() {
                self.imprint = Some(crate::workspaces::modelling::dialogs::imprint::Dialog::new(d.id, d.editor.document(), plan));
            }
        }
        let Some(dialog) = &mut self.imprint else { return };
        let Some(d) = self.docs.by_id_mut(dialog.doc) else {
            self.imprint = None;
            return;
        };
        let units = d.editor.document().settings().units.clone();
        match dialog.show(ctx, &units) {
            crate::workspaces::modelling::dialogs::imprint::Answer::Open => {}
            crate::workspaces::modelling::dialogs::imprint::Answer::Cancel => {
                d.editor.end_imprint();
                self.imprint = None;
            }
            crate::workspaces::modelling::dialogs::imprint::Answer::Imprint(around, deep) => {
                d.editor.imprint(&dialog.plan, around, deep);
                self.imprint = None;
            }
        }
    }

    /// Deleting a coat that sequences lay: it leaves them, once confirmed (decision 0057).
    pub(super) fn delete_coat_prompt(&mut self, ctx: &egui::Context) {
        let Some((doc, coat, count)) = self.deleting_coat else { return };
        let Some(name) = self.docs.by_id_mut(doc).and_then(|d| d.editor.document().material(coat).ok().map(|m| m.name.clone())) else {
            self.deleting_coat = None;
            return;
        };
        let mut chosen = None;
        let modal = modal(ctx, egui::Id::unique("delete_coat"), 360.0, t!("delete_coat.title"), |ui| {
            ui.label(skraft_i18n::tp!("delete_coat.question", count, name = name));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                match crate::kit::widgets::confirm_buttons(ui, "delete_coat", t!("delete_coat.delete"), true, t!("delete_coat.cancel")) {
                    Some(crate::kit::widgets::Confirm::Ok) => chosen = Some(true),
                    Some(crate::kit::widgets::Confirm::Cancel) => chosen = Some(false),
                    None => {}
                }
            });
        });
        if ui_key(ctx, egui::Key::Enter) {
            chosen = chosen.or(Some(true));
        }
        if modal.should_close() {
            chosen = chosen.or(Some(false));
        }
        if let Some(delete) = chosen {
            self.deleting_coat = None;
            if delete && let Some(d) = self.docs.by_id_mut(doc) {
                let _ = d.editor.apply(skraft_model::Operation::DeleteMaterial { material: coat });
            }
        }
    }

    /// « Enregistrer les modifications de « X » ? », while a modified document is closing.
    pub(super) fn save_prompt(&mut self, ctx: &egui::Context) {
        let Some(id) = self.closing.as_ref().and_then(|c| c.asking) else { return };
        let Some(name) = self.docs.index_of(id).and_then(|i| self.docs.get(i)).map(|d| d.name()) else {
            self.closing = None;
            return;
        };
        let mut chosen = None;
        let modal = modal(ctx, egui::Id::unique("save_prompt"), 360.0, t!("save_prompt.title"), |ui| {
            ui.label(t!("save_prompt.question", name = name));
            ui.weak(t!("save_prompt.note"));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if crate::kit::widgets::TextButton::new(t!("save_prompt.dont_save")).show(ui).clicked() {
                    chosen = Some(Answer::DontSave);
                }
                match crate::kit::widgets::confirm_buttons(ui, "save_prompt", t!("save_prompt.save"), true, t!("save_prompt.cancel")) {
                    Some(crate::kit::widgets::Confirm::Ok) => chosen = Some(Answer::Save),
                    Some(crate::kit::widgets::Confirm::Cancel) => chosen = Some(Answer::Cancel),
                    None => {}
                }
            });
        });
        if ui_key(ctx, egui::Key::Enter) {
            chosen = chosen.or(Some(Answer::Save));
        }
        if modal.should_close() {
            chosen = chosen.or(Some(Answer::Cancel));
        }
        if let Some(a) = chosen {
            self.answer(a);
        }
    }

    /// The window over a document being loaded (docs/ui/loading.md): the file
    /// read, its preview meshes, its final meshes, each with how far it is, until the last final
    /// mesh; « Annuler » (or Esc) stops it all. Shown once a load has lasted [`LOAD_WINDOW_AFTER`]
    /// (a small file would only flash it).
    pub(super) fn loading_window(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let loading: Vec<(DocId, LoadKind)> = self.docs.iter().filter_map(|d| d.editor.loading().map(|l| (d.id, l.kind.clone()))).collect();
        // The shown document's textures, prepared whatever draws it: a load waits for them too.
        let shown = self.docs.active().map(|d| d.id);
        let textures = match self.docs.active() {
            Some(d) => self.viewport.textures_progress(ctx, d.editor.document()),
            None => (0, 0),
        };
        let waiting = textures.0 < textures.1;
        self.loads_seen.retain(|id, _| loading.iter().any(|(l, _)| l == id) || (waiting && shown == Some(*id)));
        for (id, kind) in loading {
            self.loads_seen.entry(id).or_insert((now, kind));
        }
        let Some(d) = self.docs.active() else { return };
        let Some((since, kind)) = self.loads_seen.get(&d.id).cloned() else { return };
        // None once the meshes are all there, the textures still coming.
        let load = d.editor.loading().cloned();
        if now - since < LOAD_WINDOW_AFTER {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(LOAD_WINDOW_AFTER - (now - since)));
            return;
        }
        let title = match &kind {
            LoadKind::Open => t!("loading.open", name = d.name()),
            LoadKind::Import { name } => t!("loading.import", name = name),
        };
        let row = |ui: &mut egui::Ui, label: String, done: usize, total: usize, current: bool| {
            ui.label(label);
            let fraction = if total == 0 { 0.0 } else { done as f32 / total as f32 };
            let bar = egui::ProgressBar::new(fraction).text(format!("{done} / {total}")).animate(current && done < total);
            ui.add(bar);
            ui.end_row();
        };
        let mut cancel = false;
        let modal = modal(ctx, egui::Id::unique("loading"), 380.0, title, |ui| {
            egui::Grid::new("loading_stages").num_columns(2).spacing([12.0, 8.0]).min_col_width(90.0).show(ui, |ui| {
                if let Some(load) = &load {
                    match load.reading {
                        Some(Progress::Bodies { done, total }) => row(ui, t!("loading.bodies"), done as usize, total as usize, true),
                        Some(Progress::Reading) => {
                            ui.label(t!("loading.reading"));
                            ui.add(egui::Spinner::new());
                            ui.end_row();
                        }
                        None => {}
                    }
                    let (pd, pt) = load.previews;
                    let (fd, ft) = load.finals;
                    if load.reading.is_none() || pt > 0 {
                        row(ui, t!("loading.previews"), pd, pt, pd < pt);
                        row(ui, t!("loading.finals"), fd, ft, pd >= pt);
                    }
                }
                if textures.1 > 0 {
                    row(ui, t!("loading.textures"), textures.0, textures.1, waiting);
                }
            });
            ui.add_space(10.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Only textures left: the model is there, usable without them.
                let label = if load.is_some() { t!("loading.cancel") } else { t!("loading.skip") };
                if crate::kit::widgets::TextButton::new(label).show(ui).clicked() {
                    cancel = true;
                }
            });
        });
        if modal.should_close() || ui_key(ctx, egui::Key::Escape) {
            cancel = true;
        }
        if cancel && let Some(d) = self.docs.active_mut() {
            d.editor.cancel_loading();
            let id = d.id;
            self.loads_seen.remove(&id);
        }
    }

    /// The command palette (Cmd/Ctrl+K): type to filter, ↑↓ to pick, Entrée to run.
    pub(super) fn palette_window(&mut self, ctx: &egui::Context, views: &[CommandView], actions: &mut Vec<Action>) {
        let Some(p) = &mut self.palette else { return };
        let found: Vec<&CommandView> = views
            .iter()
            .filter(|v| v.enabled && (v.menu != Menu::Debug || self.debug_menu))
            .filter(|v| commands::find(v.id).is_some_and(|c| commands::matches(&p.query, c)))
            .collect();
        // ↑↓ taken before the query field sees them: they pick a row, never move its cursor.
        let (up, down, enter, escape) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                i.key_pressed(egui::Key::Enter),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if down {
            p.picked = (p.picked + 1).min(found.len().saturating_sub(1));
        }
        if up {
            p.picked = p.picked.saturating_sub(1);
        }
        p.picked = p.picked.min(found.len().saturating_sub(1));
        let mut run = None;
        let mut open = !escape;
        let top = self.ribbon_bottom.map_or(80.0, |b| (b - ctx.content_rect().top() + 8.0).max(80.0));
        // A fixed id: the title changes with the language.
        let shown = egui::Window::new(t!("palette.title"))
            .id(egui::Id::unique("command_palette"))
            .collapsible(false)
            .resizable(false)
            .title_bar(false)
            .fixed_size([crate::kit::style::window_width(ctx, 600.0), 0.0])
            // Below the ribbon when a document is shown, never over it.
            .anchor(egui::Align2::CENTER_TOP, [0.0, top])
            .show(ctx, |ui| {
                let r = ui.add(
                    egui::TextEdit::singleline(&mut p.query)
                        .hint_text(ellipsis(t!("palette.hint")))
                        .margin(egui::vec2(8.0, 6.0))
                        .desired_width(f32::INFINITY),
                );
                // Only when lost: asked every frame, it would reset the field's key filter (the
                // arrows would then move the focus to a row for a frame) and break dead keys.
                if !r.has_focus() {
                    r.request_focus();
                }
                if r.changed() {
                    p.picked = 0;
                    p.at_top = false;
                }
                ui.separator();
                let mut list = egui::ScrollArea::vertical().max_height(480.0).min_scrolled_height(480.0);
                if !std::mem::replace(&mut p.at_top, true) {
                    list = list.vertical_scroll_offset(0.0);
                }
                list.show(ui, |ui| {
                    // In menu order, each menu's commands under its name.
                    let mut header = None;
                    for (k, v) in found.iter().enumerate() {
                        if k == 0 || found[k - 1].menu != v.menu {
                            if k > 0 {
                                ui.add_space(6.0);
                            }
                            header = Some(palette_header(ui, v.menu));
                        }
                        let row = palette_row(ui, v, k == p.picked).tip(v.id);
                        if k == p.picked && (up || down) {
                            // A section's first row brings its name along.
                            let first = k == 0 || found[k - 1].menu != v.menu;
                            let rect = match header {
                                Some(h) if first => h.union(row.rect),
                                _ => row.rect,
                            };
                            ui.scroll_to_rect(rect, None);
                        }
                        if row.clicked() {
                            run = Some(v.id);
                        }
                    }
                    if found.is_empty() {
                        ui.weak(t!("palette.none"));
                    }
                });
            });
        if let Some(shown) = shown {
            crate::kit::handles::publish(|| "palette".into(), shown.response.rect);
        }
        if enter {
            run = run.or_else(|| found.get(p.picked).map(|v| v.id));
        }
        if let Some(id) = run {
            open = false;
            actions.push(Action::Command(id));
        }
        if !open {
            self.palette = None;
        }
    }
}

/// A document's name without its extension: the model's, an export's top product.
fn model_stem(name: &str) -> String {
    std::path::Path::new(name).file_stem().map_or_else(|| name.to_owned(), |s| s.to_string_lossy().into_owned())
}

/// One of the app's modal boxes, under `id`, `width` wide: egui's popup frame with room around
/// the content, buttons roomier than the app's compact ones, its title and the room under it,
/// then `body`.
pub(crate) fn modal<R>(
    ctx: &egui::Context,
    id: egui::Id,
    width: f32,
    title: impl Into<egui::RichText>,
    body: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::ModalResponse<R> {
    modal_with_tools(ctx, id, width, title, |_| {}, body)
}

/// A [`modal`] box with `tools` at its title's right end, right to left (an action box's
/// « Préréglages » and « Aide », decision 0067).
pub(crate) fn modal_with_tools<R>(
    ctx: &egui::Context,
    id: egui::Id,
    width: f32,
    title: impl Into<egui::RichText>,
    tools: impl FnOnce(&mut egui::Ui),
    body: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::ModalResponse<R> {
    let frame = egui::Frame::popup(&ctx.global_style()).inner_margin(egui::Margin::same(MODAL_MARGIN));
    // Narrower in a narrow window (a phone's, docs/ui/touch.md): its margins and a gap on either
    // side.
    let width = crate::kit::style::fit_width(ctx, width, &frame);
    let shown = egui::Modal::new(id).area(crate::kit::style::modal_area(ctx, id)).frame(frame).show(ctx, |ui| {
        ui.set_width(width);
        ui.spacing_mut().button_padding = MODAL_BUTTON_PADDING;
        ui.horizontal(|ui| {
            ui.heading(title);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), tools);
        });
        ui.add_space(MODAL_TITLE_GAP);
        body(ui)
    });
    // The box shown, whichever: one at a time (the user guide's images frame it).
    crate::kit::handles::publish(|| "modal".into(), shown.response.rect);
    shown
}

/// The room between a modal box's border and its content (points).
const MODAL_MARGIN: i8 = 20;

/// The padding of a modal box's buttons (points).
const MODAL_BUTTON_PADDING: egui::Vec2 = egui::vec2(14.0, 5.0);

/// The room under a modal box's title (points).
const MODAL_TITLE_GAP: f32 = 8.0;
