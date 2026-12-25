//! The scope a tool changes (« Portée », OpenCutList's « make unique »): this occurrence, made
//! a part of its own, or every occurrence of its part (docs/model/twins.md). One option, saved
//! under one key, for every tool that has it — each its default, its texts, and whether the
//! other modifier switches it.

use skraft_i18n::t;
use skraft_model::{EntityPath, Scope};

use crate::tools::{Command, Cx, Key, OptionChoice, OptionValue, ToolInput, ToolOption};

/// The option's key, and its values.
pub const SCOPE: &str = "scope";
const ALL: &str = "all";
const THIS: &str = "this";

/// The scope chosen, `default` when none is.
pub(in crate::tools) fn scope(cx: &Cx<'_>, default: Scope) -> Scope {
    match cx.choice(SCOPE) {
        Some(THIS) => Scope::This,
        Some(ALL) => Scope::All,
        _ => default,
    }
}

/// A tool's words for its scope option.
pub(in crate::tools) struct ScopeTexts {
    pub label: String,
    pub tip: String,
    /// « Toutes les occurrences », maybe with their count.
    pub all: String,
    pub all_tip: String,
    pub this: String,
    pub this_tip: String,
}

/// The option, its default choice first.
pub(in crate::tools) fn scope_option(cx: &Cx<'_>, default: Scope, texts: ScopeTexts) -> ToolOption {
    let value = if scope(cx, default) == Scope::This { THIS } else { ALL };
    let all = OptionChoice { value: ALL, label: texts.all, tip: texts.all_tip, icon: Some("scope_all") };
    let this = OptionChoice { value: THIS, label: texts.this, tip: texts.this_tip, icon: Some("scope_this") };
    let choices = if default == Scope::This { vec![this, all] } else { vec![all, this] };
    ToolOption {
        key: SCOPE,
        label: texts.label,
        tip: texts.tip,
        value: OptionValue::Choice(value.into()),
        choices,
        saved: true,
        icon: None,
        swatch: None,
    }
}

/// The other modifier tapped: the scope switched. `None` when the input is not that.
pub(in crate::tools) fn switch_scope(input: &ToolInput, cx: &Cx<'_>, default: Scope) -> Option<Vec<Command>> {
    let ToolInput::Key { key: Key::Alt, .. } = input else { return None };
    let next = if scope(cx, default) == Scope::This { ALL } else { THIS };
    Some(vec![Command::SetOption { key: SCOPE, value: OptionValue::Choice(next.into()) }])
}

/// The scope of a tool that changes parts from outside as in one open: the open part's there
/// (docs/model/opening-a-part.md), else the tool's, every occurrence by default.
pub(in crate::tools) fn part_scope(cx: &Cx<'_>) -> Scope {
    if cx.open_part.is_some() { cx.part_scope } else { scope(cx, Scope::All) }
}

/// The scope option of such a tool, `aimed` the part it would change, `tip` and `this_tip` its
/// words. None in an open part, whose scope is in the context card; nor for a part placed once:
/// both choices are the same (docs/model/data-model.md).
pub(in crate::tools) fn part_scope_option(cx: &Cx<'_>, aimed: Option<&EntityPath>, tip: String, this_tip: String) -> Option<ToolOption> {
    if cx.open_part.is_some() {
        return None;
    }
    let all = match aimed.map(|p| cx.copies_shown(p)) {
        Some(n) if n > 1 => t!("tool.boolean.option.all_count", count = n),
        Some(_) => return None,
        None => t!("tool.boolean.option.all"),
    };
    let texts = ScopeTexts {
        label: t!("tool.boolean.option.scope"),
        tip,
        all,
        all_tip: t!("tool.boolean.option.all_tip"),
        this: t!("tool.boolean.option.this"),
        this_tip,
    };
    Some(scope_option(cx, Scope::All, texts))
}

/// The other modifier tapped, out of an open part: such a tool's scope switched.
pub(in crate::tools) fn switch_part_scope(input: &ToolInput, cx: &Cx<'_>) -> Option<Vec<Command>> {
    if cx.open_part.is_some() {
        return None;
    }
    switch_scope(input, cx, Scope::All)
}
