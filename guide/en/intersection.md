<!-- src: 93d4fb0b6b6a -->
# Intersect

<!-- src: e979bca8cc95 -->
“Intersect” keeps only the portion of part **A** that is also inside part **B**. Use it to make a
quarter disk from a board and a disk, or to cut a profile out of a block. B becomes an intersection
of A. Open the part to find it again, and to move or delete it.

<!-- src: 8a8b2ab63116 -->
Where: “Build” tab, the ▾ menu of the “Reshape” group. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: d3b84454952c -->
In this example, a 300 × 300 mm board lies over one quarter of a disk with a radius of 300 mm.

<!-- src: 2c85211d88b8 -->
![A board and a disk that overlap over a quarter of the disk](../images/en/intersection-01-parts.png)

<!-- src: 353fc44a4bdc -->
1. Click the name of the “Reshape” group to open its menu, then choose “Intersect”. Click its pin to
   add it to the buttons of the group.

<!-- src: 16bc8efd349a -->
   ![“Intersect” in the menu of the ribbon's “Reshape” group](../images/en/intersection-02-tool.png)

<!-- src: c799f4bd43b3 -->
2. Click part A, the board, then part B, the disk. Only the area they have in common remains.

<!-- src: 468e252868f5 -->
   ![The quarter disk that remains](../images/en/intersection-03-quarter.png)

<!-- src: e52e50ba9eb2 -->
To choose several parts A, or several parts B, hold Shift and click each of them, then press Enter.
The steps bar, at the bottom of the view, tells you what to do next: “Choose the parts A to change”,
then “Choose the tool parts B”.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: ada592f2b2f8 -->
You cannot type values in “Intersect”. Everything is done by clicking.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 60948aeedbe1 -->
The options are in the tool's card, below the ribbon. Skraft remembers them for the next time you use
the tool.

<!-- src: 6b4ba923db44 -->
![The options of “Intersect”, numbered as below](../images/en/intersection-04-options.png)

<!-- src: 147662d4ccc3 -->
1. **“Scope”: “All Instances”**: part A itself changes, along with all its instances.
2. **“Scope”: “This One”**: only the instance you click changes. It becomes a separate part.
3. **“Keep A”**: leaves part A as it is and creates a new part for the result.
4. **“Keep B”**: keeps the parts B after the operation.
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

<!-- src: c5bb759794b5 -->
- “Confirm (Enter) to proceed to the selection of B”: you have chosen several parts A. Press Enter
  to move on to the parts B.
- “Confirm (Enter) to apply the operation”: you have chosen several parts B. Press Enter to
  intersect them with A.
- The current selection is ignored. The tool always asks you to choose A, then B.
- The tool works on whole parts. It is not available inside a part you have opened, where you can
  only pick bodies.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 97190b24a0a8 -->
- [Unite](union.md) and [Subtract](difference.md): the other operations between parts.
- [How Skraft models](modelling.md): blanks, machinings and intersections.
