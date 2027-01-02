<!-- src: ff862c6165ab -->
# Part shapes

<!-- src: ec62673819b0 -->
On a sheet, each part is drawn with its true shape: its outline, its cutouts and, in a darker shade,
the holes and grooves that do not go all the way through. The rectangle it is cut from remains
visible around it in a lighter shade. To choose what is drawn, use “Part shapes” under “Display”, in
the “Settings” tab:

<!-- src: 8830d923968d -->
- “Face”: the part seen from above.
- “Back face”: the part turned over, seen from below.
- “Rectangle”: only the rectangle to cut.

<!-- src: 1f88fb9c3035 -->
![A bracket and a drilled board, each drawn inside the rectangle it is cut from](../images/en/parts-15-shapes.png)

<!-- src: 8b31fadea801 -->
Anything that a tool cannot cut from above at a single depth is **hatched, with a dashed outline**:
a slope, a countersink, a round, or a groove or hole in an edge. Hover over the part to see a
tooltip that explains the hatching and gives the depths. The tooltip also warns you when the part is
“Also machined on its other side, not drawn here”. Choose “Back face” to see those machinings.

<!-- src: 3cfc654d8da2 -->
A red triangle in the corner of a part means that the drawing is incomplete. Either some of its
shape could not be read, or some machinings are to be made after its
[layers](glued-layers.md) are glued up. The tooltip tells you which. Check these
machinings in the 3D view.

<!-- src: ae7a20ab2eaa -->
This setting only affects how parts are drawn on screen, in print and in
[DXF and SVG files](export-diagram.md). Parts are always placed according
to their rectangle. If the shape of a part is still being computed, or cannot be computed, its
rectangle is drawn instead.
