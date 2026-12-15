<!-- src: 93d4fb0b6b6a -->
# Intersect

<!-- src: e979bca8cc95 -->
“Intersect” keeps of the part **A** only what is also in the part **B**: a quarter disc taken
from a board and a disc, a profile cut out of a block. B becomes an intersection of A, found again
by opening the part, and which can still be moved or deleted.

<!-- src: 8a8b2ab63116 -->
Where: the “Build” tab, the ▾ menu of the “Reshape” group. No shortcut by default.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: d3b84454952c -->
Here, a 300 × 300 board lying on a quarter of a disc 300 in radius.

<!-- src: 2c85211d88b8 -->
![A board and a disc overlapping on a quarter](../images/en/intersection-01-parts.png)

<!-- src: 353fc44a4bdc -->
1. Click the name of the “Reshape” group to open its menu, then choose “Intersect”. Its pin adds it
   to the group's buttons.

<!-- src: 16bc8efd349a -->
   ![“Intersect” in the menu of the ribbon's “Reshape” group](../images/en/intersection-02-tool.png)

<!-- src: c799f4bd43b3 -->
2. Click the part A, the board, then the part B, the disc: only what is in both is left.

<!-- src: 468e252868f5 -->
   ![The quarter disc left](../images/en/intersection-03-quarter.png)

<!-- src: e52e50ba9eb2 -->
For several parts A, or several parts B, click them with Shift, then Enter. The steps bar, at the
bottom of the view, says where you are: “Choose the parts A to change”, then “Choose the tool
parts B”.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: ada592f2b2f8 -->
“Intersect” takes no typed value: everything is done with clicks.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 60948aeedbe1 -->
They show in the tool's card, under the ribbon, and are kept from one time to the next.

<!-- src: 6b4ba923db44 -->
![The options of “Intersect”, numbered as below](../images/en/intersection-04-options.png)

<!-- src: 147662d4ccc3 -->
1. **“Scope”: “All Instances”**: the part A itself changes, and all its instances with it.
2. **“Scope”: “This One”**: only the instance clicked changes; it becomes a part of its own.
3. **“Keep A”**: keeps the part A as it is, and puts the result in a new part.
4. **“Keep B”**: keeps the parts B after the operation.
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

<!-- src: c5bb759794b5 -->
- “Confirm (Enter) to proceed to the selection of B”: several parts A are chosen; Enter goes on
  to the parts B.
- “Confirm (Enter) to apply the operation”: several parts B are chosen; Enter makes the intersection.
- The current selection does not count: the tool always has you choose A, then B.
- The tool takes whole parts: it is not available in an open part, where only bodies are
  taken.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 97190b24a0a8 -->
- [Unite](union.md), [Subtract](difference.md): the other operations between parts.
- [How Skraft models](modelling.md): blanks, machinings, intersections.
