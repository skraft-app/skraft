<!-- src: 816509a38483 -->
# The parts list

<!-- src: 71d881f1b3e2 -->
The “Parts list” workspace counts the model's parts: what is placed, in which material, of
which size, in how many copies. It is the first step towards a cut list.

<!-- src: 76897de0b6e3 -->
1. The ribbon's first button, which bears the workspace's name, opens their list: choose
   “Parts list”.

<!-- src: 39a9760b8a85 -->
   ![“Parts list” in the menu of the workspaces](../images/en/parts-01-switch.png)

<!-- src: 7b6e171fce87 -->
2. The table shows on the left, the 3D view on the right. Drag the line between them to give
   more room to one or the other; a double click puts it back in the middle.

<!-- src: 56922084d526 -->
   ![A small shelf: two uprights, three shelves, a top](../images/en/parts-02-list.png)

<!-- src: df9b37870df1 -->
## What the table counts

<!-- src: 5fe434862d65 -->
One row per part, however many copies it has: the two uprights of a shelf are a single row,
with 2 in the “Qty” column. The columns:

<!-- src: 62a5a69a906d -->
- “Name”: the part's name;
- “Material”: its material, or “None”;
- “Length”, “Width”, “Thickness”: its dimensions, along its red, green and blue axes;
- “Qty”: how many times it is placed in the model, hidden parts included.

<!-- src: 7d224b5786d9 -->
What you set in the “Source” of a part or an assembly, in the “Entity Info”, changes what is
counted:

<!-- src: e0e504277264 -->
- “Made”: the part is a row; a made assembly is not one, its parts are;
- “Bought”: a single row, without detailing what it holds (a drawer slide is one article);
- “Existing”: no row (a wall, an appliance already there).

<!-- src: 5c273eaac9a3 -->
## Groups

<!-- src: c502ac5f4086 -->
The rows are sorted by material and by standard dimension, as they are bought: the 18 parts of a
sheet together, the 22 ones apart. A group's header gives the material and its dimension (Birch
plywood · 18), what is to be bought (a sheet's area, solid wood's volume, a profile's length) and
the number of parts. A click on the header folds or unfolds the group. The bought items, then the
parts without material, come last.

<!-- src: e58d33fe862a -->
The standard dimension comes from the [material's category](materials.md): a sheet's thickness,
a profile's section, solid wood's rough thickness (the smallest that covers the part and its
allowance). A part whose dimension is not in the list makes its own group, marked with a
triangle: the “Add” button adds that dimension to the material's standards.

<!-- src: 6195c0128210 -->
![The top, 25 thick, off standard: “Add” adds it to the sheet's thicknesses](../images/en/parts-05-groups.png)

<!-- src: 22e01fa1afe9 -->
A triangle before a part's name points out a thickness larger than its width: its axes probably
need setting again with [Reorient](reorient.md).

<!-- src: 1abdbc9323f3 -->
## Sorting

<!-- src: 1b5acee5a8c8 -->
A click on a column's title sorts the rows of each group by it, a second click the other way. A
small arrow beside the title tells which. Names and materials are sorted from A to Z, numbers
from the largest to the smallest.

<!-- src: 2c2f4e6934db -->
![Sorted by quantity: the shelves first](../images/en/parts-03-sorted.png)

<!-- src: f9a13a20d8c3 -->
## Finding a part in the model

<!-- src: b95ddfcae982 -->
A click on a row selects every copy of that part in the view. The other way, a part selected
in the view lights its row.

<!-- src: a1b1f83d382d -->
![The shelves' row clicked: the three shelves selected](../images/en/parts-04-selected.png)
