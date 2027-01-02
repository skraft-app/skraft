//! Every command has its page in the user guide (docs/guide.md#coverage): its label quoted
//! between « » in a page of `guide/fr/`, or its id in `guide/undocumented.txt`, the list of
//! those still waiting for theirs. The list only goes down: a command quoted somewhere must
//! leave it, and a new command needs a page — or to be added to the list, in the diff.

use std::collections::BTreeSet;

use crate::commands::{COMMANDS, Command, Menu, recent_slot};
use crate::workspaces::drawing::sheet::SheetTool;

/// The commands the guide is for: not the debug menu's, nor the recent files' slots (their
/// labels are the files').
fn for_users() -> impl Iterator<Item = &'static Command> {
    COMMANDS.iter().filter(|c| c.menu != Menu::Debug && recent_slot(c.id).is_none())
}

/// A command's label as a page quotes it: without the ellipsis the code appends.
fn label(c: &Command) -> String {
    (c.label)().trim_end_matches('…').to_owned()
}

/// The ids of `guide/undocumented.txt` (one per line, `#` comments).
fn undocumented() -> Vec<String> {
    let path = skraft_guide::guide_dir().join("undocumented.txt");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .lines()
        .map(|l| l.split('#').next().unwrap_or_default().trim().to_owned())
        .filter(|l| !l.is_empty())
        .collect()
}

#[test]
fn every_command_has_its_page() {
    let quoted: BTreeSet<String> = skraft_guide::pages::pages("fr")
        .unwrap()
        .iter()
        .flat_map(|p| skraft_guide::pages::labels(&p.text, "fr").into_iter().map(|(_, l)| l))
        .collect();
    let waiting = undocumented();
    let mut problems = Vec::new();
    for id in &waiting {
        match for_users().find(|c| c.id == id) {
            None => problems.push(format!("guide/undocumented.txt: {id} is no command of the guide's (gone, debug or a recent file)")),
            Some(c) if quoted.contains(&label(c)) => {
                problems.push(format!("guide/undocumented.txt: {id} « {} » is in the guide now: take it off the list", label(c)))
            }
            Some(_) => {}
        }
    }
    for c in for_users() {
        if !quoted.contains(&label(c)) && !waiting.iter().any(|w| w == c.id) {
            problems.push(format!(
                "{} « {} »: no page of guide/fr quotes it — write its page, or add it to guide/undocumented.txt",
                c.id,
                label(c)
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The sections of a page on the tool template, in order (docs/guide.md#tool-pages).
const TOOL_SECTIONS: [&str; 6] = ["Pas à pas", "Taper les cotes", "Les options", "Les touches", "Bon à savoir", "Voir aussi"];

/// Those a sheet's tool may leave out (docs/guide.md#tool-pages): most take no value, and a shape
/// has no setting.
const SHEET_OPTIONAL: [&str; 2] = ["Taper les cotes", "Les options"];

/// The commands of « Feuille » with a gesture or settings of their own; the others act at once and
/// share a page.
const SHEET_COMMANDS: [&str; 5] =
    ["drawing.add_view", "drawing.project_view", "drawing.frame_view", "drawing.add_marks", "drawing.add_parts_table"];

/// Is the command `id` a tool of the sheet's?
fn on_sheet(id: &str) -> bool {
    SheetTool::of(id).is_some() || SHEET_COMMANDS.contains(&id)
}

use skraft_guide::tool_pages;

/// What `kind` shows in its card at its first step, in a new document: its options' names and
/// their choices'.
fn option_labels(kind: skraft_tools::ToolKind) -> Vec<String> {
    let mut editor = skraft_tools::Editor::new(skraft_model::Document::new(), Box::new(skraft_kernel::Inline::default()));
    editor.set_tool(kind);
    editor
        .tool_options()
        .into_iter()
        .flat_map(|o| std::iter::once(o.label).chain(o.choices.into_iter().map(|c| c.label)))
        .filter(|l| !l.is_empty())
        .collect()
}

#[test]
fn every_tool_page_follows_the_template() {
    let texts = skraft_i18n::texts("fr");
    let pages = skraft_guide::pages::pages("fr").unwrap();
    let listed = tool_pages();
    let mut problems = Vec::new();
    for c in for_users().filter(|c| crate::app::tool_of(c.id).is_some() || on_sheet(c.id)) {
        if !listed.iter().any(|t| t.command == c.id) {
            problems.push(format!("{} « {} »: not in guide/tools.txt — give it its page", c.id, label(c)));
        }
    }
    for tool in &listed {
        let kind = crate::app::tool_of(&tool.command);
        if kind.is_none() && !on_sheet(&tool.command) {
            problems.push(format!("guide/tools.txt: {} is no tool", tool.command));
            continue;
        }
        let Some(page) = pages.iter().find(|p| p.name.trim_end_matches(".md") == tool.page) else {
            problems.push(format!("guide/tools.txt: {}'s page guide/fr/{}.md does not exist", tool.command, tool.page));
            continue;
        };
        if tool.waiting {
            continue;
        }
        let at = format!("guide/fr/{}.md", tool.page);
        let quoted: Vec<String> = skraft_guide::pages::labels(&page.text, "fr").into_iter().map(|(_, l)| l).collect();
        let quotes = |text: &String| quoted.iter().any(|l| skraft_guide::pages::is_text(l, [text]));
        // Its sections, in order.
        let sections: Vec<&str> = page.text.lines().filter_map(|l| l.strip_prefix("## ")).map(str::trim).collect();
        let template: Vec<&str> =
            TOOL_SECTIONS.into_iter().filter(|s| kind.is_some() || !SHEET_OPTIONAL.contains(s) || sections.contains(s)).collect();
        if sections != template {
            problems.push(format!("{at}: its sections are {sections:?}, the template's {template:?}"));
        }
        // Every option its card shows.
        for option in kind.map(option_labels).unwrap_or_default() {
            if !quotes(&option) {
                problems.push(format!("{at}: the option « {option} » of {} is not quoted", tool.command));
            }
        }
        // Every message of its catalog, and of the groups it shares.
        // The command's id is its catalog group (`tool.cuboid`); a shared entry is a group, or
        // one message's key (`tool.prism.say.too_few`, `drawing.dim.apart_refused`).
        for group in std::iter::once(tool.command.clone()).chain(tool.shared.iter().cloned()) {
            let prefix = if group.contains(".say.") || texts.contains_key(&group) { group.clone() } else { format!("{group}.say.") };
            for (key, text) in texts.iter().filter(|(k, _)| *k == &prefix || k.starts_with(&prefix) && prefix.ends_with('.')) {
                if !quotes(text) {
                    problems.push(format!("{at}: the message « {text} » ({key}) is not quoted"));
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}\n(docs/guide.md#tool-pages)", problems.join("\n"));
}
