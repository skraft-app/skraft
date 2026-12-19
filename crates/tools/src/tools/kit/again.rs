//! A tool's operation done again with a value typed after it (docs/tools/interaction.md#the-previous-tool):
//! the tool keeps its last step as it ended and plays the value through its own steps again,
//! its `Apply` turned into the `Replace` of the operation done (one undo step). The shapes,
//! Stretch, Profile, Measure, the section plane, Slice, Trim and the copy tools play it through
//! [`Replays`].

use skraft_model::Operation;

use crate::editor::NoticeKind;
use crate::tools::{Command, Cx, Tool, ToolInput};

/// A tool whose step kept plays a value typed after it through its own `input`, as typed then
/// ([`typed_again`]).
pub(in crate::tools) trait Replays: Tool {
    type Step: Clone;
    /// The operation done, kept.
    fn made(&mut self) -> &mut Option<Made<Self::Step>>;
    /// Puts the step `step` back, to play the value through.
    fn resume(&mut self, step: &Self::Step);
    /// Back at rest once the value is played, the operation done again kept.
    fn settle(&mut self);
    /// The value `input` played through the step put back: its `input`, unless the tool's
    /// step needs more to end (Slice's planes spread, ended by a click).
    fn play(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.input(input, cx)
    }
    /// The value played, the operation kept in `made` (done again, refused or back where it
    /// started): what the tool adds to it from the step `from` it was played from (Stretch's
    /// grip, where the turning arc goes).
    fn replayed(&mut self, _from: &Self::Step) {}
}

/// The commands of a value typed after `tool`'s operation done, at the start of its `input`:
/// none while it has none done. Its step put back, the value played through `input`, its
/// commands turned by [`made_again`]; anything but a value leaves it as it is.
pub(in crate::tools) fn typed_again<T: Replays>(tool: &mut T, input: &ToolInput, cx: &Cx<'_>) -> Option<Vec<Command>> {
    let before = tool.made().take()?;
    if !matches!(input, ToolInput::Value(_)) {
        *tool.made() = Some(before);
        return Some(Vec::new());
    }
    tool.resume(&before.step);
    let out = tool.play(input, cx);
    tool.settle();
    let from = before.step.clone();
    let out = made_again(out, before, tool.made());
    tool.replayed(&from);
    Some(out)
}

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
                        Some(last) => Command::Replace { previous: Box::new(last), op: Box::new(op) },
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
