<!-- src: a19613cd38ae -->
# Panel

<!-- src: 7b39ccb8bedf -->
“Panel” lines the faces of a part with panels of a given thickness. For example, you can draw a
cabinet carcass as a simple volume, then turn it into sides, a top, a bottom and a back. The panels
stay linked to the original volume, which becomes their source part. You can still change the
selected faces, the thickness or the joints, or edit the source, and the panels follow.

<!-- src: 2e0e79c754b9 -->
Where: “Build” tab, the ▾ menu of the “Reshape” group. No default shortcut. It is also
among the quick tools, offered after each creation.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 0116a187de21 -->
1. Click the name of the “Reshape” group to open its menu, then choose “Panel”. Click its pin to add
   it to the buttons of the group.

<!-- src: e2c95b594677 -->
   ![“Panel” in the menu of the ribbon's “Reshape” group](../images/en/paneling-01-tool.png)

<!-- src: c61792d49cad -->
2. Click the part to panel, no matter how deeply it is nested. The tool only works on parts, never
   on modules. If a part is already selected, the tool uses it and goes straight to the next step.
   The edges of the part are drawn as a wireframe, and each flat face has a gray dot. The face under
   the pointer is tinted magenta.

<!-- src: a8c1130245ec -->
   ![The volume of the carcass, with a dot on each face](../images/en/paneling-03-dots.png)

<!-- src: 0da5d364c794 -->
3. Click the dots of the faces to line, or drag from one dot to another. The dots turn magenta, and
   the panels appear as they will be. **The order matters**: with a flat joint, the first panel runs
   all the way through and the next one butts against it. Here, the order is the top, the bottom,
   the two sides, then the back. The front face stays open. Click a dot again to deselect its face.

<!-- src: 8ebf692e4ed8 -->
   ![The top and bottom run all the way through, the sides fit between them, and the back fits between the sides](../images/en/paneling-04-panels.png)

<!-- src: c90c5631f81b -->
4. If you need another thickness, type it, for example `19`, then press Enter.
5. Press Enter, or click ✓ in the steps bar, to make the panels.

<!-- src: 641fddc4f45d -->
   ![The finished carcass, made of five panels](../images/en/paneling-05-made.png)

<!-- src: 607f6a1e5661 -->
The volume is now a module, "Paneling#1", that contains the panels. Each panel is a part in the
“Parts list”. Here, the top and bottom have the same shape, so they are two instances of a single
part, and so are the sides. Each panel contains a body named "Panel". The body has dashed edges when
you open the part, and a purple mark on the right of its row in the navigator reminds you that it
follows a source (see [Recognizing a body that follows](bodies.md#recognizing-a-body-that-follows)).

<!-- src: ee54acee7177 -->
You can edit the paneling later. Right-click a panel or the module, in the navigator or in the view,
and choose “Edit the Paneling” or “Edit the Source Part”. If the panel is open, you can also
double-click its "Panel" body. This is also how you get to a panel that its source can no longer
make because its face is gone: nothing is visible in the view, but the panel still has its row in
the navigator. “Edit the Paneling” opens “Panel” again on the source, with its dots and panels
displayed. You can select or deselect faces, and change the thickness, the direction or the joints.
Click outside the dashed frame or press Enter to apply the changes. Press Esc or use Undo to discard
them (a second Undo reverts the previous action). “Edit the Source Part” opens the source so that
you can edit it like any part, with all the tools. The panels are hidden while the source is open,
and they follow your changes, along with their joints. Stretching the module also stretches the
source, which is drawn with dashed lines while you stretch it. If you stretch a single panel, it is
detached first, then stretched like any other part, in any direction, including its thickness. The
tool warns you when you hover over the grip. To make a panel independent of its source, right-click
it and choose “Detach”.

<!-- src: 1840f2a82f27 -->
To return to the original volume, even much later, choose “Remove the Paneling” from the same menu,
on a panel or on the module.

<!-- src: 1c3917848bfb -->
![The right-click menu of a panel, with “Remove the Paneling” below “Edit the Paneling”](../images/en/paneling-09-remove.png)

<!-- src: 52d8973fb3b5 -->
The volume returns to its place, in the current state of its source. The panels are removed, along
with any machinings you added to them and anything you made from them afterward, such as a side you
sliced. Detached panels stay, and a message reminds you of this. Undo restores everything.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: de43e68064a3 -->
See [Typing values](values.md).

<!-- src: e14b05a95fe7 -->
- **The thickness** (“Thickness”): type `19` or `19x` to set the thickness of the panels. You can
  type it at any time. Before you select a part, it sets the thickness of the next panels. Once a
  part is selected, you can type it before or after selecting the faces. The thickness is kept for
  the next panelings.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 7ccc7169c6ff -->
The options are in the tool's cards, below the ribbon. Skraft remembers them for the next time you use
the tool.

<!-- src: ac2544d35317 -->
![The options of “Panel”, numbered as in the list below](../images/en/paneling-02-options.png)

<!-- src: 7647d9ed1348 -->
1. **“Thickness”**: the thickness of the panels, initially 18 mm.
2. **“Direction”: “Inward”**: the panels are inside the volume, so its outer dimensions stay the
   same.
3. **“Direction”: “Outward”**: the panels are outside the volume, so its inner dimensions stay the
   same.
4. **“Joint”: “Flat Joint”**: at each edge, the first panel you selected runs all the way through
   and the next one butts against it.
5. **“Joint”: “Miter Joint”**: at each edge, the two panels are cut along the bisector of the angle.
   Changing the joint type resets any edges you have switched by clicking them.
6. **“Scope”: “This One”**: only the instance you panel changes. The others remain volumes.
7. **“Scope”: “All Instances”**: all the instances of the part are paneled.
8. **“Reuse Parts”**: panels with the same shape are instances of a single part.
9. **“Mirror Layout”**: when used with the previous option, panels that are mirror images of each
   other, such as the opposite sides of a carcass, are also a single part, placed as a mirrored
   copy.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: ee1f0a7847f6 -->
On a Mac, the copy key is Option and the alternate key is Cmd. On other systems, they are Ctrl and
Alt.

<!-- src: 161668d73759 -->
| Step | Key | Effect |
|---|---|---|
| Selecting the part | Click | Select the part |
| Selecting the part | Shift | Add a part to the selection, or remove it |
| Faces | Click a dot | Select the face, or deselect it if it is already selected |
| Faces | Drag over the dots | Select the faces in order, or deselect them if the first one is already selected |
| Faces | Copy key | Select all the faces with the same shape, which are highlighted when you hover over one of them |
| Faces | Click an edge | Switch its joint between flat joint and miter joint |
| Faces | Shift on a dot | Click to switch all the edges between this face and the selected faces at once |
| Faces | Alternate key | Switch the “Scope” |
| Faces | Tab | Switch to the other “Direction” |
| Faces | Enter | Make the panels |
| Faces | Esc | Deselect the faces and go back to selecting the part |
| Editing the paneling | Enter, click outside the frame | Apply the changes |
| Editing the paneling | Esc | Discard the changes |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 72e0159528fe -->
- “Panel” only works on whole parts. It is not available inside a part you have opened, where you
  can only select bodies.
- “This part has no flat face to panel”: only flat faces have a dot. Curved faces, such as a
  cylinder or a round, do not have one, but they still limit the panels next to them.
- “There is no face to panel”: you pressed Enter without selecting a face.
- “The thickness must be positive”: you typed a thickness of zero or less.
- If a panel cannot be computed, it is missing from the preview and its dot turns red. Hover over
  the dot to see “This panel cannot be computed with these settings”. You cannot confirm while a dot
  is red: “One of the panels cannot be computed. Change the thickness, the order of the faces or the
  joints”.
- In the “Inward” direction, a panel never extends outside the part. If a chamfer smaller than the
  thickness would let it stick out, the panel is cut flush with the next face. In the “Outward”
  direction, a panel never enters the part. If it faces a wall that is too close, it is notched.
- Two panels that do not share an edge never overlap, for example behind a round whose radius is
  smaller than the thickness. With “Flat Joint”, the panel you selected first runs all the way
  through and the next one butts against it. With “Miter Joint”, both are cut halfway and can still
  be the same part.
- “This panel would be thinner than you asked, because the part or another panel leaves no room for
  it”: this message appears on a red dot, for example with two 18 mm panels in a part 30 mm wide, or
  a 40 mm panel in a 30 mm groove. Reduce the thickness or deselect one of the faces.
- A dot can be red as soon as you hover over the part, before anything is computed. Hover over the
  dot to see “This face cannot be paneled, because the part cannot tell it apart from another face”.
  This happens when a face is cut in two, for example by a groove: the part still treats both pieces
  as the same face. Clicking the dot does not select the face.
- The face of a detached panel (after “Detach”, or after stretching a single panel) is still
  selected when you edit the paneling again, but its dot is hollow and crossed out, and its panel is
  not drawn. Hover over the dot to see “Detached panel: this face still affects the joints of the
  others, but its panel is no longer generated. To get a panel again, deselect the face, then select
  it again”. Confirming does not make the panel again.
- If you move a panel, it keeps its offset. If you then open the paneling or the source part from
  that panel, it appears where the other panels are. The volume also returns there if you remove the
  paneling.
- Holes in a face are ignored: its panel is solid.
- If a curved face continues smoothly from the face next to it, as a round does, the panel is cut
  square where the curve starts. A side, for example, stops where the round begins.
- If a curved face meets the face next to it at an angle, such as the bowed front of a carcass or
  the curved side of a cylinder segment, the edge of the panel follows the curve exactly, whether it
  bulges outward or inward.

<!-- src: c70b72b65b13 -->
  ![A carcass with a bowed front: the top and bottom follow the front, and the front edges of the sides follow its curve](../images/en/paneling-06-bow.png)

<!-- src: 1130534165d3 -->
- Along a round or a circle, the edge of the panel is an exact curve that matches the panels next to
  it. If the panel runs under the edges of the sides, the radius of its round increases by the
  thickness. If it butts against them, the radius decreases. Either way, there is no step where they
  meet. If an arc meets a side at an angle, it keeps the outline of the part: the top of a bowed
  carcass, made after its sides, follows the front without being set back. The lid of a cylinder is
  a flush disk.
- Parts are numbered in the order you selected the faces ("Part#1", "Part#2"…). They are renumbered
  when you edit the paneling or when a panel becomes a separate part. Parts you have renamed keep
  their names.
- Panels with the same shape remain a single part until a change to the source makes them different.
  They then become separate parts.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: abcace32e8cc -->
- [Slice](slice.md): cut a part into pieces, all linked to their source.
- [Trim](trim.md): cut a part and keep only one side.
- [Stretch](stretch.md): lengthen the module along with its source, or a single panel, which is then
  detached.
- [How Skraft models](modelling.md): parts and their bodies.
