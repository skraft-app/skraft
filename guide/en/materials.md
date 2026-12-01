<!-- src: d92d913d7bbc -->
# Materials

<!-- src: e605118f7706 -->
Each part can have a material: the one it shows in the view, and the one the “Parts list” will
read. The “Materials” panel gathers them, in three tabs: the “Materials” parts are made of, the
“Coverings” glued on their faces (veneers, edge bands), and the “Finishes”.

<!-- src: 6238dedd80c9 -->
## Making a material

<!-- src: ac9805cacb1a -->
In the “Materials” panel, click the `+` button.

<!-- src: a162660a1519 -->
![The “Materials” panel: `+` makes a material](../images/en/paint-01-panel.png)

<!-- src: 6265f2fb07d1 -->
The new material shows in the list. A click chooses it: it is the one “Paint” will lay. It is
renamed with a double-click, and its settings show in “Entity Info”.

<!-- src: 12e5a18a1147 -->
![The new material, chosen](../images/en/paint-02-material.png)

<!-- src: 3b4f5dfc6174 -->
## Category and standard dimensions

<!-- src: a3cfbbc7b670 -->
A material's “Category” says what form it is bought in: “Generic” for what is counted by the
piece (glass, a printed part), “Sheet” for a plate (plywood, sheet metal, acrylic), “Profile”
for a bar (a batten, a tube, an aluminium extrusion), “Solid Wood” for a rough board. A covering
is “Generic”, “Veneer” or “Edge Banding”.

<!-- src: 449e8ac2890d -->
Once chosen, the category shows its standard dimensions, the ones found in shops:

<!-- src: 1d2eea4740e4 -->
- **Thicknesses** of a sheet, **Rough thicknesses** of solid wood, **Formats** of a sheet or a
  veneer (length x width), **Sections** of a profile (width x thickness), **Lengths**,
  **Widths** of an edge banding. Several values are separated by `;`: `18;22`,
  `2440 x 1220; 2500 x 1250`.
- **Thickness** of a veneer or an edge banding: only one, two thicknesses make two materials.
- **Allowance**: what is added to the part to cut it, for each of its dimensions.
- **Direction**: the parts have a direction along their length, the wood's grain or a pattern.

<!-- src: efe827ea721b -->
![A sheet and its standard dimensions](../images/en/materials-01-standards.png)

<!-- src: 580deded75de -->
A new category starts from that category's **defaults**: at first, OpenCutList's. On the
“Defaults” row, the “Presets” menu saves the material's values to its category's “My defaults”,
or to a named preset (“Supplier A plywood”), and gives them back in one click; “Original values”
takes OpenCutList's back.

<!-- src: ceb224fdfa31 -->
## Prices and density

<!-- src: 55526e08550b -->
Under its standard dimensions, a material or a covering has its “Prices” and its “Density”. Each
has a “Default” row, which holds for all its dimensions. The “Add” button opens a row for a
dimension that has its own value: choose the dimension in the list (a thickness, a section, or a
thickness with a format), then type the value; the “×” at the end of the row removes it. Each
value is given in the unit chosen beside it: per m², per m³, per metre, per piece (when the
dimension tells which sheet or bar), or their imperial equivalents; a density in kg or in pounds.

<!-- src: ec22233ceb7c -->
The “Parts list” works out from them each group's mass and cost. The currency is the model's,
chosen in its settings.

<!-- src: 12a6663a1b1e -->
## Painting

<!-- src: 074bcf8a6121 -->
To put a material on the parts: [Paint](paint.md). To take a part's material again: [Sample
Paint](sample.md).
