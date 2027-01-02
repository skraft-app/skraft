<!-- src: b2275020a7a3 -->
# Positioning an element

<!-- src: 2633fd866adc -->
You can position a text, a shape, a view, a parts list or a composition with the mouse, or to the
millimeter in the entity info.

<!-- src: 414b8355e310 -->
## Snapping

<!-- src: e17b4450b77c -->
The pointer snaps to the corners, centers, ends and midpoints of elements and to the vertices of
views. It also snaps to the sheet itself: its corners, the midpoints of its sides and its center,
and the same points on its border. If none of these is close enough, the pointer aligns with them,
and a red or green dotted line appears. You can use this to center a title on the sheet, for
example. Otherwise, the pointer follows the grid of the sheet.

<!-- src: fa413a31f52f -->
The same applies when you move an element: its corners, sides and center snap in the same way.

<!-- src: 089c33b1d398 -->
## The position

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

<!-- src: f55d9da1292d -->
## Turning an element

<!-- src: 1e3fd513c679 -->
Select a single element, then drag the small disk above it. The element turns around its center. The
angle snaps every 15°, and if you hold Shift, it only takes these values. For an exact angle, type it in
the “Measurements”, or in “Rotation” below the position.

<!-- src: 2f3874cefa4b -->
A view turns together with its projected views, its dimensions and its part marks, which cannot be
turned on their own. Lines and circles cannot be turned either. To turn several elements together, group
them into a [composition](compositions.md).

<!-- src: 745676725349 -->
![A view turned by 30° with its dimensions, and the disk above it](../images/en/annotate-16-turn.png)
