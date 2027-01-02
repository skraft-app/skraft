<!-- src: 70d2b3ebb3a6 -->
# The style of a view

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

<!-- src: 16c59013cdf2 -->
In the same place, check “Border” to draw a line on [the frame](view-settings.md#the-frame) of the view. “Line” sets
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

<!-- src: 6c25bb599b84 -->
## Center lines

<!-- src: 4230235468ff -->
“Center lines”, in the entity info of a view, draws the axis of each hole. You see a cross on a hole
that faces you, and a line along a hole seen from the side if the view shows hidden edges. Isometric
and perspective views do not show center lines.
