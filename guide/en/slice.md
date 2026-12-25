<!-- src: 847b1f0e0419 -->
# Slice

<!-- src: c52169ae72b4 -->
“Slice” cuts parts with parallel planes and keeps every piece. Use it to cut a tabletop into slats
or a panel into pieces, for example. To keep only one side, use [Trim](trim.md) instead. The pieces
stay linked to the original part, which becomes their source part. You can still move the planes or
edit the source, and the pieces follow.

<!-- src: 8a8b2ab63116 -->
Where: “Build” tab, the ▾ menu of the “Reshape” group. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 9cbf13184be1 -->
1. Click the name of the “Reshape” group to open its menu, then choose “Slice”. Click its pin to add
   it to the buttons of the group.

<!-- src: 3ed006a66c71 -->
   ![“Slice” in the menu of the ribbon's “Reshape” group](../images/en/slice-01-tool.png)

<!-- src: 9b30c9ebc47d -->
2. Click the part to slice. If parts are already selected, the tool uses them and goes straight to
   the next step.
3. Click the reference face. The planes will be parallel to it. The face can be anywhere in the
   model. Here, it is the end of the board, which is outlined in magenta when you hover over it.

<!-- src: 0414a4554306 -->
   ![The end of the board, outlined in magenta, is the reference face](../images/en/slice-03-reference.png)

<!-- src: 4d68e7259373 -->
4. Move the pointer. A plane parallel to the reference follows it and displays its distance. Click
   to slice at that position, or type the distance, `300`, then press Enter.

<!-- src: 2a548ebcb330 -->
   ![A plane 300 mm from the end of the board](../images/en/slice-04-plane.png)

<!-- src: 9425cfd7f216 -->
5. To make several equal pieces, type `/4`, then press Enter. The board is cut into four.

<!-- src: 436277ac6b93 -->
   ![Three planes cut the board into four 250 mm pieces](../images/en/slice-05-four.png)

<!-- src: 49ffc61fc012 -->
![The four pieces are the same part, placed four times](../images/en/slice-06-sliced.png)

<!-- src: 37f8f3c0e8ad -->
The board is now a module, "Slicing#1", that contains the four pieces. Because they are equal, they
are a single part, "Part#1", placed four times, and the “Parts list” counts four of it (see the
“Reuse Parts” option below). The module is an ordinary module: you can ungroup it, and the pieces
stay linked to their source. Each piece contains a body named "Slice", which is its share of the
source. The body has dashed edges when you open the part, and a purple mark on the right of its row
in the navigator reminds you that it follows a source (see [Recognizing a body that
follows](bodies.md#recognizing-a-body-that-follows)).

<!-- src: b319dfade868 -->
You can edit the slicing later. Right-click a piece or the module, in the navigator or in the view,
and choose “Edit the Slice” or “Edit the Source Part”. If the piece is open, you can also
double-click its "Slice" body. “Edit the Slice” opens “Slice” again on the whole source, with its
planes displayed. You can move the planes, or change their number or the reference face. Click
outside the dashed frame or press Enter to apply the changes. Press Esc or use Undo to discard them
(a second Undo reverts the previous action). “Edit the Source Part” opens the source so that you can
edit it like any part, with all the tools: add a machining, a stretch or a round, for example. The
pieces are hidden while the source is open so that they do not cover it, and they follow your
changes. Stretching the module also stretches the source. If you stretch a single piece, it is
detached first, and the tool warns you when you hover over the grip. A round or chamfer added to a
piece remains when the source changes. To make a piece independent of its source, right-click it and
choose “Detach”. If you then edit the slicing again, its planes are still there, but the detached
piece is not made again, even if you add a plane. Its length is marked with a hollow, crossed-out
dot. Hover over the dot to see this message: “Detached slice: its planes are still there, but the
part is no longer generated and no longer follows the source. To get a slice again, remove one of
its planes, then put it back”.

<!-- src: 565912f91b92 -->
To restore the whole board, choose “Remove the Slice” from the same menu, on a piece or on the
module. The board returns to its place, in the current state of its source. The pieces are removed,
along with anything you added to them. Detached pieces stay, and a message reminds you of this. If
you sliced a panel, it becomes a panel of its [paneling](paneling.md) again.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: de43e68064a3 -->
See [Typing values](values.md).

<!-- src: 99ec82a0a9ed -->
- **The distance** (“Distance”): for example `300`, the distance from the reference face to the
  plane.
- **Several planes**: `5x` places five planes, and `/5` cuts into five pieces. In both cases, the
  pieces are equal across the whole selection, starting from the end closest to the reference.
- **Spacings** (“Spacings”): `600;` makes the first piece 600 mm long, `;300` makes the last piece
  300 mm long, and `600;;300` does both. The other pieces share the remaining length equally.
- **Right after slicing**: type another value to redo the slicing in the same place, on the same
  parts and from the same reference. A single undo reverts it. For example, if you type `/5` after
  `/4`, the board is cut into five pieces instead of four. A distance typed after several planes
  gives a single plane, and `5x` typed after a distance gives several. The next slicing starts with
  these values.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 7ccc7169c6ff -->
The options are in the tool's cards, below the ribbon. Skraft remembers them for the next time you use
the tool.

<!-- src: ca91adf7135c -->
![The options of “Slice”, numbered as in the list below](../images/en/slice-02-options.png)

<!-- src: f38c2756f911 -->
1. **“Selection”: “Context”**: a click selects the part or module under the pointer, at the level of
   the open context.
2. **“Selection”: “Parts”**: a click selects the part under the pointer, no matter how deeply it is
   nested.
3. **“Reference”: “Face”**: the planes are parallel to a face you click.
4. **“Reference”: “3 points”**: the planes are parallel to the plane that passes through three
   points you click. A line appears after the first point, then a triangle. The third point confirms
   the plane.
5. **“Axes”: “Model”**: the arrow keys use the axes of the model.
6. **“Axes”: “Context”**: the arrow keys use the axes of the module you have opened.
7. **“Axes”: “Instance”**: the arrow keys use the axes of the part itself.
8. **“Scope”: “This One”**: only the instance you slice changes. The others remain whole.
9. **“Scope”: “All Instances”**: all the instances of the part are sliced.
10. **“Reuse Parts”**: pieces with the same shape are instances of a single part. This option is on
    by default.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: f727f17f62bf -->
The alternate key is Cmd on a Mac and Alt on other systems.

<!-- src: 84e2c5810784 -->
| Step | Key | Effect |
|---|---|---|
| Selecting parts | Click | Select a part, or all the parts of a module |
| Selecting parts | Shift | Add a part to the selection, or remove it |
| Selecting parts | Drag | Select the parts in a rectangle (→ fully inside, ← touched) |
| Reference | Click | Select the face, or place a point (“3 points”) |
| Reference | → ← ↑ | Start from the end of the selection, along the red, green or blue axis |
| Reference (“3 points”) | → ← ↑, ↓ | Lock the next point on an axis, or unlock it |
| Reference (“3 points”) | Esc | Remove the last point |
| Plane | Click | Slice |
| Plane | → ← ↑, ↓ | Change the axis, or return to the plane you chose |
| Plane | Shift + / − | Add or remove a plane |
| Plane | Alternate key | Switch the “Scope” |
| Any | Tab | Switch to the other “Reference” |
| Any | Esc | Go back to the previous step |
| Editing the slicing | Enter, click outside the frame | Apply the changes |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 2a21ad456610 -->
- “Slice” only works on whole parts. It is not available inside a part you have opened, where you
  can only select bodies.
- “The plane does not cross any part”: the plane misses the selection.
- “12 pieces do not fit in the selection”: the spacings you typed are longer than the selection.
- “1 is not a valid divisor”: `/` needs at least two pieces.
- “This point does not define a plane with the first two”: with “3 points”, the third point is in
  line with the first two.
- “There is no face under the cursor”: you clicked where there is no face to use as the reference.
- The planes stay at the same place in the part, at the distance you typed. The exception is a
  single part divided into equal pieces (`/4`): the division adapts when the part gets longer.
- Slicing a module slices the parts inside it. Each part becomes a separate slicing.
- With “Reuse Parts”, two pieces are the same part only if moving or rotating one makes it match the
  other. Mirroring does not count: a piece and its mirror image are two different parts to make.
- Pieces are grouped again each time you slice or edit the slicing. If you change a single cut to
  `/4`, for example, you get a single part. A piece you have already modified (with a round, an
  extra body, a covering, another material or a description) remains a separate part. If a change to
  the source makes a piece different from the others, it becomes a separate part and stays that way.
- After slicing, the parts are renumbered in order ("Part#1", "Part#2"…). Parts you have renamed
  keep their names.
- If you slice several copies of a part at the same place, they stay identical: their pieces are the
  same parts. A selected copy that the plane does not cross keeps its shape.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 143067c80dbc -->
- [Trim](trim.md): cut a part and keep only one side.
- [Stretch](stretch.md): lengthen a part, or the source of a slicing.
- [Round](round.md): round the edges of a piece.
- [How Skraft models](modelling.md): parts and their bodies.
