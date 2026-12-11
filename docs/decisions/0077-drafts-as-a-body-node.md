# A draft is an action tool making a body node

> Renamed since: the tool is « Effiler » (Taper), its node « Effilement », `NodeOp::Taper`
> ([Tapers](../tools/taper.md)); the decision below stands, under its former name.

- Status: accepted (2026-12-08; built)
- Design: [Tapers](../tools/taper.md)
- Extends [0042](0042-body-nodes-operators.md) (a second kind of node after the blend)

## Context

A tapered extrusion — a mould's sides, a part to release, a top thinning towards its base — was
asked for (2026-12-08). SolidCore drafts faces of a solid (`solidcore_ops::draft`: faces leaning
about a neutral plane, along a pull, by an angle). Where it goes in Skraft was the question.

## Decision

1. **An action tool, « Dépouiller »**, in « Remodeler » after « Chanfreiner », not a draft
   option of « Cuboïde », « Cylindre » and « Prisme ». It works on any body — a primitive, an
   import, the result of booleans — its faces chosen one by one; no primitive changes.
2. **A body node**, as a round is: `NodeOp::Draft(DraftOp { angle, fixed, pull, faces })` over
   its children's result, its faces named by their tags (`FaceTag`) and found again by name
   when its children change. The tree stays the history.
3. **A fixed face gives the neutral plane**: a flat face, which keeps its outline; the pull
   goes from it into the body. A free neutral plane is put off.
4. **A face already inclined is refused** (a cone's side, a face not square to the fixed one):
   the angles do not add.
5. **Too large an angle is refused**, with the steepest that builds (found by halving), as a
   round's size: never reduced.
6. **A hidden fixed face is reached by orbiting the view**: no key for the face opposite.
7. **3° by default**, the tool's saved option.

## Alternatives

- **A draft angle on the drawing tools** (« Cuboïde », « Cylindre », « Prisme »): one gesture for
  the common case, but only for those shapes, at their drawing only, and each tool grows an
  option. Rejected for its narrowness: a draft is asked of finished parts too.
- **Several angles, one per face**: the record allows it, the interaction did not ask for it;
  one node per angle does it.
- **A face already inclined leaned more**: refused, as the result would no longer be read as
  « this angle off that face ».

## Consequences

- `NodeOp` is no longer a one-kind enum: what is blend-specific asks `NodeOp::blend()`, what is
  draft-specific `NodeOp::draft()`; a node's names (`tags_mut`) are its edges' faces or its
  fixed face and faces.
- Its editing is a node's: its angle in the entity info, « Modifier » and the node's menu start
  its tool on it, its faces picked again on its children's result.
- The double click on a node opens its menu (edit the operation, or the body), for rounds and
  chamfers too: the node's own parts no longer have to be hit.
