<!-- src: f6f4c25756cb -->
# Lathe

<!-- src: 01b421a99a7e -->
The “Lathe” draws a part of revolution, as on a lathe: a tapered leg, a knob, a handle. You draw
the axis of rotation, then half the profile on one side of the axis; the part is that profile
turned a whole turn.

<!-- src: 2ca29b228699 -->
Where: the “Build” tab, “Draw” group. Shortcut: L.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 4e470292b825 -->
1. Choose “Lathe”.

<!-- src: dfef005ab9de -->
   ![“Lathe” in the ribbon's “Draw” group](../images/en/turn-01-tool.png)

<!-- src: ce8d837b2a4e -->
2. Click the two points of the axis: here, on the ground then 600 higher.
3. Click the first point of the half profile, beside the axis. Its plane is the one through the
   axis and this point: in a front view, it is the plane facing you.
4. Click the next points, as for the “Prism”, until back on the axis, then close the profile: a
   click on a point already placed, a double click or Enter.

<!-- src: 2197da4ea9cc -->
   ![The gesture: the axis, then the half profile point by point back to the axis, and Enter](../images/en/turn-04-gesture.png)

<!-- src: 5fe9acd46e92 -->
   ![A turned leg: 30 in radius over 350, then tapered down to 12](../images/en/turn-02-leg.png)

<!-- src: 88fa3202f4d4 -->
While drawing, the corners are rounded and the sides bent with their grips, the round and the
diamond, as for the [Prism](prism.md).

<!-- src: 9ee55309dee8 -->
The part is made as soon as the profile is closed: no height to give. A profile that does not
touch the axis makes a ring or a bowl. Drawn in an open part, it becomes a solid of it, which
adds or removes material ([How Skraft models](modelling.md)).

<!-- src: dda9d4f2edec -->
Before the profile's first point, its distance to the axis shows dashed, with the circle it will
run along. While drawing, the profile's mirror across the axis shows dashed.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Values are written in the “Measurements”, without clicking anywhere, and Enter applies them
([Typing values](values.md)).

<!-- src: 76f662cff85b -->
- **The axis** (“Axis”): its length, `600`, in the mouse's direction.
- **A straight side** (“Length”): `30`, in the mouse's direction from the last point; or a
  point, `[30;0;350]` or `<0;0;350>`.
- **A fillet** (“Fillet”) and **a bent side** (“Bulge”, or a radius followed by `r`), their grip
  held: as for the [Prism](prism.md).
- **The fillet**, at any time: `5r`.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 39a92d288ddf -->
They show in the tool's card, under the ribbon.

<!-- src: b08ba1880e29 -->
![The options of the “Lathe”, numbered as below](../images/en/turn-03-options.png)

<!-- src: d126578dfb4d -->
1. **“Fillet”**: rounds every corner of the profile by a radius. A corner rounded by its round
   keeps its own radius.
2. **“Reversed”**: new points are added before the first one instead of after the last.
3. **“Draw In”**: the part goes into the module of the part aimed at with the axis's first
   point.
4. **“Eyedropper”**: the part takes the material of the part aimed at with the axis's first
   point.
5. **“Name Parts”**: asks for the part's name as soon as it is made.

<!-- src: 1a26f02232b5 -->
The “Lathe” has neither “Offset” nor “Centered Height”. “Draw In”, “Eyedropper” and “Name Parts”
are shared with the other shapes; in an open part, they go away.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: a48435575e3a -->
On Mac, the copy key is Option; elsewhere, Ctrl.

<!-- src: cb6b458c88d2 -->
| Step | Key | Effect |
|---|---|---|
| Axis | → ← ↑ | Lock the axis on the red, green or blue axis |
| Axis, second point | Escape | Take the first point again |
| Profile's first point | Escape | Take the axis again |
| Points | → ← ↑ | Lock the side on the red, green or blue axis; ↓ frees it |
| Points | Shift held | Keep the direction offered |
| Points | Shift, short press | Put a guide from the last point towards the pointer |
| Points | Option | Toggle “Reversed” (no diamond held) |
| Points | click or drag on a round | Round the corner |
| Points | click or drag on a diamond | Bend the side |
| Diamond held | Option, short press | Measure and type the bulge or the radius |
| Points | double click, or Enter with no value | Close the profile: the part is made |
| Points | Escape | Let go of the grip held, else take away the last point |

<!-- src: 000075345c4b -->
The profile's points snap to the axis and its origin, and to the points already placed.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: d7f17e46ca0b -->
- The profile's plane goes through the axis and the first point. Clicked in the void, that point
  is taken level with the start of the axis. A first point placed on the axis leaves the plane
  free until the first point that moves off it.
- The profile stays on one side of the axis: it can touch it, not cross it.
- “The half profile crosses the axis: cannot turn it”.
- “At least three points are needed to close the outline”.
- “The outline crosses itself: cannot close it”: two sides cut each other.
- “The outline turns back on itself at a corner of no angle (an arc tangent to its neighbour):
  cannot close it”.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: ff53a087cadd -->
- [Prism](prism.md): the same outline drawing, thickened instead of turned.
- [Editing a profile](profile.md): the half profile is edited afterwards, as a prism's is.
- [Cylinder](cylinder.md): for a round part all straight.
- [How Skraft models](modelling.md): parts, solids, profiles.
