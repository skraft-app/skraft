<!-- src: 05259b8253ff -->
# Measure

<!-- src: 9a54e952f974 -->
“Measure” gives the distance between two points, and draws guides: construction lines or
circles, dashed, and guide points, as small crosses, which every tool then snaps to. A guide
helps to place a part or a hole at an exact distance from an edge.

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

<!-- src: c166b95f4c62 -->
To measure, click a point elsewhere than on an edge: a corner, for instance. Bring the mouse onto
the second point: the distance shows, and in the “Measurements” too. Clicking ends the measure
and puts a guide point down at the second point; typing a distance, `250` then Enter, puts it at
that distance from the first, in the direction of the mouse. Escape ends the measure without
putting anything down.

<!-- src: 3ebbf96b5385 -->
![The measure from one corner of the tabletop to the other](../images/en/measure-03-length.png)

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Values are written in the “Measurements”, without clicking anywhere, and Enter applies them
([Typing values](values.md)).

<!-- src: 378db6368115 -->
- **A guide's offset** (“Offset”): `100`, on the side the mouse is.
- **A centred circle's radius** (“Radius”): `40`.
- **A guide point** (“Length”): `250`, from the first point towards the mouse, in “Auto” as in
  “Line”.
- **Right after the guide**: another value makes it again in its place, in a single step to
  undo. For instance, after an offset of `100`, type `150`: the guide moves to 150 from the edge,
  on the same side; a negative value puts it on the other side. A guide point is made again at
  the new distance, in the same direction. A line through two points clicked is not made again:
  nothing is typed for it.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 98301f2155f4 -->
The option shows in the tool's card, under the ribbon, and is kept from one time to the next.

<!-- src: d6d3e5fa6096 -->
![The “Guide” option of “Measure”, numbered as below](../images/en/measure-04-options.png)

<!-- src: b7689f68e17f -->
1. **“Guide”: “Auto”**: depending on what is clicked: parallel to an edge, concentric to an arc;
   elsewhere, a measure and a guide point. It is the default.
2. **“Guide”: “Line”**: parallel to an edge, tangent to an arc, or through two points clicked
   elsewhere; a distance typed puts a guide point alone on it. Started from a vertex, the line
   goes freely towards the mouse; Cmd goes to the parallels of its edges.
3. **“Guide”: “Circle”**: concentric to an arc, or centred on the point clicked elsewhere, the
   mouse giving its radius.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: 2fc9bd6626ae -->
On Mac, Cmd; elsewhere, Alt.

<!-- src: 2ec2abc9b371 -->
| Step | Key | Effect |
|---|---|---|
| Any | Tab | Go to the next “Guide”, even between the two clicks |
| Second click | Cmd, short press | Where several edges or guides cross, or at a vertex, go to the next guide |
| Second click | Escape | Back to the first click |
| Second click | Enter | Apply the value typed |

<!-- src: df9dd4bff770 -->
Where edges or guides cross, each offers its guide: the status bar names the one the click will
take (tangent guide, parallel guide…), and Cmd goes to the next one.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 390624833827 -->
- A guide belongs to what is open when it is drawn: the model, a module, or an open part, whose
  moves it follows. Those of what is open and of everything it holds show in full; the others,
  above or beside it, fade.
- A guide is selected, moved and erased as a part is. “Delete Guides” (“Measure” group) erases at
  once those of what is open and of everything it holds, and “Guides”, in the view bar or the
  [“Command Palette”](palette.md), hides them without erasing them.
- The guide is measured square to its edge; in the void, the mouse is read in the horizontal
  plane of the first point.
- “Point to the side to offset the guide to”: the value typed does not say on which side; bring
  the mouse to that side.
- “The points coincide: no guide”: the second point of a guide through two points, or of a guide
  point, is the first.
- “Point the direction to lay the guide point in”: the mouse is on the first point; move it in
  the direction wanted.
- “The circle would have no radius: no guide”: the offset brings the circle down to its centre.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: e24f025b0379 -->
- [Section Plane](section.md): see inside the parts.
- [Typing values](values.md): units, calculations, lists.
