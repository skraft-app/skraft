<!-- src: c2a450b9860b -->
# Dimensioning and annotating a sheet

<!-- src: 92b21d6e4d14 -->
On a sheet, dimensions read the model through the views; shapes and texts are added to the
paper. All are selected, moved and erased as the views are.

<!-- src: e27a0ba4e310 -->
## Dimensions

<!-- src: 75bd616e2b26 -->
The “Dimension” group has four tools. Each ends with Space, Esc goes back a step.

<!-- src: d4c3f35ab3b1 -->
- “Dimension”: click two vertices of a view — a dotted line joins the first to the pointer —,
  then where to put the dimension: horizontal, vertical or aligned, as the pointer says.

<!-- src: 4e2894af2ee0 -->
  ![A dimension between two corners of the front view](../images/en/annotate-01-linear.png)

<!-- src: 95396fb354e4 -->
- “Radius” and “Diameter”: click a circular edge seen face on, then where to put the dimension.
- “Angle”: click two straight edges, then where to put the arc.

<!-- src: 28ef260d5769 -->
A dimension gives the true measure, whatever the view's scale, and follows the model when it
changes.

<!-- src: 51911dd58e27 -->
The height of the dimensions' text is chosen for the whole drawing: “Dimension text”, in the
entity info of the document (the document's name, clicked in the navigator). A dimension can
have its own: “Size”, in its info; its arrows follow.

<!-- src: cbc938921c43 -->
A selected dimension has a handle in the middle of its line: dragging it moves the line away
from what it measures or closer to it. Both when putting it and when dragging it, the line snaps
onto that of a parallel dimension nearby, to line them up, otherwise onto the sheet's grid.

<!-- src: 0f785763846c -->
## Shapes and texts

<!-- src: fcdb1550ed10 -->
The “Draw” group draws on the paper: “Rectangle” (two corners), “Circle” (the centre, then a
point of the circle), “Line” (two ends). “Text” puts a text down with a click; its words, its size
and the fields it shows (the document's name, the date, the scale…) are written in the entity
info.

<!-- src: 59dfeeaf8672 -->
![A text in the entity info](../images/en/annotate-02-text.png)

<!-- src: f61273868292 -->
![The sheet dimensioned, with the start of a title block](../images/en/annotate-03-sheet.png)

<!-- src: 680f5828dd1d -->
## Compositions

<!-- src: 8a908704a6fa -->
A composition groups elements to place them again elsewhere, as a title block on every sheet.
Select the elements, for instance with a rectangle dragged left to right, then “Make
Composition”: it shows in the “Library”, from where it is dragged onto another sheet.

<!-- src: fb61ea5e7608 -->
![The composition in the library](../images/en/annotate-04-composition.png)

<!-- src: 1832961574c3 -->
“Edit Composition”, or a double click on it, opens it: the rest of the sheet fades, and what
changes in it changes wherever it is placed. A click aside or Esc leaves it.

<!-- src: be6794467943 -->
![A composition open](../images/en/annotate-05-edit.png)

<!-- src: 041cd92a9f29 -->
“Make Unique” gives an instance its own copy of the composition, to change alone; “Explode” puts
its elements back on the sheet.

<!-- src: 440111251a7e -->
## Sheet templates

<!-- src: 927c96052d03 -->
“Save as Template” keeps the presentation shown, its sheets and their compositions without the
views, to start again from. A presentation's “+”, in the navigator, offers a “Blank sheet” or a
sheet from a template; Skraft comes with one, “A4 with title block”.

<!-- src: 41a5214d9bc2 -->
![A blank sheet or one from a template](../images/en/annotate-06-templates.png)
