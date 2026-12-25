<!-- src: 48280d707cc1 -->
# Drawing

<!-- src: 949e60295f87 -->
In the “Drawing” workspace, you lay out the model on sheets for printing: front, top and side views
with dimensions and a title block. Nothing you do here changes the model. A view shows the model as
it is, and is updated when the model changes.

<!-- src: 8fc18122479c -->
## Switching to the Drawing workspace

<!-- src: f14a13cf20f1 -->
Click the first button in the ribbon, labeled with the name of the current workspace, and choose
“Drawing” from the menu.

<!-- src: 5b56732cffae -->
![The workspace menu](../images/en/drawing-01-workspace.png)

<!-- src: cb18e51e90ad -->
The ribbon now has a single tab, “Sheet”, and the 3D view is replaced by a board with all your
sheets laid out on it.

<!-- src: 5378b3192728 -->
![The ribbon of the Drawing workspace](../images/en/drawing-02-ribbon.png)

<!-- src: 7a6ae4fd755a -->
## Presentations and sheets

<!-- src: 057d1325f0fa -->
Sheets are organized into presentations. A presentation is a set of sheets for a particular
audience, such as the workshop or a client, with its own sheet numbers. “New Presentation” creates
one with an A4 landscape sheet. “New Sheet” adds a sheet to the current presentation, in the same
size as its last sheet. You can set the “Size”, “Orientation”, “Grid” and “Border” of a sheet in the
entity info, including the “Margin” and “Line” of the border. In the entity info of a presentation,
“Projection” sets where projected views go: with “First angle”, the top view is below the front
view, and with “Third angle”, it is above.

<!-- src: 462f715c5ffc -->
Only one sheet is active at a time: the sheet you are editing. Click another sheet to make it
active, or double-click it to also fit it in the window. Double-click the empty paper of the active
sheet to fit that sheet in the window, or double-click outside the sheets to fit the whole board.

<!-- src: 333e6883d983 -->
To move around the board, drag with the middle or right mouse button. Use the wheel to zoom toward
the pointer. On a trackpad, slide two fingers to scroll the board in any direction. To zoom, pinch,
or slide two fingers while holding ⌘ (Ctrl on other systems).

<!-- src: 2d937a7c4809 -->
## The navigator

<!-- src: b884a33be284 -->
The “Navigator” lists the document, its presentations, their sheets and everything on them. Click a
sheet to make it active. Click an element to select it: Skraft enters any compositions that contain
it. As in modeling, a colored line along the left edge marks where you are: the document, the active
presentation and sheet, and the compositions you have entered. Double-click a presentation, sheet or
view to rename it, or press F2.

<!-- src: 3239b9a5e8b9 -->
- Drag the row of a sheet to move it to another position or another presentation. Use the copy key
  (Option on a Mac, Ctrl on other systems) to put a copy there instead.
- Drag an element onto the row of another sheet to move it to that sheet. It keeps the same position
  on the paper.
- While you drag a row, move close to the top or bottom of the list to scroll it, or pause on a
  collapsed row to expand it.
- At the end of the row of an element, the eye hides the element, and the padlock locks it so that
  it can no longer be selected (“Lock”). The arrows move it above or below the next element.
- Right-click a presentation for “Save as Template” and “Delete Presentation”, or a sheet for
  “Delete Sheet”.
- Click the “+” at the end of the document's row to create a presentation, either blank (“Blank
  presentation”) or from a [template](annotate.md#sheet-templates). Click the “+” of a presentation
  to add a sheet to it.

<!-- src: 8a26da7f737f -->
## Placing a view

<!-- src: eedd5240b1a2 -->
1. Choose “New View” in the “View” group, then choose what the view shows: the whole model (“The
   model”), or the parts you select in the list. Parts that are selected in the 3D view are already
   selected here.

<!-- src: 27cce4a2cbd1 -->
   ![Choosing what the new view shows](../images/en/drawing-03-picker.png)

<!-- src: c24d955029de -->
2. Click “Place”. The frame of the view follows the pointer on the sheet. Skraft picks the largest
   standard scale that fits in half of the paper.

<!-- src: c3f376a78c4e -->
   ![The view follows the pointer](../images/en/drawing-04-place.png)

<!-- src: 235eea3c079e -->
3. Click to place the view. It is a front view. You can change its direction, scale and name in the
   entity info.

<!-- src: 7e3b1d68599a -->
On the sheet, a view normally shows only its drawing. When you hover over it with the “Select” tool,
a dashed frame appears with the name of the view. When the view is selected, the frame is solid and
shows the name and scale. An empty view always has a pale dashed frame, so that you can find it.

<!-- src: c2b9923053a4 -->
## Projected views

<!-- src: 6c3cdb9beaab -->
Select a base view in parallel projection, then choose “Projected View”. Move the pointer to one
side of the view to preview the view projected on that side, with a dashed frame and aligned with
the base view. Click to place it. Click again to place others, and press Space when you have
finished.

<!-- src: b07de69ebf65 -->
![The top view, below the front view](../images/en/drawing-05-project.png)

<!-- src: 5d9b073839ac -->
A projected view stays aligned with its base view. It follows when you move the base view, and you
can only move it along its own side. It uses the style of its base view. Hidden edges are gray
dashed lines.

<!-- src: a58bdcd9ff96 -->
![Three views of the drilled block](../images/en/drawing-06-views.png)

<!-- src: 9bf827a6fdcf -->
## The style of a view

<!-- src: 72d43a1aa577 -->
Use the “Style” group to change the selected views:

<!-- src: f9fdd8056674 -->
- “Visible and hidden edges”: only edges are drawn, with dashed lines for the hidden edges.
- “Visible edges”: only the edges you can see are drawn. Parts hide whatever is behind them.
- “Rendered”: an image of the parts, as in the 3D view.
- “Hybrid”: the image, with the edges drawn over it.

<!-- src: cbdba1f0e0e9 -->
![The top view in “Hybrid”](../images/en/drawing-07-hybrid.png)

<!-- src: 746fe92f3371 -->
![The left view in “Visible edges” style: the drilled hole is no longer visible](../images/en/drawing-07-visible-edges.png)

<!-- src: b5db9901f389 -->
A view has a white background, which hides anything under it. To see a border, a line or another
view that it overlaps, select “Transparent background” in the entity info of the view. A new
projected view uses the same background as its base view.

<!-- src: 48cecd9acb96 -->
**Tangent edges** are the edges between a round and the faces it joins. They are drawn as thin gray
lines, so that they do not look like sharp edges. A tangent edge seen edge-on is still part of the
outline, and is drawn with a thick line. In the entity info of the view, you can set “Tangent edges”
to “Visible” (drawn like all other edges, including when hidden), “Softened” (the default: thin
lines, with hidden tangent edges left out) or “Hidden”. A new projected view uses the same setting
as its base view.

<!-- src: c4869e5797d2 -->
![The front view of a block with rounded vertical edges: the tangent edges are thin lines](../images/en/drawing-13-tangent-edges.png)

<!-- src: 76c787ebd9ea -->
## Framing a view

<!-- src: d5216a5a5958 -->
Choose “Frame View”, or double-click a view, to adjust what is visible inside its frame. The frame
itself does not move. Drag to rotate the image, and use the wheel to zoom. Drag with the right
button, or slide two fingers on a trackpad, to shift the image. Hold Shift and drag to move the
viewpoint. Use the bar at the bottom to return to a standard direction, in parallel or perspective
projection. “Show All” adjusts the scale to fit the content in the frame, while “Fit Frame” adjusts
the frame to fit the content. Click “Validate” or press Enter to apply the changes, or click
“Cancel” or press Esc to leave the view as it was. On a projected view, “Frame View” opens its base
view.

<!-- src: b913725f65bb -->
A selected view has grips at the corners of its frame. Drag a grip to crop the view without moving
the image. Hold Shift while you drag to change the scale instead: it snaps to the nearest standard
scale.

<!-- src: 8b7006621e8c -->
![The front view, rotated in “Frame View”](../images/en/drawing-08-frame.png)

<!-- src: 532ff67f4d70 -->
## Printing

<!-- src: 1d4d0a37a534 -->
“Export as PDF” saves the current presentation as a PDF file, with one page per sheet. The drawing
is to scale: when printed at 100%, a 1:2 view is half the real size.

<!-- src: a03ad18923e3 -->
“Print” is next to it, and also in the File menu (shortcut Cmd+P on a Mac, Ctrl+P on other systems).
It sends the same PDF to the printer. The system's print dialog opens, with a preview, and lets you
choose the printer, the number of copies and the pages. Sheets larger than the printer's paper are
scaled down to fit. All others are printed at their actual size, and are therefore to scale. In a
web browser, the browser's own print dialog opens. On Linux, the PDF opens in your PDF viewer, and
you print it from there.
