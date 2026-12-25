<!-- src: f6f4c25756cb -->
# Lathe

<!-- src: 01b421a99a7e -->
“Lathe” draws a turned part, such as a tapered leg, a knob or a handle. Draw the axis of rotation,
then half of the profile on one side of it. Skraft rotates this half profile one full turn around
the axis to make the part.

<!-- src: 2ca29b228699 -->
Where: “Build” tab, “Draw” group. Shortcut: L.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 4e470292b825 -->
1. Choose “Lathe”.

<!-- src: dfef005ab9de -->
   ![“Lathe” in the “Draw” group of the ribbon](../images/en/turn-01-tool.png)

<!-- src: ce8d837b2a4e -->
2. Click the two points of the axis. In this example, the first is on the ground and the second is
   600 mm above it.
3. Click the first point of the half profile, to one side of the axis. The profile is drawn in the
   plane that passes through the axis and this point. In a front view, that plane faces you.
4. Click the next points, as with “Prism”, until you are back on the axis. Then close the profile:
   click a point you have already placed, double-click, or press Enter.

<!-- src: 2197da4ea9cc -->
   ![Drawing a turned part: the axis, then the half profile point by point back to the axis, and Enter](../images/en/turn-04-gesture.png)

<!-- src: 5fe9acd46e92 -->
   ![A turned leg, with a radius of 30 mm over the first 350 mm, then tapering to 12 mm](../images/en/turn-02-leg.png)

<!-- src: 88fa3202f4d4 -->
While you draw, you can round corners with the round grip and bend sides with the diamond grip, as
with [Prism](prism.md).

<!-- src: 9ee55309dee8 -->
The part is made as soon as you close the profile: there is no height to set. If the profile does
not touch the axis, you get a ring or a bowl. If you draw the part inside a part you have opened, it
becomes a solid of that part, and adds or removes material (see [How Skraft models](modelling.md)).

<!-- src: dda9d4f2edec -->
Before you place the first point of the profile, dashed lines show its distance from the axis and
the circle it will follow. While you draw, a dashed mirror image of the profile appears on the other
side of the axis.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Just start typing: there is no field to click first. The values appear in the “Measurements”, and
Enter applies them (see [Typing values](values.md)).

<!-- src: 76f662cff85b -->
- **The axis** (“Axis”): its length, `600`, toward the pointer.
- **A straight side** (“Length”): `30`, from the last point toward the pointer. You can also type a
  point: `[30;0;350]` or `<0;0;350>`.
- **A fillet** (“Fillet”) or **a bent side** (“Bulge”, or a radius followed by `r`), while you hold
  its grip: as with [Prism](prism.md).
- **The fillet**, at any time: `5r`.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 39a92d288ddf -->
The options are in the tool's card, below the ribbon.

<!-- src: b08ba1880e29 -->
![The options of “Lathe”, numbered as in the list below](../images/en/turn-03-options.png)

<!-- src: d126578dfb4d -->
1. **“Fillet”**: rounds all the corners of the profile with the given radius. A corner you have
   rounded with its own grip keeps its own radius.
2. **“Reversed”**: new points are added before the first one instead of after the last one.
3. **“Draw In”**: the new part goes into the module of the part under the pointer when you click the
   first point of the axis.
4. **“Eyedropper”**: the new part takes the material of the part under the pointer when you click
   the first point of the axis.
5. **“Name Parts”**: asks you to name the part as soon as it is made.

<!-- src: 1a26f02232b5 -->
“Lathe” has no “Offset” or “Centered Height”. “Draw In”, “Eyedropper” and “Name Parts” are shared
with the other shape tools. They disappear inside a part you have opened.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: a48435575e3a -->
The copy key is Option on a Mac and Ctrl on other systems.

<!-- src: cb6b458c88d2 -->
| Step | Key | Effect |
|---|---|---|
| Axis | → ← ↑ | Lock the axis of rotation to the red, green or blue axis |
| Axis, second point | Esc | Go back to the first point |
| First point of the profile | Esc | Go back to the axis |
| Points | → ← ↑ | Lock the side to the red, green or blue axis (↓: unlock it) |
| Points | Hold Shift | Keep the suggested direction |
| Points | Tap Shift | Add a guide from the last point toward the pointer |
| Points | Option | Toggle “Reversed” (when you are not holding a diamond) |
| Points | Click or drag a round grip | Round the corner |
| Points | Click or drag a diamond | Bend the side |
| Holding a diamond | Tap Option | Switch between measuring and typing the bulge or the radius |
| Points | Double-click, or Enter with no value | Close the profile and make the part |
| Points | Esc | Release the grip you are holding, or else remove the last point |

<!-- src: 000075345c4b -->
The points of the profile snap to the axis, to its origin and to the points already placed.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: d7f17e46ca0b -->
- The plane of the profile passes through the axis and the first point. If you click in empty space,
  that point is placed level with the start of the axis. If the first point is on the axis, the
  plane is not fixed until you place a point away from the axis.
- The profile must stay on one side of the axis. It can touch the axis but not cross it.
- “The half profile crosses the axis, so it cannot be turned”.
- “At least three points are needed to close the outline”.
- “The outline crosses itself and cannot be closed”: two sides intersect.
- “The outline folds back on itself at a corner, where an arc is tangent to the next side. It cannot
  be closed”.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: ff53a087cadd -->
- [Prism](prism.md): draw an outline the same way, but give it a thickness instead of turning it.
- [Editing a profile](profile.md): edit the half profile later, just like the profile of a prism.
- [Cylinder](cylinder.md): for a straight round part.
- [How Skraft models](modelling.md): parts, solids and profiles.
