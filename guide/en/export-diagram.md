<!-- src: 59900ae172c3 -->
# Exporting the cutting diagram as DXF or SVG

<!-- src: a5e9dcc7cdb2 -->
You can export a cutting diagram of sheets for a CNC router, CAM software or a laser cutter. The
files contain the parts in position, with their outlines and machinings.

<!-- src: b2153b4bd032 -->
1. In the title bar of the cutting diagram, click the export icon (“Export the cutting diagram”) and
   choose “DXF” or “SVG”.

<!-- src: 57dd50cba16f -->
   ![The menu of the export icon: “PDF”, “DXF” and “SVG”](../images/en/parts-16-export-menu.png)

<!-- src: 47b592d5cc84 -->
2. Choose what to include in the files, and on which layers and in which colors. The dialog is the
   same as for [exporting a part](export-flat.md#all-the-options), and shares the settings and
   presets of the format you chose.

<!-- src: 9163fb448b4f -->
   ![The dialog for exporting the cutting diagram, with one row per type of line](../images/en/parts-17-export-layers.png)

<!-- src: a65cfc39c683 -->
3. Click “Export”.

<!-- src: 3015b0a00f5b -->
Each sheet is exported as a separate file. Identical sheets share one file, with their number in its
name: "Sheet 01 (x2).svg". If there is only one file, you choose where to save it. If there are
several, they are saved to a new folder in the location you choose. In the browser, they are bundled
in a zip file.

<!-- src: de9f2141b0e3 -->
The table has three more rows than for a single part:

<!-- src: 71e7170205ec -->
| Line | What it is | Default layer |
|---|---|---|
| “Sheet” | The edge of the sheet | `SHEET` |
| “Offcuts” | The offcuts kept | `OFFCUT` |
| “Cuts” | The saw cuts, each drawn as a line along its center | `CUT` |

<!-- src: 7723b3fc7712 -->
“Offcuts”, “Cuts” and “Text” are not selected by default. Here, the text of a part is its mark in
the cutting diagram.

<!-- src: 03b220902666 -->
- **The exported face** is the one selected in [Part shapes](diagram-shapes.md). With “Rectangle”, parts
  are exported without their shape or machinings.
- **“Computed overflow”** sets how far to extend a groove, pocket or cutout beyond the edge of the
  part when it was only drawn up to the edge. It is limited to the spacing between parts, to avoid
  cutting into the next one.
- **A machining drawn farther than the spacing** is stopped there, for the same reason. Only drilled
  holes stay whole.
- **The origin of the file** is the bottom left corner of the sheet.
- **Whatever is hatched in the cutting diagram** goes on the “Relief” layer, separate from what is
  cut flat.
- “Files to check” appears if parts have machinings on the other face, a machining stopped at the
  spacing, a drilled hole that goes past it, or a shape that could not be read, in whole or in part.
- Bars can only be exported as PDF.
