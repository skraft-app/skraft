//! A part's or a module's box (docs/decisions/0069-resource-editors-in-modal-boxes.md),
//! OpenCutList's « Propriétés de la pièce »: its name, a part's material and finish picked in
//! their lists, where it comes from, its description and URL; what is added to a part to cut it
//! (docs/ui/parts-list.md#allowances) and its properties, each on a page of their own. Edited on a draft of the document: « Valider » applies what was done there in one
//! step, « Annuler » nothing. On several components at once (the parts checked in the parts
//! list, docs/decisions/0083-parts-list-checked-parts.md): a notice says so, the values they
//! share shown, the others « Plusieurs valeurs », a change applied to each; no name nor view.

use skraft_i18n::t;
use skraft_model::{Allowance3, Component, ComponentKind, Document, Family, Id, Operation, PropTarget, Source, Spec, measure};
use skraft_tools::camera::ORBIT_SPEED;

pub use super::draft::Answer;
use super::draft::DraftOps;
use crate::commands::Action;
use crate::docs::DocId;
use crate::kit::style::Tip;
use crate::kit::widgets::{FieldLook, FormField, ModalBox, Reset, SumBase, confirm_buttons, form, live_area, live_field, live_link};
use crate::workspaces::common::cards::{material_choice, material_choice_mixed, props, source_label};

/// The description's height, in lines.
const DESCRIPTION_ROWS: usize = 3;
/// The room a form keeps after its fields, as the material's box.
const TOOLS_ROOM: f32 = 26.0;
/// The box's content width (points).
const WIDTH: f32 = 520.0;
/// The view's height (points).
const VIEW_HEIGHT: f32 = 240.0;
/// Its buttons' side, and their glyphs' (points).
const VIEW_BUTTON: f32 = 28.0;
const VIEW_GLYPH: f32 = 18.0;
/// The room before « Tout voir », under the views (points).
const VIEW_GAP: f32 = 8.0;
/// The handles' prefix (docs/control-protocol.md).
const ID: &str = "component_box";
/// Where the count goes in the notice of several components, set in bold.
const SCOPE_MARK: &str = "\u{1}";

/// The box open on a component of a document.
pub struct Dialog {
    pub doc: DocId,
    pub component: Id,
    /// The other components edited with it (decision 0083): their values shown when they
    /// share one, a change applied to each.
    others: Vec<Id>,
    /// The description and URL as the box opened: left so, each component keeps its own.
    notes: (String, String),
    /// Each part's own allowances and the texts showing them, as the box opened: a text left so
    /// (or emptied), each part keeps its own.
    allowances: Vec<(Id, Allowance3)>,
    opened: [String; 3],
    /// The same of the layers each is glued up from.
    layers: Vec<(Id, u32)>,
    opened_layers: String,
    /// The document as the box has changed it, and how.
    draft: DraftOps,
    texts: Texts,
    /// The page asked for: « Générales » is shown where there is no such page.
    page: Page,
    /// The name's field has been given the focus (once, as the box opens).
    focused: bool,
    /// Its view: where it looks from (radians, about Z from the X axis, and above the ground),
    /// its zoom (1: framed on it).
    yaw: f64,
    pitch: f64,
    zoom: f64,
    /// The direction its scale frames it from: a view's button, or where « Tout voir » found
    /// it; turned, it keeps its scale.
    framed: glam::DVec3,
    /// How far it is moved across the view, in its widths and heights (down positive).
    pan: glam::DVec2,
    /// What the view draws, made again when the draft changes (`edits`, the changes counted).
    content: Option<(u64, std::rc::Rc<crate::system::thumbnails::Content>)>,
    edits: u64,
}

/// The views of its buttons: where they look from (yaw, pitch), as the view bar's.
fn view_angles(view: View) -> (f64, f64) {
    use std::f64::consts::FRAC_PI_2;
    match view {
        View::Iso => (-std::f64::consts::FRAC_PI_4, (1.0f64 / 3.0f64.sqrt()).asin()),
        View::Top => (-FRAC_PI_2, FRAC_PI_2),
        View::Front => (-FRAC_PI_2, 0.0),
        View::Right => (0.0, 0.0),
    }
}

/// The direction it looks from at `yaw` and `pitch`.
fn eye_of(yaw: f64, pitch: f64) -> glam::DVec3 {
    glam::DVec3::new(pitch.cos() * yaw.cos(), pitch.cos() * yaw.sin(), pitch.sin())
}

/// A view of its buttons.
#[derive(Clone, Copy, PartialEq)]
enum View {
    Iso,
    Top,
    Front,
    Right,
}

/// A page of the box, OpenCutList's tabs.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    General,
    Cutting,
    Axes,
    Properties,
}

/// The texts of the box's fields, as typed.
#[derive(Default)]
struct Texts {
    name: String,
    description: String,
    url: String,
    /// Its own allowances: along its length, its width, its thickness.
    allowances: [String; 3],
    /// How many layers it is glued up from.
    layers: String,
}

/// The layers of the parts among `components`, and the text showing them: their number when they
/// share it, else empty.
fn layers_of(document: &Document, components: &[Id]) -> (Vec<(Id, u32)>, String) {
    let layers: Vec<(Id, u32)> = components.iter().filter_map(|id| document.part(*id).ok().map(|p| (*id, p.layers))).collect();
    let text = common_by(&layers, |(_, n)| *n).map(|n| n.to_string()).unwrap_or_default();
    (layers, text)
}

/// A number of layers typed.
fn layers(text: &str) -> Option<u32> {
    text.trim().parse().ok().filter(|n| (1..=skraft_model::MAX_LAYERS).contains(n))
}

/// The own allowances of the parts among `components`.
fn allowances_of(document: &Document, components: &[Id]) -> Vec<(Id, Allowance3)> {
    components.iter().filter_map(|id| document.part(*id).ok().map(|p| (*id, p.allowances))).collect()
}

/// The texts of `allowances`, along each dimension: what they share, else empty.
fn allowance_texts(document: &Document, allowances: &[(Id, Allowance3)]) -> [String; 3] {
    let units = &document.settings().units;
    [0, 1, 2].map(|k| common_by(allowances, |(_, a)| a.to_array()[k]).map(|x| units.exact_number(x)).unwrap_or_default())
}

/// An allowance typed: a length not negative.
fn allowance(text: &str, document: &Document) -> Option<f64> {
    measure::length(text.trim(), &document.settings().units, 0.0).ok().filter(|x| *x >= 0.0)
}

impl Dialog {
    /// The box on the component `component` of `document`; none for the model or an unknown one.
    pub fn edit(doc: DocId, document: &Document, component: Id) -> Option<Dialog> {
        let c = document.component(component).ok()?;
        if component == document.root() {
            return None;
        }
        let allowances = allowances_of(document, &[component]);
        let opened = allowance_texts(document, &allowances);
        let (layers, opened_layers) = layers_of(document, &[component]);
        let texts = Texts {
            name: c.name.clone(),
            description: c.description.clone(),
            url: c.url.clone(),
            allowances: opened.clone(),
            layers: opened_layers.clone(),
        };
        let (yaw, pitch) = view_angles(View::Iso);
        Some(Dialog {
            doc,
            component,
            others: Vec::new(),
            notes: (texts.description.clone(), texts.url.clone()),
            allowances,
            opened,
            layers,
            opened_layers,
            draft: DraftOps::new(document.clone(), Vec::new()),
            texts,
            page: Page::General,
            focused: false,
            yaw,
            pitch,
            zoom: 1.0,
            framed: eye_of(yaw, pitch),
            pan: glam::DVec2::ZERO,
            content: None,
            edits: 0,
        })
    }

    /// The box on several `components` of `document` at once (decision 0083): the model and
    /// unknown ones left out, each once; one alone, its own box.
    pub fn edit_many(doc: DocId, document: &Document, components: &[Id]) -> Option<Dialog> {
        let mut ids: Vec<Id> = Vec::new();
        for id in components {
            if *id != document.root() && document.component(*id).is_ok() && !ids.contains(id) {
                ids.push(*id);
            }
        }
        let mut d = Dialog::edit(doc, document, *ids.first()?)?;
        if ids.len() == 1 {
            return Some(d);
        }
        let all: Vec<&Component> = ids.iter().filter_map(|id| document.component(*id).ok()).collect();
        let shared = |f: fn(&Component) -> &String| common(&all, f).cloned().unwrap_or_default();
        d.allowances = allowances_of(document, &ids);
        d.opened = allowance_texts(document, &d.allowances);
        let allowances = d.opened.clone();
        (d.layers, d.opened_layers) = layers_of(document, &ids);
        let layers = d.opened_layers.clone();
        d.texts = Texts { name: String::new(), description: shared(|c| &c.description), url: shared(|c| &c.url), allowances, layers };
        d.notes = (d.texts.description.clone(), d.texts.url.clone());
        d.others = ids[1..].to_vec();
        Some(d)
    }

    /// Opened on `page`, the one last chosen in such a box.
    pub fn at_page(self, page: Page) -> Dialog {
        Dialog { page, ..self }
    }

    pub fn page(&self) -> Page {
        self.page
    }

    /// Every component it edits: its own, then the others.
    fn all(&self) -> Vec<Id> {
        std::iter::once(self.component).chain(self.others.iter().copied()).collect()
    }

    /// Applies `op` to the draft and keeps it, unless refused. Changes in a row to the same
    /// values of the same component are one: the last replaces the one before.
    pub fn apply(&mut self, op: Operation) {
        let same = |a: &Operation, b: &Operation| match (a, b) {
            (Operation::RenameComponent { .. }, Operation::RenameComponent { .. })
            | (Operation::SetComponentNotes { .. }, Operation::SetComponentNotes { .. })
            | (Operation::SetSource { .. }, Operation::SetSource { .. })
            | (Operation::SetSymmetric { .. }, Operation::SetSymmetric { .. })
            | (Operation::SetAllowances { .. }, Operation::SetAllowances { .. })
            | (Operation::SetLayers { .. }, Operation::SetLayers { .. })
            | (Operation::SetAxesKept { .. }, Operation::SetAxesKept { .. }) => true,
            (Operation::PaintPart { layer: x, .. }, Operation::PaintPart { layer: y, .. }) => x == y,
            _ => false,
        };
        // Several components edited: each its own operations.
        let target = |o: &Operation| match o {
            Operation::RenameComponent { component, .. }
            | Operation::SetComponentNotes { component, .. }
            | Operation::SetSource { component, .. }
            | Operation::SetSymmetric { component, .. } => Some(*component),
            Operation::PaintPart { part, .. }
            | Operation::SetAllowances { part, .. }
            | Operation::SetLayers { part, .. }
            | Operation::SetAxesKept { part, .. } => Some(*part),
            _ => None,
        };
        let same = |a: &Operation, b: &Operation| same(a, b) && target(a) == target(b);
        if self.draft.apply(op, same) {
            self.edits += 1;
        }
    }

    /// On `document` as it has become (a material changed in its own box, opened from here), what
    /// was done here done again on it.
    pub fn rebase(&mut self, document: &Document) {
        self.draft.rebase(document.clone());
    }

    /// What validating applies to the document, in one step: none when nothing was done.
    pub fn operation(&mut self) -> Option<Operation> {
        self.draft.operation()
    }

    /// Its name, unless empty or another component's.
    fn bad_name(&self) -> bool {
        if !self.others.is_empty() {
            return false;
        }
        let name = self.texts.name.trim();
        name.is_empty() || self.draft.document().components().any(|c| c.id != self.component && c.name == name)
    }

    /// Whether an allowance cannot be read: empty, it leaves each part its own.
    fn bad_allowance(&self) -> bool {
        let shown = self.texts.allowances.iter().zip(self.takes_allowance()).filter(|(_, takes)| *takes);
        shown.map(|(t, _)| t).any(|t| !t.trim().is_empty() && allowance(t, self.draft.document()).is_none())
    }

    /// Whether the number of layers cannot be read: empty, it leaves each part its own.
    fn bad_layers(&self) -> bool {
        let text = &self.texts.layers;
        self.takes_layers() && !text.trim().is_empty() && layers(text).is_none()
    }

    /// Draws the box: what was answered, and what its rows asked (applied to the draft by the
    /// app).
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        thumbnails: &mut crate::system::thumbnails::Thumbnails,
        editor: &skraft_tools::Editor,
        nav: &crate::prefs::Navigation,
    ) -> (Answer, Vec<Action>) {
        let mut clicked = None;
        let mut actions = Vec::new();
        let Ok(c) = self.draft.document().component(self.component) else { return (Answer::Cancel, actions) };
        let kind = if c.is_part() { t!("panel.entity_info.type_part") } else { t!("panel.entity_info.type_module") };
        let many = 1 + self.others.len();
        let title = if many > 1 {
            skraft_i18n::tp!("component_box.title_many", many)
        } else {
            t!("component_box.title", kind = kind, name = c.name)
        };
        let target = PropTarget::Component(self.component);
        let mut pages = vec![Page::General];
        // A module is not cut, nor what no material makes a sheet or a bar of.
        if self.allowances.len() == many && self.takes_allowance().contains(&true) {
            pages.push(Page::Cutting);
        }
        pages.push(Page::Axes);
        // The properties are each component's own: not edited at once.
        if many == 1 && props::any(self.draft.document(), &target) {
            pages.push(Page::Properties);
        }
        let page = if pages.contains(&self.page) { self.page } else { Page::General };
        let (bad_name, bad_cutting) = (self.bad_name(), self.bad_allowance() || self.bad_layers());
        let bad = bad_name || bad_cutting;
        let mut picked = None;
        let modal = ModalBox::form(egui::Id::unique(ID), WIDTH, title).show(ctx, |parts| {
            if pages.len() > 1 {
                let of = |p: &Page| match p {
                    Page::General => (t!("component_box.page.general"), "general", bad_name),
                    Page::Cutting => (t!("material_box.tab.cutting"), "cutting", bad_cutting),
                    Page::Axes => (t!("component_box.page.axes"), "axes", false),
                    Page::Properties => (t!("component_box.page.properties"), "properties", false),
                };
                let labels: Vec<String> = pages.iter().map(|p| of(p).0).collect();
                let wrong: Vec<bool> = pages.iter().map(|p| of(p).2).collect();
                let shown = pages.iter().position(|p| *p == page).unwrap_or(0);
                picked = parts.tabs(&labels, shown, &wrong, |k| format!("{ID}:page:{}", of(&pages[k]).1));
            }
            match page {
                Page::General if many > 1 => parts.body(|ui| {
                    scope_notice(ui, many);
                    self.general_many(ui, &mut actions);
                }),
                Page::Cutting => parts.body(|ui| {
                    if many > 1 {
                        scope_notice(ui, many);
                    }
                    self.cutting(ui, &mut actions);
                }),
                Page::Axes => parts.body(|ui| {
                    if many > 1 {
                        scope_notice(ui, many);
                    }
                    self.axes(ui, &mut actions);
                }),
                Page::General => parts.body(|ui| {
                    self.view(ui, thumbnails, editor, nav);
                    ui.add_space(12.0);
                    self.general(ui, &mut actions);
                }),
                Page::Properties => parts.body(|ui| props::section(ui, self.draft.document(), &target, String::new(), &mut actions)),
            }
            let message = if bad_name { Some(t!("component_box.bad_name")) } else { bad.then(|| t!("material_box.bad_value")) };
            parts.message(message.as_deref());
            parts.foot(|ui| clicked = confirm_buttons(ui, ID, t!("material_box.ok"), !bad, t!("material_box.cancel")));
        });
        if let Some(k) = picked {
            self.page = pages[k];
        }
        let answer = Answer::of(clicked, &modal, bad);
        self.read();
        (answer, actions)
    }

    /// Its view, OpenCutList's: the draft's look of it, turned, moved and zoomed as the 3D
    /// view ([`Self::navigate`]),
    /// framed again by a double click; its views' buttons down its left side.
    fn view(
        &mut self,
        ui: &mut egui::Ui,
        thumbnails: &mut crate::system::thumbnails::Thumbnails,
        editor: &skraft_tools::Editor,
        nav: &crate::prefs::Navigation,
    ) {
        let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), VIEW_HEIGHT), egui::Sense::click_and_drag());
        crate::kit::handles::publish(|| format!("{ID}:view"), rect);
        self.navigate(ui, &response, rect, nav);
        if response.double_clicked() {
            self.fit();
        }
        let content = match &self.content {
            Some((at, c)) if *at == self.edits => c.clone(),
            _ => {
                let c = std::rc::Rc::new(crate::system::thumbnails::Content::of(self.draft.document(), self.component));
                self.content = Some((self.edits, c.clone()));
                c
            }
        };
        let eye = eye_of(self.yaw, self.pitch);
        let ppp = ui.ctx().pixels_per_point();
        let size = [(rect.width() * ppp).round() as u32, (rect.height() * ppp).round() as u32].map(|x| x.clamp(16, 4096));
        // On the box's own ground, unframed, as OpenCutList's.
        let ground = egui::Rgba::from(ui.visuals().window_fill);
        let ground = [ground.r(), ground.g(), ground.b()];
        if let Some(texture) = thumbnails.preview(editor, content, (eye, self.framed), (self.zoom, self.pan), size, ground) {
            let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            ui.painter().image(texture, rect, uv, egui::Color32::WHITE);
        }
        // Its views down its left side, then « Tout voir », centred on its height.
        let height = 5.0 * VIEW_BUTTON + 4.0 * ui.spacing().item_spacing.y + VIEW_GAP;
        let column = egui::Rect::from_min_size(egui::pos2(rect.left(), rect.center().y - height / 2.0), egui::vec2(VIEW_BUTTON, height));
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(column).layout(egui::Layout::top_down(egui::Align::Min)));
        let buttons = [
            (View::Iso, crate::kit::icons::VIEW_ISO, t!("component_box.view.iso"), "iso"),
            (View::Top, crate::kit::icons::VIEW_TOP, t!("component_box.view.top"), "top"),
            (View::Front, crate::kit::icons::VIEW_FRONT, t!("component_box.view.front"), "front"),
            (View::Right, crate::kit::icons::VIEW_RIGHT, t!("component_box.view.right"), "right"),
        ];
        for (view, icon, tip, handle) in buttons {
            let (yaw, pitch) = view_angles(view);
            let on = (self.yaw - yaw).abs() < 1e-9 && (self.pitch - pitch).abs() < 1e-9;
            let r = crate::kit::widgets::IconButton::new(icon, VIEW_BUTTON, VIEW_GLYPH).lit(on).show(&mut ui).tip(tip);
            crate::kit::handles::publish(|| format!("{ID}:view:{handle}"), r.rect);
            if r.clicked() {
                (self.yaw, self.pitch) = (yaw, pitch);
                self.fit();
            }
        }
        ui.add_space(VIEW_GAP);
        let r = crate::kit::widgets::IconButton::new(crate::kit::icons::EXTENTS, VIEW_BUTTON, VIEW_GLYPH)
            .show(&mut ui)
            .tip(t!("component_box.view.fit"));
        crate::kit::handles::publish(|| format!("{ID}:view:fit"), r.rect);
        if r.clicked() {
            self.fit();
        }
    }

    /// Its view moved as the 3D view's, by the navigation preferences
    /// ([`crate::kit::navigate::moves`]); Shift with the left button moves it too.
    fn navigate(&mut self, ui: &mut egui::Ui, response: &egui::Response, rect: egui::Rect, nav: &crate::prefs::Navigation) {
        let m = crate::kit::navigate::moves(ui, response, nav);
        self.turn(m.orbit);
        self.pan += (m.pan + m.shift_drag) / glam::DVec2::new(f64::from(rect.width()), f64::from(rect.height()));
        if m.zoom != 0.0 {
            self.zoom_by(m.zoom);
        }
        if response.hovered() {
            // The wheel the view's, not the box's.
            ui.input_mut(|i| i.smooth_scroll_delta = egui::Vec2::ZERO);
        }
    }

    /// Turned by `d` points of a drag (right: about Z, down: from higher).
    fn turn(&mut self, d: glam::DVec2) {
        self.yaw -= d.x * ORBIT_SPEED;
        let half = std::f64::consts::FRAC_PI_2;
        self.pitch = (self.pitch + d.y * ORBIT_SPEED).clamp(-half, half);
    }

    /// Zoomed by `steps` of 15 % (positive: closer).
    fn zoom_by(&mut self, steps: f64) {
        self.zoom = (self.zoom * crate::kit::navigate::factor_of(steps)).clamp(0.2, 20.0);
    }

    /// Framed again, as seen from where it looks now.
    fn fit(&mut self) {
        self.zoom = 1.0;
        self.pan = glam::DVec2::ZERO;
        self.framed = eye_of(self.yaw, self.pitch);
    }

    /// « Générales »: its name (focused, as the box opens), a part's material and finish, where
    /// it comes from, its description and URL.
    fn general(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let Ok(c) = self.draft.document().component(self.component) else { return };
        let bad_name = self.bad_name();
        let doc = self.draft.document();
        let texts = &mut self.texts;
        let focused = &mut self.focused;
        let id = self.component;
        form(ui, |f| {
            f.row(&t!("panel.entity_info.name"), false, |ui| {
                let look = field_look(ui.available_width(), bad_name, "name", egui::Align2::LEFT_CENTER, None);
                let r = live_field(ui, egui::Id::unique("component_box.name"), &mut texts.name, look);
                if !*focused {
                    r.request_focus();
                    *focused = true;
                }
            });
            if let ComponentKind::Part(p) = &c.kind {
                f.row(&t!("panel.entity_info.material"), false, |ui| {
                    let on_part = |m: &skraft_model::Material| m.family() == Family::Material;
                    let none = t!("panel.materials.none_material");
                    if let Some(m) =
                        material_choice(ui, doc, ("component_box_material", id), p.material, ui.available_width(), on_part, none)
                    {
                        actions.push(Action::apply(Operation::PaintPart { part: id, layer: Family::Material, material: m }));
                    }
                });
                f.row(&t!("panel.entity_info.finish"), false, |ui| {
                    let seen = |m: &skraft_model::Material| m.family() == Family::Finish;
                    let none = t!("panel.materials.none");
                    if let Some(m) = material_choice(ui, doc, ("component_box_finish", id), p.finish, ui.available_width(), seen, none) {
                        actions.push(Action::apply(Operation::PaintPart { part: id, layer: Family::Finish, material: m }));
                    }
                });
            }
            source_row(f, c, actions);
            // Optional both: what it is, in the user's words; where it comes from.
            f.block(&t!("material_box.description"), |ui| {
                let look = field_look(ui.available_width() - TOOLS_ROOM, false, "description", egui::Align2::LEFT_TOP, None);
                live_area(ui, egui::Id::unique("component_box.description"), &mut texts.description, look, DESCRIPTION_ROWS);
            });
            f.row(&t!("material_box.url"), false, |ui| {
                let look = field_look(ui.available_width(), false, "url", egui::Align2::LEFT_CENTER, Some("https://"));
                live_link(ui, egui::Id::unique("component_box.url"), &mut texts.url, look);
            });
        });
    }

    /// « Générales » of several components: what they share, else « Plusieurs valeurs »; a
    /// value picked set on each. Their materials and finishes when all are parts.
    fn general_many(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let ids = self.all();
        let doc = self.draft.document();
        let all: Vec<&Component> = ids.iter().filter_map(|id| doc.component(*id).ok()).collect();
        let parts: Vec<(Id, &skraft_model::Part)> = all
            .iter()
            .filter_map(|c| match &c.kind {
                ComponentKind::Part(p) => Some((c.id, p)),
                _ => None,
            })
            .collect();
        let mixed = t!("component_box.mixed");
        let texts = &mut self.texts;
        let id = self.component;
        form(ui, |f| {
            if parts.len() == all.len() {
                for (layer, label, none, salt) in [
                    (Family::Material, t!("panel.entity_info.material"), t!("panel.materials.none_material"), "component_box_material"),
                    (Family::Finish, t!("panel.entity_info.finish"), t!("panel.materials.none"), "component_box_finish"),
                ] {
                    let of = |p: &skraft_model::Part| if layer == Family::Material { p.material } else { p.finish };
                    let current = common_by(&parts, |(_, p)| of(p));
                    f.row(&label, false, |ui| {
                        let keep = |m: &skraft_model::Material| m.family() == layer;
                        let width = ui.available_width();
                        if let Some(m) = material_choice_mixed(ui, doc, (salt, id), current, width, keep, (none, mixed.clone())) {
                            for (part, _) in &parts {
                                actions.push(Action::apply(Operation::PaintPart { part: *part, layer, material: m }));
                            }
                        }
                    });
                }
            }
            // Where they come from.
            let values: Vec<crate::kit::widgets::FormValue> = Source::ALL
                .iter()
                .map(|s| crate::kit::widgets::FormValue { label: source_label(*s), help: String::new(), enabled: true })
                .collect();
            let at = common_by(&all, |c| c.source).and_then(|s| Source::ALL.iter().position(|x| *x == s));
            if let Some(k) = f.list_mixed(&t!("panel.entity_info.source"), &values, at, &mixed, &format!("{ID}:source")) {
                for c in all.iter().filter(|c| c.source != Source::ALL[k]) {
                    actions.push(Action::apply(Operation::SetSource { component: c.id, source: Source::ALL[k] }));
                }
            }
            // Typed, set on each; left as it opened, each keeps its own: « Plusieurs valeurs » in
            // the empty field when they differ.
            let differ = (common(&all, |c| &c.description).is_none(), common(&all, |c| &c.url).is_none());
            f.block(&t!("material_box.description"), |ui| {
                let hint = differ.0.then_some(mixed.as_str());
                let look = field_look(ui.available_width() - TOOLS_ROOM, false, "description", egui::Align2::LEFT_TOP, hint);
                live_area(ui, egui::Id::unique("component_box.description"), &mut texts.description, look, DESCRIPTION_ROWS);
            });
            f.row(&t!("material_box.url"), false, |ui| {
                let hint = if differ.1 { mixed.as_str() } else { "https://" };
                let look = field_look(ui.available_width(), false, "url", egui::Align2::LEFT_CENTER, Some(hint));
                live_link(ui, egui::Id::unique("component_box.url"), &mut texts.url, look);
            });
        });
    }

    /// « Axes », as OpenCutList's: what the parts list reads of them. Whether each is its own
    /// mirror image, its mirrored occurrences then counted with the others (docs/ui/parts-list.md#rows);
    /// for parts, whether the list leaves their axes unchecked (docs/ui/parts-list.md#orientation).
    /// Several: all, none, or some (the mixed mark); clicked, all once not all are.
    fn axes(&self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let doc = self.draft.document();
        let all: Vec<&Component> = self.all().into_iter().filter_map(|id| doc.component(id).ok()).collect();
        // Wider labels: the warning's whole name.
        crate::kit::widgets::form_columns(ui, 5.0, |f| {
            let mut ticks = |what: &str, items: &[(Id, bool)], set: fn(Id, bool) -> Operation| {
                if tick_row(f, what, common_by(items, |i| i.1)) {
                    let on = !items.iter().all(|i| i.1);
                    actions.extend(items.iter().filter(|i| i.1 != on).map(|i| Action::apply(set(i.0, on))));
                }
            };
            let symmetric: Vec<(Id, bool)> = all.iter().map(|c| (c.id, c.symmetric)).collect();
            ticks("symmetric", &symmetric, |component, symmetric| Operation::SetSymmetric { component, symmetric });
            let parts: Option<Vec<(Id, bool)>> = all.iter().map(|c| c.as_part().map(|p| (c.id, p.axes_kept))).collect();
            if let Some(parts) = parts {
                ticks("axes_kept", &parts, |part, kept| Operation::SetAxesKept { part, kept });
            }
        });
    }

    /// What the part `id` is cut from: none for what is not made.
    fn cut_from(&self, id: Id) -> Option<&skraft_model::MaterialSpec> {
        let doc = self.draft.document();
        let c = doc.component(id).ok().filter(|c| c.source == Source::Made)?;
        match &doc.material(c.as_part()?.material?).ok()?.spec {
            Spec::Material { kind, .. } => Some(kind),
            _ => None,
        }
    }

    /// Each part's material's allowances, and where they count: nowhere for what is not cut.
    fn material_allowances(&self) -> Vec<(Allowance3, [bool; 3])> {
        let of = |(id, _): &(Id, Allowance3)| self.cut_from(*id).map(|k| (k.allowances(), k.takes_allowance())).unwrap_or_default();
        self.allowances.iter().map(of).collect()
    }

    /// Can one of the parts at least be glued up in layers?
    fn takes_layers(&self) -> bool {
        self.layers.iter().any(|(id, _)| self.cut_from(*id).is_some_and(|k| k.takes_layers()))
    }

    /// Along which dimensions an allowance counts for one of the parts at least.
    fn takes_allowance(&self) -> [bool; 3] {
        let its = self.material_allowances();
        [0, 1, 2].map(|k| its.iter().any(|(_, takes)| takes[k]))
    }

    /// « Options de débit »: how many layers the part is glued up from
    /// (docs/ui/parts-list.md#layers); what is added to the part to cut it, after its material's
    /// (docs/ui/parts-list.md#allowances), whose pencil opens its box; only along the
    /// dimensions its material takes one.
    fn cutting(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let doc = self.draft.document();
        let units = &doc.settings().units;
        let unit = units.length.symbol();
        let its = self.material_allowances();
        let labels = [
            (t!("panel.materials.allowance_length"), "allowance_length", t!("component_box.allowance_tip")),
            (t!("panel.materials.allowance_width"), "allowance_width", t!("component_box.allowance_tip")),
            (t!("panel.materials.allowance_thickness"), "allowance_thickness", t!("component_box.allowance_thickness_tip")),
        ];
        let mixed = t!("component_box.mixed");
        // One material for all: its box a click away.
        let material = common_by(&self.allowances, |(id, _)| doc.part(*id).ok().and_then(|p| p.material)).flatten();
        let edit = t!("component_box.allowance_edit");
        let differ = [0, 1, 2].map(|k| common_by(&self.allowances, |(_, a)| a.to_array()[k]).is_none());
        let glued = self.takes_layers().then(|| (self.bad_layers(), common_by(&self.layers, |(_, n)| *n).is_none()));
        let (texts, layers) = (&mut self.texts.allowances, &mut self.texts.layers);
        let icon = crate::kit::icons::option;
        form(ui, |f| {
            if let Some((bad, differ)) = glued {
                let (label, help) = (t!("component_box.layers"), t!("component_box.layers_tip"));
                let field = FormField { label: &label, unit: "", lit: false, bad, handle: &format!("{ID}:layers"), help: &help };
                f.count(icon("layers"), egui::Id::unique("component_box.layers"), layers, differ.then_some(mixed.as_str()), field);
                f.divider();
            }
            f.sum_titles([
                (icon("allowance_material"), t!("component_box.allowance_material")),
                (icon("allowance_part"), t!("component_box.allowance_part")),
            ]);
            for (k, ((label, handle, tip), text)) in labels.iter().zip(texts.iter_mut()).enumerate() {
                let taken: Vec<f64> = its.iter().filter(|(_, takes)| takes[k]).map(|(a, _)| a.to_array()[k]).collect();
                if taken.is_empty() {
                    continue;
                }
                let shown = common_by(&taken, |x| *x).map(|x| units.number(x));
                let base = SumBase {
                    text: shown.as_deref().unwrap_or(&mixed),
                    unit: if shown.is_some() { unit } else { "" },
                    edit: material.map(|_| edit.as_str()),
                };
                let bad = !text.trim().is_empty() && allowance(text, doc).is_none();
                let id = egui::Id::unique("component_box.allowance").with(*handle);
                let handle = format!("{ID}:{handle}");
                let field = FormField { label, unit, lit: false, bad, handle: &handle, help: tip };
                let clicked = f.sum(id, text, base, differ[k].then_some(mixed.as_str()), field);
                if let Some(material) = material.filter(|_| clicked) {
                    actions.push(Action::EditMaterial(material));
                }
            }
        });
    }

    /// The allowances typed, on each part's as the box opened: along a dimension left so or
    /// emptied, its own.
    fn read_allowances(&self) -> Vec<Operation> {
        let doc = self.draft.document();
        let typed: [Option<f64>; 3] = [0, 1, 2].map(|k| {
            let text = &self.texts.allowances[k];
            if *text == self.opened[k] { None } else { allowance(text, doc) }
        });
        let changed = |&(part, own): &(Id, Allowance3)| {
            let own = own.to_array();
            let allowances = Allowance3::from([0, 1, 2].map(|k| typed[k].unwrap_or(own[k])));
            let now = doc.part(part).ok()?.allowances;
            (now != allowances).then_some(Operation::SetAllowances { part, allowances })
        };
        self.allowances.iter().filter_map(changed).collect()
    }

    /// The layers typed, on each part: left as the box opened or emptied, its own.
    fn read_layers(&self) -> Vec<Operation> {
        let doc = self.draft.document();
        let typed = Some(&self.texts.layers).filter(|t| **t != self.opened_layers).and_then(|t| layers(t));
        let changed = |&(part, own): &(Id, u32)| {
            let layers = typed.unwrap_or(own);
            (doc.part(part).ok()?.layers != layers).then_some(Operation::SetLayers { part, layers })
        };
        self.layers.iter().filter_map(changed).collect()
    }

    /// What the texts read as, applied to the draft where they change it: its name, its
    /// description and URL, its allowances and layers. An empty name or another's is left (the box says so). Several
    /// components: a note typed set on each, one left as it opened each keeping its own.
    fn read(&mut self) {
        for op in self.read_allowances().into_iter().chain(self.read_layers()) {
            self.apply(op);
        }
        if !self.others.is_empty() {
            let (description, url) = (self.texts.description.trim().to_owned(), self.texts.url.trim().to_owned());
            let typed = (description != self.notes.0.trim(), url != self.notes.1.trim());
            let mut ops = Vec::new();
            for id in self.all() {
                let Ok(c) = self.draft.document().component(id) else { continue };
                let d = if typed.0 { description.clone() } else { c.description.clone() };
                let u = if typed.1 { url.clone() } else { c.url.clone() };
                if d != c.description || u != c.url {
                    ops.push(Operation::SetComponentNotes { component: id, description: d, url: u });
                }
            }
            for op in ops {
                self.apply(op);
            }
            return;
        }
        let Ok(c) = self.draft.document().component(self.component) else { return };
        let mut ops = Vec::new();
        let name = self.texts.name.trim();
        if !self.bad_name() && name != c.name {
            ops.push(Operation::RenameComponent { component: self.component, name: name.to_owned() });
        }
        let (description, url) = (self.texts.description.trim(), self.texts.url.trim());
        if description != c.description || url != c.url {
            let (description, url) = (description.to_owned(), url.to_owned());
            ops.push(Operation::SetComponentNotes { component: self.component, description, url });
        }
        for op in ops {
            self.apply(op);
        }
    }
}

/// Over what is edited on `many` components at once, a notice says so.
fn scope_notice(ui: &mut egui::Ui, many: usize) {
    let count = skraft_i18n::tp!("component_box.scope_parts", many);
    let text = t!("component_box.scope", parts = SCOPE_MARK);
    crate::kit::widgets::notice(ui, &crate::kit::widgets::notice_parts(&text, SCOPE_MARK, &count));
    ui.add_space(12.0);
}

/// A field's look in the box, published as `component_box:<handle>`.
fn field_look<'a>(width: f32, bad: bool, handle: &str, align: egui::Align2, hint: Option<&'a str>) -> FieldLook<'a> {
    FieldLook {
        hint,
        tip: None,
        width,
        align,
        lit: false,
        bad,
        addon: None,
        unit: "",
        handle: Some(format!("{ID}:{handle}")),
        reset: Reset::Empty,
    }
}

/// A row of one check box, `what` its texts' key and its handle; `on`: none when those edited
/// differ. Clicked?
fn tick_row(f: &mut crate::kit::widgets::Form, what: &str, on: Option<bool>) -> bool {
    use crate::kit::widgets::{Tick, tick};
    let (label, tip) = match what {
        "axes_kept" => (t!("panel.entity_info.axes_kept"), t!("panel.entity_info.axes_kept_tip")),
        _ => (t!("panel.entity_info.symmetric"), t!("panel.entity_info.symmetric_tip")),
    };
    // The handle on the box ticked, not the row's label.
    f.row(&label, false, |ui| {
        let r = tick(ui, on.map_or(Tick::Partly, |on| if on { Tick::Yes } else { Tick::No })).tip(tip);
        crate::kit::handles::publish(|| format!("{ID}:{what}"), r.rect);
        r.clicked()
    })
    .0
}

/// The value all of `items` share, if they do.
fn common_by<T, V: PartialEq>(items: &[T], f: impl Fn(&T) -> V) -> Option<V> {
    let mut values = items.iter().map(f);
    let first = values.next()?;
    values.all(|v| v == first).then_some(first)
}

/// The text all `components` share, if they do.
fn common<'a>(components: &[&'a Component], f: fn(&Component) -> &String) -> Option<&'a String> {
    common_by(components, |c| f(c)).filter(|_| !components.is_empty())
}

/// Where it comes from: made, bought or there already (docs/ui/parts-list.md#rows).
fn source_row(f: &mut crate::kit::widgets::Form, c: &Component, actions: &mut Vec<Action>) {
    let values: Vec<crate::kit::widgets::FormValue> = Source::ALL
        .iter()
        .map(|s| crate::kit::widgets::FormValue { label: source_label(*s), help: String::new(), enabled: true })
        .collect();
    let at = Source::ALL.iter().position(|s| *s == c.source).unwrap_or(0);
    if let Some(k) = f.list(&t!("panel.entity_info.source"), &values, at, &format!("{ID}:source"))
        && Source::ALL[k] != c.source
    {
        actions.push(Action::apply(Operation::SetSource { component: c.id, source: Source::ALL[k] }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{DAffine3, DVec3};
    use skraft_model::{EntityPath, History, Primitive};

    /// A board placed at `x`: its part.
    fn part(h: &mut History, x: f64) -> Id {
        let root = h.document().root();
        let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(100.0, 50.0, 18.0) };
        let placement = DAffine3::from_translation(DVec3::X * x);
        let occurrence = h.apply(Operation::AddPrimitive { context: root, primitive, placement, material: None }).unwrap().created[0];
        h.document().resolve(&EntityPath::root(occurrence)).unwrap().component
    }

    #[test]
    fn several_parts_take_each_change_and_keep_the_notes_left_alone() {
        let mut h = History::new(Document::new());
        let (a, b) = (part(&mut h, 0.0), part(&mut h, 200.0));
        h.apply(Operation::SetComponentNotes { component: a, description: "Chant".into(), url: "https://a".into() }).unwrap();
        // Each once; their notes differ: none shown.
        let mut d = Dialog::edit_many(DocId::default(), h.document(), &[a, b, a]).unwrap();
        assert_eq!(d.all(), vec![a, b]);
        assert!(d.texts.description.is_empty() && d.texts.url.is_empty());
        assert!(!d.bad_name(), "no name edited");
        // One change per part, none replacing the other's.
        for c in [a, b] {
            d.apply(Operation::SetSource { component: c, source: Source::Bought });
        }
        // The URL typed: set on each; the description left: each keeps its own.
        d.texts.url = "https://x".into();
        d.read();
        h.apply(d.operation().unwrap()).unwrap();
        let doc = h.document().clone();
        let (ca, cb) = (doc.component(a).unwrap(), doc.component(b).unwrap());
        assert_eq!((ca.source, cb.source), (Source::Bought, Source::Bought));
        assert_eq!((ca.description.as_str(), cb.description.as_str()), ("Chant", ""));
        assert_eq!((ca.url.as_str(), cb.url.as_str()), ("https://x", "https://x"));
        // Allowances: the length typed on both, the width left to each.
        let own = Allowance3 { width: 4.0, ..Default::default() };
        h.apply(Operation::SetAllowances { part: a, allowances: own }).unwrap();
        let mut d = Dialog::edit_many(DocId::default(), h.document(), &[a, b]).unwrap();
        assert_eq!(d.texts.allowances, ["0", "", "0"].map(String::from), "their widths differ");
        d.texts.allowances[0] = "30".into();
        d.read();
        d.texts.allowances[2] = "-1".into();
        assert!(!d.bad_allowance(), "bought: not cut, its allowances not shown");
        let kind = Some(skraft_model::MaterialKind::Solid);
        let solid = Operation::AddMaterial { name: "Wood".into(), color: [1, 2, 3], kind, spec: None };
        d.apply(solid);
        let material = d.draft.document().materials().next().map(|(id, _)| id);
        d.apply(Operation::PaintPart { part: a, layer: Family::Material, material });
        d.apply(Operation::SetSource { component: a, source: Source::Made });
        assert!(d.bad_allowance());
        d.texts.allowances[2] = "0".into();
        d.read();
        h.apply(d.operation().unwrap()).unwrap();
        let of = |c: Id| h.document().part(c).unwrap().allowances.to_array();
        assert_eq!((of(a), of(b)), ([30.0, 4.0, 0.0], [30.0, 0.0, 0.0]));
        // The layers too: typed on both; the one of the two bought is not cut, but keeps it.
        let mut d = Dialog::edit_many(DocId::default(), h.document(), &[a, b]).unwrap();
        d.texts.layers = "0".into();
        d.read();
        assert!(d.bad_layers() && d.operation().is_none());
        d.texts.layers = "2".into();
        d.read();
        h.apply(d.operation().unwrap()).unwrap();
        assert_eq!([a, b].map(|c| h.document().part(c).unwrap().layers), [2, 2]);
        // Typed back as it opened: nothing to apply.
        let mut d = Dialog::edit(DocId::default(), h.document(), a).unwrap();
        for typed in ["50", "30"] {
            d.texts.allowances[0] = typed.into();
            d.read();
        }
        assert_eq!(d.draft.document().part(a).unwrap().allowances.length, 30.0);
        // One alone: its own box.
        assert!(Dialog::edit_many(DocId::default(), &doc, &[a]).unwrap().others.is_empty());
    }
}
