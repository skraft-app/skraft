<!-- src: 3ff46327e11b -->
# Groups

<!-- src: 4dba1619a671 -->
Parts are grouped by material and standard dimension, the way you buy the material: all parts cut
from 18 mm sheets are in one group, and those cut from 22 mm sheets are in another. Each group has
its own table, with a border on the left in the color of its category. The title of the table
shows the material and the standard dimension, such as "Birch plywood / 18". The columns depend on
the category. For sheets and profiles, the thickness or section is already in the title, so it has
no column. Profiles only have a length, and bought items only have a quantity. Groups follow the
[sort order](sort-parts.md#sorting). Parts without a material come after all the other groups, followed by the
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
