<!-- src: 05259b8253ff -->
# Measure

<!-- src: f5fd7e00c59a -->
“Measure” gives the distance between two points, and draws guides: construction lines or
circles, dashed, which every tool then snaps to. A guide helps to place a part or a hole at an
exact distance from an edge.

<!-- src: a8c76229be0b -->
Where: the “Inspect” tab, “Measure” group. Shortcut: T.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 6e422232caf0 -->
1. Choose “Measure”.

<!-- src: 3ce081a29961 -->
   ![“Measure” in the ribbon's “Measure” group](../images/en/measure-01-tool.png)

<!-- src: 1a62727dea7b -->
2. For a parallel guide, click an edge, elsewhere than at its ends, its middle or its thirds:
   the edge turns magenta.
3. Bring the mouse to the side the guide will go: it follows, its distance to the edge written.

<!-- src: db7b5584a738 -->
   ![The guide follows the mouse, parallel to the edge](../images/en/measure-02-guide.png)

<!-- src: 8fb0108969f9 -->
4. Click to put it down, or type the distance: `100`, then Enter.

<!-- src: 5eb546604b3e -->
To measure, click a point elsewhere than on an edge: a corner, for instance. Bring the mouse onto
the second point: the distance shows, and in the “Measurements” too. Clicking ends the measure,
Escape starts it again.

<!-- src: 3ebbf96b5385 -->
![The measure from one corner of the tabletop to the other](../images/en/measure-03-length.png)

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Values are written in the “Measurements”, without clicking anywhere, and Enter applies them
([Typing values](values.md)).

<!-- src: 893dba60dc23 -->
- **A guide's offset** (“Offset”): `100`, on the side the mouse is.
- **A centred circle's radius** (“Radius”): `40`.
- **A measure** (“Length”): the value shows; typing a length changes nothing in the model.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 98301f2155f4 -->
The option shows in the tool's card, under the ribbon, and is kept from one time to the next.

<!-- src: d6d3e5fa6096 -->
![The “Guide” option of “Measure”, numbered as below](../images/en/measure-04-options.png)

<!-- src: 9913bd476450 -->
1. **“Guide”: “None”**: measure only, wherever you start from.
2. **“Guide”: “Auto”**: depending on what is clicked: parallel to an edge, concentric to an arc;
   elsewhere, a measure. It is the default.
3. **“Guide”: “Line”**: parallel to an edge, tangent to an arc, or through two points clicked
   elsewhere.
4. **“Guide”: “Circle”**: concentric to an arc, or centred on the point clicked elsewhere, the
   mouse giving its radius.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: ee1f0a7847f6 -->
On Mac, the copy key is Option and the other key Cmd; elsewhere, Ctrl and Alt.

<!-- src: 08d5b134d929 -->
| Step | Key | Effect |
|---|---|---|
| Any | Tab | Go to the next “Guide”, even between the two clicks |
| Any | Option, short press | Go to “None”, or back to the last one chosen |
| Second click | Cmd, short press | Where several edges or guides cross, go to the next guide |
| Second click | Escape | Back to the first click |
| Second click | Enter | Apply the value typed |

<!-- src: df9dd4bff770 -->
Where edges or guides cross, each offers its guide: the status bar names the one the click will
take (tangent guide, parallel guide…), and Cmd goes to the next one.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: a557340975f3 -->
- A guide is selected, moved and erased as a part is. “Delete Guides” (“Measure” group) erases
  them all at once, and “Guides”, in the view bar or the [“Command Palette”](palette.md), hides
  them without erasing them.
- The guide is measured square to its edge; in the void, the mouse is read in the horizontal
  plane of the first point.
- “Point to the side to offset the guide to”: the value typed does not say on which side; bring
  the mouse to that side.
- “The points coincide: no guide”: the second point of a guide through two points is the first.
- “The circle would have no radius: no guide”: the offset brings the circle down to its centre.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: e24f025b0379 -->
- [Section Plane](section.md): see inside the parts.
- [Typing values](values.md): units, calculations, lists.
