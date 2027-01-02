<!-- src: c2a450b9860b -->
# Dimensioning and annotating a sheet

<!-- src: 92b21d6e4d14 -->
On a sheet, dimensions measure the model through the views, while shapes and text are added to the
paper. You can select, move and erase them all in the same way as views.

<!-- src: e27a0ba4e310 -->
## Dimensions

<!-- src: a9cbc0a75ca7 -->
The “Dimension” group, in the “Annotate” tab, has eight tools. With each of them, press Space when
you have finished, or Esc to go back one step.

<!-- src: 104d58ca9ed5 -->
- “Dimension”: click two vertices in a view (a dotted line connects the first one to the pointer),
  then click where you want the dimension. It is horizontal, vertical or aligned, depending on where
  the pointer is. Away from any vertex, the tool picks a straight edge instead. From a vertex to an
  edge, or between two parallel edges, it measures the perpendicular distance, and extends the edge
  with a line if necessary. You can pick the outline of a cylinder or cone seen from the side like a
  straight edge.

<!-- src: 4e2894af2ee0 -->
  ![A dimension between two corners of the front view](../images/en/annotate-01-linear.png)

<!-- src: 0222415ecc9f -->
  You can also pick a center, marked with a pink disk. This can be the center of a circle, an arc or
  a regular polygon (a triangle, a pentagon, a hexagon… but not a square). Between two centers, you
  get the center-to-center distance. From the center of a regular prism to one of its corners, you
  get its radius.

<!-- src: fa4ec6e6d0fa -->
  ![The center-to-center distance from the hole to the post, and the radius of the post](../images/en/annotate-13-centres.png)

<!-- src: e4f34fa1d625 -->
- “Radius” and “Diameter”: click a circular edge, then click where you want the dimension. If the
  circle faces you, the dimension starts from its center. If you see it at an angle, as an ellipse,
  the dimension is at the end of a leader line that points to the circle. These tools also work on a
  round seen from the side, in any view: click one of its straight edges, then click where you want
  the dimension, at the end of a leader line.

<!-- src: 6dd18492630d -->
  “Diameter” also works on a cylinder seen from the side, such as a rod or a handle, so you do not
  need an end view. Click one of its two outlines, then click where you want the dimension. It runs
  from one outline to the other and reads “Ø 24”.

<!-- src: 16b39c3580b3 -->
  ![A rod seen from the side, with its diameter and its distance from the block](../images/en/annotate-12-outline.png)

<!-- src: 1356f76b0f63 -->
- “Arc Rise”: click an arc, then click where you want the dimension. It gives the rise of the arc,
  which is the distance from the middle of its chord to the middle of the arc. Use it to lay out a
  curved rail: the radius of such a rail is several meters, which is no help in the workshop. The
  chord can run in any direction, and the view can be at an angle. A full circle has no rise, and you
  cannot pick an arc seen edge-on.

<!-- src: e0d17e7ccf4d -->
  ![The rise of the curved edge of a rail](../images/en/annotate-14-rise.png)
- “Angle”: click two straight edges, then click where you want the arc.
- “Chamfer”: click an edge of a chamfer, in any view, then click where you want the dimension, at
  the end of a leader line. It shows the distance and the angle of the chamfer, “10 × 45°”. If the
  chamfer has two distances and its angle is not a whole number of degrees, both distances are shown
  instead, “7 × 4”.

<!-- src: 9873cdb44fa9 -->
  ![Dimensions of a round and a chamfer, in the front and top views](../images/en/annotate-08-blends.png)
- “Running Dimensions” and “Note”: see [below](#running-dimensions).

<!-- src: fab771f5b66a -->
You can only pick what the view shows. In a “Visible and hidden edges” view, this includes the
hidden edges, which are drawn with dashed lines. In a “Visible edges”, “Rendered” or “Hybrid” view,
you can only pick visible vertices, edges and outlines, and the center of a circle or polygon if at
least one of its edges is visible. If an edge is partly hidden, pick it by its visible part.

<!-- src: 6ded5f6ce88b -->
A dimension always gives the true measurement, whatever the scale of the view, and is updated when
the model changes. In an isometric view, or any other view from an oblique direction, lengths look
shorter on paper than they are. There, the dimension runs along one axis of the model and its
extension lines along another, depending on where the pointer is (“Axis dimension”). It can also be
aligned. It still gives the true length, and an angle dimension gives the true angle: 90° at the
corner of a cube.

<!-- src: ba01812c5a47 -->
![Dimensions along the axes in an isometric view](../images/en/annotate-07-iso.png)

<!-- src: 2ce0d9c0acad -->
You can dimension a perspective view in the same way, along the axes of the model. The dimensions
follow the perspective: their lines converge toward the same points as the edges, but their text and
arrows keep the same size on the paper. In these views, you cannot pick the outlines of cylinders
and cones. If you switch a view from parallel to perspective, or back, it keeps its dimensions. If a
point of a dimension ends up behind the viewpoint, the dimension is no longer drawn, and its entity
info says “out of view”.

<!-- src: f33b6adf1a65 -->
![The same view in perspective, with its dimensions and the diameter of the hole](../images/en/annotate-09-perspective.png)

<!-- src: 51911dd58e27 -->
The text height of dimensions is set for the whole drawing. Click the name of the document in the
navigator, then change “Dimension text” in the entity info. To give one dimension a different
height, change “Size” in its own entity info. Its arrows are resized to match.

<!-- src: 185d61e40e20 -->
If a dimension is too short for its arrows, they are placed outside and point inward. If the text
does not fit between the arrows, it is written after them, on an extension of the line.

<!-- src: 5534d778dd8b -->
![A 10 mm dimension on the chamfer, with the arrows outside and the text after them](../images/en/annotate-10-short.png)

<!-- src: c04b49d64eea -->
You can change this in the entity info of a linear dimension or an arc rise. “Text” places the text
“Before” its line, in the “Middle” or “After” it, in reading direction (left or right, bottom or
top). “Arrows” places the arrows “Inside” or “Outside”. Choose “Automatic” to let Skraft decide
again.

<!-- src: 8b8f472721c9 -->
![The same dimension, with its text moved before the line](../images/en/annotate-11-place.png)

<!-- src: 82402c284335 -->
A selected dimension has a grip. On a linear dimension, it is in the middle of the line: drag it to
move the line closer to what it measures or farther away. On a radius or diameter dimension, the
grip is on the text, and on an angle dimension, it is in the middle of the arc: drag it to move the
text or the arc. When you place or drag a dimension, its line snaps to the line of a nearby parallel
dimension, so that the two line up. Otherwise, it snaps to the grid of the sheet.

<!-- src: 3b236635ecb5 -->
### Running dimensions

<!-- src: 17230a11dcdb -->
“Running Dimensions” measures several points from the same origin, on a single line. This is handy
for marking out or drilling, because errors do not add up.

<!-- src: 87b0302c6701 -->
1. Click the origin, which is a vertex or a center in a view. A small circle marks it.
2. Click the points to dimension. Click a point again to remove it.
3. Click away from the points to place the line. It is horizontal or vertical, depending on where
   the pointer is, and it snaps to the line of a nearby dimension.

<!-- src: 45cbffb7ba67 -->
To change running dimensions you have already placed, choose the tool and click their line. You can
then add or remove points, and place the line again. Press Esc to leave them as they were.

<!-- src: 113129a17fc0 -->
![Running dimensions being changed to add the right edge of the panel, at 720](../images/en/machinings-03-run.png)

<!-- src: 41f7103855b9 -->
When a point is inside the part, a fine line connects it to its value. The line is a center line if it
leads to a center, and a solid line if it leads to a vertex.

<!-- src: 2718f5e351c2 -->
The values have no sign, unless there are points on both sides of the origin. In that case, the
values on the left or at the bottom are negative. This tool does not work in isometric or
perspective views.

<!-- src: a7a4c22f8239 -->
### Notes

<!-- src: ef3382659361 -->
“Note” writes a text at the end of an arrow. Click what the note is about (a vertex, a center, an
edge or an outline), then click where you want the text.

<!-- src: f939462005ae -->
- On a drilled hole, a groove, a rabbet or a pocket, the note tells you what it is and how many the
  part has, for example "8 × Ø5, 12 deep". It is updated when the model changes.
- Anywhere else, type the “Text” in the entity info. Press Enter to start a new line, and click
  elsewhere to confirm.

<!-- src: b6e344dac4fe -->
![The text of a note, on two lines](../images/en/machinings-04-note-text.png)

<!-- src: 80df83d0dccc -->
![The note on the sheet](../images/en/machinings-05-note.png)

<!-- src: b74780a7eb90 -->
If you replace the text of a machining with your own, it is no longer updated with the model. Clear
the field to restore the text of the machining.

<!-- src: 0f785763846c -->
## Shapes and text

<!-- src: 26b1efecf0d7 -->
Use the “Draw” group to draw on the paper: “Rectangle” (two corners), “Circle” (the center, then a
point on the circle) and “Line” (two ends). Either click each point or draw the shape in a single
drag. You can also type the dimensions, which appear in the “Measurements”. With “Text”, click to
place a text, then enter its content and size in the entity info.

<!-- src: e17b4450b77c -->
The pointer snaps to the corners, centers, ends and midpoints of elements and to the vertices of
views. It also snaps to the sheet itself: its corners, the midpoints of its sides and its center,
and the same points on its border. If none of these is close enough, the pointer aligns with them,
and a red or green dotted line appears. You can use this to center a title on the sheet, for
example. Otherwise, the pointer follows the grid of the sheet.

<!-- src: 0717442bdb03 -->
When a single element is selected, it has grips, shown as small white squares. A rectangle has them
at its corners and at the midpoints of its sides (hold Shift while dragging a corner to keep the
proportions). A line has one at each end. A circle has four, which change its radius, and a text has
one at a corner, which changes its height. Use the small disk above the element to
[turn it](#turning-an-element).

<!-- src: cb0217d037cc -->
A text can contain fields, which are filled in when the sheet is drawn. “Insert Field”, in its
entity info, adds the name of the document, the date, the name or number of the sheet, the number of
sheets or the scale. You can also create a “New field” of your own, for a client's name, for
example. Type its value under “Values” in the entity info of the document, a presentation, a sheet
or an instance of a composition. If the field has a value at several of these levels, the one
closest to the text is used.

<!-- src: 59dfeeaf8672 -->
![A text, with its settings in the entity info](../images/en/annotate-02-text.png)

<!-- src: f61273868292 -->
![The sheet with its dimensions and the beginnings of a title block](../images/en/annotate-03-sheet.png)

<!-- src: 602e7346cb8d -->
## Positioning an element

<!-- src: 5c2724e6ec99 -->
“Position”, at the bottom of the entity info, shows where the selected element is. The element can be
a text, a shape, a view, a parts list or a composition.

<!-- src: ad30d50617f5 -->
![The position and rotation of a composition](../images/en/annotate-15-position.png)

<!-- src: ff4f4fe64b3b -->
The small box shows nine points of the element: its corners, the midpoints of its sides and its
center. One of these points sets the position. “X” and “Y” are the distances between this point and the
same point of the sheet. With the bottom right corner, for example, 10 and 10 put the element 10 mm
from the right edge and 10 mm from the bottom edge. A dotted line on the sheet connects the two points.
When you move the element, this is also the point that snaps to the grid.

<!-- src: 3b34453e20a7 -->
As long as “Automatic anchor” is checked, Skraft chooses this point for you. If the size of the sheet
changes, the element keeps its place in the free space, so anything that was centered stays centered.

<!-- src: c1bed5c82297 -->
Click one of the nine points to anchor the element there. Nothing moves right away, but from then on:

<!-- src: 7b4b8a822b2b -->
- If the size of the sheet changes, the element stays at the same distance from that point of the
  sheet. You can therefore use the same title block, anchored at the bottom right, on A3 and A4 sheets.
- If the size of the element changes, that point stays in place. This is useful for a title made from a
  field that you want to keep centered.

<!-- src: c36cee23df9b -->
Check “Automatic anchor” again to release the element. In either case, scales and sizes do not change
with the size of the sheet.

<!-- src: e4e0b73b5952 -->
### Turning an element

<!-- src: 1e3fd513c679 -->
Select a single element, then drag the small disk above it. The element turns around its center. The
angle snaps every 15°, and if you hold Shift, it only takes these values. For an exact angle, type it in
the “Measurements”, or in “Rotation” below the position.

<!-- src: 226cb28335f8 -->
A view turns together with its projected views, its dimensions and its part marks, which cannot be
turned on their own. Lines and circles cannot be turned either. To turn several elements together, group
them into a [composition](#compositions).

<!-- src: 745676725349 -->
![A view turned by 30° with its dimensions, and the disk above it](../images/en/annotate-16-turn.png)

<!-- src: 680f5828dd1d -->
## Compositions

<!-- src: 880ac4bdeab4 -->
A composition groups elements so that you can reuse them elsewhere, such as a title block that
appears on every sheet. Select the elements, for example by dragging a rectangle around them from
left to right, then choose “Group” (“Compose” tab, “Arrange” group, shortcut G). The composition
appears in the “Library”, and you can drag it from there onto another sheet. To put it in the same
position as its first instance, such as a title block in its corner, choose “Place on the Sheet” in
its menu. To put another copy next to an existing instance, choose “Place a Copy” in the menu of
that instance in the “Navigator”.

<!-- src: e633b85e2e9c -->
You can [position and turn](#positioning-an-element) an instance like any other element. To keep a title
block in its corner when the size of the sheet changes, anchor it to that corner.

<!-- src: fb61ea5e7608 -->
![The composition in the library](../images/en/annotate-04-composition.png)

<!-- src: bed259d59ee2 -->
To open a composition, double-click it, or choose “Edit Composition” in the [“Command
Palette”](palette.md) or in the menu of the instance in the “Navigator”. The rest of the sheet
fades, and any change you make applies everywhere the composition is placed. To leave it, click
outside it or press Esc. If something is selected, the first Esc only clears the selection.

<!-- src: be6794467943 -->
![An open composition](../images/en/annotate-05-edit.png)

<!-- src: 12713b34c3f3 -->
“Make Unique” gives an instance its own copy of the composition, which you can change without
affecting the others. “Ungroup” puts its elements back on the sheet, turned the same way as the
instance was.

<!-- src: 440111251a7e -->
## Sheet templates

<!-- src: 8ba75b97134f -->
“Save as Template” saves the current presentation as a starting point for others. The template
contains its sheets and their compositions, but not the views. The command is in the “File” menu and
in the menu of the presentation in the “Navigator”. When you click the “+” of a presentation in the
navigator, you can choose a “Blank sheet” or a sheet from a template. If a template has several
sheets, they are listed individually. Skraft comes with one template, “A4 with title block”. To
start from a whole template, click the “+” on the document's row, at the top of the “Navigator”.

<!-- src: 41a5214d9bc2 -->
![Choosing a blank sheet or a sheet from a template](../images/en/annotate-06-templates.png)
