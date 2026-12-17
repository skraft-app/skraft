//! The scope a tool changes (« Portée », OpenCutList's « make unique »): this occurrence, made
//! a part of its own, or every occurrence of its part (docs/model/twins.md). One option, saved
//! under one key, for every tool that has it — each its default, its texts, and whether the
//! other modifier switches it.

use skraft_model::Scope;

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
