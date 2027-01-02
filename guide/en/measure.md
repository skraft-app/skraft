<!-- src: bee3f794a78b -->
# Measure Distance

<!-- src: bb22ca64d3c9 -->
“Measure distance” gives you the distance between two points and draws guides. Guides are dashed
construction lines or circles, and guide points marked with small crosses. Once a guide is drawn, every
tool snaps to it. Use guides to place a part or a hole at an exact distance from an edge.

<!-- src: a8c76229be0b -->
Where: “Inspect” tab, “Measure” group. Shortcut: T.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: a759ee2b8b09 -->
1. Choose “Measure distance”.

<!-- src: 6cfd1aeb691e -->
   ![“Measure distance” in the ribbon's “Measure” group](../images/en/measure-01-tool.png)

<!-- src: 1a62727dea7b -->
2. To draw a parallel guide, click an edge anywhere except at its ends, at its midpoint or at the
   points that divide it into thirds. The edge turns magenta.
3. Move the pointer to the side where you want the guide. The guide follows the pointer, and its
   distance from the edge is displayed.

<!-- src: db7b5584a738 -->
   ![The guide follows the pointer, parallel to the edge](../images/en/measure-02-guide.png)

<!-- src: 8fb0108969f9 -->
4. Click to place the guide, or type the distance: `100`, then Enter.

<!-- src: c166b95f4c62 -->
To measure a distance, click somewhere other than along an edge, for example on a corner. Move the
pointer to the second point. The distance appears in the view and in the “Measurements”. Click to
finish and place a guide point at the second point. To place the guide point at an exact distance
from the first point, in the direction of the pointer, type the distance instead: `250`, then Enter.
Press Esc to finish without placing anything.

<!-- src: 3ebbf96b5385 -->
![Measuring from one corner of the tabletop to another](../images/en/measure-03-length.png)

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Just start typing: there is no field to click first. The values appear in the “Measurements”, and
Enter applies them (see [Typing values](values.md)).

<!-- src: 378db6368115 -->
- **The offset of a guide** (“Offset”): `100`, on the side where the pointer is.
- **The radius of a centered circle** (“Radius”): `40`.
- **A guide point** (“Length”): `250`, from the first point toward the pointer. This works in both
  “Auto” and “Line”.
- **Right after drawing a guide**: type another value to replace the guide. There is still only one
  step to undo. For example, after an offset of `100`, type `150` to move the guide to 150 mm from
  the edge, on the same side. A negative value puts it on the other side. A guide point moves to the
  new distance, in the same direction. You cannot adjust a line drawn by clicking two points in this
  way, because it has no typed value.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 98301f2155f4 -->
The option is in the tool's card, below the ribbon. Skraft remembers it for the next time you use
the tool.

<!-- src: be4cd74fe379 -->
![The “Guide” option of “Measure distance”, numbered as below](../images/en/measure-04-options.png)

<!-- src: b7689f68e17f -->
1. **“Guide”: “Auto”**: the guide depends on what you click. An edge gives a parallel guide, and an
   arc gives a concentric one. Anywhere else, you get a measurement and a guide point. This is the
   default.
2. **“Guide”: “Line”**: the guide is parallel to an edge, tangent to an arc or, if you click
   elsewhere, a line through two points. If you type a distance for the second point, you only get a
   guide point. A line that starts from a vertex follows the pointer freely. Press Cmd to switch to
   lines parallel to the edges at that vertex.
3. **“Guide”: “Circle”**: the guide is concentric to an arc or, if you click elsewhere, centered on
   the point you click. The pointer sets its radius.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: 2fc9bd6626ae -->
The alternate key is Cmd on a Mac and Alt on other systems.

<!-- src: 2ec2abc9b371 -->
| Step | Key | Effect |
|---|---|---|
| Any | Tab | Switch to the next “Guide”, even between the two clicks |
| Second click | Tap Cmd | Switch to the next possible guide, at a vertex or where several edges or guides cross |
| Second click | Esc | Go back to the first click |
| Second click | Enter | Apply the value you typed |

<!-- src: df9dd4bff770 -->
Where edges or guides cross, each of them offers its own guide. The status bar tells you which guide
you will get if you click (tangent guide, parallel guide…). Press Cmd to switch to the next one.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 390624833827 -->
- A guide belongs to whatever is open when you draw it: the model, a module or a part. If it belongs
  to a part, it moves with that part. Guides that belong to what is open, or to anything inside it,
  are drawn at full strength. All other guides, from the levels above or alongside, are faded.
- You can select, move and erase a guide like a part. “Delete Guides” (“Measure” group) erases all
  the guides that belong to what is open and to everything inside it. “Guides”, in the view bar or
  the [“Command Palette”](palette.md), hides guides without erasing them.
- A guide is measured at a right angle to its edge. When the pointer is over empty space, its
  position is read in the horizontal plane that contains the first point.
- “Point to the side where you want the guide”: the value you typed does not say which side to use.
  Move the pointer to that side.
- “The two points are the same, so no guide is drawn”: the second point of a line, or the guide
  point, is in the same place as the first point.
- “Point in the direction where you want the guide point”: the pointer is on the first point. Move
  it in the direction you want.
- “The radius of the circle would be zero, so no guide is drawn”: the offset shrinks the circle down
  to its center.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 974b230fb5f5 -->
- [Measure Angle](measure-angle.md): the angle between two edges or two faces, and a guide at a given
  angle.
- [Measure Length](measure-length.md): the length of an edge, and the perimeter of a face.
- [Section Plane](section.md): see inside the parts.
- [Typing values](values.md): units, calculations and lists.
