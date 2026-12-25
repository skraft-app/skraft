<!-- src: fe67db41c992 -->
# Subtract

<!-- src: 4ae3beed2950 -->
“Subtract” cuts one part out of another to make a hole, a notch or a mortise. Part **A** is the part
you change, and part **B** is the part that cuts into it. Nothing is lost: B becomes a “Machining”
of A. Open the part to find it again, and to move or delete it.

<!-- src: d79a81e510f3 -->
Where: “Build” tab, “Reshape” group. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 049af9d302ce -->
In this example, a cylinder goes through a board.

<!-- src: 8ece03fbf279 -->
![A board and a cylinder going through it](../images/en/difference-01-parts.png)

<!-- src: 94a761d7d2c2 -->
1. Choose “Subtract”.

<!-- src: b494ece7419d -->
   ![“Subtract” in the ribbon's “Reshape” group](../images/en/difference-02-tool.png)

<!-- src: 93e73469bfde -->
2. Click part A, the part to change. Here, it is the board.
3. Hover over part B. It appears as the machining it will become.

<!-- src: 6bf9bbcfeb8a -->
   ![The cylinder, as B, shown as the machining it will become](../images/en/difference-03-picking.png)

<!-- src: a6ec5008cb61 -->
4. Click part B to drill the board.

<!-- src: 555300d77634 -->
   ![The drilled board](../images/en/difference-04-drilled.png)

<!-- src: 692f40cfc27b -->
The cylinder is no longer a part of the model. It is now a “Machining” of the board.

<!-- src: e52e50ba9eb2 -->
To choose several parts A, or several parts B, hold Shift and click each of them, then press Enter.
The steps bar, at the bottom of the view, tells you what to do next: “Choose the parts A to change”,
then “Choose the tool parts B”.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 2fcff6f3c4d5 -->
You cannot type values in “Subtract”. Everything is done by clicking.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 60948aeedbe1 -->
The options are in the tool's card, below the ribbon. Skraft remembers them for the next time you use
the tool.

<!-- src: 84dc011ea872 -->
![The options of “Subtract”, numbered as below](../images/en/difference-05-options.png)

<!-- src: 386a0aada3c5 -->
1. **“Scope”: “All Instances”**: part A itself changes, so all its instances are drilled.
2. **“Scope”: “This One”**: only the instance you click changes. It becomes a separate part.
3. **“Keep A”**: leaves part A as it is and creates a new part for the result.
4. **“Keep B”**: keeps the parts B in the model after the operation. A is cut in the same way.
5. **“Delete Unused”**: deletes any part B that has no instances left after the operation, even if
   you have named it.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: 66b82b7eee6d -->
| Step | Key | Effect |
|---|---|---|
| Part A, parts B | Shift + click | Add or remove a part |
| Part A, parts B | Enter | Confirm the parts chosen with Shift |
| Any | Tab | Switch to the other “Scope” |
| Any | Esc | Go back one step |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: e099111f7e49 -->
- “Confirm (Enter) to proceed to the selection of B”: you have chosen several parts A. Press Enter
  to move on to the parts B.
- “Confirm (Enter) to apply the operation”: you have chosen several parts B. Press Enter to subtract
  them from A.
- The current selection is ignored. The tool always asks you to choose A, then B.
- The tool works on whole parts. It is not available inside a part you have opened, where you can
  only pick bodies.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 7d9953a01f41 -->
- [Unite](union.md) and [Intersect](intersection.md): the other operations between parts.
- [Imprint](imprint.md): cut a shape that follows the part it was made from.
- [How Skraft models](modelling.md): blanks, machinings and intersections.
