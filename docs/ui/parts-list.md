---
status: built
code: [apps/skraft/src/workspaces/parts/table.rs, apps/skraft/src/app.rs, apps/skraft/src/app/, apps/skraft/src/workspaces.rs, crates/tools/src/editor/library.rs]
---

# Parts list

The « Liste des pièces » workspace ([Workspaces](workspaces.md)): the model's parts in a table on
the left of the central area, the 3D view on the right. A first step towards a cut list: what is
placed, in which material, of which size, how many.

## Rows

- **The tree walked by the components' source** (`Document::listed`,
  [decision 0057](../decisions/0057-materials-on-the-definition-typed-sources.md)): a part
  « Fabriqué » is a row, an assembly « Fabriqué » is gone through; a component « Acheté », part
  or assembly, is **one row, not gone through** (a drawer slide: one article, whatever its
  parts); a component « Existant » is **no row, not gone through** (a wall, a fridge). The source
  is chosen in the entity info (« Provenance »).
- **One row per component** so reached: its occurrences, at any depth. Its material is the
  part's (`Part::material`, what it is made of, not its finish: two copies in two materials
  are two parts); an assembly bought has none (« — »): what identifies it (a reference, a
  supplier, a price) comes later. Hidden occurrences count: they are in the model. Components
  not placed are not listed.
- **Columns**: name (the part's), material (« Matériau »; « Aucune » when none), length, width, thickness —
  the box of the part's final B-rep along its red, green and blue axes (the scene's
  exact bounds, else the shape's vertices; « — » while the kernel computes it), an assembly's
  the box of its parts' boxes in its axes —, quantity (its
  occurrences). Lengths in the document's units; their
  symbol, when the document shows it, is in the column's header (« Longueur (mm) »), not in each
  cell. The columns are as wide as a number at the document's decimals.
- **Grouped by material and standard dimension**
  ([decision 0064](../decisions/0064-material-standards-and-parts-list-groups.md), `groups`):
  a part's dimension matched to its material's standards (`MaterialSpec::standard`), within
  the document's precision (half its last decimal shown: 17.98 is 18 at no decimal): a sheet by
  its thickness, a profile by its section either way round, solid wood by the smallest rough
  thickness covering the part's plus its thickness allowance; a generic material, one group. The
  materials by name, each by its dimension; then the components bought (« Articles achetés »),
  then the parts without material. A part whose size is not known yet goes by its material
  alone. Each group a header line: its material and dimension (« CP Bouleau · 18 »), its total
  (a sheet's area, solid wood's volume at its rough thickness, a profile's length: m², m³, m —
  ft², ft³, ft in inches or feet), its parts' count; a click on it folds or unfolds it
  (`PartsListState::folded`, every group open at first). **Off standard** (`Fit::Off`): its
  real dimension, a warning mark (its tip « Épaisseur non standard », « Section non standard »)
  and « Ajouter », which adds the dimension to the material's standards
  (`Operation::SetMaterialSpec`). A material declaring none (`Fit::Undeclared`) groups by the real
  dimension, unflagged. A row whose thickness is larger than its width has a warning mark: its
  axes to check (« Réorienter »).
- **Sorted** within each group by a column's header: a click sorts by it (names and materials ascending, numbers
  descending), a second click the other way; the chevron beside the header says which. Equal
  rows by name; no material last. By name at first. Names and materials compare as the
  navigator's names ([Sorting](interface.md#sorting), `NameKey`): case and accents ignored,
  numbers as numbers (« Pièce#2 » before « Pièce#10 »).
- **Kept** per document (`Doc::parts_list`: the sort, the groups folded, the groups for the history's revision —
  built again while a shape is not known yet).

## Selection

Both ways, the 3D view's selection being the one:

- **A row clicked selects its occurrences** under the context edited
  (`Editor::select_occurrences`, as « Sélectionner les occurrences » of the library's components:
  the scope turned to « Pièces » when one lies deeper than the context's children).
- **A row is lit** when one of its occurrences is selected, picked at any depth or under an
  occurrence selected in the context edited.

## The stage

At first no side panel is shown: the table over half the area, the view over the other half
(the panels come back from the View menu or the preferences, in their places). The table is a
card titled « Liste des pièces », its title bar the side panels' (`title_bar`;
no chevron: it is neither folded nor moved), from the left column (or the area's edge) to the
3D view; the view goes on
to the area's right edge, the right column over it. For the ribbon the table counts as a column:
the ribbon is centred between it and the right column when it fits there whole, the table then
taking the area's whole height, as the columns; else the ribbon goes above them all, over the
area's width, and the table starts under it ([Workspaces and ribbon](ribbon.md#layout)). The
choice depends on the widths only: dragging the separation may move the ribbon from one to the
other, the table then dropping under it. The separation between
them is dragged (double click: the middle); the share is the preference `table_share` (20 % to
80 % of the room between the columns). Beside the view, the area's ground is the view's colour.
See [Workspaces](workspaces.md#stage).

## Ribbon

The fixed group: Select. One tab, « Liste »: the View group (zoom extents pinned, the standard
views in its menu).

## Driving

Handles ([Control protocol](../control-protocol.md)): `parts_list` (the card),
`parts_list_header:<column>` (`name`, `material`, `length`, `width`, `thickness`, `quantity`),
`parts_list_row:<component>`, `stage_split`.
