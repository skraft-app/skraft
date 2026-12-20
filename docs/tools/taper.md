---
status: built
code: [crates/tools/src/tools/taper.rs, crates/model/src/ops/nodes.rs, crates/kernel/src/node.rs, crates/kernel/src/names.rs]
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

- **The fixed face**: a flat face (`not_flat` otherwise) of one body, picked on the meshes
  shown (`TaperTool::face_at`, a ray against the triangles); in an open part, a body's own, as
  the rounds pick edges. A linked body's faces are refused, naming its source. Its plane is the
  neutral plane; **the pull** goes from it into the body (its outward normal reversed), drawn as
  a thin arrow from its middle, 60 points long on screen, dashed where the solid hides it, in
  its colour.
- **The faces**: of the same body, square to the fixed face (their triangles within
  `SQUARE` of it); a face inclined already — a cone's side — is refused (`not_square`): the
  angles do not add. **A click** takes a face or lets it go; a click on the fixed face lets it
  go with its faces, back to the first step.
- **A double click** takes every face that **borders** the fixed face (`TaperTool::all_round`: a
  side of its outline along the fixed face's, an edge between them) — not a face merely
  reaching its plane, an island's at the same height. On the fixed face at its first pick (or
  picked again), it takes the face and all round it at once.
- **The angle** is typed in the measurements box at any time, or in the option bar: a saved
  option (`angle`), 3° at first; positive, the faces close in going away from the fixed face,
  negative they flare. 0 and 89° or more are refused before the kernel.
- **Enter** or ✓ applies it; Esc lets the faces go, then the fixed face.

Each face goes to the kernel as **a point inside it** (the centre of its triangle nearest the
point picked), in the part's axes, the fixed face's first. On a curved face that centre lies
inside the surface, by the display mesh's chord tolerance at most (a 1000th of the solid): the
kernel takes the nearest face within twice that, 0.5 mm at least (`pick_reach`,
`crates/kernel/src/node.rs`).

**The colours**: the fixed face filled in magenta at 40 %, outlined bold, its pull in
magenta too; the faces in blue at 20 %, outlined thin; the face under the cursor lit fainter,
in magenta while it is the fixed face to pick. **Why** magenta (decided 2026-12-09): the fixed
face apart from the faces at a glance, where one blue made them alike; not orange, which read
as a negative body's.

## What it makes

`Operation::Taper { target, occurrences, angle, pull, picks, scope }`, the bodies wrapped as a
round's (the body the faces are of, in an open part; else the part's root content). The
kernel names the faces the picks fall in (in the node's children: `FaceTag`, the fixed one
apart; a face to lean by all its names, a cylinder's side by both its half circles), builds the taper (SolidCore's `solidcore_ops::draft`, `crates/kernel/src/node.rs`), and the node
keeps the names: `TaperOp { angle, fixed, pull, faces }`.

Refusals (`NodeRefusal`), the operation failing, never adjusted:
- `NotFlat`: the fixed face is not a plane; `Inclined`: a face is not upright to it (a plane
  square to the pull, or a cylinder along it), a cone's side among them; `NoFace`: nothing to
  lean;
- `TooSteep { angle }`: the faces would meet — at once, after one taper (« angle trop grand :
  les faces se rejoindraient »), unless the kernel says how far it goes. **The steepest that
  builds** is sought apart (`Task::Steepest`, `Document::steepest_job`), by halving the angle
  (ten tapers, floored to a tenth), and said when found: « angle trop grand : 36,8° au plus »
  in the status bar for the preview, in the place of the failure's toast for an operation
  (`Notice::replaces`). A new change cancels it. **Why** apart (decided 2026-12-08): the halving
  cost ten times a taper, waited for before saying anything;
- `LostFaces`: names no longer matching a face (an edit below it).

## The preview

As a round's: each change (a face, the angle) asks the kernel for the node alone
(`Document::blend_job`), its result drawn in the body's stead, a refusal said in the status
bar; refused, it is not validated (✓ dimmed, Enter refused), the faces kept, and an angle too
steep shows its field in the error colour ([Rounds and chamfers](rounds.md#the-preview)).

## Editing a node

As a round's ([Editing a node](rounds.md#editing-a-node)): its angle in the entity info
(`Operation::SetTaper`, `pull: None` keeping its own), « Modifier » or the node's menu
starting its tool on it, its fixed face and faces loaded by name on its **children's result**
and picked there again; Enter applies `SetTaper` with the picks and the pull, then closes the
node. **Its faces all let go** (its fixed face kept or let go with them), Enter, or a click on
nothing off its box, undoes the node (`Operation::DissolveNode`), every copy of it, in one undo
step, as a round whose last edge is let go. The navigator shows its angle after its name (« Effilement#1 6° »).

Not yet: a free neutral plane (a plane not of the body's faces); a taper of a body with
others' cutters in it reads that body's faces only (a groove made by another body is not in
them).
