<!-- src: 42196b1b680c -->
# Flip

<!-- src: 3bc58dca9e4d -->
“Flip” turns a part or a module over in place, as in a mirror: its image through a plane going
through its centre. A selection of several parts is flipped as one block, or each one on itself.

<!-- src: b3cc43ebd44c -->
Where: the “Build” tab, “Manipulate” group.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: ae5eacc2de5b -->
1. Choose “Flip”.

<!-- src: 05f29cf04810 -->
   ![“Flip” in the ribbon's “Manipulate” group](../images/en/flip-01-tool.png)

<!-- src: 7ca5b6a726b5 -->
2. Choose the “Direction”: the axis perpendicular to the mirror plane. The keyboard's arrows
   choose it too: → red, ← green, ↑ blue.
3. Hover the part to flip: the mirror plane shows, in the axis's colour. If parts are already
   selected, the tool takes them: the plane goes through the centre of their common box.

<!-- src: 5bb72cf0076a -->
   ![A board and a cleat selected: the red plane goes through the middle of the board](../images/en/flip-03-plane.png)

<!-- src: 4af66330781c -->
4. Click: the part or the selection is flipped. The cleat goes to the other end of the board.

<!-- src: 59d9b3217eda -->
   ![The board and its cleat flipped: the cleat at the other end](../images/en/flip-04-flipped.png)

<!-- src: 38463996f0ab -->
Without a selection, a click flips the part under the pointer, without selecting it: another
click on it puts it back as it was. With a selection, a click anywhere flips it, then lets it go:
the tool waits for the next part. Esc lets the selection go without flipping it.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: e7b717b7e985 -->
“Flip” takes no typed value: a click flips.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 7ccc7169c6ff -->
They show in the tool's cards, under the ribbon, and are kept from one time to the next.

<!-- src: 05c0979e80bb -->
![The options of “Flip”, numbered as below](../images/en/flip-02-options.png)

<!-- src: edc5c954e0f7 -->
1. **“Selection”: “Context”**: a click takes the part or the module under the pointer, at the
   level of the context open.
2. **“Selection”: “Parts”**: a click takes the part under the pointer, at any depth, without
   going into its modules.
3. **“Direction”: “Red”**: flip along the red axis.
4. **“Direction”: “Green”**: flip along the green axis.
5. **“Direction”: “Blue”**: flip along the blue axis.
6. **“Axes”: “Model”**: the model's axes.
7. **“Axes”: “Context”**: the axes of the module open, or of the part open for its bodies.
8. **“Axes”: “Instance”**: the axes of each part or module. Each one is then flipped on itself,
   about its own centre, and the “Direction” reads in its dimensions: “L” in its length, “W” in
   its width, “T” in its thickness.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: 31b4704baa92 -->
| Step | Key | Effect |
|---|---|---|
| Picking the part | Shift + click | Add or remove a part; release Shift to go on |
| Picking the part | drag | Rectangle: to the right, what it holds; to the left, what it touches |
| Any | → ← ↑ | “Direction”: red, green, blue |
| Any | Tab | Next “Direction” |
| Any | Escape | Let the selection go |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: f3f503684abd -->
- Flipping only changes where the part is, never its definition: its other instances do not
  move.
- A flipped part is mirrored: the [parts list](parts.md) counts it on a row of its own, unless
  it is ticked “Symmetric”.
- For a mirrored copy, the original staying in place, it is the “Mirror” option of
  [Copy Along Line](copy-line.md).
- In “Instance”, with several parts, the selected construction lines do not move.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 430c1fddf27b -->
- [Copy Along Line](copy-line.md): a mirrored copy, beside the original.
- [Rotate](rotate.md): turn instead of flipping.
- [Reorient](reorient.md): change a part's axes without moving it.
