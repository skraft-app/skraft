<!-- src: d92d913d7bbc -->
# Materials

<!-- src: e605118f7706 -->
You can give each part a material, which determines how the part looks in the view and what the
“Parts list” shows for it. The “Materials” panel groups materials in three tabs: the “Materials”
that parts are made of, the “Coverings” glued to their faces (veneers and edge bands), and the
“Finishes”.

<!-- src: 6238dedd80c9 -->
## Creating a material

<!-- src: ac9805cacb1a -->
In the “Materials” panel, click the `+` button.

<!-- src: a162660a1519 -->
![The “Materials” panel: click `+` to create a material](../images/en/paint-01-panel.png)

<!-- src: c968e9a3753a -->
The “New Material” dialog opens. A name is already filled in and selected, so you can just type to
replace it. Set up the material here, including its color or texture, then click “Create” to add it
to the list. If you click “Cancel”, nothing is created.

<!-- src: 2dea66dc83c3 -->
Click the new material to select it: “Paint” will now apply this material. The “Entity Info” shows
its main properties (name, category and appearance) and an “Edit…” button.

<!-- src: 12e5a18a1147 -->
![The new material, selected](../images/en/paint-02-material.png)

<!-- src: 6eda16420f3b -->
## Editing a material

<!-- src: 5787f5ff2d9e -->
There are several ways to open the dialog of a material: double-click the material in the panel,
right-click it and choose “Edit”, click “Edit…” in the “Entity Info”, or click the pencil of a group
in the [parts list](parts.md). To rename a material, choose “Rename” in the same right-click menu,
or press F2.

<!-- src: da66e1e697d5 -->
Nothing changes while the dialog is open. “OK” applies all your changes at once, and a single undo
reverts them. “Cancel” or Esc discards them. If Skraft cannot read a value, the field is outlined in
red and a sign appears on its tab. “OK” stays grayed out until you correct the value.

<!-- src: 49b263d8eec7 -->
The dialog has two pages: “General” and “Appearance”.

<!-- src: 68ea70e41e51 -->
## General

<!-- src: d9afa80f56bd -->
At the top are the **Name**, a **Description** and a **URL**. The description can be a few lines
long, for example a reference or a wood species. The URL can be the supplier's page, and the button
to the right of the field opens it in your browser. Both are optional. The **Category** comes next.

<!-- src: ad276f6b787f -->
The “Category” of a material tells Skraft in what form you buy it. Choose “Generic” for things
counted by the piece (glass, a printed part), “Sheet” for sheet goods (plywood, sheet metal,
acrylic), “Profile” for bars (a batten, a tube, an aluminum extrusion) and “Solid Wood” for rough
boards. A covering is “Generic”, “Veneer” or “Edge Banding”. A finish is a “Coat” or a “Sequence”,
which is several coats on top of each other, listed under “Coats”.

<!-- src: 89df23777b9a -->
The settings for the category are below it, in tabs. The `?` at the end of a row explains what the
setting is for.

<!-- src: b246837b5cb2 -->
### Formats

<!-- src: 420f247cfa76 -->
These are the standard dimensions, the sizes you can buy:

<!-- src: 26a07ecf9ca4 -->
- **Thicknesses** of a sheet, **Rough thicknesses** of solid wood, **Formats** of a sheet or veneer
  (length x width), **Sections** of a profile (width x thickness), **Lengths**, and **Widths** of an
  edge banding. Each row holds one value: `+` adds a row, `−` removes it and `×` clears it. Within a
  row, type `x` to move from the length to the width.
- **Thickness** of a veneer or an edge banding. There is only one, so create two materials if you
  use two thicknesses.
- **Grain direction**: the parts have a grain that runs along their length, from the wood itself or
  from a decorative pattern.

<!-- src: efe827ea721b -->
![A sheet and its standard dimensions](../images/en/materials-01-standards.png)

<!-- src: 5bd80a9eb6da -->
When you choose a new category, the material starts with the **defaults** of that category. At
first, these are the same as in OpenCutList. Use the “Presets” menu at the end of the row of tabs to
save the values of the material, either as “My defaults” for its category or as a named preset such
as "Supplier A plywood". You can then apply them in one click. “Original values” restores the
OpenCutList values.

<!-- src: a995fc00c69e -->
### Attributes

<!-- src: d6b62b079497 -->
You can set the **Density** and the **Price** of a material or a covering. Each has a default value,
which applies to all dimensions. If a dimension has a value of its own, click `+` to add a row,
choose the dimension from the list (a thickness, a section, or a thickness with a format), then type
the value. Click the badge at the start of the field to choose the unit. Prices can be per m², per
m³, per meter or per piece, or in the equivalent imperial units. The price per piece is available
when the dimension identifies a particular sheet or bar. Densities can be in kilograms or pounds.
Drag the rows by their handle to reorder them.

<!-- src: 16c6bececd5e -->
![A default price, and a different price for one thickness](../images/en/materials-02-prices.png)

<!-- src: fa926b713914 -->
The “Parts list” uses these values to calculate the mass and cost of each group. The currency symbol
is the one chosen in the model's [settings](preferences.md).

<!-- src: 5f52e69e3c74 -->
### Cutting options

<!-- src: 8050d574d403 -->
**Allowances** are the extra material added to each dimension of a part when you cut it. A part can
also have [an allowance of its own](parts.md#adding-an-allowance-to-a-part), on top of this one.

<!-- src: b0abb0b21385 -->
## Appearance

<!-- src: f755f0858f6f -->
This page sets the **Color** of the material and its **Texture**, which is a PNG or JPEG image.
Click the “Add” frame to choose an image, or drag one from the Finder or File Explorer and drop it
on the window. The frame is highlighted and says “Drop an image”. The image is added to the material
whose dialog is open or, if there is none, to the material shown in the “Entity Info”. When there is
a texture, the color is the average color of the image, and you cannot change it until you remove
the image. One button on the image rotates it by a quarter turn, so that the grain runs the other
way, and another removes it. If the material has a **Grain direction**, an arrow below the image
shows how the grain runs on the parts, along their length. Rotate the image so that its own grain
follows the arrow. The **Actual size** (width x height) is the area that the image covers on the
parts.

<!-- src: 1156a3d89de8 -->
### Where the material is cut

<!-- src: 838280bf6a5c -->
Sheet goods and solid wood can look different where they are cut. By default, they do not: a cut
looks like the rest of the part.

<!-- src: 0eb251bde31b -->
![Melamine-faced particleboard, plywood and solid wood](../images/en/materials-04-cuts.png)

<!-- src: c3f1180d4f6d -->
- The “Core” of a sheet is visible on its edges and in its grooves, pockets and drilled holes.
  Choose “Particleboard”, “MDF” or “Plywood”. Edge banding hides the core, so you can see at a
  glance which edges still need banding.
- The “End grain” of solid wood is visible where the grain is cut: at the ends, on a miter or in a
  drilled hole. Choose “Growth rings” to show the rings.

<!-- src: 84bf675ee50f -->
“Other” starts with a plain color, which you can change or replace with your own image. You set the
color, the texture and the “Actual size” in the same way as for the surface. The image repeats at
that size.

<!-- src: a06077aa8bb8 -->
![The core of a sheet, below its appearance](../images/en/materials-03-core.png)

<!-- src: ffea171e3e68 -->
When there is an image, one more setting appears:

<!-- src: e6b1846a69ae -->
- **Pocket bottoms**, for sheet goods: “Texture” also shows the image at the bottom of pockets and
  grooves, which suits a uniform core such as particleboard. “Average color” shows a plain color
  there, which suits the layers of plywood.
- **Tint**, for solid wood: with “From the surface”, the rings take the color of the wood, slightly
  darker, and follow it if it changes. “From the image” keeps the image as it is, for a real photo.

<!-- src: b7a7d79a2d37 -->
A bent sheet also shows its core, on its edges and in its cutouts. The layers of bent plywood are
not drawn: its edges have the average color of the core.

<!-- src: 0faa31d06725 -->
### A coat

<!-- src: e63fd43d5bb6 -->
A coat also has a **Mode** (“Covering” or “Tinting”) and an **Intensity**.

<!-- src: 12a6663a1b1e -->
## Painting

<!-- src: 074bcf8a6121 -->
To apply a material to parts, see [Paint](paint.md). To reuse the material of an existing part, see
[Sample Paint](sample.md).
