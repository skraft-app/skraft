<!-- src: 816509a38483 -->
# The parts list

<!-- src: 71d881f1b3e2 -->
The “Parts list” workspace lists every part placed in the model, with its material, its
dimensions and the number of copies. It is the first step toward a cut list.

<!-- src: 76897de0b6e3 -->
1. Click the first button in the ribbon, labeled with the name of the current workspace, and
   choose “Parts list” from the menu.

<!-- src: 39a9760b8a85 -->
   ![“Parts list” in the workspace menu](../images/en/parts-01-switch.png)

<!-- src: 7b6e171fce87 -->
2. The table appears on the left and the 3D view on the right. Drag the divider between them to
   give either side more room, or double-click it to center it again.

<!-- src: 56922084d526 -->
   ![A small shelf unit: two uprights, three shelves and a top](../images/en/parts-02-list.png)

<!-- src: df9b37870df1 -->
## What the table counts

<!-- src: 5fe434862d65 -->
Each part has one row, no matter how many copies there are. The two uprights of a shelf unit, for
example, share a single row with 2 in the “Qty” column. The columns are:

<!-- src: 57ccc8707aa6 -->
- “Name”: the name of the part.
- “Qty”: how many times the part is placed in the model. Hidden parts are not counted. For a part
  made [from several layers](glued-layers.md), this is the number of pieces to cut.
- “Length”, “Width”, “Thickness”: the dimensions of the part along its red, green and blue axes.
- “Cut” and “Finished”, above the dimensions, appear as soon as a part in the group has an
  [allowance](allowance.md). “Cut” gives the dimensions to cut, including the
  allowance, and “Finished” gives those of the finished part. A cutting dimension is in bold when it
  differs from the finished one.

<!-- src: c6aae3d66050 -->
The “Source” of a part or module determines how it is counted. You can set it in
[the part's properties](edit-part.md) or in the “Entity Info”:

<!-- src: 45ac623e0b64 -->
- “Made”: a part gets its own row. A module does not, but the parts inside it do.
- “Bought”: the item gets a single row under “Items to buy”, and its contents are not listed. A
  drawer slide, for example, counts as one item. A bought part is listed there too, instead of
  in the group of its material, and is left out of the cutting diagrams.
- “Existing”: the item is not listed. Use this for a wall or an appliance that is already there.

<!-- src: 1c91ef3c841d -->
A mirrored part, made with the “Mirror” option of [Copy Along Line](copy-line.md) or with
[Flip](flip.md), counts as a different part. The left side of a cabinet, for example, can no longer
replace the right side once it has a groove, or edge banding on one edge only. Mirrored copies
therefore get their own row and their own mark. They keep the same name, followed by a blue icon. If
a part is identical to its mirror image, select “Symmetric” in [its properties](edit-part.md) to
keep all its copies in one row. Bought items work the same way.

<!-- src: 0444e8316f46 -->
![A cabinet side and its mirrored copy in two rows, the second one marked with an icon](../images/en/parts-09-mirrored.png)

<!-- src: b35549cdb125 -->
## Listing only the selection

<!-- src: 9debbdbd8e1a -->
When you select something in the view, the list only shows the selected parts. The rows, quantities,
groups and cutting diagrams only count the selected copies, and a line at the top of the list reminds
you of this. When nothing is selected, the list covers the whole model.

<!-- src: 745061e5e92c -->
![The three shelves are selected in the view, and the list only counts them](../images/en/parts-04-selection.png)

<!-- src: d77b22e23132 -->
It also works the other way round: hover over a row to mark every copy of that part in the view.

<!-- src: b4e3d9d5ccf2 -->
## Finding a part

<!-- src: 0a0d3780db55 -->
Type in the search field at the top of the list to only show the parts whose name or material
contains every word you type. Capitals and accents are ignored. For example, "oak stil" finds the oak
stiles. Like a selection, a search applies to the whole list: the “Summary”, the totals, the printed
list and the cutting diagrams only count the parts found. A line at the top of the list reminds you
of this. Press Esc, or click the cross at the end of the field, to clear the search.

<!-- src: 4e57c4151009 -->
During a selection or a search, each part keeps the mark it has in the list of the whole model, so
its cutting diagrams show the same marks as the full list.

<!-- src: abc6cda7242e -->
![A search for "Part#2": the list only shows this part, which keeps its mark B](../images/en/parts-11-search.png)

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 37736b662a59 -->
- [Groups](parts-groups.md): by material and size, with the “Summary”.
- [Editing a part](edit-part.md): its name, its material, its origin.
- [Making a cutting diagram](cutting-diagram.md): cut a group from boards or bars.
- [Laying out](lay-out.md): a sheet with its views and dimensions.
