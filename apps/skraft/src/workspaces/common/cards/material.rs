//! A material in the entity info: its swatch, its choice, its fields.

use super::*;
use crate::kit::widgets::color::{BOX_RADIUS, color32};
use crate::kit::widgets::{self, IconButton};
use crate::workspaces::common::cards::materials;
use skraft_model::{CoveringSpec, Density, MassUnit, MaterialSpec, Per, Price, Rates, Std, TypeSpec};

/// Colours new materials take in turn (woods, then panels).
pub(crate) const NEW_COLORS: [[u8; 3]; 6] = [[196, 152, 98], [120, 78, 48], [222, 196, 150], [160, 110, 70], [235, 235, 228], [90, 92, 96]];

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
pub(super) fn material_choice(
    ui: &mut egui::Ui,
    doc: &Document,
    salt: (&str, Id),
    current: Option<Id>,
    width: f32,
    keep: impl Fn(&skraft_model::Material) -> bool,
    none: String,
) -> Option<Option<Id>> {
    item_choice(ui, doc, salt, current, width, keep, (none, true))
}

/// An item to pick among those `keep` lets through, the field showing `title` (« Aucune »
/// not offered): `Some(Some(item))` once one is picked.
pub(super) fn material_choice_titled(
    ui: &mut egui::Ui,
    doc: &Document,
    salt: (&str, Id),
    title: String,
    width: f32,
    keep: impl Fn(&skraft_model::Material) -> bool,
) -> Option<Option<Id>> {
    item_choice(ui, doc, salt, None, width, keep, (title, false))
}

/// [`material_choice`]'s field and menu: `empty` the text shown for none, and whether it is
/// offered.
fn item_choice(
    ui: &mut egui::Ui,
    doc: &Document,
    salt: (&str, Id),
    current: Option<Id>,
    width: f32,
    keep: impl Fn(&skraft_model::Material) -> bool,
    (empty, offer_none): (String, bool),
) -> Option<Option<Id>> {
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
    // Laid out as the label beside it (`field_label`): level with it.
    ui.vertical(|ui| {
        let mut picked = current;
        let mut list = crate::kit::widgets::ChoiceList::new(salt, name(current)).width(width);
        // The choice's swatch first, as its menu row shows it (not for a title: nothing chosen).
        if offer_none {
            list = list.lead(move |ui, r| swatch(ui, r, current));
        }
        list.show(ui, |list| {
            // Each row its swatch where the menus' check boxes go: full width, the names lined up.
            let mut row = |item: Option<Id>, label: &str| {
                let lead = crate::kit::style::menu_mark(move |ui, r, _| swatch(ui, r, item));
                if list.item_lead(picked == item, lead, label) {
                    picked = item;
                }
            };
            if offer_none {
                row(None, &empty);
            }
            for (id, m) in doc.materials().filter(|(_, m)| keep(m)) {
                row(Some(id), &m.name);
            }
        });
        (picked != current).then_some(picked)
    })
    .inner
}

/// A coat's rows (decision 0057): its blend, « Couvrant » or « Teintant », and its intensity.
fn coat_rows(ui: &mut egui::Ui, id: Id, m: &skraft_model::Material, width: f32, actions: &mut Vec<Action>) {
    let Some((blend, intensity)) = m.coat() else { return };
    field_label(ui, t!("panel.materials.blend"));
    let blends = [BlendMode::Cover, BlendMode::Tint];
    let labels = [t!("panel.materials.blend_cover"), t!("panel.materials.blend_tint")];
    let current = &labels[usize::from(blend == BlendMode::Tint)];
    let salt = ("coat_blend", id);
    let picked = ui.scope(|ui| crate::kit::widgets::choice_field(ui, ui.make_persistent_id(salt), Some(current), &labels, width)).inner;
    if let Some(k) = picked.and_then(|p| labels.iter().position(|l| *l == p)) {
        actions.push(Action::Apply(Operation::SetCoat { material: id, blend: blends[k], intensity }));
    }
    ui.end_row();
    field_label(ui, t!("panel.materials.intensity"));
    let shown = format!("{} %", skraft_i18n::number(&format!("{}", (intensity * 100.0).round())));
    let tip = t!("panel.materials.intensity_tip");
    let field = Field {
        hint: None,
        tip: Some(&tip),
        width,
        align: egui::Align2::RIGHT_CENTER,
        lit: false,
        addon: None,
        blur_applies: true,
        empty_applies: false,
        handle: None,
    };
    let fid = ui.make_persistent_id(("coat_intensity", id));
    if let Some(text) = ui.vertical(|ui| framed_field(ui, fid, &shown, &shown, field)).inner
        && let Ok(v) = text.trim().trim_end_matches('%').trim().replace(',', ".").parse::<f32>()
    {
        let intensity = (v / 100.0).clamp(0.0, 1.0);
        actions.push(Action::Apply(Operation::SetCoat { material: id, blend, intensity }));
    }
    ui.end_row();
}

/// A sequence's rows (decision 0057): a coat of the catalog to add on top, then its coats as
/// they lie, the top one first, each moved up or down or taken out.
fn sequence_rows(ui: &mut egui::Ui, doc: &Document, id: Id, m: &skraft_model::Material, width: f32, actions: &mut Vec<Action>) {
    let set = |coats: Vec<Id>| Action::Apply(Operation::SetCoats { material: id, coats });
    field_label(ui, t!("panel.materials.coats"));
    let is_coat = |x: &skraft_model::Material| x.kind() == MaterialKind::Coat;
    if let Some(Some(coat)) = material_choice_titled(ui, doc, ("sequence_add", id), t!("panel.materials.coat_add"), width, is_coat) {
        let mut coats = m.coats().to_vec();
        coats.push(coat);
        actions.push(set(coats));
    }
    ui.end_row();
    // The top one first: `k` counts from the bottom, as the sequence holds them.
    for (k, coat) in m.coats().iter().enumerate().rev() {
        ui.label("");
        ui.horizontal(|ui| {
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
        ui.end_row();
    }
}

/// A field of `;`-separated lengths (`18; 22`) or pairs (`2440 x 1220; 2500 x 1250`), in
/// the document's units: the values typed, when they all read as lengths above zero.
fn standards_field<const N: usize>(
    ui: &mut egui::Ui,
    salt: (&str, Id),
    values: &[[f64; N]],
    units: &Units,
    width: f32,
    tip: &str,
) -> Option<Vec<[f64; N]>> {
    let show = |f: &dyn Fn(f64) -> String| {
        values.iter().map(|v| v.iter().map(|x| f(*x)).collect::<Vec<_>>().join(" x ")).collect::<Vec<_>>().join("; ")
    };
    let shown = show(&|x| units.format(x));
    let exact = show(&|x| format!("{}{}", units.exact_number(x), units.suffix()));
    let field = Field {
        hint: None,
        tip: Some(tip),
        width,
        align: egui::Align2::LEFT_CENTER,
        lit: false,
        addon: None,
        blur_applies: true,
        empty_applies: true,
        handle: None,
    };
    let fid = ui.make_persistent_id(salt);
    let text = ui.vertical(|ui| framed_field(ui, fid, &shown, &exact, field)).inner?;
    let mut out = Vec::new();
    for item in measure::list(&text) {
        let item = item.value.trim();
        if item.is_empty() {
            continue;
        }
        let parts: Vec<&str> = item.split(['x', 'X', '×']).collect();
        let parsed: Option<Vec<f64>> = parts.iter().map(|p| measure::length(p.trim(), units, 0.0).ok().filter(|x| *x > 0.0)).collect();
        out.push(parsed?.try_into().ok()?);
    }
    Some(out)
}

/// A standard key a value may be given at — a first part, maybe a second — and its label: a
/// sheet's thicknesses and each thickness with each format, solid wood's thicknesses, a
/// profile's sections and each with each length, an edge's widths and each with each length, a
/// veneer's formats (OpenCutList's `dim`); none for a generic.
fn rate_keys(spec: &TypeSpec, units: &Units) -> Vec<(RateKey, String)> {
    let pair = |[a, b]: [f64; 2]| format!("{} x {}", units.format(a), units.format(b));
    let mut out: Vec<(RateKey, String)> = Vec::new();
    let mut with = |firsts: Vec<(Std, String)>, thens: Vec<(Std, String)>| {
        for (f, fl) in &firsts {
            out.push(((*f, None), fl.clone()));
            for (t, tl) in &thens {
                out.push(((*f, Some(*t)), format!("{fl} / {tl}")));
            }
        }
    };
    match spec {
        TypeSpec::Material(MaterialSpec::Solid { thicknesses, .. }) => {
            with(thicknesses.iter().map(|t| (Std::Thickness(*t), units.format(*t))).collect(), Vec::new())
        }
        TypeSpec::Material(MaterialSpec::Sheet { thicknesses, formats, .. }) => with(
            thicknesses.iter().map(|t| (Std::Thickness(*t), units.format(*t))).collect(),
            formats.iter().map(|f| (Std::Format(*f), pair(*f))).collect(),
        ),
        TypeSpec::Material(MaterialSpec::Profile { sections, lengths, .. }) => with(
            sections.iter().map(|s| (Std::Section(*s), pair(*s))).collect(),
            lengths.iter().map(|l| (Std::Length(*l), units.format(*l))).collect(),
        ),
        TypeSpec::Covering(CoveringSpec::Edge { widths, lengths, .. }) => with(
            widths.iter().map(|w| (Std::Width(*w), units.format(*w))).collect(),
            lengths.iter().map(|l| (Std::Length(*l), units.format(*l))).collect(),
        ),
        TypeSpec::Covering(CoveringSpec::Veneer { formats, .. }) => {
            with(formats.iter().map(|f| (Std::Format(*f), pair(*f))).collect(), Vec::new())
        }
        _ => {}
    }
    out
}

/// A value's standard key: its first part, maybe its second.
type RateKey = (Std, Option<Std>);

/// The units a value of `spec` may be given per, at a key `whole` or not (its stock known to
/// the piece: a sheet's or a profile's with its format or length, a veneer's format), as
/// OpenCutList limits its rows': per piece or per length only where the stock tells what they
/// are; a generic item by volume or by the piece.
fn per_offered(spec: &TypeSpec, whole: bool) -> Vec<Per> {
    let mut allowed: Vec<Per> = vec![Per::M3, Per::Ft3, Per::BoardFoot];
    match spec {
        TypeSpec::Material(MaterialSpec::Solid { .. }) => allowed.extend([Per::M2, Per::Ft2]),
        TypeSpec::Material(MaterialSpec::Sheet { .. }) => {
            allowed.extend([Per::M2, Per::Ft2]);
            if whole {
                allowed.extend([Per::M, Per::Ft, Per::Piece]);
            }
        }
        TypeSpec::Covering(CoveringSpec::Veneer { .. }) => allowed.extend([Per::M2, Per::Ft2, Per::M, Per::Ft, Per::Piece]),
        TypeSpec::Material(MaterialSpec::Profile { .. }) | TypeSpec::Covering(CoveringSpec::Edge { .. }) => {
            allowed.extend([Per::M, Per::Ft]);
            if whole {
                allowed.push(Per::Piece);
            }
        }
        _ => allowed.push(Per::Piece),
    }
    // The metric units first, the piece with them, the imperial ones last.
    PER_ORDER.into_iter().filter(|p| allowed.contains(p)).collect()
}

/// The units in the order offered: metric, the piece, then imperial.
const PER_ORDER: [Per; 8] = [Per::M3, Per::M2, Per::M, Per::Piece, Per::Ft3, Per::BoardFoot, Per::Ft2, Per::Ft];

/// Whether a unit is imperial (a density's mass then in pounds, never kilograms).
fn imperial_per(per: Per) -> bool {
    matches!(per, Per::Ft3 | Per::BoardFoot | Per::Ft2 | Per::Ft)
}

/// Whether a key tells its stock to the piece.
fn whole(spec: &TypeSpec, key: Option<RateKey>) -> bool {
    match key {
        None => false,
        Some((_, Some(_))) => true,
        Some((_, None)) => matches!(spec, TypeSpec::Covering(CoveringSpec::Veneer { .. })),
    }
}

/// The unit a new price of a type is given per: a sheet's or a veneer's area, solid wood's
/// volume, a bar's length, a generic item the piece; in the document's system.
fn price_per(spec: &TypeSpec, imperial: bool) -> Per {
    match (spec, imperial) {
        (TypeSpec::Material(MaterialSpec::Sheet { .. }) | TypeSpec::Covering(CoveringSpec::Veneer { .. }), false) => Per::M2,
        (TypeSpec::Material(MaterialSpec::Sheet { .. }) | TypeSpec::Covering(CoveringSpec::Veneer { .. }), true) => Per::Ft2,
        (TypeSpec::Material(MaterialSpec::Solid { .. }), false) => Per::M3,
        (TypeSpec::Material(MaterialSpec::Solid { .. }), true) => Per::BoardFoot,
        (TypeSpec::Material(MaterialSpec::Profile { .. }) | TypeSpec::Covering(CoveringSpec::Edge { .. }), false) => Per::M,
        (TypeSpec::Material(MaterialSpec::Profile { .. }) | TypeSpec::Covering(CoveringSpec::Edge { .. }), true) => Per::Ft,
        _ => Per::Piece,
    }
}

/// A unit's name after « / »: « m³ », « pièce »…
fn per_label(per: Per) -> String {
    match per {
        Per::M3 => "m³".to_owned(),
        Per::Ft3 => "ft³".to_owned(),
        Per::BoardFoot => t!("panel.materials.per.board_foot"),
        Per::M2 => "m²".to_owned(),
        Per::Ft2 => "ft²".to_owned(),
        Per::M => "m".to_owned(),
        Per::Ft => "ft".to_owned(),
        Per::Piece => t!("panel.materials.per.piece"),
    }
}

/// A value's row: its amount (empty: none) and its unit, `units` the units offered with their
/// labels; the value typed or its unit changed (`Some(None)`: taken off).
fn rate_field<U: Copy + PartialEq>(
    ui: &mut egui::Ui,
    salt: (&str, Id, usize),
    value: Option<(f64, U)>,
    fallback: U,
    offered: &[(U, String)],
    // Where the imperial units start in `offered`: a line above them.
    imperial_from: usize,
    width: f32,
) -> Option<Option<(f64, U)>> {
    let gap = ui.spacing().item_spacing.x;
    let (amount_w, unit_w) = ((width - gap) * 0.45, (width - gap) * 0.55);
    // The unit chosen while no amount is typed, kept until one is.
    let pending = ui.make_persistent_id(("rate_unit", salt));
    let unit = value
        .map(|(_, u)| u)
        .or_else(|| ui.data(|d| d.get_temp::<usize>(pending)).and_then(|k| offered.get(k)).map(|(u, _)| *u))
        .unwrap_or(fallback);
    let shown = value.map_or(String::new(), |(a, _)| skraft_i18n::number(&format!("{a}")));
    let mut out = None;
    ui.horizontal(|ui| {
        let field = Field {
            hint: None,
            tip: None,
            width: amount_w,
            align: egui::Align2::RIGHT_CENTER,
            lit: false,
            addon: None,
            blur_applies: true,
            empty_applies: true,
            handle: None,
        };
        let fid = ui.make_persistent_id(("rate_amount", salt));
        if let Some(text) = ui.vertical(|ui| framed_field(ui, fid, &shown, &shown, field)).inner {
            let text = text.trim();
            if text.is_empty() {
                out = Some(None);
            } else if let Ok(a) = text.replace(',', ".").parse::<f64>()
                && a.is_finite()
                && a >= 0.0
            {
                out = Some(Some((a, unit)));
            }
        }
        let current = offered.iter().find(|(u, _)| *u == unit).map(|(_, l)| l.clone()).unwrap_or_default();
        let mut picked = None;
        crate::kit::widgets::ChoiceList::new(("rate_per", salt), current)
            .width(unit_w)
            .handle(format!("info:rate_unit:{}:{}", salt.0, salt.2))
            .show(ui, |list| {
                for (k, (u, label)) in offered.iter().enumerate() {
                    // The metric units, then a line, then the imperial ones.
                    if k == imperial_from && k > 0 {
                        list.separator();
                    }
                    if list.item(*u == unit, label) && *u != unit {
                        picked = Some(k);
                    }
                }
            });
        if let Some(k) = picked {
            match value {
                Some((a, _)) => out = Some(Some((a, offered[k].0))),
                None => {
                    ui.data_mut(|d| d.insert_temp(pending, k));
                }
            }
        }
    });
    out
}

/// A section's title row in the entity info's grid: its name in bold, the fields' column empty.
fn section_row(ui: &mut egui::Ui, title: String) {
    let size = egui::TextStyle::Body.resolve(ui.style()).size;
    ui.label(egui::RichText::new(title).font(crate::kit::style::semibold(size)));
    ui.label("");
    ui.end_row();
}

/// The units a row offers, each with its label, and where the imperial ones start.
type Offered<U> = (Vec<(U, String)>, usize);

/// What [`rated_rows`] needs of a kind of value: its salt, its unit's offers at a key, its
/// first unit, and the value from and into an amount and a unit.
struct RateKind<'a, V, U> {
    salt: &'static str,
    offered: &'a dyn Fn(bool) -> Offered<U>,
    fallback: U,
    split: &'a dyn Fn(&V) -> (f64, U),
    make: &'a dyn Fn(f64, U) -> V,
}

/// A value list's rows, as OpenCutList's standard attributes' editor: « Par défaut » first, then
/// a row per value at a standard — its key chosen in a list (each key once), its amount, its
/// unit, its « × » —, then « Ajouter », which opens a row; a row opened is kept in the value list
/// once its amount is typed. The list changed, when it did.
#[allow(clippy::too_many_arguments)]
fn rated_rows<V: Clone, U: Copy + PartialEq>(
    ui: &mut egui::Ui,
    id: Id,
    spec: &TypeSpec,
    rated: &skraft_model::Rated<V>,
    keys: &[(RateKey, String)],
    kind: RateKind<'_, V, U>,
    width: f32,
) -> Option<skraft_model::Rated<V>> {
    let mut out: Option<skraft_model::Rated<V>> = None;
    let opened_id = ui.make_persistent_id(("rates_opened", kind.salt, id));
    let mut opened: Vec<RateKey> = ui.data(|d| d.get_temp(opened_id)).unwrap_or_default();
    // The default.
    field_label(ui, t!("panel.materials.rate_default"));
    let (offered, imperial_from) = (kind.offered)(false);
    if let Some(typed) =
        rate_field(ui, (kind.salt, id, 0), rated.default.as_ref().map(kind.split), kind.fallback, &offered, imperial_from, width)
    {
        let mut r = rated.clone();
        r.default = typed.map(|(a, u)| (kind.make)(a, u));
        out = Some(r);
    }
    ui.end_row();
    // The values at standards, then those opened, not typed yet.
    let rows: Vec<(RateKey, Option<V>)> = rated
        .by_std
        .iter()
        .map(|e| ((e.key, e.then), Some(e.value.clone())))
        .chain(opened.iter().filter(|k| !rated.by_std.iter().any(|e| (e.key, e.then) == **k)).map(|k| (*k, None)))
        .collect();
    let used: Vec<RateKey> = rows.iter().map(|(k, _)| *k).collect();
    let label_width = info_label_width(ui);
    let gap = ui.spacing().item_spacing.x;
    for (n, (key, value)) in rows.iter().enumerate() {
        // Its key, among those not taken by another row.
        let label = keys.iter().find(|(k, _)| k == key).map_or_else(|| "?".to_owned(), |(_, l)| l.clone());
        let free: Vec<&(RateKey, String)> = keys.iter().filter(|(k, _)| k == key || !used.contains(k)).collect();
        let labels: Vec<String> = free.iter().map(|(_, l)| l.clone()).collect();
        let salt = ui.make_persistent_id(("rate_key", kind.salt, id, n));
        let picked = ui.scope(|ui| crate::kit::widgets::choice_field(ui, salt, Some(&label), &labels, label_width - gap)).inner;
        let mut r = out.clone().unwrap_or_else(|| rated.clone());
        if let Some(new) = picked.and_then(|p| free.iter().find(|(_, l)| *l == p)).map(|(k, _)| *k) {
            match value {
                Some(v) => {
                    r.set(key.0, key.1, None);
                    r.set(new.0, new.1, Some(v.clone()));
                    out = Some(r.clone());
                }
                None => opened.iter_mut().filter(|k| **k == *key).for_each(|k| *k = new),
            }
        }
        ui.horizontal(|ui| {
            let (offered, imperial_from) = (kind.offered)(whole(spec, Some(*key)));
            let current = value.as_ref().map(kind.split);
            if let Some(typed) =
                rate_field(ui, (kind.salt, id, n + 1), current, kind.fallback, &offered, imperial_from, width - SMALL_ICON - 2.0 * gap)
            {
                r.set(key.0, key.1, typed.map(|(a, u)| (kind.make)(a, u)));
                opened.retain(|k| k != key);
                out = Some(r.clone());
            }
            if small(ui, icons::CLOSE, t!("panel.materials.rate_remove_tip"), true).clicked() {
                r.set(key.0, key.1, None);
                opened.retain(|k| k != key);
                if value.is_some() {
                    out = Some(r.clone());
                }
            }
        });
        ui.end_row();
    }
    // « Ajouter »: a row at the first key not taken.
    if let Some((first, _)) = keys.iter().find(|(k, _)| !used.contains(k)) {
        ui.label("");
        let add = crate::kit::widgets::TextButton::new(t!("panel.materials.rate_add")).icon(icons::ADD).small().show(ui);
        crate::kit::handles::publish(|| format!("info:rate_add:{}", kind.salt), add.rect);
        if add.clicked() {
            opened.push(*first);
        }
        ui.end_row();
    }
    ui.data_mut(|d| d.insert_temp(opened_id, opened));
    out
}

/// The rows of a material's or a covering's prices and densities
/// (docs/decisions/0064-material-standards-and-parts-list-groups.md): « Prix », then
/// « Masse volumique », each as OpenCutList's editor of standard attributes ([`rated_rows`]).
fn rates_rows(ui: &mut egui::Ui, doc: &Document, id: Id, m: &skraft_model::Material, width: f32, actions: &mut Vec<Action>) {
    let Some(rates) = m.spec.rates() else { return };
    let units = &doc.settings().units;
    let imperial = matches!(units.length, skraft_model::LengthUnit::Inch | skraft_model::LengthUnit::Foot);
    let spec = m.spec.type_spec();
    let currency = doc.settings().currency.symbol().to_owned();
    let keys = rate_keys(&spec, units);
    let set = |rates: Rates| Action::Apply(Operation::SetMaterialRates { material: id, rates });
    section_row(ui, t!("panel.materials.prices"));
    let prices = |whole: bool| -> Offered<Per> {
        let pers = per_offered(&spec, whole);
        let from = pers.iter().position(|p| imperial_per(*p)).unwrap_or(pers.len());
        (pers.into_iter().map(|p| (p, format!("{currency}/{}", per_label(p)))).collect(), from)
    };
    let kind = RateKind {
        salt: "price",
        offered: &prices,
        fallback: price_per(&spec, imperial),
        split: &|p: &Price| (p.amount, p.per),
        make: &|amount, per| Price { amount, per },
    };
    if let Some(prices) = rated_rows(ui, id, &spec, &rates.prices, &keys, kind, width) {
        actions.push(set(Rates { prices, ..rates.clone() }));
    }
    section_row(ui, t!("panel.materials.densities"));
    // A mass in the system of its unit, never mixed (no kg/ft): kg over the metric ones and the
    // piece, then lb over the imperial ones and the piece, last.
    let masses = |whole: bool| -> Offered<(MassUnit, Per)> {
        let offered = per_offered(&spec, whole);
        let kg = offered.iter().filter(|p| !imperial_per(**p)).map(|p| (MassUnit::Kg, *p));
        let lb = offered.iter().filter(|p| imperial_per(**p) || **p == Per::Piece).map(|p| (MassUnit::Lb, *p));
        let from = kg.clone().count();
        let all = kg.chain(lb).map(|(mass, p)| ((mass, p), format!("{}/{}", if mass == MassUnit::Kg { "kg" } else { "lb" }, per_label(p))));
        (all.collect(), from)
    };
    let kind = RateKind {
        salt: "density",
        offered: &masses,
        fallback: if imperial { (MassUnit::Lb, Per::Ft3) } else { (MassUnit::Kg, Per::M3) },
        split: &|d: &Density| (d.value, (d.mass, d.per)),
        make: &|value, (mass, per)| Density { value, mass, per },
    };
    if let Some(densities) = rated_rows(ui, id, &spec, &rates.densities, &keys, kind, width) {
        actions.push(set(Rates { densities, ..rates.clone() }));
    }
}

/// A length field (a thickness, an allowance), in the document's units: the length typed,
/// when it reads as one not negative.
fn length_field(ui: &mut egui::Ui, salt: (&str, Id), value: f64, units: &Units, width: f32, tip: &str) -> Option<f64> {
    let (shown, exact) = (units.format(value), format!("{}{}", units.exact_number(value), units.suffix()));
    let field = Field {
        hint: None,
        tip: Some(tip),
        width,
        align: egui::Align2::RIGHT_CENTER,
        lit: false,
        addon: None,
        blur_applies: true,
        empty_applies: false,
        handle: None,
    };
    let fid = ui.make_persistent_id(salt);
    let text = ui.vertical(|ui| framed_field(ui, fid, &shown, &exact, field)).inner?;
    measure::length(&text, units, value).ok().filter(|x| *x >= 0.0)
}

/// The rows of a material's or a covering's type: its standards, allowances and direction, then
/// its defaults kept or taken again (docs/decisions/0064-material-standards-and-parts-list-groups.md).
fn spec_rows(
    ui: &mut egui::Ui,
    id: Id,
    m: &skraft_model::Material,
    units: &Units,
    presets: &crate::presets::Presets,
    width: f32,
    actions: &mut Vec<Action>,
) {
    let spec = m.spec.type_spec();
    let mut edited = spec.clone();
    let lengths = |ui: &mut egui::Ui, key: &str, label: String, tip: String, values: &mut Vec<f64>| -> bool {
        field_label(ui, label);
        let pairs: Vec<[f64; 1]> = values.iter().map(|x| [*x]).collect();
        let typed = standards_field(ui, (key, id), &pairs, units, width, &tip);
        ui.end_row();
        typed.map(|v| *values = v.into_iter().map(|[x]| x).collect()).is_some()
    };
    let pairs = |ui: &mut egui::Ui, key: &str, label: String, tip: String, values: &mut Vec<[f64; 2]>| -> bool {
        field_label(ui, label);
        let typed = standards_field(ui, (key, id), values, units, width, &tip);
        ui.end_row();
        typed.map(|v| *values = v).is_some()
    };
    let length = |ui: &mut egui::Ui, key: &str, label: String, tip: String, value: &mut f64| -> bool {
        field_label(ui, label);
        let typed = length_field(ui, (key, id), *value, units, width, &tip);
        ui.end_row();
        typed.map(|v| *value = v).is_some()
    };
    let directed = |ui: &mut egui::Ui, on: &mut bool| -> bool {
        field_label(ui, t!("panel.materials.directed"));
        let changed = ui.checkbox(on, "").on_hover_text(t!("panel.materials.directed_tip")).changed();
        ui.end_row();
        changed
    };
    let allowance_tip = t!("panel.materials.allowance_tip");
    let mut changed = false;
    match &mut edited {
        TypeSpec::Material(MaterialSpec::Solid { thicknesses, allowances, directed: d }) => {
            changed |=
                lengths(ui, "std_thicknesses", t!("panel.materials.thicknesses_rough"), t!("panel.materials.lengths_tip"), thicknesses);
            changed |= length(ui, "allow_l", t!("panel.materials.allowance_length"), allowance_tip.clone(), &mut allowances.length);
            changed |= length(ui, "allow_w", t!("panel.materials.allowance_width"), allowance_tip.clone(), &mut allowances.width);
            changed |= length(
                ui,
                "allow_t",
                t!("panel.materials.allowance_thickness"),
                t!("panel.materials.allowance_thickness_tip"),
                &mut allowances.thickness,
            );
            changed |= directed(ui, d);
        }
        TypeSpec::Material(MaterialSpec::Sheet { thicknesses, formats, allowances, directed: d }) => {
            changed |= lengths(ui, "std_thicknesses", t!("panel.materials.thicknesses"), t!("panel.materials.lengths_tip"), thicknesses);
            changed |= pairs(ui, "std_formats", t!("panel.materials.formats"), t!("panel.materials.formats_tip"), formats);
            changed |= length(ui, "allow_l", t!("panel.materials.allowance_length"), allowance_tip.clone(), &mut allowances.length);
            changed |= length(ui, "allow_w", t!("panel.materials.allowance_width"), allowance_tip.clone(), &mut allowances.width);
            changed |= directed(ui, d);
        }
        TypeSpec::Material(MaterialSpec::Profile { sections, lengths: l, allowance: a }) => {
            changed |= pairs(ui, "std_sections", t!("panel.materials.sections"), t!("panel.materials.sections_tip"), sections);
            changed |= lengths(ui, "std_lengths", t!("panel.materials.lengths"), t!("panel.materials.lengths_tip"), l);
            changed |= length(ui, "allow_l", t!("panel.materials.allowance_length"), allowance_tip.clone(), a);
        }
        TypeSpec::Covering(CoveringSpec::Veneer { thickness, formats, allowances, directed: d }) => {
            changed |= length(ui, "thickness", t!("panel.materials.thickness"), t!("panel.materials.thickness_tip"), thickness);
            changed |= pairs(ui, "std_formats", t!("panel.materials.formats"), t!("panel.materials.formats_tip"), formats);
            changed |= length(ui, "allow_l", t!("panel.materials.allowance_length"), allowance_tip.clone(), &mut allowances.length);
            changed |= length(ui, "allow_w", t!("panel.materials.allowance_width"), allowance_tip.clone(), &mut allowances.width);
            changed |= directed(ui, d);
        }
        TypeSpec::Covering(CoveringSpec::Edge { thickness, widths, lengths: l, allowances }) => {
            changed |= length(ui, "thickness", t!("panel.materials.thickness"), t!("panel.materials.thickness_tip"), thickness);
            changed |= lengths(ui, "std_widths", t!("panel.materials.widths"), t!("panel.materials.lengths_tip"), widths);
            changed |= lengths(ui, "std_lengths", t!("panel.materials.lengths"), t!("panel.materials.lengths_tip"), l);
            changed |= length(ui, "allow_l", t!("panel.materials.allowance_length"), allowance_tip.clone(), &mut allowances.length);
            changed |= length(ui, "allow_w", t!("panel.materials.allowance_width"), allowance_tip, &mut allowances.width);
        }
        // Nothing to set: no defaults either.
        _ => return,
    }
    if changed && edited != spec {
        actions.push(Action::Apply(Operation::SetMaterialSpec { material: id, spec: edited }));
    }
    // Its type's presets (decision 0067): « Mes valeurs par défaut », a new material of this
    // type's, and named sets of standards; the menu's state kept by egui, per material.
    field_label(ui, t!("panel.materials.defaults"));
    ui.horizontal(|ui| {
        let names = presets.names_in(&crate::prefs::material_dictionary(spec.kind()));
        let menu_id = egui::Id::unique("material_presets").with(id);
        let mut menu = ui.data_mut(|d| d.get_temp::<crate::kit::widgets::PresetMenu>(menu_id)).unwrap_or_default();
        if let Some(event) = menu.show(ui, "info:material", &names) {
            actions.push(Action::MaterialPreset(id, event));
        }
        ui.data_mut(|d| d.insert_temp(menu_id, menu));
    });
    ui.end_row();
}

/// The small unframed button of the material's rows (a coat moved or taken out, a texture
/// removed).
fn small(ui: &mut egui::Ui, icon: egui::ImageSource<'static>, tip: String, enabled: bool) -> egui::Response {
    IconButton::new(icon, SMALL_ICON, SMALL_ICON).enabled(enabled).show(ui).tip(tip)
}

/// A [`small`] button's icon (points).
const SMALL_ICON: f32 = 12.0;

/// The height of a material's colour or texture box in the entity info (points).
const TEXTURE_HEIGHT: f32 = 64.0;

/// One half of the look row, `width` wide: its box, its caption under it, centred.
fn look_half(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(egui::vec2(width, TEXTURE_HEIGHT * 2.0), egui::Layout::top_down(egui::Align::Center), |ui| {
        ui.set_width(width);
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
fn color_box(ui: &mut egui::Ui, id: Id, color: [u8; 3], size: egui::Vec2) -> Option<[u8; 3]> {
    let (r, picked) = crate::kit::widgets::color::color_box(ui, ("material_color", id), color, size, true);
    r.tip(t!("panel.materials.color_tip"));
    picked
}

/// A textured material's colour, its image's mean: shown, locked, copied only.
fn locked_color_box(ui: &mut egui::Ui, id: Id, color: [u8; 3], size: egui::Vec2) {
    let (r, _) = crate::kit::widgets::color::color_box(ui, ("material_color", id), color, size, false);
    widgets::picture_badge(ui, r.rect, egui::Align2::RIGHT_BOTTOM, icons::LOCK, SMALL_ICON);
    r.on_hover_cursor(egui::CursorIcon::NotAllowed).tip(t!("panel.materials.color_locked_tip"));
}

/// A texture's image of `size`, its middle filling it, the whole image under the pointer: its
/// rect, and whether it was clicked (to change it).
fn texture_box(ui: &mut egui::Ui, tex: &egui::TextureHandle, size: egui::Vec2) -> (egui::Rect, bool) {
    let (rect, r) = ui.allocate_exact_size(size, egui::Sense::click());
    materials::paint_texture(ui, tex, rect, true, BOX_RADIUS);
    let r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
    crate::kit::handles::publish(|| "info:texture".to_owned(), rect);
    let clicked = r
        .tip_ui(|ui| {
            ui.label(t!("panel.materials.texture_change_tip"));
            // The whole image, turned as on the parts.
            let [w, h] = tex.size().map(|v| v.max(1) as f32);
            let scale = (THUMB_PREVIEW / w.max(h)).min(1.0);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(w, h) * scale, egui::Sense::hover());
            materials::paint_texture(ui, tex, rect, false, 4.0);
        })
        .clicked();
    (rect, clicked)
}

/// The texture's box without an image: a dashed frame offering to add one; its rect, and whether
/// it was clicked.
fn empty_texture_box(ui: &mut egui::Ui, size: egui::Vec2) -> (egui::Rect, bool) {
    let (rect, r) = ui.allocate_exact_size(size, egui::Sense::click());
    crate::kit::handles::publish(|| "info:texture".to_owned(), rect);
    let visuals = ui.visuals();
    let ink = if r.hovered() { visuals.text_color() } else { visuals.weak_text_color() };
    let painter = ui.painter();
    painter.rect_filled(rect, BOX_RADIUS, visuals.extreme_bg_color);
    crate::kit::overlay::dashed_rect(painter, rect.shrink(0.5), egui::Stroke::new(1.0, ink), crate::kit::overlay::GHOST);
    let icon = egui::Rect::from_center_size(rect.center() - egui::vec2(0.0, 8.0), egui::Vec2::splat(20.0));
    egui::Image::new(icons::IMAGE).tint(ink).paint_at(ui, icon);
    let font = egui::TextStyle::Small.resolve(ui.style());
    ui.painter().text(rect.center() + egui::vec2(0.0, 12.0), egui::Align2::CENTER_CENTER, t!("panel.materials.texture_add"), font, ink);
    let clicked = r.on_hover_cursor(egui::CursorIcon::PointingHand).tip(t!("panel.materials.texture_tip")).clicked();
    (rect, clicked)
}

/// The texture's remove button, over its box's top right corner: whether it was clicked.
fn remove_badge(ui: &mut egui::Ui, rect: egui::Rect, id: Id) -> bool {
    let key = ui.make_persistent_id(("texture_remove", id));
    let r = widgets::badge_button(ui, rect, egui::Align2::RIGHT_TOP, icons::CLOSE, SMALL_ICON - 2.0, key)
        .tip(t!("panel.materials.texture_remove_tip"));
    crate::kit::handles::publish(|| "info:texture_remove".to_owned(), r.rect);
    r.clicked()
}

/// The texture's quarter turn button, over its box's bottom left corner: whether it was clicked.
fn rotate_badge(ui: &mut egui::Ui, rect: egui::Rect, id: Id) -> bool {
    let key = ui.make_persistent_id(("texture_rotate", id));
    let r = widgets::badge_button(ui, rect, egui::Align2::LEFT_BOTTOM, icons::ROTATE, SMALL_ICON, key)
        .tip(t!("panel.materials.texture_rotate_tip"));
    crate::kit::handles::publish(|| "info:texture_rotate".to_owned(), r.rect);
    r.clicked()
}

/// A texture's preview (points) under the pointer.
const THUMB_PREVIEW: f32 = 256.0;

/// The material chosen in its card: its family and type, name, colour, texture (its image turned
/// by quarter turns, its real size), its properties (docs/ui/catalog.md); how many parts show it is the card's.
pub(super) fn material_info(ui: &mut egui::Ui, editor: &Editor, presets: &crate::presets::Presets, id: Id, actions: &mut Vec<Action>) {
    let doc = editor.document();
    let Ok(m) = doc.material(id) else { return };
    let units = &doc.settings().units;
    let width = info_field_width(ui);
    fn number(width: f32, tip: &str) -> Field<'_> {
        Field {
            hint: None,
            tip: Some(tip),
            width,
            align: egui::Align2::RIGHT_CENTER,
            lit: false,
            addon: None,
            blur_applies: true,
            empty_applies: false,
            handle: None,
        }
    }
    info_grid(ui).show(ui, |ui| {
        // Its family, its name; a material's or a covering's type, among its family's: how it is
        // counted.
        ui.label(t!("panel.entity_info.type"));
        ui.label(family_label(m.family()));
        ui.end_row();
        field_label(ui, t!("panel.entity_info.name"));
        if let Some(name) = text_field(ui, (id, 2), &m.name, width) {
            actions.push(Action::Apply(Operation::EditMaterial { material: id, name, color: m.color }));
        }
        ui.end_row();
        {
            let kind = m.kind();
            field_label(ui, t!("panel.materials.kind_label"));
            let kinds = m.family().kinds();
            let labels: Vec<String> = kinds.iter().map(|k| kind_label(*k)).collect();
            let current = kind_label(kind);
            let salt = ("material_kind", id);
            let picked = ui
                .scope(|ui| {
                    let id = ui.make_persistent_id(salt);
                    crate::kit::widgets::choice_field_handled(ui, id, Some(&current), &labels, width, Some("info:material_kind"))
                })
                .inner;
            if let Some(k) = picked.and_then(|p| labels.iter().position(|l| *l == p)) {
                actions.push(Action::SetMaterialKind(id, kinds[k]));
            }
            ui.end_row();
        }
        spec_rows(ui, id, m, units, presets, width, actions);
        rates_rows(ui, doc, id, m, width, actions);
        if m.is_sequence() {
            sequence_rows(ui, doc, id, m, width, actions);
        } else {
            if m.kind() == MaterialKind::Coat {
                coat_rows(ui, id, m, width, actions);
            }
            // A finish has its colour alone (docs/decisions/0057-materials-on-the-definition-typed-sources.md).
            if m.family() == Family::Finish {
                field_label(ui, t!("panel.materials.color"));
                if let Some(c) = ui.vertical(|ui| color_box(ui, id, m.color, egui::vec2(width, TEXTURE_HEIGHT))).inner {
                    actions.push(Action::Apply(Operation::EditMaterial { material: id, name: m.name.clone(), color: c }));
                }
                ui.end_row();
                return;
            }
            // Its colour and its texture side by side, the texture winning: a textured material's
            // colour is its image's mean, locked until the image is removed (docs/render/look.md#textures).
            field_label(ui, t!("panel.materials.look"));
            // Top-down, as the fields: a grid centres a cell on the row's height of the frame
            // before, which a cell taller than a row would make drift.
            ui.vertical(|ui| {
                let gap = ui.spacing().item_spacing.x;
                let half = egui::vec2(((width - gap) / 2.0).max(OPTION_HEIGHT), TEXTURE_HEIGHT);
                ui.horizontal_top(|ui| {
                    look_half(ui, half.x, |ui| {
                        if m.texture().is_some() {
                            locked_color_box(ui, id, m.color, half);
                            caption(ui, t!("panel.materials.color_mean"));
                        } else {
                            if let Some(c) = color_box(ui, id, m.color, half) {
                                actions.push(Action::Apply(Operation::EditMaterial { material: id, name: m.name.clone(), color: c }));
                            }
                            caption(ui, t!("panel.materials.color"));
                        }
                    });
                    look_half(ui, half.x, |ui| {
                        let thumb =
                            m.texture().and_then(|t| materials::thumbnail(ui.ctx(), doc, &t.image, materials::quarters(t.rotation)));
                        let (rect, change) = match (m.texture(), &thumb) {
                            (Some(_), Some(tex)) => texture_box(ui, tex, half),
                            // Its image not decoded yet: its colour meanwhile, as the 3D view.
                            (Some(_), None) => {
                                let (rect, r) = ui.allocate_exact_size(half, egui::Sense::click());
                                ui.painter().rect_filled(rect, BOX_RADIUS, color32(m.color));
                                (rect, r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked())
                            }
                            (None, _) => empty_texture_box(ui, half),
                        };
                        if change {
                            actions.push(Action::PickTexture(id));
                        }
                        if m.texture().is_some() && remove_badge(ui, rect, id) {
                            actions.push(Action::Apply(Operation::SetTexture { material: id, texture: None, image: None, color: None }));
                        }
                        // A quarter turn more at each click: the grain the other way.
                        if let Some(t) = m.texture()
                            && rotate_badge(ui, rect, id)
                        {
                            let rotation = f64::from((materials::quarters(t.rotation) + 1) % 4) * std::f64::consts::FRAC_PI_2;
                            let texture = Some(skraft_model::Texture { rotation, ..t.clone() });
                            actions.push(Action::Apply(Operation::SetTexture { material: id, texture, image: None, color: None }));
                        }
                        caption(ui, t!("panel.materials.texture"));
                    });
                });
            });
            ui.end_row();
            if let Some(texture) = m.texture() {
                let set = |t: skraft_model::Texture| {
                    Action::Apply(Operation::SetTexture { material: id, texture: Some(t), image: None, color: None })
                };
                let sizes = [
                    (t!("panel.materials.texture_width"), t!("panel.materials.texture_width_tip")),
                    (t!("panel.materials.texture_height"), t!("panel.materials.texture_height_tip")),
                ];
                for (k, (label, tip)) in sizes.iter().enumerate() {
                    field_label(ui, label.clone());
                    let v = texture.size[k];
                    let (shown, exact) = (units.format(v), format!("{}{}", units.exact_number(v), units.suffix()));
                    let fid = ui.make_persistent_id(("texture_size", id, k));
                    if let Some(text) = ui.vertical(|ui| framed_field(ui, fid, &shown, &exact, number(width, tip))).inner
                        && let Ok(mm) = measure::length(&text, units, v)
                        && mm > 0.0
                    {
                        let mut t = texture.clone();
                        t.size[k] = mm;
                        actions.push(set(t));
                    }
                    ui.end_row();
                }
            }
        }
    });
    props::section(ui, doc, &PropTarget::Material(id), t!("panel.properties.title"), actions);
}
