<!-- src: 72a90f56e581 -->
# Taper

<!-- src: 43e60001d485 -->
“Taper” tilts faces of a part while the outline of one face, the fixed face, stays the same. Use it
for the sides of a mold, a part that has to come out of a mold, or a tabletop that gets thinner
toward the bottom.

<!-- src: 8a8b2ab63116 -->
Where: “Build” tab, the ▾ menu of the “Reshape” group. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 1c1eef380887 -->
1. Click the name of the “Reshape” group to open its menu, then choose “Taper”. Click its pin to add
   it to the buttons of the group.

<!-- src: 9d6eb9d3c766 -->
   ![“Taper” in the menu of the ribbon's “Reshape” group](../images/en/taper-01-tool.png)

<!-- src: 5b2a42a4c643 -->
2. Click the fixed face. It must be flat, and its outline does not change. The slope starts from
   this face, and an arrow shows its direction. Double-click the face to also select all the faces
   that border it, so that you only have to confirm.
3. The part is now drawn as a wireframe, with a dot on each face that can be tilted and a magenta
   dot on the fixed face. Click the dots of the faces to tilt, or drag from one dot to another to
   select several. Double-click a dot to select all the faces that border the fixed face.

<!-- src: b8df062caf76 -->
   ![The top of the block is the fixed face. Its four sides are selected by their dots, and the preview is visible](../images/en/taper-02-faces.png)

<!-- src: 42ca2c84d486 -->
4. Type the inset, `3`, then press Enter. A preview of the result appears before you apply it. You
   can also drag the blue dot at the foot of a face, the end farthest from the fixed face: the slope
   follows the pointer.

<!-- src: 1bdfa16a11fb -->
   ![The blue dot at the foot of the front face, with an inset of 3 mm](../images/en/taper-05-grip.png)

<!-- src: 0cf38309c2fc -->
5. Press Enter to apply the taper.

<!-- src: 33df7ea30890 -->
   ![The block with tapered sides, inset by 3 mm at the foot](../images/en/taper-03-tapered.png)

<!-- src: 8c95a4103301 -->
All the faces you select must belong to the same body. During the selection, the outline of the
fixed face, its dot and the arrow that starts from it are magenta. The dots of the selected faces
are blue, and the others are gray. Click the magenta dot to deselect the fixed face and the faces to
tilt, so that you can choose another fixed face.

<!-- src: fbd7b5b0b2a7 -->
### Angle or inset

<!-- src: a0e1e7f69036 -->
There are two ways to measure the slope. Choose one with the “Measure” option:

<!-- src: ae2164993943 -->
- **The inset** (default): how far the faces move inward at the end farthest from the fixed face.
  The taper keeps this value. If you stretch the part to make it taller, the angle decreases and the
  inset at the foot stays the same.
- **The angle**: how much the faces are tilted. The taper keeps this value. If you stretch the part
  to make it taller, the inset increases until the faces meet.

<!-- src: 45e2f61c764f -->
Switching between them does not change the slope: the value is converted using the height of the
faces.

<!-- src: 62e17d9669b1 -->
### The steepest slope

<!-- src: 260b0175bba2 -->
As soon as you select the faces, the steepest slope that can be built appears after the value, for
example “100 max”. Beyond that, the faces would meet. Click it to use it. For an inset, the maximum
is often half the width of the part, where the faces meet in a single edge.

<!-- src: 31d6538eb079 -->
### The blue dot

<!-- src: 78d487597a2c -->
The blue dot at the foot of a face (the face under the pointer) shows the slope. With the angle, an
arc is drawn between the original position of the face and the tilted face. With the inset, the
value is written on the line from the foot of the face to the dot, or just past the dot if the line
is too short. Drag the dot to change the slope:

<!-- src: 304f1bc283d6 -->
- It moves in steps of 0.5° or 1 mm. Like the grips of “Stretch”, it can also snap to a vertex, a
  point, an intersection, an edge or a face of another part.
- It stops at the steepest slope that can be built, and becomes a half circle.
- If you type a value while dragging, the value is used and the dot is released. Press Esc to
  restore the previous slope.

<!-- src: c833ff3420b2 -->
### Editing the taper

<!-- src: 02dbb361897a -->
You can edit the taper later. Open the part to find it, then change its angle or inset in the entity
info, or click “Edit” there to change the selected faces. You can also double-click the taper and
choose “Edit the Taper”, or “Edit the Body” to get to the body it tilts. While you edit the taper,
click an empty area outside the dashed frame to confirm and close it.

<!-- src: af389ccb4df8 -->
To restore the straight faces, open the part, right-click the taper and choose “Remove the Taper”.
The body returns to its previous shape, in all its instances within the part.

<!-- src: 3b946ccce566 -->
If a taper is measured by its angle, stretching the part can make it too steep to build. The taper
then has an error, and its entity info suggests the steepest slope that can be built: “Use 20.5°”.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 4bff4a3a9118 -->
- **The inset** (“Inset”), for example `3`, or **the angle** (“Angle”), for example `3` degrees,
  depending on the measure you chose. You can type it at any time while selecting faces (see [Typing
  values](values.md)). With a positive value, the faces get closer together as they move away from
  the fixed face. With a negative value, they spread apart. The value is displayed with its sign
  (`-40` for faces that spread apart), so typing the displayed value again gives the same slope.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 60948aeedbe1 -->
The options are in the tool's card, below the ribbon. Skraft remembers them for the next time you use
the tool.

<!-- src: 6323ebca45d4 -->
![The options of “Taper”, numbered as in the list below](../images/en/taper-04-options.png)

<!-- src: a831e1f6eca4 -->
1. **“Measure”: Angle**: you set the slope by its angle, and the taper keeps that angle.
2. **“Measure”: Inset**: you set the slope by the inset at the foot of the faces, and the taper
   keeps that inset.
3. **“Inset”** (or **“Angle”**): the value of the slope. Click `×` to reset it to 2 mm (or 3°).
4. **“35° max”**, for example: the steepest slope that can be built. Click it to use it.

<!-- src: 9c814576de4b -->
If the part has several instances, **“Scope”** sets which of them change. “All Instances” (the
default) tapers the part itself. “This One” only changes the instance you click, which becomes a
separate part. When a part is open, the tool uses the “Scope” of that part, which is in the card on
the left.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: f727f17f62bf -->
The alternate key is Cmd on a Mac and Alt on other systems.

<!-- src: 9aebdc1281cd -->
| Step | Key | Effect |
|---|---|---|
| Selecting the fixed face | Click | Select the fixed face |
| Selecting the fixed face | Double-click | Select the fixed face and all the faces that border it |
| Selecting faces | Click a dot | Select the face, or deselect it if it is already selected |
| Selecting faces | Drag over the dots | Select the faces, or deselect them if the first one is already selected |
| Selecting faces | Double-click a dot | Select all the faces that border the fixed face |
| Selecting faces | Click the magenta dot | Deselect the fixed face and the faces to tilt, to choose another fixed face |
| Selecting faces | Drag the blue dot, or click it and move | Change the slope with the pointer |
| Dragging the blue dot | Esc | Restore the previous slope |
| Selecting faces | Tab | Switch between the angle and the inset |
| Selecting faces | Tap Cmd | Switch the “Scope” to or from “This One” |
| Selecting faces | Enter | Apply the taper |
| Selecting faces | Esc | Deselect the faces to tilt, then the fixed face |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: b8ca20d5c030 -->
- “The fixed face must be flat”: you cannot use a curved face as the fixed face.
- Only faces at right angles to the fixed face have a dot. A face that is already tilted, such as
  the side of a cone, does not have one, because a taper cannot be added to an existing angle.
- “too steep: the maximum is 36.8°, an inset of 29.9 mm”: a slope that would make the faces meet is
  refused. The message gives the steepest slope you can use.
- “Machining linked to Shelf. Its faces follow Shelf. Break the link to change them”: this is a
  linked machining made with “Imprint”, so its faces follow the part it comes from.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 0e5e6fc30eb3 -->
- [Chamfer](chamfer.md): cut an edge at an angle instead of tilting a face.
- [Round](round.md): round an edge.
- [Stretch](stretch.md): make a part longer. A taper measured by its inset follows.
- [How Skraft models](modelling.md): the solids that make up a part.
