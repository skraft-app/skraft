<!-- src: 185c50c3c001 -->
# Bent parts

<!-- src: 2714cb45d500 -->
A part bent from a sheet is listed as the sheet you cut to make it. Its length, width and thickness
are those of the flat sheet, before bending. The part therefore joins the group of the other parts
of the same thickness, and their [cutting diagram](cutting-diagram.md). A blue icon after the name
identifies a bent part. Hover over the icon to see how much space the part takes up once bent. The
axes of the part still determine which dimension is the length: use [Reorient](reorient.md) to swap
it with the width.

<!-- src: 5982dc9094e0 -->
![A bent panel and a straight panel, both 19 mm thick. The first one is listed with its flat dimensions](../images/en/parts-19-bent.png)

<!-- src: e036f3301b30 -->
The length is measured at mid-thickness, for a part made from a single sheet. If the part is made of
several thin layers glued over a form, enter its [number of layers](glued-layers.md). If
the panel has grooves cut in its back so that it can bend, correct the length with an
[allowance](allowance.md).

<!-- src: bae9124ada1d -->
The cutting diagram marks the part with the same icon and draws it flat, with its cutouts. So do its
[DXF and SVG files](export-diagram.md):

<!-- src: dd8d306f8cbe -->
- **Solid lines** show what you can machine in the flat sheet, before bending: a hole drilled square
  to the surface, or a groove that follows the curve.
- **Hatching or dashed lines** show what you machine or finish after bending. A window cut straight
  through the bent panel does not have square edges once the panel is flat. It is drawn at its
  narrowest, so that there is wood left to trim. A straight groove across the curve does not have
  the same depth everywhere, and ends that are not square to the surface have to be trimmed.

<!-- src: 6fc1725dd38d -->
![A bent panel and its cutting diagram, with the drilled hole in solid lines, and the window, the groove and the ends hatched](../images/en/parts-20-bent-shapes.png)

<!-- src: f17b3ccb1927 -->
Two kinds of parts keep the dimensions of the box around them: a curved part cut out of solid wood,
and a sheet that Skraft cannot lay flat, such as a cone or a closed tube. In the case of the sheet,
the icon tells you so.
