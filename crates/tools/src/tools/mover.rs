//! Move: click a start point, then a destination, both inferred (docs/tools/inferences.md): the destination
//! follows the red, green and blue axes from the start, and edges' parallels; the arrow keys
//! lock an axis (→ red X, ← green Y, ↑ blue Z, ↓ unlock) and Shift holds the line inferred. A
//! tap of the copy modifier (Option on macOS, Ctrl elsewhere), before or while moving, toggles
//! copying. Once done, the tool restarts, kept as the previous one
//! (docs/tools/interaction.md#the-previous-tool): a distance typed then moves again along the
//! same direction, and after a copy `5x` makes an array of 5 at the same step, `/5` spreads 5
//! copies over the same distance. A typed distance finishes the move along the current
//! direction (`@/2`: half the way so far), a typed point at it (`[x;y;z]` in the context's
//! axes, `<dx;dy;dz>` from the start). What is moved is picked first (docs/tools/selection.md, [`Picker`]):
//! the selection, else a click, Shift clicks or a rectangle; once moved, the selection is kept
//! and taken again (Esc lets it go), once copied, it is let go and the tool picks again. The box of what moves gives its corners as start points
//! (docs/tools/inferences.md#selection-box).
//!
//! Paste at the cursor (docs/tools/copy-paste.md) carries what was just pasted in place with this tool, held
//! by a corner ([`MoveTool::carrying`]): the click puts the paste, moved, in the paste's
//! place in the history (one step), without copying.

use super::DragClicks;
use super::kit::again::Made;
use super::kit::box_grips::BoxGrips;
use super::kit::carried::{Carried, done_again};
use super::kit::pick::Picker;
use crate::scene::Owner;
use glam::{DAffine3, DVec2, DVec3};
use skraft_i18n::t;
use skraft_model::{Id, Operation};

use super::{Command, Cx, INK, Key, Motion, MotionStep, OptionValue, Preview, Tool, ToolInput, ToolKind, ToolOption, guide_color};
use crate::draw::{Drawing, Ends, Pen};
use crate::infer::Inference;
use crate::vcb::{PointRef, Vcb, VcbKind, VcbValue};

#[derive(Default)]
pub struct MoveTool {
    picker: Picker,
    /// The selection is taken, as the last input left it (else the tool picks).
    taken: bool,
    state: State,
    copy: bool,
    /// What moves (the selection taken).
    carried: Carried,
    cursor: Option<DVec3>,
    snap: Option<Inference>,
    /// The move done: this tool is then the previous one, taking the values typed after it.
    done: Option<Made<MotionStep>>,
    /// The paste carried: the click replaces it by itself moved.
    pasted: Option<Box<Operation>>,
    /// A component carried from the library, the pointer off the view: not drawn.
    away: bool,
    /// The box of what moves.
    grips: BoxGrips,
}

#[derive(Default, Clone, Copy)]
enum State {
    #[default]
    Start,
    Moving {
        from: DVec3,
        to: DVec3,
    },
}

/// A value typed after the move `done`: a distance moves again along the same direction (a
/// negative one the other way), a count makes the copy an array.
fn moved_again(done: &mut Option<Made<MotionStep>>, input: &ToolInput) -> Vec<Command> {
    done_again(done, |step| {
        step.again(input, |step| match (input, step.motion) {
            (ToolInput::Value(VcbValue::Lengths(v)), Motion::Translate(by)) => Some(Motion::Translate(by.try_normalize()? * v[0])),
            _ => None,
        })
    })
}

impl MoveTool {
    /// Carries `entities`, just pasted by `pasted`, from `from`: already moving.
    pub fn carrying(entities: Vec<Id>, from: DVec3, pasted: Operation) -> Self {
        let mut tool = MoveTool {
            state: State::Moving { from, to: from },
            carried: Carried::of(entities),
            pasted: Some(Box::new(pasted)),
            ..Default::default()
        };
        // A component placed from the library shows once the pointer is over the view.
        tool.away = tool.placing();
        tool
    }

    /// Is what it carries a component placed from the library (docs/ui/components-library.md#placing)? Then
    /// no distance (none is measured from its origin) and nothing drawn while the pointer is
    /// off the view.
    fn placing(&self) -> bool {
        matches!(self.pasted.as_deref(), Some(Operation::PlaceOccurrence { .. }))
    }

    /// The destination under `px`: inferred on the scene (ignoring what moves, unless copying:
    /// then the original stays in place) and on the lines through `from`, held on the locked
    /// line if any, else on the horizontal plane through `from`.
    fn target(&self, cx: &Cx<'_>, px: DVec2, from: DVec3) -> (DVec3, Option<Inference>) {
        let keep = |o: &Owner<'_>| self.carried.inferred_on(cx, o, self.copy);
        match cx.infer_from(px, keep, Some((from, cx.axis(2))), from, cx.lock()) {
            Some(i) => (i.point, Some(i)),
            None => (from, None),
        }
    }

    fn finish(&mut self, cx: &Cx<'_>, from: DVec3, to: DVec3) -> Vec<Command> {
        self.state = State::Start;
        let carried = std::mem::take(&mut self.carried);
        self.snap = None;
        if let Some(pasted) = self.pasted.take() {
            let op = cx.moved().paste(&pasted, DAffine3::from_translation(to - from));
            return vec![Command::Replace { previous: pasted, op: Box::new(op) }];
        }
        // Moved, the selection is kept, taken again: the next click starts another move; copied,
        // it is let go and the tool picks again (OCL's restart), docs/tools/selection.md. The
        // tool restarts, this one kept for the values typed after.
        carried.applied(cx, self.copy, Motion::Translate(to - from), 1.0, &mut self.done)
    }
}

impl MoveTool {
    fn input_state(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        if self.done.is_some() {
            return moved_again(&mut self.done, input);
        }
        self.picker.shift_released(cx);
        let picking = matches!(self.state, State::Start) && self.pasted.is_none() && !self.picker.taken(cx);
        match (input, self.state) {
            // A paste carried is placed, not copied.
            (ToolInput::Key { key: Key::Copy, .. }, _) if self.pasted.is_none() => self.copy = !self.copy,
            // Picking (docs/tools/selection.md): what moves becomes the selection.
            _ if picking => {
                self.snap = None;
                self.cursor = None;
                return self.picker.input(input, cx).0;
            }
            (ToolInput::Hover { px }, State::Start) => {
                let (ids, deep) = (self.picker.selection(cx), self.picker.deep(cx));
                self.snap = self.grips.infer_corners(cx, *px, &ids, &deep);
                self.cursor = self.snap.as_ref().map(|i| i.point);
            }
            (ToolInput::Hover { px }, State::Moving { from, .. }) => {
                self.away = false;
                let (to, snap) = self.target(cx, *px, from);
                self.state = State::Moving { from, to };
                self.snap = snap;
            }
            (ToolInput::Click { px, .. }, State::Start) => {
                let carried = Carried::taken(cx, &self.picker);
                let snap = self.grips.infer_corners(cx, *px, &carried.entities, &carried.paths);
                let Some(from) = snap.map(|i| i.point) else { return vec![] };
                self.carried = carried;
                self.state = State::Moving { from, to: from };
            }
            (ToolInput::Click { .. }, State::Moving { from, to }) => return self.finish(cx, from, to),
            (ToolInput::Value(VcbValue::Point(p)), State::Moving { from, .. }) => return self.finish(cx, from, *p),
            (ToolInput::Value(VcbValue::Lengths(v)), State::Moving { from, to }) => {
                let d = v[0];
                // Along the locked line, on the cursor's side; else towards the cursor.
                let dir = match cx.lock().map(|l| l.dir) {
                    Some(d) if (to - from).dot(d) < 0.0 => -d,
                    Some(d) => d,
                    None => (to - from).try_normalize().unwrap_or(cx.axis(0)),
                };
                return self.finish(cx, from, from + dir * d);
            }
            _ => {}
        }
        vec![]
    }
}

impl Tool for MoveTool {
    fn kind(&self) -> ToolKind {
        ToolKind::Move
    }

    fn cursor(&self, cx: &Cx<'_>) -> Option<crate::tools::Cursor> {
        Some(if self.picking() {
            self.picker.cursor(cx, crate::tools::Cursor::Move)
        } else if self.copy {
            crate::tools::Cursor::MoveCopy
        } else {
            crate::tools::Cursor::Move
        })
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        let out = self.input_state(input, cx);
        self.taken = self.picker.taken(cx);
        out
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        match self.state {
            State::Start if self.picking() => {
                let mut p = Preview::default();
                self.picker.preview(&mut p);
                p
            }
            State::Start => {
                let mut drawing = Drawing::default();
                let d = &mut cx.drawer(&mut drawing);
                self.grips.draw(d, cx);
                if let Some(c) = self.cursor {
                    d.mark(c);
                }
                Preview { drawing, inference: self.snap.clone(), ..Default::default() }
            }
            State::Moving { .. } if self.away => Preview { away: true, ..Default::default() },
            // A component placed: where it goes, no distance from where it was put in place.
            State::Moving { from, to } if self.placing() => {
                Preview { ghost: Some(DAffine3::from_translation(to - from)), inference: self.snap.clone(), ..Default::default() }
            }
            State::Moving { from, to } => {
                let color = self.snap.as_ref().map_or(INK, |i| guide_color(i.kind));
                let mut drawing = Drawing::default();
                let d = &mut cx.drawer(&mut drawing);
                // Seen through what lies between: dashed behind faces; the head over everything,
                // readable at the cursor; its length at its middle (not moved yet: only while
                // the distance is typed).
                d.pen(Pen::new(color).x_ray()).line(from, to);
                d.pen(Pen::new(color).over()).arrow_heads(from, to, Ends::End);
                d.length_always(from, to, color, Some(0)).mark(from);
                Preview { drawing, ghost: Some(DAffine3::from_translation(to - from)), inference: self.snap.clone(), ..Default::default() }
            }
        }
    }

    fn status(&self, cx: &Cx<'_>) -> String {
        if let Some(Made { step: done, .. }) = &self.done {
            return if done.copy { t!("tool.move.hint.array") } else { t!("tool.move.hint.again") };
        }
        let hint = match self.state {
            State::Start if self.picking() => self.picker.status_in(
                cx,
                [t!("tool.move.hint.pick"), t!("tool.move.hint.pick_body")],
                [t!("tool.move.hint.gather"), t!("tool.move.hint.gather_body")],
            ),
            State::Start => t!("tool.move.hint.start", copy_key = super::copy_key()),
            // A component placed from the library (docs/ui/components-library.md#placing), or a paste.
            State::Moving { .. } if self.placing() => return t!("tool.move.hint.place"),
            State::Moving { .. } if self.pasted.is_some() => return t!("tool.move.hint.paste"),
            State::Moving { .. } => t!("tool.move.hint.destination"),
        };
        super::with_copying(hint, self.copy)
    }

    fn vcb(&self) -> Option<Vcb> {
        if let Some(Made { step: done, .. }) = &self.done {
            let Motion::Translate(by) = done.motion else { return None };
            let vcb = Vcb::new(t!("tool.move.vcb.distance"), VcbKind::Lengths(vec![by.length()]));
            return Some(if done.copy { vcb.counts(1) } else { vcb });
        }
        match self.state {
            // A component placed: no distance to type.
            State::Moving { .. } if self.placing() => None,
            State::Moving { from, to } => Some(Vcb {
                point: Some(PointRef { from, to }),
                ..Vcb::new(t!("tool.move.vcb.distance"), VcbKind::Lengths(vec![(to - from).length()]))
            }),
            State::Start => None,
        }
    }

    fn copying(&self) -> bool {
        self.copy
    }

    fn options(&self, _: &Cx<'_>) -> Vec<ToolOption> {
        // What is carried (a paste, a component placed) is never copied: no toggle for it.
        if self.pasted.is_some() {
            return Vec::new();
        }
        vec![ToolOption {
            key: "copy",
            label: t!("tool.move.option.copy"),
            tip: t!("tool.move.option.copy_tip", copy_key = super::copy_key()),
            value: OptionValue::Toggle(self.copying()),
            choices: Vec::new(),
            saved: false,
            icon: None,
            swatch: None,
        }]
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        if let ("copy", OptionValue::Toggle(on)) = (key, value)
            && self.pasted.is_none()
        {
            self.copy = *on;
        }
    }

    /// Picking, a drag draws a selection rectangle; then, it moves from the press to the
    /// release (SketchUp's).
    fn drag_clicks(&self) -> DragClicks {
        match self.state {
            State::Start if self.picking() => DragClicks::No,
            State::Start => DragClicks::PressAndRelease,
            State::Moving { .. } => DragClicks::Release,
        }
    }

    fn busy(&self) -> bool {
        matches!(self.state, State::Moving { .. }) || self.picker.busy()
    }

    fn picks_first(&self) -> bool {
        true
    }

    /// Picking what it moves (docs/tools/selection.md).
    fn picking(&self) -> bool {
        matches!(self.state, State::Start) && self.pasted.is_none() && !self.taken
    }

    fn picks_parts(&self) -> bool {
        true
    }

    fn leave(&mut self) {
        self.picker.leave();
        if self.placing() {
            self.away = true;
        }
    }

    fn back(&mut self) {
        if !self.picker.back() {
            self.reset();
        }
    }

    fn reset(&mut self) {
        self.picker = Picker::default();
        self.state = State::Start;
        self.copy = false;
        self.done = None;
        self.carried = Carried::default();
        self.snap = None;
        self.pasted = None;
        self.away = false;
        self.grips = BoxGrips::default();
    }
}
