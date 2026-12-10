//! A row of tabs (docs/ui/interface.md#widgets): the ribbon's, a card's, a window's, a modal
//! box's — a faint band, the shown tab open onto what is under it, the others greyed until
//! hovered —, and the open tab's shape, the file tabs' too.

use egui::{Align2, Color32, FontId, Rect, Sense, pos2, vec2};

/// A tab's top corners' radius, and the curves the shown one opens onto what is under it with
/// (points): the file tabs' and the strips'.
const TAB_RADIUS: f32 = 6.0;
/// The row's height by default ([`TabStrip::height`]); the tabs rise above it into the card's
/// margin, by [`TAB_RISE`].
pub(crate) const TAB_ROW_HEIGHT: f32 = 20.0;
const TAB_RISE: f32 = 3.0;
/// A tab's room around its label, and between two tabs.
const TAB_PAD: f32 = 12.0;
const TAB_GAP: f32 = 2.0;
/// What a tab that can be marked has more around its label, on each side, and its mark's width
/// (points): its label stays centred and the tabs do not move when one is marked.
const TAB_MARK_ROOM: f32 = 8.0;
const TAB_MARK: f32 = 12.0;
/// The width of a scrolled strip's fades.
const TABS_FADE: f32 = 28.0;

fn tab_font() -> FontId {
    FontId::proportional(12.0)
}

/// Which top corners of a [`TabStrip`]'s band follow its card's: none (the band under a title
/// bar), both, or only the right one (the ribbon's band, which starts at the workspace cell).
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Corners {
    Square,
    Round,
    RoundRight,
}

/// Where a [`TabStrip`]'s tabs stand.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum TabsAlign {
    /// Centred, as the ribbon's and the cards' (on what is `seen` of the strip, if set).
    Centre,
    /// From its left edge, as OpenCutList's boxes: its tools at the other end.
    Left,
}

/// What a [`TabStrip`]'s band is filled with, from the theme.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum TabsGround {
    /// A faint band over the card, its tabs standing out of it: the ribbon's, the cards'.
    Band,
    /// Nothing painted: what is under it shows, its tabs drawn by the line under them and the
    /// shown one's outline alone (a modal box's, between two white zones, as OpenCutList's).
    /// Nothing painted twice either: fading in, it leaves no trace over its box.
    Clear,
}

/// A row of tabs, built then shown: `labels`, each with its egui `ids`; the one `shown` open.
/// Across `width` (all that is left by default), its band reaching the card's edges through
/// `inset` (the card's or the window's margin), its top `corners` following the card's, its band
/// filled as `ground` says (faint by default). Its tabs aligned by `align` (centred by default); `tools` at its right end, if any (what applies
/// to what its tabs hold: a modal box's presets); `marked` tabs with the warning sign: what they
/// hold is to be corrected; `lit` tabs filled and inked as a command chosen (the selection's): what
/// they hold is running (the ribbon's). Each published as its `handles`' name, if given.
pub(crate) struct TabStrip<'a> {
    labels: &'a [String],
    ids: &'a [egui::Id],
    shown: Option<usize>,
    width: Option<f32>,
    align: TabsAlign,
    ground: TabsGround,
    height: f32,
    seen: Option<f32>,
    /// Its tools, and their room to its right end.
    #[allow(clippy::type_complexity)]
    tools: Option<(f32, Box<dyn FnOnce(&mut egui::Ui) + 'a>)>,
    inset: egui::Margin,
    corners: Corners,
    handles: &'a [&'a str],
    marked: &'a [bool],
    lit: &'a [bool],
}

impl<'a> TabStrip<'a> {
    pub(crate) fn new(labels: &'a [String], ids: &'a [egui::Id], shown: Option<usize>) -> Self {
        TabStrip {
            labels,
            ids,
            shown,
            width: None,
            align: TabsAlign::Centre,
            ground: TabsGround::Band,
            height: TAB_ROW_HEIGHT,
            seen: None,
            tools: None,
            inset: egui::Margin::ZERO,
            corners: Corners::Square,
            handles: &[],
            marked: &[],
            lit: &[],
        }
    }

    pub(crate) fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub(crate) fn align(mut self, align: TabsAlign) -> Self {
        self.align = align;
        self
    }

    /// Its row's height, the tabs' with it ([`TAB_ROW_HEIGHT`] by default): taller for its tools
    /// (a modal box's presets button).
    pub(crate) fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub(crate) fn ground(mut self, ground: TabsGround) -> Self {
        self.ground = ground;
        self
    }

    /// Centred, its tabs centred on its first `seen` points (the ribbon's, under short columns).
    pub(crate) fn seen(mut self, seen: f32) -> Self {
        self.seen = Some(seen);
        self
    }

    /// `tools` laid from its right end inwards, `margin` from it.
    pub(crate) fn tools(mut self, margin: f32, tools: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.tools = Some((margin, Box::new(tools)));
        self
    }

    pub(crate) fn inset(mut self, inset: egui::Margin) -> Self {
        self.inset = inset;
        self
    }

    pub(crate) fn corners(mut self, corners: Corners) -> Self {
        self.corners = corners;
        self
    }

    pub(crate) fn handles(mut self, handles: &'a [&'a str]) -> Self {
        self.handles = handles;
        self
    }

    /// Each tab's mark, its room kept around every label so that none moves when one is marked.
    pub(crate) fn marked(mut self, marked: &'a [bool]) -> Self {
        self.marked = marked;
        self
    }

    /// Each tab lit or not: when it is not the shown tab, the selection's fill and ink.
    pub(crate) fn lit(mut self, lit: &'a [bool]) -> Self {
        self.lit = lit;
        self
    }

    /// Draws it: the tab clicked, if any (not the shown one).
    pub(crate) fn show(self, ui: &mut egui::Ui) -> Option<usize> {
        let width = self.width.unwrap_or_else(|| ui.available_width());
        // Centred on what is seen of it; from its left edge: centred on nothing.
        let seen = match self.align {
            TabsAlign::Centre => self.seen.unwrap_or(width),
            TabsAlign::Left => 0.0,
        };
        let top = ui.cursor().top();
        let left = ui.cursor().left();
        let ground = match self.ground {
            TabsGround::Band => ui.visuals().faint_bg_color,
            TabsGround::Clear => Color32::TRANSPARENT,
        };
        let look = (self.corners, ground, self.height);
        let clicked = strip(ui, self.labels, self.ids, self.shown, (width, seen), self.inset, look, self.handles, (self.marked, self.lit));
        if let Some((margin, tools)) = self.tools {
            let rows = (top - self.inset.topf())..=ui.cursor().top().max(top + self.height);
            let row = Rect::from_x_y_ranges(left..=left + width, rows).shrink2(vec2(margin, 0.0));
            // A child laid over the band, which takes no room: the cursor stays under the strip.
            let builder = egui::UiBuilder::new().max_rect(row).layout(egui::Layout::right_to_left(egui::Align::Center));
            tools(&mut ui.new_child(builder));
        }
        clicked
    }

    /// The width a strip of `labels` needs: its tabs, and the shown one's curves on both sides
    /// (a window sized to its content gives it at least that).
    pub(crate) fn needed(painter: &egui::Painter, labels: &[String]) -> f32 {
        tab_labels_width(painter, labels) + 2.0 * TAB_RADIUS
    }
}

/// The tabs' width, with the gaps between them.
fn tab_labels_width(painter: &egui::Painter, labels: &[String]) -> f32 {
    let width: f32 = labels.iter().map(|l| painter.layout_no_wrap(l.clone(), tab_font(), Color32::WHITE).size().x + 2.0 * TAB_PAD).sum();
    width + labels.len().saturating_sub(1) as f32 * TAB_GAP
}

/// The strip `width.0` wide, its tabs centred on its first `width.1` (what is seen of it; 0: from
/// its left edge). The tab clicked, if any (not the shown one).
#[allow(clippy::too_many_arguments)]
fn strip(
    ui: &mut egui::Ui,
    labels: &[String],
    ids: &[egui::Id],
    shown: Option<usize>,
    (width, seen): (f32, f32),
    inset: egui::Margin,
    // Its corners, what its band is filled with, its row's height.
    (corners, ground, height): (Corners, Color32, f32),
    handles: &[&str],
    // Each tab's warning sign, each tab lit.
    (marked, lit): (&[bool], &[bool]),
) -> Option<usize> {
    let pad = TAB_PAD + if marked.is_empty() { 0.0 } else { TAB_MARK_ROOM };
    let (row, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let visuals = ui.visuals().clone();
    let band =
        Rect::from_min_max(pos2(row.left() - inset.leftf(), row.top() - inset.topf()), pos2(row.right() + inset.rightf(), row.bottom()));
    let r = visuals.window_corner_radius;
    let (nw, ne) = match corners {
        Corners::Square => (0, 0),
        Corners::Round => (r.nw, r.ne),
        Corners::RoundRight => (0, r.ne),
    };
    ui.painter().rect_filled(band, egui::CornerRadius { nw, ne, sw: 0, se: 0 }, ground);

    // Wider than the row (a phone's window): the tabs scroll sideways under a finger, a wheel or
    // a trackpad, faded at the ends that hide some, the shown one brought into view when it
    // changes (docs/ui/touch.md). The band stays as it is: only the tabs move.
    let radius = TAB_RADIUS;
    let natural = tab_labels_width(ui.painter(), labels) + labels.len() as f32 * 2.0 * (pad - TAB_PAD);
    let overflow = (natural - (width - 2.0 * radius)).max(0.0);
    let scroll_id = ids.first().map_or(egui::Id::NULL, |id| id.with("tabs_scroll"));
    let (mut offset, was_shown) = ui.data(|d| d.get_temp::<(f32, Option<usize>)>(scroll_id)).unwrap_or((0.0, None));
    let clip = Rect::from_x_y_ranges(row.x_range(), band.top()..=band.bottom());
    if overflow > 0.0 {
        // Neither the strip nor its tabs take the keyboard's Tab, which goes from field to
        // field (docs/ui/interface.md#forms): `Sense::DRAG`, `Sense::CLICK`.
        let strip = ui.interact(clip, scroll_id.with("drag"), Sense::DRAG);
        offset -= strip.drag_delta().x;
        if strip.hovered() {
            let d = ui.input(|i| i.smooth_scroll_delta);
            offset -= if d.x != 0.0 { d.x } else { d.y };
        }
    }
    // Centered on what is seen of the card; from its left edge when narrower than the tabs.
    let middle = row.left() + seen.min(width) / 2.0;
    let mut x =
        if overflow > 0.0 { row.left() + radius - offset.clamp(0.0, overflow) } else { (middle - natural / 2.0).max(row.left() + radius) };
    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(if overflow > 0.0 { clip } else { ui.clip_rect() }));
    let font = tab_font();
    let mut clicked = None;
    // The shown tab drawn last: its curves over its neighbours' hover.
    let mut open = None;
    let mut marks = Vec::new();
    for (k, label) in labels.iter().enumerate() {
        let galley = ui.painter().layout_no_wrap(label.clone(), font.clone(), Color32::WHITE);
        let rect = Rect::from_min_size(pos2(x, row.top() - TAB_RISE), vec2(galley.size().x + 2.0 * pad, height + TAB_RISE));
        x = rect.right() + TAB_GAP;
        if marked.get(k) == Some(&true) {
            let at = pos2(rect.right() - pad + 3.0 + TAB_MARK / 2.0, rect.center().y);
            marks.push(Rect::from_center_size(at, vec2(TAB_MARK, TAB_MARK)));
        }
        if let Some(&name) = handles.get(k) {
            crate::kit::handles::publish(|| name.into(), rect);
        }
        if shown == Some(k) {
            open = Some((label, rect));
            continue;
        }
        // Only what is seen of it takes the pointer.
        let seen_rect = if overflow > 0.0 { rect.intersect(clip) } else { rect };
        if !seen_rect.is_positive() {
            continue;
        }
        let response = ui.interact(seen_rect, ids[k], Sense::CLICK);
        // Lit as a command chosen: the selection's fill and ink.
        let lit = lit.get(k) == Some(&true);
        let fill = if lit { Some(visuals.selection.bg_fill) } else { crate::kit::widgets::veil(ui, &response) };
        if let Some(fill) = fill {
            painter.rect_filled(rect.shrink2(vec2(0.0, 2.0)), crate::kit::widgets::VEIL_RADIUS, fill);
        }
        let ink = if lit {
            visuals.selection.stroke.color
        } else if response.hovered() {
            visuals.text_color()
        } else {
            visuals.weak_text_color()
        };
        painter.text(rect.center(), Align2::CENTER_CENTER, label, font.clone(), ink);
        if response.clicked() {
            clicked = Some(k);
        }
    }
    // The band's edge, going round the shown tab — along the band where that tab is scrolled out.
    let line = visuals.widgets.noninteractive.bg_stroke;
    match open.filter(|(_, rect)| overflow <= 0.0 || (rect.right() > clip.left() && rect.left() < clip.right())) {
        Some((label, rect)) => {
            // Its fill hides the band under it; on no band, none.
            if ground != Color32::TRANSPARENT {
                open_tab(&painter, rect, visuals.window_fill);
            }
            let outline = open_tab_outline(rect, band.left(), band.right(), line.width / 2.0);
            ui.painter().add(egui::Shape::line(outline, line));
            painter.text(rect.center(), Align2::CENTER_CENTER, label, font.clone(), visuals.strong_text_color());
        }
        None => {
            ui.painter().hline(band.x_range(), band.bottom() - line.width / 2.0, line);
        }
    }
    // Over the shown tab too, drawn last; cut as the tabs where they scroll.
    let clipped = ui.clip_rect().intersect(if overflow > 0.0 { clip } else { ui.clip_rect() });
    for mark in marks.into_iter().filter(|m| clipped.contains_rect(*m)) {
        crate::kit::widgets::warning(ui).paint_at(ui, mark);
    }
    if overflow > 0.0 {
        // The shown tab brought into view when it changed (a click, or set elsewhere).
        let now_shown = clicked.or(shown);
        if now_shown != was_shown
            && let Some((_, rect)) = open.filter(|_| clicked.is_none())
        {
            offset += (rect.right() + radius - clip.right()).max(0.0) - (clip.left() + radius - rect.left()).max(0.0);
        }
        let offset = offset.clamp(0.0, overflow);
        // The ends hiding tabs, faded into the band.
        let fade = |from: f32, to: f32| {
            let clear = ground.gamma_multiply(0.0);
            let (top, bottom) = (clip.top(), row.bottom() - line.width);
            let mut mesh = egui::Mesh::default();
            mesh.colored_vertex(pos2(from, top), ground);
            mesh.colored_vertex(pos2(to, top), clear);
            mesh.colored_vertex(pos2(to, bottom), clear);
            mesh.colored_vertex(pos2(from, bottom), ground);
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(0, 2, 3);
            ui.painter().add(mesh);
        };
        if offset > 0.5 {
            fade(clip.left(), clip.left() + TABS_FADE);
        }
        if offset < overflow - 0.5 {
            fade(clip.right(), clip.right() - TABS_FADE);
        }
        ui.data_mut(|d| d.insert_temp(scroll_id, (offset, now_shown)));
    }
    clicked
}

/// The shown tab, `rect` down to the bar's edge, filled with `fill`: rounded at the top, and
/// at the bottom curving out into the edge, as a tab of the view under it.
pub(crate) fn open_tab(p: &egui::Painter, rect: egui::Rect, fill: egui::Color32) {
    let r = TAB_RADIUS;
    let round = r as u8;
    p.rect_filled(rect, egui::CornerRadius { nw: round, ne: round, sw: 0, se: 0 }, fill);
    for (corner, out) in [(rect.left_bottom(), -1.0), (rect.right_bottom(), 1.0)] {
        // The room between the tab's side, the bar's edge and a quarter circle centred `r`
        // out and `r` up: a fan from the corner, its arc stroked for a smooth edge.
        let centre = corner + egui::vec2(out * r, -r);
        let arc: Vec<egui::Pos2> = (0..=8)
            .map(|k| {
                let a = k as f32 / 8.0 * std::f32::consts::FRAC_PI_2;
                centre + egui::vec2(-out * r * a.cos(), r * a.sin())
            })
            .collect();
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(corner, fill);
        for &q in &arc {
            mesh.colored_vertex(q, fill);
        }
        for k in 1..arc.len() as u32 {
            mesh.add_triangle(0, k, k + 1);
        }
        p.add(mesh);
        p.add(egui::Shape::line(arc, egui::Stroke::new(1.0, fill)));
    }
}

/// The edge under a band from `left` to `right`, going round the shown tab `rect` (as
/// [`open_tab`] draws it, down to the edge at its bottom): along the edge, up the curve, over
/// the tab's rounded top and back down. Stroked, it outlines the tab as part of the ground under
/// the band. `inset`: the stroke's half width, which keeps it inside the tab.
fn open_tab_outline(rect: egui::Rect, left: f32, right: f32, inset: f32) -> Vec<egui::Pos2> {
    let r = TAB_RADIUS;
    let y = rect.bottom() - inset;
    let quarter = |centre: egui::Pos2, from: f32, radius: f32| -> Vec<egui::Pos2> {
        (0..=8)
            .map(|k| {
                let a = from + k as f32 / 8.0 * std::f32::consts::FRAC_PI_2;
                centre + radius * egui::vec2(a.cos(), a.sin())
            })
            .collect()
    };
    use std::f32::consts::{FRAC_PI_2, PI};
    let (l, t, rr) = (rect.left() + inset, rect.top() + inset, rect.right() - inset);
    // Up the left curve (centred out and up of the tab's corner), the top's corners, down the
    // right curve.
    let mut out = vec![egui::pos2(left, y)];
    out.extend(quarter(egui::pos2(l - r, y - r), 0.0, r).into_iter().rev());
    out.extend(quarter(egui::pos2(l + r, t + r), PI, r));
    out.extend(quarter(egui::pos2(rr - r, t + r), PI + FRAC_PI_2, r));
    out.extend(quarter(egui::pos2(rr + r, y - r), FRAC_PI_2, r).into_iter().rev());
    out.push(egui::pos2(right, y));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What follows a strip comes under it, its tools or none: they take no room (a child laid
    /// over the band once moved the cursor back up into the tabs, the ribbon's icons over them).
    #[test]
    fn what_follows_a_strip_comes_under_it() {
        let ctx = egui::Context::default();
        let labels = ["One".to_owned(), "Two".to_owned()];
        let ids = [egui::Id::unique("a"), egui::Id::unique("b")];
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0))),
            ..Default::default()
        };
        let mut tops = Vec::new();
        ctx.run_ui(input, |ui| {
            for tools in [false, true] {
                let before = ui.cursor().top();
                let strip = TabStrip::new(&labels, &ids, Some(0)).width(300.0);
                if tools {
                    strip.align(TabsAlign::Left).tools(8.0, |ui| {
                        ui.label("tool");
                    })
                } else {
                    strip
                }
                .show(ui);
                tops.push((before, ui.cursor().top()));
            }
        })
        .textures_delta
        .clear();
        for (before, after) in tops {
            assert!(after >= before + TAB_ROW_HEIGHT, "the cursor at {after}, the strip from {before}");
        }
    }
}
