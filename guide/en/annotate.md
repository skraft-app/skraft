<!-- src: c2a450b9860b -->
# Dimensioning and annotating a sheet

<!-- src: 92b21d6e4d14 -->
On a sheet, dimensions read the model through the views; shapes and texts are added to the
paper. All are selected, moved and erased as the views are.

<!-- src: e27a0ba4e310 -->
## Dimensions

<!-- src: 158d99149f77 -->
The “Dimension” group has five tools. Each ends with Space, Esc goes back a step.

<!-- src: 104d58ca9ed5 -->
- “Dimension”: click two vertices of a view — a dotted line joins the first to the pointer —,
  then where to put the dimension: horizontal, vertical or aligned, as the pointer says. Away
  from any vertex, it takes a straight edge: from a vertex to an edge, or between two parallel
  edges, it measures the perpendicular distance, the edge extended by a line when needed. The
  outline of a cylinder or a cone seen from the side is taken like a straight edge.

<!-- src: 4e2894af2ee0 -->
  ![A dimension between two corners of the front view](../images/en/annotate-01-linear.png)

<!-- src: 0222415ecc9f -->
  It also takes a centre, marked by a pink disc: that of a circle or an arc, and that of a
  regular polygon (a triangle, a pentagon, a hexagon… not a square). Between two centres, it
  gives a centre distance; from the centre of a regular prism to one of its corners, its radius.

<!-- src: fa4ec6e6d0fa -->
  ![A centre distance from the hole to the post, and the post's radius](../images/en/annotate-13-centres.png)

<!-- src: e4f34fa1d625 -->
- “Radius” and “Diameter”: click a circular edge, then where to put the dimension. Seen face on,
  the dimension starts from its centre; seen at a slant, as an ellipse, it is put at the end of a
  leader to the circle. They also take a round seen from the side, in any view: click one of its
  straight edges, then where to put the dimension, at the end of a leader.

<!-- src: 6dd18492630d -->
  “Diameter” also dimensions a cylinder seen from the side, a rod or a handle, without an end
  view: click one of its two outlines, then where to put the dimension. It goes from one outline
  to the other and reads “Ø 24”.

<!-- src: 3c23651c8914 -->
  ![A rod seen from the side: its diameter, and its distance to the block](../images/en/annotate-12-outline.png)
- “Angle”: click two straight edges, then where to put the arc.
- “Chamfer”: click an edge of a chamfer, in any view, then where to put the dimension, at the
  end of a leader. It gives its distance and its angle, “10 × 45°”; a chamfer with two distances
  that do not make a round angle gives both, “7 × 4”.

<!-- src: 2cdff3c2f2a3 -->
  ![A round and a chamfer dimensioned, in the front and top views](../images/en/annotate-08-blends.png)

<!-- src: fab771f5b66a -->
The tools take only what the view shows: in a “Visible and hidden edges” view, the hidden edges,
drawn dotted, can be dimensioned too; in a “Visible edges”, “Rendered” or “Hybrid” view, only the
visible vertices, edges and outlines, and the centres of a circle or a polygon one of whose edges
shows. An edge partly hidden is taken by its visible part.

<!-- src: 6ded5f6ce88b -->
A dimension gives the true measure, whatever the view's scale, and follows the model when it
changes. In an isometric view (or one from another slanted direction), where the paper shortens
the lengths, the dimension lies along an axis of the model (“Axis dimension”), its extension
lines along another, as the pointer says, or aligned; it gives the true length, and an angle
dimension the true angle: 90° at a cube's corner.

<!-- src: ba01812c5a47 -->
![Dimensions along the axes, on an isometric view](../images/en/annotate-07-iso.png)

<!-- src: 2ce0d9c0acad -->
A perspective view is dimensioned the same way, along the model's axes: its dimensions recede
with it, their lines towards the same points as the edges, their texts and arrows keeping their
size on the paper. The outlines of cylinders and cones are not taken there. A view switched from parallel to perspective keeps its dimensions, and the
other way round. A dimension with a point passing behind the view's eye is no longer drawn: its
info says “out of sight”.

<!-- src: f33b6adf1a65 -->
![The same view in perspective, its dimensions and the hole's diameter](../images/en/annotate-09-perspective.png)

<!-- src: 51911dd58e27 -->
The height of the dimensions' text is chosen for the whole drawing: “Dimension text”, in the
entity info of the document (the document's name, clicked in the navigator). A dimension can
have its own: “Size”, in its info; its arrows follow.

<!-- src: 185d61e40e20 -->
A dimension too short for its arrows puts them outside, pointing inwards; a text that does not
fit between the arrows is written after them, on the line extended.

<!-- src: 5534d778dd8b -->
![A dimension of 10 on the chamfer, arrows outside and text after](../images/en/annotate-10-short.png)

<!-- src: afa89af742f5 -->
In a linear dimension's info, “Text” chooses where its text goes: “Before”, “Middle” or “After”
its line, in the direction it reads (left or right, bottom or top), and “Arrows”, “Inside” or
“Outside”. “Automatic” goes back to Skraft's choice.

<!-- src: 8b8f472721c9 -->
![The same dimension, its text moved before it](../images/en/annotate-11-place.png)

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

<!-- src: ad0e7679b0b5 -->
The pointer snaps onto the elements' corners, centres, ends and middles, onto the views'
vertices, and onto the sheet itself: its corners, the middles of its sides, its centre, and the
same for its border. Otherwise it lines up with them, a red or green dotted line showing it, for
instance on the sheet's centre to centre a title there; otherwise it follows the sheet's grid.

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

<!-- src: 973af71759c5 -->
A composition groups elements to place them again elsewhere, as a title block on every sheet.
Select the elements, for instance with a rectangle dragged left to right, then “Group”
(“Arrange” group, shortcut G): it shows in the “Library”, from where it is dragged onto another
sheet. “Place on the Sheet”, in its menu, puts it where its first instance is: a title block at
its corner. In the “Navigator”, “Place a Copy”, in an instance's menu, puts another one beside
it.

<!-- src: bbaa860ad6d6 -->
In its info, an instance's “Anchor” ties it to a corner of the paper (“Bottom right”…): it
follows that corner when the size changes, and one title block serves in A3 as in A4. “Free”
unties it. Its “X” and “Y” place the matching corner of its box, from that corner of the paper:
a title block anchored bottom right 10 mm from the edge has X -10 and Y 10. Free, it is its
bottom left corner, from the sheet's bottom left corner. Its “Rotation” turns it about the
middle of its box.

<!-- src: fb61ea5e7608 -->
![The composition in the library](../images/en/annotate-04-composition.png)

<!-- src: bed259d59ee2 -->
“Edit Composition” (in the [“Command Palette”](palette.md) or the instance's menu, in the
“Navigator”), or a double click on it, opens it: the rest of the sheet fades, and what changes in
it changes wherever it is placed. A click aside leaves it, or Esc: a first one lets the selection
go if there is one.

<!-- src: be6794467943 -->
![A composition open](../images/en/annotate-05-edit.png)

<!-- src: 96df055ef974 -->
“Make Unique” gives an instance its own copy of the composition, to change alone; “Ungroup” puts
its elements back on the sheet.

<!-- src: 440111251a7e -->
## Sheet templates

<!-- src: 8ba75b97134f -->
“Save as Template” (“File” menu, or the presentation's menu in the “Navigator”) keeps the
presentation shown, its sheets and their compositions without the views, to start again from. A
presentation's “+”, in the navigator, offers a “Blank sheet” or a sheet from a template, its
sheets offered one by one when it has several; Skraft comes with one, “A4 with title block”. The
“+” on the document's row, at the top of the “Navigator”, also starts from a whole template.

<!-- src: 41a5214d9bc2 -->
![A blank sheet or one from a template](../images/en/annotate-06-templates.png)
