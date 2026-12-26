<!-- src: 3e87a150e6ab -->
# Stretch

<!-- src: 972994c9bf51 -->
“Stretch” makes a part longer or shorter along one of its axes, without distorting the details that
must keep their size. Holes near the ends stay at the same distance from the ends, and a tenon keeps
its length.

<!-- src: e21b61bc588c -->
Where: “Build” tab, “Reshape” group. Shortcut: S.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 26ba708ea9fe -->
This example uses a 600 mm rail with a hole near each end.

<!-- src: 0f12d989fbb4 -->
![The rail and its two holes](../images/en/stretch-01-rail.png)

<!-- src: e215bcaddced -->
1. Choose “Stretch”.

<!-- src: 6ad85ca62eee -->
   ![“Stretch” in the ribbon's “Reshape” group](../images/en/stretch-02-tool.png)

<!-- src: 1b180e96cf40 -->
2. Click the part. If parts are already selected, the tool uses them. A grip appears on each face of
   the part's bounding box, in the color of the axis, and a cutting plane crosses the part in the
   middle. This is where the material gets longer.

<!-- src: 9a363465e470 -->
   ![The red grip at the right end, under the pointer, and the cutting plane](../images/en/stretch-03-grips.png)

<!-- src: 1edc441d7c29 -->
3. Click the red grip at the end you want to pull, here the right end, then move the pointer. The
   length changes along the red axis while the opposite end stays in place. The stretched part is
   drawn as lines, with its length.

<!-- src: a58c68daade9 -->
   ![Stretching the rail: click the grip, move the end with the pointer, then type 800](../images/en/stretch-09-drag.png)
4. Type the new length, `800`, then press Enter. If “Measure” is set to “Overall”, this is the total
   length. If it is set to “Offset”, it is the length to add to the part.

<!-- src: 3d0b8301ca28 -->
   ![The rail stretched to 800 mm: each hole is still 50 mm from its end](../images/en/stretch-04-stretched.png)

<!-- src: 66ca43a3641c -->
Cutting planes divide the part into sections. Each section moves by its share of the stretch, and
only the material that crosses a plane gets longer. Drag a plane to move it, hold the copy key to
add one, or hold the alternate key to remove one. A grip between two planes moves the material
between them without changing the total length.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Just start typing: there is no field to click first. The values appear in the “Measurements”, and
Enter applies them (see [Typing values](values.md)).

<!-- src: a4b9c64f9039 -->
- **The length**: for example `800`. This is the “Overall length” if “Measure” is set to “Overall”,
  or the length to add (“Offset”) if it is set to “Offset”.
- **A grip between two planes**: the distance to move the material.
- **Right after stretching**: type another value, such as `700`, to redo the stretch from the
  original part. A single undo reverts it. Type the original length to restore the part as it was.
  During the computation, the part does not change on screen and an arc spins on its grip.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 7ccc7169c6ff -->
The options are in the tool's cards, below the ribbon. Skraft remembers them for the next time you use
the tool.

<!-- src: 8b1c8542a878 -->
![The options of “Stretch”, numbered as in the list below](../images/en/stretch-05-options.png)

<!-- src: aeed4c295567 -->
1. **“Selection”: “Context”**: a click selects the part or module under the pointer, at the level of
   the open context.
2. **“Selection”: “Parts”**: a click selects the part under the pointer, no matter how deeply it is
   nested. If you select several parts, they must be in the same module.
3. **“Measure”: “Overall”**: the value is the total length of the part along the axis.
4. **“Measure”: “Offset”**: the value is the distance that the pulled face moves.
5. **“Axes”: “Model”**: stretch along the axes of the model.
6. **“Axes”: “Context”**: stretch along the axes of the module that contains the part.
7. **“Axes”: “Instance”**: stretch along the axes of the part itself, even if it is rotated. This is
   the default.
8. **“Centered”**: both ends move apart by the same distance.

<!-- src: da5c542216c3 -->
If the part has several instances, the “Scope” option also appears. “All Instances” stretches the
part itself, so all its instances change. “This One” only stretches the instances you selected,
which become a separate part.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: ee1f0a7847f6 -->
On a Mac, the copy key is Option and the alternate key is Cmd. On other systems, they are Ctrl and
Alt.

<!-- src: 7f812786cf6c -->
| Step | Key | Effect |
|---|---|---|
| Selecting the part | Shift + click | Add or remove a part. Release Shift to continue |
| Selecting the part | Drag | Selection rectangle: drag right to select what is fully inside, or left to select everything it touches |
| Grips | → ← ↑ | Lock the red, green or blue axis |
| Grips | Hold Option | Click to add a cutting plane |
| Grips | Hold Cmd | Click a cutting plane to remove it |
| Grips | Drag a cutting plane | Move the plane, or remove it by dragging it to the edge of the part |
| Grips, stretching | Tap Cmd | Switch the “Scope” to or from “This One” |
| Stretching | Option | Turn “Centered” on or off |
| Stretching | Shift, or double-click | Use the last dimension again |
| Inner grip | Hold Shift | Choose a starting point somewhere else |
| Any | Tab | Switch to the other “Measure” |
| Any | Esc | Go back one step, or clear the selection at the first step |
| Any | Enter | Apply the value you typed |

<!-- src: 70ba92152688 -->
If you remove the last cutting plane of an axis, the part can no longer be stretched along that
axis. A padlock appears at the end of the axis. Click it to unlock the axis.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: ffb5fe617eae -->
- In an open part, “Stretch” works on bodies: the ones already selected, or else the ones you click.
  Press Esc to release the body and choose another. To stretch the whole part with its cutting
  planes, close the part first.
- Cutting planes are saved with the part, so they are in the same place next time.
- When you shorten a part, compression stops 1 mm before the material of one section touches the
  next.
- “120 is less than the minimum length of 200”: the length you typed would crush some sections.
- “120 exceeds the maximum compression of 80”: the “Offset” you typed would shorten the part more
  than is possible.
- “Invalid length: -100”: you typed a negative length while “Measure” is set to “Overall”.
- “Locked: a turned body only stretches along its axis”: you cannot stretch a turned body in any
  other direction.
- “There is no material entirely between these two cutting planes, so the handle has nothing to
  move”: a grip between two planes only works if there is material entirely between them.
- While you stretch, everything the tool affects is drawn as lines, exactly as it will be after the
  stretch.
- A body drawn in Skraft (“Cuboid”, “Cylinder”, “Prism”) keeps its profile when you stretch it, so
  you can still edit it with “Profile” afterward. A curved side crossed by a cutting plane remains
  a circular arc. If you stretch it along its chord, its rise (the height of the arc above the
  chord) stays the same. If you stretch it along its rise, the rise increases by the same amount.
  Fillets keep their radius.

<!-- src: 95a38a117f67 -->
  ![A shelf with a curved side being stretched to 520 mm, drawn as lines: the arc gets longer and keeps its rise](../images/en/stretch-06-arc.png)

<!-- src: c6ba86373bc0 -->
- There is a limit to how far you can compress a curved side: its chord cannot be shorter than twice
  its rise, and its rise cannot be flattened. The grip stops at this limit, and an orange bubble
  explains why: “Beyond 60, 1 body would lose its profile” (“Beyond 60, 2 bodies would lose their
  profile”). If you type a length past the limit, it is refused.

<!-- src: 0796ec5962b4 -->
  ![The grip at its limit: any further and the curved side would no longer be an arc](../images/en/stretch-07-limit.png)

<!-- src: 5c46c1797dd8 -->
- A body loses its profile, whatever the length, if a cutting plane crosses a half circle (the
  rounded end of a groove, or a cylinder lying across the axis) or if you stretch it at an angle.
  The orange bubble warns you when you hover over the grip, before you stretch: “1 body will lose
  its profile: it will no longer be editable with the Profile tool” (“2 bodies will lose their
  profile: they will no longer be editable with the Profile tool”). The body is then stretched as a
  free-form shape, and its arcs become ellipses.

<!-- src: c92a1c3ffcc8 -->
  ![Hovering over the red grip of a cylinder: the bubble displays a warning](../images/en/stretch-08-warning.png)

<!-- src: 433ffd2ab6ae -->
- Parts made by a generator ([Slice](slice.md), [Trim](trim.md) or [Panel](paneling.md)) follow
  their source. If you stretch the module that contains the panels, or a trimmed part, the source is
  stretched and the parts are made again from it. A cutting plane that does not cross the parts only
  moves them. However, if you stretch a single panel or piece without the other parts from the same
  source, it is first detached from its generator, then stretched like any other part. The same
  happens if you pull a panel in the direction of its thickness, which is set by the paneling, or if
  you pull a piece between two planes along those planes. The orange bubble warns you when you hover
  over the grip: “1 part will be detached from its generator: it will no longer follow its source”
  (“2 parts will be detached from their generator: they will no longer follow their source”). Parts
  that are already detached do not follow either when you stretch their source. The bubble reminds
  you of this: “1 part detached from this generator will not follow: it will stay as it is” (“2
  parts detached from this generator will not follow: they will stay as they are”).

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 9790f224ac45 -->
- [Reorient](reorient.md): change the axes of a part, and therefore the direction in which “Stretch”
  lengthens it.
- [How Skraft models](modelling.md): parts, instances and “Make Unique”.
