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

<!-- src: 7d6134f2326c -->
- “Name”: the part's name;
- “Qty”: how many times it is placed in the model, hidden parts not counted;
- “Length”, “Width”, “Thickness”: its dimensions, along its red, green and blue axes;
- “Cut length”, “Cut width”: its cutting dimensions, in bold, when its material has allowances:
  the part and its allowance.

<!-- src: 463b856f4cc1 -->
What you set in the “Source” of a part or a module, in [its box](#editing-a-part) or in the
“Entity Info”, changes what is counted:

<!-- src: 45ac623e0b64 -->
- “Made”: the part is a row; a made module is not one, its parts are;
- “Bought”: a single row, in “Items to buy”, without detailing what it holds (a drawer slide is
  one item); a bought part goes there too, out of its material's group and its cutting
  diagrams;
- “Existing”: no row (a wall, an appliance already there).

<!-- src: ccb897e7bc1d -->
A part placed mirrored, by the “Mirror” of [Copy Along Line](copy-line.md) or by
[Flip](flip.md), is another part: a cabinet's left side is not its right side as soon as it is
grooved or edge-banded on one side only. Its mirrored instances make their own row, with their
own letter, under the same name; a blue icon at the end of the name shows it. A part whose
mirror image is the same, ticked “Symmetric” in [its box](#editing-a-part), keeps a single row.
The same goes for a bought item.

<!-- src: 0444e8316f46 -->
![A cabinet side and its mirrored copy: two rows, the second marked](../images/en/parts-09-mirrored.png)

<!-- src: 5c273eaac9a3 -->
## Groups

<!-- src: 0610a3f3aacf -->
The parts are grouped by material and by standard dimension, as they are bought: the 18 ones of
a sheet together, the 22 ones apart. Each group has its own table, bordered on the left with its
category's colour. Its title gives the material and its dimension (Birch plywood / 18). Its
columns are its category's: a sheet's thickness and a profile's section are in the title, a
profile has its length only, a bought item its quantity only. The groups follow the order of the
[sort](#sorting); the parts without material, then the items to buy, come last.

<!-- src: 75a32be7c44f -->
At the top of the list, the “Summary” gives each group on a line: its number of parts and what is
to be bought, a sheet's area, solid wood's volume, a profile's length, allowances included. When
its materials have a [price or a density](materials.md), it also gives each group's mass and
cost, and their total. Each line is bordered with its category's colour, as its table is, and
starts with its material type's icon, in its own column, then with its colour; each table's
title repeats them after its eye. A click on the line, or on its arrow, brings you to its table,
which lights up for a moment so you can spot it; a hidden group is shown again first. The
pencil, on the line or in the cutting diagram's bar, opens the [material's box](materials.md) to
change its formats, allowances or prices without leaving the list. The eye, beside the pencil or
at the start of the table's title, hides the group; only its title is left, greyed, and a second
click shows it again. The eye at the start of the “Summary”'s title hides it the same way.

<!-- src: 19247a1fe1e5 -->
The standard dimension comes from the [material's category](materials.md): a sheet's thickness,
a profile's section, solid wood's rough thickness (the smallest that covers the part and its
allowance). A part whose dimension is not in the list makes its own group, its dimension in
orange followed by a triangle in the “Summary”. Its title writes the dimension in the warning
colour, followed by “Non-standard thickness” or “Non-standard section”: the “+” at the end of
that warning adds the dimension to the material's standards.

<!-- src: bcde39c76a79 -->
![The top, 25 thick, off standard: the “+” adds it to the sheet's thicknesses](../images/en/parts-05-groups.png)

<!-- src: f98d281316c1 -->
An orange triangle at the end of a part's name points out a thickness larger than its width: its
axes probably need setting again with [Reorient](reorient.md), in the “Reshape” group of the
ribbon: the table follows its new dimensions at once.

<!-- src: 642864f7628f -->
## The cutting diagram

<!-- src: 41c3fb92b009 -->
The title of a sheet's or a profile's table carries, on the right, the “Cutting diagram” button,
preceded by the cutting diagram's icon. It first opens the settings of that group's cutting
diagram:

<!-- src: 29f77c2a6775 -->
- the type: “Guillotine”, parts cut from a sheet by cuts running right through it, “Rectangle”,
  parts laid freely on the sheet, cut out without running through it (a CNC, a laser), or
  “Bar”, lengths cut from bars (a profile, or a sheet cut in strips);
- the “Material” tab: the “Standard sheets” or the “Standard bars” to use, one row per size, and
  how many there are (empty: as many as needed). Click a row to change its size; “+” and “−” add
  and remove a row. Then the “Sheet offcuts” or the “Bar offcuts”: free, they are used first.
  Their sizes are typed in one go, as `1850x900x2`: the length, the width, the quantity; the `+`
  key goes to a new row, `-` removes this one;
- the “Settings” tab: the “Spacing” between the parts (the saw kerf), the “Margin” at the edges
  (the trim), for the guillotine the number of “Stages” of cuts, the way of the “First cuts” and
  the “Stage sorting”, then, for the guillotine and the bar, the “Offcuts kept”: “All”, “At
  least” a size (a “Shortest length” for the bar), or “None”. Under “Display”, the “Origin”: the
  sheet's corner the cutting diagram is measured and drawn from (a bar's end), except for the bar
  the “Part shapes” ([below](#the-parts-shapes)), and for the guillotine the “Highlight” of the
  “First cuts”, which keeps them lit.

<!-- src: 30d18a140565 -->
The “Stage sorting” orders, at each stage of cuts, the strips and the parts side by side: “By
decreasing size”, the largest first, or “By decreasing density”, the fullest first. A strip is
measured by its parts, not by the offcut it holds; the offcuts go last, and a strip whose offcut
runs along the sheet's edge stays there, so that this offcut stays whole. The sorting changes
neither the cuts nor the offcuts, only their order.

<!-- src: 7ba12f73cf41 -->
The group keeps its settings. The “Presets” menu saves them to “My defaults”, which a group
without its own takes, or to a named preset ("Table saw", "CNC"), taken back in one click; the
formats and offcuts stay the group's.

<!-- src: 03caeb6abca2 -->
![The cutting diagram settings of the 18 thick parts](../images/en/parts-06-settings.png)

<!-- src: a27e9fcbe57e -->
“Cutting diagram”, at the foot of the settings, runs the cutting diagram, which slides over the
list. On the left, a column of thumbnails; on the right, large, the one chosen. The keyboard's
arrows go from one to the next while the mouse is over the cutting diagram. When the list is
narrow, the thumbnails go to a strip above.

<!-- src: 0e48ec6c58c2 -->
The first thumbnail, chosen when it opens, is the “Summary”: the efficiency and the number of
sheets or bars. Large, it shows the “Stock” (for each format and each offcut: how many are
available, used and left, “—” when as many as needed are taken), then the “Result”: the
efficiency, the offcuts kept, the cuts and, when the material has a price, the cost. When the
stock does not hold every part, the cutting diagram places what it can and the summary lists the
“Parts not placed”, with their “Reason”: “Larger than every format” or “Stock used up”. Add
formats or quantities in its settings.

<!-- src: be73519f0e74 -->
Then come the sheets or the bars: first the sheet or bar offcuts, then the formats in the order
of the “Material” tab, each from the fullest to the emptiest. Identical sheets have a single
thumbnail, with their count (“×2”) in its corner; under each thumbnail, its number and its
efficiency. All are at the same scale, thumbnails and large drawing alike: an offcut is seen at
a glance to be smaller than a sheet.

<!-- src: 016f1c382a76 -->
Large, the sheet has its size written outside it, along the origin's sides; under it, its
format and its efficiency, then the table of its “Parts”, with their quantity on this sheet. A
small cross marks the origin, a dotted frame what the margin leaves. Each part has its letter's
color, the same as beside the letter in the “No.” column; its cutting sizes run along the edges
on the origin's side, at their far end, in red when an allowance changes them. The kept offcuts
are hatched, with their sizes. Hovered, a row of the table lights up its parts on the sheet and
in the 3D view.

<!-- src: 182d7e110646 -->
The saw kerfs are drawn at the blade's thickness: the two trim cuts on the origin's side when
there is a “Margin”, then the cutting diagram's cuts. Hovered, a kerf lights up and tells what it
is (“Trim cut”, “First cut”, “Cut · stage 2”…), its position from the origin, its length and the
saw kerf. Hovered, a part lights up in the 3D view: that one only, not its other copies (one per
sheet, when the thumbnail counts several identical ones). A click on a part opens [its
box](#editing-a-part). In the cutting diagram's title bar, the pencil opens the material's box,
“Cutting diagram” opens the settings again for another cutting diagram and “Close” brings the
list back. In “Rectangle”, the cutting diagram only tells where to lay the parts: neither cuts
nor offcuts, the tool's path is the CAM's business.

<!-- src: 2e83af6f12a9 -->
The cutting diagram starts from the material's formats and prices ([Materials](materials.md)).
It is computed once: opened again while neither its parts nor its settings have changed, it
shows at once.

<!-- src: 080b25a68203 -->
![The cutting diagram of the 18 thick parts: the thumbnails on the left, the sheet chosen large, its parts under it](../images/en/parts-07-diagram.png)

<!-- src: d8dc0b306b5c -->
### The parts' shapes

<!-- src: ec62673819b0 -->
On a sheet, each part is drawn with its true shape: its outline, its cutouts and, darker, its bores
and its grooves that do not go through. The rectangle it is cut in stays visible around it, paler.
Under “Display”, in the settings' “Settings” tab, “Part shapes” chooses what is drawn:

<!-- src: 8830d923968d -->
- “Face”: the part seen from the top of its thickness;
- “Back face”: the part turned over, seen from below;
- “Rectangle”: the cutting rectangle alone.

<!-- src: 1f88fb9c3035 -->
![A bracket and a drilled board drawn in their cutting rectangle](../images/en/parts-15-shapes.png)

<!-- src: d414ce2ab1ea -->
This choice changes the drawing only, on screen, in print and in the [DXF and SVG
files](#exporting-the-cutting-diagram-as-dxf-or-svg): the parts are always placed by their rectangle. A
part whose shape is still being computed, or cannot be, is drawn as its rectangle.

<!-- src: 378e285b97b7 -->
## Printing the cutting diagram

<!-- src: 3a3520450f8d -->
In the cutting diagram's title bar, the printer icon (“Print the cutting diagram”) and “PDF”, in the
menu of the export icon (“Export the cutting diagram”), first open a box of settings:

<!-- src: b8b37953d7c9 -->
- “Paper”: A4, A3 or Letter;
- “Orientation”: “Landscape”, where the panels and the bars are at their largest, or
  “Portrait”, which leaves more room for the list of the parts;
- “Colours”: “Colours”, each part in the colour of its letter as on screen, or “Black and
  White”, the parts as a mere outline, sparing the ink.

<!-- src: cc87a255b2f4 -->
By default, A4 landscape in colours (Letter when the document is in inches); the box then takes
up the last choice again, and its “Presets” keep others. “Print” opens the system's print window;
“Export” asks where to save the PDF file.

<!-- src: d7ef2542b049 -->
![The box before printing the cutting diagram](../images/en/parts-09-print.png)

<!-- src: 0fae4b4118e1 -->
The first page carries at its top the cutting diagram's title, the document's name, the date and
the unit; each page recalls at its bottom the document and its number. The first page starts
with a row of figures: the efficiency, the formats used, the offcuts kept, the cuts, the number of
parts. The “Parts not placed” follow, if there are any, in red.

<!-- src: 57353c7563c0 -->
Then come the panels or the bars, each in a frame, drawn as on screen: the dimensions placed by
the origin, the saw cuts, the first cuts in pink if the cutting diagram highlights them. At the
top of the frame, its number among all (“3 / 4”); identical panels appear only once, numbered
together (“1 … 2 / 4”) with their count in the corner (“× 2”). Beside the drawing in landscape,
under it in portrait, the table of its parts; at the bottom of the frame, its efficiency. A panel
takes a page; the bars follow one another as long as they fit. All are at the same scale.

<!-- src: 48220dc13a58 -->
The pages are made for the workshop: black ink on a white ground, no grey fill, 5 mm margins.

<!-- src: 8cf7db50b0e1 -->
## Exporting the cutting diagram as DXF or SVG

<!-- src: a5e9dcc7cdb2 -->
For a CNC, a CAM or a laser cutter, a cutting diagram of sheets is saved with its parts in place, their
outlines and their machinings.

<!-- src: b2153b4bd032 -->
1. In the cutting diagram's title bar, click the export icon (“Export the cutting diagram”) and choose
   “DXF” or “SVG”.

<!-- src: 57dd50cba16f -->
   ![The menu of the export icon: “PDF”, “DXF” and “SVG”](../images/en/parts-16-export-menu.png)

<!-- src: 616d4d4120b4 -->
2. Choose what the files hold, on which layers and in which colours. The box is that of the [export of a
   part](export-flat.md#the-layers), with the settings and the presets of the format chosen.

<!-- src: 9163fb448b4f -->
   ![The box before exporting the cutting diagram: one row per kind of line](../images/en/parts-17-export-layers.png)

<!-- src: a65cfc39c683 -->
3. Click “Export”.

<!-- src: 3015b0a00f5b -->
There is one file per sheet; identical sheets make a single one, with their number in its name: “Sheet
01 (x2).svg”. A single file is saved where you like; several go to a new folder, in the place chosen.
In the browser, they are gathered in a zip file.

<!-- src: de9f2141b0e3 -->
Three rows are added to those of the parts:

<!-- src: 71e7170205ec -->
| Line | What it is | Layer to start with |
|---|---|---|
| “Sheet” | The sheet's edge | `SHEET` |
| “Offcuts” | The offcuts kept | `OFFCUT` |
| “Cuts” | The saw's cuts, a line in the middle of each | `CUT` |

<!-- src: a803663b1c6a -->
“Offcuts”, “Cuts” and “Text” are unticked to start with. A part's text is here its letter, the cutting
diagram's.

<!-- src: c6be0c69fd8f -->
- **The face written** is that of the [parts' shapes](#the-parts-shapes). With “Rectangle”, the parts are
  written without their shape or their machinings.
- **“Computed overflow”**: how far to extend, past the edge, a groove or a pocket drawn only up to the
  edge. At most the spacing between the parts, not to cut into the next one.
- **The file's zero** is at the sheet's bottom left corner.
- “Files to check” shows when parts have machinings on the other face, an overflow wider than the
  spacing, or a shape that could not be read.
- The bars are exported as PDF only.

<!-- src: 1abdbc9323f3 -->
## Sorting

<!-- src: 186dfe4d8c73 -->
The gear wheel, at the end of the list's title bar, opens its “Options”. Their “Sort” tab sets
the order of the groups and that of the parts of each group, as in OpenCutList:

<!-- src: 1b97266455f8 -->
- “Sort of the groups”: “Material type”, “Material name”, “Standard width”, “Standard
  thickness”;
- “Sort of the parts”: “Thickness”, “Length”, “Width”, “Quantity”, “Name”.

<!-- src: 1ad2d10b341a -->
The first property of the list sorts, the next ones break the ties. Dragging a property moves it;
the button at the end of its box sorts it the other way, ascending or descending. At first, the
groups go by type and by name, the thickest first, and the parts from the thickest, longest and
widest to the thinnest. The dimensions are compared as they are shown: a thickness of 18.0004 is
18 when the document shows whole millimetres. The parts without material, then the items to buy,
stay last.

<!-- src: 83f60d49972d -->
The parts' letters follow this order: A is the first part of its group, in the list, in print
and on the cutting diagrams. The columns' titles do not sort.

<!-- src: e91c40db7606 -->
“Apply” applies the sort to the document: it is saved with it, without counting as a change you
undo. The “Presets” keep sorts to take them up again, and “My defaults” is the one of new
documents.

<!-- src: 241da4898a11 -->
![The list's options: the sort of the groups and that of the parts](../images/en/parts-03-sort.png)

<!-- src: b35549cdb125 -->
## The list of a selection

<!-- src: 9debbdbd8e1a -->
What is selected in the view limits the list to its parts: their rows, their quantities, their
groups and their cutting diagrams count only the selected copies. A line says so at the top of the
list. With nothing selected, the list counts the whole model.

<!-- src: 745061e5e92c -->
![The three shelves selected in the view: the list counts only them](../images/en/parts-04-selection.png)

<!-- src: d77b22e23132 -->
The other way, hovering a row with the pointer marks every copy of that part in the view.

<!-- src: b4e3d9d5ccf2 -->
## Finding a part

<!-- src: 0a0d3780db55 -->
The search field, at the top of the list, keeps only the parts whose name or material holds each
word typed, ignoring capitals and accents: "oak stil" keeps the oak stiles. Like a selection, the
search holds for the whole list: the “Summary”, the totals, the print and the cutting diagrams
count only those parts. A line says so at the top of the list. Esc or the cross at the end of the
field clears it.

<!-- src: 5ae9d2d86fe7 -->
With a selection or a search, each part keeps its letter, the one it has in the list of the
whole model: its cutting diagrams carry the same letters as the full list.

<!-- src: 57c1eca5d359 -->
!["Part#2" searched: the list keeps only it, with its letter B](../images/en/parts-11-search.png)


<!-- src: d24356072132 -->
## Checking parts

<!-- src: b734f1c18387 -->
At the end of each part's name, after the pencil, a box checks it (“Check the part”), without
selecting it in the view. You check the parts of one group at a time: checking a part of another
group unchecks those of the first. A double-click on a box checks or unchecks the whole group.

<!-- src: 5d7363274576 -->
The box at the end of the “Name” header checks all the group's parts (“Check all the group's
parts”), or unchecks them when some already are. A dash in the box says that only part of the
group is checked.

<!-- src: 021575febcc2 -->
Checked rows take the selection's colour. Hovering one of them with the pointer lights them all
and marks all their copies in the view.

<!-- src: 860f4e97388d -->
![The stiles and the shelves checked: the box of the “Name” header is too, the icon of the “Cutting diagram” button checked](../images/en/parts-12-checked.png)

<!-- src: 67e7932bf26d -->
Clicking a checked row, or its pencil (“Edit the 2 checked parts”), opens a single box for all
the checked parts, “Properties · 2 parts”. A banner says so at the top (“These changes apply to
the 2 checked parts.”). The box shows the value the parts have in common, else “Several values”;
what you choose or type applies to each, and a description or a URL you leave untouched keeps
each part's own. “OK” applies it all in a single step, which one undo takes back at once. The
name, the 3D view and the properties stay each part's own: you edit them one by one.

<!-- src: 82e9097c78fc -->
![The properties of the two checked parts: the banner, their common values](../images/en/parts-14-checked-box.png)

<!-- src: b565000e665d -->
When parts of a group are checked, the icon of its “Cutting diagram” button takes a check mark:
the cutting diagram places only them. A banner says so at the top of each tab of its settings
(“This cutting diagram is limited to the 2 checked parts.”), and its title says how many, on
screen as in print (“Cutting diagram · Material 1 / 18 · 2 checked parts”).

<!-- src: 49a3c9c1bc54 -->
![The settings of the checked parts' cutting diagram: the banner above the settings](../images/en/parts-13-checked-cutting.png)

<!-- src: b5e6d32b9c48 -->
A new search or another selection in the view unchecks everything: you check among the parts
the list shows.

<!-- src: cce9cd385772 -->
## Printing the list

<!-- src: 6af24bc35e8a -->
In the “Parts list” title bar, the printer icon (“Print the parts list”) and the export icon
(“Export the parts list as PDF”) open the same box as for the cutting diagram, with its own
settings: A4 portrait by default, no “Colours”, and the “One Group per Page” box.

<!-- src: e1949a277b60 -->
![The box before printing the parts list](../images/en/parts-10-print-list.png)

<!-- src: f17201e83986 -->
The list printed is the one on screen: only the parts of the selection when there is one,
without the groups or the summary hidden by their eye, in the order of the sort. The first page
carries at its top the title, the document's name, the date and the unit; each page recalls at
its bottom the document and its number. First comes the “Summary”, with the “Total” row when the
materials have a mass or a price, then each group in a framed table: as its title, the chip of
the material's colour, its name and its thickness, and at the right its number of parts and its
total; under it, the columns of the screen. A mirrored part carries at the end of its name the
same icon as on screen.

<!-- src: a341e3086eec -->
The groups follow one another; a group that fits on a page is not split, else it goes on to the
next, its title followed by “(continued)”. With “One Group per Page”, the summary is alone on the
first page and each group starts its own: to give each one the list of its material or of its
machine.

<!-- src: fa64e792be21 -->
## Editing a part

<!-- src: e5172b2fae7c -->
A click on a row, or on the pencil at the end of its name, opens the part's box. It also opens
with “Edit…” in the “Entity Info”, and in the [library](library.md) with a double-click or with
“Edit” in its menu.

<!-- src: e40793a2e215 -->
At the top, the part in 3D. Drag to turn it, with Shift to pan it; the other gestures are the 3D
view's, set in the preferences. The buttons on the left show it in isometric, top, front or right
view; “Zoom Extents”, or a double-click, frames it again.

<!-- src: a1a947244b15 -->
Below:

<!-- src: c17f42ad20be -->
- “Name”;
- “Material”, chosen in the list of materials, each with its type's icon and its color, and
  “Finish”;
- “Source”: “Made”, “Bought” or “Existing”;
- “Symmetric”: the part is its own mirror image, its mirrored instances count with the others;
- “Description” and “URL”, optional: what the part is, where it comes from.

<!-- src: 479ab77383ed -->
A “Properties” page is added when the part has some. Nothing changes while the box is open: “OK”
applies everything at once, a single undo; “Cancel” or Esc apply nothing. A module has the same
box, without material or finish.

<!-- src: 1c5734002111 -->
![A shelf's box: its 3D view, its name, its material](../images/en/parts-08-box.png)
