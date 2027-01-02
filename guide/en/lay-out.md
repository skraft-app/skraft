<!-- src: 6f79c05f89b7 -->
# Laying out

<!-- src: a75c6be4b86d -->
Click the sheet icon in the title bar of the list to prepare a drawing sheet with the parts of the
list. The “Lay Out” button of a group, next to its “Cutting diagram”, only uses that group.

<!-- src: e159aef22085 -->
![The layout settings](../images/en/layout-01-box.png)

<!-- src: d043faf88805 -->
- “Parts”: “The whole model”, the parts shown or the checked parts. This choice only appears if the
  list leaves some parts out, or if some parts are checked.
- “Views”: “Isometric”, “Three views” or “Three views and isometric”.
- “Dimensions”, with three views: “Overall”, “Overall and machinings” ([Dimensioning the machinings](dimension-machinings.md)) or “None”. The isometric view has no dimensions.
- “Part marks”: “On each copy”, “One per part” or “None”.
- “Parts list”: “One table”, “One table per group” or “None”.

<!-- src: 963f0ba5f8f7 -->
Under “Sheet”:

<!-- src: 92c67e9428be -->
- “Sheets”: “One”, or [one per part](#one-sheet-per-part).
- “Title”: the name of the sheet, written at the top. Leave it empty for no title.
- “Presentation”, if the document already has one: where the sheet goes. You can also choose “New
  presentation”.
- “Size” and “Orientation”: the paper.

<!-- src: a914bf95e311 -->
The dialog remembers its last settings, including the paper. The settings for a sheet with several
parts and those for a sheet with a single part are remembered separately. Use the “Presets” at the
top to save other settings under a name.

<!-- src: 9d0b9b9e1a51 -->
“Lay Out” creates the sheet and opens it in the “Drawing” workspace. The views are as large as
possible, at a standard scale, and the numbers are those of the list.

<!-- src: 58069a57ed37 -->
![The resulting sheet, with its title, its view, its part marks and its parts list](../images/en/layout-02-sheet.png)

<!-- src: a6504e3b255b -->
You can then change everything as on any other sheet: [turn the view](view-settings.md),
[explode it](explode-view.md), move a mark or a dimension, or choose the columns.

<!-- src: e0b8d45f9f3d -->
The sheet of a whole group follows the model: a part you add to the group appears on it. If some
parts of the group are checked, or if the list only shows some of them because of a selection or a
search, the sheet only shows those parts and never adds others. The dialog reminds you of this.

<!-- src: 37319c8917d0 -->
## One sheet per part

<!-- src: cf177f847d93 -->
For the workshop, choose the one-per-part option under “Sheets”. Each part gets its own sheet, named
after it. The sheet has top, side and front views plus an isometric view, and gives the length,
width and thickness of the part. It also has the row of the part in the parts list, with the
quantity to make.

<!-- src: 5cddec03daea -->
![The sheet of the top, with three dimensioned views and an isometric view](../images/en/layout-05-part.png)

<!-- src: a71e7d3c5142 -->
The sheets are in the same order as the list, and a single undo removes them all. Bought components
do not get a sheet.

<!-- src: 04cdf7c16d90 -->
If a single part is checked, or selected in the view, you get the same sheet without changing any
setting.

<!-- src: fc46819cba50 -->
These dimensions work like the ones you place by hand. You can move or delete them, and they are
updated when the part changes. If a shape has no vertex or circular edge at its end, as with a
sphere, its dimension is not placed.
