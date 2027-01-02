<!-- src: e191e74227e0 -->
# Dimensions

<!-- src: dba0c9646716 -->
A dimension measures the model through a view on the sheet. This page covers what all dimensions have in
common. Each tool in the “Dimension” group has its own page:

<!-- src: 0db5da75c671 -->
- [Dimension](dim-linear.md): a length, between two points or two edges.
- [Running Dimensions](dim-run.md): several points from the same origin.
- [Radius](dim-radius.md) and [Diameter](dim-diameter.md): a circle, an arc or a round.
- [Arc Rise](dim-rise.md): how deep the curve of an edge is.
- [Angle](dim-angle.md): the angle between two edges.
- [Chamfer](dim-chamfer.md): the distance and angle of a chamfer.
- [Note](dim-note.md): a text at the end of an arrow.

<!-- src: 152d8b2fc37c -->
Where: “Annotate” tab, “Dimension” group, in the “Drawing” workspace.

<!-- src: 35120914d1d3 -->
## What you can dimension

<!-- src: fab771f5b66a -->
You can only pick what the view shows. In a “Visible and hidden edges” view, this includes the
hidden edges, which are drawn with dashed lines. In a “Visible edges”, “Rendered” or “Hybrid” view,
you can only pick visible vertices, edges and outlines, and the center of a circle or polygon if at
least one of its edges is visible. If an edge is partly hidden, pick it by its visible part.

<!-- src: 3007b9a7954e -->
## In an oblique or perspective view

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

<!-- src: 8baa6518fa38 -->
## The size and position of the text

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

<!-- src: b0b285800955 -->
## Moving a dimension

<!-- src: 3fa5a26790e2 -->
You can select, move and erase a dimension in the same way as a view.

<!-- src: 82402c284335 -->
A selected dimension has a grip. On a linear dimension, it is in the middle of the line: drag it to
move the line closer to what it measures or farther away. On a radius or diameter dimension, the
grip is on the text, and on an angle dimension, it is in the middle of the arc: drag it to move the
text or the arc. When you place or drag a dimension, its line snaps to the line of a nearby parallel
dimension, so that the two line up. Otherwise, it snaps to the grid of the sheet.

<!-- src: d4bb617952a0 -->
While you drag the grip, or right after you release it, you can type a “Distance” in the “Measurements”.
The dimension is placed at that distance, in millimeters on the paper (see
[Typing values](values.md)).

<!-- src: d4eb9f73f0af -->
## When the model changes

<!-- src: 4c74520f7d6b -->
A dimension follows what it measures. If what it measured no longer exists, the dimension turns red with
a “?”, and its entity info says “Orphan”. Delete it and add a new one.

<!-- src: e3d85391e606 -->
When you delete a view, its dimensions are deleted too.
