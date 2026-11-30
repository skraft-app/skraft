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

<!-- src: f89886ed37a2 -->
Sheets are gathered into presentations: a set of sheets for someone, the workshop or a client,
numbered on their own. “New Presentation” makes one, with an A4 landscape sheet; “New Sheet” adds
a sheet to the presentation shown. A sheet's size, orientation and grid are set in the entity
info, and the navigator lists the presentations, their sheets and what they hold.

<!-- src: 51437faff1b4 -->
A single sheet is active, the one being edited: a click on another makes it active.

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

<!-- src: c2b9923053a4 -->
## Projected views

<!-- src: 69a2b5412773 -->
“Projected View”, the base view selected: the pointer on one side of the view shows, dashed, the
view projected to that side, aligned with it. A click puts it down; more clicks put down others,
Space ends.

<!-- src: b07de69ebf65 -->
![The top view, under the front view](../images/en/drawing-05-project.png)

<!-- src: f97966ce2b5c -->
A projected view stays aligned with its base view: moving the base view takes it along, and it
moves only along its side. Hidden edges are dashed grey.

<!-- src: a58bdcd9ff96 -->
![Three views of the drilled block](../images/en/drawing-06-views.png)

<!-- src: 9bf827a6fdcf -->
## A view's style

<!-- src: 72d43a1aa577 -->
The “Style” group changes the views selected:

<!-- src: 205b47dd7bb9 -->
- “Lines”: the edges alone, hidden ones dashed;
- “Rendered”: a picture of the parts, as in the 3D view;
- “Hybrid”: the picture, its edges over it.

<!-- src: cbdba1f0e0e9 -->
![The top view in “Hybrid”](../images/en/drawing-07-hybrid.png)

<!-- src: b5db9901f389 -->
A view hides what lies under it, on the paper's white. Ticking “Transparent background”, in its
entity info, lets it show: a frame, a line or another view it overlaps. A projected view takes
its base view's background when it is made.

<!-- src: 76c787ebd9ea -->
## Framing a view

<!-- src: ed0c921b77aa -->
“Frame View”, or a double click on a view, shows what it sees behind its frame, which does not
move. Dragging turns the picture, the wheel zooms, the right button slides it; the bottom bar puts
it back on a standard direction, parallel or in perspective. “Show All” fits the scale to what it
shows, “Fit Frame” the frame. “Validate” or Enter changes the view, “Cancel” or Esc leaves it.

<!-- src: 8b7006621e8c -->
![The front view turned in “Frame View”](../images/en/drawing-08-frame.png)

<!-- src: 532ff67f4d70 -->
## Printing

<!-- src: 1d4d0a37a534 -->
“Export as PDF” writes the presentation shown to a PDF file, one page per sheet, to scale:
printed at 100 %, a 1:2 measures half the real thing.
