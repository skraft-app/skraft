//! What the viewport draws over its picture (docs/tools/inferences.md#visual-feedback): the
//! points a tool draws and marks, the lengths it writes, the inferred point's marker and the
//! tooltip by the cursor, each placed clear of the others.

use glam::DVec3;
use skraft_i18n::t;
use skraft_model::Id;
use skraft_theme::{Rgba, Theme};
use skraft_tools::{BodyTag, Editor, InferKind, PointMarker, PointShape};

use crate::kit::overlay::{self, Grip, Marker};
use crate::kit::style::Tip as _;
use crate::kit::style::color;
use crate::kit::widgets;
use crate::workspaces::common::cards::{body_icon, source_tip};

/// The pointer on the `tags`, over the view: each a click of its body — selected, with Shift
/// added or taken out, its menu on a right click —, hovered with it, its row's tip shown. A drag
/// or the wheel stays the view's. The body whose tag is hovered.
pub(super) fn body_tags_input(ui: &egui::Ui, rect: egui::Rect, editor: &mut Editor, tags: &[BodyTag]) -> Option<Id> {
    let path = editor.open_part_path()?;
    let mut hovered = None;
    for t in tags {
        let (body, square) = (t.body, widgets::tag_rect(on_view(rect, t.at)));
        let r = ui.interact(square, ui.scope_id().with(("body_tag", body.0)), egui::Sense::click());
        crate::kit::handles::publish(|| format!("viewport:body_tag:{}", body.0), square);
        let point = egui::Rect::from_center_size(on_view(rect, t.to), egui::Vec2::splat(2.0));
        crate::kit::handles::publish(|| format!("viewport:body_tag_point:{}", body.0), point);
        if r.hovered() {
            editor.set_listed_hover(Some(body));
            hovered = Some(body);
        }
        if r.clicked() {
            editor.toggle_body(&path, body, ui.input(|i| i.modifiers.shift));
        }
        if r.secondary_clicked()
            && let Some(p) = r.interact_pointer_pos()
        {
            editor.open_body_menu(glam::DVec2::new(f64::from(p.x - rect.left()), f64::from(p.y - rect.top())), body);
        }
        if let Ok((part, p, _)) = editor.document().resolve_container(&path)
            && let Some(b) = p.child(body)
        {
            r.tip(source_tip(editor, part, &p, b).unwrap_or_else(|| t!("panel.navigator.link_lost")));
        }
    }
    hovered
}

/// The `tags` drawn, their lines under them all: the icon each body has in the navigator, on the
/// ink of where it comes from; the `hovered` body's lit, over the others.
pub(super) fn paint_body_tags(ui: &egui::Ui, rect: egui::Rect, editor: &Editor, tags: &[BodyTag], hovered: Option<Id>) {
    let doc = editor.document();
    let Some((_, part, _)) = editor.open_part_path().and_then(|p| doc.resolve_container(&p).ok()) else { return };
    let lit = |t: &BodyTag| hovered == Some(t.body);
    let mut shown: Vec<_> = tags.iter().filter_map(|t| Some((t, part.body_of(part.child(t.body)?)))).collect();
    shown.sort_by_key(|(t, _)| lit(t));
    let ink = |def: &skraft_model::Body| if def.is_generated() { skraft_theme::source_ink } else { skraft_theme::link_ink };
    for (t, def) in &shown {
        widgets::tag_line(ui, on_view(rect, t.at), on_view(rect, t.to), ink(def), lit(t));
    }
    for (t, def) in &shown {
        widgets::tag(ui, widgets::tag_rect(on_view(rect, t.at)), body_icon(doc, def), ink(def), lit(t));
    }
}

/// The pixel `p` of the view `rect`, on the screen.
fn on_view(rect: egui::Rect, p: glam::DVec2) -> egui::Pos2 {
    rect.min + egui::vec2(p.x as f32, p.y as f32)
}

/// The points a tool draws over everything (grips).
pub(super) fn paint_overlay_points(painter: &egui::Painter, rect: egui::Rect, editor: &Editor, theme: &Theme) {
    let color = |c: Rgba| color(theme.ink(c));
    let size = editor.viewport_size();
    let screen = |p: DVec3| editor.camera.project(p, size).map(|at| rect.min + egui::vec2(at.x as f32, at.y as f32));
    for p in editor.overlay_points() {
        let Some(at) = screen(p.at) else { continue };
        let fill = p.fill.map_or(egui::Color32::TRANSPARENT, color);
        let stroke = p.stroke.map_or(egui::Stroke::NONE, |c| egui::Stroke::new(1.5, color(c)));
        let grip = match p.shape {
            PointShape::Round => Grip::Round,
            PointShape::Half => Grip::Half,
            PointShape::Square => Grip::Square,
            // The direction on the screen: from the point to a little further along.
            PointShape::Bar { along } => {
                Grip::Bar { along: screen(p.at + along).map(|b| b - at).and_then(|d| (d.length() > 1e-3).then(|| d.normalized())) }
            }
            PointShape::Diamond => Grip::Diamond,
            PointShape::Padlock => Grip::Padlock,
            PointShape::Mirror => Grip::Mirror,
        };
        overlay::grip(painter, at, grip, p.radius, fill, stroke);
    }
}

/// The points a tool marks as the inferences mark theirs (docs/tools/inferences.md#visual-feedback).
pub(super) fn paint_tool_markers(painter: &egui::Painter, rect: egui::Rect, editor: &Editor, theme: &Theme) {
    let size = editor.viewport_size();
    let screen = |p: DVec3| editor.camera.project(p, size).map(|at| rect.min + egui::vec2(at.x as f32, at.y as f32));
    for m in editor.tool_markers() {
        let Some(at) = screen(m.at) else { continue };
        let marker = match m.marker {
            PointMarker::Point(c) => Marker::Point(color(theme.ink(c))),
            PointMarker::Cross(c) => Marker::Cross(color(theme.ink(c))),
            PointMarker::Tracked { to } => {
                if let Some(to) = to.and_then(screen) {
                    tracked_dash(painter, at, to, theme);
                }
                Marker::Tracked
            }
        };
        overlay::marker(painter, at, marker, theme);
    }
}

/// The dashed violet line of the temporary references (tracked points, what a held line is
/// aligned on) from `a` to `b` (screen), stopped at the rings of the markers on both.
fn tracked_dash(painter: &egui::Painter, a: egui::Pos2, b: egui::Pos2, theme: &Theme) {
    if a.distance(b) > 14.0 {
        let u = (b - a).normalized();
        overlay::dashed(painter, &[a + u * 7.0, b - u * 7.0], egui::Stroke::new(1.0, color(theme.tracked)), overlay::TRACKED);
    }
}

/// Half the arm of a cross marking a point (points).
const MARK_ARM: f32 = 6.0;

/// The points a tool marks (a centre, a start): a `+` on the screen.
pub(super) fn paint_marks(painter: &egui::Painter, rect: egui::Rect, editor: &Editor, theme: &Theme) {
    let stroke = egui::Stroke::new(1.5, color(theme.inks.tool));
    for p in editor.marks() {
        let Some(at) = editor.camera.project(p, editor.viewport_size()) else { continue };
        let at = rect.min + egui::vec2(at.x as f32, at.y as f32);
        overlay::cross(painter, at, MARK_ARM, stroke);
    }
}

/// The square around the system's cursor (points) the lengths and the tooltip keep clear of
/// (the app's own say where they draw, `cursors::footprint`).
pub(super) const CURSOR_CLEAR: f32 = 24.0;
/// Between the cursor's drawing and its tooltip (points).
const TIP_GAP: f32 = 4.0;
/// The widest a tooltip's text runs before it wraps (points).
const TIP_WIDTH: f32 = 300.0;
/// The square around a cross or a marker (points) the lengths keep clear of.
const MARK_CLEAR: f32 = 16.0;
/// The room (points) a length being typed into leaves for its caret after the text.
const CARET_ROOM: f32 = 4.0;
/// A detached piece's hollow dot, crossed, before a length (« Panneauter »'s detached face's, small): its
/// diameter and the room it takes with the gap after it.
const DETACHED_DOT: f32 = 10.0;
const DETACHED_ROOM: f32 = DETACHED_DOT + 4.0;
/// What a text typed in a length reads as, written after it.
const RESULT_INK: egui::Color32 = egui::Color32::from_gray(140);
/// The gap (points) between a length moved off its side and the side.
const LABEL_GAP: f32 = 4.0;
/// The square around the pointer and the point inferred (points) the lengths leave to the
/// gesture: what it may aim at next shows.
const ACTION_CLEAR: f32 = 60.0;
/// How much further (points) a length off its side is tried, step by step.
const LABEL_STEPS: [f32; 6] = [0.0, 10.0, 20.0, 30.0, 40.0, 50.0];

/// The lengths a tool writes by what it draws, framed in their axis's colour, on white with
/// square corners: at the middle of their side, else moved ([`place`]) to keep clear of
/// `clear` (the cursor, the markers, the tooltip), the crosses, the lengths placed before and
/// what the gesture may aim at next ([`ACTION_CLEAR`]).
/// A length whose value is being typed (in `typed`) shows it, framed bolder, with a caret after
/// it; the one typing goes to, nothing typed yet, is framed bolder only.
/// Those that stay ([`PreviewLabel::stays`]) keep clear of all but what the cursor draws
/// (`by_cursor`); one hovered says its tip by the cursor (`pointer`: it, and its drawing).
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_labels(
    painter: &egui::Painter,
    rect: egui::Rect,
    editor: &Editor,
    typed: &str,
    mut clear: Vec<egui::Rect>,
    mut by_cursor: Vec<egui::Rect>,
    pointer: Option<(egui::Pos2, egui::Rect)>,
    theme: &Theme,
) {
    use egui::{Stroke, vec2};
    let size = editor.viewport_size();
    let screen = |p: DVec3| editor.camera.project(p, size).map(|at| rect.min + vec2(at.x as f32, at.y as f32));
    let marked = editor.marks().into_iter().chain(editor.tool_markers().into_iter().map(|m| m.at));
    clear.extend(marked.filter_map(screen).map(|at| egui::Rect::from_center_size(at, vec2(MARK_CLEAR, MARK_CLEAR))));
    if let Some((at, _)) = pointer {
        let inferred = editor.inference().and_then(|(p, _)| screen(p));
        by_cursor
            .extend([Some(at), inferred].into_iter().flatten().map(|p| egui::Rect::from_center_size(p, egui::Vec2::splat(ACTION_CLEAR))));
    }
    let mut tip = None;
    for l in editor.labels(typed) {
        // A side half behind the eye: its middle only.
        let Some((a, b)) = screen(l.a).zip(screen(l.b)).or_else(|| screen((l.a + l.b) / 2.0).map(|m| (m, m))) else { continue };
        let ink = color(l.color);
        let font = egui::FontId::proportional(12.0);
        let typed = painter.layout_no_wrap(l.text, font.clone(), ink);
        // What the text typed reads as, greyed after it (and after the caret).
        let result = l.result.map(|r| {
            let lead = if typed.size().x > 0.0 { " " } else { "" };
            painter.layout_no_wrap(format!("{lead}= {r}"), font, RESULT_INK)
        });
        let caret = if l.active { CARET_ROOM } else { 0.0 };
        // Its piece detached: a hollow dot before the text.
        let lead = if l.detached { DETACHED_ROOM } else { 0.0 };
        let height = typed.size().y;
        let size = vec2(lead + typed.size().x + caret + result.as_ref().map_or(0.0, |r| r.size().x), height);
        let bg = if l.stays {
            place(rect, size + vec2(10.0, 4.0), a, b, None, &clear)
        } else {
            place(rect, size + vec2(10.0, 4.0), a, b, pointer.map(|(at, _)| at), &[clear.as_slice(), by_cursor.as_slice()].concat())
        };
        if let (Some(t), Some((at, _))) = (&l.tip, pointer)
            && bg.contains(at)
        {
            tip = Some(t.clone());
        }
        let width = if l.active || l.waits { 2.0 } else { 1.0 };
        painter.rect(bg, 0.0, egui::Color32::WHITE, Stroke::new(width, ink), egui::StrokeKind::Inside);
        let at = bg.center() - size / 2.0;
        if l.detached {
            let c = egui::pos2(at.x + DETACHED_DOT / 2.0, at.y + height / 2.0);
            // A thin ring, a cross within: detached (thick, they blur at this size).
            painter.circle(c, DETACHED_DOT / 2.0 - 0.6, egui::Color32::WHITE, Stroke::new(1.2, ink));
            let r = DETACHED_DOT * 0.2;
            for (dx, dy) in [(r, r), (r, -r)] {
                painter.line_segment([c - vec2(dx, dy), c + vec2(dx, dy)], Stroke::new(1.2, ink));
            }
        }
        let at = egui::pos2(at.x + lead, at.y);
        let end = at.x + typed.size().x;
        painter.galley(at, typed, ink);
        if l.active {
            let x = end + CARET_ROOM / 2.0;
            painter.line_segment([egui::pos2(x, at.y + 1.0), egui::pos2(x, at.y + height - 1.0)], Stroke::new(1.0, ink));
        }
        if let Some(r) = result {
            painter.galley(egui::pos2(end + caret, at.y), r, RESULT_INK);
        }
        clear.push(bg);
    }
    if let (Some(t), Some((at, footprint))) = (tip, pointer) {
        cursor_tip(painter, rect, at, footprint, t, skraft_tools::TipKind::Note, theme);
    }
}

/// Where a length of `size` (its frame) goes for the side `a`–`b` (screen): the first spot,
/// in order, that overlaps nothing of `clear` — the middle, then along the side towards either
/// end, then in its line past the end the gesture leaves (the farther from `pointer`), then off
/// it on either side, those two kept in `view`; with none free, the one covering the least.
fn place(
    view: egui::Rect,
    size: egui::Vec2,
    a: egui::Pos2,
    b: egui::Pos2,
    pointer: Option<egui::Pos2>,
    clear: &[egui::Rect],
) -> egui::Rect {
    let at = |p: egui::Pos2| egui::Rect::from_center_size(p, size);
    let d = b - a;
    let sided = d.length() > 1e-3;
    let n = if sided { egui::vec2(-d.y, d.x).normalized() } else { egui::vec2(0.0, -1.0) };
    // Moved along `v`, far enough for the frame to leave where it was.
    let off = |v: egui::Vec2| (v.x.abs() * size.x + v.y.abs() * size.y) / 2.0 + LABEL_GAP;
    // One leaving the view, brought back in.
    let inside = |r: egui::Rect| {
        let low = (view.min - r.min).max(egui::Vec2::ZERO);
        let high = (view.max - r.max).min(egui::Vec2::ZERO);
        r.translate(low + high)
    };
    let along = [0.5, 0.3, 0.7, 0.15, 0.85];
    let past = pointer.filter(|_| sided).into_iter().flat_map(|p| {
        let (end, v) = if p.distance(a) >= p.distance(b) { (a, -d.normalized()) } else { (b, d.normalized()) };
        LABEL_STEPS.map(|s| end + v * (off(v) + s))
    });
    let beside = LABEL_STEPS.iter().flat_map(|s| along.iter().flat_map(move |&t| [n, -n].map(|v| a + d * t + v * (off(v) + s))));
    let spots: Vec<egui::Rect> =
        along.iter().map(|&t| at(a + d * t)).chain(past.chain(beside).map(at).filter(|r| view.intersects(*r)).map(inside)).collect();
    let covered = |r: &egui::Rect| clear.iter().map(|c| c.intersect(*r)).filter(|i| i.is_positive()).map(|i| i.area()).sum::<f32>().round();
    spots
        .iter()
        .find(|r| !clear.iter().any(|c| c.intersects(**r)))
        .or_else(|| spots.iter().min_by(|r, s| covered(r).total_cmp(&covered(s))))
        .copied()
        .unwrap_or_else(|| at(a + d * 0.5))
}

/// The marker of a point inferred as `kind`, in its colour (docs/tools/inferences.md#visual-feedback).
fn inference_marker(kind: InferKind, theme: &Theme) -> Option<Marker> {
    // The line's ink (linear, the light mode's), in the mode's inks, to sRGB.
    let line_color = |k: InferKind| color(theme.ink(skraft_tools::tools::guide_color(k)));
    let (edge, face, guide) = (color(theme.on_edge), color(theme.on_face), line_color(InferKind::OnGuide));
    match kind {
        InferKind::Endpoint => Some(Marker::Point(color(theme.endpoint))),
        InferKind::Midpoint => Some(Marker::Point(color(theme.midpoint))),
        InferKind::Third => Some(Marker::Third(color(theme.third))),
        InferKind::TrackedMiddle => Some(Marker::TrackedMiddle { aimed: true }),
        InferKind::BoxCorner => Some(Marker::Point(color(theme.endpoint))),
        InferKind::Center => Some(Marker::Center(color(theme.center))),
        InferKind::Origin => Some(Marker::Point(color(theme.origin))),
        InferKind::GuidePoint => Some(Marker::Point(guide)),
        // Where two cross: a line's colour when one is there (the first of two, the start
        // point's), else a guide circle's, else the edges'.
        InferKind::OnTwoLines(..) | InferKind::OnEdgeAndLine(_) | InferKind::OnGuideAndLine(_) | InferKind::OnFaceAndLine(_) => {
            Some(Marker::Cross(line_color(kind)))
        }
        InferKind::OnGuideAndEdge | InferKind::OnTwoGuides => Some(Marker::Cross(guide)),
        InferKind::OnTwoEdges | InferKind::OnEdgeAndFace => Some(Marker::Cross(edge)),
        InferKind::OnEdge => Some(Marker::OnCurve(edge)),
        InferKind::OnFace => Some(Marker::OnFace(face)),
        InferKind::OnLine(_) | InferKind::OnGuide => Some(Marker::OnCurve(line_color(kind))),
        InferKind::OnGrid => Some(Marker::Cross(color(theme.grid))),
        InferKind::OnPlane => None,
    }
}

/// The inferred point's marker, coloured by kind, and its tooltip by the cursor (docs/tools/inferences.md).
/// What it draws (screen), for the lengths to keep clear of.
pub(super) fn paint_inference(
    painter: &egui::Painter,
    rect: egui::Rect,
    cursor: egui::Pos2,
    footprint: egui::Rect,
    editor: &Editor,
    theme: &Theme,
) -> Vec<egui::Rect> {
    use egui::vec2;
    let mut drawn = Vec::new();
    let mut mark = |at: egui::Pos2| drawn.push(egui::Rect::from_center_size(at, vec2(MARK_CLEAR, MARK_CLEAR)));
    let to_screen = |p| editor.camera.project(p, editor.viewport_size()).map(|s| rect.min + vec2(s.x as f32, s.y as f32));
    let inference = editor.inference();
    // The middle of the tracked points: a small dot; aimed at, the line it stands on.
    if let [a, b] = editor.tracked() {
        if matches!(inference, Some((_, InferKind::TrackedMiddle))) {
            if let (Some(m), Some(a), Some(b)) = (to_screen((*a + *b) * 0.5), to_screen(*a), to_screen(*b)) {
                // Stopped at the rings, the marker's and the two points'.
                for end in [a, b] {
                    tracked_dash(painter, m, end, theme);
                }
            }
        } else if let Some(at) = to_screen((*a + *b) * 0.5) {
            overlay::marker(painter, at, Marker::TrackedMiddle { aimed: false }, theme);
        }
    }
    // Tracked points: a ring wide enough to surround the marker of the point hovered there.
    for p in editor.tracked() {
        if let Some(at) = to_screen(*p) {
            overlay::marker(painter, at, Marker::Tracked, theme);
            mark(at);
        }
    }
    let Some((point, kind)) = inference else {
        // A tool's tooltip of its own (the pipette's material).
        if let Some(tip) = editor.inference_tip() {
            drawn.push(cursor_tip(painter, rect, cursor, footprint, tip, editor.inference_tip_kind(), theme));
        }
        return drawn;
    };
    let Some(at) = editor.camera.project(point, editor.viewport_size()) else { return drawn };
    let at = rect.min + vec2(at.x as f32, at.y as f32);
    if kind != InferKind::OnPlane {
        mark(at);
    }
    // Held on a line, aligned on a feature off it: that feature marked as it is alone, a dashed
    // line from it to the point.
    let aligned = editor.inference_aligned();
    let feature = aligned.and_then(|(p, k)| Some((to_screen(p)?, inference_marker(k, theme)?)));
    // Seen one on the other, the feature's marker alone tells more.
    if let Some(m) = inference_marker(kind, theme).filter(|_| feature.is_none_or(|(f, _)| f.distance(at) > 1.0)) {
        overlay::marker(painter, at, m, theme);
    }
    if let Some((f, m)) = feature {
        tracked_dash(painter, f, at, theme);
        overlay::marker(painter, f, m, theme);
        mark(f);
    }
    let name = aligned.map_or_else(|| kind.label(), |(_, on)| kind.aligned_label(on));
    let label = match (name, editor.inference_tip()) {
        (label, None) => label,
        (label, Some(tip)) if label.is_empty() => tip,
        (label, Some(tip)) => format!("{label}\n{tip}"),
    };
    if label.is_empty() {
        return drawn;
    }
    drawn.push(cursor_tip(painter, rect, cursor, footprint, label, editor.inference_tip_kind(), theme));
    drawn
}

/// The tooltip `label` by the cursor, off its drawing (`footprint`, about the pointer), in the
/// colours of a toast of its `kind` when it warns or says why the tool refuses; its frame
/// (screen).
fn cursor_tip(
    painter: &egui::Painter,
    view: egui::Rect,
    cursor: egui::Pos2,
    footprint: egui::Rect,
    label: String,
    kind: skraft_tools::TipKind,
    theme: &Theme,
) -> egui::Rect {
    use crate::window::toasts::Level;
    use egui::{Stroke, vec2};
    use skraft_tools::TipKind;
    const PAD: egui::Vec2 = vec2(5.0, 2.0);
    let style = painter.ctx().global_style();
    let toast = |level| crate::window::toasts::colors(&style.visuals, level, style.visuals.dark_mode);
    let (text, fill, border) = match kind {
        TipKind::Note => (color(theme.tooltip_text), color(theme.tooltip_fill), color(theme.tooltip_border)),
        TipKind::Warning => toast(Level::Warning),
        TipKind::Error => toast(Level::Error),
    };
    // A long text wrapped, never one line across the view.
    let galley = painter.layout(label, egui::FontId::proportional(12.0), text, TIP_WIDTH);
    let bg = tip_place(view, cursor, footprint, galley.size() + 2.0 * PAD);
    painter.rect(bg, 3.0, fill, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    painter.galley(bg.min + PAD, galley, text);
    bg
}

/// Where a tooltip of `size` goes by the pointer at `cursor`: under the cursor's drawing
/// (`footprint`, about the pointer), from a little right of the pointer — above it when the
/// view's bottom is too near —, moved left to stay in the view.
fn tip_place(view: egui::Rect, cursor: egui::Pos2, footprint: egui::Rect, size: egui::Vec2) -> egui::Rect {
    let drawn = footprint.translate(cursor.to_vec2());
    let below = drawn.bottom() + TIP_GAP;
    let y = if below + size.y > view.bottom() { drawn.top() - TIP_GAP - size.y } else { below };
    let x = (cursor.x + 9.0).min(view.right() - size.x).max(view.left());
    egui::Rect::from_min_size(egui::pos2(x, y), size)
}

#[cfg(test)]
mod tests {
    /// A tooltip goes under the cursor's drawing, above it at the view's bottom, and stays in
    /// the view.
    #[test]
    fn a_tooltip_keeps_off_the_cursor() {
        let view = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        // The pipette's drawing: right of the pointer and 26 points below it.
        let footprint = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(26.0, 26.0));
        let size = egui::vec2(80.0, 20.0);
        let at = egui::pos2(100.0, 100.0);
        let tip = tip_place(view, at, footprint, size);
        assert!(tip.top() >= 126.0 && !tip.intersects(footprint.translate(at.to_vec2())), "{tip:?}");
        // Near the bottom: above the drawing.
        let low = egui::pos2(100.0, 590.0);
        let tip = tip_place(view, low, footprint, size);
        assert!(tip.bottom() <= 590.0, "{tip:?}");
        // Near the right edge: moved left, inside.
        let tip = tip_place(view, egui::pos2(790.0, 100.0), footprint, size);
        assert!(tip.right() <= 800.0, "{tip:?}");
    }
    use super::{place, tip_place};
    use egui::{Rect, pos2, vec2};

    const VIEW: Rect = Rect { min: pos2(-400.0, -300.0), max: pos2(400.0, 300.0) };

    #[test]
    fn a_length_keeps_clear() {
        let size = vec2(40.0, 16.0);
        let (a, b) = (pos2(0.0, 100.0), pos2(200.0, 100.0));
        let place = |clear: &[Rect]| place(VIEW, size, a, b, None, clear);
        // Nothing in the way: the middle.
        assert_eq!(place(&[]).center(), pos2(100.0, 100.0));
        // The middle taken: along the side.
        let mid = Rect::from_center_size(pos2(100.0, 100.0), vec2(16.0, 16.0));
        assert_eq!(place(&[mid]).center(), pos2(60.0, 100.0));
        // The whole side taken: off it, the frame clear of the side.
        let side = Rect::from_min_max(pos2(-50.0, 99.0), pos2(250.0, 101.0));
        let r = place(&[side]);
        assert!(!r.intersects(side) && r.center().x == 100.0, "{r:?}");
        // Nowhere free, all alike: the middle.
        let all = Rect::from_min_max(pos2(-500.0, -500.0), pos2(500.0, 500.0));
        assert_eq!(place(&[all]).center(), pos2(100.0, 100.0));
    }

    /// A side too short for its length, whatever its direction: written past the end the
    /// gesture leaves, never over what it aims at; there out of the view, beside the side.
    #[test]
    fn a_short_length_leaves_the_action_in_sight() {
        let size = vec2(60.0, 19.0);
        let start = pos2(0.0, 0.0);
        for turn in 0..24 {
            let way = egui::Vec2::angled(turn as f32 * std::f32::consts::TAU / 24.0);
            for run in [2.0, 10.0, 25.0, 40.0] {
                let at = start + way * run;
                let action = Rect::from_center_size(at, egui::Vec2::splat(super::ACTION_CLEAR));
                let clear = [action, Rect::from_center_size(start, vec2(16.0, 16.0))];
                let r = place(VIEW, size, start, at, Some(at), &clear);
                assert!(!clear.iter().any(|c| c.intersects(r)), "{turn} {run}: {r:?}");
                assert!((r.center() - start).normalized().dot(way) < -0.99, "{turn} {run}: {r:?}");
            }
        }
        // The start by the view's left edge.
        let (a, b) = (pos2(-395.0, 0.0), pos2(-375.0, 0.0));
        let action = Rect::from_center_size(b, egui::Vec2::splat(super::ACTION_CLEAR));
        let r = place(VIEW, size, a, b, Some(b), &[action]);
        assert!(VIEW.contains_rect(r) && !r.intersects(action), "{r:?}");
    }
}
