<!-- src: 690bef50dfbf -->
# Cuboid

<!-- src: 2e3930da69fc -->
“Cuboid” draws a rectangular part, such as a board, a panel or a leg. Draw its base on the ground
or on a face, then set its height.

<!-- src: 18fdcd08ccac -->
Where: “Build” tab, “Draw” group. Shortcut: R.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: c9079ba0ed1d -->
1. Choose “Cuboid”.

<!-- src: 1f9cafa6187c -->
   ![“Cuboid” in the “Draw” group of the ribbon](../images/en/shelf-01-cuboid-tool.png)

<!-- src: 4f5189dc8502 -->
2. Click the first corner of the base. The base is drawn on the face under the pointer, or on the
   ground if there is no face there.
3. Click the opposite corner, or type the two lengths of the base: `600;400`, then Enter.
4. Move the pointer up to set the height and click, or type the height: `18`, then Enter.

<!-- src: 5cdb3c22b300 -->
   ![Drawing a cuboid: click the first corner, the base follows the pointer, type 600;400, then the height, 18](../images/en/cuboid-03-gesture.png)

<!-- src: 9cb8a9bcff48 -->
   ![A cuboid of 600 × 400 × 18 mm](../images/en/cuboid-01-made.png)

<!-- src: 50597fa354bc -->
The cuboid is a part: it appears in the “Parts list” with its length, width and thickness. If you
draw it inside a part you have opened, it does not become a new part. It becomes a solid of the open
part, and adds or removes material (see [How Skraft models](modelling.md)).

<!-- src: 7a45aebd0066 -->
You can also drag instead of clicking: press at the first corner, drag, and release at the opposite
corner.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 6ea9c057d44c -->
Just start typing: there is no field to click first. The values appear in the “Measurements”, at the
bottom right, and Enter applies them.

<!-- src: e05fe03008c6 -->
- **The base** (“Dimensions”): `600;400`. Type `600=` for a square, or `;400` to keep the current
  length and only change the width.
- **The base and the height at once**: `600;400;18`, or `50==` for a cube. The cuboid is made
  immediately.
- **The height** (“Height”): `18`.
- **The offset**, at any time: `3x` (see “Offset” below).
- **The fillet**, at any time: `5r` (see “Fillet” below).
- **From a corner**: the distances from the corner, `20` along an edge or `20;30` on a face.
- **Right after drawing the cuboid**: type new values to remake it in the same place. `30` changes
  the height, `600;300` changes the base and keeps the height, and `600;300;30` changes both. The
  cuboid still extends in the directions you drew it, and keeps the name you just gave it. There is
  still only one step to undo.

<!-- src: e8fc1e8af542 -->
Typed values follow the direction of the pointer: the base extends toward the side the pointer is
on. You can also type a calculation, such as `600-2*18`, or `@/2` for half the current value. For
units, calculations and lists, see [Typing values](values.md).

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 667d11ed9836 -->
The options are in the tool's card, below the ribbon. The first two are fields. The others are icon
buttons, highlighted when the option is on. Skraft remembers them all for the next time you use the
tool, except “From a Corner”.

<!-- src: a554d4af46a3 -->
![The options of “Cuboid”, numbered as in the list below](../images/en/cuboid-02-options.png)

<!-- src: 714ad3c45f12 -->
1. **“Offset”**: moves the outline of the base in or out, without changing the height. With a
   positive value, the base grows by that length on every side. With a negative value, it shrinks.
   The lengths you see and type are still those of the outline you draw, which is dashed. The actual
   cuboid is drawn with solid lines.
2. **“Fillet”**: rounds the four corners of the base with the given radius, after the offset.
3. **“Centered”**: the first click sets the center of the base instead of a corner. The lengths you
   type are still the full lengths.
4. **“Centered Height”**: the cuboid extends equally on both sides of the base. The height you type
   is the total height.
5. **“From a Corner”**: the first point is measured from the corner nearest the pointer. Type its
   distances from that corner.
6. **“Draw In”**: the cuboid goes into the module of the part under the pointer at the first click.
7. **“Eyedropper”**: the cuboid takes the material of the part under the pointer at the first click.
   The button takes the color of that material.
8. **“Name Parts”**: asks you to name the cuboid as soon as it is made. When this is off, you can
   click “Rename” in the notification that appears for the new part.

<!-- src: a0bdb1ea661b -->
“Offset”, “Centered Height”, “Draw In”, “Eyedropper” and “Name Parts” are shared with the other
shape tools that have them: changing one here changes it there too. The last three disappear inside
a part you have opened, because what you draw there is a solid of that part, not a new part.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: ee1f0a7847f6 -->
On a Mac, the copy key is Option and the alternate key is Cmd. On other systems, they are Ctrl and
Alt.

<!-- src: aa28e2ce92f7 -->
| Step | Key | Effect |
|---|---|---|
| First corner | → ← ↑ | Draw perpendicular to the red, green or blue axis (↑: flat) |
| First corner | ↓ | Draw in the plane of the face under the pointer |
| First corner | Hold Option | Place the first point at the center of the face under the pointer |
| First corner | Hold Option, then Shift | Use the whole face under the pointer as the base |
| First corner | Cmd | Toggle “From a Corner” |
| Opposite corner | Arrow keys | Lock the plane of the base |
| Opposite corner | Option | Toggle “Centered” |
| Opposite corner | Double-click | Reuse the last height and make the cuboid |
| Height | Hold Shift | Reuse the last height |
| Height | Hold Option | Extend to the first face in the way |
| Height | Tap Option | Toggle “Centered Height” |
| Any | Esc | Go back one step |
| Any | Enter | Apply the typed value |

<!-- src: e82c8419ba9a -->
The opposite corner snaps to a square when the base is close to one. The height snaps to the level
of the point or parallel face under the pointer.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 0f1a6122e354 -->
- The position of the base depends on what is under the pointer. If you first click a face, the base
  lies on that face. If you first click a slanted edge, the sides of the base follow the edge. If
  the opposite corner is directly above the first one, the base is vertical.
- “Empty cuboid: one dimension is zero”: one of the lengths or the height is zero, so nothing is
  made.
- “Empty base: choose an opposite corner”: the opposite corner is the same as the first one.
- “Empty base: two lengths are needed”: you only typed one length for the base.
- “Fillet too large: the maximum is half the short side of the base”: reduce the “Fillet”.
- “The offset is too large: nothing is left of the shape”: the “Offset” is negative and larger than
  half the width of the base.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: cf933553faa5 -->
- [Cylinder](cylinder.md), [Regular prism](regular-prism.md), [Prism](prism.md) and
  [Lathe](turn.md): the other shapes, which share the same options.
- [How Skraft models](modelling.md): parts, solids and copies.
- [Stretching](stretch.md): change the length of a cuboid later.
