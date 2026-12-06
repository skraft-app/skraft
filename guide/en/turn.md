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

<!-- src: 5fe9acd46e92 -->
   ![A turned leg: 30 in radius over 350, then tapered down to 12](../images/en/turn-02-leg.png)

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

<!-- src: 7c30743791dd -->
- **The axis** (“Axis”): its length, `600`, in the mouse's direction.
- **A straight side** (“Length”): `30`, in the mouse's direction from the last point; or a
  point, `[30;0;350]` or `<0;0;350>`.
- **A tangent arc** (“Radius”) and **a 2-point arc** (“Length”, then “Bulge”): as for the
  [Prism](prism.md).
- **The fillet**, at any time: `5r`.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 39a92d288ddf -->
They show in the tool's card, under the ribbon.

<!-- src: b08ba1880e29 -->
![The options of the “Lathe”, numbered as below](../images/en/turn-03-options.png)

<!-- src: f6bf66709b6c -->
1. **“Fillet”**: rounds by a radius the profile's corners between two straight sides.
2. **“Segment”: “Line”**: the next side is straight.
3. **“Segment”: “Tangent Arc”**: the next side goes on from the one before without a break.
4. **“Segment”: “2-Point Arc”**: a free arc: its end, then its bulge.
5. **“Reversed”**: new points are added before the first one instead of after the last.
6. **“Draw In”**: the part goes into the assembly of the part aimed at with the axis's first
   point.
7. **“Eyedropper”**: the part takes the material of the part aimed at with the axis's first
   point.
8. **“Name Parts”**: asks for the part's name as soon as it is made.

<!-- src: 27e357cf658d -->
The “Lathe” has neither “Offset” nor “Centered Height”. Each profile starts in “Line”. “Draw
In”, “Eyedropper” and “Name Parts” are shared with the other shapes; in an open part, they go
away.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: a48435575e3a -->
On Mac, the copy key is Option; elsewhere, Ctrl.

<!-- src: f84c67403665 -->
| Step | Key | Effect |
|---|---|---|
| Axis | → ← ↑ | Lock the axis on the red, green or blue axis |
| Axis, second point | Escape | Take the first point again |
| Profile's first point | Escape | Take the axis again |
| Points | → ← ↑ | Lock the side on the red, green or blue axis; ↓ frees it |
| Points | Shift held | Keep the direction offered |
| Points | Shift, short press | Put a guide from the last point towards the pointer |
| Points | Option | Toggle “Reversed” |
| Points | Tab | Go to the next “Segment” |
| Points | drag from the last point | A tangent arc, placed on release |
| Points | double click, or Enter with no value | Close the profile: the part is made |
| Points | Escape | Drop the arc under way, else take away the last point |

<!-- src: 000075345c4b -->
The profile's points snap to the axis and its origin, and to the points already placed.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: b854d1b60523 -->
- The profile's plane goes through the axis and the first point. Clicked in the void, that point
  is taken level with the start of the axis. A first point placed on the axis leaves the plane
  free until the first point that moves off it.
- The profile stays on one side of the axis: it can touch it, not cross it.
- “The half profile crosses the axis: cannot turn it”.
- “At least three points are needed to close the outline”.
- “The outline crosses itself: cannot close it”: two sides cut each other.
- “A tangent arc cannot turn back”: its end is straight behind the side before.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 76588227bdb4 -->
- [Prism](prism.md): the same outline drawing, thickened instead of turned.
- [Cylinder](cylinder.md): for a round part all straight.
- [How Skraft models](modelling.md): parts, solids, profiles.
