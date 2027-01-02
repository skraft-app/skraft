---
status: built
code: [crates/tools/src/tools/kit/pick.rs, crates/tools/src/tools/kit/marquee.rs, crates/tools/src/tools/kit/sweep.rs, crates/tools/src/tools/kit/taken.rs, crates/tools/src/tools/kit/total.rs, crates/tools/src/tools/kit/protractor.rs, crates/tools/src/tools/kit/guides.rs, crates/tools/src/tools/kit/parts_picked.rs, crates/tools/src/tools/kit/handle.rs, crates/tools/src/tools/kit/copying.rs, crates/tools/src/tools/kit/box_grips.rs, crates/tools/src/tools/kit/carried.rs, crates/tools/src/tools/kit/again.rs, crates/tools/src/tools/kit/cut_plane.rs, crates/tools/src/tools/kit/generator.rs, crates/tools/src/tools/kit/scope.rs, crates/tools/src/tools/kit/face.rs, crates/tools/src/tools/kit/face_aim.rs, crates/tools/src/tools/kit/face_dots.rs, crates/tools/src/tools/kit/body_ghost.rs, crates/tools/src/tools/kit/node_tool.rs, crates/tools/src/tools/kit/profile_grips.rs, crates/tools/src/tools/mod.rs, crates/tools/src/draw.rs]
---

# The tools' kit

What the tools share, each piece written once, in its owner: a tool takes its picking, boxes,
planes, grips, snaps and texts from the modules below — in `crates/tools/src/tools/kit/`, but
the commands, inks and texts of `tools/mod.rs` and the drawer —, and what two tools do alike
moves there rather than being copied
([one logic, one owner](../decisions/0089-one-logic-one-owner.md)). Before writing a piece of a
tool, look here first; a variant a piece lacks (another key, a look, a step) is added to it, as
a parameter, never to an adapted copy. A piece found inside one tool and needed by another
moves to the kit, listed here.

*Why*: the tools are ported one after the other, many from OpenCutList; each port rewriting
its grips and snaps made copies that drifted — one fixed, not the other (the Profile's and the
Prism's fillet grips, until they were shared).

## Picking

- **`Picker`** (`pick.rs`): what a tool acts on, picked before it acts, as OpenCutList's
  `SmartSelectActionHandler` — the selection, else a click, Shift clicks, a rectangle
  ([Selection](selection.md#select-first)). Move, Rotate, the copy tools, the Stretch and the
  cut tools.
- **The rectangle and the toggles** (`marquee.rs`): what a rectangle dragged takes — the
  entities of the context (`marquee_hits`), at any depth its parts (`marquee_parts`) and guides
  (`marquee_guides`) —, and a selection toggled by a Shift click or rectangle (`toggled`,
  `toggled_paths`): Select's, the `Picker`'s, « Peindre »'s. A drag shorter than `MIN_MARQUEE` is a
  click.
- **A drag over things** (`sweep.rs`, `swept`): the points a quick stroke passes over, close enough to
  miss nothing. Erase and the measuring tools use it.
- **What a measuring tool takes** (`taken.rs`, `Taking`): faces or edges, taken by a click, Shift or a
  drag, and **the total it writes** (`total.rs`, `write_total`), at the center of what is measured
  ([Measure length, area and volume](measure-size.md)).
- **`PartsPicked`** (`parts_picked.rs`): a set of parts a two-step tool picks, each with the
  point it was taken at, where its step's badge goes — the solid tools' targets and tools,
  « Empreindre »'s ([Solid tools](solid-tools.md)).
- **`TakenPart` and the generator open** (`generator.rs`): the parts a generator tool takes,
  whole; the operation making a generator or changing the one open; `GeneratorEdit`, the
  editor's state while one is open — « Trancher », « Rogner », « Panneauter »
  ([Generators](../model/generators.md#in-the-editor)).

## Boxes, handles, copies

- **`handle.rs`**: OpenCutList's Smart Handle — what the copy tools copy, its box in the chosen
  axes (`occurrences_bounds`, `bodies_bounds`: the Stretch's, the quick tools' and the shapes'
  too), the measure and its least value typed (`minimums`, `at_least`), the mirror, boxes and
  axes drawn; `Target` and its `Memo`; the world's
  `reflection` across a plane and `rotation_about` a line (Rotate's, the copies' arrays).
- **`Copying`** (`copying.rs`): around the handle, what the copy tools share — picked and aimed
  at, the copies made (`done`, kept for a value typed after them), the mirror's key
  ([Copy arrays](copy-array.md)); the `Tool` methods they all answer alike (`copying_tool!`),
  their `Replays` (`copying_replays!`: each tool's `retype` plays the value, not its `input`),
  and those of the two placing their copies by a point aimed along the handle — « Copier en
  ligne », « Copier en grille » — (`handle_copy_tool!`).
  *Why `retype` and not `input`*: a count typed while placing sets the copies the preview
  shows, the step going on; typed after the copies, it makes them again at once, at the end
  kept — and the end and target would have to be put back in the handle aimed from the
  selection, which is let go by then. What both read alike is shared (`typed_end`,
  `operation`).
- **`BoxGrips`** (`box_grips.rs`): the box of what Move and Rotate take, its corners inferred on,
  Rotate's four grips on the face under the cursor
  ([Inferences](inferences.md#selection-box)).
- **The protractor** (`protractor.rs`): SketchUp's, drawn by Rotate and by the box's grips (Measure angle takes its radius and colour) —
  its radius fixed on screen, its 15° graduations (`SNAP_STEP`), its colour the axis's
  (`protractor_ink`).
- **The guides laid** (`guides.rs`): the plane a guide taken from an edge is drawn in
  (`offset_plane`) and the operation that adds it to what is open (`add_guide`) — the tape
  measure's and Measure angle's ([Tape measure](tape-measure.md), [Measure angle](measure-angle.md)).
- **Done again** (`again.rs`, `Made`, `keep_made`, `made_again`): a tool's operation done again
  with a value typed after it — its last step kept as it ended, the value played through the
  tool's own steps, its `Apply` turned into the `Replace` of what it applied, or its `Revert`
  when back where it started; the shapes, Stretch, Profile, Measure, Measure angle, the section plane, Slice,
  Trim and the copy tools, through `Replays` and `typed_again`: their step put back, the value
  played through their own `input`, or `Replays::play` when the value is to be read first (the
  shapes' signs, a base typed) or the step needs more to end; `Replays::replayed` adds to the
  operation kept what the step played from gives (Stretch's grip)
  ([The previous tool](interaction.md#the-previous-tool)).
- **`Carried`** (`carried.rs`): what Move and Rotate carry — taken from their picker, its parts
  and guides at any depth too; not inferred on while it moves unless copying; then moved, the
  selection kept, or copied, the selection let go ([Selection](selection.md)); what was done
  (`MotionStep`) kept by the tool in a `Made` for a value typed after it, done again by
  `done_again` through `keep_made` and `made_again` — not through `Replays`: the motion is the
  one done, not read again from the locks and the cursor, and a count is no step of the tool
  ([The previous tool](interaction.md#the-previous-tool)).

## Planes

- **`CutPlane`, `Reference` and the `CutTool` trait** (`cut_plane.rs`): what the tools cutting
  parts by a plane share, after OpenCutList's `SmartReshapeSliceActionHandler` — the reference
  plane, a plane at a distance, the arrows, the generator open read again, the rest state, and
  their drawings (`draw_planes`, `draw_points`, `draw_reference`; a preview's first steps,
  `preview_reference`), a cut committed or the tool started again (`committed`, `start_again`:
  in the generator open, pending and at rest; else applied, the tool afresh, keeping what it
  keeps, `fresh`), the parts cut kept with the step a value typed after it plays again
  (`CutPlane::kept`), and the `Tool` and `Replays` methods they answer alike (`cut_tool!`,
  `cut_replays!`). « Trancher » and
  « Rogner »; each keeps its steps past the plane, its texts and what it makes
  ([Slice](slice.md), [Trim](trim.md)).
- **Axes aimed at on a face** (`face_aim.rs`): the side near the cursor (`side_near`), the straight
  line anywhere in the face's plane (`line_along`), the axes they give (`axes_on`), and what Shift
  holds of it (`Hold`) — « Réorienter », « Exporter en DXF », « Exporter en SVG »
  ([Reorient](reorient.md), [Export Flat](export-flat.md)).

## Options

- **The axes** (`handle.rs`, `AXES`, `axes_option`, `axes_or`): « Axes », the model's, the
  context's or the entity's, for every tool working along axes — the copy tools, « Étirer »,
  « Retourner », the cut tools —, one option with its labels; each tool gives its tips (what it
  does along them) and its default (the copy tools and « Retourner » the context's, as OCL's;
  « Étirer » and the cut tools the occurrence's own, as OCL's stretch and slice).
- **The scope** (`scope.rs`, `SCOPE`, `ScopeTexts`): « Portée », this occurrence or every
  occurrence of its part — one option under one key for every tool that has it, each its
  default and texts ([Twins](../model/twins.md)). A tool that changes parts from outside as in
  one open (« Étirer », « Arrondir », « Chanfreiner », « Effiler ») takes `part_scope`: the open
  part's there, else its own; `part_scope_option` greys the option over a part placed once
  (`copies_scope_option`, « Peindre »'s too), and the other modifier then switches nothing.
  **Why** not hidden (decided 2026-12-30): the card changed its width at each part the cursor
  went over.

## Drawing tools

- **`Face`** (`face.rs`): a planar face read from the scene in the world (plane, centroid,
  corners, sides, disc; where it runs along a line, the way into it from a side) and the straight
  edge an inference is on.
- **`BodyGhost`** (`body_ghost.rs`): the body a drawing tool makes in an open part, drawn as the
  ghost it will show, in its sign's hue, meshed from the outline without the kernel
  ([Bodies](../model/bodies.md#the-interface-of-bodies)).
## Body nodes

- **`Modifier`** (`node_tool.rs`): what the interface knows each kind of node by, its tool and its
  menus' words ([Body nodes](../model/bodies.md#body-nodes)).
- **`node_tool.rs`**: what the tools making a body node share — « Arrondir », « Chanfreiner »,
  « Effiler » ([Rounds](rounds.md), [Tapers](taper.md)): what they pick on (`keeps`: a body of
  the open part, else a closed part's shape), the linked bodies they leave (`linked`), the node
  open they edit again (`open_node`, its operation read by the tool), their preview's result and
  refusal (`previewed`), and Enter applying then closing the node (`validated`, a node dissolved
  closed first; `entered`, Enter on the node open of a `NodeTool`, the tool reset).
- **`BlendPreview`** (`node_tool.rs`): a node tool's preview computed by the kernel, and what it
  is drawn instead of (`in_node`: the node open's first child). **`NodeTarget`**: where a new
  node goes from the first pick — a body of the open part, in the part's axes, or a closed
  part's shape, all its bodies, in its own. **`NodeEdit`**: the node open a tool edits again —
  its picks loaded when it opens or its children's result comes, let go when it closes, changed
  since or not (what Enter waits for, what going back undoes); a value typed (`typed`) is the
  node open's own, changed, else the tool's option, the next operation's.

## Face dots

In `face_dots.rs`, the dots « Panneauter » and « Effiler » take faces with
([Paneling](paneling.md), [Tapers](taper.md#picking-the-faces)), OpenCutList's: each tool says
where its dots are (a centre and its face's normal, in the world) and their colours.

- **`draw_dot`**: a disc lying in its face's plane, 25 px across where it is (`DOT`), over
  everything: a ring of its colour, a white one, a colour within (Paneling's hollow, white).
- **`back_to_front`**: the order to draw them in, the farthest from the eye first along the view
  — drawn over everything, a nearer dot covers a farther one, as the solids they lie on.
- **`dot_at`**: the dot under the cursor, where its ray crosses each dot's plane, a little wider
  than drawn (18 px); of dots overlapping there, the nearest the eye, the one drawn over.
- **`crossed`**: the dots a drag passed over between two moves (within 15 px of its segment on
  screen), which a press dragged over them takes in turn.

## Profile grips

In `profile_grips.rs`, the Profile tool's and the Prism's ([Prism and profiles](prism.md#fillet-grip)):

- **`lit_grip`**: a tool's grip, ringed in its colour; hovered, grown and filled with it, a
  half moon keeping its white. **`fillet_grip_drawn`**: a fillet's, a half moon when made
  smaller than asked (**`reduced`**).
- **`fillet_grip`**: where a corner's fillet grip is — its arc's middle, else
  `FILLET_INSET_PX` inside the corner at the corner's own depth.
- **`fillet_dragged`**: the radius a fillet grip dragged gives — none back on its corner, else
  through the cursor along the bisector, snapped to its stops (**`fillet_met`**,
  **`stop_marker`**, **`stop_tip`**, on the guides **`guide_marks`** brings onto the plane).
- **`sagitta_snapped`**: a side's bulge dragged, snapped straight or to the half circle within
  `SNAP_PX`.
- **`bend_way`**, **`bend_sagitta`**: a side's bend typed — the way it bulges (as now, a
  straight side's outwards, a negative value the other way), the sagitta a radius gives (the
  shorter arc), a radius under half the chord refused.
- **`asked`**: a fillet's radius measured, the one asked too when made smaller.

## Commands, inks, texts

In `tools/mod.rs`: **`refuse`**, **`warn`**, **`inform`** (a tool's message, by its weight);
**`copy_key`**, **`alt_key`**, **`list_separator`** (keys and lists as the platform writes
them); **`axis_ink`**, **`ink_along`**, **`guide_color`** (an axis's colour, a direction's,
an inference's), **`translucent`** (a colour seen through); **`PointShape`**, **`PointMarker`**, **`PreviewLabel`** (what a preview
draws). Everything drawn goes through the **`Drawer`** (`draw.rs`,
[Drawing helpers](../render/drawer.md)).
