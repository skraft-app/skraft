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

<!-- src: 82402c284335 -->
A selected dimension has a handle: in the middle of its line, dragging it moves the line away
from what it measures or closer to it; on the text of a radius or diameter dimension, or in the
middle of an angle dimension's arc, it moves them. Both when putting it and when dragging it,
the line snaps onto that of a parallel dimension nearby, to line them up, otherwise onto the
sheet's grid.

<!-- src: 0f785763846c -->
## Shapes and texts

<!-- src: 26b1efecf0d7 -->
The “Draw” group draws on the paper: “Rectangle” (two corners), “Circle” (the centre, then a
point of the circle), “Line” (two ends), from one click to the next or in a single drag; their
dimensions can also be typed in the “Measurements”. “Text” puts a text down with a click; its
words and its size are written in the entity info.

<!-- src: 3cfca8c8b87e -->
The pointer snaps onto the elements' corners, centres and ends and onto the views' vertices;
otherwise it lines up with them, a red or green dotted line showing it; otherwise it follows the
sheet's grid.

<!-- src: 8bb384068e78 -->
Selected alone, an element has handles, small white squares: a rectangle's corners and the
middles of its sides (with Shift, a corner keeps its proportions), a line's ends, four points of
a circle for its radius, the top of a text for its height.

<!-- src: cb0217d037cc -->
A text can show fields, filled in when drawn: “Insert Field”, in its info, adds the document's
name, the date, the sheet's name or number, the number of sheets, the scale, or a “New field” of
your own, a client for instance. Its value is typed under “Values”, in the info of the document,
a presentation, a sheet or an instance of a composition: the one nearest the text wins.

<!-- src: 59dfeeaf8672 -->
![A text in the entity info](../images/en/annotate-02-text.png)

<!-- src: f61273868292 -->
![The sheet dimensioned, with the start of a title block](../images/en/annotate-03-sheet.png)

<!-- src: 680f5828dd1d -->
## Compositions

<!-- src: 935a994016e9 -->
A composition groups elements to place them again elsewhere, as a title block on every sheet.
Select the elements, for instance with a rectangle dragged left to right, then “Make
Composition” (“Arrange” group, shortcut G): it shows in the “Library”, from where it is dragged
onto another sheet. “Place on the Sheet”, in its menu, puts it where its first instance is: a
title block at its corner. In the “Navigator”, “Place a Copy”, in an instance's menu, puts
another one beside it.

<!-- src: bd0aa56cc89b -->
In its info, an instance's “Anchor” ties it to a corner of the paper (“Bottom right”…): it
follows that corner when the size changes, and one title block serves in A3 as in A4. Its
“Rotation” turns it.

<!-- src: fb61ea5e7608 -->
![The composition in the library](../images/en/annotate-04-composition.png)

<!-- src: bed259d59ee2 -->
“Edit Composition” (in the [“Command Palette”](palette.md) or the instance's menu, in the
“Navigator”), or a double click on it, opens it: the rest of the sheet fades, and what changes in
it changes wherever it is placed. A click aside leaves it, or Esc: a first one lets the selection
go if there is one.

<!-- src: be6794467943 -->
![A composition open](../images/en/annotate-05-edit.png)

<!-- src: 041cd92a9f29 -->
“Make Unique” gives an instance its own copy of the composition, to change alone; “Explode” puts
its elements back on the sheet.

<!-- src: 440111251a7e -->
## Sheet templates

<!-- src: 20adab8d3b4f -->
“Save as Template” (“File” menu, or the presentation's menu in the “Navigator”) keeps the
presentation shown, its sheets and their compositions without the views, to start again from. A
presentation's “+”, in the navigator, offers a “Blank sheet” or a sheet from a template, its
sheets offered one by one when it has several; Skraft comes with one, “A4 with title block”.
“New Presentation”, the last row of the “Navigator”, also starts from a whole template.

<!-- src: 41a5214d9bc2 -->
![A blank sheet or one from a template](../images/en/annotate-06-templates.png)
