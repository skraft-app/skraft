<!-- src: 067df6495b4a -->
# Export as DXF or SVG

<!-- src: 6cdaa7c6647c -->
“Export as DXF” and “Export as SVG” save a flat view of a part, seen from one side. The file
contains its outline and its machinings, organized by depth. Both tools work the same way. Only the
type of file is different:

<!-- src: 6b00ce83e316 -->
- **DXF**: for a CNC machine, or for CAM or CAD software.
- **SVG**: for a laser cutter, a handheld CNC router or drawing software.

<!-- src: 76c2ace89dc3 -->
Where: “Inspect” tab, “Export” group. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: cc1f669e8c3f -->
1. Choose “Export as DXF” or “Export as SVG”.

<!-- src: 41c0b14c1e69 -->
   ![“Export as DXF” and “Export as SVG” in the ribbon's “Export” group](../images/en/export-flat-01-tool.png)

<!-- src: 131910640f48 -->
2. Point to a flat face of a part to choose the side it is seen from. The outline and the machinings
   are drawn on the part, each at its own depth, as they will be in the file.

<!-- src: d9800831c7b3 -->
   ![A panel seen from above, with its outline in blue, its machinings at their depth and their overflows dashed](../images/en/export-flat-02-preview.png)

<!-- src: e70a07528de3 -->
3. Click the face. The system asks you where to save the file, which is named after the part and the
   side: "Part#1 - TOP.dxf".

<!-- src: 7b221d5a405a -->
The tool stays active, so you can export another side or another part.

<!-- src: feed16473a84 -->
The tooltip shows the dimensions of the part from that side, and the number of holes, pockets and
cutouts. The two arrows start at the origin of the file. The red arrow is its X axis and the green
arrow is its Y axis. X follows the length of the part or, if the pointer is near an edge, that edge.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: d550f80cbb33 -->
Type a value to set the “Computed overflow”.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 60948aeedbe1 -->
The options are in the tool's card, below the ribbon. Skraft remembers them for the next time you use
the tool.

<!-- src: 30c3de009c76 -->
![The options of the two tools, numbered as below](../images/en/export-flat-03-options.png)

<!-- src: a9a5f281366b -->
1. **“Origin”: “Corner”**: the origin of the file is the bottom left corner of the outline.
2. **“Origin”: “Part”**: the origin of the file is the origin of the part. In an SVG file, it is
   also marked with a small red triangle, which you can see on the part too. The Shaper Origin uses
   this triangle to place its own origin.
3. **“Computed overflow”**: how far to extend a groove or pocket beyond the edge of the part when it
   was only drawn up to the edge. With 0, it stops at the edge.
4. **“Layers…”**: choose what to include in the file, and on which layers and in which colors.

<!-- src: 1cd98145fd2d -->
### The layers

<!-- src: 1044ecbf5b39 -->
Each machine and each program expects its own layer names, and sometimes its own colors. Click
“Layers…” to set them in a dialog with one row per type of line. DXF and SVG have separate settings
and separate presets.

<!-- src: 52b72297b2d7 -->
![The “Layers” dialog for an SVG file, with the unit at the top, then one row per type of line](../images/en/export-flat-04-layers.png)

<!-- src: 7f4b147e35d2 -->
| Line | What it is | Default layer |
|---|---|---|
| “Outline” | The outer edge of the part | `OUTLINE` |
| “Cutout” | Anything that goes all the way through the part, except drilled holes | `CUTOUT` |
| “Through bore” | A drilled hole that goes all the way through | `BORE_15.0_THROUGH` |
| “Blind bore” | A drilled hole that stops inside the part | `BORE_15.0_11.0` |
| “Pocket” | A groove or any other recess with a flat bottom | `POCKET_11.0` |
| “Relief” | Slopes, countersinks and rounds, which do not have a single depth | `RELIEF` |
| “Text” | The name of the part, in the middle of it | `TEXT` |

<!-- src: 3083e4b86a3b -->
- **The checkbox**: clear it to leave the line out of the file. The line is then no longer drawn on
  the part either. “Text” is not selected by default.
- **“Layer name”**: the “Diameter” and “Depth” badges are replaced by the diameter and depth of each
  machining, so there is one layer for each value. Click the “+” in the field to insert a badge at
  the pointer. You can delete a badge like a letter. Without a badge, all the machinings go on the
  same layer, such as `DOWEL`.
- **“Stroke”**: click the swatch to choose the color, or its cross to remove it.
- **“Fill”**, for SVG only: the color of the inside. Some machines, such as the Shaper Origin, use
  it to determine the type of cut.
- **“Unit”**: the unit of the numbers in the file.
- **“Depths”**, for DXF only: “Flat” puts everything at the same height. “In Z” puts each outline at
  its own depth below the top of the part.

<!-- src: d87624937133 -->
Click “Apply” to use these settings for all documents. If you use several machines, save the
settings for each one in the “Presets” menu, at the top of the dialog.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: f727f17f62bf -->
The alternate key is Cmd on a Mac and Alt on other systems.

<!-- src: 87d1eddef59f -->
| Step | Key | Effect |
|---|---|---|
| Aiming | Tab | Switch to the next “Origin” |
| Aiming | Hold Cmd | Reverse the direction of X |
| Aiming | Hold Shift | Stay on the current face, and use any edge or line, wherever it is, to set X |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 24d4520812c0 -->
- In layer names, accents are removed and spaces become `_`, because some machines do not accept
  them.
- DXF files only have 255 colors. Each stroke uses the closest one.
- **Each machining you draw gives one outline.** Three overlapping holes give three circles. To turn
  them into a single shape, open the part, select all three and [group them](bodies.md).
- **A machining drawn larger than the part keeps its overflow**, shown as magenta dashes. The
  cutting tool goes beyond the edge, just as you drew it. A hole that extends beyond the edge
  remains a full circle. The computed overflow is shown as orange dashes.
- “Point to a flat face”: the pointer is on a curved face.
- “This part cannot be projected from this side”: point to another face of the part.
- “The faces in red could not be read. The outline may be wrong around them”: check these areas of
  the file before you machine the part.
- “An area hollowed out from below is not visible from this side”: this machining cannot be done
  from above, so it is not in the file.
- “The bores in the edges are not visible from this side”: these holes are not in the file.
- “One overflow would cut into the part and is left out”: the pocket stops at the edge.
- “The overflow cannot be negative”: type 0 if you do not want any overflow.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 6dd52b589aae -->
- [Group and ungroup](bodies.md): combine machinings into a single outline.
- [The parts list](parts.md#exporting-the-cutting-diagram-as-dxf-or-svg): export a whole cutting
  diagram, with the parts in position on their sheets.
- [Files and documents](files.md): export the model in 3D.
