<!-- src: 3e87a150e6ab -->
# Stretch

<!-- src: 972994c9bf51 -->
“Stretch” lengthens or shortens a part along one of its axes, without deforming what must keep
its size: holes near the ends stay at the same distance from the ends, a tenon keeps its length.

<!-- src: e21b61bc588c -->
Where: the “Build” tab, “Reshape” group. Shortcut: S.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 26ba708ea9fe -->
Here, a rail 600 long with a hole near each end.

<!-- src: 0f12d989fbb4 -->
![The rail and its two holes](../images/en/stretch-01-rail.png)

<!-- src: e215bcaddced -->
1. Choose “Stretch”.

<!-- src: 6ad85ca62eee -->
   ![“Stretch” in the ribbon's “Reshape” group](../images/en/stretch-02-tool.png)

<!-- src: 1b180e96cf40 -->
2. Click the part. When parts are already selected, the tool takes them. A grip shows on each
   face of its box, in the axis's colour, and a cutting plane crosses it in its middle: that is
   where the material lengthens.

<!-- src: 9a363465e470 -->
   ![The red grip at the right end, under the pointer, and the cutting plane](../images/en/stretch-03-grips.png)

<!-- src: 1edc441d7c29 -->
3. Click the red grip at the end to pull, here the right one, then move the pointer: the length
   follows the red axis, the opposite end stays in place, and the stretched part shows in lines
   with its length.

<!-- src: a58c68daade9 -->
   ![The gesture: the grip clicked, the end following the pointer, then 800 typed](../images/en/stretch-09-drag.png)
4. Type the new length: `800`, then Enter. With the “Measure” “Overall”, it is the whole length;
   with “Offset”, how much the part grows.

<!-- src: 3d0b8301ca28 -->
   ![The rail stretched to 800: each hole stayed 50 from its end](../images/en/stretch-04-stretched.png)

<!-- src: 35a341bc0d49 -->
The cutting planes divide the part into sections: each section shifts by its share, and only
the material crossing a plane lengthens. You can move a plane by dragging it, add one (copy key
held) or remove one (the other key held). A grip between two planes moves the material between
them, the whole length kept.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Values are written in the “Measurements”, without clicking anywhere, and Enter applies them
([Typing values](values.md)).

<!-- src: a4b9c64f9039 -->
- **The length**: `800`, the “Overall length” with the “Measure” “Overall”, or how much the part
  grows (“Offset”) with “Offset”.
- **A grip between two planes**: the distance the material moves.
- **Right after the stretch**: another measure, `700`, makes it again from the part before, in a
  single step to undo. The starting length puts the part back as it was. During the
  computation, the part stays shown as it was, a spinning arc on its grip.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 7ccc7169c6ff -->
They show in the tool's cards, under the ribbon, and are kept from one time to the next.

<!-- src: 8b1c8542a878 -->
![The options of “Stretch”, numbered as below](../images/en/stretch-05-options.png)

<!-- src: aeed4c295567 -->
1. **“Selection”: “Context”**: a click takes the part or the module under the pointer, at the
   level of the context open.
2. **“Selection”: “Parts”**: a click takes the part under the pointer, at any depth; several
   parts must be in one module.
3. **“Measure”: “Overall”**: the value is the part's whole length along the axis.
4. **“Measure”: “Offset”**: the value is how far the face pulled moves.
5. **“Axes”: “Model”**: stretch along the model's axes.
6. **“Axes”: “Context”**: along the axes of the module holding the part.
7. **“Axes”: “Instance”**: along the part's own axes, even turned; it is the default.
8. **“Centered”**: both ends move apart by as much.

<!-- src: da5c542216c3 -->
When the part has several instances, one more option shows, the “Scope”: “All Instances”
stretches the part itself, and all its instances change; “This One” stretches only the instances
chosen, which become a part of their own.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: ee1f0a7847f6 -->
On Mac, the copy key is Option and the other key Cmd; elsewhere, Ctrl and Alt.

<!-- src: 7f812786cf6c -->
| Step | Key | Effect |
|---|---|---|
| Picking the part | Shift + click | Add or remove a part; release Shift to go on |
| Picking the part | drag | Rectangle: to the right, what it holds; to the left, what it touches |
| Grips | → ← ↑ | Lock the red, green or blue axis |
| Grips | Option held | Click to add a cutting plane |
| Grips | Cmd held | Click a cutting plane to remove it |
| Grips | drag a cutting plane | Move it; up to the part's edge, remove it |
| Grips, stretching | Cmd, short press | Toggle the “Scope”: “This One” |
| Stretching | Option | Toggle “Centered” |
| Stretching | Shift, double click | Take the last dimension again |
| Inner grip | Shift held | Take the start point elsewhere |
| Any | Tab | Switch to the other “Measure” |
| Any | Escape | Go back one step; at the start, let the selection go |
| Any | Enter | Apply the value typed |

<!-- src: 70ba92152688 -->
Removing an axis's last cutting plane locks the stretch along that axis: a padlock shows at the
axis's end; clicking it unlocks it.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: a83d311b58e9 -->
- The cutting planes are kept with the part: they are in the same place next time.
- A section does not shrink past 1 mm before touching the next one.
- “120 is less than the minimum length of 200”: the length typed would crush sections.
- “120 exceeds the maximum compression of 80”: the “Offset” typed shortens more than the part
  can.
- “Invalid length: -100”: with the “Measure” “Overall”, the length typed is negative.
- “Locked: a turned body only stretches along its axis”.
- “No material lies wholly between these two cutting planes: the handle has nothing to move”.
- While stretching, everything the tool touches shows in lines, as the stretch will make it.
- A body drawn in Skraft (“Cuboid”, “Cylinder”, “Prism”) keeps its profile when stretched:
  “Profile” still edits it afterwards. A curved side crossed by a cutting plane stays a circular
  arc: stretched along its chord, it keeps its rise; along its rise, it bulges as much. A fillet
  keeps its radius.

<!-- src: 95a38a117f67 -->
  ![A shelf with a curved side stretched to 520, in lines: the arc lengthens and keeps its rise](../images/en/stretch-06-arc.png)

<!-- src: c6ba86373bc0 -->
- Compressing a curved side has a limit: its chord cannot become shorter than twice its rise,
  nor its rise flatten. The handle stops there, and an orange bubble says why: “Beyond 60, 1 body
  would lose its profile” (“Beyond 60, 2 bodies would lose their profile”). A length typed beyond
  is refused.

<!-- src: 0796ec5962b4 -->
  ![The handle stopped: beyond, the curved side would no longer be an arc](../images/en/stretch-07-limit.png)

<!-- src: 5c46c1797dd8 -->
- A cutting plane crossing a half circle (the rounded end of a groove, a cylinder across), or a
  slanted stretch, makes the body lose its profile, whatever the length. The orange bubble says
  so as soon as the handle is hovered, before stretching: “1 body will lose its profile: it will
  no longer be editable with the Profile tool” (“2 bodies will lose their profile: they will no
  longer be editable with the Profile tool”). The body then stretches as a free shape: its arcs
  become ellipses.

<!-- src: c92a1c3ffcc8 -->
  ![The red handle of a cylinder hovered: the bubble warns](../images/en/stretch-08-warning.png)

<!-- src: 433ffd2ab6ae -->
- The parts made by a generator ([Slice](slice.md), [Trim](trim.md),
  [Panel](paneling.md)) follow their source: stretching the panels' module, or a trimmed part,
  stretches the source, and the parts are made again. A cutting plane that does not cross them
  only moves them. But stretching a panel alone, or a piece alone, without the other parts of
  the same source, detaches it from its generator first, then stretches it as a part; so does a
  panel pulled in its thickness, which the paneling sets, or a piece between two planes pulled
  along the planes. The orange bubble says so as soon as the handle is hovered: “1 part will be
  detached from its generator: it will no longer follow its source” (“2 parts will be detached
  from their generator: they will no longer follow their source”). The parts already detached
  do not follow either when their source is stretched: the bubble recalls it, “1 part detached
  from this generator will not follow: it will stay as it is” (“2 parts detached from this
  generator will not follow: they will stay as they are”).

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 9790f224ac45 -->
- [Reorient](reorient.md): change a part's axes, so what “Stretch” lengthens.
- [How Skraft models](modelling.md): parts, instances, “Make Unique”.
