<!-- src: 42196b1b680c -->
# Flip

<!-- src: 3bc58dca9e4d -->
“Flip” replaces a part or module with its mirror image, in place. The mirror plane goes through its
center. If you select several parts, you can flip them as a block or each one on its own.

<!-- src: b3cc43ebd44c -->
Where: “Build” tab, “Manipulate” group.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: ae5eacc2de5b -->
1. Choose “Flip”.

<!-- src: 05f29cf04810 -->
   ![“Flip” in the ribbon's “Manipulate” group](../images/en/flip-01-tool.png)

<!-- src: 7ca5b6a726b5 -->
2. Choose the “Direction”, which is the axis perpendicular to the mirror plane. You can also use the
   arrow keys: → red, ← green, ↑ blue.
3. Hover over the part to flip. The mirror plane appears in the color of the axis. If parts are
   already selected, the tool uses them, and the plane goes through the center of the bounding box
   around them all.

<!-- src: 5bb72cf0076a -->
   ![A board and a cleat are selected, and the red plane goes through the middle of the board](../images/en/flip-03-plane.png)

<!-- src: 4af66330781c -->
4. Click to flip the part or the selection. The cleat is now at the other end of the board.

<!-- src: 59d9b3217eda -->
   ![The board and its cleat after flipping, with the cleat at the other end](../images/en/flip-04-flipped.png)

<!-- src: 38463996f0ab -->
If nothing is selected, a click flips the part under the pointer without selecting it. Click the
part again to flip it back. If there is a selection, a click anywhere flips it and then clears the
selection, and the tool waits for the next part. Press Esc to clear the selection without flipping
it.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: e7b717b7e985 -->
You cannot type a value with “Flip”: just click to flip.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 7ccc7169c6ff -->
The options are in the tool's cards, below the ribbon. Skraft remembers them for the next time you use
the tool.

<!-- src: 05c0979e80bb -->
![The options of “Flip”, numbered as below](../images/en/flip-02-options.png)

<!-- src: edc5c954e0f7 -->
1. **“Selection”: “Context”**: click to select the part or module under the pointer, at the level
   you have opened.
2. **“Selection”: “Parts”**: click to select the part under the pointer, no matter how deeply it is
   nested, without opening the modules that contain it.
3. **“Direction”: “Red”**: flip along the red axis.
4. **“Direction”: “Green”**: flip along the green axis.
5. **“Direction”: “Blue”**: flip along the blue axis.
6. **“Axes”: “Model”**: use the axes of the model.
7. **“Axes”: “Context”**: use the axes of the module you have opened or, when you flip bodies, the
   axes of the part you have opened.
8. **“Axes”: “Instance”**: use the axes of each part or module. Each one is then flipped on its own,
   around its own center, and the “Direction” is named after its dimensions: “L” for its length, “W”
   for its width, “T” for its thickness.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: 31b4704baa92 -->
| Step | Key | Effect |
|---|---|---|
| Selecting the part | Shift + click | Add a part to the selection, or remove it. Release Shift to continue |
| Selecting the part | Drag | Draw a selection rectangle: to the right, it selects what is entirely inside; to the left, everything it touches |
| Any | → ← ↑ | “Direction”: red, green, blue |
| Any | Tab | Go to the next “Direction” |
| Any | Esc | Clear the selection |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: f3f503684abd -->
- Flipping only changes how this instance is placed, never the part's definition, so the other
  instances do not move.
- A flipped part is a mirror image, so the [parts list](parts.md) counts it in a separate row,
  unless “Symmetric” is selected for the part.
- To make a mirrored copy and leave the original in place, use the “Mirror” option of [Copy Along
  Line](copy-line.md).
- With “Instance” and several parts, any guides in the selection do not move.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 430c1fddf27b -->
- [Copy Along Line](copy-line.md): make a mirrored copy next to the original.
- [Rotate](rotate.md): rotate instead of flipping.
- [Reorient](reorient.md): change the axes of a part without moving it.
