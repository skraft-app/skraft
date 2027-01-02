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

<!-- src: 2190876ece5e -->
- “Name”: the name of the part.
- “Qty”: how many times the part is placed in the model. Hidden parts are not counted. For a part
  made [from several layers](#gluing-up-a-part-in-layers), this is the number of pieces to cut.
- “Length”, “Width”, “Thickness”: the dimensions of the part along its red, green and blue axes.
- “Cut” and “Finished”, above the dimensions, appear as soon as a part in the group has an
  [allowance](#adding-an-allowance-to-a-part). “Cut” gives the dimensions to cut, including the
  allowance, and “Finished” gives those of the finished part. A cutting dimension is in bold when it
  differs from the finished one.

<!-- src: 463b856f4cc1 -->
The “Source” of a part or module determines how it is counted. You can set it in
[the part's properties](#editing-a-part) or in the “Entity Info”:

<!-- src: 45ac623e0b64 -->
- “Made”: a part gets its own row. A module does not, but the parts inside it do.
- “Bought”: the item gets a single row under “Items to buy”, and its contents are not listed. A
  drawer slide, for example, counts as one item. A bought part is listed there too, instead of
  in the group of its material, and is left out of the cutting diagrams.
- “Existing”: the item is not listed. Use this for a wall or an appliance that is already there.

<!-- src: b02f9147f1e1 -->
A mirrored part, made with the “Mirror” option of [Copy Along Line](copy-line.md) or with
[Flip](flip.md), counts as a different part. The left side of a cabinet, for example, can no longer
replace the right side once it has a groove, or edge banding on one edge only. Mirrored copies
therefore get their own row and their own mark. They keep the same name, followed by a blue icon. If
a part is identical to its mirror image, select “Symmetric” in [its properties](#editing-a-part) to
keep all its copies in one row. Bought items work the same way.

<!-- src: 0444e8316f46 -->
![A cabinet side and its mirrored copy in two rows, the second one marked with an icon](../images/en/parts-09-mirrored.png)

<!-- src: 4e3900aeb9c2 -->
### Bent parts

<!-- src: ab3bd265d8d8 -->
A part bent from a sheet is listed as the sheet you cut to make it. Its length, width and thickness
are those of the flat sheet, before bending. The part therefore joins the group of the other parts
of the same thickness, and their [cutting diagram](#the-cutting-diagram). A blue icon after the name
identifies a bent part. Hover over the icon to see how much space the part takes up once bent. The
axes of the part still determine which dimension is the length: use [Reorient](reorient.md) to swap
it with the width.

<!-- src: 5982dc9094e0 -->
![A bent panel and a straight panel, both 19 mm thick. The first one is listed with its flat dimensions](../images/en/parts-19-bent.png)

<!-- src: 7631b9b2c2b6 -->
The length is measured at mid-thickness, for a part made from a single sheet. If the part is made of
several thin layers glued over a form, enter its [number of layers](#gluing-up-a-part-in-layers). If
the panel has grooves cut in its back so that it can bend, correct the length with an
[allowance](#adding-an-allowance-to-a-part).

<!-- src: 57cbc047a676 -->
The cutting diagram marks the part with the same icon and draws it flat, with its cutouts. So do its
[DXF and SVG files](#exporting-the-cutting-diagram-as-dxf-or-svg):

<!-- src: dd8d306f8cbe -->
- **Solid lines** show what you can machine in the flat sheet, before bending: a hole drilled square
  to the surface, or a groove that follows the curve.
- **Hatching or dashed lines** show what you machine or finish after bending. A window cut straight
  through the bent panel does not have square edges once the panel is flat. It is drawn at its
  narrowest, so that there is wood left to trim. A straight groove across the curve does not have
  the same depth everywhere, and ends that are not square to the surface have to be trimmed.

<!-- src: 6fc1725dd38d -->
![A bent panel and its cutting diagram, with the drilled hole in solid lines, and the window, the groove and the ends hatched](../images/en/parts-20-bent-shapes.png)

<!-- src: f17b3ccb1927 -->
Two kinds of parts keep the dimensions of the box around them: a curved part cut out of solid wood,
and a sheet that Skraft cannot lay flat, such as a cone or a closed tube. In the case of the sheet,
the icon tells you so.

<!-- src: 5c273eaac9a3 -->
## Groups

<!-- src: 0610a3f3aacf -->
Parts are grouped by material and standard dimension, the way you buy the material: all parts cut
from 18 mm sheets are in one group, and those cut from 22 mm sheets are in another. Each group has
its own table, with a border on the left in the color of its category. The title of the table
shows the material and the standard dimension, such as "Birch plywood / 18". The columns depend on
the category. For sheets and profiles, the thickness or section is already in the title, so it has
no column. Profiles only have a length, and bought items only have a quantity. Groups follow the
[sort order](#sorting). Parts without a material come after all the other groups, followed by the
items to buy.

<!-- src: 75a32be7c44f -->
The “Summary” at the top of the list provides an overview, with one line per group. It shows the
number of parts and how much material to buy, including allowances: the area for sheets, the volume
for solid wood and the length for profiles. If the materials have a
[price or a density](materials.md), it also shows the cost or mass of each group and the total.
Each line has the same colored border as the table of its group, and starts with the icon of the
material type and the color of the material. The title of each table shows them too, after the eye
icon. Click a line, or its arrow, to jump to the table, which is highlighted for a moment. If the
group was hidden, it is shown again. Click the pencil, on the line or in the title bar of the
cutting diagram, to open the [material's properties](materials.md) and change its formats,
allowances or prices without leaving the list. Click the eye, next to the pencil or at the start of
a table's title, to hide a group. Only its grayed-out title remains, and a second click shows the
group again. The eye at the start of the “Summary” title hides the summary in the same way.

<!-- src: 19247a1fe1e5 -->
The standard dimension depends on the [category of the material](materials.md): the thickness of a
sheet, the section of a profile or the rough thickness of solid wood. For solid wood, Skraft picks
the smallest rough thickness that covers the part and its allowance. If the dimension of a part is
not one of the material's standard dimensions, the part goes into a separate group. The “Summary”
then shows the dimension in orange, followed by a triangle. The title of the group shows it in the
warning color, followed by “Non-standard thickness” or “Non-standard section”. Click the “+” at the
end of the warning to add the dimension to the material's standard dimensions.

<!-- src: bcde39c76a79 -->
![The top is 25 mm thick, which is not a standard thickness. The “+” adds it to the sheet's thicknesses](../images/en/parts-05-groups.png)

<!-- src: f98d281316c1 -->
An orange triangle after the name of a part means that its thickness is greater than its width. Its
axes probably need correcting: use [Reorient](reorient.md), in the “Reshape” group of the ribbon.
The table is updated immediately.

<!-- src: 642864f7628f -->
## The cutting diagram

<!-- src: 41c3fb92b009 -->
Tables of sheets and profiles have a “Cutting diagram” button, with an icon, on the right of their
title. Clicking it first opens the settings of the cutting diagram for that group:

<!-- src: 29f77c2a6775 -->
- The type of cutting diagram. “Guillotine” cuts the parts out of a sheet with cuts that run all the
  way across. “Rectangle” places the parts freely on the sheet, for a machine that can cut around
  them, such as a CNC router or a laser cutter. “Bar” cuts lengths from bars, either profiles or
  sheets cut into strips.
- The “Material” tab. Under “Standard sheets” or “Standard bars”, each row is a size you can use,
  with the number available. Leave the number empty to use as many as needed. Click a row to change
  its size, and use “+” and “−” to add and remove rows. Under “Sheet offcuts” or “Bar offcuts”,
  enter the offcuts you have. They cost nothing and are used first. Type the length, width and
  quantity in one go, as in `1850x900x2`. Press `+` to start a new row and `-` to remove the current
  one.
- The “Settings” tab. “Spacing” is the distance between parts (the saw kerf), and “Margin” is the
  width trimmed off the edges. For the guillotine type, you can also set the number of cutting
  “Stages”, the direction of the “First cuts” and the “Stage order”. For the guillotine and bar
  types, “Offcuts kept” sets which offcuts are worth keeping: “All”, “At least” a given size (a
  “Minimum length” for bars), or “None”. Under “Display”, “Origin” sets the corner of the sheet, or
  the end of the bar, from which the diagram is measured and drawn. “Part shapes”, described
  [below](#part-shapes), is available for every type except bars. For the guillotine type,
  “Highlight” keeps the “First cuts” highlighted.

<!-- src: 30d18a140565 -->
“Stage order” sets the order of adjacent strips and parts at each cutting stage. “By decreasing
size” puts the largest first, and “By decreasing density” puts the fullest first. The size of a
strip is that of its parts, without any offcut it contains. Offcuts go last. The exception is a
strip whose offcut runs along the edge of the sheet: it stays there, so that the offcut remains in
one piece. Sorting only changes the order, not the cuts or the offcuts themselves.

<!-- src: 7ba12f73cf41 -->
Each group remembers its settings. Use the “Presets” menu to save them as “My defaults”, which
apply to any group without settings of its own, or as a named preset such as "Table saw" or "CNC"
that you can apply in one click. Presets do not include formats and offcuts, which stay with the
group.

<!-- src: 03caeb6abca2 -->
![The cutting diagram settings for the 18 mm parts](../images/en/parts-06-settings.png)

<!-- src: a27e9fcbe57e -->
Click “Cutting diagram” at the bottom of the settings to compute the diagram, which slides over the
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

<!-- src: 182d7e110646 -->
Saw kerfs are drawn at the thickness of the blade. If there is a “Margin”, the two trim cuts on the
origin's side come first, followed by the cuts of the diagram. Hover over a kerf to highlight it and
see the type of cut (“Trim cut”, “First cut”, “Cut · stage 2”…), its position from the origin, its
length and its width. Hover over a part to highlight that copy in the 3D view. Other copies are not
highlighted, except when the thumbnail stands for several identical sheets: one copy per sheet is
then highlighted. Click a part to open [its properties](#editing-a-part). In the title bar of the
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

<!-- src: d8dc0b306b5c -->
### Part shapes

<!-- src: ec62673819b0 -->
On a sheet, each part is drawn with its true shape: its outline, its cutouts and, in a darker shade,
the holes and grooves that do not go all the way through. The rectangle it is cut from remains
visible around it in a lighter shade. To choose what is drawn, use “Part shapes” under “Display”, in
the “Settings” tab:

<!-- src: 8830d923968d -->
- “Face”: the part seen from above.
- “Back face”: the part turned over, seen from below.
- “Rectangle”: only the rectangle to cut.

<!-- src: 1f88fb9c3035 -->
![A bracket and a drilled board, each drawn inside the rectangle it is cut from](../images/en/parts-15-shapes.png)

<!-- src: 8b31fadea801 -->
Anything that a tool cannot cut from above at a single depth is **hatched, with a dashed outline**:
a slope, a countersink, a round, or a groove or hole in an edge. Hover over the part to see a
tooltip that explains the hatching and gives the depths. The tooltip also warns you when the part is
“Also machined on its other side, not drawn here”. Choose “Back face” to see those machinings.

<!-- src: 063abc98b91d -->
A red triangle in the corner of a part means that the drawing is incomplete. Either some of its
shape could not be read, or some machinings are to be made after its
[layers](#gluing-up-a-part-in-layers) are glued up. The tooltip tells you which. Check these
machinings in the 3D view.

<!-- src: d414ce2ab1ea -->
This setting only affects how parts are drawn on screen, in print and in
[DXF and SVG files](#exporting-the-cutting-diagram-as-dxf-or-svg). Parts are always placed according
to their rectangle. If the shape of a part is still being computed, or cannot be computed, its
rectangle is drawn instead.

<!-- src: 378e285b97b7 -->
## Printing the cutting diagram

<!-- src: 3a3520450f8d -->
In the title bar of the cutting diagram, click the printer icon (“Print the cutting diagram”) to
print it, or click the export icon (“Export the cutting diagram”) and choose “PDF” to save it. Both
first open a dialog with these settings:

<!-- src: 51a83e77d799 -->
- “Paper”: A4, A3 or Letter.
- “Orientation”: “Landscape” draws the sheets and bars as large as possible, while “Portrait” leaves
  more room for the list of parts.
- “Colors”: “Colors” draws each part in the color of its mark, as on screen. “Black and White” only
  draws outlines, which saves ink.

<!-- src: cc87a255b2f4 -->
The default is A4 landscape in color, or Letter if the document uses inches. After that, the dialog
remembers your last settings, and you can save others as “Presets”. “Print” opens the system's print
dialog, and “Export” asks where to save the PDF file.

<!-- src: d7ef2542b049 -->
![The dialog for printing the cutting diagram](../images/en/parts-09-print.png)

<!-- src: 0fae4b4118e1 -->
The top of the first page shows the title of the cutting diagram, the name of the document, the date
and the unit. The bottom of every page shows the document name and the page number. The first page
starts with the key figures: the efficiency, the formats used, the offcuts kept, the cuts and the
number of parts. If there are any “Parts not placed”, they follow in red.

<!-- src: 2e5ef5718098 -->
The sheets or bars come next, each in its own frame and drawn as on screen. Dimensions are
positioned relative to the origin, saw kerfs are shown, and the first cuts are pink if you chose to
highlight them. The number at the top of the frame shows its place in the series (“3 / 4”).
Identical sheets are only printed once, with a combined number (“1 … 2 / 4”) and their quantity in
the corner (“× 2”). The table of parts is beside the drawing in landscape and below it in portrait.
The efficiency is at the bottom of the frame. If needed, a legend there explains the hatching and
the triangle, and lists the parts that are also machined on their other face. Each sheet takes up a
full page, while as many bars as possible are printed on the same page. Everything is drawn at the
same scale.

<!-- src: 48220dc13a58 -->
The pages are designed for the workshop: black ink on a white background, no gray fills and 5 mm
margins.

<!-- src: 8cf7db50b0e1 -->
## Exporting the cutting diagram as DXF or SVG

<!-- src: a5e9dcc7cdb2 -->
You can export a cutting diagram of sheets for a CNC router, CAM software or a laser cutter. The
files contain the parts in position, with their outlines and machinings.

<!-- src: b2153b4bd032 -->
1. In the title bar of the cutting diagram, click the export icon (“Export the cutting diagram”) and
   choose “DXF” or “SVG”.

<!-- src: 57dd50cba16f -->
   ![The menu of the export icon: “PDF”, “DXF” and “SVG”](../images/en/parts-16-export-menu.png)

<!-- src: 47b592d5cc84 -->
2. Choose what to include in the files, and on which layers and in which colors. The dialog is the
   same as for [exporting a part](export-flat.md#all-the-options), and shares the settings and
   presets of the format you chose.

<!-- src: 9163fb448b4f -->
   ![The dialog for exporting the cutting diagram, with one row per type of line](../images/en/parts-17-export-layers.png)

<!-- src: a65cfc39c683 -->
3. Click “Export”.

<!-- src: 3015b0a00f5b -->
Each sheet is exported as a separate file. Identical sheets share one file, with their number in its
name: "Sheet 01 (x2).svg". If there is only one file, you choose where to save it. If there are
several, they are saved to a new folder in the location you choose. In the browser, they are bundled
in a zip file.

<!-- src: de9f2141b0e3 -->
The table has three more rows than for a single part:

<!-- src: 71e7170205ec -->
| Line | What it is | Default layer |
|---|---|---|
| “Sheet” | The edge of the sheet | `SHEET` |
| “Offcuts” | The offcuts kept | `OFFCUT` |
| “Cuts” | The saw cuts, each drawn as a line along its center | `CUT` |

<!-- src: 7723b3fc7712 -->
“Offcuts”, “Cuts” and “Text” are not selected by default. Here, the text of a part is its mark in
the cutting diagram.

<!-- src: 46ac6de40501 -->
- **The exported face** is the one selected in [Part shapes](#part-shapes). With “Rectangle”, parts
  are exported without their shape or machinings.
- **“Computed overflow”** sets how far to extend a groove, pocket or cutout beyond the edge of the
  part when it was only drawn up to the edge. It is limited to the spacing between parts, to avoid
  cutting into the next one.
- **A machining drawn farther than the spacing** is stopped there, for the same reason. Only drilled
  holes stay whole.
- **The origin of the file** is the bottom left corner of the sheet.
- **Whatever is hatched in the cutting diagram** goes on the “Relief” layer, separate from what is
  cut flat.
- “Files to check” appears if parts have machinings on the other face, a machining stopped at the
  spacing, a drilled hole that goes past it, or a shape that could not be read, in whole or in part.
- Bars can only be exported as PDF.

<!-- src: 1abdbc9323f3 -->
## Sorting

<!-- src: 186dfe4d8c73 -->
Click the gear icon at the end of the list's title bar to open the “Options”. As in OpenCutList, the
“Sort” tab sets the order of the groups and of the parts within each group:

<!-- src: 1b97266455f8 -->
- “Group order”: “Material category”, “Material name”, “Standard width”, “Standard thickness”.
- “Part order”: “Thickness”, “Length”, “Width”, “Quantity”, “Name”.

<!-- src: 1ad2d10b341a -->
The list is sorted by the first property, and the next ones are used to break ties. Drag a property to
change its position. Click the button at the end of its box to switch between ascending and
descending order. By default, groups are sorted by type, then by name, with the thickest first. Parts
are sorted by thickness, length and width, with the largest first. Dimensions are compared as they
are displayed: if the document shows whole millimeters, a thickness of 18.0004 counts as 18. Parts
without a material always come at the end, followed by the items to buy.

<!-- src: 128576ce596c -->
Clicking a column header does not sort the list.

<!-- src: 977212211d19 -->
Click “Apply” to apply the options to the document. They are saved with it, and you can undo the
change. Use the “Presets” to save options and reuse them. A document whose options were never set
uses “My defaults”.

<!-- src: 241da4898a11 -->
![The options of the list, with the sort order of the groups and of the parts](../images/en/parts-03-sort.png)

<!-- src: 82e9df471657 -->
## Numbering the parts

<!-- src: 3d41ef5174ea -->
The “No.” column gives each part a mark, which is the same in the list, in print and in the cutting
diagrams. The marks follow the sort order. To change how they work, open the “Numbering” tab of the
“Options”:

<!-- src: 5f69533cb203 -->
- “Marks”: “Letters” (A, B, C… then AA, AB) or “Numbers” (1, 2, 3…).
- “Sequence”: with “By group”, each group starts again from the beginning. With “Continuous”, a
  single sequence runs through the whole list.

<!-- src: 623881eb16cd -->
![The “Numbering” tab, with numbers in a single sequence](../images/en/parts-18-numbering.png)

<!-- src: 2b18e830a850 -->
By group, two parts made of different materials can have the same mark, such as A. With a continuous
sequence, each row has its own mark, and its own color in the cutting diagrams.

<!-- src: 8b87aee98d1d -->
If you add a part or change its dimensions, the marks of the parts after it may shift.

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

<!-- src: d24356072132 -->
## Checking parts

<!-- src: b734f1c18387 -->
Each part has a checkbox after its name, next to the pencil (“Check the part”). Checking a part does
not select it in the view. You can only check parts in one group at a time: if you check a part in
another group, the parts in the first group are unchecked. Double-click a checkbox to check or
uncheck the whole group.

<!-- src: 5d7363274576 -->
The checkbox at the end of the “Name” header checks all the parts in the group (“Check all the parts
of the group”). If some parts are already checked, it unchecks them instead. A dash in the checkbox
means that only some of the parts are checked.

<!-- src: 021575febcc2 -->
Checked rows are shown in the selection color. Hover over any of them to highlight them all and mark
all their copies in the view.

<!-- src: 860f4e97388d -->
![The stiles and shelves are checked, and so is the checkbox in the “Name” header. The icon of the “Cutting diagram” button has a check mark](../images/en/parts-12-checked.png)

<!-- src: 67e7932bf26d -->
Click a checked row, or its pencil (“Edit the 2 checked parts”), to edit all the checked parts in a
single dialog, “Properties · 2 parts”. A banner at the top reminds you of this (“These changes apply
to the 2 checked parts.”). The dialog shows the values that the parts have in common, and “Multiple
values” where they differ. Anything you choose or type applies to every checked part. If you leave
the description or the URL untouched, each part keeps its own. “OK” applies all the changes in one
step, so a single undo reverts them. The name, the 3D view and the custom properties are specific to
each part, so you can only edit them one part at a time.

<!-- src: 82e9097c78fc -->
![The properties of the two checked parts, with the banner and the values they have in common](../images/en/parts-14-checked-box.png)

<!-- src: b565000e665d -->
When some parts of a group are checked, a check mark appears on the icon of its “Cutting diagram”
button, and the cutting diagram only includes those parts. A banner at the top of each settings tab
reminds you of this (“This cutting diagram is limited to the 2 checked parts.”). The title of the
diagram also shows how many parts are checked, on screen and in print (“Cutting diagram · Material 1
/ 18 · 2 checked parts”).

<!-- src: 49a3c9c1bc54 -->
![The cutting diagram settings for the checked parts, with the banner at the top](../images/en/parts-13-checked-cutting.png)

<!-- src: b5e6d32b9c48 -->
Starting a new search or changing the selection in the view unchecks all the parts, because you can
only check parts that are shown in the list.

<!-- src: d8428e759139 -->
## Laying out

<!-- src: a75c6be4b86d -->
Click the sheet icon in the title bar of the list to prepare a drawing sheet with the parts of the
list. The “Lay Out” button of a group, next to its “Cutting diagram”, only uses that group.

<!-- src: e159aef22085 -->
![The layout settings](../images/en/layout-01-box.png)

<!-- src: fd8e8c53f561 -->
- “Parts”: “The whole model”, the parts shown or the checked parts. This choice only appears if the
  list leaves some parts out, or if some parts are checked.
- “Views”: “Isometric”, “Three views” or “Three views and isometric”.
- “Dimensions”, with three views: “Overall”, “Overall and machinings” ([see
  below](#dimensioning-the-machinings)) or “None”. The isometric view has no dimensions.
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

<!-- src: 07474270c5b6 -->
You can then change everything as on any other sheet: [turn the view](drawing.md#adjusting-a-view),
[explode it](drawing.md#exploding-a-view), move a mark or a dimension, or choose the columns.

<!-- src: e0b8d45f9f3d -->
The sheet of a whole group follows the model: a part you add to the group appears on it. If some
parts of the group are checked, or if the list only shows some of them because of a selection or a
search, the sheet only shows those parts and never adds others. The dialog reminds you of this.

<!-- src: 9f9c3fdcc2c8 -->
### One sheet per part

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

<!-- src: e2e04ec3e560 -->
### Dimensioning the machinings

<!-- src: 53163cae647b -->
To drill or groove a part from its sheet, choose “Overall and machinings” under “Dimensions”.

<!-- src: 65bd2d9f125e -->
![“Overall and machinings” in the settings](../images/en/machinings-01-box.png)

<!-- src: e56a52685ab4 -->
![A panel with holes and a groove, with its machinings dimensioned](../images/en/machinings-02-sheet.png)

<!-- src: 8d4597442012 -->
In addition to the length, width and thickness, the sheet then tells you:

<!-- src: 60f80b8d20b5 -->
- **where** the holes, grooves, pockets and notches are, with [running
  dimensions](dimensions.md) from the bottom left corner;
- **which holes form a series**: at least three aligned holes with equal spacing are dimensioned
  once, "7 × 32 = 224";
- **what these machinings are**, once for each kind: "8 × Ø5, 12 deep".

<!-- src: 8931af0104fa -->
Holes drilled in the edges are dimensioned in the side views. Notches and rectangular openings have
no text, because their sides are dimensioned.

<!-- src: 7d69b306a16a -->
Good to know:

<!-- src: fa55029e3acd -->
- Only a sheet with a single part has these dimensions. To get one for each part, also choose one
  sheet per part.
- If you add a hole later, the number in the text changes, but the running dimensions do not. Change
  them by hand, or create the sheet again.
- A shape that Skraft does not recognize, such as a rounded notch, is not dimensioned.

<!-- src: cce9cd385772 -->
## Printing the list

<!-- src: 6af24bc35e8a -->
In the “Parts list” title bar, the printer icon (“Print the parts list”) and the export icon
(“Export the parts list as a PDF”) open the same dialog as for the cutting diagram, but with
separate settings. The default is A4 portrait, there is no “Colors” setting, and there is a “One
Group per Page” checkbox.

<!-- src: e1949a277b60 -->
![The dialog for printing the parts list](../images/en/parts-10-print-list.png)

<!-- src: f17201e83986 -->
The printed list matches the one on screen. It has the same sort order, only includes the selected
parts if there is a selection, and leaves out the groups or the summary if you have hidden them with
the eye icon. The top of the first page shows the title, the name of the document, the date and the
unit. The bottom of every page shows the document name and the page number. The “Summary” comes first,
with a “Total” row if the materials have a mass or a price. Each group follows in a framed table. Its
title shows the color, name and thickness of the material on the left, and the number of parts and the
total on the right. The columns are the same as on screen, and mirrored parts have the same icon after
their name.

<!-- src: a341e3086eec -->
Groups are printed one after the other. A group that fits on one page is never split. A longer one
continues on the next page, with “(continued)” after its title. With “One Group per Page”, the summary
has the first page to itself and each group starts on a new page. This way, you can hand out a separate
list for each material or machine.

<!-- src: fa64e792be21 -->
## Editing a part

<!-- src: e5172b2fae7c -->
Click a row, or the pencil after the name of the part, to open the part's properties. You can also
open them with “Edit…” in the “Entity Info”. In the [library](library.md), double-click the part or
choose “Edit” from its menu.

<!-- src: e40793a2e215 -->
The part is shown in 3D at the top. Drag to rotate it, and hold Shift while dragging to pan. The other
gestures are the same as in the 3D view, and are set in the preferences. The buttons on the left switch
between the isometric, top, front and right views. Use “Zoom Extents”, or double-click, to fit the part
in the frame again.

<!-- src: a1a947244b15 -->
Below it are the following fields:

<!-- src: c17f42ad20be -->
- “Name”.
- “Material”, chosen from a list that shows the type icon and color of each material, and “Finish”.
- “Source”: “Made”, “Bought” or “Existing”.
- “Symmetric”: select this if the part is identical to its mirror image. Its mirrored copies are then
  counted with the others.
- “Description” and “URL”, both optional: what the part is and where it comes from.

<!-- src: 6f0924d72ba8 -->
If the part is made of solid wood, sheet goods or a bar, there is also a “Cutting options” page
([see below](#cutting-options)). If it has custom properties, there is a “Properties” page too. The
dialog opens on the page you chose last. Nothing changes while the dialog is open. “OK” applies all
the changes at once, and a single undo reverts them. “Cancel” or Esc discards them. Modules have the
same dialog, without the material and finish.

<!-- src: 1c5734002111 -->
![The properties of a shelf, with its 3D view, name and material](../images/en/parts-08-box.png)

<!-- src: e5766dd90c43 -->
## Cutting options

<!-- src: 81ae0ddddfbe -->
You do not always cut a part to its finished dimensions. You may cut it slightly larger and trim it
to size later, or glue it up from several pieces. Draw the finished part, then enter this
information in its dialog, on the “Cutting options” page. The model does not change: only the list
and the cutting diagram take it into account.

<!-- src: b781ba0b0f91 -->
![The cutting options of a 36 mm top: two layers, and 20 mm added to the length](../images/en/parts-21-cutting-options.png)

<!-- src: 0daa2c978eae -->
![In the list, the top gives two pieces of 18 mm, in the same group as the sides](../images/en/parts-22-cutting-list.png)

<!-- src: b4e8135b5915 -->
### Adding an allowance to a part

<!-- src: 395964a43715 -->
“Length allowance”, “Width allowance” and, for solid wood, “Thickness allowance” each have two
values that are added together:

<!-- src: a8f53737e29b -->
- **“Material”**: the allowance of all the parts made of this material. Click its pencil to open the
  [dialog of the material](materials.md#cutting-options) and change it.
- **“Part”**: what you add to this part only.

<!-- src: ff7c2a6ce736 -->
In the list, a blue icon in front of the cutting dimension means that the part has an allowance of
its own. Hover over the icon to see the details. A solid square in the center of the icon means that
the material adds an allowance too.

<!-- src: 61f79e30dd2d -->
Only the dimensions that you cut appear here. The thickness of a sheet and the cross section of a
bar have no allowance.

<!-- src: 45d36593938d -->
### Gluing up a part in layers

<!-- src: 2c82026916db -->
To make a 36 mm top from two 18 mm sheets, draw the top 36 mm thick and type `2` in “Number of
layers”. The list then shows what you need to cut:

<!-- src: 0f8554175797 -->
- **The thickness is that of one layer**: the part joins the group of the 18 mm sheets.
- **“Qty” counts the pieces**: 2 for one top, 4 for two. A blue asterisk reminds you that this
  number is calculated. Hover over it to see the details.
- **The allowances are added to each piece.**

<!-- src: 78c9e8c93523 -->
The icon used in the dialog also marks the part, after its name and in the cutting diagram.

<!-- src: 87c49a0ebc15 -->
**A bent part** can be made this way, from several thin layers glued over a form. The layer on the
outside of the bend is the longest. All the layers are cut to that length, and you trim them flush
after gluing.

<!-- src: d2835944be16 -->
**In the cutting diagram and its files**, a piece only has the cutouts that go all the way through
the part. A groove or hole that stops inside the thickness is made once the layers are glued up, and
a red triangle reminds you of it. The layers of a bent part are plain rectangles.
