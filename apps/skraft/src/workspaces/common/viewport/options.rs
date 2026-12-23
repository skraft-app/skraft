//! The tool option bar and the context card (docs/ui/interface.md#tool-option-bar).

use skraft_i18n::t;
use skraft_model::Scope;
use skraft_tools::{Editor, Key, OptionValue, ToolKind, ToolOption};

use crate::commands::Action;
use crate::kit::icons;
use crate::kit::style::Tip;
use crate::kit::widgets::{
    ChoiceList, Field, MenuEntry, MenuFace, OPTION_HEIGHT, Reset, Segment, TextButton, bar_menu_kept_open, framed_field, option_button,
    segmented,
};

/// Whether the context card has anything to show (docs/ui/interface.md#context-card): the
/// selection's scope of a tool that picks parts, or the open part's scope.
pub fn has_context_options(editor: &Editor) -> bool {
    shows_part_scope(editor) || editor.tool_options().iter().any(is_context_option)
}

/// Whether the tool's card has anything to show: the active tool's own options (a drawing
/// tool's « Solide » among them, in an open part).
pub fn has_tool_options(editor: &Editor) -> bool {
    editor.tool_options().iter().any(|o| !is_context_option(o))
}

/// An option of the context's, not the tool's: the selection's scope, which the editor adds to
/// every tool that picks parts (docs/tools/selection.md#selection-scope).
fn is_context_option(o: &ToolOption) -> bool {
    o.key == skraft_tools::tools::PICK_SCOPE
}

/// The open part's scope, only for a part placed more than once (docs/model/data-model.md): for one alone,
/// « Celui-ci » and « Tous » are the same.
fn shows_part_scope(editor: &Editor) -> bool {
    (editor.open_part().is_some() && editor.open_part_copies() > 1) || deep_scope(editor)
}

/// Parts selected at any depth through a module placed more than once, by a tool that
/// changes them (« Parts », docs/tools/selection.md): « only this one » makes the modules along unique.
fn deep_scope(editor: &Editor) -> bool {
    editor.open_part().is_none()
        && matches!(
            editor.tool_kind(),
            ToolKind::Select
                | ToolKind::Move
                | ToolKind::Rotate
                | ToolKind::Flip
                | ToolKind::Erase
                | ToolKind::Paint
                | ToolKind::CopyLine
                | ToolKind::CopyGrid
                | ToolKind::Distribute
        )
        && editor.deep_shared()
}

/// A group's name before its buttons, after a separator but for the first of its card: grey, a
/// caption — its buttons are what the eye looks for.
/// Centred on the buttons' height whatever the row did before (docs/ui/interface.md#widgets).
fn option_group(ui: &mut egui::Ui, first: &mut bool, label: &str, tip: &str) {
    if !std::mem::take(first) {
        ui.separator();
    }
    group_label(ui, label, tip);
}

/// A name before its buttons or its field: grey, a caption, centred on the buttons' height.
fn group_label(ui: &mut egui::Ui, label: &str, tip: &str) {
    let text = egui::RichText::new(label).color(ui.visuals().weak_text_color());
    let font = egui::TextStyle::Body.resolve(ui.style());
    let width = ui.painter().layout_no_wrap(label.to_owned(), font, egui::Color32::PLACEHOLDER).size().x;
    ui.add_sized(egui::vec2(width, OPTION_HEIGHT), egui::Label::new(text)).tip(tip);
}

/// The context card (docs/ui/interface.md#context-card), left of the tool's: what a pick takes
/// (the selection's scope, docs/tools/selection.md), then which copies a change reaches (the
/// open part's scope, docs/model/opening-a-part.md) — the same for every tool that shows them.
pub fn context_options(ui: &mut egui::Ui, editor: &Editor, actions: &mut Vec<Action>) {
    let options = editor.tool_options();
    ui.horizontal(|ui| {
        // The row as high as its buttons from the start: the first label is centered on them.
        ui.set_min_height(OPTION_HEIGHT);
        let mut first = true;
        for o in options.iter().filter(|o| is_context_option(o)) {
            if !std::mem::take(&mut first) {
                ui.separator();
            }
            choice_option(ui, o, false, true, actions);
        }
        if shows_part_scope(editor) {
            option_group(ui, &mut first, &t!("tool.boolean.option.scope"), &t!("option_bar.part_scope_tip"));
            let all = if deep_scope(editor) {
                t!("tool.boolean.option.all")
            } else {
                t!("tool.boolean.option.all_count", count = editor.open_part_copies())
            };
            let scope = editor.part_scope();
            let scopes = [
                (Scope::All, Segment::new(&all, &t!("tool.boolean.option.all_tip"), Some("scope_all"), scope == Scope::All)),
                (
                    Scope::This,
                    Segment::new(
                        &t!("tool.boolean.option.this"),
                        &t!("tool.boolean.option.this_tip"),
                        Some("scope_this"),
                        scope == Scope::This,
                    ),
                ),
            ];
            let (values, segments): (Vec<_>, Vec<_>) = scopes.into_iter().unzip();
            if let Some(i) = segmented(ui, egui::Id::unique("option_bar_part_scope"), &segments, |i| {
                ["option:part_scope:all", "option:part_scope:this"][i].into()
            }) {
                actions.push(Action::PartScope(values[i]));
            }
        }
    });
}

/// What of the keyboard a finger finds in the tool's card (docs/ui/touch.md#modifiers): with the
/// select tool, Shift (add or take away); with Move and Rotate, Shift, the copy and the axes; with
/// the drawing and measuring tools, Shift and the axes.
fn touch_keys_of(kind: ToolKind) -> (bool, bool, bool) {
    match kind {
        ToolKind::Select => (true, false, false),
        ToolKind::Move | ToolKind::Rotate => (true, true, true),
        ToolKind::Erase | ToolKind::Paint | ToolKind::Sample | ToolKind::Section | ToolKind::Capture | ToolKind::Boolean(_) => {
            (false, false, false)
        }
        _ => (true, false, true),
    }
}

/// Does the tool's card show keys under a finger?
pub fn has_touch_keys(editor: &Editor) -> bool {
    let (shift, copy, axes) = touch_keys_of(editor.tool_kind());
    shift || copy || axes
}

/// The keyboard under a finger (docs/ui/touch.md#modifiers): Shift as a toggle held till the
/// operation ends, the copy as its key tapped (the tool's own toggle), the axes as the arrows.
pub fn touch_keys(ui: &mut egui::Ui, editor: &Editor, latched: &super::Latched, first: &mut bool, actions: &mut Vec<Action>) {
    let kind = editor.tool_kind();
    let (shift, copy, axes) = touch_keys_of(kind);
    if !(shift || copy || axes) {
        return;
    }
    option_group(ui, first, &t!("option_bar.touch.keys"), &t!("option_bar.touch.keys_tip"));
    if shift {
        let (label, tip) = if kind == ToolKind::Select {
            (t!("option_bar.touch.add"), t!("option_bar.touch.add_tip"))
        } else {
            (t!("option_bar.touch.shift"), t!("option_bar.touch.shift_tip"))
        };
        if option_button(ui, "option:touch:shift", latched.shift, &label, &tip, None, None) {
            actions.push(Action::LatchShift);
        }
    }
    if copy
        && option_button(
            ui,
            "option:touch:copy",
            editor.tool_copying(),
            &t!("option_bar.touch.copy"),
            &t!("option_bar.touch.copy_tip"),
            None,
            None,
        )
    {
        actions.push(Action::ToolKey(Key::Copy));
    }
    if axes {
        let lock = editor.axis_lock();
        for (k, key, label, tip) in [
            (0, Key::Right, t!("option_bar.touch.x"), t!("option_bar.touch.x_tip")),
            (1, Key::Left, t!("option_bar.touch.y"), t!("option_bar.touch.y_tip")),
            (2, Key::Up, t!("option_bar.touch.z"), t!("option_bar.touch.z_tip")),
        ] {
            if option_button(ui, &format!("option:touch:axis:{k}"), lock == Some(k), &label, &tip, None, None) {
                actions.push(Action::ToolKey(key));
            }
        }
    }
}

/// A group of the tool's card (docs/ui/interface.md#tool-option-bar): a field (a length, an
/// angle, a count), with no separator between it and a field before it; a choice; the lone
/// toggles, together at the end. What overflows the card goes to its « » » menu, group by group.
enum Group<'a> {
    Field(&'a ToolOption),
    Choice(&'a ToolOption),
    Toggles(Vec<&'a ToolOption>),
    /// « Calques », the flat files' box (docs/io/flat-export.md#the-layers).
    Layers,
}

/// The tool's options as its card's groups: the fields and the choices in the tool's order (a
/// choice that decides which fields follow comes first: « Arrondir »'s profile), the toggles
/// after them all.
fn groups(options: &[ToolOption]) -> Vec<Group<'_>> {
    let mut groups = Vec::new();
    for o in options {
        match o.value {
            OptionValue::Choice(_) => groups.push(Group::Choice(o)),
            OptionValue::Toggle(_) => {}
            _ => groups.push(Group::Field(o)),
        }
    }
    let toggles: Vec<_> = options.iter().filter(|o| matches!(o.value, OptionValue::Toggle(_))).collect();
    if !toggles.is_empty() {
        groups.push(Group::Toggles(toggles));
    }
    groups
}

/// How many of the groups `widths` wide (as last drawn, 0 not drawn yet) the card shows in
/// `room`, the rest going to its « » » menu (`more` wide): all when they fit, else as many as fit
/// beside the menu, at least one (docs/ui/interface.md#overflow).
fn shown_groups(widths: &[f32], room: f32, more: f32) -> usize {
    if widths.iter().sum::<f32>() <= room {
        return widths.len();
    }
    let mut used = more;
    let fit = widths.iter().take_while(|w| {
        used += **w;
        used <= room
    });
    fit.count().max(1)
}

/// The active tool's card (docs/ui/interface.md): its groups in a row, a separator between
/// two, drawn like the ribbon's buttons; those past `room` points in its « » » menu.
pub fn tool_options(ui: &mut egui::Ui, editor: &Editor, room: f32, actions: &mut Vec<Action>) {
    let options: Vec<_> = editor.tool_options().into_iter().filter(|o| !is_context_option(o)).collect();
    let mut groups = groups(&options);
    if editor.tool_kind().flat_format().is_some() {
        groups.push(Group::Layers);
    }
    // Each group's width as last drawn, under the tool's options' keys: another tool, other
    // groups.
    let keys: Vec<_> = options.iter().map(|o| o.key).collect();
    let widths_id = egui::Id::unique(("option_bar_groups", &keys));
    let mut widths: Vec<f32> = ui.data(|d| d.get_temp(widths_id)).unwrap_or_default();
    widths.resize(groups.len(), 0.0);
    // The « » » and its separator, as last drawn; before, a guess (a separator 6 pt wide).
    let more_id = egui::Id::unique("option_bar_more");
    let guess = OPTION_HEIGHT + 6.0 + 2.0 * ui.spacing().item_spacing.x;
    let more = ui.data(|d| d.get_temp(more_id)).unwrap_or(guess);
    let shown = shown_groups(&widths, room, more);
    ui.horizontal(|ui| {
        ui.set_min_height(OPTION_HEIGHT);
        for (i, g) in groups.iter().enumerate().take(shown) {
            let left = ui.cursor().min.x;
            if i > 0 && separated(&groups[i - 1], g) {
                ui.separator();
            }
            group_bar(ui, editor, g, actions);
            widths[i] = ui.cursor().min.x - left;
        }
        if shown < groups.len() {
            let left = ui.cursor().min.x;
            ui.separator();
            // As small as the ribbon's « » » (at the options' size, its strokes read heavier than
            // theirs), grey as the groups' names: what holds options, not one of them.
            let face = MenuFace::Icon { icon: icons::MORE, glyph: MORE_ICON, ink: ui.visuals().weak_text_color() };
            // Kept open by a click in it: a field of it is typed in; its rows close it.
            let response = bar_menu_kept_open(ui, face, OPTION_HEIGHT, |ui| {
                for (i, g) in groups.iter().enumerate().skip(shown) {
                    if i > shown && separated(&groups[i - 1], g) {
                        ui.separator();
                    }
                    group_menu(ui, editor, g, actions);
                }
            });
            crate::kit::handles::publish(|| "option:more".into(), response.rect);
            response.tip(t!("option_bar.more_tip"));
            let width = ui.cursor().min.x - left;
            ui.data_mut(|d| d.insert_temp(more_id, width));
        }
    });
    ui.data_mut(|d| d.insert_temp(widths_id, widths));
}

/// Is there a separator between the groups `a` and `b`? Not between two fields: each has its
/// name before it.
fn separated(a: &Group, b: &Group) -> bool {
    !matches!((a, b), (Group::Field(_), Group::Field(_)))
}

/// A group in the card's row: each field after its name, a choice after its name, the toggles
/// side by side like the ribbon's buttons.
fn group_bar(ui: &mut egui::Ui, editor: &Editor, g: &Group, actions: &mut Vec<Action>) {
    match g {
        Group::Field(o) => {
            group_label(ui, &o.label, &o.tip);
            field_option(ui, editor, o, actions);
        }
        Group::Choice(o) => choice_option(ui, o, editor.tool_lists_choices(), editor.tool_option_enabled(o.key), actions),
        Group::Toggles(toggles) => {
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.x = crate::window::ribbon::BUTTON_GAP;
                for o in toggles {
                    let OptionValue::Toggle(on) = o.value else { continue };
                    if option_button(ui, &format!("option:{}", o.key), on, &o.label, &o.tip, o.icon, o.swatch) {
                        actions.push(Action::ToolOption(o.key, OptionValue::Toggle(!on)));
                    }
                }
            });
        }
        Group::Layers => {
            let (label, tip) = layers_texts();
            if option_button(ui, LAYERS, false, &label, &tip, None, None) {
                actions.push(Action::FlatLayers);
            }
        }
    }
}

const LAYERS: &str = "option:layers";

/// « Calques… » and what it does.
fn layers_texts() -> (String, String) {
    (skraft_i18n::ellipsis(t!("flat_layers.title")), t!("flat_layers.open_tip"))
}

/// A group in the card's « » » menu, as a small upright bar: each field on a row after its
/// name; a choice's name as a caption, then a row for each value, its icon and its label, the
/// one chosen lit; a toggle a row, lit while on. The same handles as in the row.
fn group_menu(ui: &mut egui::Ui, editor: &Editor, g: &Group, actions: &mut Vec<Action>) {
    let icon = |name: Option<&str>| name.and_then(icons::option);
    match g {
        Group::Field(o) => {
            ui.horizontal(|ui| {
                group_label(ui, &o.label, &o.tip);
                field_option(ui, editor, o, actions);
            });
        }
        Group::Choice(o) => {
            let OptionValue::Choice(current) = &o.value else { return };
            ui.label(crate::kit::style::caption(&o.label)).tip(&o.tip);
            let enabled = editor.tool_option_enabled(o.key);
            for c in &o.choices {
                let mut entry = MenuEntry::new(&c.label)
                    .selected(current == c.value)
                    .enabled(enabled)
                    .tip(&c.tip)
                    .handle(format!("option:{}:{}", o.key, c.value));
                if let Some(image) = icon(c.icon) {
                    entry = entry.icon(image);
                }
                if entry.show(ui) {
                    ui.close();
                    if current != c.value {
                        actions.push(Action::ToolOption(o.key, OptionValue::Choice(c.value.to_owned())));
                    }
                }
            }
        }
        Group::Toggles(toggles) => {
            for o in toggles {
                let OptionValue::Toggle(on) = o.value else { continue };
                let mut entry = MenuEntry::new(&o.label).selected(on).tip(&o.tip).handle(format!("option:{}", o.key));
                if let Some(image) = icon(o.icon) {
                    entry = entry.icon(image);
                }
                if entry.show(ui) {
                    ui.close();
                    actions.push(Action::ToolOption(o.key, OptionValue::Toggle(!on)));
                }
            }
        }
        Group::Layers => {
            let (label, tip) = layers_texts();
            if MenuEntry::new(&label).tip(&tip).handle(LAYERS.to_owned()).show(ui) {
                ui.close();
                actions.push(Action::FlatLayers);
            }
        }
    }
}

/// A field option's value after its name (a length, an angle, a count), then the steepest value
/// that builds once known (a taper's: docs/tools/taper.md), taken in one click.
fn field_option(ui: &mut egui::Ui, editor: &Editor, o: &ToolOption, actions: &mut Vec<Action>) {
    let units = &editor.document().settings().units;
    // The value refused (a taper too steep, a round too large): its field red, why its tip.
    let refused = editor.tool_value_refused();
    // The « × » puts back what the option starts with (else 0); a count has none.
    let d = editor.tool_option_default(o.key);
    let (shown, exact, start, v, width) = match o.value {
        OptionValue::Length(v) => (units.format(v), units.exact(v), Some(units.exact(d)), v, LENGTH_FIELD),
        // Degrees, to a tenth.
        OptionValue::Angle(v) => {
            let degrees = |a: f64| skraft_tools::vcb::exact_angle(a.to_radians());
            (degrees(v), degrees(v), Some(degrees(d)), v, LENGTH_FIELD)
        }
        // Lit when not its default (a length's is 0, a count's the tool's).
        OptionValue::Count(n) => (n.to_string(), n.to_string(), None, n as f64 - d, COUNT_FIELD),
        OptionValue::Choice(_) | OptionValue::Toggle(_) => return,
    };
    let tip = refused.unwrap_or(&o.tip);
    let field = Field {
        tip: Some(tip),
        lit: v != 0.0,
        bad: refused.is_some(),
        handle: Some(format!("option:{}", o.key)),
        reset: start.as_deref().map_or(Reset::None, Reset::To),
        ..Field::number(width, "0")
    };
    if let Some(text) = framed_field(ui, egui::Id::unique(("length_option", o.key)), &shown, &exact, field) {
        actions.push(Action::ToolLength(o.key, text));
    }
    if let Some(limit) = editor.tool_option_limit(o.key) {
        let value = match limit {
            // A bound: as exact as it was found, never rounded up.
            OptionValue::Length(v) => units.exact(v),
            OptionValue::Angle(v) => skraft_tools::vcb::exact_angle(v.to_radians()),
            _ => return,
        };
        let label = t!("option_bar.limit", value = value);
        let response = TextButton::new(label).small().show(ui).tip(t!("option_bar.limit_tip"));
        crate::kit::handles::publish(|| format!("option:{}:limit", o.key), response.rect);
        if response.clicked() {
            actions.push(Action::ToolOption(o.key, limit));
        }
    }
}

/// The « » » menu's icon's side (points).
const MORE_ICON: f32 = 16.0;

/// A field's width: a length's or an angle's, its « × » in it; a count's, three digits.
const LENGTH_FIELD: f32 = 64.0;
const COUNT_FIELD: f32 = 38.0;

/// A choice option: its name, then its values as a segmented control — a drop-down list when
/// the tool lists its choices (`listed`) — (nothing for another kind); greyed, its value kept,
/// when it does not apply now (not `enabled`).
fn choice_option(ui: &mut egui::Ui, o: &ToolOption, listed: bool, enabled: bool, actions: &mut Vec<Action>) {
    let OptionValue::Choice(current) = &o.value else { return };
    group_label(ui, &o.label, &o.tip);
    if listed {
        let shown = o.choices.iter().find(|c| c.value == current).map_or(String::new(), |c| c.label.clone());
        let mut picked = None;
        let response = ChoiceList::new(("option_bar", o.key), shown).show(ui, |list| {
            for c in &o.choices {
                if list.option(current == c.value, true, &c.label, &c.tip) && current != c.value {
                    picked = Some(c.value);
                }
            }
        });
        crate::kit::handles::publish(|| format!("option:{}", o.key), response.rect);
        response.tip(&o.tip);
        if let Some(v) = picked {
            actions.push(Action::ToolOption(o.key, OptionValue::Choice(v.to_owned())));
        }
        return;
    }
    let segments: Vec<_> = o.choices.iter().map(|c| Segment::new(&c.label, &c.tip, c.icon, current == c.value).enabled(enabled)).collect();
    if let Some(c) =
        segmented(ui, egui::Id::unique(("option_bar", o.key)), &segments, |i| format!("option:{}:{}", o.key, o.choices[i].value))
    {
        actions.push(Action::ToolOption(o.key, OptionValue::Choice(o.choices[c].value.to_owned())));
    }
}
