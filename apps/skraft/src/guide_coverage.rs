//! Every command has its page in the user guide (docs/guide.md#coverage): its label quoted
//! between « » in a page of `guide/fr/`, or its id in `guide/undocumented.txt`, the list of
//! those still waiting for theirs. The list only goes down: a command quoted somewhere must
//! leave it, and a new command needs a page — or to be added to the list, in the diff.

use std::collections::BTreeSet;

use crate::commands::{COMMANDS, Command, Menu, recent_slot};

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
