<!-- src: fe67db41c992 -->
# Subtract

<!-- src: 4ae3beed2950 -->
“Subtract” takes a part away from another: a hole, a notch, a mortise. The part **A** is the one
changed, the part **B** the one that changes it. The result erases nothing: B becomes a
“Machining” of A, found again by opening the part, and which can still be moved or deleted.

<!-- src: d79a81e510f3 -->
Where: the “Build” tab, “Reshape” group. No shortcut by default.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 049af9d302ce -->
Here, a cylinder going through a board.

<!-- src: 8ece03fbf279 -->
![A board and a cylinder going through it](../images/en/difference-01-parts.png)

<!-- src: 94a761d7d2c2 -->
1. Choose “Subtract”.

<!-- src: b494ece7419d -->
   ![“Subtract” in the ribbon's “Reshape” group](../images/en/difference-02-tool.png)

<!-- src: 93e73469bfde -->
2. Click the part A to change: the board.
3. Hover the part B: it shows as the machining it will become.

<!-- src: 6bf9bbcfeb8a -->
   ![The cylinder, as B, shown as the machining it will become](../images/en/difference-03-picking.png)

<!-- src: a6ec5008cb61 -->
4. Click it: the board is drilled.

<!-- src: 555300d77634 -->
   ![The drilled board](../images/en/difference-04-drilled.png)

<!-- src: 692f40cfc27b -->
The cylinder is no longer a part of the model: it has become a “Machining” of the board.

<!-- src: e52e50ba9eb2 -->
For several parts A, or several parts B, click them with Shift, then Enter. The steps bar, at the
bottom of the view, says where you are: “Choose the parts A to change”, then “Choose the tool
parts B”.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 2fcff6f3c4d5 -->
“Subtract” takes no typed value: everything is done with clicks.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 60948aeedbe1 -->
They show in the tool's card, under the ribbon, and are kept from one time to the next.

<!-- src: 84dc011ea872 -->
![The options of “Subtract”, numbered as below](../images/en/difference-05-options.png)

<!-- src: 386a0aada3c5 -->
1. **“Scope”: “All Instances”**: the part A itself changes: all its instances are drilled.
2. **“Scope”: “This One”**: only the instance clicked changes; it becomes a part of its own.
3. **“Keep A”**: keeps the part A as it is, and puts the result in a new part.
4. **“Keep B”**: keeps the parts B in the model after the operation; A is hollowed out all the
   same.
5. **“Delete Unused”**: deletes the parts B left with no instance after the operation, even
   named ones.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: 66b82b7eee6d -->
| Step | Key | Effect |
|---|---|---|
| Part A, parts B | Shift + click | Add or remove a part |
| Part A, parts B | Enter | Confirm the parts chosen with Shift |
| Any | Tab | Switch to the other “Scope” |
| Any | Escape | Go back one step |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: e099111f7e49 -->
- “Confirm (Enter) to proceed to the selection of B”: several parts A are chosen; Enter goes on
  to the parts B.
- “Confirm (Enter) to apply the operation”: several parts B are chosen; Enter makes the
  subtraction.
- The current selection does not count: the tool always has you choose A, then B.
- The tool takes whole parts: it is not available in an open part, where only bodies are
  taken.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 7d9953a01f41 -->
- [Unite](union.md), [Intersect](intersection.md): the other operations between parts.
- [Imprint](imprint.md): hollow a shape that follows the part that made it.
- [How Skraft models](modelling.md): blanks, machinings, intersections.
