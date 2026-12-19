<!-- src: 95d07e3da74f -->
# Regular prism

<!-- src: d109666f1a0b -->
The “Regular prism” draws a part whose base is a regular polygon: a hexagonal leg, an octagonal
post, a triangular wedge. You place the centre of its base, click a corner or the middle of a
side, then give its height. The number of sides is an option: 6 to start with.

<!-- src: a8d0fdb6deea -->
Where: the “Build” tab, “Draw” group, between “Cylinder” and “Prism”. No shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: f5ed5af227e1 -->
1. Choose “Regular prism”.

<!-- src: 9be2a47afce0 -->
   ![“Regular prism” in the ribbon's “Draw” group](../images/en/regular-prism-01-tool.png)

<!-- src: 80992f55102b -->
2. Click the centre of the base, on the ground or on a face.
3. Click a corner: the polygon turns with the mouse. Or type the radius, from the centre to the
   corner; with the height at once, separated by a semicolon: `30;450`, then Enter, for a
   hexagonal coffee table leg 60 from corner to corner and 450 high.
4. Otherwise, move the mouse up for the height and click, or type it.

<!-- src: ca9d4c8a53d8 -->
   ![The gesture: the centre clicked, the hexagon following the mouse, then 30;450 typed](../images/en/regular-prism-03-gesture.png)

<!-- src: d55a456910a7 -->
   ![A hexagonal leg 450 high](../images/en/regular-prism-04-leg.png)

<!-- src: f80d5e36c818 -->
The regular prism is a part like any other: its length is its height, its width and its
thickness those of its base. Its outline stays editable afterwards, by opening the part
([Editing a profile](profile.md)); moving a corner makes it irregular. Drawn in an open part, it
becomes a solid of it, which adds or removes material ([How Skraft models](modelling.md)).

<!-- src: c6a60ed109f8 -->
### Measuring across flats

<!-- src: 82269cc02bef -->
A hexagonal leg or nut is often measured from one side to the other, “across flats”. With
“Point” on “Middle”, the point clicked is the middle of a side; with “Measure” on “Diameter”, the
length typed runs from a side to the opposite side. Here, an octagonal post 80 across flats, its
edges rounded by a “Fillet” of 4: `8s`, `4r`, then the centre and `80;300`.

<!-- src: 60496cbdbc20 -->
![The hexagonal leg and, beside it, an octagonal post 80 across flats, its edges rounded](../images/en/regular-prism-05-flats.png)

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Values are written in the “Measurements”, without clicking anywhere, and Enter applies them
([Typing values](values.md)).

<!-- src: 2a1cc1581da7 -->
- **The base**: `30`. What it measures depends on the “Measure” and the “Point”, which the
  “Measurements” box recalls: “Radius”, “Diameter”, “To flat” or “Across flats”.
- **The base and the height at once**: `30;450`. The prism is made straight away.
- **The height** (“Height”): `450`.
- **The number of sides**, at any time: `8s`, from 3 to 999.
- **The fillet**, at any time: `4r`.
- **The offset**, at any time: `3x`.
- **From a corner**: the distances from the centre to the corner, `20` along an edge, `20;30`
  on a face.
- **Right after the prism**: another height, `400`, makes it again in its place; `35;400` makes
  its base and its height again. It keeps the name just given to it, in a single step to undo.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 7c07cccaa7d3 -->
They show in the tool's card, under the ribbon. All of them, but “From a Corner”, are kept from
one time to the next.

<!-- src: 4dbcdcb706a9 -->
![The options of the “Regular prism”, numbered as below](../images/en/regular-prism-02-options.png)

<!-- src: a3c58354ac13 -->
1. **“Sides”**: the polygon's number of sides, from 3 to 999.
2. **“Offset”**: moves the sides out by that length, or in when it is negative. The polygon
   drawn stays dashed, the one made shows in a solid line.
3. **“Fillet”**: rounds every corner by that radius.
4. **“Measure”: “Radius”**: the base's length is measured from the centre to the point clicked.
5. **“Measure”: “Diameter”**: twice that, through the centre: from corner to corner, or from side
   to side.
6. **“Point”: “Corner”**: the point clicked is a corner.
7. **“Point”: “Middle”**: the point clicked is the middle of a side.
8. **“Centered Height”**: the prism spreads as far on either side of the base; the height typed
   is the whole height.
9. **“From a Corner”**: the centre is measured from the corner nearest the pointer: you type its
   distances to that corner.
10. **“Draw In”**: the prism goes into the module of the part aimed at with the first click.
11. **“Eyedropper”**: the prism takes the material of the part aimed at with the first click.
12. **“Name Parts”**: asks for the prism's name as soon as it is made.

<!-- src: 6a1dc053a67f -->
“Offset”, “Centered Height”, “Draw In”, “Eyedropper” and “Name Parts” are shared with the other
shapes that have them ([Cylinder](cylinder.md)). In an open part, the last three go away.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: ee1f0a7847f6 -->
On Mac, the copy key is Option and the other key Cmd; elsewhere, Ctrl and Alt.

<!-- src: 57957d81f485 -->
| Step | Key | Effect |
|---|---|---|
| Centre | → ← ↑ | Draw across the red, green or blue axis (↑: flat) |
| Centre | ↓ | Draw in the plane of the face aimed at |
| Centre | Option held | The centre at the centre of the face aimed at |
| Centre | Option held, then Shift | The disc of the face aimed at gives the base: its rim goes through the corners, or through the middle of the sides |
| Centre | Cmd | Toggle “From a Corner” |
| Rim | double click | Take the last height again: the prism is made |
| Height | Shift held | Take the last height again |
| Height | Option held | Go up to the first face met |
| Height | Option, short press | Toggle “Centered Height” |
| Any | Tab | Switch from “Radius” to “Diameter”, and back |
| Any | Escape | Go back one step |
| Any | Enter | Apply the value typed |

<!-- src: 24a2182ef465 -->
The point on the rim snaps to the red, green and blue axes through the centre: it then shows
dashed in the axis's colour, and the polygon has a corner, or the middle of a side, on that
axis. The height snaps to that of a point or of a parallel face aimed at.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 22d1547292e1 -->
- The part's axes follow those of the drawing: a hexagon drawn with a corner on the red axis has
  its width from corner to corner, along that axis.
- “Empty prism: a dimension is zero”: the base or the height is zero; nothing is made.
- “Zero radius”: the length typed for the base is zero.
- “The offset leaves nothing of the shape”: a negative “Offset” that brings the sides in as far
  as the centre.
- “Fillet too big: less than the distance from the centre to a flat”: a fillet that large would
  leave no side; the step stays there, so you can reduce it.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 91ee917b6e68 -->
- [Cylinder](cylinder.md): the same gesture, for a round part.
- [Prism](prism.md): a free outline, drawn point by point.
- [Editing a profile](profile.md): moving the corners and the sides, rounding afterwards.
- [Typing values](values.md): units, calculations, lists.
