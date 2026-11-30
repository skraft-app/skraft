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

<!-- src: 99acf8859d7b -->
   ![The outline being drawn](../images/en/prism-02-profile.png)

<!-- src: 406b63c584d3 -->
3. Close the outline: click a point already placed again, double-click, or Enter.
4. Move the mouse up for the thickness and click, or type it: `18`, then Enter.

<!-- src: 71af2f558dab -->
   ![The bracket made: 18 thick](../images/en/prism-03-bracket.png)

<!-- src: 76054e075d56 -->
Sides can be arcs: see “Segment” below, or drag from the last point instead of clicking, which
draws an arc tangent to the side before.

<!-- src: e826c284371b -->
The outline stays editable afterwards: it is the part's profile, found again by opening it.
Drawn in an open part, the prism becomes a solid of it, which adds or removes material ([How
Skraft models](modelling.md)).

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Values are written in the “Measurements”, without clicking anywhere, and Enter applies them
([Typing values](values.md)).

<!-- src: e710efddc24d -->
- **A straight side** (“Length”): `300`, in the mouse's direction from the last point. Or a
  point: `[300;0;0]` in the axes, `<0;60;0>` from the last point.
- **A tangent arc** (“Radius”): its radius, `40`; it turns to the side the mouse goes.
- **A 2-point arc**: the length of its chord (“Length”), then the height of its bulge
  (“Bulge”).
- **The thickness** (“Height”): `18`.
- **The offset** and **the fillet**, at any time: `3x`, `5r`.
- **From a corner**: the distances from the first point to the corner, `20` or `20;30`.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 39a92d288ddf -->
They show in the tool's card, under the ribbon.

<!-- src: 52cbe36b19e8 -->
![The options of the “Prism”, numbered as below](../images/en/prism-04-options.png)

<!-- src: 1728a1936d4e -->
1. **“Offset”**: moves the outline made, not the thickness: positive outwards, negative inwards.
   The outline drawn stays dashed, the outline made shows in a solid line.
2. **“Fillet”**: rounds by a radius the corners between two straight sides, after the offset. A
   corner whose sides are too short for that radius stays sharp.
3. **“Segment”: “Line”**: the next side is straight.
4. **“Segment”: “Tangent Arc”**: the next side is an arc going on from the side before without
   a break, to the point clicked.
5. **“Segment”: “2-Point Arc”**: the next side is a free arc: click its end, then its bulge. It
   snaps to the half circle when it comes near it.
6. **“Reversed”**: new points are added before the first one instead of after the last: the
   outline can grow at both ends.
7. **“Centered Height”**: the thickness spreads as far on either side of the outline.
8. **“From a Corner”**: the first point is measured from the corner nearest the pointer.
9. **“Draw In”**: the prism goes into the assembly of the part aimed at with the first click.
10. **“Eyedropper”**: the prism takes the material of the part aimed at with the first click.
11. **“Name Parts”**: asks for the prism's name as soon as it is made.

<!-- src: 88f32f4634c4 -->
Each outline starts in “Line”: the “Segment” is not kept. The other options are kept from one
time to the next, but “From a Corner”. “Offset”, “Centered Height”, “Draw In”, “Eyedropper” and
“Name Parts” are shared with the other shapes ([Cuboid](cuboid.md)); in an open part, the last
three go away.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: ee1f0a7847f6 -->
On Mac, the copy key is Option and the other key Cmd; elsewhere, Ctrl and Alt.

<!-- src: 88d2b3df6f6b -->
| Step | Key | Effect |
|---|---|---|
| First point | → ← ↑ | Draw across the red, green or blue axis (↑: flat) |
| First point | ↓ | Draw in the plane of the face aimed at |
| First point | Option held | The first point at the centre of the face aimed at |
| First point | Option held, then Shift | The outline of the face aimed at becomes the prism's |
| First point | Cmd | Toggle “From a Corner” |
| Points | → ← ↑ | Lock the side on the red, green or blue axis; ↓ frees it |
| Points | Shift held | Keep the direction offered |
| Points | Shift, short press | Put a guide from the last point towards the pointer |
| Points | Option | Toggle “Reversed” |
| Points | Tab | Go to the next “Segment” |
| Points | drag from the last point | A tangent arc, placed on release |
| Points | double click, or Enter with no value | Close the outline |
| Points | Escape | Drop the arc under way, else take away the last point |
| Height | Shift held, double click | Take the last thickness again |
| Height | Option held | Go up to the first face met |
| Height | Option, short press | Toggle “Centered Height” |
| Height | Escape | Back to the points, all kept |

<!-- src: fc9db4c5650e -->
From three points on, the pointer snaps to a point already placed when it comes near it, and a
click on it closes the outline. It also aligns on the placed points, along the axes.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 7a2db59249bd -->
- The outline's plane is decided by the first points: that of the face aimed at, the ground, or
  the upright plane through the first two; from three points on, it is set. An arrow at the
  first point sets it straight away.
- “At least three points are needed to close the outline”.
- “The outline crosses itself: cannot close it”: two sides cut each other.
- “A tangent arc cannot turn back”: its end is straight behind the side before.
- “This face has edges neither straight nor arcs (ellipse, free curve): not supported”: the face
  taken whole (Option then Shift) has a curved edge that is no arc of a circle.
- “Empty prism: zero height”: the thickness is zero.
- “The offset leaves nothing of the shape”: a negative “Offset” larger than half the outline's
  width.
- “The offset would make the outline cross itself”: the “Offset” would close a notch or pinch a
  neck; one outline cannot become two pieces.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: bb9d019c45c9 -->
- [Cuboid](cuboid.md), [Cylinder](cylinder.md): the simple shapes.
- [Lathe](turn.md): an outline turned about an axis rather than thickened.
- [How Skraft models](modelling.md): parts, solids, profiles.
