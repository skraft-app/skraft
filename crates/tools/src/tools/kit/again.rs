//! A tool's operation done again with a value typed after it (docs/tools/interaction.md#the-previous-tool):
//! the tool keeps its last step as it ended and plays the value through its own steps again,
//! its `Apply` turned into the `Replace` of the operation done (one undo step). The shapes and
//! Stretch use it.

use skraft_model::Operation;

use crate::editor::NoticeKind;
use crate::tools::{Command, replacing};

/// An operation done, for the values typed after it: the tool's last step as it ended (its
/// measure the one done), and the operation applied — none when a value typed brought it back
/// to where it started.
#[derive(Clone)]
pub(in crate::tools) struct Made<S> {
    pub step: S,
    pub op: Option<Operation>,
}

/// A tool's commands `out`, ending its step `step`: the operation they apply kept in `made`, the
/// tool restarting — this one kept as the previous tool.
pub(in crate::tools) fn keep_made<S>(mut out: Vec<Command>, step: Option<S>, made: &mut Option<Made<S>>) -> Vec<Command> {
    let op = out.iter().find_map(|c| match c {
        Command::Apply(op) => Some(op.clone()),
        _ => None,
    });
    if let (Some(step), Some(op)) = (step, op) {
        *made = Some(Made { step, op: Some(op) });
        out.push(Command::Restart);
    }
    out
}

/// The commands `out` of the operation `before` done again with a value typed after it, and
/// nothing restarting: what they apply replaces what `before` applied (one undo step), or is
/// applied when it applied nothing. Refused (a word said), `before` stays. Nothing to do (the
/// value it started from, as a stretch typed back to its length): what `before` applied is
/// undone, the operation kept to be done again from there.
pub(in crate::tools) fn made_again<S>(out: Vec<Command>, before: Made<S>, made: &mut Option<Made<S>>) -> Vec<Command> {
    let refused = out.iter().any(|c| matches!(c, Command::Notify(NoticeKind::Error, _)));
    match made {
        Some(now) => {
            let mut last = before.op;
            out.into_iter()
                .filter(|c| !matches!(c, Command::Restart))
                .map(|c| match c {
                    Command::Apply(op) if now.op.as_ref() == Some(&op) => match last.take() {
                        Some(mut last) => replacing(&mut last, op),
                        None => Command::Apply(op),
                    },
                    c => c,
                })
                .collect()
        }
        None if refused => {
            *made = Some(before);
            out
        }
        None => {
            let Made { step, op } = before;
            *made = Some(Made { step, op: None });
            op.map(|op| Command::Revert(Box::new(op))).into_iter().chain(out).collect()
        }
    }
}
