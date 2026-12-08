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

<!-- src: c968e9a3753a -->
The “New Material” box opens, its name already proposed and selected: just type to replace it.
The material is set there before it exists, its color or texture included, then “Create” adds it
to the list; “Cancel” makes nothing.

<!-- src: 2dea66dc83c3 -->
A click on the new material chooses it: it is the one “Paint” will lay. “Entity Info” shows its
essentials (name, category, look) and the “Edit…” button.

<!-- src: 12e5a18a1147 -->
![The new material, chosen](../images/en/paint-02-material.png)

<!-- src: 6eda16420f3b -->
## Editing a material

<!-- src: 5787f5ff2d9e -->
A material's box opens with a double-click on it in the panel, with “Edit” in its menu (right
click), with “Edit…” in “Entity Info”, or with the pencil of a group in the [parts
list](parts.md). It is also renamed with “Rename” in the same menu, or with F2.

<!-- src: da66e1e697d5 -->
Nothing changes while the box is open: “OK” applies everything done in it, and a single undo
takes it back; “Cancel” or Esc apply nothing. A value that cannot be read is circled in red, its
tab bears a sign, and “OK” stays greyed until it is corrected.

<!-- src: 49b263d8eec7 -->
The box has two pages: “General” and “Appearance”.

<!-- src: 68ea70e41e51 -->
## General

<!-- src: d9afa80f56bd -->
At the top, the **Name**, a **Description** of a few lines (a reference, a wood species) and a
**URL** (the supplier's page, which the button at the right of the field opens in the browser):
both optional. Then the **Category**.

<!-- src: ad276f6b787f -->
A material's “Category” says what form it is bought in: “Generic” for what is counted by the
piece (glass, a printed part), “Sheet” for a plate (plywood, sheet metal, acrylic), “Profile”
for a bar (a batten, a tube, an aluminium extrusion), “Solid Wood” for a rough board. A covering
is “Generic”, “Veneer” or “Edge Banding”; a finish, “Coat” or “Sequence” (several coats one on
another, under “Coats”).

<!-- src: 89df23777b9a -->
Under the category, its settings are arranged in tabs; the `?` at the end of a row tells what it
is for.

<!-- src: b246837b5cb2 -->
### Formats

<!-- src: 420f247cfa76 -->
The standard dimensions, the ones found in shops:

<!-- src: 26a07ecf9ca4 -->
- **Thicknesses** of a sheet, **Rough thicknesses** of solid wood, **Formats** of a sheet or a
  veneer (length x width), **Sections** of a profile (width x thickness), **Lengths**,
  **Widths** of an edge banding. One value per row: `+` adds one, `−` removes it, `×` clears
  it. In a row, `x` goes from the length to the width.
- **Thickness** of a veneer or an edge banding: only one, two thicknesses make two materials.
- **Grain direction**: the parts have a grain along their length, the wood's or a pattern's.

<!-- src: efe827ea721b -->
![A sheet and its standard dimensions](../images/en/materials-01-standards.png)

<!-- src: b1f85113b423 -->
A new category starts from that category's **defaults**: at first, OpenCutList's. At the end of
the tabs' row, the “Presets” menu saves the material's values to its category's “My defaults”,
or to a named preset (“Supplier A plywood”), and gives them back in one click; “Original values”
takes OpenCutList's back.

<!-- src: a995fc00c69e -->
### Attributes

<!-- src: d6b62b079497 -->
The **Density** and the **Price** of a material or a covering. Each first has its default value,
which holds for all its dimensions. The `+` adds a row for a dimension that has its own value:
choose it in the list (a thickness, a section, or a thickness with a format), then type the
value. The unit is chosen in the badge at the start of the field: per m², per m³, per metre, per
piece (when the dimension tells which sheet or bar), or their imperial equivalents; a density in
kg or in pounds. The rows are reordered by dragging them by their handle.

<!-- src: 16c6bececd5e -->
![A default price, and another for a thickness](../images/en/materials-02-prices.png)

<!-- src: ec22233ceb7c -->
The “Parts list” works out from them each group's mass and cost. The currency is the model's,
chosen in its settings.

<!-- src: 5f52e69e3c74 -->
### Cutting options

<!-- src: d2d324ff7c12 -->
The **Allowances**: what is added to the part to cut it, for each of its dimensions.

<!-- src: b0abb0b21385 -->
## Appearance

<!-- src: f755f0858f6f -->
The material's **Color**, and its **Texture**: an image (PNG, JPEG) chosen with a click in the
“Add” frame, or dragged from the Finder or the Explorer and dropped on the window: the frame
lights up, “Drop the image”, and the image goes to the material of the open box, otherwise to
the one “Entity Info” shows. With a texture, the color becomes the image's mean color, locked
while the image stays. On the image, one button turns it a quarter turn (the grain the other
way), another removes it. Under the image of a material that has a **Grain direction**, an arrow shows
where that grain goes on the parts, along their length: you turn the image to lay its own so.
Its **Real size**, width x height, tells the area the image covers on
the parts.

<!-- src: e63fd43d5bb6 -->
A coat also has its **Mode** (“Covering” or “Tinting”) and its **Intensity**.

<!-- src: 12a6663a1b1e -->
## Painting

<!-- src: 074bcf8a6121 -->
To put a material on the parts: [Paint](paint.md). To take a part's material again: [Sample
Paint](sample.md).
