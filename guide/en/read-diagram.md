<!-- src: 1c99bf75a02e -->
# Reading a cutting diagram

<!-- src: 516ca8c3f49e -->
Click “Cutting diagram” at the bottom of the [settings](cutting-diagram.md) to compute the diagram, which slides over the
list. Thumbnails are on the left, and the selected one is shown enlarged on the right. While the
pointer is over the cutting diagram, use the arrow keys to move between thumbnails. If the list is
narrow, the thumbnails move to a strip along the top.

<!-- src: 0e48ec6c58c2 -->
The first thumbnail, selected by default, is the “Summary”. It shows the efficiency and the number
of sheets or bars. The enlarged view has two sections. “Stock” shows how many of each format and
offcut are available, used and left, with “—” when the number is unlimited. “Result” shows the
efficiency, the offcuts kept, the cuts and, if the material has a price, the cost. If there is not
enough stock for every part, the diagram places as many as it can. The summary then lists the “Parts
not placed” with the “Reason”: “Larger than all the formats” or “Out of stock”. To place them, add
formats or increase quantities in the settings.

<!-- src: be73519f0e74 -->
The sheets or bars come next. Offcuts are first, followed by the formats in the order of the
“Material” tab, each sorted from fullest to emptiest. Identical sheets share one thumbnail, with
their number in the corner (“×2”). The sheet number and efficiency are below each thumbnail. All
the thumbnails are at the same scale, and so are the enlarged drawings, so you can see at a glance
that an offcut is smaller than a sheet.

<!-- src: 9ef6f0991dff -->
In the enlarged view, the dimensions of the sheet are written outside it, along the sides that meet
at the origin. Below the sheet are its format and efficiency, then a table of its “Parts” with the
quantity of each on this sheet. A small cross marks the origin, and a dotted frame shows the area
inside the margin. Each part is drawn in the color of its mark, as shown in the “No.” column. Its
cutting dimensions are written along the edges on the origin's side, at the end farthest from the
origin. They are in bold if an allowance changes them. The offcuts kept are hatched and show their
dimensions. Hover over a row of the table to highlight its parts on the sheet and in the 3D view.

<!-- src: 1acef75b28fa -->
Saw kerfs are drawn at the thickness of the blade. If there is a “Margin”, the two trim cuts on the
origin's side come first, followed by the cuts of the diagram. Hover over a kerf to highlight it and
see the type of cut (“Trim cut”, “First cut”, “Cut · stage 2”…), its position from the origin, its
length and its width. Hover over a part to highlight that copy in the 3D view. Other copies are not
highlighted, except when the thumbnail stands for several identical sheets: one copy per sheet is
then highlighted. Click a part to open [its properties](edit-part.md). In the title bar of the
cutting diagram, the pencil opens the material's properties, “Cutting diagram” takes you back to the
settings to compute another diagram, and “Close” returns to the list. With the “Rectangle” type, the
diagram only shows where to place the parts. It has no cuts or offcuts, because the tool path is up
to your CAM software.

<!-- src: 2e83af6f12a9 -->
The cutting diagram uses the formats and prices of the material (see [Materials](materials.md)). It
is only computed once: if you open it again without changing its parts or settings, it appears
immediately.

<!-- src: 080b25a68203 -->
![The cutting diagram for the 18 mm parts: thumbnails on the left, the selected sheet on the right with its parts below](../images/en/parts-07-diagram.png)
