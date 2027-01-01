---
status: built
code: [crates/tools/src/tools/blend.rs, crates/tools/src/editor/node_menu.rs, apps/skraft/src/workspaces/common/viewport/node_menu.rs, crates/tools/src/infer/edges.rs, crates/tools/src/editor/mod.rs, crates/model/src/ops/nodes.rs, crates/kernel/src/node.rs, crates/kernel/src/names.rs]
---

# Rounds and chamfers

« Arrondir » and « Chanfreiner » (the ribbon's « Remodeler » group) round or chamfer edges of a
body or of a part. What they make is a **body node** wrapping what the edges belong to: its
children's result, then rounded — the model's, [Body nodes](../model/bodies.md#body-nodes);
why: [0042](../decisions/0042-body-nodes-operators.md). OpenCutList has no such tool (nor
SketchUp): the interaction is Skraft's.

## Picking the edges

- **Under the cursor**: the edge of the shapes shown nearest the cursor, within the
  inferences' aperture and seen (nothing in front of it, not cut by the section), lit
  (`infer::edge_at`, on the display mesh's snap edges). In an open part, the edges of its
  bodies (each body's own, as its recipe is shown); else the edges of the parts' shapes. A
  linked body's are never taken (they follow its source, [Links](../model/bodies.md#links)):
  with no other edge there, the cursor `select-refused` and a tip naming its source.
  An edge whose faces are tangent (a round's border) is passed over, with or without Shift, as
  if it were not there (`SnapEdge::blendable`): it has nothing to round, and the sharp edge
  beside it is taken instead. **Why** nothing said over it: a rounded part is full of them.
  Of edges one under the other (a board's top and bottom ones, from straight above), the one
  nearest the eye.
- **A click** takes the edge with its **tangent chain**, or lets them go when all are taken
  (some only: the click completes them); the hover lights what it would take. All the edges are
  of one body or one part: once one is taken, only the edges of its body or part light and are
  taken (the others still hide what lies behind them); Esc lets them all go to pick on another.
- **One edge alone**: Shift held. The kernel builds a round that stops inside a chain. An option
  in the bar would say Shift twice, for a rare need.
- **Why** the chain by default (decided 2026-12-30): an outline is nearly always rounded whole,
  and a corner rounded in two operations comes out as in one (issue #81): the upright edge runs
  on into the mitre of the two rounds above it, which stayed sharp when the edge was taken alone.
- **The chain** (`infer::tangent_chain`) is walked when a click takes it, never again: an edge
  the part gains later does not join, and a node's edges picked again are those it has. It runs
  on at each end into the straightest edge, turning 2° at most, but not into an edge whose faces
  are tangent (nothing to round), nor from a convex edge into a concave one. The kernel says how
  an edge's faces meet (`SnapEdge::join`), and a sampled curve's own tangents at its ends, square
  to its faces' normals there: a chord of its samples leans several degrees off it.
  A round taken along another's mitre or arcs is named by the faces that one makes: that one
  taken away, the names are lost and the node is in error
  ([Editing a node](#editing-a-node)).
- **The size** (the radius, the distance) is typed in the measurements box at any time, or in
  the option bar: a saved option of each tool (`size`), 2 mm at first, the next round taking it
  again.
- **« Portée »** on a closed part placed more than once (`kit/scope.rs`, `part_scope_option`,
  saved per tool; tapers too): every occurrence, at first, the others marked (`Mark::Related`),
  or only the one picked, made a part of its own; the other modifier tapped switches it. The
  scope is not part of the preview: switched, nothing is computed again. In an open part, its
  scope ([Opening a part](../model/opening-a-part.md)). **Why:** without it, a round on a
  closed part changed every copy unsaid.
- **Enter** or ✓ applies it (the steps bar, as the solid tools'); Esc or ✗ lets every edge go.

Each edge goes to the kernel as **a point inside it** (its middle, half way round a whole
circle), in the part's axes (the open part's or group's, else the part's): a point at a
vertex between two edges names neither, and is refused. A point on a curved edge's polyline
lies off the curve: the kernel reaches as for a taper's faces ([Tapers](taper.md#picking-the-faces)).

## One profile

A round is circular (the rolling ball's, `Blend::Round`), a chamfer at equal distances
(`Blend::Chamfer`), their size the radius or the distance. **Why** no other (decided
2026-12-07): no router bit cuts a curvature-continuous round, and wood asks nothing of it; a
chamfer by two distances or by an angle had the user tell which face its first distance runs
along, a choice that did not convince.

## What it makes

`Operation::Blend { target, occurrences, blend, size, picks, scope }`:
- in an open part, the body the edges are of is wrapped (`occurrences` that one);
- on a closed part, all its bodies (its root's content).

The kernel names the edges the picks are nearest (in the node's children), applies the
round, and the node keeps their names. A size the kernel does not build is **refused, never
reduced**: the operation fails with the largest that builds (« trop grand : 1 mm au plus »).

**A round larger than the faces it lies on is kept**: SolidCore runs it past them and trims it
by the faces beyond (a board 18 mm thick, its top edge rounded 30: the front face gone, the
round's cylinder cut by the bottom), a valid shape — a router profile larger than the board.
« Trop grand » is the kernel's only: rounds that meet (both long edges of a lath).
**Why** not refused (decided 2026-11-20): the shape is what the size asks for; refusing it
would be guessing what the user meant.

## The preview

Each change (an edge, the size) asks the kernel for the node alone (`Document::blend_job`,
`Task::Node`, not the part computed again around it), the job before it dropped
(`Editor::update_blend_preview`). Its result is drawn in the body's or the part's stead (the
stretch's swaps, `Editor::blend_done`); a refusal of the preview is said in the status bar,
and the preview refused is **not validated** (`Editor::preview_refused`): ✓ dimmed, its tip
why; Enter refused in a toast, the tool keeping what it took, to change. Refused for its value
(a size too large, a taper too steep: `Editor::tool_value_refused`), the option's field is in
the error colour (`Field::bad`), why in its tip. **Enter while the preview is computed** (a
value typed, then ✓ clicked: the field applies it in the same frame) waits for it
(`Editor::enter_waits`), taken or refused as it comes; another tool chosen meanwhile gives it
at once, the operation applied or failing as before. Applied, the preview is held until the
kernel gives the part its new shape (`Editor::held`, as a stretch's). **A value changed** on
the same part or body keeps the last preview drawn until the next comes
(`Editor::drop_blend_shown` only when what is previewed changes, or the next is refused):
**why** (decided 2026-12-20), the source drawn between two previews flashed at each step of a
grip dragged.

## Editing a node

- **Its size** in the entity info (« Rayon » / « Distance »), under its name, with
  what every copy shares, the node's settings there for any node: `Operation::SetBlend`, every copy
  of the node changed; a size refused is not applied. The navigator shows it after the node's
  name (« Arrondi#1 r 5 »).
- **Its menu**: Select's double click on a node (a round, a chamfer, a taper) opens a menu at
  the cursor (the kit's `drop_up`, « Choix possibles »): « Modifier l'arrondi » (« le
  chanfrein », « l'effilement »), its tool on it, or « Éditer le corps <Arrondi#1> », the node
  opened to reach its children — its name written as the navigator writes it. A click
  elsewhere or Esc closes it (`Editor::node_menu`, `Command::NodeMenu`). **Why** a menu
  (decided 2026-12-08): the double click opened the node only; a double click on the node's
  own edges or faces to start its tool was tried, hard to find and to hit (a taper's faces
  cover nearly all the body), and it hid the children's.
- **Taken away** by « Retirer l'arrondi » (« le chanfrein »), in its object's menu, as any
  modifier ([Body nodes](../model/bodies.md#body-nodes)).
- **Its edges**: the entity info's « Modifier » (at the right of its head) or the menu's
  first row opens the node and starts its tool (`Editor::edit_blend`). In a node opened, the tool picks the node's edges again rather than
  wrapping a body: its children are shown as they are (the node not applied, as any group
  opened), its edges picked already. Edges are read and picked on the **children's
  result** (`Document::node_raw`, `DisplayScene::node_raw`, `names::edges_named`), not on the
  children shown: an edge between two of them lies on neither. That result is the node's
  cache, or, when it does not hold (a file just read, it is not saved), computed in the
  background when the node is opened, its edges picked once it comes (`Editor::update_node_raw`).
  Enter applies `SetBlend` with the picks, the node's edges named again — with the node's own
  size (shown in the bar and the measurements box, following the entity info's; typed
  there, it changes the node's, not the tool's saved one) — then closes the node, nothing
  selected, the selection tool back. Esc or ✗ gives the changes up and leaves the node; ✓ and ✗ are
  there from the start ([Editing what was made](interaction.md#editing-what-was-made)).
  **A click on nothing off the grey box** validates as Enter does, then leaves
  the node, Select on — unchanged or refused (said), it leaves all the same
  (`Command::LeaveNode`, as Select's click off: [Opening a part](../model/opening-a-part.md)). **Its last edge let go**, Enter undoes the node (`Operation::DissolveNode`):
  every copy of it in the part, at any level, gives way to its children, in one undo step. A
  copy that cannot be ungrouped (« Dégrouper »'s refusals) refuses it whole, the node left open.
  **Why:** the node's edges are shared by its copies, so all of them lose it together. Edges
  not known (the children's result to come, names no longer matching) never read as let go.
- **A node open, under another tool than its own** (the selection's, after « Éditer le
  corps »): its children are drawn as they are, nothing lit on them, and the status bar names
  it first (« Arrondi#1 ouvert », `Editor::open_node`). The navigator marks the node's row open, as a part's, the
  levels above it on the way only by their name in the accent's colour.
- **Its children**, by opening it as a composition: they are edited as in a composition, and the node
  applied again by its names. Opened, the part's shape is not drawn (it holds the node's
  result, which would show over its children raw): the bodies of the levels above it, but those
  on the way to it, are drawn faded instead, each where it is, as around any composition open
  ([Edit levels](../model/bodies.md#edit-levels)). A name that no longer matches an
  edge leaves the node in error (⚠ in the navigator, its tooltip and the entity info saying
  why, its children's result shown as it is). An edit changes only the bodies it is applied
  to: a cutter flush with a face stretched does not follow it, and when that takes the edge
  away the node says so. **Why:** the app makes no guess at what the user meant to change.

Not yet: a round nested inside a node opened (the tool there edits the node).
