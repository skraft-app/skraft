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

<!-- src: d492a790800b -->
The 3D view is replaced by a board with all your sheets laid out on it. The ribbon has three tabs:

<!-- src: 0a6a6346f607 -->
- “Sheet”: presentations, views and their style, part marks and parts lists.
- “Annotate”: [dimensions, text and shapes](annotate.md).
- “Compose”: group elements to [reuse them elsewhere](annotate.md#compositions).

<!-- src: 5378b3192728 -->
![The ribbon of the Drawing workspace](../images/en/drawing-02-ribbon.png)

<!-- src: 7a6ae4fd755a -->
## Presentations and sheets

<!-- src: a24f62ef9d56 -->
Sheets are organized into presentations. A presentation is a set of sheets for a particular
audience, such as the workshop or a client, with its own sheet numbers. “New Presentation” creates
one with an A4 landscape sheet. “New Sheet” adds a sheet to the current presentation, in the same
size as its last sheet. You can set the “Size”, “Orientation”, “Grid” and “Border” of a sheet in the
entity info, including the “Margin” and “Line” of the border. In the entity info of a presentation,
“Projection” sets where projected views go: with “First angle”, the top view is below the front
view, and with “Third angle”, it is above.

<!-- src: 1ad29ec488bd -->
When you change the “Size” or the “Orientation”, the elements keep their size and scale and are
repositioned on the new paper. You can [choose how](annotate.md#positioning-an-element) for each of them.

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

<!-- src: 67350a47b5e3 -->
1. Choose “New View” in the “View” group, then choose what the view shows. If you do not check
   anything, it shows the whole model. Use [the two lists](#choosing-what-a-view-shows) to keep only
   some of the parts. Whatever is selected in the 3D view is already checked.

<!-- src: 27cce4a2cbd1 -->
   ![Choosing what the new view shows](../images/en/drawing-03-picker.png)

<!-- src: c24d955029de -->
2. Click “Place”. The frame of the view follows the pointer on the sheet. Skraft picks the largest
   standard scale that fits in half of the paper.

<!-- src: c3f376a78c4e -->
   ![The view follows the pointer](../images/en/drawing-04-place.png)

<!-- src: c756a644de69 -->
3. Click to place the view. It is a front view. You can change its direction in [its
   bar](#adjusting-a-view), and its scale and name in the entity info.

<!-- src: 7e3b1d68599a -->
On the sheet, a view normally shows only its drawing. When you hover over it with the “Select” tool,
a dashed frame appears with the name of the view. When the view is selected, the frame is solid and
shows the name and scale. An empty view always has a pale dashed frame, so that you can find it.

<!-- src: db476f8edae0 -->
## Choosing what a view shows

<!-- src: eb2c2ded8962 -->
The dialog has two lists, and the view shows the parts that both lists include:

<!-- src: 45f7c9870e0f -->
- “In the model”: the modules and parts, as in the navigator.
- “Part groups”: the groups of the parts list, by material and dimension. Expand a group to include
  only some of its parts.

<!-- src: 340f5fe0feab -->
For example, check the left cabinet in one list and the 18 mm plywood in the other to show the 18 mm
plywood parts of the left cabinet. A list where nothing is checked does not leave anything out. At
the end of a row, “5 of 11” counts the parts that the other list lets through.

<!-- src: 7f4a38795b7c -->
To show a module without its back panel, check the module, expand it, then uncheck the back panel.

<!-- src: 559d0e6385df -->
The sentence below the lists tells you what the view will show. If you check a module or a group,
the view follows the model: any part you add to it later appears in the view. If you check parts one
by one, the view only ever shows those parts.

<!-- src: a970831f8a94 -->
When you check a single module or a single part, “Along its own axes” shows it straight, while “As
placed” leaves it turned as it is in the model.

<!-- src: 716357785271 -->
To change what a view shows, click “Contents” in its entity info. The dialog opens again.

<!-- src: c2b9923053a4 -->
## Projected views

<!-- src: 69a2b5412773 -->
Select a base view, then choose “Projected View”. Move the pointer to one side of the view to
preview the view projected on that side, with a dashed frame and aligned with the base view. Click
to place it. Click again to place others, and press Space when you have finished.

<!-- src: b07de69ebf65 -->
![The top view, below the front view](../images/en/drawing-05-project.png)

<!-- src: 5d9b073839ac -->
A projected view stays aligned with its base view. It follows when you move the base view, and you
can only move it along its own side. It uses the style of its base view. Hidden edges are gray
dashed lines.

<!-- src: a58bdcd9ff96 -->
![Three views of the drilled block](../images/en/drawing-06-views.png)

<!-- src: d39815ff5bf6 -->
The base view must be a straight view: front, top or another side. You cannot project anything from
a view that is isometric, in perspective or turned by hand. Once a view has projected views, it
stays straight.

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

<!-- src: 6d810dd94714 -->
In the same place, check “Border” to draw a line on [the frame](#the-frame) of the view. “Line” sets
its thickness. The border follows the frame when its size changes.

<!-- src: 48cecd9acb96 -->
**Tangent edges** are the edges between a round and the faces it joins. They are drawn as thin gray
lines, so that they do not look like sharp edges. A tangent edge seen edge-on is still part of the
outline, and is drawn with a thick line. In the entity info of the view, you can set “Tangent edges”
to “Visible” (drawn like all other edges, including when hidden), “Softened” (the default: thin
lines, with hidden tangent edges left out) or “Hidden”. A new projected view uses the same setting
as its base view.

<!-- src: c4869e5797d2 -->
![The front view of a block with rounded vertical edges: the tangent edges are thin lines](../images/en/drawing-13-tangent-edges.png)

<!-- src: bfa40f8be562 -->
### Center lines

<!-- src: 4230235468ff -->
“Center lines”, in the entity info of a view, draws the axis of each hole. You see a cross on a hole
that faces you, and a line along a hole seen from the side if the view shows hidden edges. Isometric
and perspective views do not show center lines.

<!-- src: cbb78ced7854 -->
## Adjusting a view

<!-- src: 8c7cd9242d0a -->
Select a view to display its bar. These buttons take effect right away:

<!-- src: 526261c2df32 -->
- The directions, with the same icons as in the 3D view.
- Perspective or parallel projection.
- “Show All” and “Fit Frame”, when [the frame](#the-frame) is free.

<!-- src: 16374395ffaf -->
If other views are projected from this one, only the straight directions are available, without
perspective. A projected view has no bar, because it follows its base view.

<!-- src: 564769f2e331 -->
### Orienting a view with the mouse

<!-- src: cbc6ec240774 -->
Click “Orient” in the bar to control the view with the mouse. You can also double-click the view, or
choose “Orient View” in the ribbon. The view turns in place, and its projected views, part marks and
dimensions follow. The rest of the sheet fades.

<!-- src: 2f5d35df0c72 -->
![A view turned on the sheet, with its bar and the rest of the sheet faded](../images/en/drawing-08-frame.png)

<!-- src: 1374138c1a4b -->
- Drag on the view to turn it. If it has projected views, it does not turn: dragging moves its
  content within the frame instead.
- Use the wheel to make it larger or smaller.
- Drag with the right button to move its content within the frame.
- Hold Shift and drag to move the viewpoint.

<!-- src: 955b3e3cf29d -->
The other mouse buttons and the trackpad work as they do in the 3D view, according to your
navigation style (see [The view](view.md)). When the pointer is outside the view, the wheel still
zooms the sheet.

<!-- src: 0bf0993bad3b -->
To finish, click “Orient” again, press Enter or Esc, or click outside the view. There is nothing to
confirm, and you can undo each gesture separately. If you double-click a projected view, you orient
its base view.

<!-- src: f13d0250ba36 -->
### The frame

<!-- src: 17086d6a9602 -->
In the entity info of a view, “Frame” is either “Automatic” or “Free”.

<!-- src: 08c9930f0c6e -->
- “Automatic” is the default. The frame always surrounds what the view shows, and adapts when you
  turn or enlarge the view. “Margin” is the space left around the content: 2 mm for a new view.
- “Free” turns the frame into a fixed window. This happens when you drag one of the grips at its
  corners, or when you move its content. Use it to show only a detail.

<!-- src: e95bb6c7a66c -->
In the bar, “Show All” keeps this frame and changes the scale so that everything fits in it. “Fit
Frame” keeps the scale and makes the frame automatic again.

<!-- src: d7afe3a59bfc -->
### The scale

<!-- src: 5f98251aa0d8 -->
The “Scale” of a view changes smoothly when you use the wheel, or when you hold Shift and drag a
grip. To set an exact scale, type it in the entity info ("1:7.5") or choose a standard scale from
the list in the field. The scale you see is always exact. A perspective view has “No scale”.

<!-- src: 1355bf931c84 -->
## Exploding a view

<!-- src: 2e5d616c92e8 -->
“Explode”, in the entity info of a view, moves its parts away from each other to show how they fit
together. The model itself does not change. At 0, the view is not exploded. This setting only
appears if the view shows at least two parts.

<!-- src: bc75e395dec0 -->
![The exploded shelf unit, with its part marks and its parts list](../images/en/layout-03-exploded.png)

<!-- src: 56d1d471c0d2 -->
Click the link at the end of the slider (“Set each axis separately”) to get one slider for each
axis, X, Y and Z. You can then move the parts apart in height only, for example. A bought part or
module stays in one piece.

<!-- src: 382079766d78 -->
A dimension between two parts that have moved apart disappears, because its value would be wrong. It
comes back when “Explode” is at 0.

<!-- src: 7fe819cb4788 -->
## Marking the parts

<!-- src: cf185ddde1ea -->
“Part Marks”, in the “Parts” group, places the number of each part around the selected view, with a
line leading to the part. These are the numbers of the [parts list](parts.md#numbering-the-parts).
They are updated when the model changes.

<!-- src: 15c529fa9b00 -->
![The entity info of part marks](../images/en/layout-04-marks.png)

<!-- src: 55199a5e8fa6 -->
Click a mark to select all the marks of the view. Their entity info has these settings:

<!-- src: 852f17e92102 -->
- “Text”: “Number”, or “Number and name”.
- “One per part”: a single mark for all the instances of a part, instead of one on each of them.
- “Color”: fill the bubble with the color of the material.
- “Groups”: only keep the marks of some groups of the parts list.
- “Size”: the height of the text on paper, 3 mm by default.

<!-- src: 6efe49eede83 -->
Drag a bubble to move it. “Reposition” puts all the bubbles back in their automatic positions.

<!-- src: b574ac246066 -->
If two different parts in the view have the same number, the entity info tells you: “Duplicates”.
Click the button next to it to number the parts continuously through the whole list.

<!-- src: 565097ea5af9 -->
## Placing the parts list

<!-- src: 4e1c6e94dee5 -->
“Parts List”, in the “Parts” group, places a table of the parts shown in the selected view, with the
same numbers as its part marks. Click the sheet to place the top left corner of the table.

<!-- src: bf6a968400fa -->
In its entity info, “Columns” sets which columns appear. “By group” makes one table for each group
of the parts list (a material and its thickness), and “Groups” only keeps some of the groups.

<!-- src: f09d3810e8e3 -->
A view, its dimensions, its part marks and its parts list belong together. When you select one of
them, dashed lines surround the others. “Contents”, in the entity info of any of them, changes the
parts of the view, and all the others are updated.

<!-- src: b43b650b42cc -->
To get a sheet with its views, dimensions, part marks and parts list all at once, start from the
[parts list](parts.md#laying-out).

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
