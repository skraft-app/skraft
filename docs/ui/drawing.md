---
status: under way
code: [crates/model/src/drawing.rs, crates/model/src/drawing/ops.rs, crates/model/src/drawing/template.rs, crates/model/src/drawing/view.rs, crates/model/src/drawing/parts.rs, crates/model/src/drawing/routes.rs, crates/model/src/drawing/marks.rs, crates/model/src/drawing/explode.rs, crates/model/src/dimensions.rs, crates/kernel/src/topo.rs, crates/model/src/drawing/dims.rs, crates/tools/src/hidden_lines.rs, crates/kernel/src/drawing.rs, apps/skraft/src/workspaces/drawing/sheet/lines.rs, apps/skraft/src/workspaces/drawing/sheet.rs, apps/skraft/src/workspaces/drawing/sheet/, apps/skraft/src/workspaces/drawing/sheet/board.rs, apps/skraft/src/workspaces/drawing/sheet/hold.rs, apps/skraft/src/workspaces/drawing/sheet/repaper.rs, apps/skraft/src/workspaces/drawing/cards/navigator.rs, apps/skraft/src/workspaces/drawing/cards/library.rs, apps/skraft/src/workspaces/common/viewport.rs, apps/skraft/src/workspaces/common/viewport/sheet_pictures.rs, apps/skraft/src/workspaces/common/cards.rs, apps/skraft/src/workspaces/common/cards/, apps/skraft/src/workspaces/drawing/templates.rs, apps/skraft/src/workspaces/drawing/pdf.rs, crates/model/src/drawing/overall.rs, crates/model/src/drawing/machinings.rs, crates/kernel/src/hollows.rs, apps/skraft/src/workspaces/drawing/commands.rs, apps/skraft/src/workspaces.rs, apps/skraft/src/app.rs, apps/skraft/src/app/]
---

# Drawing

The « Mise en plan » workspace ([Workspaces](workspaces.md)): sheets of paper holding views of the
model and free elements — for the workshop (a part's fabrication drawing) as for clients (rendered
views, a title block of one's own, as SketchUp users do with LayOut).

Decision records: [Drawing: free sheets in the document, for the workshop and for clients](../decisions/0048-drawing-sheets-in-the-document.md),
[Drawing: a tree of presentations, sheets and definitions, no layers](../decisions/0049-drawing-a-tree-of-presentations-and-definitions.md),
[Drawing: every sheet on one board, one of them active](../decisions/0050-drawing-every-sheet-on-one-board.md),
[Drawing: a view adjusted where it is on the sheet](../decisions/0098-drawing-a-view-adjusted-on-the-sheet.md),
[Drawing: the parts of a view on its sheet](../decisions/0099-drawing-the-parts-of-a-view-on-its-sheet.md),
[Drawing: what a view shows, two filters](../decisions/0100-drawing-what-a-view-shows-two-filters.md),
[Drawing: sheets laid out ready to use](../decisions/0101-drawing-sheets-laid-out-ready-to-use.md),
[Drawing: a part's machinings dimensioned](../decisions/0103-drawing-a-part-s-machinings-dimensioned.md),
[Drawing: one point of an element places it](../decisions/0109-drawing-one-point-places-an-element.md)

## The drawing in the document

The document's `drawing` (`skraft_model::Drawing`), in its `document.json`
([File format](../io/file-format.md)), changed by operations — undone as the rest, kept
whole in the history's snapshots behind an `Arc`. A tree, as the 3D document's:

```
drawing
├─ compositions        : Id → ElementComposition { name, named, elements, source }
└─ presentations : { name, projection, props }
   └─ sheets     : { name, paper, grid, border, props }
      └─ elements: { hidden, locked, anchor, rotation, kind }
         kind = View | Text | Line | Rect | Circle | Image | Dimension
              | Marks | PartsTable
              | Occurrence { composition, place, props }
```

- **Presentations** ([Presentations](#presentations)), in their order, hold their **sheets**: a
  name (« Feuille n » by default), a paper (millimetres, landscape: A4 to A0 given), a grid, a
  border, their elements.
- **Elements**, drawn in their container's order, bottom first: views, texts, lines,
  rectangles, images (the document's assets, kept while an element shows them), dimensions, a view's
  marks and parts lists ([The parts of a view](#the-parts-of-a-view)),
  **occurrences** of a composition ([Compositions](#compositions)). Coordinates are paper millimetres in their
  container's axes: a sheet's from its bottom left corner, y up. An element may be **hidden**
  (not drawn, nor what it holds) or **locked** (drawn, not picked).

Operations: `AddPresentation` (with a first sheet if a paper is given), `AddPresentationFrom` (a template, [Templates](#templates)),
`SetPresentation`, `DeletePresentation`, `MovePresentation`; `AddSheet` (to a presentation, else
the first, made if there is none), `AddSheetFrom`, `SetSheet`, `DeleteSheet`, `CopySheet`, `MoveSheet` (within
its presentation or to another); `AddElement` (on top of a sheet or a composition), `SetElement` (same
kind; consecutive changes of one element merge in the history), `DeleteElements` (and what hangs
on them), `SetElementState` (hidden, locked), `SetAnchor` ([The point an element is held by](#the-point-an-element-is-held-by)), `TurnElement` ([Turning an element](#turning-an-element)), `MoveElement` (its order); `GroupElements`,
`UngroupOccurrence`, `MakeOccurrenceUnique`, `RenameComposition`, `DeleteComposition`, `PurgeCompositions`; `SetField`. Refused: a
paper outside 1 mm – 10 m, a border leaving no paper inside, an element not finite or of scale
not positive, a view of a component gone, a view projected from itself or from one of its
projections, or from a view that is not straight ([Views](#views)), a view's projection, dimension, marks or parts list in another container
(`SplitView`), a composition made to hold itself (`CompositionLoop`). A file whose drawing has an id taken or
above `next_id`, an image missing, a view that does not resolve, what hangs on a view away from
it, an occurrence of a composition gone, a composition holding itself, or an anchor or a rotation on what hangs on a view is refused
(`FileError::BadDrawing`).

## Views

A view (`View`) has a name, a style and a kind:

- **A base view** shows a **subject** — the model, a component in its own axes, or occurrences
  where they stand — from a **look** — a standard direction (front, back, left, right, top,
  bottom, iso; as the 3D view's, Z up) or any direction, parallel or in perspective (the
  camera's) —, at a **scale** (paper over model), the centre of its subject's box seen there
  drawn at `at`. Its parts may be moved apart ([Exploded views](#exploded-views)).
- **A projected view** takes a base view (perhaps projected itself) and a side (left, right,
  above, below): its base's subject and scale, turned a quarter towards that side as the
  projection says, aligned with it at a distance; moving the base moves it. It stays in its
  base's container. Its base must be **straight** (`Frame::is_straight`, `Resolved::is_straight`):
  parallel, looking along one of its subject's axes and upright on another. A view that others are
  projected from stays straight ([decision 0101](../decisions/0101-drawing-sheets-laid-out-ready-to-use.md)).
  `Drawing::resolve` gives a view's subject, frame (`Frame`: right, up, forward), scale and
  place, following its bases; `resolve_as` for a given projection, a composition's view being drawn
  with that of the presentation it is placed in.

What a view shows: `Document::subject_parts` (the parts placed under it, in its axes, the
hidden ones left out). Every view has its **frame**: its subject's exact box seen in its
direction, at its scale, with a margin around it ([Adjusting a view](#adjusting-a-view)). On the active sheet it shows only as needed, for the drawing to stay
readable up to its edge: the view picked, solid, named with its scale (« Vue 1 · 1:10 »); the
pointer over it with the select tool, nothing being dragged, dashed and named; an empty view
(nothing to show), dashed and pale, to be found by; otherwise none. A view inside a composition
is marked through its composition only. Its **style** says what fills it:

- **Lines** « Arêtes visibles et cachées »: its lines ([Lines](#lines)), the visible ones bold,
  the hidden ones thin and dashed.
- **Visible lines** « Arêtes visibles »: its visible lines alone, the parts hiding what lies
  behind them; dimensions take only what is seen, as on a picture.
- **Rendered** « Rendu »: a picture of the 3D renderer ([Rendered views](#rendered-views)).
- **Hybrid** « Hybride »: the picture, its visible lines over it.

`ViewStyle` says what each style draws (`picture`, `lines`, `hidden_lines`): the board, the PDF,
the pictures and the dimensions ask it, never a style by name.

Its **ground** (`View::transparent`, « Fond transparent » in its entity info, off at first): the
paper's white, hiding what lies under the view, or clear, what lies under it showing through
([Rendered views](#rendered-views)). A projected view takes its base's style and ground when
made; each changes on its own after.

Its **tangent edges** (`View::tangent_edges`, « Arêtes tangentes » in its entity info): drawn
as the other edges, softened (the default) or left out ([Tangent edges](#tangent-edges)); a
projected view takes its base's when made.

What a view shows — its parts, its box, what its lines are computed from — is kept per view
and direction (a composition's projected view looks its presentation's way) for the history's
revision and the meshes' generation (`sheet::ViewsCache`): a sheet drawn again computes none of
it. Its dimensions as drawn are kept there too. **Why:** finding what one measures walks every
part the view shows, 5 to 15 times longer on an exploded view or a group's.

### View borders

A view may have a **border** (`View::border`, « Bordure » in its entity info, off at first): a line
drawn on its frame, 0.25 mm wide at first. It follows the frame, free or automatic, and an empty view has
none. To leave more room inside the border, change the frame's margin or crop the frame: checking
« Bordure » does not change the size of the view. A sheet's border is a `Border`, a width and a margin
measured inside the paper.

**Why** no margin of its own: with one, the border stood outside the frame, and there were two ways to set
the distance between the drawing and its line.

### Choosing what a view shows

« Nouvelle vue » and the « Contenu » field of a base view's entity info open one dialog
(`view_picker::ViewPicker`, [decision 0100](../decisions/0100-drawing-what-a-view-shows-two-filters.md)): two lists side
by side, one above the other in a narrow window, each a filter. The view shows what passes both.

- **« Dans le modèle »**, its tree: the occurrences with their thumbnails, unfolded by their chevron. A row
  ticked takes in what it holds, ticked fainter. Unticking one of those shares its module out: the others
  stay ticked. Ticking the last one back makes the module whole again.
- **« Groupes de pièces »**, the parts list's groups, the same computation (`cutlist::groups`), unfolded to their parts: a component, all its
  occurrences. They are ticked in the same way.
- Nothing ticked in a list filters nothing; « Tout » or « Tous », beside its title, clears it.
- **Each line counts** what the other list lets through (« 5 sur 11 »), and is faint when that is nothing.
- **The search** filters both lists, the tree's matches listed flat.
- **The sentence** under them says what the view will show, and whether it follows the model: a module
  or a group does, parts ticked one by one do not. When the two lists have nothing in
  common, the view cannot be placed.
- **One occurrence alone**, without a group, is seen in its own axes (`Subject::Component`) or as it is placed
  (`Subject::Occurrences`), as chosen beside the sentence.

What is chosen is kept as `Subject::Model`, `Component`, `Occurrences` or, as soon as a group is ticked,
`Groups` (the groups, or one component of them, `GroupPick`; the occurrences they are taken in).

For a new view the 3D selection (or the part open) comes ticked; it is then placed by a
click, its frame following the pointer over the active sheet, at the largest standard scale
fitting half the paper, Esc giving up. A view's marks and parts lists have the
« Contenu » field too, their view's.

A view whose content changes keeps its scale and place, and its frame when it is free: what it
shows before and after does not move in it (`sheet::showing`); a subject out of its sight comes at
its middle. A
dimension whose anchor is no longer shown becomes an orphan.

#### Where parts stand

A view names an occurrence by its path from the root, and that path changes when the model's tree does. The
operations that move a part in the tree therefore rewrite the paths the drawing holds
(`Document::reroute_drawing`), in the same step as the model: « Regrouper en module », « Dégrouper » and a
move from one module to another. This covers what a view shows, the anchors of its dimensions and the marks
moved by hand. A view of a module that is ungrouped shows the parts it held.

*Why there*: links between parts are paths too, and the same three places keep them
(`links_gathered`, `links_ungrouped`, `links_moved`). An operation that moves occurrences calls them, and
both follow.

### Adjusting a view

**A base view selected alone has a bar** (`sheet::framer::ViewFramer`, [decision
0098](../decisions/0098-drawing-a-view-adjusted-on-the-sheet.md)). Its buttons act at once:

- « Orienter » gives the mouse to the view (below);
- the directions, with the 3D view's icons, and the 3D view's perspective toggle. A view that others are
  projected from keeps only its straight directions, in parallel;
- « Tout montrer » and « Ajuster le cadre », for a free frame.

The bar is under the view and its marks. It goes above them when it would cover another element below and
there is room above (`framer::bar_place`), and it does not change sides while the view is oriented. It is
hidden while something is dragged on the sheet. It looks like the option bar: translucent, and nearly opaque
under the pointer or while the view is oriented (`style::hover_card_over`). A projected view has no bar,
because its base decides how it is seen.

**« Orienter », a double click on the view or « Orienter la vue »** (`drawing.frame_view`) gives the mouse
to the view where it is on the sheet; on a projected view, a double click orients its base. The view keeps
its style: its lines, its marks and its dimensions follow the gesture ([Lines](#lines)). Three things show
the mode:

- everything that the gestures do not change is under the veil of an open composition
  ([Compositions](#compositions)), including the view's parts list. The view, its projected views, its
  dimensions and its marks stay clear (`paint::Level::clear`);
- « Orienter » is lit;
- the pointer has an orbit badge (`Cursor::Orbit`), or is a hand over a view that cannot be turned.

**Why:** the double click was hard to guess, and once in the mode only the bar told it apart from a plain
selection.

Over the view's frame:

- a **drag turns it**, short of going over the top;
- the **wheel** zooms, without steps;
- **Shift + drag moves the point of view** across (in parallel, the same as sliding);
- **the other buttons and the trackpad follow the navigation style** ([Navigation
  styles](navigation-styles.md#small-views)), with the preferences' speeds and directions: its
  orbit turns the picture, its pan **slides what the view shows**, the point of view unchanged, its
  zoom drag zooms. The **right button slides it** too when the style binds no drag to it.

A view that others are projected from is not turned: a drag slides what it shows.

Elsewhere, the wheel and the pan are the board's. The frame's edges and handles stay the sheet's.

**Each gesture is one step to undo**, applied when the button is released, or once the wheel has
stopped. There is nothing to validate: « Orienter » again, Enter or Esc gives the mouse back to the sheet, the
view still selected; so does a click elsewhere, which selects what it lands on. What was done is kept. The
step is a `Batch` of one operation, because two `SetElement` in a row on
one element would merge.

The 3D view's camera and selection do not move. A direction is in the subject's axes:
« Caméra » takes the 3D camera into a component's axes through its first occurrence.

**A frame is automatic or free**, as the entity info says.

- *Automatic*, as in a new view: it is its subject's box, with a **margin** around it (`View::margin`,
  « Marge », shown only for an automatic frame; 2 mm for a new view, its base's for a projected view). It
  follows its subject, whether the view is turned,
  zoomed, exploded or shows other parts. The view turns and grows from
  [the point it is held by](#the-point-an-element-is-held-by), its middle unless it is anchored by another. That point
  stays where it is on the sheet. **Why** not at the pointer: the view would drift on the sheet at each turn of
  the wheel.
- *Free*: a window that stays as placed, what it shows moving in it. A frame becomes free when a
  handle crops it or when its content is slid. The view then turns and zooms about the point under
  the pointer, and a part of the subject always stays in the frame.

« Tout montrer » keeps a free frame and changes the scale, or the eye, to hold the whole subject.
« Ajuster le cadre » keeps the scale and makes the frame automatic again, with its margin.

**The scale is free**, in parallel too: the wheel and a handle dragged with Shift change it without
steps. It is rounded to three significant digits (`sheet::round_scale`), so that the scale written is
the exact one. The « Échelle » field takes any scale typed (« 1:7,5 ») and lists the standard ones. A new
view still takes the largest standard scale that fits.

**A view's crop** (`View::crop`, optional) is its frame on the paper, in millimetres from `at`; a
view without one shows its whole subject. A parallel view keeps its exact scale, so its dimensions
stay right; they stay drawn outside the frame. The **handles** crop it: the corner moves, the
opposite one and the picture stay. With Shift, a parallel view's handle changes its scale, which
takes the crop along. Another direction from the entity info drops the crop.

### Perspective views

The bar's toggle puts the eye where the subject fills the frame the view has, with the 3D view's
opening (`camera::DEFAULT_FOV`, 35°). No focal length can be set, as in the 3D view: a perspective looks
the same in both. In a free frame the wheel moves the eye towards the point under the pointer; with an
automatic one it enlarges the drawing. A view others are projected from stays parallel.

The standard directions stay in perspective. In an automatic frame, the eye goes round the subject's middle
at the distance it had, so the drawing keeps its size, and going back to a direction gives the same view
again. An eye too close to clear the subject from every side stands further off, its picture enlarged as
much. **Why** not fit the subject in the frame of the last direction: it seldom fills that frame both ways,
so each click drew it smaller. A free frame keeps its size, and the eye is placed to hold the whole subject.

A perspective view (`Perspective`: eye, opening, and the size on the paper that opening spans) keeps
**its own frame** in `View::crop`, cropped as above. It is automatic while it is its subject's box on
the paper and its margin (`framer::is_automatic`); `framer::with_margin` gives it another margin. `framer::following` then keeps it so when the view is exploded or
shows other parts: its middle and the size of the drawing stay, and the eye stands further from a
larger subject, or a part could pass behind it. It does not follow a change of the model by itself.

A perspective view is marked « Sans échelle »,
takes no part in the sheet's scale field, and is **dimensioned as an oblique view**, along its
subject's axes, its dimensions drawn through its vanishing points ([Dimensions](#dimensions);
decision 0075). Its lines come from the display meshes,
cut at the eye and at its frame ([Lines](#lines)).

### Exploded views

A base view may move its parts apart (`View::explode`, « Éclaté » in its entity info): a factor from
0 to 3 along each of its subject's axes, the three linked at first, the link at the end of the slider
separating them. The sheet follows the slider while it is held. The views projected from it take its
explode. The model does not change.

`Document::subject_parts` takes a `Shown` (a subject and its explode) and moves the parts
(`drawing::explode`), so the lines, the pictures, the marks and the dimensions all read the same places.
The rule is OpenCutList's (`fnExplodeGroup`): each occurrence moves away from the middle of the module
that holds it, less at each level down, a module taking what it holds with it. A component bought
stays in one piece.

A dimension between two parts moved apart would show a length the model does not have
(`Document::moved_apart`). It cannot be made, and one made before is not drawn until the view is
no longer exploded; its entity info says why. A dimension within one part stays.

## The parts of a view

A view's marks and its parts lists say which parts it shows, with the numbers of the
[parts list](parts-list.md#numbering) ([decision 0099](../decisions/0099-drawing-the-parts-of-a-view-on-its-sheet.md)).
Both are elements that hang on a view, in its container, as a dimension does: they follow the model and
what the view shows, and go with it when it is deleted. « Repères » and « Nomenclature » (group « Pièces » of the ribbon) take the view
picked, or the only view of the level open (`view_for_parts`). `sheet::PartsCache` keeps what they are
laid out from for the history's revision and the meshes' generation.

**The numbers are the whole model's**: a part keeps the number it has in the parts list, whatever
the view shows. Placing the first marks or list on a document without `PartsOptions` sets them from
the user's defaults, in the same step, so that the numbers are the same on every machine. While two
parts shown have the same number, the entity info flags it (« En double ») with a button that numbers
the parts continuously.

### Part marks

`Marks`, one element a view: a bubble with the part's number outside the view's frame, and a leader to a
dot on the part. A part out of the frame has none.

- **One an occurrence**, or one a part, on its foremost occurrence (« Un par pièce »); the number, or
  the number and the name; the bubble filled with the material's colour or not (« Couleur »); a text
  height, 3 mm by default.
- **Laid out by themselves** (`drawing::marks`), as OpenCutList's pins: along the four sides of the
  frame, in the circular order of what they name, so that the leaders do not cross. Anchors at the
  same place slide along their parts. Bubbles that do not fit are put on a larger ring.
- **« Groupes »** keeps the marks of some groups only, as for a [parts list](#parts-lists).
- **A bubble dragged stays where it is put** (`Marks::moved`, from where the view stands), the others
  keeping their places. « Replacer » gives them all their automatic places back.

### Parts lists

`PartsTable`, « Nomenclature »: a table of the parts the view shows, placed by a click on its top left
corner. It is drawn with the kit's paper tables, as the printed parts list.

- **Columns**: number, name, quantity, material, length, width, thickness, each of which can be left
  out. The quantity is that of the parts shown. For a
  view of one part in its own axes, it is the whole model's (`Row::elsewhere`): that sheet is what the
  part is made from.
- **« Par groupe »**: one table per group of the parts list, under its title, without the
  material's column.
- **« Groupes »** (`cutlist::kept`) keeps one or several groups of those the view shows, all of them at
  first. A group kept that the view no longer shows stays in the list, to be unticked; the table is
  empty when it is the only one. A view may have several lists.
- Its text height is 3 mm by default; its columns are as wide as their contents.
- It grows from [the point it is held by](#the-point-an-element-is-held-by) (`PartsTable::by`), its top left corner unless it is
  anchored by another.

### Tied elements

While an element is picked, those tied to it — a view, the views projected from it, its
dimensions, its marks, its parts lists (`SheetState::tied`, `Document::families`) — are outlined with
dashes on the sheet and lit in the navigator. The entity info of marks and of a parts list names their view (« De la
vue »), a click picking it, and has its « Contenu » field.

## Lines

A view's lines are its parts' edges and the silhouettes of their curved faces, seen parallel
along its frame, split where faces hide them, visible or hidden; polylines in its frame, in
model units (`skraft_tools::hidden_lines::ViewLines`). They are computed off the UI thread
through a **queue**, a bounded number at once, the active sheet's views first, then the others on
screen (on the web on the UI thread, one a frame), and kept per view and, for a projected view,
per projection of its presentation (`sheet::lines::LinesCache`, `sheet::ViewSlot`: a composition's
projected view may look two ways on the board at once), asked for by what they depend on — the frame's axes, the parts' meshes and places, the
part's shape — so that moving a view or changing its scale computes nothing; the last ones are
shown while new ones are on their way — but for another point of view: until its own lines are there,
its parts, drawn white with their edges, stand in for them (`Wanted::white`). While a view is being
adjusted its lines are computed from the meshes at each frame, when that takes less than 10 ms
(`LIVE_MS`; furniture of some twenty parts takes 1 to 4 ms). A larger model follows with the
stand-in, without its hidden lines.

- **A view of one part** (native): SolidCore's exact hidden lines (`skraft_kernel::drawing::
  part_lines`, `solidcore_ops::hlr`: lines and arcs exact, curves sampled; a mirrored
  placement applied to the solid first; an uncertain piece drawn hidden; hidden pieces lying
  under visible ones left out). Refused or failed: the meshes'. So is a part with a free surface
  (a round along a free curve), refused before any work. **Why**: SolidCore's lines leave such a
  face out, and what it may hide is uncertain, in front as behind: most of the outline came out
  dashed. Its option for them took over five minutes on a part of 90 faces.
- **Else, on the display meshes** (`hidden_lines::hidden_lines`): every part hiding the others.
  The occluders are the front-facing triangles (edge-on ones, by their cosine, left out), sorted
  nearest first into a grid over the sheet; a segment — a B-rep edge's polyline piece, or a
  silhouette: an edge inside one B-rep face between triangles facing either way — tests the
  occluders of each cell it crosses in that order, until one lies behind it or it is hidden
  whole. The occluders are grown a little (no cracks between neighbours), a segment within
  1e-4 of the view's size of a face's plane is not behind it, and pieces shorter than that
  take their neighbours' look (no specks at corners), a segment shorter than that whole the look
  of most of it (a small part's edges behind a face, a Clamex's, not drawn as dots). Each visible
  polyline keeps the edge it draws (its part, the edge's index in the record: the mesh's
  `edge_ids`, SolidCore's line source), none for a silhouette. Pieces of one edge join into polylines.
  On Cruise (2 789 parts, 3.97 M triangles; `bench_hidden_lines`): 0.4 to 1.2 s a view on every
  core.
- **In perspective, always on the meshes** (SolidCore's are orthographic): the same search on the
  scene mapped so that the rays from the eye become parallel, (x, y, z) → (d x / z, d y / z,
  -d² / z), d a distance within the scene. Triangles and segments are cut at a near plane first,
  and at the frame, so that the eye may stand inside the model; the lines are the tangents of
  their angles off the view's axis.

The lines are drawn into the view's picture ([Rendered views](#rendered-views)) by the
renderer, over everything (its overlay): the visible ones 0.35 mm wide on paper, nearly black,
the hidden ones 0.18 mm, grey (linear 0.01 and 0.25: `sheet::StrokeLook`, the one look of each
stroke for the board, the pictures and the PDF), dashed as ISO 128's dashed line, a dash of 12 widths and a gap of
3 (`sheet::hidden_dash`: 2.16 / 0.54 mm on paper), at the picture's points per paper millimetre.
On screen their widths stop at 1.5 and 0.75 points (`LINE_PT`, `HIDDEN_PT`), a pixel at least, by
steps of a fifth: zoomed in on a sheet, they stay fine for what is aimed at to show; the PDF keeps
the paper's. The dashes follow the width drawn, capped with it: as fine as the line, zoomed in.
The pattern runs on along each polyline, each segment starting where the one before left it: a
curve, cut into short segments, stays dashed. A picture stretched past its largest (4 096
pixels, zoomed in deep) would blur them: its lines are then drawn on screen by the board instead,
with the same inks, widths and dashes, cut to its frame, and the picture drawn without them nor
its parts' edges (`Style::edges`). A *Rendered* view's edges, its only lines, still stretch.

*Why* the dashes from the width: dashes of fixed paper length (2 / 1 mm until 2026-12-19) grew
with the zoom while the width stopped, long dashes on a hairline hard to read; and a pattern
started again at each segment drew a hidden curve solid.

### Tangent edges

An edge joining two faces tangentially — a round and the faces it meets — is told apart as the
3D view tells it ([Rendering and look](../render/look.md#tangent-edges)): each line of
`ViewLines` says whether it draws one (`tangent`, `hidden_tangent`), set where the lines are
found, the same way on both paths: `hidden_lines::TangentJudge` (one per placed part) asks the part's display mesh
(`Mesh::edge_smooth`, the line's edge known by its index — SolidCore's own `tangent` flag is
not read: one judge, or a part alone and the same part among others could disagree on a join
nearly tangent). A tangent join **seen edge-on** — its faces' normal square to the sight all
along (`Mesh::edge_normals`, within a cosine of 1e-4), the eye's ray in perspective — is the
outline of its faces: it stays an edge (a block's rounded upright seen from the front, its side
face edge-on, keeps its outline bold).

How a view draws each line is written once, `ViewLines::strokes` (`visible_stroke`,
`hidden_drawn`), as its setting says; the board, its picture and the PDF draw from it, and the
dimensions' tools take the visible lines it draws:

| `View::tangent_edges` | A visible tangent join | A hidden one |
|---|---|---|
| `Visible` « Visibles » | bold, as the other edges | dashed, as the others |
| `Soft` « Atténuées » (the default) | thin, grey, continuous: the hidden lines' width and ink, unbroken (ISO 128's thin line) | left out |
| `Hidden` « Masquées » | left out | left out |

The setting changes no line computed, only how they are drawn. A *Rendered* or *Hybrid* view's
picture draws its parts' edges as the 3D view's setting would (`viewport::tangent_ink`). With
the hidden lines shown (« Arêtes visibles et cachées »), the dimensions' tools take every edge,
a tangent join left out included, as they take the hidden ones.

## Rendered views

Every view is drawn by the 3D view's renderer, its meshes and
palette (materials, textures) shared, into a picture of its own: its subject's parts at their
places in its axes, seen parallel along its frame, framed on its subject's box — the
box its frame shows on the sheet —, on the paper's white, with the view's edges and
silhouettes (`Viewport::sheet_pictures`, the « Composants » thumbnails' way). A frame on the
subject's box (not cropped) has its picture run a **margin** past it on each side, laid as far
past the frame on the board and in the PDF (`picture_margin`: half the widest stroke, 1.5
points, and a pixel; the camera's window grown by as much, `grown`): the subject's outline
lies on the frame, and its lines, centred on it, would lose half their width cut there. A
cropped frame has none: it cuts the subject on purpose. A transparent
view's picture is drawn on a clear ground instead, in the same single pass
(`Renderer::render_picture_clear`: faces and edges are opaque, its lines blended by their
alpha, so the target keeps each pixel's coverage, its colour premultiplied); the PDF takes it
with its colours straight again (`unpremultiply`). Its edge pixels are premultiplied in
linear light where egui expects it in sRGB: a slight lightening of their antialiasing, unseen
on the white paper. The board asks
for the pictures of the views on screen (`sheet::Wanted`), the active sheet's first, one per view
and, for a projected view, per projection, each the size of its frame on screen in pixels, by steps of a fifth (a zoom
redraws it past a step), 4 096 at most — its parts for the *Rendered* and *Hybrid* styles, its
lines for *Lines*, *Visible lines* and *Hybrid*; a picture is drawn again when its direction, its box, its parts
and places, their meshes and the materials they use, its lines or its size change, or one more of its texture images gets ready, within 40 ms a frame (the others the next), shown from the
next frame. The pictures keep within a memory budget (256 MB, 64 on the web): those on screen first, the
largest drawn at half their size a side, again, until they fit (`within_budget`; the lines drawn
on screen stay sharp); then those gone off it, the least recently seen freed first, so that
panning back redraws nothing. A perspective view's picture is seen from its eye, across its own frame.

## The stage

`Stage::Sheet`: **the board** over the whole central area, on the view's colour: every
presentation and every sheet at once, as a desktop publishing application's pasteboard, so that
their sizes and orientations compare at a glance. The tools' cards, the view bar and what else
belongs to the 3D view are not shown; the ribbon and the panels are (the entity info, the
[navigator](#navigator) and the [compositions](#the-compositions-card) at first). A document
without a sheet says how to make one. The board's layout is computed; the active sheet and the
camera are a view state (`SheetState`): not in the document, kept in the file's `view.json` at
each save ([File format](../io/file-format.md)).

### The board

- **A column per presentation**, in their order from the left, without a rule between them, its
  name on top. A presentation without a sheet keeps its column, saying how to make one.
- **Its sheets stacked** below, in their order, each on its white paper with a shadow, **centred
  on the column** (as wide as its widest sheet), its name above it. A sheet shows its **border**
  under its elements, and what it holds through its occurrences ([Compositions](#compositions)).
- **In board millimetres**, y up, from the tree and the papers alone. The gaps follow the drawing's
  largest paper side, so that an A0 among A4s leaves room: a tenth of it between sheets, three
  tenths between columns, which read apart without a rule.
  The names keep their size on screen; a sheet's is left out when its gap has no room for it.
- **The active sheet's column stands out**: its presentation's name on the selection colour, a
  dotted frame around the column, broken by the name. The sheet's own outline stays solid.
- **When the layout changes** (a sheet added, a format changed), the camera follows the active
  sheet, which stays where it is on screen.

### The active sheet

One sheet is **active**, the one edited (`SheetState::current`): the selection, the tools, the
handles, snapping, the entity info and paste act on it.

- **It is drawn with its aids**: an accent outline, its views' frames and names, its grid, what
  goes past its paper. Their colours are the palette's: the mode's accent on the board, the
  light one on the paper, white in either mode (`Aids`).
- **The others are drawn as printed**: what the PDF shows, clipped to their paper, without view
  frames, view names or grid. Nothing on them is picked.
- **A click on another sheet makes it active**, the camera still, nothing picked (a composition
  open is left); **a second click picks**. With a tool too, the click only making the sheet
  active; but while a tool is under way (a shape started, a pick made, a view being projected)
  its clicks are its own. A drag from another sheet makes it active and goes on there: a selection
  rectangle with Select, never moving what lies under it, a shape with a drawing tool.
- **A double click**: on another sheet, makes it active and frames it, never entering a
  composition under the pointer; on the active sheet, enters an occurrence, or frames the sheet
  from its void; in the board's void, frames the whole board.

### Framing

A drag with the middle or right button pans the board (the first button's drag never does: it
selects, moves or draws), the wheel (or a pinch) zooms about the pointer, in the navigation style's
direction ([Navigation styles](navigation-styles.md)). On a trackpad, **two
fingers pan it** both ways, whatever the navigation style (a flat board has no orbit), and with ⌘
(Ctrl) they zoom, in the trackpad's own direction. A Magic Mouse's surface scrolls as a trackpad. The board is framed
whole when first shown and by zoom extents. Whatever is framed is **framed in what the panels
leave**: below the ribbon, between the side columns (`sheet::ui`, `fit`; the whole stage if they
leave under 160 pt).

**The camera targets a sheet, never an element.** In the [navigator](#navigator), a sheet's row
makes it active and frames it, a presentation's does so with its first sheet, or the one of its
sheets already active. An element's row on
another sheet makes that sheet active and frames it; on the active sheet the camera moves only if
the sheet is off screen.

## Placing views

- **Selecting** (the sheet's Select tool, as the 3D view's, docs/tools/interaction.md#selection),
  on the active sheet: a click on an element picks it (the last drawn under the pointer),
  elsewhere none; Shift+click adds or removes it; a drag off the elements draws a **selection
  rectangle** (the 3D view's, `overlay::marquee`) — left to right (solid) the elements it holds whole, right to left (dashed)
  those it touches, Shift adding or removing them; Esc clears the selection
  (`SheetState::selected`, not saved). A view's frame picked is solid, another element's box
  outlined. « Effacer » (`edit.erase`: the ribbon's Selection group, the Edit menu, Delete or
  Backspace — on a sheet the keys go to it, not to the 3D tool) deletes the selection (one
  `DeleteElements`, undone at once), a view with the views projected from it and its
  dimensions.
- **Tools**: Select (`tool.select`, Space) is the sheet's own tool while the sheet is shown,
  checked while no other runs; Esc goes back one step of a tool (a shape, a rectangle, the
  picks) and does not end it — Space does (a text being typed keeps its spaces: Esc leaves
  the field first). The status bar says what the sheet's tool does at its step
  (`SheetState::status`: selecting, a window or crossing rectangle, moving; each tool's
  clicks; a dimension's picks, then placing it), without the measurements box: nothing is
  typed on a sheet.
- **Moving**: a drag from an element picked moves the selection (from one not picked: it
  alone, or added with Shift), drawn where it goes and changed once let go (one `SetElement`,
  a `Batch` of them for several): a base view anywhere, a projected view along its side only —
  it stays aligned (its distance to its base changes); what a view carries (its projections,
  its dimensions) goes with it, not moved twice. A linear dimension's line goes across itself
  (`line_moved`): alone, as by its [handle](#handles) (`line_at`), its snapping too. Let go
  over another sheet, it moves there ([Moving between sheets](#moving-between-sheets)).
- **Projected views** (`drawing.project_view`, « Vue projetée », the view picked a straight
  one): the pointer off the base view's frame shows, dashed, the frame of the view projected
  to the side it is on — the side where it is the farthest out, the frame's half sizes
  weighing —, centred where it is along that side; a click puts it there (named « Vue n », in
  its base's style, picked) and the tool goes on (`SheetTool`).

## Presentations

A presentation is a document of sheets for someone (« Atelier », « Client »): its sheets are
numbered on their own (`Drawing::sheet_number`), it says where its projected views go
(`projection`) and holds values for its fields ([Fields](#fields)). A sheet belongs to one; the
compositions are common to all. « Nouvelle présentation » (`drawing.new_presentation`) makes one with
an A4 landscape sheet, in one step, and shows it; « Nouvelle feuille » adds a blank sheet on the
paper of the presentation's sheet made last (the highest id, as it is now), so a presentation
switched to A3 goes on in A3. Its PDF is a file of its own ([PDF](#pdf)).

## Navigator

The « Navigateur » card (`PanelId::Navigator`, `view.navigator`): on a sheet it shows the drawing's
tree instead of the model's (`drawing::cards::navigator`), as the entity info shows the sheet's; each
workspace keeps its own place for it. The cards are placed as in Modelling: the entity info keeps its height, the navigator fills the
column. Rows, unfolded by their
chevron, the active sheet and its presentation unfolding when another becomes active:

- **The document**, first, at the left edge: a click shows its values in the entity info. Its
  **« + »** adds a presentation: blank (an A4 sheet), or from a template — as a presentation's
  adds a sheet. **Why:** a row « Nouvelle présentation » at the tree's end was one more line to
  read, and out of sight once the tree is long.
- **A presentation**: a click makes its first sheet active (unless one of its sheets already
  is), frames that sheet and shows the presentation's settings in the entity info, the active
  sheet's in full ink, the others in the weak ink, and so are their sheets and what these hold.
  Its **« + »** adds a sheet: blank, or from a template. Its menu: « Enregistrer comme modèle »,
  « Supprimer la présentation ».
- **A sheet**: a click makes it active and frames it, lit while nothing is picked on it. Its menu: « Supprimer la
  feuille ». Elements dragged onto it move there ([below](#moving-between-sheets)). **Dragged by its
  row, it changes place** (`MoveSheet`, one step undone at once): onto another sheet's row, before
  it, or after it by its lower half while that row is folded; onto a presentation's row, to its
  end, also from another presentation. The board and the numbering follow, the active sheet
  staying where it is on screen. **With the copy modifier** (Option on macOS, Ctrl elsewhere) a
  copy goes there instead (`CopySheet`, one step), beside the sheet itself too: its elements under
  ids of their own, its views keeping their projections and dimensions, its occurrences placing the
  same compositions, its name kept unless the presentation has it (then the next free « Feuille n »
  for a default name, else « Plan#2 »). The copy becomes active.
- **Its elements, the topmost first**: a view's name, a text's first line, a composition's name for an
  occurrence, else their kind. A click makes their sheet active and picks them, the camera going to
  the sheet and never to the element ([Framing](#framing)), Cmd (Ctrl elsewhere) adding or taking
  off, Shift taking a range ([Selecting in a list](interface.md#selecting-in-a-list));
  hidden or locked, they are not picked. At the row's right end **the eye** (hidden or shown), **the
  padlock** (under the pointer, or while locked), and under the pointer **up** and **down**, over or
  under the next element (`SetElementState`, `MoveElement`).
- **An occurrence** unfolds on what its composition holds, one level after another. Its menu: « Modifier
  la composition », « Dégrouper », « Rendre unique », « Placer une copie ». Only the rows right in the
  level open have their buttons and names to edit, the occurrence entered in full ink, on the
  path; a click on another row moves the levels open to it — those that do not lead to it left, the occurrences
  leading to it entered — and picks it, as Modelling's navigator does; an occurrence on the way
  hidden or locked is not entered, what stands for the row there picked if it can be.

A double click (or F2 on the one element picked) renames in place a presentation, a sheet, a view
or a composition (from an occurrence's row too).

**The active path is marked as in Modelling's navigator**
([Following the active path](interface.md#following-the-active-path)): the document, the active
sheet's presentation, the sheet itself and the occurrences entered on it, the kit's `path_rail`
beside them, their names in their ink. Every presentation and sheet stays listed, so the rail
breaks over the rows between two steps (the other sheets, the elements above the occurrence
entered).

### Moving between sheets

An element right on a sheet is **dragged by its row onto another sheet's** (`MoveElements`), with
what is picked when it is, in any presentation, the copy modifier copying it instead. A view goes
with its projections and dimensions. It keeps its place on the paper, brought back onto a smaller
one (`sheet::offset_into`; too large for it, centred); an anchored element keeps its anchor and
its distance to it. The sheet it lands on is shown, what moved picked. Not into a composition: that
would change all its occurrences at once.

**On the board**, the selection dragged from the active sheet and let go over another sheet's paper
moves there (`MoveElements`, one step undone at once), where it was let go, that sheet becoming
active, what moved picked, the camera still; the sheet it would land on is outlined meanwhile. An anchored element keeps its anchor and
its distance to it. A view goes with its projections and dimensions. A projected view or a dimension picked
without its base view stays on its sheet, and nothing leaves a composition open.

## Compositions

A **composition** is a definition: elements in axes of its own, placed by **occurrences**, as a
component by its occurrences, in types of their own (they stay out of the cut list, the
components' counts and the purge). A composition may hold occurrences of others, never itself, at any
depth. `Drawing::placed` walks a sheet through them: each element with its path of occurrences,
what takes it to the sheet, whether it or an occurrence above it is hidden or locked.

- **Making one** (« Grouper », `drawing.group`, G; `GroupElements`): the
  elements picked become a composition placed there, at the identity, where the topmost of them
  was; « Composition#n » unless named. A view comes with its
  whole family (its base, its projections, their dimensions). An anchored element keeps the
  point it is held by.
- **A copy** is an occurrence of the same composition, placed from the navigator (« Placer une copie » on
  an occurrence, a little aside; « Placer sur la feuille » on a composition, where its first
  occurrence on a sheet is: a title block at its corner). « Rendre unique » (`drawing.make_unique`,
  `MakeOccurrenceUnique`) gives one a copy of its own.
- **Ungrouping** (« Dégrouper », `drawing.ungroup`, `UngroupOccurrence`) puts copies of what the composition holds where the occurrence shows
  them. Each takes the occurrence's anchor if it has one, so that what it held together stays together when the
  paper changes; otherwise it keeps its own. Each takes the occurrence's rotation too ([Turning an element](#turning-an-element)).
- A composition **neither named nor placed** goes away; a named one stays until `DeleteComposition`, which
  takes its occurrences.
- **The place** (`Place`): a move and a rotation, never a scale (a view at 1:10 stays true). On
  a sheet an occurrence may be anchored like any element ([Changing the paper](#changing-the-paper)), so one title
  block serves an A3 and an A4. The sheet's border is not
  an element: it is a margin and a line width, drawn from its paper.

**On the sheet** (`sheet::draw_elements`, through `Drawing::placed`), what an occurrence holds is
drawn in its place and turned with it: lines, boxes, texts, dimensions, views (their picture on
their turned frame, asked for once per projection however many times the view is placed). **An occurrence is
picked whole**: a click, the selection rectangle and a drag take what is right on the sheet, by
the box of all it shows (`Extent`, turned with it), outlined when picked; its only handle [turns it](#turning-an-element), and moving it keeps its anchor
(its distance to it changes). Hidden, nothing of it is drawn; locked, it is drawn and not
picked. Its content is snapped on as the sheet's ([Snapping](#snapping)), but a dimension tool
picks only in the views right in the level open: a dimension stays beside its view.

**Editing a composition in place**, as a module in the 3D view
([Selection](../tools/interaction.md#selection)): a double click on an occurrence (or « Modifier la
composition », `drawing.edit_composition`) enters it (`SheetState::open`, the occurrences entered from the
sheet down; not saved). What lies outside is drawn first, under a veil of the paper's white, then
what it shows, in a dashed grey box 2 mm around it. Everything the sheet does then acts on the
composition, in its axes, turned or not (`Drawing::opened`): picking, moving, handles, the tools, a new
view; what is snapped on stays the sheet's, its points and grid. Every occurrence of the composition
shows the change as it is made. **To leave it**, one level at a time: a click off its box (inside,
a click in the void only clears the selection), or Esc once nothing is picked; nothing is picked
then, as when leaving a level in Modelling. Showing another sheet leaves it too. A composition
left empty goes with its occurrences, as an empty module, as a step of its own.

### The compositions card

On a sheet the library (« Bibliothèque », `PanelId::Library`, `view.library`) shows the
compositions (`drawing::cards::library`): they are to the drawing what the
[components](components-library.md) are to the model, and the components are not shown there.
In a workspace of sheets the library is shown at first, under the navigator.

- **What it lists**: every composition, by name in natural order, as tiles or rows (the toggle and
  its preference are the components card's), with a search. Its picture is **its outline**
  (`sheet::Sketch`: lines, rectangles, view frames, a bar per line of text, of what
  `Drawing::placed_in` finds in it not hidden, as a sheet's walk), made again when the document
  changes. **« ×n »**: how many times it shows on the sheets, one inside another counted
  per occurrence of it (`Drawing::counts_on_sheets`).
- **« Inutilisées »**, apart: those on no sheet, even if another unused one places them.
  « Purger » deletes them (`PurgeCompositions`).
- **A click** picks its occurrences in the level open.
- **A drag onto a sheet places one more**, its outline following the pointer, held by the middle
  of its box since a composition's origin may be anywhere (a title block's is its corner). It
  lands free on the sheet under the pointer, which becomes active (in the level open when it
  already was), and is picked. Let go off the papers or over a card, or Esc, gives it up. Not
  into itself.
- **Its menu**: « Placer sur la feuille » (where its first occurrence on a sheet is: a title block
  at its corner), « Renommer » (also a double click, or F2 while its occurrences are picked),
  « Supprimer », with its occurrences.

## Copy and paste

⌘C, ⌘X and ⌘V act on what is picked on the sheet, or in the composition entered — never on the
3D selection, which is not seen there (`sheet::copy_selected`, `Copied::Sheet`, on the app's one
clipboard, [Copy, cut and paste](../tools/copy-paste.md)). « Tout sélectionner » takes what the
level open holds, but what is hidden or locked.

- **What is copied** (`Document::elements_fragment`): the elements with their families (a view's
  base, projections and dimensions), the compositions they place, their images.
- **Pasted** (`PasteElements`) on top of the active sheet or composition open: at the pointer,
  the box of what was copied centred on it (off that sheet's paper, a little aside), or **in
  place** (⌘⇧V).
  An anchored element pasted in place on another paper stays as far from its anchor.
  What is pasted is picked.
- **In its document**, an occurrence stays one of its composition and a view keeps showing the
  model. A composition gone with its last occurrence (a cut) comes back under its id: every paste
  places the same one. Pasted into itself: refused (`CompositionLoop`).
- **From another document** (or a state no longer in the history): as a template's, without
  views nor dimensions, the compositions brought once.

## The point an element is held by

Every element with a place of its own has **one point of its box** that does four things
(`Element::held_by`):

- its X and Y are given from the same point of the paper, going into it: at 10, 10, an element held
  by its top right corner is 10 mm from the right side and 10 mm from the top
  (`PaperAnchor::distance_to`);
- the grid takes that point when the element is dragged, whichever way the grid's lines are counted: the grid itself
  always starts at the paper's bottom left corner, the same for all;
- it stays where it is when the element changes size;
- a thin dashed line joins it to the point of the paper while the element is picked
  (`overlay::anchored`).

It is one of nine (`PaperAnchor`): the corners, the middles of the sides, the center. « Ancrage
automatique », the default, leaves the usual one: a view's center, a parts list's top left corner, the point a text was
last placed by (its bottom left corner at first), the bottom left corner of the rest. Picking a point in the entity info
**anchors** the element (`SetAnchor`): nothing moves, but it is now that point that counts. On the sheet
the dot is full when the element is anchored, hollow in automatic.

**In a composition**, which has no paper, the point is the one that stays, for instance the right side of a text in a
title block. X and Y are still read on the sheet, where the occurrence being edited puts the element,
as the grid is.

**What changes size by itself** is put back by its point (`sheet/hold.rs`, `Holding`), only when it is
anchored:

- a text and a parts list are stored by that point (`by`), so they need nothing;
- a view keeps the size its frame had (`View::size`). When the model gives it another, the view moves by the difference,
  and its projected views follow;
- an occurrence keeps where the point was from its place (`Occurrence::hold`), and moves when a view it shows
  grows. This is looked at while the drawing is shown only, since the part marks it may hold take
  time to lay out.

These moves follow from the change: they are no step to undo, nor a change to save (`History::complete`).
What the **user** changes in a composition never moves it: its occurrences stay, and are held from
there.

**Limit**: for an occurrence, a text counts by the words it was given, not by the values of its fields.

### Turning an element

A text, a rectangle, an image, a parts list, a view and an occurrence can be turned
(`ElementKind::takes_turn`), one at a time, **about the middle of their box** (`Element::turned`).

- **On the sheet**: a round handle on a stem, over the element picked alone. The angle is free, by tenths of a
  degree, and snaps to the multiples of 15° within 3°; Shift keeps it on them. The measurements box shows it and
  takes one typed.
- **In the entity info**: « Rotation », on a row of its own.
- **A view turns as a block**, with its projected views, dimensions and marks, their texts included. None of these turns
  alone, nor does a line or a circle, which its points already place.
- **The nine points are those seen on the paper.** After a quarter turn, the bottom left point is another corner of
  the element; at any angle, it is the corner nearest to that place (`Element::held_own`).
- A handle then reshapes the element along its own sides, and its turned corners are still snapped on.

**How it is kept**: `Element::rotation` turns the element's axes about the origin of its container, and its coordinates are in
those axes. What hangs on a view has the view's (`Drawing::axes_of`). An occurrence keeps its rotation in its place. **Why** not
about a pivot kept beside it: a size or a text edited would have to move the pivot too, or the element would
drift. `Drawing::placed` gives the axes with each element, so the sheet, the PDF and the snapping have
nothing of their own to do.

**Why** the middle and not the point that gives the position: turning is easier to foresee, and the rotation is kept
apart from the nine points so that they do not seem to be its center.

**What a turned element covers** is measured on what it draws (`Extent`), not on the turned box around it, which would be
larger: a composition's frame, its handle, its point and its X and Y all use it. A press lands in the turned box, not in
the upright one around it (`SheetState::turned`).

### Changing the paper

When a sheet changes format or orientation, its elements keep their sizes and scales, and move
(`sheet::repaper::set_paper`, one step):

- **anchored**, an element stays as far from its point of the paper: the model does it
  (`Element::follow`);
- **in automatic**, it keeps its share of the free space, on each axis: flush with a side or centered, it stays
  so. The free space is that inside the border, if there is one.

In automatic, what goes together moves together: a view with its projected views, drawn elements that touch (a table made of lines),
a rectangle and what it holds. What lies in an anchored rectangle follows it.

## Free elements

Drawn with the ribbon's « Dessiner » group, on top of the sheet (`SheetTool`): **Texte**
(`drawing.tool_text`: a click puts « Texte » there, picked, written in the entity info; the tool
then back to Select), **Rectangle**, **Cercle** and **Trait** (`drawing.tool_rect`,
`drawing.tool_circle`, `drawing.tool_line`: two clicks — its corners, its centre then a point of
it, its ends — or a drag, as the 3D view's shapes; previewed from the first
point; a second point under 0.5 mm from it waits for another; Esc drops it; the tool goes on). Every element is picked by a
click (its box: a text's laid out words, a line's ends 3 points around), moved by a drag
(`SetElement` once let go), deleted by « Effacer »; a hidden one is not drawn, a locked one not
picked. Texts are drawn at their size in paper millimetres, lines, rectangles and circles
0.25 mm wide (a circle is a true curve in the PDF); images as their frame for now.

## Handles

The element picked alone shows its **handles** (white squares, 7 points, and a disc that [turns it](#turning-an-element), with Select; none on
a locked one), as a vector drawing tool's; the pointer over one shows what it does (a
resize or move cursor), a drag from it (within 6 points; before the element's own drag)
reshapes the element, previewed, changed once let go (one `SetElement`); Esc drops it
(`Grip`, `Handle`, `regrip`):

- **Rectangle, image**: its 4 corners (two sides) and 4 side middles (one side); it stays a
  rectangle, turned over past the opposite side; Shift on a corner keeps its proportions, the
  opposite corner fixed.
- **Line**: its two ends.
- **Circle**: its 4 points right, top, left and bottom give its radius, its centre kept.
- **Base view**: its frame's corners give its scale, the nearest standard one that puts the corner under the
  pointer. The point it is held by stays where it is (a projected view takes its base's scale).
- **Text, parts list**: the corner opposite the point it is held by gives its text height, and that point stays where
  it is (0.1 mm steps, 0.5 to 200 mm).
- **Dimension**: a linear one's line middle, a radius's, diameter's or chamfer's text point, an angle's arc
  middle (`DimShape::grip`): moved as its drag does. A linear one's line goes across itself
  only (`DimLine`), onto the line of another linear dimension of the sheet parallel to it
  within 8 points (to line them up; those taken once when the handle is), a dotted line to its
  middle (red along the sheet's x, green along its y, magenta slanted); else on the grid — a
  line along an axis of the sheet on a grid line, a slanted one a whole number of steps off
  its points.

Free points (polylines, polygons) will come with a tool of their own.

## Snapping

Where the pointer aims while a rectangle, a circle, a line or a text is put, or a box's, a
circle's or a line's handle dragged (`Aim`, `aim_for`), as the 3D view's inferences:

- **on a point** within 8 points: the rectangles' and images' corners and sides' middles, the
  circles' centres and their right, top, left and bottom points, the lines' ends and middles,
  the corners of what the views show, without their margin, or of their frame when it has a border or is
  held, set by hand or in perspective (`View::aligned`), and their parts' vertices (`ViewData::snaps`), those in occurrences
  where they show them; the element dragged left out; the paper's corners, sides' middles and
  centre, and its border's corners and sides' middles (`paper_points`), so that a title block
  is drawn in the frame and a title centred on an empty sheet; marked as the 3D view's
  inferences ([Inferences](../tools/inferences.md#visual-feedback), `snap_marker`): an end (a
  corner, a line's end, a vertex) a green disc, a centre (a circle's, the paper's) the pink disc
  with its cross, a middle or a circle's quadrant a cyan disc — their colours are the same in
  both themes, and the paper is white;
- else **aligned**, each axis apart, with the nearest such point within 8 points across it (the
  views' vertices left out: so many would align everywhere), or with where the shape started
  (a line's other end for its handle): a dotted line to that point, red along the sheet's x,
  green along its y, as the 3D axes;
- else **on the grid**, the axis no alignment took: the sheet's grid (`Sheet::grid`, paper
  millimetres; « Grille » in the entity info: none, 1, 2, 5 or 10 mm; none at first; carried by
  templates), drawn faint on the paper while its lines are 6 points apart at least, never
  printed.
- **Shift** keeps a line horizontal or vertical from where it started (the nearer); on a box's
  corner it keeps its proportions ([Handles](#handles)).

**Moving the selection** snaps the same way, with its box (a view's as others align with it; `Moving`, `aim_box`, its targets taken
once when the drag starts, what moves with it left out): one of its 4 corners or its centre on a
point, its centre on the paper's; else, each axis apart, one of its sides or its middle aligned,
its middle alone with the paper's centre; else, on the grid, the point an element alone is held by
(`Moving::held`; several picked, their box's bottom left corner). Of the paper, it takes
only the corners, its own and its border's: with the sides' middles, a corner would align with
the centre's lines, which only its middle does. A projected view or a linear dimension picked with
others, which go along one axis, snap along that one only (not at all in a turned composition, nor
for a slanted dimension). Carried over another sheet, it follows the pointer.

The dimension tools have their own snapping, on the views' vertices and edges.

## Measurements

The status bar's measurements box works on a sheet as in the 3D view (`skraft_tools::vcb`: its
expressions, lists, `@`, points): it shows the value live, what is typed goes to it with no
click, Enter applies it, Backspace edits it, Esc drops what is typed and nothing else. Values
are **lengths on the paper in the document's unit** (a bare number; an explicit unit wins),
whatever a view's scale. It measures (`measure_of`, `typed_kind`):

- **the shape being drawn**, after its first point: a rectangle's `width;height` from that
  corner, towards the pointer; a circle's radius; a line's length along where it goes, or its end at `<dx;dy>`
  from its start, or at `[x;y]` on the sheet;
- **an element being turned**: its angle on the sheet;
- **the handle being dragged**: a box's corner `width;height`, a side its one length, from what
  stays fixed; a line's end its length, its direction kept; a circle's point its radius; a view's corner its scale (`1:20`,
  `2:1`, `1/4`, a ratio: any, not only the standard ones); a text's height; a dimension's
  distance (a linear one's offset, a radius's or a chamfer's text, an angle's arc);
- **else the shape last made or the handle last let go**, as SketchUp: typed right after the
  gesture, the value corrects it (one more operation), while it is picked alone and has not
  changed since (`SheetState::amend`).

A value refused says why in a toast ([Toasts](interface.md#toasts)).

## Fields

A text's `{…}` are filled when drawn (`sheet::Fields`): `{document}` (the document's name, its
file's), `{date}` (today, as the texts' language writes it:
[Numbers and locale](texts.md#numbers-and-locale)), `{sheet}` (the sheet's name), `{sheet.number}`,
`{sheet.count}`, `{scale}` (the first base view the sheet shows, through its occurrences); an
unknown one is left as it is.
The entity info's « Insérer un champ » menu puts one at the text's end.

**Values in cascade** (`Document::field`): any other field — `{client}`, `{indice}` — takes its
value from the occurrence showing the text (the innermost first), the sheet, its presentation, then
the document's properties: the model's typed properties (`Props`, set by `SetField`, the document's
by `SetProps`); `{client}` stands for `user.client`. A field without a value stays written
`{client}`, on the sheet and in the PDF, whose export says which ([PDF](#pdf)).

The entity info lists, under « Valeurs », the fields of what is shown (`Drawing::field_names`,
through its occurrences) with the value set **at that level**; while it has none, the field shows
faintly the one it inherits. Typing sets it, emptying takes it off. « Insérer un champ » offers
Skraft's fields, those the drawing's texts already name, and a new one.

## Templates

A **template** is a presentation — its sheets, their values, the compositions they place, without views
nor dimensions (a composition that held only those goes, with its occurrences), their images
(`Document::template_of`) — in a file of its own: the `.skraft` container, `content: "template"`
([File format](../io/file-format.md)), `.skrafttpl`, refused as a model (`FileError::TemplateOnly`).
The library's are in `<config>/Skraft/templates` (native). Skraft comes with one
(`Document::default_template`, « A4 avec cartouche »): a sheet with a border 10 mm in and the composition
« Cartouche » anchored at the bottom right — the document's name, the sheet's, the date, the scale,
« Feuille n / N ».

- **Saving**: « Enregistrer comme modèle » (`drawing.save_template`, the File menu, or a
  presentation's menu in the navigator) writes the active sheet's presentation under its name. A template
  of that name is never written over: the same one is left as it is, another takes the next
  number (« Client 2 »).
- **A new sheet**: a presentation's « + » in the navigator offers a blank sheet, then the templates (Skraft's first,
  the library's by name), one of several sheets offering each in a submenu. The sheet
  (`AddSheetFrom`) takes its paper, grid, border, values and elements; it is named « Feuille n »
  from a template of one sheet, else keeps its name unless the presentation has it.
- **A new presentation**: « Nouvelle présentation » in the navigator offers one from each template
  (`AddPresentationFrom`), under its name (numbered if taken), its sheets keeping theirs.
- **A file opened**: a `.skrafttpl` is put in the library, and makes a sheet in the document shown,
  or a presentation when it holds several sheets.

**A composition comes once**: each carries the name of its source (`Composition::source`, the hash of what a
template keeps of it), and one already in the document — brought before, or the very composition the
template was saved from, unchanged — is used as it is.

## Dimensions

A dimension (`skraft_model::Dimension`, an element) measures the model **through a view**
(`view`): it goes with it (deleted with it, `Drawing::projections_of`) and is drawn where the
view shows what it measures. Its kinds (`DimKind`):

- **Linear** between two points — vertices or **centres** (below) —, a point and a straight
  edge, or two parallel edges — a
  turned face's **silhouette** taken as a straight edge (below) —: to an
  edge, from the point to its foot on the edge's line (`dims::linear_ends`; two edges: from the
  middle of where the first runs beside the second), the edge extended to the foot when it
  falls past its end, always aligned. In a view looking along an axis of its subject (face,
  top, side…), along the sheet's x (horizontal), y (vertical) or between them (aligned — their
  distance on the view's plane). In an **oblique view** (`Frame::oblique`: iso or any
  direction, where a length on the sheet is not the model's) along the subject's x, y or z
  (`Orient::X`…, « Cote selon un axe »: the line along the axis as the sheet shows it) or
  aligned, their true distance; its extension lines along another of the subject's axes
  (`across`; for an aligned one, an axis's part square to it), as a drawing in axonometry has
  them. Its line `offset` millimetres of paper off them (along its extension lines,
  `dims::offset_per`); extension lines 1 mm off the points and 1.5 mm past the line, filled
  arrows (2.5 × 1.2 mm), the value above the line (the document's units, with their symbol
  when the document shows it). **Arrows and text where they fit** (`dims::linear_drawn`): the
  arrows inside while the line holds them both and 1 mm, else outside its extension lines
  pointing in, the line passing each by two arrows; the text in the middle while it fits
  between them (1 mm each side), else after them on the line extended, under it — after in
  its reading direction (right, or up). Its width is estimated, 0.55 of its height per
  character (`dims::text_width`, the PDF placing it alike). A dimension may say where
  (`Dimension::place`: before, middle, after; `Dimension::arrows`: inside, outside; « Texte »
  and « Flèches » in its entity info), automatic when it does not (not written in the file).
  A **diameter** one (`diameter`) runs between a cylinder's two silhouettes, aligned across
  them, its text « Ø 24 »: the diameter of a rod seen from its side, without an end view.
- **In a perspective view**, as in an oblique one (`dims::Sight::oblique`): along the subject's
  axes or aligned in true length, angles as the model has them. A view maps its subject onto the
  sheet in homogeneous points (`dims::Sight`: parallel along its frame at its scale, or from its
  eye), a direction of the model having its point where its lines meet — at infinity in
  parallel (`Sight::toward`). A linear dimension's line goes through its points' middle moved
  `offset` along the extension lines there (`Sight::local`: the view's directions about a
  point, the perspective's derivative), towards its axis's vanishing point; each extension line
  towards its axis's (`dims::linear_feet`): the dimension converges with the model, its text
  and arrows at their paper size. Parallel, the same construction gives the sheet's fixed
  directions. A dimension with a point behind the eye is not drawn (`DimShape::unseen`), its
  entity info saying « hors champ ».
- **Radius** or **diameter** of a circular edge seen face on: the text at `at` from the
  centre; « R 20 », « Ø 40 ». Seen neither face on nor edge on (an ellipse: in perspective, in
  an oblique view, slanted in a face view; `dims::face_on`, `edge_on`): a leader from the text
  to the circle's point seen the nearest its way from the centre, its arrow there. A whole circle: a line from the centre (across for a diameter) to
  the text, its arrow on the circle. An arc: a leader from the text along its radius, its arrow
  on the arc — no line to the centre, which a flat arc's puts far off the sheet. Its text
  stays on a radius that meets the arc (the whole one, in one edge or several:
  `Document::find_arc`), on either side of the centre: put past the arc's ends, it slides along
  the nearest end's (`dims::on_radius`; kept there once let go, `dims::settled`). **Why:** a
  leader that is not along a radius does not show what it measures, and a tip off the arc points
  at nothing (issue #89). Or of a
  **straight edge along a cylinder** — a round seen across its axis, in any view (`topo`'s
  `edge_cylinder`: a cylinder face beside it, its axis along it, or a cone of no angle, as the
  kernel gives a round blended again; not a seam) —: that cylinder's, the text at `at` from the
  edge's point picked, a leader to it, its arrow there. A whole cylinder seen from its side has
  no such edge: « Diamètre » takes its silhouette, and makes a linear diameter dimension.
- **Rise** of an arc (`Rise`, « Flèche d'arc », issue #89): from the middle of its chord to its own
  (`EdgeShape::rise`), of the whole arc the edge picked is of, the edges that go on from it on the
  same circle gathered (`Solid::edge_arc`, `Document::find_rise`); a whole circle has none. Its value
  is the true length in any view. It is drawn as an aligned linear dimension whose extension lines go
  along the chord (`dims::rise_ends`), the chord's from the arc's end on the line's side, not across
  the arc. Its offset goes towards the sheet's right or up, whichever it goes the most, so that it
  does not depend on the way the kernel turns the arc; `orient` keeps the way its line went when
  placed, for what moves it without the view at hand (`ElementKind::dragged`). **Why** a tool, not
  the middles of edges picked by the linear one: the middle of a chord is nothing of the model, and
  from an arc's end to its middle only a chord along the sheet's axes gives the rise — an aligned
  dimension there gives another length, which looks right.
- **Chamfer**: the size of the chamfer an edge bounds, in any view, « 10 × 45° », a leader from
  the text at `at` to the edge's point picked. Read from the record (`edge_chamfer`): of the
  edge's faces, a plane strip between two planes along two parallel straight edges, slanting to
  both (neither square to it nor in its plane) — the narrowest when both faces are —; across
  it, the corner where the two planes meet, each leg from it to the strip (`ChamferSize`: its
  legs, the corner's angle). Written as its longer leg and its angle to that face when that
  angle is a whole number of degrees (equal legs on a square corner: 45°; a distance and an
  angle), else as its two legs, « 7 × 4 » (`dims::chamfer_text`). A plane strip slanting
  between two planes is taken for a chamfer however it was made (a hexagonal prism's side).
- **Running** (`Run`): several points from one origin, on one line ([below](#running-dimensions)).
- **Note** (`Note`): a text at the end of an arrow, either typed or what the machining there is
  ([below](#notes)).
- **Angle** between two straight edges as the view shows them (in an oblique view, as the
  model has them: the corner of a cube, 90°): an arc about where they meet
  through `at`, its arrows on the edges' lines (extended to it), each along its chord one arrow
  long so that its base sits on the arc however large (`arc_arrow`), the value in degrees.

**Text height**: a dimension's own (`Dimension::text`, « Taille » in its entity info: one of
ISO 3098's 1.8, 2.5, 3.5, 5, 7, 10 mm, or « Mise en plan »), else the drawing's
(`Drawing::dim_text`, « Texte des cotes » in the document's entity info, `SetDimText`), else
3.5 mm (`DIM_TEXT_MM`); 0.5 to 50 mm. The arrows follow it (2.5 × 1.2 mm for 3.5 mm), the
extension lines' gap and overrun stay.

**Silhouettes**: a cylinder or a cone (`topo::Turned`, `Solid::face_turned`: its axis, its
radius and slope, its extent along the axis — the same `face_span` as a stretch's —, the angles
its loops cover) seen in a parallel view shows two straight lines along its axis where its
surface turns away from the eye (`Turned::silhouettes`: its normal square to the view), each
kept where the face covers its angle (a round's or a notch's half cylinder, one or none), none
seen end on. Exact, from the record, along the view's direction: a parallel view's only — in
perspective they depend on the eye, and are not offered —; a perspective view of a dimension
made before draws them as the parallel one would. A dimension anchored on a silhouette
(`Entity::Face`, `Found::Silhouette`) reads it as the view sees it now (`Found::line`): the one
nearest the point picked.

**Centres** (`topo::Centre`, `Solid::centres`, `Entity::Centre`): a circle's or an arc's (its
arcs gathered: a circle the kernel cuts in two is one centre), and a **regular polygon**'s — a
loop of a planar face of 3 sides or 5 and more, all straight and alike, its corners alike from
their middle (`topo::regular_polygons`, the 3D inferences' owner too,
[Inferences](../tools/inferences.md#exact-geometry)): a regular prism's ends, a hexagonal
mortise. A linear dimension takes one as a vertex: two holes' distance between their axes, a
regular prism's radius from its centre to a corner (issue #60). Offered in any view, seen edge
on too (its point in the middle of a line). A square is left out: every box's face would offer
its centre.

**Anchors** (`Anchor`): a vertex, an edge, a turned face or a centre of a part placed in the view's subject — its chain
of occurrences from the subject, its part —, with **the names of the faces around it** when the
part's shape has names (`Part::face_names`: a single positive body, a leaf named by its
recipe — a profile's sides and caps — or a composition or node by its map; a part of several
bodies, the map the kernel gave with its shape,
[Names beside the caches](../model/bodies.md#body-nodes); decision 0042) and the point
picked, in the part's axes. Found again (`Document::find`) as the model is now: among the
vertices, edges or turned faces carrying those names (each face's tags met by one of the
candidate's faces; a centre's, the faces of its circle's or polygon's edges), the one nearest the point — so a dimension follows its corner through a stretch —; a
tag matching another of the same face whose path of bodies ends with its own, or the other way
round (`same_face`): a round or a chamfer made since wraps the body in a node, putting the
node's id before its faces' names, and a dimension made before still finds its corner, as
one made inside the node once it is undone;
without names, the nearest of its kind within a hundredth of the part's size plus 0.1 mm.
Not found (the part gone, a name lost, nothing near): an **orphan**, drawn in red where its
point was, its value « ? », the entity info saying so; it is deleted and drawn again (no
reattaching yet). The topology is read from the record (`skraft_kernel::topo`: vertices,
the faces around a vertex or an edge, an edge's line or circle, a turned face's silhouettes,
the centres), no kernel.

**Tools** (the ribbon's « Coter » group, `SheetTool::Linear` / `Radius` / `Diameter` /
`Rise` / `Angle` / `Chamfer`; `Run` and `Note` have sections of their own, [below](#running-dimensions)): the pointer snaps, within 8 points, on the vertices and centres (linear; none near, its straight
edges and silhouettes — after an edge, one parallel to it as the view shows them, as the model has them in an
oblique view, not on its line) or edges (radius, diameter: a circle not seen edge on, its normal placed
in the subject's axes, or a straight edge along a cylinder not seen end on; diameter: a
cylinder's silhouette too, the other one found across it, `Document::silhouette_across`;
rise: an arc not seen edge on;
angle: a straight
edge; chamfer: an edge of a chamfer — the record read for the edges within reach only) of a view right in
the level open — of those seen at one place (an iso view's corner in front of the one behind
it, a face view's front and back edges), the nearest the eye; in a view whose style draws no
hidden lines (*Rendered*, *Hybrid*), only what its visible lines show, told by the edge each
one draws (`ViewLines::sources`), not by where it lies: an edge where its own visible line passes,
a vertex where one of its edges' does, a centre while one of its edges' is drawn, a silhouette where a visible line drawing none passes
(it names no face: told by where it lies), within 0.2 mm of paper — an edge behind a face running
along a visible line, a corner behind it lying on one, are not picked (`sheet::Visible`, made once per lines; the
lines asked for then, a *Rendered* view's too, nothing picked in it until they come) —, a vertex marked as an end, a centre as a centre ([Snapping](#snapping)), an edge drawn over in orange (each view's vertices, edges and silhouettes on the sheet made
once, `ViewData::snaps`; the point where a whole circle seen face on closes is not a vertex to pick: on a small
hole it would be taken in place of the center); a click picks it — the second pick in the first's view, the first
kept marked (`pick_mark`) and a linear one's vertex joined to the pointer, or to the vertex
under it or its foot on the edge under it, by a dashed line —; then the dimension follows the pointer, a linear one's line
snapped as its handle's ([Handles](#handles); the lines taken once the points are picked,
`SheetState::dim_lines`) and a click places it on the sheet, picked, the tool
going on. A linear dimension is horizontal when the pointer is past the points' span along y,
vertical past it along x, aligned within it; in an oblique view, along the subject's axis (or
the line through the points) the most across the way the pointer is from them — an axis
rather than the line when both run alike, none the points do not move along —, its extension
lines along the axis the sheet shows the nearest that way, neither end on nor too slanted on
its line (`dims::linear_place`, `linear_across`). Esc drops the picks. A
dimension is moved by a drag (a linear one's line across itself, the others' text or arc) and
deleted as any element. The entity info shows its kind and value, or « Orpheline ». In the
PDF: its lines 0.18 mm, its arrows filled, its text turned with it (`sheet::dim_shape`, the
shapes `dims::shape` gives the sheet and the PDF alike).

### Overall dimensions

« Mettre en plan » puts them on the views it makes ([Parts list](parts-list.md#laying-out)).
`Document::overall_dimension` makes one: along the sheet's x or y, between the farthest points of
what the view shows, its line outside the view's box on the side asked for. It is an ordinary linear
dimension from then on: it can be moved and deleted, and it follows the part.

- **It is anchored to vertices, or to circular edges.** A vertex is preferred; among several, the one
  nearest the dimension line, then nearest the eye.
- **A circular edge gives its far side** (`EdgeShape::farthest`, `dims::far_sides`): the length of a board
  with round ends is measured from one end to the other, whatever its angle. The tools never pick a circular
  edge for a linear dimension: they take its center.
- **Never a wrong value**: when a part may reach farther than its vertices and circular edges say (a
  sphere, a free curve), its exact box is compared, and the dimension is not made if the box goes past them.

### Running dimensions

A run (`DimKind::Run`) places several points along the sheet's x or y from one origin, on a single line.
The origin has a small circle, each point has an arrow, and each value is written along its own extension
line. When two points are close together, their texts move apart (`dims::shape`).

Each extension line starts level with the origin, or from its point when that is nearer the run's line.
When the point is farther away, a fine line goes on to it over the part (`DimShape::fine`): long and dotted,
as a center line (`dims::axis_dashes`), to a center, solid to a vertex or to the near end of an edge. *Why:*
without it, nothing says which hole a value belongs to; as thick as the extension lines, it would read as an
edge of the part.

**Values have no sign** while every point is on the same side of the origin, even when the run goes down
or left. When points are on both sides, the values left of the origin or below it have a minus sign.

**« Cotes cumulées »** (`SheetTool::Run`, `run_tool`) makes one:

- The first click picks the origin, the next ones pick the points: vertices and centers of the same view.
  Clicking a point that is already in the run removes it (`toggle_point`). Clicking away from any point places the line.
- The run is horizontal or vertical depending on where the pointer is (`dims::run_place`). Its line
  snaps to the lines of the sheet's other dimensions, as a linear one does (`snap_line`). These lines are
  read again for each run, because the last one placed is among them.
- **With nothing picked, clicking an existing run takes it up again** (`SheetState::taken`), even when another
  dimension lies over it. Its points can then be added or removed, and its line moved. Esc leaves it as it was.
- An oblique view offers no point: a run follows the axes of the sheet.

With `steps`, a run shows one series of equally spaced holes: « 7 × 32 = 224 ». Only « Mettre en plan »
makes those.

### Notes

A note (`DimKind::Note`) hangs on a vertex, on a center, on an edge or on an outline. On a center, it is
anchored to the circle, so that it can tell which hole it is.

- **With no text of its own, it says what the machining there is** and how many alike the part has:
  « 16 × Ø5 prof. 12 ». It is read again whenever the model changes. A slot is recognized from any
  edge around its floor or its walls (`Hollow::edges`, `rim`), and from any of its corners.
- **With a text, it says that text**, on one or several lines. A text typed over a machining's no longer
  follows the model; clearing the field brings the machining's text back.
- **« Annotation »** (`SheetTool::Note`) picks what it is on, then places the text. Where there is no
  machining, the note starts with a default text, and the entity info is where it is written.
- The leader ends in a line under the text, or over it when the text is below what it points at.

### Machining dimensions

« Encombrement et usinages » in « Mettre en plan » ([Parts list](parts-list.md#laying-out)) adds to a
part's straight views where its machinings are and what they are (`Document::machinings`). The result is
made of runs and notes, which can be edited like any others.

**What is read** (`Solid::hollows`, `crates/kernel/src/hollows.rs`): along the view's direction, from the
B-rep record alone, without the kernel. It finds round holes, grooves, rabbets, pockets, openings and
notches, however they were made: a boolean, a machining body or an imported file. These are not the machinings of a
[DXF or SVG export](../model/projection.md#machinings), which come from the part's bodies.

- **Where**: one run across the view and one up it, from its bottom left corner. A hole is placed by its
  center, a slot by its side nearest that corner, a notch by both its sides, because it is part of the outline.
- **Series**: three holes or more in line at an equal step count as one series. The run gives the first
  hole, and a line closer to the view gives the step: « 7 × 32 = 224 ».
- **What**: one note for each sort of machining, however many there are. A notch or a rectangular opening
  has no note, since its sides are already dimensioned.
- **Edges of the part**: the side views only show what goes into the edges, because the first view already
  shows what goes into the face.

**Never a wrong value.** What cannot be recognized or anchored is left out. The limits:

- Only rectangular notches are read.
- A sheet that shows several parts only gets overall dimensions.
- A hole added later changes the count in its note, but it is not added to the run. The part has to be laid out
  again, or the run taken up by hand.

### Center lines

« Traits d'axe », in a view's entity info (`View::centre_lines`), draws the axes of its round holes
(`sheet/centre_lines.rs`): a cross on a hole seen from its end, and a line along a hole seen from its
side when the view draws hidden lines. They extend 1.5 mm past the hole. Axes that touch are joined into a single line,
so a row of holes close together has one axis. The strokes and their dashes are the same on screen and in the PDF.

An isometric or perspective view shows none. « Mettre en plan » turns them on in the straight views when it
dimensions the machinings.

## PDF

« Exporter en PDF » (`drawing.export_pdf`, the ribbon's « Présentation » group and the File menu)
writes **the active sheet's presentation** as a PDF (`pdf::drawing_pdf`, with `krilla`), then asks where to
save it (a download on the web), named after the document, and after the presentation when the
document has several (« Table - Client.pdf »). A field without a value would be printed as it is
written: a warning names them (`pdf::missing_fields`). It is done at the next frame, where
the GPU is at hand (`App::pdf_asked`), or once the document's textures are ready, so that a
picture never prints a material's plain colour in their place: past 0.3 s a window shows how far
they are, « Annuler » (or Esc) giving up the export, as does leaving the document. Once written, its toast offers « Ouvrir »: the system's
application for PDFs opens it (`Act::Open`: `open`, `explorer`, `xdg-open`; desktop only).
« Imprimer » (`drawing.print`, Cmd+P, beside it) makes the same PDF and hands it to the system's
printing ([Printing](../io/printing.md)).

- **A page per sheet** of the presentation, at its paper's size (points: 72 a
  25.4 mm), the sheet's millimetres (y up) turned into the page's (y down); its border, then what
  it shows through its occurrences (`Drawing::placed`), each drawn in its container's axes under
  its occurrences' transform; what is hidden left out.
- **Views**: their picture (*Rendered*, *Hybrid*) drawn now by the 3D renderer at 200 dpi
  (`Viewport::picture_rgba`: a picture of the frame's size at that resolution, read back from
  the GPU), placed on the frame; their lines (*Lines*, *Visible lines*, *Hybrid*) computed now
  (`sheet::printed`, `LinesJob::run`) and drawn as vectors, each stroke one path, in the inks
  of the screen (`StrokeLook`): the visible ones 0.35 mm, nearly black; the softened tangent
  joins 0.18 mm, grey; the hidden ones (*Lines*) 0.18 mm, grey, dashed 12 / 3 widths
  (`hidden_dash`, the round caps' width taken off each dash and given to each gap, so that they
  show 12 / 3); round caps and joins.
- **Texts**: real text (selectable, searchable), in the app's font (IBM Plex Sans, embedded,
  subset), their fields filled; each line from the bottom up, as on the sheet.
- **Marks and parts lists**: drawn as on the sheet, their texts real text.
- **Lines and rectangles**: 0.25 mm. **Images**: the asset as it is (PNG or JPEG), stretched
  over their rectangle.

## Entity info

In « Mise en plan », the entity info panel shows (`drawing::cards::info`):

- **the view picked**: its type (view, projected view), name (edited), what it shows (the
  model, a component's name, n occurrences); a base view its direction — the standard ones, or
  « Caméra »: the 3D view's camera now, perspective or parallel — and its scale (typed,
  or a standard one; « Sans échelle » in perspective), how far it is exploded (when it shows two parts or more), a projected view its base and side, and its scale (its base's); then whether its frame is automatic and, if so, its margin, its style, its tangent edges, its ground and its border (its line's width);
- **a free element picked**: its type; a text its words (a field of several lines, applied when
  left; « Insérer un champ ») and size (millimetres);
- **a note picked**: its text, in a field of several lines ([Notes](#notes)); a machining's own text is the field's hint;
- **a composition picked** (an occurrence): its name (edited) and its values ([Fields](#fields));
- **whatever is picked, last, its « Position »**, when it has a place of its own (not a projected view, a dimension
  or marks): the nine points of its box (`point_grid`), beside its **X** and **Y**, then « Ancrage automatique »
  ([The point an element is held by](#the-point-an-element-is-held-by)); then, under it, its **« Rotation »** when it
  can be turned ([Turning an element](#turning-an-element));
- several picked, how many;
- **else the sheet**: its name (edited), its size (A4 to A0) and orientation (landscape,
  portrait), its grid ([Snapping](#snapping)), its **border** (« Bordure », with its margin and line
  width), its values;
- **the presentation** when chosen in the navigator (`SheetState::info`): its name, its
  projection (first-angle « Européenne », third-angle « Américaine »), its values;
- **the document**, the navigator's first row: its name and its values.

Each change is one operation (`SetElement`, `SetSheet`, `SetPresentation`, `SetField`,
`SetProps`). Lengths are in the document's unit, shown exactly: on paper, 0.25 mm is no « ~ 0 ».

## Ribbon

The fixed group: Select and Erase (`edit.erase`). Three tabs: « Feuille », what is laid out of the model;
« Annoter », what is added on the views; « Composer », the groups, as in Modelling.

**« Feuille »**. Its group « Présentation »:
« Nouvelle présentation » (`drawing.new_presentation`, blank; from a template, in the
[navigator](#navigator)), « Nouvelle feuille » (`drawing.new_sheet`, on the paper of the sheet
made last, shown), « Exporter en PDF » and « Imprimer ». Its group « Vue »: « Nouvelle vue » (`drawing.add_view`: [the dialog](#choosing-what-a-view-shows), then
a click places its front view, at the largest standard scale (10:1 to 1:5000) fitting half the
paper), « Vue projetée » (`drawing.project_view`, checked while its tool runs); the group « Pièces »: « Repères »
(`drawing.add_marks`) and « Nomenclature » (`drawing.add_parts_table`, checked while it is being placed); the group
« Style »: « Arêtes visibles et cachées », « Arêtes visibles », « Rendu », « Hybride »
(`drawing.style_lines`, `_visible_lines`, `_rendered`, `_hybrid`: the views picked, checked when they all have it; `SetElement`, a
`Batch` for several). Zoom extents is not in the ribbon: its shortcut (Shift+Z), the View menu and
the command search keep it.

**« Annoter »**: the groups « Coter » ([Dimensions](#dimensions)) and « Dessiner » ([Free elements](#free-elements)).
**« Composer »**: the group « Organiser » (« Grouper », « Dégrouper », « Rendre unique »).

**Why** three tabs: with the dimension tools, one tab held seven groups and was wider than a laptop's window.

## Driving

Handles ([Control protocol](../control-protocol.md)): `sheet` (the stage), `sheet_paper:<id>`
(a sheet's paper on the board), `sheet_view:<id>` (a view's frame on the active sheet),
`sheet_element:<id>` (another element's box there), `sheet_turn:<id>` (the handle that turns the element picked); in the navigator, `navigator:add_sheet:<id>` (a
presentation's « + ») and its menu's `navigator:menu:blank_sheet`, `navigator:menu:sheet_template:<n>`
(the n-th template), `navigator:menu:sheet_template:<n>:<k>` (its k-th sheet), `navigator:add` and its
menu's `navigator:menu:new_presentation`, `navigator:menu:presentation_template:<n>`; the navigator's
`navigator:document`, `:presentation:<id>`, `:sheet:<id>`, `:element:<id>`, and on an
element's row `:eye:<id>`, `:lock:<id>`, `:up:<id>`, `:down:<id>` (the last three under the
pointer), in an open menu `:menu:<command>`, `:menu:copy`, `:menu:save_template`; in the library `library:<id>`, `:search`, `:grid`,
`:list`, `:purge`, and in an open menu `:menu:place`, `:menu:delete`; in the entity info
`drawing_paper`, `drawing_orientation`, `drawing_border`, `drawing_value:<id>:<n>`, `drawing_field_value:<name>`, `drawing_new_field`;
`drawing_scale` (`:list`, then `:<k>`), `drawing_view_explode` (`:y`, `:z`, `:link`, `:value`), `view_subject`, `marks_text`,
`marks_one_per_part`, `marks_lay_out`, `drawing_groups` (its marks' and parts list's), `drawing_view_border`, `drawing_view_centre_lines`, `drawing_text`, `drawing_anchor:<k>` (the nine points, row by row), `drawing_anchor_automatic`, `drawing_note_text`, `parts_table_by_group`, `parts_table_column:<column>`,
`number_through`; over the view oriented `view_framer`; in the bar of the view selected `view_framer.orient`, `view_framer.dir:<direction>`,
`view_framer.perspective`, `view_framer.show_all`, `view_framer.fit_frame`; `drawing_insert_field`
and its menu's `drawing_field:<field>`. `model.document` shows the drawing.
