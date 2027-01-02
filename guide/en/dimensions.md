<!-- src: e191e74227e0 -->
# Dimensions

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
