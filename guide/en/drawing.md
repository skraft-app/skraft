<!-- src: 48280d707cc1 -->
# Drawing

<!-- src: 949e60295f87 -->
The “Drawing” workspace puts the model on sheets to print: front, top and side views,
dimensioned, with a title block. The model does not change there: a view shows it as it is, and
follows its changes.

<!-- src: 8fc18122479c -->
## Switching to drawing

<!-- src: f14a13cf20f1 -->
The ribbon's first button, which bears the workspace's name, opens the list of workspaces:
choose “Drawing”.

<!-- src: 5b56732cffae -->
![The list of workspaces](../images/en/drawing-01-workspace.png)

<!-- src: cb18e51e90ad -->
The ribbon has a single tab left, “Sheet”, and the 3D view gives way to the board where every
sheet lies.

<!-- src: 5378b3192728 -->
![The drawing's ribbon](../images/en/drawing-02-ribbon.png)

<!-- src: 7a6ae4fd755a -->
## Presentations and sheets

<!-- src: 057d1325f0fa -->
Sheets are gathered into presentations: a set of sheets for someone, the workshop or a client,
numbered on their own. “New Presentation” makes one, with an A4 landscape sheet; “New Sheet” adds
a sheet to the presentation shown, of the size of its last sheet. A sheet's “Size”,
“Orientation”, “Grid” and “Border” (its “Margin”, its “Line”) are set in the entity info. A
presentation's say on which side its projected views go: “Projection” “First angle” (the top
view under the front view) or “Third angle” (above it).

<!-- src: 462f715c5ffc -->
A single sheet is active, the one being edited: a click on another makes it active. A double
click on another sheet makes it active and frames it; on the empty paper of the active sheet, it
frames it; off the sheets, it frames the whole board.

<!-- src: 333e6883d983 -->
To move around the board, drag with the middle or the right button; the wheel zooms towards the
cursor. On a trackpad, sliding two fingers scrolls the board in every direction, and pinching
zooms, as two fingers do with ⌘ (Ctrl elsewhere than on a Mac).

<!-- src: 2d937a7c4809 -->
## The navigator

<!-- src: b884a33be284 -->
The “Navigator” lists the document, its presentations, their sheets and what they hold. A click
on a sheet makes it active; on an element, selects it, entering the compositions that hold it. As
in modeling, a coloured line runs down the left edge beside the active path: the document, the
active presentation and sheet, the compositions you entered. A double click, or F2, renames a
presentation, a sheet or a view.

<!-- src: 3239b9a5e8b9 -->
- A sheet moves by dragging its row, to another place or another presentation; with the copy
  key (Option on Mac, Ctrl elsewhere), a copy goes there instead.
- An element dragged onto another sheet's row goes there, at the same place on the paper.
- While a row is dragged, nearing the top or the bottom of the list scrolls it, and pausing on a
  folded row unfolds it.
- At the end of an element's row: the eye hides it, the padlock locks it (“Lock”: it can no
  longer be selected), and the arrows put it above or under the next one.
- A presentation's menu (right click): “Save as Template” and “Delete Presentation”; a sheet's:
  “Delete Sheet”.
- The “+” at the end of the document's row makes a presentation: blank (“Blank presentation”) or
  from a [template](annotate.md#sheet-templates). A presentation's own “+” adds a sheet to it.

<!-- src: 8a26da7f737f -->
## Placing a view

<!-- src: eedd5240b1a2 -->
1. “New View” (“View” group) asks what the view shows: “The model” whole, or parts ticked in the
   list. The 3D view's selection comes ticked.

<!-- src: 27cce4a2cbd1 -->
   ![What the new view shows](../images/en/drawing-03-picker.png)

<!-- src: c24d955029de -->
2. “Place”: the view's frame follows the pointer on the sheet, at the largest standard scale
   fitting half the paper.

<!-- src: c3f376a78c4e -->
   ![The view follows the pointer](../images/en/drawing-04-place.png)

<!-- src: 235eea3c079e -->
3. Click to put it down. It is a front view; its direction, scale and name change in the entity
   info.

<!-- src: 7e3b1d68599a -->
On the sheet, a view shows only its drawing. With the pointer over it and the “Select” tool
active, its frame appears dashed with its name; selected, its frame is solid, with its name and
its scale. An empty view keeps a pale dashed frame, so that it can be found.

<!-- src: c2b9923053a4 -->
## Projected views

<!-- src: 6c3cdb9beaab -->
“Projected View”, the base view selected, in parallel projection: the pointer on one side of the
view shows, dashed, the view projected to that side, aligned with it. A click puts it down; more
clicks put down others, Space ends.

<!-- src: b07de69ebf65 -->
![The top view, under the front view](../images/en/drawing-05-project.png)

<!-- src: 5d9b073839ac -->
A projected view stays aligned with its base view: moving the base view takes it along, and it
moves only along its side. It takes its base view's style. Hidden edges are dashed grey.

<!-- src: a58bdcd9ff96 -->
![Three views of the drilled block](../images/en/drawing-06-views.png)

<!-- src: 9bf827a6fdcf -->
## A view's style

<!-- src: 72d43a1aa577 -->
The “Style” group changes the views selected:

<!-- src: f9fdd8056674 -->
- “Visible and hidden edges”: the edges alone, hidden ones dashed;
- “Visible edges”: the edges you can see, alone; the parts hide what is behind them;
- “Rendered”: a picture of the parts, as in the 3D view;
- “Hybrid”: the picture, its edges over it.

<!-- src: cbdba1f0e0e9 -->
![The top view in “Hybrid”](../images/en/drawing-07-hybrid.png)

<!-- src: 746fe92f3371 -->
![The left view in “Visible edges”: the drilled hole no longer shows](../images/en/drawing-07-visible-edges.png)

<!-- src: b5db9901f389 -->
A view hides what lies under it, on the paper's white. Ticking “Transparent background”, in its
entity info, lets it show: a frame, a line or another view it overlaps. A projected view takes
its base view's background when it is made.

<!-- src: 48cecd9acb96 -->
**Tangent edges**, between a round and the faces it joins, are drawn thin and grey, so that they
are not mistaken for sharp edges; a tangent edge seen edge-on is still an outline, drawn thick.
“Tangent edges”, in the view's entity info: “Visible” (as the other edges, hidden ones included),
“Softened” (the default: thin, hidden ones left out) or “Hidden”. A projected view takes its base
view's setting when it is made.

<!-- src: c4869e5797d2 -->
![A block with its vertical edges rounded: in the front view, the tangent edges drawn thin](../images/en/drawing-13-tangent-edges.png)

<!-- src: 76c787ebd9ea -->
## Framing a view

<!-- src: d5216a5a5958 -->
“Frame View”, or a double click on a view, shows what it sees behind its frame, which does not
move. Dragging turns the picture, the wheel zooms, the right button (or two fingers on the
trackpad) slides it, Shift and a drag move the point of view; the bottom bar puts it back on a
standard direction, parallel or in perspective. “Show All” fits the scale to what it shows, “Fit
Frame” the frame. “Validate” or Enter changes the view, “Cancel” or Esc leaves it. On a projected
view, “Frame View” opens its base view.

<!-- src: b913725f65bb -->
A selected view has handles at the corners of its frame: dragging them crops it, the picture
staying still; with Shift, they change its scale, to the nearest standard scale.

<!-- src: 8b7006621e8c -->
![The front view turned in “Frame View”](../images/en/drawing-08-frame.png)

<!-- src: 532ff67f4d70 -->
## Printing

<!-- src: 1d4d0a37a534 -->
“Export as PDF” writes the presentation shown to a PDF file, one page per sheet, to scale:
printed at 100 %, a 1:2 measures half the real thing.

<!-- src: a03ad18923e3 -->
“Print”, beside it (shortcut Cmd+P on Mac, Ctrl+P elsewhere, and in the File menu), sends that
same PDF to the printer: the system's print window opens, with the preview and the choice of the
printer, the number of copies and the pages. A sheet larger than the printer's paper is scaled
down to fit; the others are printed at their size, so to scale. In the web browser, it is the
browser's print window; on Linux, the PDF opens in the viewer, which prints it.
