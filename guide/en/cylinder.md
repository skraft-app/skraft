<!-- src: 9ab296020664 -->
# Cylinder

<!-- src: a5cea01493af -->
“Cylinder” draws a round part, such as a leg, a peg or a dowel. Place the center of its base, then
set its radius and height.

<!-- src: 9eca026cba53 -->
Where: “Build” tab, “Draw” group. Shortcut: C.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: e4f3e5480378 -->
1. Choose “Cylinder”.

<!-- src: 1d8cee028a46 -->
   ![“Cylinder” in the “Draw” group of the ribbon](../images/en/cylinder-01-tool.png)

<!-- src: ed4b7264e874 -->
2. Click the center of the base, on the ground or on a face.
3. Click the edge of the base to set the radius, or type it. You can also type the radius and the
   height at once, separated by a semicolon. For a leg 40 mm in diameter and 700 mm high, type
   `20;700`, then Enter.
4. If you have not typed the height yet, move the pointer up to set it and click, or type it.

<!-- src: 8b1ac534ad9f -->
   ![Drawing a cylinder: click the center, the base follows the pointer, then type 20;700](../images/en/cylinder-04-gesture.png)

<!-- src: c5cdf1444020 -->
   ![A leg 40 mm in diameter and 700 mm high](../images/en/cylinder-02-leg.png)

<!-- src: caa4162333bb -->
Like a “Cuboid”, a cylinder is a part, and its length is its largest dimension. For a leg, the
length is the height, and the width and thickness are the diameter. For a disk that is wider than it
is high, such as a seat, the length and width are the diameter, and the thickness is the height. If
you draw the cylinder inside a part you have opened, it becomes a solid of that part, and adds or
removes material (see [How Skraft models](modelling.md)).

<!-- src: 02f9dffc9918 -->
You can also drag instead of clicking: press at the center, drag, and release at the edge.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Just start typing: there is no field to click first. The values appear in the “Measurements”, and
Enter applies them (see [Typing values](values.md)).

<!-- src: eafc303eba64 -->
- **The base** (“Radius” or “Diameter”, depending on the “Measure”): `20`.
- **The base and the height at once**: `20;700`. The cylinder is made immediately.
- **The height** (“Height”): `700`.
- **The offset**, at any time: `3x`.
- **From a corner**: the distances of the center from the corner, `20` along an edge or `20;30` on a
  face.
- **Right after drawing the cylinder**: type new values to remake it in the same place. `500`
  changes the height, and `25;500` changes the radius (or the diameter) and the height. The cylinder
  keeps the name you just gave it, and there is still only one step to undo.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 7c07cccaa7d3 -->
The options are in the tool's card, below the ribbon. Skraft remembers them all for the next time you
use the tool, except “From a Corner”.

<!-- src: 34a27bc6f1c0 -->
![The options of “Cylinder”, numbered as in the list below](../images/en/cylinder-03-options.png)

<!-- src: be38116f0317 -->
1. **“Offset”**: increases the radius by the given length, or reduces it if the value is negative.
   The circle you draw is dashed, and the actual cylinder is drawn with solid lines.
2. **“Measure”: “Radius”**: the base is measured from the center to the edge.
3. **“Measure”: “Diameter”**: you still click the center, then the edge, but the length shown goes
   from edge to edge through the center, and the value you type is the diameter.
4. **“Centered Height”**: the cylinder extends equally on both sides of the base. The height you
   type is the total height.
5. **“From a Corner”**: the center is measured from the corner nearest the pointer. Type its
   distances from that corner.
6. **“Draw In”**: the cylinder goes into the module of the part under the pointer at the first
   click.
7. **“Eyedropper”**: the cylinder takes the material of the part under the pointer at the first
   click.
8. **“Name Parts”**: asks you to name the cylinder as soon as it is made.

<!-- src: 062f80e1f1eb -->
“Offset”, “Centered Height”, “Draw In”, “Eyedropper” and “Name Parts” are shared with the other
shape tools that have them (see [Cuboid](cuboid.md)). The last three disappear inside a part you
have opened.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: ee1f0a7847f6 -->
On a Mac, the copy key is Option and the alternate key is Cmd. On other systems, they are Ctrl and
Alt.

<!-- src: 29a4f46cbef5 -->
| Step | Key | Effect |
|---|---|---|
| Center | → ← ↑ | Draw perpendicular to the red, green or blue axis (↑: flat) |
| Center | ↓ | Draw in the plane of the face under the pointer |
| Center | Hold Option | Place the center at the center of the face under the pointer |
| Center | Hold Option, then Shift | Use the disk of the face under the pointer as the base |
| Center | Cmd | Toggle “From a Corner” |
| Edge | Double-click | Reuse the last height and make the cylinder |
| Height | Hold Shift | Reuse the last height |
| Height | Hold Option | Extend to the first face in the way |
| Height | Tap Option | Toggle “Centered Height” |
| Any | Tab | Switch between “Radius” and “Diameter” |
| Any | Esc | Go back one step |
| Any | Enter | Apply the typed value |

<!-- src: 5a5cd5888777 -->
The radius snaps to the red, green and blue axes that pass through the center. It is then drawn as a
dashed line in the color of the axis. The height snaps to the level of the point or parallel face
under the pointer.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 721a00a31e24 -->
- The base lies on the face where you place the center, or on the ground. It stays in that plane
  while you set the radius.
- “Empty cylinder: one dimension is zero”: the radius or the height is zero, so nothing is made.
- “The radius is zero”: the radius you entered is zero.
- “The offset is too large: nothing is left of the shape”: the “Offset” is negative and larger than
  the radius.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: a8cde40097f8 -->
- [Cuboid](cuboid.md) and [Prism](prism.md): other shapes, which share the same options.
- [Regular prism](regular-prism.md): drawn the same way, for a part with six, eight or any other
  number of sides.
- [Lathe](turn.md): for a leg that is tapered or has a molded profile, instead of a straight one.
- [Typing values](values.md): units, calculations and lists.
