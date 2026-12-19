# A tool done is kept as the previous tool, which takes what is typed after it

- Status: accepted (2026-12-18; built for Move and Rotate; amended 2026-12-18: the drawing tools, Stretch, Profile, Measure and the section plane, Slice and Trim, the copy tools; not the rounds, the chamfers, the draft nor Paneling)
- Design: [The previous tool](../tools/interaction.md#the-previous-tool)

## Context

SketchUp and OpenCutList let a value be typed **after** an operation to correct it: a move of
50 done, `80` typed, and the part is moved 80 instead, in one undo step. Skraft had it in pieces
only: the copies' count after a copy in Move and Rotate (`LastCopy`, kept by each tool), the
copy tools' own `retype`, and the quick tools' card, whose tool, once it handed back, was kept
**aside** to take what was typed next ([0022](0022-quick-tool-return-slot.md),
[0036](0036-tool-stack.md)). A tool restarted after its operation forgot it: an angle typed after
a turn was lost.

OpenCutList does it once for all its tools (`smart_tool.rb`): when an action handler is done,
`_restart` starts a new handler of its class, the old one passed to it as its
`previous_action_handler`; while the new one is at its startup state, `onToolUserText` hands
the text to the previous one first, which reads it in its final state — every bit of its
context still there — and does its operation again. The link is cut when the new handler starts
something, on Esc, or on a reset.

## Decision

1. **A tool done restarts through the editor.** Its operation applied, a tool says so
   (`Command::Restart`): the editor keeps it as it is, in its done state, as the **previous
   tool**, and starts a new tool of its kind in its place (`Editor::fresh_tool`, the same start
   as choosing it). A quick tool handing back is kept so too: the quick tools' « aside » is the
   same thing (`editor/previous.rs`).
2. **What is typed goes to the previous tool first**, while the active tool is at its first
   step (not busy), if the previous one takes a value then (`Tool::vcb` in its done state); it
   does its operation again with it, in place of the last one (`Command::Replace`, which checks
   that this is still the last step: one undo step). The measurements box shows its value, the
   status bar adds its hint. Otherwise the active tool reads the text, as before.
3. **It is let go** when the active tool starts something (busy), on Esc (which then does what
   it does besides: Esc after a move also lets the selection go), on an undo or a redo, when a
   tool is chosen — and **when the selection is no longer the one it left**, from wherever it
   changed (a click, the navigator, Select all): the editor notes the selection once the
   previous tool's operation is computed, and compares it. A tool does not watch the selection
   itself.
4. **A tool keeps in its done state what its operation needs to be done again.** Move and Rotate
   keep a `MotionDone` (what was carried, the motion, copied or not, the count typed, the
   operation applied), which replaces `LastCopy`; Rotate keeps the sense the cursor turned in,
   so that a typed angle turns that way and a negative one the other.
5. **Every tool where it makes sense follows**, one family per branch: the shapes, the tape and
   the section; Stretch and the profile; « Trancher » and « Rogner »; the rounds, the chamfers,
   the draft and « Panneauter » (there, a value typed outside an operation sets the option of
   the next one, as now). The copy tools' own `retype` moves onto it.

## Amendment: the drawing tools (2026-12-18)

- **Cuboid, Cylinder, Prism** keep their last step as it ended and play the value typed after
  them through their own steps again (no second way of making a shape): alone, the height; a
  list, the base too (Cuboid: length;width[;height], Cylinder: radius or diameter;height). The
  values are unsigned, the sides going the way they were drawn. « Tournage » has no value to
  type again.
- **A creation made again is followed as a creation**: `Command::Replace` takes what follows from
  the same function as `Command::Apply` (`Editor::after_for`): the quick tools' card offered
  again, the name not asked again. **The name given** in the naming dialog (within the creation's
  step) is given again to the part made again, in its step.
- **The guard also holds the history's revision**: another step done since (a name given by the
  toast's button, an edit in a field) lets the previous tool go, rather than a `Replace` refused
  with a message. A name joining the creation's step follows it.
- **The active tool's own value first**: a tool taking a value at its first step (Cuboid and
  Cylinder measuring from a corner) reads it; and **what the previous tool does not read** goes
  on to the active tool and its options (`3x` after a shape sets the offset), its refusal said
  only when none reads it.

## Amendment: Stretch, and a redo computed before it is shown (2026-12-18)

- **Stretch** follows the shapes' way (`kit/again.rs`, shared): its stretch step kept as it was
  before, its cutters with it; a measure typed after plays through `finish_checked`, refused as
  it would be then. A part only clicked (not selected) stays its target: a tool tells a gesture
  under way (`Tool::under_way`) from what it only aims at, the previous tool let go by the first
  only. The new tool is the old one's `Tool::restarted`: on the same part, with its cutters,
  axis and last measures (double-click, Shift), as OCL's handler reads its previous one.
- **A `Replace` is computed on the state before the last step**, the document shown as it is
  until the result lands and takes the step's place (`History::replace_last`) — rather than
  undone first, which put the part back as it was while the kernel computed. Nothing to restore
  on a failure. Meanwhile an arc turns where the tool works (`Tool::working_at`, Stretch's grip;
  Panneauter's arc, moved to the drawer).
- **Back where it started**: a value that asks for nothing (a stretch typed back to its length)
  undoes the step (`Command::Revert`), the tool keeping it to be done again from there.

## Amendment: Profile (2026-12-18)

- **Every value its gestures take can be typed again**, through the same `kit/again.rs`: a
  corner's or a side's distance (along the move made, by the mouse or typed) or a corner's
  point, a side's bulge (sagitta, or radius with `r` or measured by its radius), a fillet's
  radius, a whole circle's radius — after a double-click taking the last bend or radius too.
  The value is played through the gesture's own step, kept as it was when taken, against the
  profile as it was before.
- **No value, no previous tool**: a corner inserted by a double-click and Delete type nothing;
  they leave none. A grip dropped where it was taken makes no step (a profile unchanged
  applies nothing).
- **The new tool** is on the same body, its bulges measured as before (sagitta or radius).

## Amendment: Measure and the section plane (2026-12-18)

- **Measure** keeps the guide's step and the point the cursor gave then (`Laid`): another
  offset lays a parallel, tangent or concentric guide again from the same curve, on the side
  the cursor was (negative, the other), clicked or typed first; another length lays a guide
  point again along the same direction. A line through two points clicked takes no value and
  leaves no previous tool.
- **The section plane** keeps its placing: another depth places it again from the same face.
- Neither computes in the kernel: the result shows at once, no arc turning.

## Amendment: Slice and Trim, the value played where the step started (2026-12-18)

- **Slice** takes again any value its plane step takes — a distance, `5x`, `/5`, spacings —,
  from the same parts and reference: a single plane can become planes spread, and back.
  **Trim** takes another distance, the side kept as chosen, not asked again. Their step keeps
  the parts they cut (`CutPlane::kept`): the selection is let go once they cut.
- **Played on the document before the step it replaces** (`History::previous`), not the one
  shown: what a tool reads of the document is then where its operation started (a part sliced
  is a module after). The step undone by a value back where it started (`Command::Revert`),
  the document shown is that one.
- **The tool after it takes the value too**: once a value typed is played, the active tool, of
  the same kind and at its first step, is started again from the previous one
  (`Tool::restarted`) — Slice's planes spread, Trim's last distance for Shift, Stretch's
  measures are the new ones.
- **What it leaves is noted once all its commands ran**: a part made, selected as it lands,
  then the selection let go, no longer lets the previous tool go.

## Amendment: the rounds, the chamfers, the draft and Paneling stay out (2026-12-18)

- **« Arrondir », « Chanfreiner », « Effiler », « Panneauter » are not the previous tool**: a
  value typed at rest — right after Enter too — sets the size of the next operation (the
  tool's saved option), as it did. *Why:* with the value redoing the last one, how to set the
  next would be hard to tell. The rule holds where a value typed at rest has no meaning of
  its own.
- **Paneling takes its thickness at rest**, before a part is taken, as the others take theirs.

## Amendment: the copy tools (2026-12-18)

- **« Copier en ligne », « Copier en grille », « Répartir » leave their own `retype`** (a
  `last` kept by the tool, its `Replace` built by hand, the picker forgetting it on a click) for
  the previous tool: their copies made are kept as the others' steps (`kit/again.rs`,
  `Copying::done`), any value their placing step takes is played again from the same parts,
  axes, direction and measure. The next tool keeps the count typed (`Tool::restarted`).
- **Let go as every previous tool**: an undo, Esc, another selection or tool; a value typed
  then is read by the active tool, no longer refused with « Le dernier pas n'est plus cette
  opération ». A part clicked after the copies is the next tool's.
- **The previous tool is kept aside while its own commands run**: the copies made again are
  selected as they land, then let go, and the active tool aims meanwhile; neither lets it go.
  What it leaves is noted after them.

## Alternatives considered

- **A « last operation » record kept by each tool** (a kit type holding what was done, the
  operation and the selection it left). It keeps less than the tool's whole state, so each tool
  chooses again what to keep, and the selection guard is repeated in every tool; OpenCutList's
  handler chain keeps the whole context for free and the guard in one place.
- **The tool resetting itself and keeping a `last` field** (what Move and Rotate did for the
  copies' count). A second state inside the tool, beside its steps, cleared by hand at each
  pick; the quick tools already needed the editor to keep a whole tool aside.
- **Esc only letting the previous tool go** (what the quick tools' aside did). After a move, two
  Esc were then needed to let the selection go; the previous tool is let go by the Esc that
  does the rest.
