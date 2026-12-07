//! The tool option bar and the context card (docs/ui/interface.md#tool-option-bar).

use skraft_i18n::t;
use skraft_model::{Scope, Sign};
use skraft_tools::{Editor, Key, OptionValue, ToolKind, ToolOption};

use crate::commands::Action;
use crate::kit::style::Tip;
use crate::kit::widgets::{ChoiceList, Field, OPTION_HEIGHT, Segment, framed_field, option_button, segmented};

/// Whether the context card has anything to show (docs/ui/interface.md#context-card): the
/// selection's scope of a tool that picks parts, or the open part's scope.
pub fn has_context_options(editor: &Editor) -> bool {
    shows_part_scope(editor) || editor.tool_options().iter().any(is_context_option) || shows_open_node(editor)
}

/// A round or a chamfer open, another tool on: the card says it, and how its edges are changed
/// (docs/tools/rounds.md).
fn shows_open_node(editor: &Editor) -> bool {
    !editor.blending() && editor.open_node().is_some()
}

/// Whether the tool's card has anything to show: the active tool's own options, or an open
/// part's « Solide ».
pub fn has_tool_options(editor: &Editor) -> bool {
    shows_body_sign(editor) || editor.tool_options().iter().any(|o| !is_context_option(o))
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
                | ToolKind::Erase
                | ToolKind::Paint
                | ToolKind::CopyLine
                | ToolKind::CopyGrid
                | ToolKind::Distribute
        )
        && editor.deep_shared()
}

/// The open part's « Solide », while a shape is drawn in it (docs/model/bodies.md).
fn shows_body_sign(editor: &Editor) -> bool {
    editor.open_part().is_some() && matches!(editor.tool_kind(), ToolKind::Cuboid | ToolKind::Cylinder | ToolKind::Prism | ToolKind::Turn)
}

/// A group's name before its buttons, after a separator but for the first of its card: grey, a
/// caption — its buttons are what the eye looks for.
/// Centred on the buttons' height whatever the row did before (docs/ui/interface.md#widgets).
fn option_group(ui: &mut egui::Ui, first: &mut bool, label: &str, tip: &str) {
    if !std::mem::take(first) {
        ui.separator();
    }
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
            choice_option(ui, &mut first, o, false, actions);
        }
        // The node open: its name and size, its edges picked again from here.
        if shows_open_node(editor)
            && let Some((node, name, op)) = editor.open_node()
        {
            option_group(ui, &mut first, &name, &t!("option_bar.node_open_tip"));
            let size = editor.document().settings().units.format(op.size);
            let size = match op.kind {
                skraft_model::kernel::names::Blend::Round => t!("panel.navigator.round_size", size = size),
                skraft_model::kernel::names::Blend::Chamfer => t!("panel.navigator.chamfer_size", size = size),
            };
            ui.label(size);
            if crate::kit::widgets::TextButton::new(t!("option_bar.node_edit")).show(ui).tip(t!("option_bar.node_edit_tip")).clicked() {
                actions.push(Action::EditBlend(node));
            }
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

/// The active tool's card (docs/ui/interface.md): its fields and choices in its order, each
/// after its name (a choice a segmented control), then its lone toggles together in an
/// "Options" group, all drawn like the ribbon's buttons. An open part puts its « Solide » first (docs/model/bodies.md).
pub fn tool_options(ui: &mut egui::Ui, editor: &Editor, actions: &mut Vec<Action>) {
    let options: Vec<_> = editor.tool_options().into_iter().filter(|o| !is_context_option(o)).collect();
    ui.horizontal(|ui| {
        ui.set_min_height(OPTION_HEIGHT);
        let mut first = true;
        if shows_body_sign(editor) {
            option_group(ui, &mut first, &t!("option_bar.body_sign"), &t!("option_bar.body_sign_tip"));
            let sign = editor.body_sign();
            let signs = [
                (
                    Sign::Negative,
                    Segment::new(&t!("option_bar.remove"), &t!("option_bar.remove_tip"), Some("subtract"), sign == Sign::Negative),
                ),
                (Sign::Positive, Segment::new(&t!("option_bar.add"), &t!("option_bar.add_tip"), Some("union"), sign == Sign::Positive)),
                // An intersection (docs/decisions/0045-intersection-a-third-sign.md).
                (
                    Sign::Intersect,
                    Segment::new(&t!("option_bar.intersect"), &t!("option_bar.intersect_tip"), Some("intersect"), sign == Sign::Intersect),
                ),
            ];
            let (values, segments): (Vec<_>, Vec<_>) = signs.into_iter().unzip();
            if let Some(i) = segmented(ui, egui::Id::unique("option_bar_body_sign"), &segments, |i| {
                ["option:body_sign:negative", "option:body_sign:positive", "option:body_sign:intersect"][i].into()
            }) {
                actions.push(Action::BodySign(values[i]));
            }
        }
        // The fields and the choices in the tool's order (a choice that decides which fields
        // follow comes first: « Arrondir »'s profile), its toggles together after them.
        let listed = editor.tool_lists_choices();
        let units = &editor.document().settings().units;
        for o in &options {
            // The « × » puts back what the option starts with (else 0).
            let d = editor.tool_option_default(o.key);
            let (shown, exact, reset, v) = match o.value {
                OptionValue::Length(v) => (
                    units.format(v),
                    format!("{}{}", units.exact_number(v), units.suffix()),
                    format!("{}{}", units.exact_number(d), units.suffix()),
                    v,
                ),
                OptionValue::Angle(v) => (
                    skraft_tools::vcb::format_angle(v.to_radians()),
                    skraft_i18n::number(&format!("{v}°")),
                    skraft_i18n::number(&format!("{d}°")),
                    v,
                ),
                OptionValue::Choice(_) => {
                    choice_option(ui, &mut first, o, listed, actions);
                    continue;
                }
                OptionValue::Toggle(_) => continue,
            };
            option_group(ui, &mut first, &o.label, &o.tip);
            if let Some(text) = length_option(ui, o.key, &o.tip, &shown, &exact, &reset, v != 0.0) {
                actions.push(Action::ToolLength(o.key, text));
            }
        }
        let toggles: Vec<_> =
            options.iter().filter_map(|o| if let OptionValue::Toggle(on) = o.value { Some((o, on)) } else { None }).collect();
        if !toggles.is_empty() {
            option_group(ui, &mut first, &t!("option_bar.options"), &t!("option_bar.options_tip"));
            // Side by side like the ribbon's buttons.
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.x = crate::window::ribbon::BUTTON_GAP;
                for (o, on) in toggles {
                    if option_button(ui, &format!("option:{}", o.key), on, &o.label, &o.tip, o.icon, o.swatch) {
                        actions.push(Action::ToolOption(o.key, OptionValue::Toggle(!on)));
                    }
                }
            });
        }
    });
}

/// A choice option: its name, then its values as a segmented control — a drop-down list when
/// the tool lists its choices (`listed`) — (nothing for another kind).
fn choice_option(ui: &mut egui::Ui, first: &mut bool, o: &ToolOption, listed: bool, actions: &mut Vec<Action>) {
    let OptionValue::Choice(current) = &o.value else { return };
    option_group(ui, first, &o.label, &o.tip);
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
    let segments: Vec<_> = o.choices.iter().map(|c| Segment::new(&c.label, &c.tip, c.icon, current == c.value)).collect();
    if let Some(c) =
        segmented(ui, egui::Id::unique(("option_bar", o.key)), &segments, |i| format!("option:{}:{}", o.key, o.choices[i].value))
    {
        actions.push(Action::ToolOption(o.key, OptionValue::Choice(o.choices[c].value.to_owned())));
    }
}

/// A length or angle option's value (`shown`, `exact` when typed into), after its group's name:
/// a [`framed_field`], lit when the value is not zero. Enter or a click away applies it, as the
/// entity info's; Esc puts the value back; its « × » applies `reset`, its default. The text
/// typed, when applied.
fn length_option(ui: &mut egui::Ui, key: &str, tip: &str, shown: &str, exact: &str, reset: &str, lit: bool) -> Option<String> {
    let field = Field {
        hint: None,
        tip: Some(tip),
        width: 80.0,
        align: egui::Align2::RIGHT_CENTER,
        lit,
        addon: None,
        blur_applies: true,
        empty_applies: false,
        handle: Some(format!("option:{key}")),
        reset: Some(reset),
    };
    framed_field(ui, egui::Id::unique(("length_option", key)), shown, exact, field)
}
