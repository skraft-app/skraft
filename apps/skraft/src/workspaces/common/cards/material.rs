//! A material in the entity info: its swatch, its choice, its fields.

use skraft_tools::texture::{LookSlot, core_look};

use super::*;
use crate::kit::widgets::color::{BOX_RADIUS, color32};
use crate::kit::widgets::{self, IconButton};
use crate::workspaces::common::cards::materials;

/// A family of the catalog, as the interface names one of its items.
pub(crate) fn family_label(family: Family) -> String {
    match family {
        Family::Material => t!("panel.materials.family.material"),
        Family::Covering => t!("panel.materials.family.covering"),
        Family::Finish => t!("panel.materials.family.finish"),
    }
}

/// A material's or a covering's type, as the interface names it
/// (docs/decisions/0057-materials-on-the-definition-typed-sources.md).
pub(crate) fn kind_label(kind: MaterialKind) -> String {
    match kind {
        MaterialKind::Generic => t!("panel.materials.kind.generic"),
        MaterialKind::GenericCovering => t!("panel.materials.kind.generic_covering"),
        MaterialKind::Solid => t!("panel.materials.kind.solid"),
        MaterialKind::Sheet => t!("panel.materials.kind.sheet"),
        MaterialKind::Coat => t!("panel.materials.kind.coat"),
        MaterialKind::Sequence => t!("panel.materials.kind.sequence"),
        MaterialKind::Profile => t!("panel.materials.kind.profile"),
        MaterialKind::Veneer => t!("panel.materials.kind.veneer"),
        MaterialKind::Edge => t!("panel.materials.kind.edge"),
    }
}

/// A material picked among those `keep` lets through (`none` first, the word agreeing with the
/// row's: « Aucun » matériau, « Aucune » finish), framed as a [`framed_field`]: its name and
/// a downward triangle. `Some(choice)` when it changed.
pub(crate) fn material_choice(
    ui: &mut egui::Ui,
    doc: &Document,
    salt: (&str, Id),
    current: Option<Id>,
    width: f32,
    keep: impl Fn(&skraft_model::Material) -> bool,
    none: String,
) -> Option<Option<Id>> {
    item_choice(ui, doc, salt, Some(current), width, keep, Some(none), String::new())
}

/// [`material_choice`] for several parts at once (decision 0083): their item when they share
/// one (`current`), else the field shows `mixed` (« Plusieurs valeurs »), none marked; any item
/// picked, « Aucune » too, is returned.
pub(crate) fn material_choice_mixed(
    ui: &mut egui::Ui,
    doc: &Document,
    salt: (&str, Id),
    current: Option<Option<Id>>,
    width: f32,
    keep: impl Fn(&skraft_model::Material) -> bool,
    (none, mixed): (String, String),
) -> Option<Option<Id>> {
    item_choice(ui, doc, salt, current, width, keep, Some(none), mixed)
}

/// An item to pick among those `keep` lets through, the field showing `title` (« Aucune »
/// not offered): `Some(Some(item))` once one is picked.
pub(crate) fn material_choice_titled(
    ui: &mut egui::Ui,
    doc: &Document,
    salt: (&str, Id),
    title: String,
    width: f32,
    keep: impl Fn(&skraft_model::Material) -> bool,
) -> Option<Option<Id>> {
    item_choice(ui, doc, salt, None, width, keep, None, title)
}

/// A part's material's type icon, before its swatch in a list (OpenCutList's); none for a
/// covering's or a finish's.
pub(crate) fn kind_icon(kind: MaterialKind) -> Option<egui::ImageSource<'static>> {
    use crate::kit::icons::{KIND_GENERIC, KIND_PROFILE, KIND_SHEET, KIND_SOLID};
    match kind {
        MaterialKind::Generic => Some(KIND_GENERIC),
        MaterialKind::Solid => Some(KIND_SOLID),
        MaterialKind::Sheet => Some(KIND_SHEET),
        MaterialKind::Profile => Some(KIND_PROFILE),
        _ => None,
    }
}

/// [`material_choice`]'s field and menu: `none` the text of « no item », offered when given;
/// `current` the item chosen, none when there is not one (several parts' differing, or a title
/// to pick from): the field then shows `unset`, nothing marked. The item picked, when another.
#[allow(clippy::too_many_arguments)]
fn item_choice(
    ui: &mut egui::Ui,
    doc: &Document,
    salt: (&str, Id),
    current: Option<Option<Id>>,
    width: f32,
    keep: impl Fn(&skraft_model::Material) -> bool,
    none: Option<String>,
    unset: String,
) -> Option<Option<Id>> {
    let empty = none.clone().unwrap_or_default();
    let offer_none = none.is_some();
    let name = |m: Option<Id>| match m {
        Some(id) => doc.material(id).map_or("?".to_owned(), |m| m.name.clone()),
        None => empty.clone(),
    };
    // An item's swatch, drawn as the « Matières » card's tiles (a sequence its coats, none
    // crossed): before its name in the field and in the menu.
    let swatch = |ui: &egui::Ui, r: egui::Rect, item: Option<Id>| match item {
        Some(id) => materials::paint_material(ui, doc, r, id, 2.0),
        None => materials::paint_none(ui, r, ui.visuals().weak_text_color(), 2.0),
    };
    // A part's materials: each its type's icon before its swatch, as OpenCutList's list.
    let items: Vec<(Id, &skraft_model::Material)> = doc.materials().filter(|(_, m)| keep(m)).collect();
    let icons = !items.is_empty() && items.iter().all(|(_, m)| kind_icon(m.kind()).is_some());
    let icon_of = |item: Option<Id>| item.and_then(|id| doc.material(id).ok()).and_then(|m| kind_icon(m.kind()));
    ui.vertical(|ui| {
        let mut picked = None;
        let shown = current.map_or_else(|| unset.clone(), name);
        let mut list = crate::kit::widgets::ChoiceList::new(salt, shown).width(width);
        // The choice's swatch first, as its menu row shows it (not when nothing is chosen).
        if let Some(current) = current {
            if icons && let Some(icon) = icon_of(current) {
                list = list.icon(icon);
            }
            list = list.lead(move |ui, r| swatch(ui, r, current));
        }
        list.show(ui, |list| {
            // Each row its swatch where the menus' check boxes go: full width, the names lined up.
            let mut row = |list: &mut crate::kit::widgets::Choices<'_>, item: Option<Id>, label: &str| {
                let lead = crate::kit::style::menu_mark(move |ui, r, _| swatch(ui, r, item));
                let on = current == Some(item);
                let clicked = if icons { list.item_marks(on, icon_of(item), lead, label) } else { list.item_lead(on, lead, label) };
                if clicked && !on {
                    picked = Some(item);
                }
            };
            if offer_none {
                row(list, None, &empty);
                if !items.is_empty() {
                    list.separator();
                }
            }
            for (id, m) in &items {
                row(list, Some(*id), &m.name);
            }
        });
        picked
    })
    .inner
}

/// A sequence's coats, `width` wide: a coat of the catalog to add on top, then its coats as they
/// lie, the top one first, each moved up or down or taken out. The entity info's and the
/// material box's.
pub(crate) fn sequence_list(ui: &mut egui::Ui, doc: &Document, id: Id, m: &skraft_model::Material, width: f32, actions: &mut Vec<Action>) {
    let set = |coats: Vec<Id>| Action::apply(Operation::SetCoats { material: id, coats });
    let is_coat = |x: &skraft_model::Material| x.kind() == MaterialKind::Coat;
    if let Some(Some(coat)) = material_choice_titled(ui, doc, ("sequence_add", id), t!("panel.materials.coat_add"), width, is_coat) {
        let mut coats = m.coats().to_vec();
        coats.push(coat);
        actions.push(set(coats));
    }
    // The top one first: `k` counts from the bottom, as the sequence holds them.
    for (k, coat) in m.coats().iter().enumerate().rev() {
        ui.horizontal(|ui| {
            // Its own room between the swatch, the name and the buttons: a form's rows lay their
            // fields without any.
            ui.spacing_mut().item_spacing.x = FIELD_GAP;
            ui.set_width(width);
            let c = doc.material(*coat).ok();
            // Its swatch as the menus and the « Matières » card draw it.
            let (swatch, _) = ui.allocate_exact_size(egui::Vec2::splat(12.0), egui::Sense::hover());
            match c {
                Some(_) => materials::paint_material(ui, doc, swatch, *coat, 2.0),
                None => materials::paint_none(ui, swatch, ui.visuals().weak_text_color(), 2.0),
            }
            ui.label(c.map_or("?", |c| c.name.as_str()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if small(ui, icons::CLOSE, t!("panel.materials.coat_remove_tip"), true).clicked() {
                    let mut coats = m.coats().to_vec();
                    coats.remove(k);
                    actions.push(set(coats));
                }
                if small(ui, icons::ARROW_DOWN, t!("panel.materials.coat_down_tip"), k > 0).clicked() {
                    let mut coats = m.coats().to_vec();
                    coats.swap(k, k - 1);
                    actions.push(set(coats));
                }
                if small(ui, icons::ARROW_UP, t!("panel.materials.coat_up_tip"), k + 1 < m.coats().len()).clicked() {
                    let mut coats = m.coats().to_vec();
                    coats.swap(k, k + 1);
                    actions.push(set(coats));
                }
            });
        });
    }
}

/// A material's colour and texture in `slot`, side by side, `size` the room of the two boxes, the
/// texture winning: a textured material's colour is its image's mean, locked until the image is
/// removed (docs/render/look.md#textures). `grain`: under the image, the way the grain goes;
/// `drop`: images carried over the window go there. The entity info's and the material box's.
#[allow(clippy::too_many_arguments)]
pub(crate) fn look_boxes(
    ui: &mut egui::Ui,
    doc: &Document,
    id: Id,
    m: &skraft_model::Material,
    slot: LookSlot,
    size: egui::Vec2,
    (grain, drop): (bool, bool),
    actions: &mut Vec<Action>,
) {
    // Its own room between the two: a form's rows lay their fields without any.
    let gap = FIELD_GAP;
    let half = egui::vec2(((size.x - gap) / 2.0).max(OPTION_HEIGHT), size.y);
    let textured = slot.texture(m).is_some();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        look_half(ui, half, |ui| {
            color_field(ui, id, m, slot, half, actions);
            caption(ui, if textured { t!("panel.materials.color_mean") } else { t!("panel.materials.color") });
        });
        look_half(ui, half, |ui| {
            texture_field(ui, doc, id, m, slot, half, drop, actions);
            if grain && textured {
                grain_arrow(ui, half.x);
            } else {
                caption(ui, t!("panel.materials.texture"));
            }
        });
    });
}

/// A material's colour in `slot`, a box of `size`: picked, or its image's mean, locked, while it has a
/// texture (docs/render/look.md#textures).
pub(crate) fn color_field(
    ui: &mut egui::Ui,
    id: Id,
    m: &skraft_model::Material,
    slot: LookSlot,
    size: egui::Vec2,
    actions: &mut Vec<Action>,
) {
    let color = slot.color(m);
    if slot.texture(m).is_some() {
        locked_color_box(ui, (id, slot), color, size);
    } else if let Some(c) = color_box(ui, (id, slot), color, size) {
        actions.push(Action::apply(slot.set_color(id, m, c)));
    }
}

/// A material's texture in `slot`, a box of `size`: its image (clicked, another; its badges: taken off,
/// turned a quarter), or a dashed frame offering one.
#[allow(clippy::too_many_arguments)]
fn texture_field(
    ui: &mut egui::Ui,
    doc: &Document,
    id: Id,
    m: &skraft_model::Material,
    slot: LookSlot,
    size: egui::Vec2,
    drop: bool,
    actions: &mut Vec<Action>,
) {
    let texture = slot.texture(m);
    let thumb = texture.and_then(|t| {
        let gain = match slot {
            LookSlot::Faces => [1.0; 3],
            LookSlot::Core => core_look(m).map_or([1.0; 3], |l| l.gain),
        };
        materials::tinted_thumbnail(ui.ctx(), doc, &t.image, materials::quarters(t.rotation), gain)
    });
    let (rect, change) = match (texture, &thumb) {
        (Some(_), Some(tex)) => texture_box(ui, tex, slot, size),
        // Its image not decoded yet: its colour meanwhile, as the 3D view.
        (Some(_), None) => {
            let (rect, r) = ui.allocate_exact_size(size, egui::Sense::click());
            ui.painter().rect_filled(rect, BOX_RADIUS, color32(slot.color(m)));
            widgets::focus_ring(ui, &r, rect, BOX_RADIUS);
            (rect, r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked())
        }
        (None, _) => empty_texture_box(ui, slot, size),
    };
    if change {
        actions.push(Action::PickTexture(id, slot));
    }
    if drop {
        drop_target(ui, rect);
        return;
    }
    if texture.is_some() && remove_badge(ui, rect, id, slot) {
        actions.push(Action::apply(slot.set_texture(id, m, None, None, None)));
    }
    // A quarter turn more at each click: the grain the other way.
    if let Some(t) = texture
        && rotate_badge(ui, rect, id, slot)
    {
        let rotation = f64::from((materials::quarters(t.rotation) + 1) % 4) * std::f64::consts::FRAC_PI_2;
        let texture = Some(skraft_model::Texture { rotation, ..t.clone() });
        actions.push(Action::apply(slot.set_texture(id, m, texture, None, None)));
    }
}

/// Under a texture's image, `width` wide: an arrow along it, captioned, the way the grain
/// goes on the parts — their length, which the image's width follows, turned as shown
/// (docs/render/look.md#textures).
fn grain_arrow(ui: &mut egui::Ui, width: f32) {
    let (rect, r) = ui.allocate_exact_size(egui::vec2(width, GRAIN_HEIGHT), egui::Sense::hover());
    let visuals = ui.visuals();
    let ink = if r.hovered() { visuals.text_color() } else { visuals.weak_text_color() };
    let painter = ui.painter();
    let font = egui::TextStyle::Small.resolve(ui.style());
    let text = painter.layout_no_wrap(t!("panel.materials.grain"), font, ink);
    // The line broken around its caption, in its middle.
    let y = rect.center().y;
    let gap = text.size().x / 2.0 + 6.0;
    let stroke = egui::Stroke::new(1.0, ink);
    let (left, right) = (rect.left() + 1.0, rect.right() - 1.0);
    painter.line_segment([egui::pos2(left, y), egui::pos2(rect.center().x - gap, y)], stroke);
    crate::kit::overlay::arrow(painter, egui::pos2(rect.center().x + gap, y), egui::pos2(right, y), GRAIN_HEAD, stroke);
    painter.galley(rect.center() - text.size() / 2.0, text, ink);
    crate::kit::handles::publish(|| "material_box:grain".to_owned(), rect);
    r.tip(t!("panel.materials.grain_tip"));
}

/// The grain's arrow: its row's height, its head's length (points).
const GRAIN_HEIGHT: f32 = 20.0;
const GRAIN_HEAD: f32 = 7.0;

/// The small unframed button of the material's rows (a coat moved or taken out, a texture
/// removed).
fn small(ui: &mut egui::Ui, icon: egui::ImageSource<'static>, tip: String, enabled: bool) -> egui::Response {
    IconButton::new(icon, SMALL_ICON, SMALL_ICON).enabled(enabled).show(ui).tip(tip)
}

/// A [`small`] button's icon (points).
const SMALL_ICON: f32 = 12.0;

/// The height of a material's colour or texture box in the entity info (points).
const TEXTURE_HEIGHT: f32 = 64.0;

/// One half of the look row, its box of `size`: its box, its caption under it, centred.
fn look_half(ui: &mut egui::Ui, size: egui::Vec2, add: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(egui::vec2(size.x, size.y * 2.0), egui::Layout::top_down(egui::Align::Center), |ui| {
        ui.set_width(size.x);
        ui.spacing_mut().item_spacing.y = 2.0;
        add(ui)
    });
}

/// The caption under a box of the look row.
fn caption(ui: &mut egui::Ui, text: String) {
    ui.label(crate::kit::style::caption(text));
}

/// An editable colour box of `size` (docs/ui/interface.md#colours): the colour picked, when
/// changed.
fn color_box(ui: &mut egui::Ui, key: (Id, LookSlot), color: [u8; 3], size: egui::Vec2) -> Option<[u8; 3]> {
    let (r, picked) = crate::kit::widgets::color::color_box(ui, ("material_color", key), color, size, true);
    r.tip(t!("panel.materials.color_tip"));
    picked
}

/// A textured material's colour, its image's mean: shown, locked, copied only.
fn locked_color_box(ui: &mut egui::Ui, key: (Id, LookSlot), color: [u8; 3], size: egui::Vec2) {
    let (r, _) = crate::kit::widgets::color::color_box(ui, ("material_color", key), color, size, false);
    widgets::picture_badge(ui, r.rect, egui::Align2::RIGHT_BOTTOM, icons::LOCK, SMALL_ICON);
    r.on_hover_cursor(egui::CursorIcon::NotAllowed).tip(t!("panel.materials.color_locked_tip"));
}

/// A texture's image of `size`, its middle filling it, the whole image under the pointer: its
/// rect, and whether it was clicked (to change it).
fn texture_box(ui: &mut egui::Ui, tex: &egui::TextureHandle, slot: LookSlot, size: egui::Vec2) -> (egui::Rect, bool) {
    let (rect, r) = ui.allocate_exact_size(size, egui::Sense::click());
    materials::paint_texture(ui, tex, rect, true, BOX_RADIUS);
    widgets::focus_ring(ui, &r, rect, BOX_RADIUS);
    let r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
    crate::kit::handles::publish(|| handle(slot, "texture"), rect);
    let clicked = r
        .tip_ui(|ui| {
            ui.label(t!("panel.materials.texture_change_tip"));
            // The whole image, turned as on the parts.
            let [w, h] = tex.resolution().map(|v| v.max(1) as f32);
            let scale = (THUMB_PREVIEW / w.max(h)).min(1.0);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(w, h) * scale, egui::Sense::hover());
            materials::paint_texture(ui, tex, rect, false, 4.0);
        })
        .clicked();
    (rect, clicked)
}

/// The texture's box without an image: a dashed frame offering to add one; its rect, and whether
/// it was clicked.
fn empty_texture_box(ui: &mut egui::Ui, slot: LookSlot, size: egui::Vec2) -> (egui::Rect, bool) {
    let (rect, r) = ui.allocate_exact_size(size, egui::Sense::click());
    crate::kit::handles::publish(|| handle(slot, "texture"), rect);
    let visuals = ui.visuals();
    let ink = if r.hovered() { visuals.text_color() } else { visuals.weak_text_color() };
    let painter = ui.painter();
    painter.rect_filled(rect, BOX_RADIUS, visuals.extreme_bg_color);
    crate::kit::overlay::dashed_rect(painter, rect.shrink(0.5), egui::Stroke::new(1.0, ink), crate::kit::overlay::GHOST);
    widgets::focus_ring(ui, &r, rect, BOX_RADIUS);
    let icon = egui::Rect::from_center_size(rect.center() - egui::vec2(0.0, 8.0), egui::Vec2::splat(20.0));
    egui::Image::new(icons::IMAGE).tint(ink).paint_at(ui, icon);
    let font = egui::TextStyle::Small.resolve(ui.style());
    ui.painter().text(rect.center() + egui::vec2(0.0, 12.0), egui::Align2::CENTER_CENTER, t!("panel.materials.texture_add"), font, ink);
    let clicked = r.on_hover_cursor(egui::CursorIcon::PointingHand).tip(t!("panel.materials.texture_tip")).clicked();
    (rect, clicked)
}

/// Over a texture box, images carried over the window: where one dropped goes, lit in the
/// accent (docs/render/look.md#textures).
fn drop_target(ui: &egui::Ui, rect: egui::Rect) {
    let visuals = ui.visuals();
    let accent = visuals.selection.stroke.color;
    let painter = ui.painter();
    // Over what the box showed: opaque.
    painter.rect_filled(rect, BOX_RADIUS, visuals.extreme_bg_color);
    painter.rect_filled(rect, BOX_RADIUS, visuals.selection.bg_fill);
    crate::kit::overlay::dashed_rect(painter, rect.shrink(1.0), egui::Stroke::new(2.0, accent), crate::kit::overlay::GHOST);
    // In the body's size, or the small one wrapped when the box is narrow (the entity info's).
    let text = |style: egui::TextStyle| {
        let mut job =
            egui::text::LayoutJob::simple(t!("panel.materials.texture_drop"), style.resolve(ui.style()), accent, rect.width() - 8.0);
        job.halign = egui::Align::Center;
        painter.layout_job(job)
    };
    let mut galley = text(egui::TextStyle::Body);
    if galley.rows.len() > 1 {
        galley = text(egui::TextStyle::Small);
    }
    // Centred lines: the galley's x is their middle.
    painter.galley(egui::pos2(rect.center().x, rect.center().y - galley.size().y / 2.0), galley, accent);
}

/// The texture's remove button, over its box's top right corner: whether it was clicked.
fn remove_badge(ui: &mut egui::Ui, rect: egui::Rect, id: Id, slot: LookSlot) -> bool {
    let key = ui.make_persistent_id(("texture_remove", id, slot));
    let r = widgets::badge_button(ui, rect, egui::Align2::RIGHT_TOP, icons::CLOSE, SMALL_ICON - 2.0, key)
        .tip(t!("panel.materials.texture_remove_tip"));
    crate::kit::handles::publish(|| handle(slot, "texture_remove"), r.rect);
    r.clicked()
}

/// The texture's quarter turn button, over its box's bottom left corner: whether it was clicked.
fn rotate_badge(ui: &mut egui::Ui, rect: egui::Rect, id: Id, slot: LookSlot) -> bool {
    let key = ui.make_persistent_id(("texture_rotate", id, slot));
    let r = widgets::badge_button(ui, rect, egui::Align2::LEFT_BOTTOM, icons::ROTATE, SMALL_ICON, key)
        .tip(t!("panel.materials.texture_rotate_tip"));
    crate::kit::handles::publish(|| handle(slot, "texture_rotate"), r.rect);
    r.clicked()
}

/// The handle of a texture box's `part` (docs/control-protocol.md).
fn handle(slot: LookSlot, part: &str) -> String {
    match slot {
        LookSlot::Faces => format!("info:{part}"),
        LookSlot::Core => format!("info:core_{part}"),
    }
}

/// A texture's preview (points) under the pointer.
const THUMB_PREVIEW: f32 = 256.0;

/// The material chosen in its card, in the entity info: its family, « Modifier… », which opens
/// its box (docs/ui/catalog.md), then its first rows
/// (docs/decisions/0069-resource-editors-in-modal-boxes.md): its name, type, colour and texture (its
/// image turned by quarter turns), a coat's colour; the others — a texture's size, a coat's blend
/// and intensity, a sequence's coats, its type's values — are its box's. How many parts show it
/// is the card's.
pub(super) fn material_info(ui: &mut egui::Ui, doc: &Document, id: Id, actions: &mut Vec<Action>) {
    let Ok(m) = doc.material(id) else { return };
    // Its family, its name; a material's or a covering's type, among its family's: how it is
    // counted.
    let icon = kind_icon(m.kind()).unwrap_or(icons::MATERIALS);
    let edit = format!("{}…", t!("panel.materials.edit"));
    if CardHead::new(icon, family_label(m.family())).edit(edit, "", "info:material_edit").show(ui) {
        actions.push(Action::EditMaterial(id));
    }
    let width = ui.available_width();
    card_label(ui, t!("panel.entity_info.name"));
    if let Some(name) = text_field(ui, (id, 2), &m.name, width) {
        actions.push(Action::apply(Operation::EditMaterial { material: id, name, color: m.color }));
    }
    let kind = m.kind();
    card_label(ui, t!("panel.materials.kind_label"));
    let kinds = m.family().kinds();
    let labels: Vec<String> = kinds.iter().map(|k| kind_label(*k)).collect();
    let current = kind_label(kind);
    // Each type its icon (a finish's have none), the chosen one's in the field.
    let icons = kinds.iter().all(|k| kind_icon(*k).is_some());
    let mut picked = None;
    let mut field = crate::kit::widgets::ChoiceList::new(("material_kind", id), current.clone()).handle("info:material_kind").width(width);
    if icons && let Some(icon) = kind_icon(kind) {
        field = field.icon(icon);
    }
    field.show(ui, |list| {
        for (k, label) in labels.iter().enumerate() {
            let on = *label == current;
            let icon = if icons { kind_icon(kinds[k]) } else { None };
            let clicked = if icons { list.option_icon(on, true, icon, label.clone(), "") } else { list.item(on, label) };
            if clicked && !on {
                picked = Some(k);
            }
        }
    });
    if let Some(k) = picked {
        actions.push(Action::SetMaterialKind(id, kinds[k]));
    }
    if m.family() == Family::Finish {
        // A coat's colour alone: a sequence's is its coats' (docs/decisions/0057-materials-on-the-definition-typed-sources.md).
        if m.kind() == MaterialKind::Coat {
            card_label(ui, t!("panel.materials.color"));
            if let Some(c) = color_box(ui, (id, LookSlot::Faces), m.color, egui::vec2(width, TEXTURE_HEIGHT)) {
                actions.push(Action::apply(Operation::EditMaterial { material: id, name: m.name.clone(), color: c }));
            }
        }
    } else {
        card_row(ui);
        let drop = crate::system::file::info_drop_target(ui.ctx(), id);
        look_boxes(ui, doc, id, m, LookSlot::Faces, egui::vec2(width, TEXTURE_HEIGHT), (false, drop), actions);
    }
}
