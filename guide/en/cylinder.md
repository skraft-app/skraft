<!-- src: 9ab296020664 -->
# Cylinder

<!-- src: a5cea01493af -->
The “Cylinder” draws a round part: a leg, a peg, a dowel. You place the centre of its base, then
give its radius and its height.

<!-- src: 9eca026cba53 -->
Where: the “Build” tab, “Draw” group. Shortcut: C.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: e4f3e5480378 -->
1. Choose “Cylinder”.

<!-- src: 1d8cee028a46 -->
   ![“Cylinder” in the ribbon's “Draw” group](../images/en/cylinder-01-tool.png)

<!-- src: ed4b7264e874 -->
2. Click the centre of the base, on the ground or on a face.
3. Click the rim for the radius, or type it. You can type the radius and the height at once,
   separated by a semicolon: `20;700`, then Enter, for a leg 40 across and 700 high.
4. Otherwise, move the mouse up for the height and click, or type it.

<!-- src: 8b1ac534ad9f -->
   ![The gesture: the centre clicked, the base following the mouse, then 20;700 typed](../images/en/cylinder-04-gesture.png)

<!-- src: c5cdf1444020 -->
   ![A leg 40 across and 700 high](../images/en/cylinder-02-leg.png)

<!-- src: caa4162333bb -->
Like the “Cuboid”, the cylinder is a part, whose length is its largest measure: a leg has its
height for length, and its diameter for width and thickness; a disc wider than high, as a seat,
has its diameter for length and width, and its height for thickness. Drawn in an open part, it
becomes a solid of it, which adds or removes material ([How Skraft models](modelling.md)).

<!-- src: 02f9dffc9918 -->
You can also drag instead of clicking: press at the centre, drag, release at the rim.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Values are written in the “Measurements”, without clicking anywhere, and Enter applies them
([Typing values](values.md)).

<!-- src: eafc303eba64 -->
- **The base** (“Radius”, or “Diameter” depending on the “Measure”): `20`.
- **The base and the height at once**: `20;700`. The cylinder is made straight away.
- **The height** (“Height”): `700`.
- **The offset**, at any time: `3x`.
- **From a corner**: the distances from the centre to the corner, `20` along an edge, `20;30`
  on a face.
- **Right after the cylinder**: another height, `500`, makes it again in its place; `25;500` makes
  its radius (or its diameter) and its height again. It keeps the name just given to it. There is a
  single step to undo.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 7c07cccaa7d3 -->
They show in the tool's card, under the ribbon. All of them, but “From a Corner”, are kept from
one time to the next.

<!-- src: 34a27bc6f1c0 -->
![The options of the “Cylinder”, numbered as below](../images/en/cylinder-03-options.png)

<!-- src: be38116f0317 -->
1. **“Offset”**: makes the radius larger by that length, or smaller when it is negative. The
   circle drawn stays dashed, the cylinder made shows in a solid line.
2. **“Measure”: “Radius”**: the base's length is measured from the centre to the rim.
3. **“Measure”: “Diameter”**: you still click the centre then the rim, but the length shown
   runs from rim to rim through the centre, and what you type is the diameter.
4. **“Centered Height”**: the cylinder spreads as far on either side of the base; the height
   typed is the whole height.
5. **“From a Corner”**: the centre is measured from the corner nearest the pointer: you type its
   distances to that corner.
6. **“Draw In”**: the cylinder goes into the module of the part aimed at with the first click.
7. **“Eyedropper”**: the cylinder takes the material of the part aimed at with the first click.
8. **“Name Parts”**: asks for the cylinder's name as soon as it is made.

<!-- src: 062f80e1f1eb -->
“Offset”, “Centered Height”, “Draw In”, “Eyedropper” and “Name Parts” are shared with the other
shapes that have them ([Cuboid](cuboid.md)). In an open part, the last three go away.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: ee1f0a7847f6 -->
On Mac, the copy key is Option and the other key Cmd; elsewhere, Ctrl and Alt.

<!-- src: 29a4f46cbef5 -->
| Step | Key | Effect |
|---|---|---|
| Centre | → ← ↑ | Draw across the red, green or blue axis (↑: flat) |
| Centre | ↓ | Draw in the plane of the face aimed at |
| Centre | Option held | The centre at the centre of the face aimed at |
| Centre | Option held, then Shift | The disc of the face aimed at becomes the base |
| Centre | Cmd | Toggle “From a Corner” |
| Rim | double click | Take the last height again: the cylinder is made |
| Height | Shift held | Take the last height again |
| Height | Option held | Go up to the first face met |
| Height | Option, short press | Toggle “Centered Height” |
| Any | Tab | Switch from “Radius” to “Diameter”, and back |
| Any | Escape | Go back one step |
| Any | Enter | Apply the value typed |

<!-- src: 5a5cd5888777 -->
The radius snaps to the red, green and blue axes through the centre: it then shows dashed in the
axis's colour. The height snaps to that of a point or of a parallel face aimed at.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 721a00a31e24 -->
- The base lies on the face the centre aims at, or on the ground; it keeps that plane while you
  give the radius.
- “Empty cylinder: a dimension is zero”: the radius or the height is zero; nothing is made.
- “Zero radius”: the radius given is zero.
- “The offset leaves nothing of the shape”: a negative “Offset” larger than the radius.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: a8cde40097f8 -->
- [Cuboid](cuboid.md), [Prism](prism.md): the other shapes, with the same shared options.
- [Regular prism](regular-prism.md): the same gesture, for a hexagonal, octagonal part, or one
  with any number of sides.
- [Lathe](turn.md): for a tapered or moulded leg rather than a straight one.
- [Typing values](values.md): units, calculations, lists.
