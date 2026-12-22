---
status: built
code: [crates/tools/src/editor/mod.rs, crates/tools/src/editor/view.rs, crates/tools/src/scene.rs, crates/tools/src/tools/mod.rs, crates/tools/src/tools/kit/marquee.rs, crates/render/src/lib.rs, apps/skraft/src/workspaces/common/viewport.rs, crates/tools/src/editor/tags.rs, apps/skraft/src/workspaces/common/viewport/marks.rs]
---

# Opening a part: its axes and its machinings

A part is edited directly; it is **opened** to edit what it is made of — its bodies, blanks
and machinings ([Bodies](bodies.md)). This page says how a part is opened and closed, what is
shown and picked while it is open, and how the tools work in its axes. Opening a body (its
profile) and a composition of bodies, one level further down, is in [Edit levels](bodies.md#edit-levels)
and [Compositions](bodies.md#compositions).

## Opening and closing

- **Double-clicking a part's occurrence opens the part**, as double-clicking a module's
  enters it: the editor keeps the module context and adds the occurrence open in it
  (`Editor::open_part`). Esc (Select, nothing selected), a click off its grey box or a click in
  the navigator close it, nothing left selected (the navigator's click selects what it is on);
  an undo that removes it closes it. While it is open nothing else is selectable.
- **Esc works the same at every level**: it lets the selection go if there is one, else leaves
  the level open — the profile edited, a composition, the part, a module entered.
  **Why:** leaving a level selects nothing, as entering it does (`Editor::exit`,
  `Editor::leave_body`): it was where the editing was, not a thing picked, and the navigator's
  active path already says where it is.
- **The navigator marks it on the active path**, never as selected: its row, the compositions
  open in it and those on the way, the path's rail beside them
  ([Following the active path](../ui/interface.md#following-the-active-path)).
- **What surrounds it is faded**, as outside any context; the part's **other occurrences** are
  marked `Related`: whatever is changed reaches them, under the scope ([Copies and propagation](data-model.md#copies-and-propagation)). A **grey dashed
  box**, a few pixels off its blank, says the part is open, as for a module entered.

## The part's axes

- **The part's axes** replace the drawn axes, as a module's do when it is entered, and show
  even when the axes are hidden: its origin, through the occurrence's T (a mirrored occurrence
  shows its left-handed frame). In an open part, **tools draw and infer in these axes**
  ([A part's axes](data-model.md#a-parts-axes)):
  axis locks, inferred axes, the ground, typed points, the frame of a box drawn. The tools see
  two frames: the context's, which operations are expressed in, and the axes
  (`Cx::axes`, `Cx::axes_in_context` = the occurrence's T). **Drawing in an open part adds a
  body** to it (`Operation::AddBody { sign }`, a machining unless the drawing tool's « Solide » option says
  « Ajouter », [Bodies](bodies.md#the-interface-of-bodies)): the shape drawn, in the part's
  axes, cut (or joined) at once; the part stays open. While drawn, it shows as the ghost of
  the body it becomes ([The interface of bodies](bodies.md#the-interface-of-bodies)).

## What is shown: its bodies

- **The open part shows its bodies**, always ([Edit levels](bodies.md#edit-levels)): **the
  blanks as ghosts** (very light faces, sharp edges and silhouettes, drawn after the opaque
  pass, depth tested without writing) and **the machinings as ghosts too**, red and a little
  more opaque, the intersections (∩ bodies) likewise in a blue-green of their own, a linked
  machining with its edges and silhouettes dashed (`Look::LinkedTool`, `Batch::dashed_edges`:
  laid along the edge in model units, a power of two near ten half widths on screen; a
  silhouette's on screen); one that failed stays opaque, in its own colour
  ([The interface of bodies](bodies.md#the-interface-of-bodies)). The machinings are picked
  first. Once the part is closed, its shape alone is seen.
- **How**: the display scene meshes the recipe of the part shown — one mesh per body
  definition (a copied body shares its original's) — under keys apart from components' ids
  (`RecipeMeshes`); the view gives each placement a `Look` (shape, blank, tool, failed tool)
  and leaves out the open occurrence's shape; the renderer draws a **ghost batch**'s edges like
  any other, then, after everything opaque, its front faces blended at the theme's
  `ghost_opacity`, depth tested without writing depth (no cap in a section); the tools take two
  palette entries the viewport adds after the materials.

## Tags

A generated body and a linked one are both drawn dashed: neither is changed there. A **tag**
tells which (`Editor::body_tags`, `editor/tags.rs`; drawn by the kit's `tag` and `tag_line`): its
row's icon in the navigator, white on violet (generated) or green (linked), out of the part, a
line from it to a dot, as a drawing's callouts.

- **What it points at** is a point of the model: the middle of one of a generated body's
  edges; the middle of what a linked body takes from the part (its box within the blanks'), its
  source often standing far out of it. *Why*: a point sought on the outline seen jumped about
  at each small turn of the view.
- **Where it stands**: out of what the part shows, by the shortest of sixteen ways with room in
  the view's free part, farther when another tag is there; on the part when it fills the view.
  It keeps its point and its way while they are not much longer than the best, so that turning
  the view does not send it from side to side.
- **It is its body**: hovered, it grows and its body is marked, its row's tip shown; a click
  selects the body (Shift: added or taken out), a right click opens its menu. A drag and the
  wheel stay the view's.
- **Only with Select, nothing under way**: a tool's clicks and inferences keep the view to
  themselves. None on the combined result, nor for a body seen too small.

**Why** a tag and not coloured dashes (tried): green on a machining's red reads badly, and a
colour alone tells nothing to who does not see it; the icon does. Hatching the faces was left
out: it means cut material on a drawing, and hides what lies behind.

## The combined result

The document setting `display.show_result` (command `view.show_result`, « Voir le résultat
combiné », in the view bar's level group, [View bar](../ui/view-bar.md#the-levels-group); off by
default) draws, at the part's or a composition's level, **what its bodies make instead of its
bodies**, without leaving the level: drawing adds bodies to it, a click picks them, the tools
move and erase them as ever. **Why:** the ghosts are what picking a body needs, but they hide
the piece they make; the user wanted the piece seen while its bodies are being worked.

- **The result**: the part's shape at the part's level, in its material; a composition's own
  solid in a composition open (its definition's, `Part::shape` of the level as
  `Document::resolve_container` gives it), in its sign's hue — a composition of machinings
  shows its cutter, opaque. The scene meshes it under `RESULT_KEY` (most often a solid it
  meshed already) and the view places it where the level is; X-ray draws it see-through. Not
  around a body open (its profile edited): the profile alone, as before.
- **No body drawn over it**: neither the blanks' edges nor the machinings' ghosts, nor the
  profiled bodies' outlines. Some still are, while a tool shows them: a body stretched or
  about to be erased; and a machining that failed, opaque, its error in sight.
- **A body hovered or selected** shows over the result as a body hovered in the navigator
  ([Rendering and look](../render/look.md#a-body-hovered-in-the-navigator)): its faces
  see-through over everything (`ViewPlacement::over`), its edges in the hover's or the
  selection's ink, plain where seen, dashed where hidden, a profiled body's profile with them
  (as its part open draws it, in the same pen); its own marks are dropped. **Why:**
  marks drawn on the body's mesh lay on the result's faces and edges and fought them on the
  depth buffer (faces flickering, edges black and blue by turns); marking the result's faces
  that come from the body (their face names) was tried and dropped: it showed what the body
  made, not the body pointed at.
- **The body a drawing tool makes** shows over everything too: inside the material, its ghost
  would be hidden.
- **Picking and inferences** stay on the bodies (`recipe_places`), as without the result.
- **Inferences see what is drawn**: the bodies stand in for the open occurrence's shape
  (`DisplayScene::inferable`, `pick_inferable`), with their snaps — a tool's axis, the centre
  of its end, its edges out of the blank; around a composition open, the bodies of the levels
  above too ([Edit levels](bodies.md#edit-levels)). Each piece says what it is (`Piece`: shape,
  blank, tool of a machining, a body around, guide); a tool's filter sees it (`Owner`), so a move or a rotation
  leaves the bodies it moves out (`Cx::is_moving`). Picking for the other tools (paint,
  booleans, section, navigation) stays on the shapes.

## Editing the bodies

- **Bodies are edited there**: the selection is then the open part's bodies (a click on one,
  Select all), erased (Delete), moved (copy and array too) and turned; while dragging, the
  moved body is a ghost where it goes, not drawn where it was, and the part is computed again
  when the change is applied (asynchronous, [The kernel](kernel.md)). Move and Rotate say what
  they change through `Cx::moved` (`Moved`: occurrences of the context, or bodies of the open
  part, each in its frame), copies and arrays through `MotionStep`.
- **The scope** of every change to the open part (drawing, editing bodies) is a choice of
  the context card while it is open ([Context card](../ui/interface.md#context-card)): « Tous les exemplaires ×N » /
  « Celui-ci », **back to « all » at each opening**. **Why:** a change to one occurrence only
  makes it a separate part: better chosen each time. The `Related` marks follow it. Shown only
  for a part placed more than once (`Editor::open_part_copies`, hidden occurrences and copies
  of modules counted): for one alone both choices are the same (`Document::separate` copies
  nothing), the scope stays « all ».
- **The navigator lists every part's bodies** under its row ([Compositions](bodies.md#compositions)):
  hovering a row draws its body hovered, hovering a body in the view lights its row; a click
  opens the part and selects the body (Cmd, Ctrl elsewhere, adds or removes; Shift takes a range:
  [Selecting in a list](../ui/interface.md#selecting-in-a-list)). The entity info shows what is
  selected, a body too ([Bodies](bodies.md)).
- **A rectangle takes bodies** as it takes parts outside ([Selection](../tools/selection.md)):
  left to right those of the level open lying entirely inside it, right to left those it
  touches, whatever their sign; Shift toggles them. Only the level open's bodies shown, not
  those around a composition open nor those hidden with the rest of the part:
  `DisplayScene::open_bodies` is the one walk of them, the click's (`pick_body`) and the
  rectangle's (`marquee_hits`, so Select and every tool's picking phase take them).

## Tools taking whole parts

The tools whose steps take whole parts (`ToolKind::whole_parts`) are not offered in a part
open: the generators' (« Trancher », « Rogner », « Panneauter »,
[Generators](generators.md#in-the-editor)), the solid tools (« Unir », « Soustraire »,
« Intersecter », [Solid tools](../tools/solid-tools.md)) and « Empreindre »
([Links](bodies.md#links)). Their commands are greyed; one on when a part opens gives way to
Select (`Editor::enter`).

**Why:** in a part open the tools take its bodies, and nothing outside it is selectable; these
would take the open part's shape or the faded parts around it. Their own « Portée » would also
stand beside the part open's (the context card). Combining bodies is what their signs do
([Bodies](bodies.md)).
