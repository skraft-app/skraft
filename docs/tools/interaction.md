---
status: built
code: [crates/tools/src/tools/mod.rs, crates/tools/src/editor/mod.rs, crates/tools/src/editor/object_menu.rs, apps/skraft/src/workspaces/common/object_menu.rs, crates/tools/src/camera.rs, crates/tools/src/tools/select.rs, crates/tools/src/tools/erase.rs, crates/tools/src/scene.rs, crates/tools/src/vcb.rs, crates/model/src/expr.rs, crates/model/src/measure.rs]
---

# Interaction: SketchUp-style tools

How the user acts on the model: the active tool and its preview, navigation and standard
views, selection, hiding, the object menu, the eraser, drags, typed dimensions and copies. The interaction
follows SketchUp's, with OpenCutList's refinements where noted. Inferences (the point a tool
takes under the cursor) have their own page: [Inferences](inferences.md).

## Active tool and preview

An **active tool** (`ToolKind`: Select, Cuboid, Cylinder, Regular prism, Prism, Turn, Move, Rotate, the
booleans, Erase, Paint, Sample, Section, Measure, Stretch, the copy tools, Profile) receives
the viewport's events (hover, click, drag, keys) and produces, at the end, an `Operation`.
During the interaction it exposes a **preview** (ghost geometry) without touching the document.
The drawing tools' shapes are drawn in the scene, their lines hidden by faces as translucent
dashes, so that the depth of what is drawn shows ([Drawer](../render/drawer.md#dimensions)).

## Tool stack

As SketchUp's `push_tool` / `pop_tool`: a tool may run **over** the active one, which waits
under it **as it is** (its step, its hover, its options) and comes back when the one over it
hands back (`editor/stack.rs`, `Editor::stack`, each entry with what it waits for, `Over`):

- **Held** (`Over::Held`): the paint tool holds « Prélever » (`Command::Hold`) when the other
  modifier (Command on macOS, Alt elsewhere) is pressed; released, or Esc, and the paint tool is
  back. The paint tool holds it on the press only, not while the key stays down after Esc.
  The tool held knows it (`Cx::held`).
- **Quick tools** (`Over::Quick`): a tool started from the quick tools' card runs over the
  creation tool and hands back once its action is done, or given up
  ([Quick tools](quick-tools.md#the-return)).
- Esc with the tool over at its first step hands back too. **Choosing a tool** (ribbon, key,
  command, `Command::Start`) empties the stack.
- The ribbon marks the tools waiting under the active one with their frame alone
  (`Editor::suspended_tools`, `CommandView::waiting`).

Decision record: [A tool stack](../decisions/0036-tool-stack.md)

## The previous tool

OpenCutList's `previous_action_handler` (`editor/previous.rs`, `Editor::previous`): a tool
whose operation is done is kept as it is — in its done state, its context whole — and what is
typed next goes to it, to do its operation again with the new value.

- **Restart**: a tool done says so (`Command::Restart`); the editor keeps it as the previous
  tool and starts the one `Tool::restarted` gives in its place — a new one of its kind, which
  may take what it keeps across operations (Stretch: its part, cutters, axis, last measures) —,
  its options read and started (`Editor::fresh`). A quick tool handing back is kept the same
  way ([Quick tools](quick-tools.md#the-return)).
- **What is typed** while the active tool is at its first step, taking no value of its own
  there (Cuboid's distances from a corner do), goes to the previous tool first, when its
  `Tool::vcb` reads it: it does its operation again in place of the last one
  (`Command::Replace`, one undo step, followed as `Command::Apply` is: `Editor::after_for`).
  The value is played on the document before the step it replaces (its parts as they were
  then; the one shown once a value back where it started undid it), and the replacing
  operation computed on that state (`History::previous`), the document shown unchanged until
  it lands, when it takes the last
  step's place (`History::replace_last`): nothing goes back on screen meanwhile, and nothing is
  to restore if it fails. While the kernel computes it, an arc turns where the previous tool
  says it works (`Tool::working_at`, `Drawer::turning_arc`, Panneauter's). The value it started
  from (a stretch typed back to its length) undoes its step (`Command::Revert`); a value typed
  after that applies it again from there. The measurements box shows its value and the status
  bar adds its hint (`Editor::previous_status`).
  What it does not read (`5x`, a shape's offset) goes on to the active tool and its options; read
  by none, the previous tool's refusal is said. Once played, the active tool — its kind, at its
  first step — is started again from the previous one, taking what it keeps from the value
  typed now.
- **Let go** when the active tool starts a gesture (`Tool::under_way`: its `busy` but for what
  is only aimed at, as Stretch's part clicked), on Esc (which does the rest of its work too), on an
  undo or a redo, when a tool is chosen, and when the selection or the history's revision is no
  longer the one it left — noted once its operation is computed (`settle_previous`) and all
  the commands of a value played have run, compared at each value typed. A name given in the creation's own step (the naming dialog) follows it
  (`follow_previous`); one given by the toast's button is a step of its own, which lets it go.
- **Built for** Move (another distance, along the same direction) and Rotate (another angle, in
  the sense the cursor turned): both keep a `MotionStep` (`Made`, `kit/carried.rs`); copied, `5x` and `/5` make it an array
  ([Copies and arrays](#copies-and-arrays)).
- **And the drawing tools**: Cuboid (alone, its height; two values, its base, the height kept;
  three, both), Cylinder and Regular prism (its height; the base's length as measured, and
  height), Prism (its height, the outline as drawn). Each keeps its last step as it ended
  (`shapes.rs`, `shapes/round.rs`, `Made`) and plays the
  value through its own steps again (`Replays`), its `Apply` turned into the `Replace`
  (`keep_made`, `made_again`); the values unsigned, the sides going the way they were drawn. Made again, the
  part is offered the quick tools' card again, its name not asked again: the name it was given
  is given to the part made again, in its step (`name_again`).
- **And Stretch**: another measure (overall or offset, as at its stretch step) does it again
  from where it started, its cutters as they were then, refused as it would be then; its grip
  carries the turning arc. The tools' kit holds what they share (`kit/again.rs`: `Made`,
  `keep_made`, `made_again`, `Replays`).
- **And Profile**: after a gesture on a grip, another value redoes it from the profile as it
  was — a corner's or side's distance along the move made (a corner's point too), a side's
  bulge (sagitta or `r` radius), a fillet's or a circle's radius, also after a double-click
  taking the last one. A corner inserted by a double-click and Delete, typing nothing, leave no
  previous tool; a grip dropped where it was makes no step.
- **And Measure, the section plane**: another offset or length lays the guide again from the
  same curve or point, on the side or along the direction the cursor gave then (a line through
  two points clicked, taking none, leaves no previous tool); another depth places the section
  plane again from the same face.
- **And Slice, Trim**: Slice takes again any value of its plane step (a distance, `5x`, `/5`,
  spacings: one plane becomes planes spread, and back), Trim another distance on the same
  side, both from the parts and reference they cut (`CutPlane::kept`, the selection let go
  once they cut); the turning arc on their plane.
- **Not** « Arrondir », « Chanfreiner », « Effiler », « Panneauter »: there a value typed at
  rest sets the next operation's size (their option), right after Enter too.
- **And the copy tools**: « Copier en ligne », « Copier en grille », « Répartir » take again
  what their placing step takes — a distance (the grid: two), a count `5x` or `/5`, Distribute's
  spacings — from the same parts, axes, direction and measure (`kit/copying.rs`, `Copying::done`);
  the next copies keep the count typed. A part clicked then is the next tool's, as after any
  previous tool.
- **Its own commands do not let it go**: while what a value typed does runs (the parts made
  again selected as they land, then let go; the active tool aiming meanwhile), the previous
  tool is kept aside; what it leaves is noted after them.

Decision record: [The previous tool](../decisions/0090-the-previous-tool-takes-what-is-typed-after.md)

## Navigation

SketchUp's navigation: middle button = orbit around the point aimed at, Shift+middle = pan,
⌥+middle (Ctrl+middle off macOS) = free orbit, wheel = zoom towards the cursor, middle
double-click = recentre; trackpad: two fingers = orbit, Shift+two fingers = pan, ⌥ (Alt)+two
fingers = free orbit, Ctrl or ⌘+two fingers or pinch = zoom. This is the default **navigation style**: the mouse's and
the trackpad's gestures can take another program's habits ([Navigation styles](../ui/navigation-styles.md)).
Perspective projection by default, switch to parallel, standard views (top, front, right,
back, left, iso) and zoom extents.

- **The orbit** turns about the Z of the last standard view's frame (below), which stays
  vertical on screen, with **no bound at the poles**: past the zenith or the nadir the view is
  upside down (SketchUp). Upside down, a horizontal drag turns the other way, so the model
  keeps following the hand; the way is fixed when the gesture begins (`Editor::upside_down`):
  no jump as the pole is crossed, the turn looking reversed till the next gesture (Shapr3D's
  habit).
- **The free orbit** (SketchUp's orbit with its « gravity » suspended) turns the camera about
  its own up and right, about the same pivot: the view rolls (`Camera::free_orbit`). The key
  pressed or released during a gesture switches between the two.
- **Gravity**: the camera keeps the roll a free orbit left (`Camera::roll`, kept in
  `view.json`); the orbit brings it back to 0 by as much as it turns, a standard view at once.
  An orientation reached by a free orbit is written as yaw, pitch and roll of the two ways, past
  the pole or not, the one with the smaller roll (`Camera::set_orientation`): the orbit levels
  it the short way.

Decision record: [The orbit has no bound at the poles; a free orbit rolls the view](../decisions/0086-free-orbit-and-gravity.md)

## Standard views in the active frame

Standard views are taken in the active frame: the open part's axes, else the entered
context's, as the axes drawn ([Data model](../model/data-model.md); `Editor::axes_transform`,
made orthonormal, its scale dropped). The frame's Z is up on screen; a mirrored frame is seen
as it is drawn (the top view of a left-handed part has its red axis to the left). The camera
keeps **the frame of its last standard view** (`Camera::frame`; yaw, pitch and roll are measured in
it): **the orbit keeps that frame's Z up** (levelling a roll left by a free orbit), the part closed as well, until the next standard
view (Cmd+1…6 at the model's level brings world Z back). In a mirrored frame the orbit turns
its yaw the other way, so the model turns the same way on screen. The framing is unchanged
(the scene's bounds).

**Why:** levelling on world Z at the first orbit rolls the view at once, however small the
drag.

## Selection

- A click selects the top-level entity of the active context, Shift+click adds/removes,
  double-click on a group/component enters it, a click off the grey box of the one being
  edited (void or another entity) leaves it, one level per click; inside the box, a click in
  the void only clears the selection.
- **Esc** goes back one step of the active tool; at its first step, it does nothing more for a
  tool other than Select (the tool stays: only Space — the `tool.select` command — goes back
  to Select), and clears the selection with Select. Tools that pick first let the selection go
  instead ([Select first](selection.md#select-first)).
- **Rectangle**: dragging draws a selection rectangle: left to right (solid line, "window"),
  it takes the entities it fully contains; right to left (dashed, "crossing"), those it
  touches; Shift adds/removes. The test is done on screen, on the projected vertices and
  triangles of the display meshes.
- **Outside the active context**, the model is faded — or hidden, with the document setting
  `display.hide_rest_of_model` (command `view.hide_rest_of_model`, « Masquer le reste du
  modèle », off by default): while a module is entered or a part open, what lies outside it
  (its parts, its guides, the open part's other occurrences and their `Related` marks) is
  neither drawn, picked nor inferred on, and zoom extents frames the context alone. Inside the
  open part, outside a composition or a body open in it, the rest of the part is faded too
  (around a composition, its bodies as pale ghosts, inferred on) — or
  hidden, with `display.hide_rest_of_part` (« Masquer le reste de la pièce »,
  [Edit levels](../model/bodies.md#edit-levels)).
- The selection scope « Parts » (parts at any depth) and the tools' picking phase:
  [Select first, and a selection scope](selection.md).

## Hiding

After SketchUp's `hidden`: an occurrence carries `hidden` (saved,
`Operation::SetHidden { context, entities, hidden }`, undoable; « Masquer » / « Afficher »),
toggled by the eye at the right end of each navigator row. One flag per occurrence, not per
component: a leg of four is hidden alone; an occurrence inside a module is hidden in every
occurrence of the module (its definition is shared).

- A hidden occurrence, and everything under it, is neither drawn, picked (click or
  rectangle), inferred on, framed by zoom extents nor taken by select all, nor counted in the
  [parts list](../ui/parts-list.md); its guides go with it; the navigator greys its row and those below, and hovering them there marks nothing.
  Hiding it takes it out of the selection, with what is selected under it at any depth
  (« Parts »); the navigator still selects it (its selection mark then shows where it is).
- **What is being edited shows**: the occurrences hidden along the active path (the
  modules entered, the part open) count as shown, what is hidden below them stays hidden
  (`PlacedPart::hidden_at`, the deepest hidden occurrence of the path, compared with the
  active path at each `DisplayScene::sync`).
- The document setting `display.show_hidden` (command `view.show_hidden`, « Voir les éléments
  masqués », off) draws them faded and see-through (ghosts, `ViewPlacement::ghost`), their marks
  too — hovered, selected —, and lets them be picked, inferred on and framed;
  `view.show_all` (`Operation::ShowAll`, « Tout afficher », enabled while something is hidden)
  shows every occurrence again.
- Exploding a hidden module leaves its content hidden; copies keep the flag; a STEP import
  comes in shown, a SketchUp one as the file hides it ([SketchUp import](../io/skp-import.md)).

## Object menu

A right click on an object in the view (a long press lifted where it came down, under a finger:
[Touch screens](../ui/touch.md#gestures-in-the-view)) opens its menu, with any tool at rest — none
while a tool has started something (`Tool::busy`), nor while the kernel is at work. It names what
a click of Select would take there (`MenuTarget`: an occurrence of the active context, a part at
any depth under « Parts », a body of the open part); on nothing, none opens. Its frame is the
kit's `drop_up`, its top left corner on the cursor ([Application interface](../ui/interface.md#widgets)).

- **The navigator's rule**: opening it changes nothing; the object is drawn hovered while it is
  open. Its commands act on the selection when the object is in it, else on the object alone,
  chosen first as a click would.
- **Its entries** (`object_menu::entries`, `Place::View`): « Masquer » while one of those it acts
  on shows, « Afficher » while one is hidden (both on a mix; occurrences only: a body has no
  hidden flag); a generator's or a node's ways in (« Modifier le tranchage », « Éditer la pièce
  source », « Modifier l'arrondi », « Éditer le corps »:
  [Generators](../model/generators.md#in-the-editor)), and « Retirer le tranchage »
  ([Taking one away](../model/generators.md#taking-one-away)) or « Retirer l'arrondi »
  ([Body nodes](../model/bodies.md#body-nodes)); « Détacher » on what a generator made; « Sortir de… » (never on a generated
  body) and the links' entries; « Grouper » from two things; « Aplatir »
  on a part with a tree or a composition, « Dégrouper » on a module or a composition (not a node:
  « Retirer … » is its own); « Effacer ». Separators only between groups that have entries.
- **The navigator row's menu is the same** (`Place::Navigator`), with « Zoom sélection » first
  and « Renommer » after the hiding: what the view leaves to the row (the row's field opens in
  place, which the view has not); « Effacer la branche » on a body holding others.
- Hiding several is one operation (`Editor::set_hidden_all`: one `SetHidden` per module, in a
  `Batch`), one undo step.
- A click elsewhere, Esc or an entry chosen closes it.

**Why** the navigator's rule rather than SketchUp's (which selects on the right click): the same
gesture in the tree and in the view, and a menu opened to look changes nothing.

## Eraser

« Effacer », E, after SketchUp's. It takes what a click of Select takes — a guide near the
cursor, else a machining of the open part while they are shown, else the active context's
occurrence under it — and nothing outside the context; under the « Parts » scope, a guide
near the cursor at any depth under the context, else the part under it
([Selection](selection.md#selection-scope)).

- A click erases at once; a drag gathers everything it passes over (sampled every 4 px between
  two cursor positions, so a quick stroke misses nothing) and erases it on release, in one
  operation (one undo step); Esc drops the drag. With Shift held on release, the occurrences
  taken are hidden instead (`SetHidden`), guides and machinings left — or shown again when the
  first taken is hidden (seen with the hidden shown): the first sets the way for the whole
  stroke. While Shift is held over hidden ones, they are drawn whole, as they will be
  (`Preview::erasing_shows`), not as the ghost of what goes.
- The selection is let go when the tool starts (activating it erases nothing, unlike
  SketchUp).
- What would go is drawn as a ghost (`Preview::erasing`): translucent faces as an open part's
  blank, and translucent edges and silhouettes too (`ViewPlacement::faint_edges`, drawn by
  `render` after the ghosts' faces, at the style's `ghost_edge_opacity`; the blank keeps its
  edges opaque), in batches of its own, its selection marks dropped; erased guides are drawn
  faded.
- The command `edit.erase` (Delete, the Edit menu) erases the selection; both build the same
  operation (`Cx::erase`).

## Drag as click, move, click

After OpenCutList's SmartDraw (`smart_draw_tool.rb`): in Cuboid, Cylinder, Prism and Turn,
pressing at the first step and dragging places the first point where the button went down,
the preview follows the cursor, and releasing is the second click (the base's corner, the
radius, the next corner, the axis's end).

- Released less than 20 px from where it went down, it is only the first click (a still press
  longer than egui's click time too); a press that took nothing (the tool still at its first
  step) makes the release take nothing either. At a later step, a drag is a click where the
  button is released — but in Prism and Turn, from the last corner, where it draws a tangent
  arc ([Prism](prism.md)). Esc during the drag, or another tool, drops the release.
- The same for the tools with points to place: Move (SketchUp's drag-move: from the press to
  the release), Rotate (centre, then reference), Measure, Section (face, then depth), the
  booleans (target, then tool); Paint painting faces, and « Prélever », take the release as
  their click (Paint painting occurrences draws a rectangle); Copy along a line or a
  grid and Distribute keep their selection rectangle while picking, then take a drag as clicks
  (Distribute: start at the press, end at the release; the copies: placed at the release).
  Select, Eraser, Stretch and Profile keep their own drags.
- The editor does the translation (`DragStart` → hover + click at the press point, `Drag` →
  hover, `DragEnd` → hover + click), for a tool whose `Tool::drag_clicks` asks for it
  (`DragClicks::PressAndRelease` / `Release` / `No`); the tools only see hovers and clicks.
- One difference with OCL: the first point is placed on the press (egui's drag start), OCL
  waits for the release or the 20 px; the result is the same.

## Booleans

A two-click tool (target, then tool), which designates solids of any context: this is how the
rule of [The kernel](../model/kernel.md) is expressed.

## Typed dimensions

The VCB, taken from OpenCutList (`UserTextHelper` + `LengthExpressionUtils`): during a tool,
typing a value sets the dimension. One can type:

- expressions: `600-2*19`, `2m*(2+3)`, `min(@; 300)`, `floor(@ - 5; 12; 15; 20)`;
- `@`, the gesture's current value: `@/2`, `@+19`;
- lists separated by `;` (empty slot = current value: `;400`); `=` repeats a value (`600=`
  = `600;600`);
- a shape's height right with the first input, optional: `600;400;19`, `50==` (a cube),
  `radius;height` for the cylinder; the shape is then done;
- points: `[x;y;z]` in the context's axes, `<dx;dy;dz>` from the start point (Move).

A bare number is in the document's unit: the computation is done in it, so `@*3` and `@-2`
both read. Units are checked strictly (`2m*3m` and `@/@` are refused). A typed length keeps
the direction of the gesture, shown unsigned — but in a box of signed values (`Vcb::signed`:
Taper's inset, whose sign is the slope's way), shown and typed as it reads, `@` the current
value sign included; a typed angle (Rotate) the sense the cursor turned from the
reference, followed past a half turn (200°, not -160°), shown unsigned, a negative angle the
other way, counter-clockwise about the axis before the cursor turned. `;` always separates a list; `,` does too on a system whose list
separator it is (decimal `.`: `10,5` is two values), otherwise `,` and `.` are both decimal
points. A list only splits outside parentheses and brackets.

### Typed lists

**Every list typed goes through one helper**, `measure::list`, as OCL's `_split_user_text`:
lengths, a point's coordinates, the copies' counts (`5x=` is `5x;5x`), Distribute's spacings
(`10==;20`), and the bubbles showing what is typed. It splits, trims, unfolds `=` (a lone `=`
is no repeat, refused), and says of each value which item typed it and whether it is a
repeat. Values beyond those a field takes are left out, typed or repeated (`600===` for two
values is `600;600`, `1;2;3` too), never an error. Lists written back (the box's current
values) are joined by the system's list separator (`measure::join`). A new field taking a list
reads it with `measure::list`.

The evaluator lives in `model` (`expr`, `measure`), to serve the fields too (Position in the
entity info). Each tool declares what it takes (`Tool::vcb`: lengths, angle, number of copies,
whether a point is accepted) with its current values; the editor reads the input and passes it
a `ToolInput::Value`, or shows the error.

### Typed into the preview's lengths

While a value is typed, the length bubbles show it, not only the box. A `PreviewLabel` says
which value of `Tool::vcb` it measures (`slot`); `vcb::typed` gives each value the item typed
for it — a `;` moves on to the next bubble (the rectangle's red, then green side) — with what
it reads as when that says more (`2*@ = 100 mm`, but `600`, not `600 = 600 mm`), greyed after
the text typed so the two are told apart. An item that does not read yet shows as typed. A
value repeated by `=` shows `= <result>`, greyed. The bubble being typed into is framed 2 px
with a fixed caret, right after the text typed (before the result). Nothing typed yet, the
bubble of the first value is framed 2 px, without a caret (`PreviewLabel::waits`, set by the
editor): where typing goes is seen before it starts, among several bubbles (a rectangle's
sides). Already typed bubbles keep their text and the others keep the cursor's measure. The preview's geometry still follows the
cursor: Enter applies the text. A value with no bubble on screen (the height typed with the
base, a count `5x`, a point `[x;y;z]`) shows only in the box. A bubble too short to write (a
move not started) shows only while it is typed (`hidden`). Every drawing tool ties its
bubbles: shapes (with the prism's bulge and tangent radius), Move, Rotate, Stretch, the tape,
and the Profile tool, whose grips have bubbles for this (way moved, bulge, fillet, radius,
thickness).

## Copies and arrays

SketchUp's, in Move and Rotate: a short tap of the copy modifier (Option on macOS, Ctrl
elsewhere), alone, toggles copying, before or during the gesture; the cursor carries a "+" and
copying drops once done. Right after a copy, typing `5x` (or `x5`, `*5`) makes it an array of 5 with
the same step, `/5` spreads 5 copies over the same way; one can retype to correct, a count or
another distance or angle ([The previous tool](#the-previous-tool)). The array
is an operation (`Operation::Array`: `count` copies, the k-th transformed k times by `step`),
which replaces the copy in the history (`Command::Replace`): a single undo step. Translation
as well as rotation (circular array).
