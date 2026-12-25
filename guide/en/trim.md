<!-- src: c4a73ee021ee -->
# Trim

<!-- src: d1b4b2d18c5d -->
“Trim” cuts parts with a plane and keeps only one side. Use it to cut a board to length, remove an
end or cut something that sticks out flush. The result is the same part, only shorter: it has the
same name and the same instances, and no module is created around it. The trimmed part stays linked
to the original part, which becomes its source part. You can still move the plane or edit the
source, and the part follows.

<!-- src: 8a8b2ab63116 -->
Where: “Build” tab, the ▾ menu of the “Reshape” group. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: e8c5fba2bdca -->
1. Click the name of the “Reshape” group to open its menu, then choose “Trim”. Click its pin to add
   it to the buttons of the group.

<!-- src: 7fc1a85d0b6e -->
   ![“Trim” in the menu of the ribbon's “Reshape” group](../images/en/trim-01-tool.png)

<!-- src: d8ce727fc941 -->
2. Click the part to trim. If parts are already selected, the tool uses them and goes straight to
   the next step.
3. Click the reference face. The plane will be parallel to it. The face can be anywhere in the
   model. Here, it is the end of the board, which is outlined in magenta when you hover over it.
4. Move the pointer. The plane follows it, parallel to the reference, and displays its distance.
   Click to place it at that position, or type the distance, `250`, then press Enter.

<!-- src: 88c4a9bfe279 -->
   ![A plane 250 mm from the end of the board](../images/en/trim-03-plane.png)

<!-- src: 959628b93dc8 -->
5. Move the pointer to the side you want to keep. The part appears as it will be after trimming, and
   an arrow points to the side that is kept. Click to trim.

<!-- src: 44af9ab66844 -->
   ![The right side is kept, as shown by the arrow that starts from the plane](../images/en/trim-04-side.png)

<!-- src: a997ca89454b -->
![The board trimmed to 750 mm](../images/en/trim-05-trimmed.png)

<!-- src: adca25113fe6 -->
The board is still the same part in the “Parts list”, but it is now 750 mm long. It contains a body
named "Fragment", which is the share of the source that it keeps. The body has dashed edges when you
open the part, and a purple mark on the right of its row in the navigator reminds you that it
follows a source (see [Recognizing a body that follows](bodies.md#recognizing-a-body-that-follows)).

<!-- src: 4fc91f1b4cca -->
You can edit the trimming later. Right-click the part, in the navigator or in the view, and choose
“Edit the Trim” or “Edit the Source Part”. If the part is open, you can also double-click its
"Fragment" body. “Edit the Trim” opens “Trim” again on the whole source, with its plane displayed
and an arrow pointing to the side that is kept. You can type another distance, click the plane to
move it, or click a face of the source to use it as the new reference. Click outside the dashed
frame or press Enter to apply the changes. Press Esc or use Undo to discard them (a second Undo
reverts the previous action). “Edit the Source Part” opens the source so that you can edit it like
any part, with all the tools. The trimmed part follows your changes. To make the part independent of
its source, right-click it and choose “Detach”.

<!-- src: fe459b272a75 -->
To restore the previous shape of the part, choose “Remove the Trim” from the same menu. The part
keeps its name and its place, but loses anything you added to it since.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: de43e68064a3 -->
See [Typing values](values.md).

<!-- src: 595a6a194372 -->
- **The distance** (“Distance”): for example `250`, the distance from the reference face to the
  plane.
- **Right after trimming**: type another distance, such as `400`, to redo the trimming in the same
  place. The same side is kept, so you do not have to choose it again. A single undo reverts it.
  Shift then uses this new distance.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 7ccc7169c6ff -->
The options are in the tool's cards, below the ribbon. Skraft remembers them for the next time you use
the tool.

<!-- src: 6bf035f76567 -->
![The options of “Trim”, numbered as in the list below](../images/en/trim-02-options.png)

<!-- src: 91fc5906242b -->
1. **“Selection”: “Context”**: a click selects the part or module under the pointer, at the level of
   the open context.
2. **“Selection”: “Parts”**: a click selects the part under the pointer, no matter how deeply it is
   nested.
3. **“Reference”: “Face”**: the plane is parallel to a face you click.
4. **“Reference”: “3 points”**: the plane is parallel to the plane that passes through three points
   you click. A line appears after the first point, then a triangle. The third point confirms the
   plane.
5. **“Axes”: “Model”**: the arrow keys use the axes of the model.
6. **“Axes”: “Context”**: the arrow keys use the axes of the module you have opened.
7. **“Axes”: “Instance”**: the arrow keys use the axes of the part itself.
8. **“Scope”: “This One”**: only the instance you trim changes. The others remain whole.
9. **“Scope”: “All Instances”**: all the instances of the part are trimmed.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: f727f17f62bf -->
The alternate key is Cmd on a Mac and Alt on other systems.

<!-- src: 2f4a92335dcd -->
| Step | Key | Effect |
|---|---|---|
| Selecting parts | Click | Select a part, or all the parts of a module |
| Selecting parts | Shift | Add a part to the selection, or remove it |
| Selecting parts | Drag | Select the parts in a rectangle (→ fully inside, ← touched) |
| Reference | Click | Select the face, or place a point (“3 points”) |
| Reference | → ← ↑ | Start from the end of the selection, along the red, green or blue axis |
| Reference (“3 points”) | → ← ↑, ↓ | Lock the next point on an axis, or unlock it |
| Reference (“3 points”) | Esc | Remove the last point |
| Plane | Click | Place the plane, then choose the side |
| Plane | → ← ↑, ↓ | Change the axis, or return to the plane you chose |
| Plane | Shift | Use the last distance again |
| Plane | Alternate key | Switch the “Scope” |
| Side | Click | Keep the side where the pointer is |
| Any | Tab | Switch to the other “Reference” |
| Any | Esc | Go back to the previous step |
| Editing the trimming | Enter, click outside the frame | Apply the changes |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: be7aa8a11fe3 -->
- “Trim” only works on whole parts. It is not available inside a part you have opened, where you can
  only select bodies.
- “The plane does not cross any part”: the plane misses the selection.
- “This point does not define a plane with the first two”: with “3 points”, the third point is in
  line with the first two.
- “There is no face under the cursor”: you clicked where there is no face to use as the reference.
- Selected parts that are entirely on the side being removed disappear, even inside a module. They
  are erased along with the trimming, and a single Undo restores them.
- The plane stays at the same place in the part, at the distance you typed. It does not adapt when
  the part gets longer.
- Trimming a module trims each of the parts inside it.
- If you trim several copies of a part at the same place, they stay identical: they are still the
  same part. A selected copy that the plane does not cross keeps its shape.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: eae06037cab5 -->
- [Slice](slice.md): cut a part into pieces and keep them all.
- [Stretch](stretch.md): lengthen a part, or the source of a trimming.
- [How Skraft models](modelling.md): parts and their bodies.
