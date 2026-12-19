<!-- src: 0c57280450a4 -->
# Prism

<!-- src: 7c304ef84382 -->
The “Prism” draws a part from a free outline, which is then thickened: a bracket, a gusset, a
corbel, a cut-out leg. You draw the outline point by point, close it, then give it its thickness.

<!-- src: 26d6e550eec9 -->
Where: the “Build” tab, “Draw” group. Shortcut: P.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 11b50dce8867 -->
1. Choose “Prism”.

<!-- src: 496d003dbe13 -->
   ![“Prism” in the ribbon's “Draw” group](../images/en/prism-01-tool.png)

<!-- src: 6abd24d97afe -->
2. Click the first point, then each corner of the outline. A length can be typed too: it goes in
   the mouse's direction. Here, an L-shaped bracket 300 by 300, 60 wide.

<!-- src: 15bf91608dca -->
   ![The gesture: the corners clicked one by one, the outline closed, then the thickness, 18](../images/en/prism-05-gesture.png)

<!-- src: 406b63c584d3 -->
3. Close the outline: click a point already placed again, double-click, or Enter.
4. Move the mouse up for the thickness and click, or type it: `18`, then Enter.

<!-- src: 71af2f558dab -->
   ![The bracket made: 18 thick](../images/en/prism-03-bracket.png)

<!-- src: f5428734b528 -->
The outline stays editable afterwards: it is the part's profile, found again by opening it
([Editing a profile](profile.md)). Drawn in an open part, the prism becomes a solid of it, which
adds or removes material ([How Skraft models](modelling.md)).

<!-- src: 5583307934df -->
### Rounding and bending while drawing

<!-- src: b2962ad29c52 -->
The “Prism” draws straight sides only: you place the corners. The curves come afterwards, while
drawing, from two grips that show on the part already placed, from the third point on, when the
pointer comes near them:

<!-- src: 0584f5bd7a22 -->
- **the round**, inside a corner, sets its fillet: pulling it rounds the corner, bringing it back
  onto the corner makes it sharp; pulled, it snaps where it meets a neighbouring fillet or
  reaches the next corner (a green dot) and where it ends on a guide crossing a side (a red
  cross), as in the Profile tool;
- **the diamond**, in the middle of a side, sets its bulge: pulling it bends the side, bringing it
  back onto the side straightens it.

<!-- src: 1378ebc17b3e -->
A grip is taken by a click and dropped by another, or dragged. Under the pointer, it hides the
side that would follow the pointer: a click will take it, it will not place a point. While it is
held, its value can be typed. Escape lets go of it without changing anything, and the drawing
goes on where it was. A diamond held shows its measure dashed: the chord and the bulge, or the
radius from the arc's centre; the copy key, short press, goes from one to the other.

<!-- src: c70364ac3167 -->
For an ogee moulding, an S curve: draw the zigzag of its tangents, then round its two corners.
The two roundings stay tangent to each other; too large for the side between them, they are
reduced until they meet.

<!-- src: 5b32373c4647 -->
1. Draw the first corners of the zigzag. Here, a moulding 96 by 38.
2. Take a corner's round and type its radius: `40`, then Enter.
3. Place the next corner, then round the second corner the same way.

<!-- src: 8de0e398d844 -->
   ![The ogee's second corner being rounded](../images/en/prism-05-rounding.png)

<!-- src: 2c8e2b1c9cea -->
4. Close the outline, move the mouse up and type the moulding's length: `100`.

<!-- src: 93638be8bc48 -->
   ![The moulding made](../images/en/prism-06-moulding.png)

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Values are written in the “Measurements”, without clicking anywhere, and Enter applies them
([Typing values](values.md)).

<!-- src: 6c1781bfce4a -->
- **A straight side** (“Length”): `300`, in the mouse's direction from the last point. Or a
  point: `[300;0;0]` in the axes, `<0;60;0>` from the last point.
- **A fillet**, its round held (“Fillet”): its radius, `40`.
- **A bent side**, its diamond held (“Bulge”): the height of its bulge, `5`, outwards (negative:
  inwards); or its radius followed by `r`, `40r`. Measured by its radius (“Radius”, after a short
  press on the copy key): the radius alone, `40`.
- **The thickness** (“Height”): `18`.
- **The offset** and **the fillet**, at any time: `3x`, `5r`.
- **From a corner**: the distances from the first point to the corner, `20` or `20;30`.
- **Right after the prism**: another thickness, `22`, makes it again in its place, its outline
  kept. It keeps the name just given to it, in a single step to undo.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 39a92d288ddf -->
They show in the tool's card, under the ribbon.

<!-- src: 52cbe36b19e8 -->
![The options of the “Prism”, numbered as below](../images/en/prism-04-options.png)

<!-- src: 79dbb617994d -->
1. **“Offset”**: moves the outline made, not the thickness: positive outwards, negative inwards.
   The outline drawn stays dashed, the outline made shows in a solid line.
2. **“Fillet”**: rounds every corner by a radius, after the offset. A corner rounded by its round
   keeps its own radius. A fillet too large for its sides is reduced, and its round becomes a
       half moon.
3. **“Reversed”**: new points are added before the first one instead of after the last: the
   outline can grow at both ends.
4. **“Centered Height”**: the thickness spreads as far on either side of the outline.
5. **“From a Corner”**: the first point is measured from the corner nearest the pointer.
6. **“Draw In”**: the prism goes into the module of the part aimed at with the first click.
7. **“Eyedropper”**: the prism takes the material of the part aimed at with the first click.
8. **“Name Parts”**: asks for the prism's name as soon as it is made.

<!-- src: 5ac107f88e0a -->
The options are kept from one time to the next, but “From a Corner”. “Offset”, “Centered
Height”, “Draw In”, “Eyedropper” and “Name Parts” are shared with the other shapes
([Cuboid](cuboid.md)); in an open part, the last three go away.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: ee1f0a7847f6 -->
On Mac, the copy key is Option and the other key Cmd; elsewhere, Ctrl and Alt.

<!-- src: 04090f43704a -->
| Step | Key | Effect |
|---|---|---|
| First point | → ← ↑ | Draw across the red, green or blue axis (↑: flat) |
| First point | ↓ | Draw in the plane of the face aimed at |
| First point | Option held | The first point at the centre of the face aimed at |
| First point | Option held, then Shift | The outline of the face aimed at becomes the prism's |
| First point | Cmd | Toggle “From a Corner” |
| Points | → ← ↑ | Lock the side on the red, green or blue axis; ↓ frees it |
| Points | Shift held | Keep the direction offered |
| Points | Shift, short press | Put a guide from the last point towards the pointer (no grip held) |
| Points | Option | Toggle “Reversed” (no diamond held) |
| Points | click or drag on a round | Round the corner |
| Points | click or drag on a diamond | Bend the side |
| Diamond held | Option, short press | Measure and type the bulge or the radius |
| Points | double click, or Enter with no value | Close the outline |
| Points | Escape | Let go of the grip held, else take away the last point |
| Height | Shift held, double click | Take the last thickness again |
| Height | Option held | Go up to the first face met |
| Height | Option, short press | Toggle “Centered Height” |
| Height | Escape | Back to the points, all kept |

<!-- src: fc9db4c5650e -->
From three points on, the pointer snaps to a point already placed when it comes near it, and a
click on it closes the outline. It also aligns on the placed points, along the axes.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 3217cd1317b6 -->
- The outline's plane is decided by the first points: that of the face aimed at, the ground, or
  the upright plane through the first two; from three points on, it is set. An arrow at the
  first point sets it straight away.
- “At least three points are needed to close the outline”.
- “The outline crosses itself: cannot close it”: two sides cut each other.
- “The outline turns back on itself at a corner of no angle (an arc tangent to its neighbour):
  cannot close it”.
- “Radius too small for this side: at least 20”: a radius typed with `r` on a diamond must be at
  least half the side.
- The rounds and the diamonds only show on sides long enough on screen: on a small outline, zoom
  in.
- “This face has edges neither straight nor arcs (ellipse, free curve): not supported”: the face
  taken whole (Option then Shift) has a curved edge that is no arc of a circle.
- “Empty prism: zero height”: the thickness is zero.
- “The offset leaves nothing of the shape”: a negative “Offset” larger than half the outline's
  width.
- “The offset would make the outline cross itself”: the “Offset” would close a notch or pinch a
  neck; one outline cannot become two pieces.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 2e62716a4774 -->
- [Cuboid](cuboid.md), [Cylinder](cylinder.md), [Regular prism](regular-prism.md): the simple
  shapes.
- [Lathe](turn.md): an outline turned about an axis rather than thickened.
- [Editing a profile](profile.md): moving the corners and the sides, rounding and bending
  afterwards.
- [How Skraft models](modelling.md): parts, solids, profiles.
