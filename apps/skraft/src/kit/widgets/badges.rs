//! Badges in a field's text (docs/ui/interface.md#widgets): a variable of the text (`{depth}`,
//! the same in every language) shown as one badge, named in the app's language, typed, selected
//! and erased as a single character.

use std::sync::Arc;

use super::input::TOOL_SIDE;

/// A variable a [`badge_field`](super::badge_field)'s text may hold.
#[derive(Clone)]
pub(crate) struct Badge {
    /// What the text holds (`{depth}`).
    pub(crate) key: &'static str,
    /// What its badge says.
    pub(crate) label: String,
    /// Offered by the field's « + »; else, there all the same, its badge is in the error's colour.
    pub(crate) offered: bool,
}

/// The characters standing for the badges while the text is edited: the private use area's,
/// which no keyboard types.
const FIRST: u32 = 0xE000;
/// The room around a badge's label (points).
const PAD: f32 = 3.0;

/// The character standing for the badge `k`.
pub(super) fn stand_in(k: usize) -> char {
    char::from_u32(FIRST + k as u32).unwrap_or(' ')
}

fn index(c: char, badges: &[Badge]) -> Option<usize> {
    (c as u32).checked_sub(FIRST).map(|k| k as usize).filter(|k| *k < badges.len())
}

/// `text` as edited: a character for each badge.
pub(super) fn edited(text: &str, badges: &[Badge]) -> String {
    badges.iter().enumerate().fold(text.to_owned(), |text, (k, b)| text.replace(b.key, stand_in(k).encode_utf8(&mut [0; 4])))
}

/// The text `edited` stands for: each badge's key in its place.
pub(super) fn kept(edited: &str, badges: &[Badge]) -> String {
    let mut out = String::with_capacity(edited.len());
    for c in edited.chars() {
        match index(c, badges) {
            Some(k) => out.push_str(badges[k].key),
            None => out.push(c),
        }
    }
    out
}

/// A badge's label, in the fixed-width font: a variable, not a word of the text.
fn label(ui: &egui::Ui, b: &Badge, ink: egui::Color32) -> Arc<egui::Galley> {
    let font = egui::FontId::monospace(egui::TextStyle::Small.resolve(ui.style()).size);
    ui.painter().layout_no_wrap(b.label.clone(), font, ink)
}

/// The text laid out, each badge's character as wide as its badge: a blank, the badge painted
/// over it ([`paint`]).
pub(super) fn layout(ui: &egui::Ui, text: &str, badges: &[Badge]) -> Arc<egui::Galley> {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let ink = ui.visuals().override_text_color.unwrap_or(ui.visuals().widgets.inactive.text_color());
    let format = egui::TextFormat::simple(font, ink);
    let mut job = egui::text::LayoutJob::default();
    let mut widths = Vec::new();
    let mut plain = String::new();
    for c in text.chars() {
        match index(c, badges) {
            Some(k) => {
                job.append(&std::mem::take(&mut plain), 0.0, format.clone());
                let width = label(ui, &badges[k], ink).size().x + 2.0 * PAD;
                job.append(" ", width, format.clone());
                widths.push(width);
            }
            None => {
                plain.push(if c == '\n' { ' ' } else { c });
                widths.push(0.0);
            }
        }
    }
    if !plain.is_empty() || widths.is_empty() {
        job.append(&plain, 0.0, format);
    }
    let mut galley = ui.fonts_mut(|f| f.layout_job(job));
    // The room before a badge's blank is the blank's own: the caret goes before or after it all.
    let mut widths = widths.into_iter();
    for placed in &mut Arc::make_mut(&mut galley).rows {
        for (glyph, width) in Arc::make_mut(&mut placed.row).glyphs.iter_mut().zip(&mut widths) {
            glyph.pos.x -= width;
            glyph.advance_width += width;
        }
    }
    galley
}

/// The badges of `text` over its field as shown (`out`), lit where selected.
pub(super) fn paint(ui: &egui::Ui, out: &egui::text_edit::TextEditOutput, text: &str, badges: &[Badge]) {
    let v = ui.visuals();
    let painter = ui.painter().with_clip_rect(out.text_clip_rect.intersect(ui.clip_rect()));
    let selected = out.cursor_range.map(|r| r.as_sorted_char_range());
    let glyphs = out.galley.rows.iter().flat_map(|row| row.row.glyphs.iter().map(move |g| (row, g)));
    for (at, (c, (row, glyph))) in text.chars().zip(glyphs).enumerate() {
        let Some(k) = index(c, badges) else { continue };
        let left = out.galley_pos.x + row.pos.x + glyph.pos.x;
        let middle = out.galley_pos.y + row.pos.y + row.row.size.y / 2.0;
        let ink = if badges[k].offered { v.text_color() } else { v.error_fg_color };
        let label = label(ui, &badges[k], ink);
        let size = egui::vec2(glyph.advance_width - 1.0, TOOL_SIDE.min(row.row.size.y + 2.0));
        let rect = egui::Rect::from_min_size(egui::pos2(left + 0.5, middle - size.y / 2.0), size);
        let lit = selected.as_ref().is_some_and(|s| s.contains(&at.into()));
        let fill = if lit { v.selection.bg_fill } else { v.widgets.inactive.weak_bg_fill };
        let edge = if badges[k].offered { v.widgets.noninteractive.bg_stroke } else { egui::Stroke::new(1.0, ink) };
        painter.rect(rect, v.widgets.inactive.corner_radius, fill, edge, egui::StrokeKind::Inside);
        painter.galley(rect.center() - label.size() / 2.0, label, ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_variable_is_one_character_while_edited() {
        let badge = |key, label: &str| Badge { key, label: label.into(), offered: true };
        let badges = [badge("{depth}", "Profondeur"), badge("{diameter}", "Diamètre")];
        let name = "PERCAGE_{diameter}_{depth}{x}";
        let typed = edited(name, &badges);
        assert_eq!(typed.chars().count(), "PERCAGE_._.{x}".len());
        assert_eq!(kept(&typed, &badges), name);
    }

    /// The caret goes before or after a badge, whose character is as wide as it.
    #[test]
    fn a_badge_takes_the_room_of_its_label() {
        let badges = [Badge { key: "{depth}", label: "Profondeur".into(), offered: true }];
        let ctx = egui::Context::default();
        ctx.run_ui(egui::RawInput::default(), |ui| {
            for text in ["{depth}", "A{depth}B", "{depth}{depth}"] {
                let typed = edited(text, &badges);
                let galley = layout(ui, &typed, &badges);
                let glyphs = &galley.rows[0].row.glyphs;
                assert_eq!(glyphs.len(), typed.chars().count());
                for (c, g) in typed.chars().zip(glyphs) {
                    assert_eq!(index(c, &badges).is_some(), g.advance_width > 30.0, "{text}");
                }
                assert!(glyphs[0].pos.x.abs() < 0.5 && glyphs.windows(2).all(|g| (g[0].max_x() - g[1].pos.x).abs() < 1.0), "{text}");
            }
        })
        .textures_delta
        .clear();
    }
}
