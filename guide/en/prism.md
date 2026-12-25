<!-- src: 0c57280450a4 -->
# Prism

<!-- src: 7c304ef84382 -->
“Prism” draws a part from an outline of any shape, such as a bracket, a gusset, a corbel or a shaped
leg. Draw the outline point by point, close it, then give it a thickness.

<!-- src: 26d6e550eec9 -->
Where: “Build” tab, “Draw” group. Shortcut: P.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 11b50dce8867 -->
1. Choose “Prism”.

<!-- src: 496d003dbe13 -->
   ![“Prism” in the “Draw” group of the ribbon](../images/en/prism-01-tool.png)

<!-- src: 6abd24d97afe -->
2. Click the first point, then each corner of the outline. You can also type the length of a side:
   it is drawn toward the pointer. This example is an L-shaped bracket, 300 by 300 mm, with arms 60
   mm wide.

<!-- src: 15bf91608dca -->
   ![Drawing a prism: click the corners one by one, close the outline, then type the thickness, 18](../images/en/prism-05-gesture.png)

<!-- src: 406b63c584d3 -->
3. Close the outline: click a point you have already placed, double-click, or press Enter.
4. Move the pointer up to set the thickness and click, or type it: `18`, then Enter.

<!-- src: 71af2f558dab -->
   ![The finished bracket, 18 mm thick](../images/en/prism-03-bracket.png)

<!-- src: f5428734b528 -->
You can still edit the outline later. It is the profile of the part, and you get back to it by
opening the part (see [Editing a profile](profile.md)). If you draw the prism inside a part you have
opened, it becomes a solid of that part, and adds or removes material (see [How Skraft
models](modelling.md)).

<!-- src: 5583307934df -->
### Rounding corners and bending sides while drawing

<!-- src: b2962ad29c52 -->
“Prism” only draws straight sides: you place the corners. You can add curves without leaving the
drawing, using two kinds of grip. Once you have placed three points, these grips appear on the sides
and corners already drawn when the pointer comes near them:

<!-- src: 0584f5bd7a22 -->
- **The round grip**, inside a corner, sets its fillet. Pull it to round the corner, or bring it
  back to the corner to make it sharp again. As you pull, it snaps where the fillet meets a
  neighboring fillet or reaches the next corner (a green dot), and where it ends on a guide that
  crosses a side (a red cross), as in the Profile tool.
- **The diamond grip**, in the middle of a side, sets its bulge. Pull it to bend the side, or bring
  it back to the side to straighten it.

<!-- src: 1378ebc17b3e -->
Click a grip to pick it up and click again to drop it, or drag it. While a grip is under the
pointer, the next side of the outline is hidden: a click picks up the grip and does not place a
point. While you hold a grip, you can type its value. Press Esc to release it without changing
anything and carry on drawing where you left off. While you hold a diamond, dashed lines show what
is measured: either the chord and the bulge, or the radius from the center of the arc. Tap the copy
key to switch between the two.

<!-- src: c70364ac3167 -->
To draw an ogee molding, which is an S-shaped curve, draw a zigzag along its tangents, then round
its two corners. The two fillets stay tangent to each other. If they are too large for the side
between them, they are reduced until they just meet.

<!-- src: 5b32373c4647 -->
1. Draw the first corners of the zigzag. This example is a molding, 96 by 38 mm.
2. Pick up the round grip of a corner and type its radius: `40`, then Enter.
3. Place the next corner, then round this second corner the same way.

<!-- src: 8de0e398d844 -->
   ![Rounding the second corner of the ogee](../images/en/prism-05-rounding.png)

<!-- src: 2c8e2b1c9cea -->
4. Close the outline, move the pointer up and type the length of the molding: `100`.

<!-- src: 93638be8bc48 -->
   ![The finished molding](../images/en/prism-06-moulding.png)

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Just start typing: there is no field to click first. The values appear in the “Measurements”, and
Enter applies them (see [Typing values](values.md)).

<!-- src: 6c1781bfce4a -->
- **A straight side** (“Length”): `300`, from the last point toward the pointer. You can also type
  a point: `[300;0;0]` along the axes, or `<0;60;0>` relative to the last point.
- **A fillet**, while you hold its round grip (“Fillet”): its radius, `40`.
- **A bent side**, while you hold its diamond (“Bulge”): the height of the bulge, `5`, outward (or
  inward if negative). You can also type its radius followed by `r`: `40r`. If you have tapped the
  copy key to measure the radius instead (“Radius”), type the radius alone: `40`.
- **The thickness** (“Height”): `18`.
- **The offset** and **the fillet**, at any time: `3x`, `5r`.
- **From a corner**: the distances of the first point from the corner, `20` or `20;30`.
- **Right after drawing the prism**: type another thickness, such as `22`, to remake it in the same
  place with the same outline. The prism keeps the name you just gave it, and there is still only
  one step to undo.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 39a92d288ddf -->
The options are in the tool's card, below the ribbon.

<!-- src: 52cbe36b19e8 -->
![The options of “Prism”, numbered as in the list below](../images/en/prism-04-options.png)

<!-- src: 79dbb617994d -->
1. **“Offset”**: moves the outline outward, or inward if the value is negative, without changing the
   thickness. The outline you draw is dashed, and the actual one is drawn with solid lines.
2. **“Fillet”**: rounds all the corners with the given radius, after the offset. A corner you have
   rounded with its own grip keeps its own radius. If a fillet is too large for its sides, it is
   reduced, and its round grip becomes a half-moon.
3. **“Reversed”**: new points are added before the first one instead of after the last one, so the
   outline can grow from both ends.
4. **“Centered Height”**: the thickness extends equally on both sides of the outline.
5. **“From a Corner”**: the first point is measured from the corner nearest the pointer.
6. **“Draw In”**: the prism goes into the module of the part under the pointer at the first click.
7. **“Eyedropper”**: the prism takes the material of the part under the pointer at the first click.
8. **“Name Parts”**: asks you to name the prism as soon as it is made.

<!-- src: 5ac107f88e0a -->
Skraft remembers the options for the next time you use the tool, except “From a Corner”. “Offset”,
“Centered Height”, “Draw In”, “Eyedropper” and “Name Parts” are shared with the other shape tools
(see [Cuboid](cuboid.md)). The last three disappear inside a part you have opened.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: ee1f0a7847f6 -->
On a Mac, the copy key is Option and the alternate key is Cmd. On other systems, they are Ctrl and
Alt.

<!-- src: 04090f43704a -->
| Step | Key | Effect |
|---|---|---|
| First point | → ← ↑ | Draw perpendicular to the red, green or blue axis (↑: flat) |
| First point | ↓ | Draw in the plane of the face under the pointer |
| First point | Hold Option | Place the first point at the center of the face under the pointer |
| First point | Hold Option, then Shift | Use the outline of the face under the pointer for the prism |
| First point | Cmd | Toggle “From a Corner” |
| Points | → ← ↑ | Lock the side to the red, green or blue axis (↓: unlock it) |
| Points | Hold Shift | Keep the suggested direction |
| Points | Tap Shift | Add a guide from the last point toward the pointer (when you are not holding a grip) |
| Points | Option | Toggle “Reversed” (when you are not holding a diamond) |
| Points | Click or drag a round grip | Round the corner |
| Points | Click or drag a diamond | Bend the side |
| Holding a diamond | Tap Option | Switch between measuring and typing the bulge or the radius |
| Points | Double-click, or Enter with no value | Close the outline |
| Points | Esc | Release the grip you are holding, or else remove the last point |
| Height | Hold Shift, or double-click | Reuse the last thickness |
| Height | Hold Option | Extend to the first face in the way |
| Height | Tap Option | Toggle “Centered Height” |
| Height | Esc | Go back to the points, which are all kept |

<!-- src: fc9db4c5650e -->
Once you have placed three points, the pointer snaps to any of them when it comes close, and
clicking that point closes the outline. The pointer also lines up with the points already placed,
along the axes.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 3217cd1317b6 -->
- The first points determine the plane of the outline. It can be the plane of the face under the
  pointer, the ground, or the vertical plane through the first two points. Once you have placed
  three points, the plane is fixed. To fix it from the start, press an arrow key at the first point.
- “At least three points are needed to close the outline”.
- “The outline crosses itself and cannot be closed”: two sides intersect.
- “The outline folds back on itself at a corner, where an arc is tangent to the next side. It cannot
  be closed”.
- “The radius is too small for this side. The minimum is 20”: when you type a radius with `r` for a
  diamond, it must be at least half the length of the side.
- Round and diamond grips only appear on sides that are long enough on screen. If the outline is
  small, zoom in.
- “Faces with ellipses or free curves are not supported. Edges must be straight lines or arcs”: you
  tried to use a whole face (Option, then Shift), but it has a curved edge that is not a circular
  arc.
- “Empty prism: the height is zero”: the thickness is zero.
- “The offset is too large: nothing is left of the shape”: the “Offset” is negative and larger than
  half the width of the outline.
- “With this offset, the outline would cross itself”: the “Offset” would close up a notch or pinch
  off a narrow section. An outline cannot be split into two pieces.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 2e62716a4774 -->
- [Cuboid](cuboid.md), [Cylinder](cylinder.md) and [Regular prism](regular-prism.md): the simple
  shapes.
- [Lathe](turn.md): turn an outline around an axis instead of giving it a thickness.
- [Editing a profile](profile.md): move corners and sides, round corners or bend sides later.
- [How Skraft models](modelling.md): parts, solids and profiles.
