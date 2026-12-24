<!-- src: 72a90f56e581 -->
# Taper

<!-- src: 43e60001d485 -->
“Taper” leans faces of a part, keeping the outline of a fixed face: the sides of a mould, of a
part to take out of a mould, of a tabletop that gets thinner towards the bottom.

<!-- src: 8a8b2ab63116 -->
Where: the “Build” tab, the ▾ menu of the “Reshape” group. No shortcut by default.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 1c1eef380887 -->
1. Click the name of the “Reshape” group to open its menu, then choose “Taper”. Its pin adds it
   to the group's buttons.

<!-- src: 9d6eb9d3c766 -->
   ![“Taper” in the menu of the ribbon's “Reshape” group](../images/en/taper-01-tool.png)

<!-- src: 5b2a42a4c643 -->
2. Click the fixed face: a flat face, which keeps its outline. The slope starts from it, and an
   arrow shows which way. A double click on it takes it with all the faces bordering it: there
   is nothing left but to confirm.
3. The part then shows in wireframe, with a dot on each face that can lean, and a magenta dot on
   the fixed face. Click the dots of the faces to lean, or drag from one dot to the next to take
   several. A double click on a dot takes all the faces bordering the fixed face.

<!-- src: b8df062caf76 -->
   ![The block's top, the fixed face, its four sides taken by their dots, and the preview](../images/en/taper-02-faces.png)

<!-- src: 42ca2c84d486 -->
4. Type the inset: `3`, then Enter. The result shows before it is applied. You can also pull the
   blue dot at the foot of a face: the slope follows the mouse.

<!-- src: 1bdfa16a11fb -->
   ![The blue dot at the foot of the front face, and the inset of 3](../images/en/taper-05-grip.png)

<!-- src: 0cf38309c2fc -->
5. Enter applies the taper.

<!-- src: 33df7ea30890 -->
   ![The block with its sides tapered, an inset of 3 at their foot](../images/en/taper-03-tapered.png)

<!-- src: 8c95a4103301 -->
All the faces chosen must be of one body. While choosing, the fixed face is outlined in magenta,
as are its dot and the arrow starting from it; the dots of the faces taken are blue, the others
grey. A click on the magenta dot lets the fixed face go, with its faces: you then choose another.

<!-- src: fbd7b5b0b2a7 -->
### Angle or inset

<!-- src: a0e1e7f69036 -->
The slope is measured in two ways, as the “Measure” option chooses:

<!-- src: ae2164993943 -->
- **The inset** (by default): how far the faces come in at their end farthest from the fixed
  face. The taper keeps it: if the part is stretched taller, the angle lessens and the foot keeps
  its inset.
- **The angle**: how much the faces lean. The taper keeps it: if the part is stretched taller,
  the inset grows, until the faces meet.

<!-- src: 45e2f61c764f -->
Switching from one to the other does not change the slope: the value is converted at the faces'
height.

<!-- src: 62e17d9669b1 -->
### The steepest slope

<!-- src: 260b0175bba2 -->
As soon as the faces are taken, the steepest slope that still builds shows after the value, for
instance “100 max”: past it, the faces would meet. A click on it takes it. For an inset, it is
often half the width: the faces then meet in a ridge.

<!-- src: 31d6538eb079 -->
### The slope's dot

<!-- src: 78d487597a2c -->
The blue dot at the foot of a face (the one under the pointer) shows the slope: with the angle,
the arc between the face's original place and the leaning face; with the inset, its value on
the line from the face's foot to the dot (just past the dot when the line is too short). Pull
it to change the slope:

<!-- src: 304f1bc283d6 -->
- it moves by steps of 0.5° or 1 mm, or snaps to a vertex, a point or a crossing, an edge or a
  face of another part, as “Stretch”'s grips do;
- it stops at the steepest slope that builds, and becomes a half circle;
- a value typed while pulling it takes its place and lets it go; Escape puts back the slope
  before.

<!-- src: c833ff3420b2 -->
### The taper afterwards

<!-- src: 02dbb361897a -->
The taper stays editable: you find it again by opening the part, where its angle or its inset
can be changed in the entity info, and “Edit” takes the choice of the faces up again. A double
click on it also offers “Edit the Taper”, or “Edit the Body” to reach what it leans. While
editing, a click in the empty space outside the dotted frame confirms and closes the taper.

<!-- src: af389ccb4df8 -->
To go back to the straight faces: with the part open, right-click the taper and choose “Remove the
Taper”. The body gets its former shape back, in all its instances in the part.

<!-- src: 3b946ccce566 -->
A taper kept by its angle may become too steep when the part is stretched: it is then in error,
and its entity info offers the steepest slope that builds, “Take 20.5°”.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 4bff4a3a9118 -->
- **The inset** (“Inset”): `3`, or **the angle** (“Angle”): `3` in degrees, as the measure
  chosen, at any time while choosing the faces ([Typing values](values.md)). Positive, the faces
  draw closer as they go away from the fixed face; negative, they spread out. The value is shown
  with its sign (`-40` for faces spreading out): typing it again as it is gives the same slope.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 60948aeedbe1 -->
They show in the tool's card, under the ribbon, and are kept from one time to the next.

<!-- src: 6323ebca45d4 -->
![“Taper”'s options, numbered as below](../images/en/taper-04-options.png)

<!-- src: a831e1f6eca4 -->
1. **“Measure”: Angle**: the slope is given and kept by its angle.
2. **“Measure”: Inset**: the slope is given and kept by the inset at the faces' foot.
3. **“Inset”** (or **“Angle”**): the slope's value. Its `×` puts back 2 mm (or 3°).
4. **“35° max”**, for instance: the steepest slope that builds; a click takes it.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: 28c0d7c651b7 -->
| Step | Key | Effect |
|---|---|---|
| Choosing the fixed face | click | Take the fixed face |
| Choosing the fixed face | double click | Take the fixed face and all the faces bordering it |
| Choosing the faces | click on a dot | Take the face, or remove it if it is taken |
| Choosing the faces | drag over the dots | Take the faces, or remove them if the first is taken |
| Choosing the faces | double click on a dot | Take all the faces bordering the fixed face |
| Choosing the faces | click on the magenta dot | Let the fixed face go, with its faces, to choose another |
| Choosing the faces | drag the blue dot, or click then move | Change the slope with the mouse |
| Blue dot pulled | Escape | Put back the slope before |
| Choosing the faces | Tab | Switch from the angle to the inset, or back |
| Choosing the faces | Enter | Apply the taper |
| Choosing the faces | Escape | Remove the faces chosen, then the fixed face |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: b8ca20d5c030 -->
- “The fixed face must be flat”: a curved face cannot serve as the fixed face.
- Only the faces square to the fixed face have a dot. A face already leaning, as the side of a
  cone, has none: the angles do not add up.
- “too steep: 36.8° max, an inset of 29.9 mm”: a slope that would make the faces meet is
  refused, with the steepest one that goes.
- “Machining linked to Shelf: its faces follow Shelf, break the link to change them”: the faces
  of a linked machining, made by “Imprint”, follow their original part.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 0e5e6fc30eb3 -->
- [Chamfer](chamfer.md): cut an edge on a slant rather than lean a face.
- [Round](round.md): round an edge.
- [Stretch](stretch.md): make a part longer, a taper by its inset following.
- [How Skraft models](modelling.md): a part's solids.
