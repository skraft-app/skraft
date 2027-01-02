<!-- src: 8e9aeb13427e -->
# Part Marks

<!-- src: e4c862bd7cc6 -->
“Part Marks” places the number of each part around a view, with a line leading to the part. These are the
numbers of the [parts list](sort-parts.md#numbering-the-parts).

<!-- src: b0875ff6258a -->
Where: “Sheet” tab, “Parts” group, in the “Drawing” workspace. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: bc7600c1655b -->
1. Select the view, then choose “Part Marks”. The marks arrange themselves around the view.

<!-- src: 21898171d143 -->
   ![“Part Marks” in the ribbon's “Parts” group](../images/en/drawing-tools-05-add-marks.png)

<!-- src: 388cd09c73e5 -->
2. Drag a bubble to move it.

<!-- src: bc75e395dec0 -->
   ![The exploded shelf unit, with its part marks and its parts list](../images/en/layout-03-exploded.png)

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 55199a5e8fa6 -->
Click a mark to select all the marks of the view. Their entity info has these settings:

<!-- src: 15c529fa9b00 -->
![The entity info of part marks](../images/en/layout-04-marks.png)

<!-- src: 41e4edbffbe0 -->
- “Text”: “Number”, or “Number and name”.
- “One per part”: a single mark for all the instances of the same part, instead of one on each instance.
- “Color”: the bubble takes the color of the material.
- “Groups”: keep only the marks of some of the groups of the parts list.
- “Size”: the height of the text on the paper, 3 mm to start with.
- “Reposition”: put all the bubbles back in their automatic positions.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: 8914d09e8b47 -->
| Step | Key | Effect |
|---|---|---|
| Marks placed | Drag a bubble | Move it. The others stay where they are |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: f772d33d52cf -->
- The marks are updated when the model changes.
- If there is only one view on the sheet, you do not need to select it.
- If two different parts in the view have the same number, the entity info tells you: “Duplicates”. Click
  the button next to it to number the parts continuously through the whole list.
- “This view already has its marks, hidden or locked”: find them in the “Navigator”. Click the eye to show
  them, or the padlock to unlock them.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: c1c03b4403ad -->
- [Parts List](parts-table.md): the table that goes with the numbers.
- [Exploding a view](explode-view.md): move the parts apart to tell them apart more easily.
- [Numbering the parts](sort-parts.md#numbering-the-parts): choose the numbers.
