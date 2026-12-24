<!-- src: 067df6495b4a -->
# Export as DXF or SVG

<!-- src: 6cdaa7c6647c -->
“Export as DXF” and “Export as SVG” save a part seen from one side, flat: its outline and its
machinings, sorted by depth. The two tools are used the same way; only the file changes:

<!-- src: 6b00ce83e316 -->
- **DXF**: for a CNC, a CAM or a CAD program;
- **SVG**: for a laser cutter, a handheld CNC or a drawing program.

<!-- src: 76c2ace89dc3 -->
Where: the “Inspect” tab, “Export” group. No shortcut by default.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: cc1f669e8c3f -->
1. Choose “Export as DXF” or “Export as SVG”.

<!-- src: 41c0b14c1e69 -->
   ![“Export as DXF” and “Export as SVG” in the ribbon's “Export” group](../images/en/export-flat-01-tool.png)

<!-- src: 131910640f48 -->
2. Aim at a flat face of a part: the part is seen from that side. The outline and the machinings are
   drawn on it, each at its depth, as they will be in the file.

<!-- src: d9800831c7b3 -->
   ![A board seen from above: its outline in blue, its machinings at their depth, their overflows dashed](../images/en/export-flat-02-preview.png)

<!-- src: e70a07528de3 -->
3. Click: the system asks where to save the file. It bears the part's name and the side's,
   "Part#1 - TOP.dxf".

<!-- src: 7b221d5a405a -->
The tool stays on, for another side or another part.

<!-- src: feed16473a84 -->
The tip gives the part's dimensions from that side and counts its bores, its pockets and its
cutouts. The two arrows show the file's zero: the red one its X axis, the green one its Y axis. X
follows the part's length; near an edge, it follows the edge.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: d550f80cbb33 -->
A typed value sets the “Computed overflow”.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 60948aeedbe1 -->
They show in the tool's card, under the ribbon, and are kept from one time to the next.

<!-- src: 30c3de009c76 -->
![The options of both tools, numbered as below](../images/en/export-flat-03-options.png)

<!-- src: a9a5f281366b -->
1. **“Origin”: “Corner”**: the file's zero is at the outline's bottom left corner.
2. **“Origin”: “Part”**: the file's zero is at the part's origin. An SVG also carries a small red
   triangle there, shown on the part too: the Shaper Origin puts its own origin on it.
3. **“Computed overflow”**: how far to extend, past the edge, a groove or a pocket drawn only up to
   the edge. At 0, it stops at the edge.
4. **“Layers…”**: choose what the file holds, on which layers and in which colours.

<!-- src: 1cd98145fd2d -->
### The layers

<!-- src: 1044ecbf5b39 -->
Each machine and each program expects its own layer names, sometimes its own colours. “Layers…” opens
a box to set them, one row per kind of line. The DXF and the SVG each have their own settings and
their own presets.

<!-- src: 52b72297b2d7 -->
![An SVG's “Layers” box: the unit, then one row per kind of line](../images/en/export-flat-04-layers.png)

<!-- src: 7f4b147e35d2 -->
| Line | What it is | Layer to start with |
|---|---|---|
| “Outline” | The part's edge all round | `OUTLINE` |
| “Cutout” | What goes right through the part and is no bore | `CUTOUT` |
| “Through bore” | A bore from one side to the other | `BORE_15.0_THROUGH` |
| “Blind bore” | A bore that stops inside the part | `BORE_15.0_11.0` |
| “Pocket” | A groove or another flat-bottomed hollow | `POCKET_11.0` |
| “Relief” | The slopes, the countersinks and the rounds, which have no single depth | `RELIEF` |
| “Text” | The part's name, at its middle | `TEXT` |

<!-- src: 3083e4b86a3b -->
- **The check box**: unticked, the line is not in the file, and is no longer drawn on the part. “Text” is
  unticked to start with.
- **“Layer name”**: the “Diameter” and “Depth” badges are replaced in it by the machining's, one layer
  for each value. The field's “+” puts one at the cursor; it is erased like a letter. Without a badge,
  they all go to the same layer: `DOWEL`.
- **“Stroke”**: click the swatch to choose the colour, its cross to remove it.
- **“Fill”**, for the SVG: the colour of the inside. Some machines, such as the Shaper Origin, read the
  kind of cut from it.
- **“Unit”**: that of the file's numbers.
- **“Depths”**, for the DXF: “Flat”, everything at the same height, or “In Z”, each contour at its depth
  below the part's top.

<!-- src: d87624937133 -->
“Apply” keeps these settings for every document. To go from one machine to another, save them in the
“Presets” menu, at the top of the box.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: f727f17f62bf -->
On Mac, the other key is Cmd; elsewhere, Alt.

<!-- src: 87d1eddef59f -->
| Step | Key | Effect |
|---|---|---|
| Aiming | Tab | Go to the next “Origin” |
| Aiming | Cmd held | Reverse X |
| Aiming | Shift held | Keep the face aimed at, and take an edge or a line anywhere for X |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 24d4520812c0 -->
- In a layer's name, the accents are removed and the spaces become `_`: some machines refuse them.
- A DXF has only 255 colours: each stroke takes the nearest.
- **A machining drawn gives one contour.** Three bores that overlap are three circles. To make a single
  shape of them, open the part, select the three and [group them](bodies.md).
- **A machining drawn larger than the part keeps its overflow**, dashed in magenta: the tool runs past
  the edge, as it was drawn. A bore that runs over stays a whole circle. The computed overflow is dashed
  in orange.
- “Aim at a flat face”: the face aimed at is curved.
- “This part cannot be projected from this side”: aim at another of its faces.
- “The faces in red are not read: the outline may be wrong around them”: check the file at these places
  before machining it.
- “A part hollowed from below is hidden from this side”: this machining is not done from above, it is
  not in the file.
- “The bores in the edges do not show from this side”: they are not in the file.
- “An overflow would cut into the part: it is left out”: the pocket stops at the edge.
- “The overflow cannot be negative”: type 0 to have none.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 6dd52b589aae -->
- [Group and ungroup](bodies.md): join machinings into a single contour.
- [The parts list](parts.md#exporting-the-cutting-diagram-as-dxf-or-svg): export a whole cutting
  diagram, the parts in place on their sheets.
- [Files and documents](files.md): export the model in 3D.
