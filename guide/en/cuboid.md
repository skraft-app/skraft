<!-- src: 690bef50dfbf -->
# Cuboid

<!-- src: 2e3930da69fc -->
The “Cuboid” draws a rectangular part: a board, a panel, a leg. You draw its base on the ground or
on a face, then give it its height.

<!-- src: 18fdcd08ccac -->
Where: the “Build” tab, “Draw” group. Shortcut: R.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: c9079ba0ed1d -->
1. Choose “Cuboid”.

<!-- src: 1f9cafa6187c -->
   ![“Cuboid” in the ribbon's “Draw” group](../images/en/shelf-01-cuboid-tool.png)

<!-- src: 4f5189dc8502 -->
2. Click the first corner of the base. The base lies on the face aimed at, or on the ground
   when no face is under the pointer.
3. Click the opposite corner, or type its two lengths: `600;400`, then Enter.
4. Move the mouse up for the height and click, or type the height: `18`, then Enter.

<!-- src: 5cdb3c22b300 -->
   ![The gesture: the first corner clicked, the base following the mouse, 600;400 typed, then the height, 18](../images/en/cuboid-03-gesture.png)

<!-- src: 9cb8a9bcff48 -->
   ![A cuboid of 600 × 400 × 18](../images/en/cuboid-01-made.png)

<!-- src: 50597fa354bc -->
The cuboid is a part: it shows in the “Parts list” with its length, its width and its thickness.
Drawn in an open part, it is no new part but a solid of that part, which adds or removes
material ([How Skraft models](modelling.md)).

<!-- src: 7a45aebd0066 -->
You can also drag instead of clicking: press at the first corner, drag, release at the opposite
corner.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 6ea9c057d44c -->
Values are typed without clicking anywhere: they are written in the “Measurements”, at the
bottom right, and Enter applies them.

<!-- src: e05fe03008c6 -->
- **The base** (“Dimensions”): `600;400`; `600=` for a square; `;400` keeps the current length
  and changes the width.
- **The base and the height at once**: `600;400;18`, or `50==` for a cube. The cuboid is made
  straight away.
- **The height** (“Height”): `18`.
- **The offset**, at any time: `3x` (see “Offset” below).
- **The fillet**, at any time: `5r` (see “Fillet” below).
- **From a corner**: the distances to the corner, `20` along an edge, `20;30` on a face.
- **Right after the cuboid**: another height, `30`, makes it again in its place; `600;300` makes
  its base again, the height kept; `600;300;30` both. Its sides stay on the side they were drawn
  on, and it keeps the name just given to it. There is a single step to undo.

<!-- src: e8fc1e8af542 -->
A typed value keeps the gesture's direction: the base spreads on the side the mouse goes. You
can type a calculation: `600-2*18`, or `@/2` for half the current value. Units, calculations
and lists: [Typing values](values.md).

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 667d11ed9836 -->
They show in the tool's card, under the ribbon: the first two are fields, the others buttons
with an icon, lit when the option is on. All of them, but “From a Corner”, are kept from one
time to the next.

<!-- src: a554d4af46a3 -->
![The options of the “Cuboid”, numbered as below](../images/en/cuboid-02-options.png)

<!-- src: 714ad3c45f12 -->
1. **“Offset”**: moves the base's outline, not the height. Positive, the base grows by that
   length on every side; negative, it shrinks. The lengths shown and typed stay those of the
   outline drawn, dashed, and the cuboid made shows in a solid line.
2. **“Fillet”**: rounds the four corners of the base by a radius, after the offset.
3. **“Centered”**: the first click is the centre of the base, not a corner; the lengths typed
   are then the whole lengths.
4. **“Centered Height”**: the cuboid spreads as far on either side of the base; the height typed
   is the whole height.
5. **“From a Corner”**: the first point is measured from the corner nearest the pointer: you
   type its distances to that corner.
6. **“Draw In”**: the cuboid goes into the module of the part aimed at with the first click.
7. **“Eyedropper”**: the cuboid takes the material of the part aimed at with the first click; the
   button takes that material's colour.
8. **“Name Parts”**: asks for the cuboid's name as soon as it is made. Otherwise, the notification
   of the part made offers “Rename”.

<!-- src: a0bdb1ea661b -->
“Offset”, “Centered Height”, “Draw In”, “Eyedropper” and “Name Parts” are shared with the other
shapes that have them: set in one, they are set in the others. In an open part, the last three
go away: what you draw there is a solid of the part, not a new part.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: ee1f0a7847f6 -->
On Mac, the copy key is Option and the other key Cmd; elsewhere, Ctrl and Alt.

<!-- src: aa28e2ce92f7 -->
| Step | Key | Effect |
|---|---|---|
| First corner | → ← ↑ | Draw across the red, green or blue axis (↑: flat) |
| First corner | ↓ | Draw in the plane of the face aimed at |
| First corner | Option held | The first point at the centre of the face aimed at |
| First corner | Option held, then Shift | The whole face aimed at becomes the base |
| First corner | Cmd | Toggle “From a Corner” |
| Opposite corner | arrows | Lock the base's plane |
| Opposite corner | Option | Toggle “Centered” |
| Opposite corner | double click | Take the last height again: the cuboid is made |
| Height | Shift held | Take the last height again |
| Height | Option held | Go up to the first face met |
| Height | Option, short press | Toggle “Centered Height” |
| Any | Escape | Go back one step |
| Any | Enter | Apply the value typed |

<!-- src: e82c8419ba9a -->
The opposite corner snaps to the square when it comes near it. The height snaps to that of a
point or of a parallel face aimed at.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 0f1a6122e354 -->
- The base follows what the pointer aims at: the first click on a face puts it on that face; on
  a slanted edge, its sides follow the edge; an opposite corner taken right above the first one
  stands the base upright.
- “Empty cuboid: a dimension is zero”: a length or the height is zero; nothing is made.
- “Empty base: choose an opposite corner”: the opposite corner is the first corner.
- “Empty base: two lengths are needed”: a single length was typed for the base.
- “Fillet too large: at most half the short side of the base made”: reduce the “Fillet”.
- “The offset leaves nothing of the shape”: a negative “Offset” larger than half the base's
  width.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: cf933553faa5 -->
- [Cylinder](cylinder.md), [Regular prism](regular-prism.md), [Prism](prism.md),
  [Lathe](turn.md): the other shapes, with the same shared options.
- [How Skraft models](modelling.md): parts, solids, copies.
- [Stretching](stretch.md): change a cuboid's length afterwards.
