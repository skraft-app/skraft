//! The box to support Skraft (docs/ui/community.md), `app.support`: why give, the tiers of its
//! collective on Open Collective, a free gift, and who gives — as `skraft.app` published them
//! last (`system::community`). Every link opens Open Collective in the browser.

use skraft_i18n::{t, tp};

use crate::kit::style::Tip;
use crate::kit::widgets::{LabelButton, ModalBox, link, pill_at, underline};
use crate::system::community::{COLLECTIVE, Community, Data, Donor, Tier};

/// The box's content width.
const WIDTH: f32 = 500.0;
/// The tiers' tiles: those in a line this high, the dearest's across the box this high, this
/// far apart.
const ROW_HEIGHT: f32 = 148.0;
const WIDE_HEIGHT: f32 = 90.0;
/// The room of who gives at the bottom of a tile, taken back while no one does.
const DONORS_LINE: f32 = 26.0;
const TILE_GAP: f32 = 8.0;
/// The donors shown: the patrons, two on a line, then the others, three on a line; « et n
/// autres » after.
const PATRONS: usize = 4;
const DONORS: usize = 6;
/// The pink of the support (the title bar's button): a tier's amount, its hovered tile.
const PINK: egui::Color32 = crate::kit::style::SUPPORT_PINK;

/// The box, while `open`; `data` the community's, if ever read, the donors' pictures read by
/// `pictures`.
pub(crate) fn show(ctx: &egui::Context, open: &mut bool, data: Option<&Data>, pictures: &mut Community) {
    if !*open {
        return;
    }
    let mut done = ctx.input(|i| i.key_pressed(egui::Key::Enter));
    let modal = ModalBox::question(egui::Id::unique("support"), WIDTH, t!("support.title")).show(ctx, |m| {
        m.body(|ui| body(ui, data, pictures));
        m.foot(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let r = crate::kit::widgets::TextButton::new(t!("support.close")).show(ui);
                crate::kit::handles::publish(|| "support.close".to_owned(), r.rect);
                done |= r.clicked();
            })
        });
    });
    *open = !done && !modal.cancelled();
}

fn body(ui: &mut egui::Ui, data: Option<&Data>, pictures: &mut Community) {
    ui.label(t!("support.pitch"));
    ui.add_space(2.0);
    // The guide's page: how Skraft is funded, what a gift does (guide/fr/support.md).
    let page = crate::app::guide_page_url(&skraft_i18n::locale(), "support");
    let r = link(ui, &t!("support.learn_more"), &page, 13.0, false);
    crate::kit::handles::publish(|| "support.learn_more".to_owned(), r.rect);
    ui.add_space(12.0);
    match data.map(|d| (d, d.tiers())).filter(|(_, (g, m))| !g.is_empty() || !m.is_empty()) {
        Some((data, (gifts, memberships))) => {
            let monthly = gifts.iter().chain(&memberships).all(|t| t.interval.as_deref() == Some("month"));
            heading(ui, if monthly { t!("support.monthly") } else { t!("support.choose") });
            tiers(ui, &gifts, &memberships, pictures);
            ui.add_space(8.0);
            ui.vertical_centered(|ui| {
                let r = link(ui, &t!("support.free_gift"), &data.donate(), 13.0, true);
                crate::kit::handles::publish(|| "support.free_gift".to_owned(), r.rect);
            });
        }
        // Nothing read yet (offline at the first launch): the collective's page.
        None => {
            let w = ui.available_width();
            let button = LabelButton::new(ui, crate::kit::icons::HEART, t!("support.open"), true);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 44.0), egui::Sense::hover());
            if button.show_at(ui, rect, "support.open").clicked() {
                crate::system::open::url(ui.ctx(), data.map_or(COLLECTIVE, Data::collective).to_owned());
            }
        }
    }
    ui.add_space(6.0);
    ui.vertical_centered(|ui| ui.label(egui::RichText::new(t!("support.transparency")).small().weak()));
    if let Some(data) = data {
        ui.add_space(14.0);
        donors(ui, data, pictures);
    }
}

/// A part's title, in capitals.
fn heading(ui: &mut egui::Ui, text: String) {
    let font = crate::kit::style::semibold(11.0);
    let height = ui.fonts_mut(|f| f.row_height(&font));
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), height), egui::Sense::hover());
    crate::kit::style::caps_title(ui.painter(), rect.min, &text, font, ui.visuals().weak_text_color());
    ui.add_space(4.0);
}

/// A tier's name and sentence, the catalog's for its key; Open Collective's name, without a
/// sentence, for a tier the catalogs do not know.
fn tier_texts(tier: &Tier) -> (String, Option<String>) {
    let (name, gain) = match tier.key.as_str() {
        "sandwich" => (t!("support.tier.sandwich.name"), t!("support.tier.sandwich.gain")),
        "dejeuner" => (t!("support.tier.dejeuner.name"), t!("support.tier.dejeuner.gain")),
        "livre" => (t!("support.tier.livre.name"), t!("support.tier.livre.gain")),
        "outil" => (t!("support.tier.outil.name"), t!("support.tier.outil.gain")),
        _ => return (tier.name.clone(), None),
    };
    (name, Some(gain))
}

/// An amount in cents, in `currency`, in the catalog's way (« 3 € », « €3 »): no cents when
/// it has none, the system's decimal separator, its thousands apart
/// ([`skraft_i18n::integer`]: « 1 240 € »).
fn money(cents: u64, currency: &str) -> String {
    let grouped = skraft_i18n::integer(cents / 100);
    let value = if cents.is_multiple_of(100) { grouped } else { skraft_i18n::number(&format!("{grouped}.{:02}", cents % 100)) };
    let symbol = match currency {
        "EUR" => "€",
        "USD" => "$",
        "GBP" => "£",
        other => other,
    };
    t!("support.money", value = value, symbol = symbol)
}

/// A tier's amount (« 5 € ») and how often (« / mois », none once).
fn tier_amount(tier: &Tier) -> Option<(String, Option<String>)> {
    let amount = money(tier.amount?, &tier.currency);
    let every = match tier.interval.as_deref() {
        Some("month") => Some(t!("support.month")),
        Some("year") => Some(t!("support.year")),
        _ => None,
    };
    Some((amount, every))
}

/// The tiers: the gifts on a line, three at most, the middle one suggested; the memberships
/// under them, each across the whole width, apart (a status, and the anchor the gifts are
/// weighed against, docs/ui/community.md#tiers). A click opens a tier's checkout.
fn tiers(ui: &mut egui::Ui, gifts: &[&Tier], memberships: &[&Tier], pictures: &mut Community) {
    let w = ui.available_width();
    let row = &gifts[..gifts.len().min(3)];
    let n = row.len().max(1);
    let tile_w = (w - TILE_GAP * (n - 1) as f32) / n as f32;
    // The line of who gives, only when someone does.
    let room = |tiers: &[&Tier]| if tiers.iter().any(|t| t.donors > 0) { 0.0 } else { DONORS_LINE };
    let tile_h = ROW_HEIGHT - room(row);
    let wide_h = WIDE_HEIGHT - room(memberships);
    let row_h = if row.is_empty() { 0.0 } else { tile_h + TILE_GAP };
    let height = row_h + memberships.len() as f32 * (wide_h + TILE_GAP) - TILE_GAP;
    let (area, _) = ui.allocate_exact_size(egui::vec2(w, height.max(0.0)), egui::Sense::hover());
    let suggested = (row.len() == 3).then_some(1);
    for (k, tier) in row.iter().enumerate() {
        let min = area.min + egui::vec2(k as f32 * (tile_w + TILE_GAP), 0.0);
        tile(ui, egui::Rect::from_min_size(min, egui::vec2(tile_w, tile_h)), tier, false, suggested == Some(k), pictures);
    }
    for (k, tier) in memberships.iter().enumerate() {
        let min = area.min + egui::vec2(0.0, row_h + k as f32 * (wide_h + TILE_GAP));
        tile(ui, egui::Rect::from_min_size(min, egui::vec2(w, wide_h)), tier, true, false, pictures);
    }
}

/// A tier's tile: in a line, its name, its amount large, its sentence, who gives; `wide`
/// (across the box), its name and amount on a line, its sentence, who gives under it.
fn tile(ui: &mut egui::Ui, rect: egui::Rect, tier: &Tier, wide: bool, suggested: bool, pictures: &mut Community) {
    let v = ui.visuals().clone();
    let weak = v.weak_text_color();
    let handle = format!("support.tier:{}", if tier.key.is_empty() { &tier.slug } else { &tier.key });
    let r = ui.interact(rect, ui.scope_id().with(&handle), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    crate::kit::handles::publish(|| handle.clone(), rect);
    let (name, gain) = tier_texts(tier);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &name));
    let lit = r.hovered() || r.has_focus();
    let fill = if lit { PINK.gamma_multiply(0.10) } else { v.extreme_bg_color };
    let painter = ui.painter();
    painter.rect_filled(rect, 8, fill);
    let stroke = if lit || suggested { egui::Stroke::new(1.5, PINK) } else { v.widgets.noninteractive.bg_stroke };
    painter.rect_stroke(rect, 8, stroke, egui::StrokeKind::Inside);
    let x = rect.left() + 12.0;
    let mut y = rect.top() + 10.0;
    let inner = rect.width() - 24.0;
    let name_g = painter.layout_no_wrap(name.clone(), crate::kit::style::semibold(13.0), v.text_color());
    let (name_w, name_h) = (name_g.size().x, name_g.size().y);
    painter.galley(egui::pos2(x, y), name_g, v.text_color());
    // A membership's status, after its name: what the gifts do not give.
    if tier.kind == "MEMBERSHIP" {
        let at = egui::pos2(x + name_w + 8.0, y + name_h / 2.0);
        pill_at(painter, at, egui::Align2::LEFT_CENTER, t!("support.patron"), crate::kit::style::semibold(10.0), None, PINK);
    }
    if suggested {
        let font = crate::kit::style::semibold(10.0);
        pill_at(painter, rect.center_top(), egui::Align2::CENTER_CENTER, t!("support.suggested"), font, Some(PINK), egui::Color32::WHITE);
    }
    if let Some((amount, every)) = tier_amount(tier) {
        let at = (!wide).then(|| egui::pos2(x, y + name_h + 4.0));
        let amount = painter.layout_no_wrap(amount, crate::kit::style::semibold(22.0), PINK);
        let every = every.map(|e| painter.layout_no_wrap(e, egui::FontId::proportional(12.0), weak));
        let every_w = every.as_ref().map_or(0.0, |e| e.size().x + 4.0);
        let at = at.unwrap_or(egui::pos2(rect.right() - 12.0 - amount.size().x - every_w, y));
        let (aw, ah) = (amount.size().x, amount.size().y);
        painter.galley(at, amount, PINK);
        if let Some(every) = every {
            painter.galley(egui::pos2(at.x + aw + 4.0, at.y + ah - every.size().y - 3.0), every, weak);
        }
        if !wide {
            y += ah + 4.0;
        }
    }
    y += name_h + 6.0;
    if let Some(gain) = gain {
        let rows = if wide { 1 } else { 3 };
        let mut job = egui::text::LayoutJob::single_section(gain, egui::TextFormat::simple(egui::FontId::proportional(12.0), weak));
        job.wrap = egui::text::TextWrapping { max_width: inner, max_rows: rows, break_anywhere: false, overflow_character: Some('…') };
        painter.galley(egui::pos2(x, y), painter.layout_job(job), weak);
    }
    if tier.donors > 0 {
        let count = painter.layout_no_wrap(tp!("support.people", tier.donors as usize), egui::FontId::proportional(11.5), weak);
        let faces = tier.faces.len().min(5) as f32;
        let faces_w = if faces > 0.0 { FACE + (faces - 1.0) * (FACE - 4.0) + 6.0 } else { 0.0 };
        let center_y = rect.bottom() - 15.0;
        let mut cx = x + FACE / 2.0;
        let count_x = cx - FACE / 2.0 + faces_w;
        for face in tier.faces.iter().take(5) {
            avatar(ui, pictures, egui::pos2(cx, center_y), FACE / 2.0, face, Some(fill));
            cx += FACE - 4.0;
        }
        painter.galley(egui::pos2(count_x, center_y - count.size().y / 2.0), count, weak);
    }
    if r.tip(t!("support.tier_tip", tier = name)).clicked() {
        crate::system::open::url(ui.ctx(), format!("{}?interval={}", tier.url, tier.interval.as_deref().unwrap_or("month")));
    }
}

/// A face's side in a tier's tile.
const FACE: f32 = 16.0;

/// Who gives: the first ones (three on a line, their initials on a round and their name), how
/// many in all and what came in over the last 30 days, « et n autres · Voir tous ».
fn donors(ui: &mut egui::Ui, data: &Data, pictures: &mut Community) {
    let weak = ui.visuals().weak_text_color();
    // The title, and how many give on its right, in the box's width: the count laid out after
    // a title taking the whole width ran past the box and widened its body.
    let right_top = ui.cursor().min + egui::vec2(ui.available_width(), 0.0);
    heading(ui, t!("support.backers"));
    if data.donor_count > 0 {
        let mut text = tp!("support.donors", data.donor_count as usize);
        if let Some(received) = &data.month_received {
            let amount = money(received.amount, &received.currency);
            text = format!("{text}  ·  {}", t!("support.last_30_days", amount = amount));
        }
        let font = egui::TextStyle::Small.resolve(ui.style());
        ui.painter().text(right_top, egui::Align2::RIGHT_TOP, text, font, weak);
    }
    if data.donors.is_empty() {
        ui.label(egui::RichText::new(t!("support.none")).color(weak));
        return;
    }
    // The patrons first, two on a line, larger, « Mécène » under their name; then the others,
    // three on a line.
    let (patrons, others): (Vec<&Donor>, Vec<&Donor>) = data.donors.iter().partition(|d| d.patron);
    let patrons = &patrons[..patrons.len().min(PATRONS)];
    let others = &others[..others.len().min(DONORS)];
    let col = (ui.available_width() - 8.0) / 2.0;
    for row in patrons.chunks(2) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for d in row {
                donor(ui, d, col, true, pictures);
            }
        });
    }
    if !patrons.is_empty() && !others.is_empty() {
        ui.add_space(6.0);
    }
    let col = (ui.available_width() - 16.0) / 3.0;
    for row in others.chunks(3) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for d in row {
                donor(ui, d, col, false, pictures);
            }
        });
    }
    // The others, a link to them all on Open Collective, as quiet as the free gift's.
    let others = (data.donor_count as usize).saturating_sub(patrons.len() + others.len());
    if others > 0 {
        ui.add_space(4.0);
        let r = link(ui, &tp!("support.others", others), &data.all_donors(), 13.0, true);
        crate::kit::handles::publish(|| "support.others".to_owned(), r.rect);
    }
}

/// A donor: their round and their name, `w` wide; a `patron`'s larger, their name bold,
/// « Mécène » under it. A click on one with a profile opens it.
fn donor(ui: &mut egui::Ui, d: &Donor, w: f32, patron: bool, pictures: &mut Community) {
    let side = if patron { 32.0 } else { 20.0 };
    let sense = if d.url.is_some() { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, r) = ui.allocate_exact_size(egui::vec2(w, side + 6.0), sense);
    avatar(ui, pictures, egui::pos2(rect.left() + side / 2.0, rect.center().y), side / 2.0, d, None);
    let painter = ui.painter();
    let ink = ui.visuals().text_color();
    let font = if patron { crate::kit::style::semibold(13.0) } else { egui::FontId::proportional(12.5) };
    let mut job = egui::text::LayoutJob::single_section(shown_name(&d.name), egui::TextFormat::simple(font, ink));
    job.wrap = egui::text::TextWrapping::truncate_at_width(w - side - 9.0);
    let name = painter.layout_job(job);
    let x = rect.left() + side + if patron { 9.0 } else { 7.0 };
    let tag = patron.then(|| painter.layout_no_wrap(t!("support.patron"), egui::FontId::proportional(11.5), PINK));
    let top = rect.center().y - (name.size().y + tag.as_ref().map_or(0.0, |t| t.size().y)) / 2.0;
    let name_rect = egui::Rect::from_min_size(egui::pos2(x, top), name.size());
    painter.galley(name_rect.min, name, ink);
    if let Some(tag) = tag {
        painter.galley(egui::pos2(x, name_rect.bottom()), tag, PINK);
    }
    if let Some(url) = &d.url {
        let r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
        if r.hovered() {
            underline(painter, name_rect, ink);
        }
        if r.tip(url.as_str()).clicked() {
            crate::system::open::url(ui.ctx(), url.clone());
        }
    }
}

/// A donor's name as shown: « Anonyme » for one who gives anonymously (an empty name).
fn shown_name(name: &str) -> String {
    if name.is_empty() { t!("support.anonymous") } else { name.to_owned() }
}

/// A donor's round: their picture when they have one of their own, else their initials,
/// white, on a colour of their name (« ? », grey, for an anonymous one); ringed in `ring` (the
/// ground) when the rounds overlap.
fn avatar(ui: &egui::Ui, pictures: &mut Community, center: egui::Pos2, radius: f32, who: &Donor, ring: Option<egui::Color32>) {
    let painter = ui.painter();
    if let Some(ring) = ring {
        painter.circle_filled(center, radius + 1.5, ring);
    }
    if let Some(texture) = who.avatar.as_deref().and_then(|a| pictures.picture(a)) {
        let rect = egui::Rect::from_center_size(center, egui::Vec2::splat(2.0 * radius));
        egui::Image::new((texture.id(), rect.size())).corner_radius(radius.round() as u8).paint_at(ui, rect);
        return;
    }
    let name = &who.name;
    let fill = if name.is_empty() { egui::Color32::from_gray(150) } else { hue(name) };
    painter.circle_filled(center, radius, fill);
    let initials: String = if name.is_empty() {
        "?".to_owned()
    } else {
        name.split_whitespace().filter_map(|w| w.chars().next()).filter(|c| c.is_alphanumeric()).take(2).collect()
    };
    let text = painter.layout_no_wrap(initials.to_uppercase(), crate::kit::style::semibold(radius * 0.8), egui::Color32::WHITE);
    painter.galley(center - text.size() / 2.0, text, egui::Color32::WHITE);
}

/// A colour of a name, the same at every launch, among hues white reads on.
fn hue(name: &str) -> egui::Color32 {
    const HUES: [egui::Color32; 6] = [
        egui::Color32::from_rgb(0xd9, 0x73, 0x26),
        egui::Color32::from_rgb(0x3a, 0x85, 0xbd),
        egui::Color32::from_rgb(0x4f, 0x9a, 0x5f),
        egui::Color32::from_rgb(0xa0, 0x55, 0xb3),
        egui::Color32::from_rgb(0xc4, 0x4f, 0x64),
        egui::Color32::from_rgb(0x3f, 0x96, 0x8e),
    ];
    let sum = name.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)));
    HUES[sum as usize % HUES.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tier(key: &str, amount: u64, interval: Option<&str>) -> Tier {
        Tier {
            key: key.into(),
            name: "OC".into(),
            amount: Some(amount),
            currency: "EUR".into(),
            interval: interval.map(Into::into),
            ..Tier::default()
        }
    }

    #[test]
    fn amounts_read_in_the_locale() {
        skraft_i18n::set_locale("fr");
        assert_eq!(money(300, "EUR"), "3 €");
        assert_eq!(money(124_000, "EUR"), "1\u{202F}240 €");
        assert_eq!(money(1_250, "USD"), skraft_i18n::number("12.50 $"));
    }

    #[test]
    fn a_tier_known_by_its_key_takes_the_catalog_s_texts() {
        skraft_i18n::set_locale("fr");
        assert_eq!(tier_texts(&tier("sandwich", 500, Some("month"))).0, "Un sandwich");
        assert_eq!(tier_texts(&tier("autre", 300, None)), ("OC".to_owned(), None));
        assert_eq!(tier_amount(&tier("sandwich", 500, Some("month"))), Some(("5 €".to_owned(), Some("/ mois".to_owned()))));
        assert_eq!(tier_amount(&tier("x", 1250, None)), Some((skraft_i18n::number("12.50 €"), None)));
    }
}
