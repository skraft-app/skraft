//! Flip (« Retourner »): turns occurrences (or the open part's bodies) over in place, across
//! the plane through the centre of their box normal to one axis — after OpenCutList's
//! SmartAxes `SmartAxesFlipActionHandler`, a tool of its own here since only the placements
//! change, never a definition.
//!
//! - **Target**: the selection when there is one; else the part (or module, or body) under the
//!   cursor, which a click flips without selecting it. Shift clicks and rectangles gather a
//!   selection ([`Picker`]).
//! - **Direction**: the option red, green or blue (saved), which the arrow keys choose too
//!   (→ red, ← green, ↑ blue: they lock no axis here); the plane is normal to that axis of the axes the option chooses — the model's, the
//!   context's, or each occurrence's own (then each flips about its own centre).
//! - **A click** flips at once, in one undo step, and the tool goes on (OCL's `_restart`): the
//!   selection flipped is let go, the next click flips what is under the cursor.

use glam::DVec3;
use skraft_i18n::t;
use skraft_model::Operation;

use super::handle::{ACTIVE, AXES, Axes, CONTEXT, ENTITY, Memo, Target, axes, draw_box, reflection};
use super::pick::Picker;
use super::{Command, Cursor, Cx, Key, OptionChoice, OptionValue, Preview, Tool, ToolInput, ToolKind, ToolOption, axis_ink};
use crate::draw::{Brush, Pen};

/// The direction option (saved): the axis normal to the plane.
pub(super) const DIRECTION: &str = "direction";
const X: &str = "x";
const Y: &str = "y";
const Z: &str = "z";

/// How far past the box the plane is drawn (pixels; OCL's `PX_INFLATE_VALUE`).
const PLANE_PX: f64 = 50.0;
/// The plane's fill opacity (OCL's 0.3).
const PLANE_FILL: f32 = 0.3;

/// The axis the plane is normal to: the option's.
fn direction(cx: &Cx<'_>) -> usize {
    match cx.choice(DIRECTION) {
        Some(Y) => 1,
        Some(Z) => 2,
        _ => 0,
    }
}

/// The world reflection that flips `t` across the plane through its centre normal to its axis `k`.
fn flip_of(t: &Target, k: usize) -> glam::DAffine3 {
    reflection(t.world(t.center()), t.dir(k))
}

/// The operation flipping each of `targets` across its plane normal to `k`: one undo step.
fn operation(targets: &[Target], k: usize) -> Option<Operation> {
    let mut ops: Vec<Operation> = targets.iter().map(|t| t.moved.transform(t.entities.clone(), flip_of(t, k))).collect();
    match ops.len() {
        0 => None,
        1 => ops.pop(),
        _ => Some(Operation::Batch(ops)),
    }
}

#[derive(Clone, Default)]
pub struct FlipTool {
    picker: Picker,
    memo: Memo,
}

impl FlipTool {
    /// What a click flips now, each with its own plane: the selection (one box, or one per
    /// occurrence in their own axes), else what is under the cursor.
    fn targets(&self, cx: &Cx<'_>) -> Vec<Target> {
        let axes = axes(cx);
        if self.picker.taken(cx) {
            let deep = self.picker.deep(cx);
            if axes == Axes::Entity {
                // Each about its own centre, in its own axes; the guides selected stay.
                if !deep.is_empty() {
                    return deep
                        .iter()
                        .filter_map(|p| {
                            let one = std::slice::from_ref(p);
                            let mut t = Target::of_deep(cx, one, axes)?;
                            t.moved = cx.moved_deep(one, &[]);
                            Some(t)
                        })
                        .collect();
                }
                return self.picker.selection(cx).iter().filter_map(|id| Target::of(cx, &[*id], axes)).collect();
            }
            return self.memo.target(cx).into_iter().collect();
        }
        if let Some(id) = self.picker.hovered {
            return Target::of(cx, &[id], axes).into_iter().collect();
        }
        if let Some(p) = &self.picker.hovered_part {
            return Target::of_deep(cx, std::slice::from_ref(p), axes).into_iter().collect();
        }
        Vec::new()
    }
}

impl Tool for FlipTool {
    fn kind(&self) -> ToolKind {
        ToolKind::Flip
    }

    fn cursor(&self, cx: &Cx<'_>) -> Option<Cursor> {
        Some(self.picker.cursor(cx, Cursor::Flip))
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.picker.shift_released(cx);
        let taken = self.picker.taken(cx);
        match input {
            // What a click would flip: the selection, else what is under the cursor.
            ToolInput::Hover { .. } if taken => self.picker.leave(),
            // The arrows choose the direction (SketchUp's: → red, ← green, ↑ blue).
            ToolInput::Key { key: key @ (Key::Right | Key::Left | Key::Up), .. } => {
                let value = match key {
                    Key::Right => X,
                    Key::Left => Y,
                    _ => Z,
                };
                return vec![Command::SetOption { key: DIRECTION, value: OptionValue::Choice(value.into()) }];
            }
            ToolInput::Key { key: Key::Down, .. } => {}
            ToolInput::Click { mods, .. } if !mods.toggle && !self.picker.busy() => {
                if !taken {
                    // What the cursor is over now (a click without a move before it).
                    let _ = self.picker.input(&ToolInput::Hover { px: click_px(input) }, cx);
                }
                let Some(op) = operation(&self.targets(cx), direction(cx)) else { return vec![] };
                // The selection flipped let go, as the copy tools do: the tool goes on as if
                // nothing had been selected.
                return if taken { vec![Command::Apply(op), Command::Select(Vec::new())] } else { vec![Command::Apply(op)] };
            }
            _ => return self.picker.input(input, cx).0,
        }
        vec![]
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        let mut p = Preview::default();
        self.picker.preview(&mut p);
        let k = direction(cx);
        let color = axis_ink(k);
        let draw = &mut cx.drawer(&mut p.drawing);
        for t in self.targets(cx) {
            draw_box(draw, &t, t.frame);
            // The plane (OCL's): the box's section through its centre, past it on every side.
            let c = t.center();
            let pad = draw.px(t.world(c), PLANE_PX);
            let (i, j) = ((k + 1) % 3, (k + 2) % 3);
            let (ei, ej) = (DVec3::AXES[i] * (t.half()[i] + pad), DVec3::AXES[j] * (t.half()[j] + pad));
            let origin = c - ei - ej;
            draw.in_frame(t.frame, |d| {
                d.brush(Brush::new([color[0], color[1], color[2], PLANE_FILL])).fill_rectangle(origin, ei * 2.0, ej * 2.0);
                d.pen(Pen::new(color)).rectangle(origin, ei * 2.0, ej * 2.0);
            });
        }
        p
    }

    fn status(&self) -> String {
        self.picker.status(t!("tool.flip.hint.pick"), t!("tool.handle.hint.gather"))
    }

    fn busy(&self) -> bool {
        self.picker.busy()
    }

    fn picks_first(&self) -> bool {
        true
    }

    /// A click flips: never a pick step of its own (the arrow cursor not shown).
    fn picking(&self) -> bool {
        false
    }

    fn picks_parts(&self) -> bool {
        true
    }

    fn takes_arrows(&self) -> bool {
        true
    }

    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let choice = |value: &'static str, label: String, tip: String, icon: Option<&'static str>| OptionChoice { value, label, tip, icon };
        let entity = axes(cx) == Axes::Entity;
        // In each occurrence's own axes, the cut list's words (OCL's Lo, La, Ép).
        let directions = if entity {
            vec![
                choice(X, t!("tool.flip.option.length"), t!("tool.flip.option.length_tip"), None),
                choice(Y, t!("tool.flip.option.width"), t!("tool.flip.option.width_tip"), None),
                choice(Z, t!("tool.flip.option.thickness"), t!("tool.flip.option.thickness_tip"), None),
            ]
        } else {
            vec![
                choice(X, t!("tool.flip.option.x"), t!("tool.flip.option.x_tip"), None),
                choice(Y, t!("tool.flip.option.y"), t!("tool.flip.option.y_tip"), None),
                choice(Z, t!("tool.flip.option.z"), t!("tool.flip.option.z_tip"), None),
            ]
        };
        let axes_value = match axes(cx) {
            Axes::Active => ACTIVE,
            Axes::Context => CONTEXT,
            Axes::Entity => ENTITY,
        };
        vec![
            ToolOption {
                key: DIRECTION,
                label: t!("tool.flip.option.direction"),
                tip: t!("tool.flip.option.direction_tip"),
                value: OptionValue::Choice([X, Y, Z][direction(cx)].into()),
                choices: directions,
                saved: true,
                icon: None,
                swatch: None,
            },
            ToolOption {
                key: AXES,
                label: t!("tool.flip.option.axes"),
                tip: t!("tool.flip.option.axes_tip"),
                value: OptionValue::Choice(axes_value.into()),
                choices: vec![
                    choice(ACTIVE, t!("tool.handle.option.active"), t!("tool.flip.option.active_tip"), Some("axes_active")),
                    choice(CONTEXT, t!("tool.handle.option.context"), t!("tool.flip.option.context_tip"), Some("axes_context")),
                    choice(ENTITY, t!("tool.handle.option.entity"), t!("tool.flip.option.entity_tip"), Some("axes_entity")),
                ],
                saved: true,
                icon: None,
                swatch: None,
            },
        ]
    }

    fn leave(&mut self) {
        self.picker.leave();
    }

    fn back(&mut self) {
        self.picker.back();
    }

    fn reset(&mut self) {
        *self = FlipTool::default();
    }
}

/// The point of a click.
fn click_px(input: &ToolInput) -> glam::DVec2 {
    match input {
        ToolInput::Click { px, .. } => *px,
        _ => glam::DVec2::ZERO,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::Moved;
    use glam::DAffine3;
    use skraft_model::Id;

    fn target(frame: DAffine3) -> Target {
        Target {
            entities: vec![Id(1)],
            moved: Moved::Occurrences { context: Id(0), frame: DAffine3::IDENTITY },
            frame,
            lo: DVec3::ZERO,
            hi: DVec3::new(100.0, 40.0, 20.0),
            filled: false,
        }
    }

    #[test]
    fn a_flip_turns_the_box_over_in_place() {
        let t = target(DAffine3::from_translation(DVec3::new(10.0, 0.0, 0.0)));
        let f = flip_of(&t, 0);
        assert!(f.matrix3.determinant() < 0.0);
        // Across x = 60: the box stays where it was, its two ends swapped.
        assert!((f.transform_point3(DVec3::new(10.0, 5.0, 5.0)) - DVec3::new(110.0, 5.0, 5.0)).length() < 1e-9);
        let f = flip_of(&t, 2);
        assert!((f.transform_point3(DVec3::new(10.0, 5.0, 0.0)) - DVec3::new(10.0, 5.0, 20.0)).length() < 1e-9);
    }

    #[test]
    fn several_targets_flip_in_one_step() {
        let ts = [target(DAffine3::IDENTITY), target(DAffine3::from_translation(DVec3::X * 500.0))];
        assert!(matches!(operation(&ts, 1), Some(Operation::Batch(ops)) if ops.len() == 2));
        assert!(matches!(operation(&ts[..1], 1), Some(Operation::Transform { .. })));
        assert!(operation(&[], 1).is_none());
    }
}
