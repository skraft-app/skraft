---
status: built
code: [crates/tools/src/tools/taper.rs, crates/tools/src/editor/taper.rs, crates/tools/src/tools/kit/face_dots.rs, crates/model/src/ops/nodes.rs, crates/kernel/src/node.rs, crates/kernel/src/names.rs]
---

# Tapers

« Effiler » (the ribbon's « Remodeler » group, after « Chanfreiner ») leans faces of a body by
an angle about the plane of a **fixed face**, which keeps its outline: a mould's sides, a part
to release, a top thinning towards its base. What it makes is a **body node**, as a round:
its children's result, then tapered ([Body nodes](../model/bodies.md#body-nodes)); why a tool
and a node: [0077](../decisions/0077-drafts-as-a-body-node.md). OpenCutList has no such tool:
the interaction is Skraft's, after the rounds' ([Rounds and chamfers](rounds.md)).

## Picking the faces

Two steps (the steps bar): the fixed face, then the faces to lean.

- **The fixed face**: a flat face (`not_flat` otherwise) of one body, clicked on the meshes
  shown (`TaperTool::face_at`, a ray against the triangles), shaded magenta under the cursor;
  in an open part, a body's own, as the rounds pick edges. A linked body's faces are refused,
  naming its source. Its plane is the neutral plane; **the pull** goes from it into the body
  (its outward normal reversed), drawn as a thin arrow from its middle, 60 points long on
  screen, dashed where the solid hides it, in its colour. **A double click** on it takes it and
  all round it at once.
- **The faces, by their dots** (Panneauter's, the kit's [face dots](kit.md#face-dots)): the
  fixed face picked, its body's source is drawn in **wireframe** over its preview (its edges,
  thin; the fixed face's outline bold magenta), and a **dot** lies on each face that may lean
  — of the same body, square to the fixed face (their triangles within `SQUARE` of it; a face
  inclined already, a cone's side, has none: the angles do not add) —, a curved face's at its
  point nearest its middle: grey, blue once taken, darker under the cursor, its face shaded
  faintly on the source; the fixed face's dot magenta. **A click** on a dot takes its face or
  lets it go; **a press dragged** over the dots takes them, or lets them go when the first was
  taken; **a double click** on a dot takes every face that **borders** the fixed face
  (`TaperTool::all_round`: a side of its outline along the fixed face's, an edge between them)
  — not a face merely reaching its plane, an island's at the same height. A click on the
  fixed face's dot lets it go with its faces, back to the first step (a double click there
  takes it again, all round it). **Why** dots (decided 2026-12-20): the faces blue on the
  source hid the preview, blue on the preview read as faces other than those clicked; the
  preview shaded and the source in wireframe both read, the dots telling what is taken.
- **Enter** or ✓ applies it; Esc lets the faces go, then the fixed face.

Each face goes to the kernel as **a point inside it** (the centre of its triangle nearest the
point picked), in the part's axes, the fixed face's first. On a curved face that centre lies
inside the surface, by the display mesh's chord tolerance at most (a 1000th of the solid): the
kernel takes the nearest face within twice that, 0.5 mm at least (`pick_reach`,
`crates/kernel/src/node.rs`).

**The colours**: magenta the fixed face (its outline, its dot, its pull), blue the faces taken.
**Why** magenta (decided 2026-12-09): the fixed face apart from the faces at a glance, where one
blue made them alike; not orange, which read as a negative body's.

## The measure

The slope is given by one of two measures, the option bar's « Mesure » (`slope`, saved; its
icons an angle and a distance):

- **« Retrait »** (`inset`, at first): how far the faces come in at their far end — at the
  height the faces reach farthest from the fixed face's plane (the kernel's `height`) —, 2 mm
  at first. The node keeps it: **stretched taller, its angle lessens**, the far end's inset
  kept; it stays buildable as long as the part's width does.
- **« Angle »** (`angle`): degrees, 3° at first, 0 and 89° or more refused before the kernel.
  The node keeps it: stretched taller, the inset grows, and may close the faces (refused:
  [Editing a node](#editing-a-node)).

Either is positive closing in going away from the fixed face, negative flaring; typed in the
measurements box at any time (an angle, or a length), or in the bar's field. **Shown signed,
typed as it reads**, on the grip, in the box and the bar (`Vcb::signed`): what is shown, typed
again, gives the same slope — not the gesture's direction the other tools' lengths keep
(docs/tools/interaction.md). **Why** (2026-12-20): a flaring inset shown « 100 » and typed again
turned the faces back in. **Switching the
measure gives the same slope in the other** (`inset = height · tan angle`, at the faces'
height, `TaperTool::reach`: the kernel's, `TaperLimit::height` given with the steepest, read on
the display mesh until then): the shape unchanged, its preview is kept, no job asked
(`Editor::update_blend_preview`, `shape_of`); the tool keeps the angle the shape's whichever is
kept. **Why** the inset at first (decided 2026-12-20): it follows a stretch, the part made longer
keeping its taper.

## The steepest

As soon as the faces are taken, the **steepest taper that builds** is sought apart
(`Task::Steepest`, `Document::steepest_job`, `Editor::update_taper_limit`), whatever the slope
typed — what it depends on is the faces and the way they lean (`limit_key`: the operation, its
slope no more than its sign) —, cancelled by a change of them. Its angle is the kernel's word
when it gives it (`DraftClosesWall`), else halved for (eleven tapers); then **the angle and the
inset are each the largest tenth that builds**, each tried a tenth up from what builds
(`steepest`, `crates/kernel/src/node.rs`): the inset its own, not the angle's rounded down twice
— the sides meeting in a ridge at half the width build, 30 mm exactly on a 60 mm wide part. It
shows after the field, « 36,8° max » or « 30 max », a click taking it
(`Editor::tool_option_limit`); past it, the preview is refused « trop pentu : 36,8° max, soit
29,9 mm de retrait ». **Why** sought at once (decided 2026-12-20): found only once refused, the
limit was a guess to make, and moved with the part's height, unknown.

## The slope grip

A **grip on the far end** of a face taken, the one under the cursor (the last hovered; the first
at first): the middle of that end on a flat face, on a curved face the point of it nearest the
cursor (`TaperTool::grip_frame`). It moves square to the face (`inward`), its offset there the
slope at that face's height. **Its measure is drawn always**: with the angle, the face's place
(dashed) and the face through the grip from the fixed face's plane, an arc between them and the
angle; with the inset, its value written on the grip's way, from the face's place to the grip,
past the grip when that is too short on screen for it (`Drawer::label_past`: never over the
grip, always written). Its way runs dashed to the steepest, marked across. **Why** on its way
(2026-12-20): a dimension beside it, with its extension lines, said the same thing with three
lines more.

- **Taken** by a press (dragged) or a click (moved, let go by the next click), as the Prism's
  grips. Held, the far end of a flat face is drawn dashed where it goes, at once, the preview
  following.
- **Snapped** to 0.5° or 1 mm; or **to what tells a place along its way**, as Stretch's grips
  (`Inference::tells_place_along`, docs/tools/inferences.md): a point of the scene, an edge
  or a line across the way, a face facing it — projected on the way, to a ten-thousandth
  (the points along an edge give one value, one preview); not on what is tapered (its source's
  edges lie at the grip's foot: nought), and a place at nought (a line across its foot, the red
  axis along a face's) is passed by, the cursor's taken. **Why** what is tapered left out
  (2026-12-20): left out only while its preview was drawn, the snap came and went with the
  kernel's jobs.
- **Stops at the steepest** once known, snapped to it near it on screen: the grip a half moon,
  its value « 36,8° max » (« −36,8° max » flaring).
- **Let go** by a click, the button released, or **a value typed** (the box or the bar), which
  takes its place; Esc puts back the slope before. The value is the option's (the next taper's)
  once let go, the node's on a node open.

## What it makes

`Operation::Taper { target, occurrences, angle, inset, pull, picks, scope }`, the bodies
wrapped as a round's (the body the faces are of, in an open part; else the part's root
content), its « Portée » a round's ([Rounds](rounds.md#picking-the-edges)). The kernel names the faces the picks fall in (in the node's children: `FaceTag`, the
fixed one apart; a face to lean by all its names, a cylinder's side by both its half circles),
builds the taper (SolidCore's `solidcore_ops::draft`, `crates/kernel/src/node.rs`) — with an
inset, at the angle it gives at the faces' height —, and the node keeps the names:
`TaperOp { angle, inset, fixed, pull, faces }`, `angle` the one last computed when the inset is
kept (the navigator's, the entity info's).

Refusals (`NodeRefusal`), the operation failing, never adjusted:
- `NotFlat`: the fixed face is not a plane; `Inclined`: a face is not upright to it (a plane
  square to the pull, or a cylinder along it), a cone's side among them; `NoFace`: nothing to
  lean;
- `TooSteep { angle, inset }`: the faces would meet — at once, after one taper (« angle trop
  grand : les faces se rejoindraient »), unless the kernel says how far it goes; an operation
  failing so has the steepest sought for its toast (`Notice::replaces`);
- `LostFaces`: names no longer matching a face (an edit below it).

## The preview

As a round's: each change (a face, the slope) asks the kernel for the node alone
(`Document::blend_job`), its result drawn in the body's stead, a refusal said in the status
bar; refused, it is not validated (✓ dimmed, Enter refused), the faces kept, and a slope too
steep shows its field in the error colour ([Rounds and chamfers](rounds.md#the-preview)). The
last preview stays drawn while the next is computed (no flash of the source between them).

## Editing a node

As a round's ([Editing a node](rounds.md#editing-a-node)): in the entity info its angle, or the
inset it keeps and the angle it gives (`Operation::SetTaper`, `pull: None` keeping its own, `inset`
none keeping the angle); « Modifier » or the node's menu starting its tool on it, its measure
its own, its fixed face and faces loaded by name on its **children's result** and picked there
again; Enter applies `SetTaper` with the picks and the pull, then closes the node. **Its faces
all let go** (its fixed face kept or let go with them), Enter, or a click on nothing off its box,
undoes the node (`Operation::DissolveNode`), every copy of it, in one undo step, as a round whose
last edge is let go. So does « Retirer l'effilement », in its object's menu
([Body nodes](../model/bodies.md#body-nodes)). The navigator shows its angle after its name
(« Effilement#1 6° »).

**Refused as too steep** (an angle kept, the part stretched taller): selected alone in the open
part, its steepest is sought (`Editor::refused_taper`, `Editor::node_limit`), said in its state
(« trop pentu : 20,5° max… ») and offered as a button, « Prendre 20,5° » (an inset kept: its
inset), applying `SetTaper` with it.

Not yet: a free neutral plane (a plane not of the body's faces); a taper of a body with
others' cutters in it reads that body's faces only (a groove made by another body is not in
them).
