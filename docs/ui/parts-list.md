---
status: built
code: [apps/skraft/src/workspaces/parts/table.rs, apps/skraft/src/workspaces/parts/plan.rs, crates/model/src/cutlist.rs, crates/model/src/cutting.rs, apps/skraft/src/app.rs, apps/skraft/src/app/, apps/skraft/src/workspaces.rs, crates/tools/src/editor/library.rs]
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
  alone.
- **A block per group**, as OpenCutList's cut list (one table per group, not one table of
  foldable rows): the kit's `band_block`, its left band the group's category's colour
  (OpenCutList's: solid wood green, sheet amber, profile pink, bought dark grey, generic and none
  grey), square cornered. Its title, in the titles' bold: its eye first, the material's swatch,
  its name and dimension (« CP Bouleau / 18 »); its count and total are the summary's, not
  repeated. At its right end, a material's group: a pencil opening the material's box
  (`parts_list_block_edit:<k>`, [Materials catalog](catalog.md), decision 0069), then
  « Calepinage… » for a sheet or a profile.
  **Off standard** (`Fit::Off`): the dimension in the warning's colour, « Épaisseur non
  standard » / « Section non standard », « Ajouter », which adds the dimension to the material's
  standards (`Operation::SetMaterialSpec`). A material declaring none (`Fit::Undeclared`) groups
  by the real dimension, unflagged.
- **Its table ruled, not striped**: a line under each row but the last (the block's frame
  closes it) and between the columns, in the outlines' colour, numbers off the right border
  (`grid`); right under its title, no margin above nor below; its header row a little taller
  than its rows, its titles centred but the name's. **Why:** rows of alternate grounds
  broke the reading (asked on 2026-12-01); OpenCutList's tables are ruled.
- **Its columns, its category's** (`Group::columns`, OpenCutList's per type): name, quantity,
  then a sheet's length and width (its thickness in the title), solid wood's length, width and
  thickness, a profile's length (its section in the title), a generic material's or none's three,
  a bought item none. When the material has allowances, the cutting dimensions (« Long.
  débit », « Larg. débit »: the part's plus its allowances, in bold) come before the part's. A
  row whose thickness is larger than its width has a warning mark: its axes to check
  (« Réorienter »). No material column: the block says it. A block narrower than its columns
  scrolls sideways on its own; on a phone the whole list does.
- **The summary first** (« Récapitulatif »), ruled as the blocks, without a band, its title row dark
  (`BlockLook::Strong`: the theme's dark, the title bar's, as OpenCutList's dark summary): a row
  per group (« Matériau / Dimensions »), its mark — the material's swatch, the « Aucune » swatch
  without material, the bought mark for the bought items: the titles lined up —, its
  title (a warning mark off standard) and at the cell's right end its mini-tools, OpenCutList's —
  an arrow to its block (« Aller au groupe »), a pencil opening its material's box
  (`parts_list_edit:<k>`, « Modifier la matière « … » », none for the bought items nor « Aucune »),
  its eye —, its count (« Qté »), its total in its column (« Surface »,
  « Volume », « Longueur », each shown when a group has one, its unit in its header: m², m³ at
  three decimals, m — ft², ft³, ft in inches or feet; a sheet's area, solid wood's volume at its
  rough thickness, a profile's length — all at the cutting dimensions, the parts and their
  allowances, as OpenCutList's cutting totals), its mass (« Masse (kg) ») and cost (« Coût (€) »,
  the document's currency), each shown when a group has one: its stock's volume times its
  material's density and price at its standard (`share_of`, docs/decisions/0064); a last row
  « Total » sums the masses and the costs. A click on a row, but on a mini-tool, does as its
  arrow, the default: the list scrolls to its block. Wider than the list, it scrolls sideways on
  its own, as a block.
- **Hidden** (the eye, in the summary or the block's title): the block dimmed, its title alone,
  its row in the summary weak with a struck eye; per document, for the session
  (`PartsListState::hidden`). **Why:** OpenCutList's, a group set aside rather than folded; it
  will leave the group out of exports and prints.
- **Sorted** within each group by a column's header: a click sorts by it (names and materials ascending, numbers
  descending), a second click the other way; the chevron beside the header says which. Equal
  rows by name; no material last. By name at first. Names and materials compare as the
  navigator's names ([Sorting](interface.md#sorting), `NameKey`): case and accents ignored,
  numbers as numbers (« Pièce#2 » before « Pièce#10 »).
- **Kept** per document (`Doc::parts_list`: the sort, the groups hidden, the groups for the history's revision —
  built again while a shape is not known yet).

## The cut list and the plans' settings, in the model

The rows and their groups — their standards, totals, masses and costs — are computed by the
model (`skraft_model::cutlist`: `rows`, `groups`, in the order their first rows come), which
the list shows, sorting the groups by name for display, and from which the cutting plans are
built ([decision 0066](../decisions/0066-cutting-plans-in-the-parts-list.md)). A group's plan
settings (`skraft_model::cutting::CuttingSettings`: spacing, margin, stages, first cuts, offcuts
to keep, the formats offered and their quantities, the offcuts on the shelf; by default a
spacing of 3.2, a margin of 10, three stages, every offcut kept) are kept per group in the document
(`Document::cutting`, `Operation::SetCutting`), and go with their material when it is deleted.
`cutting::instance` builds the solver's instance of a group: its rows at their cutting
dimensions in tenths of a millimetre, turned only when the material has no direction; the
material's formats (a sheet's) or lengths (a profile's) as the settings offer them, each at its
price per piece in hundredths of the currency (looked up at the group's standard and that
format or length), then the shelf's offcuts, free; `NoPlan` for a group not cut from stock, one
without stock, or one whose sizes the kernel is still computing.

## A group's cutting plan

A sheet's or a profile's block has « Calepinage… » at its title's right end (handle
`parts_list_plan:<k>`). It opens **the plan's box** first (`parts/dialogs/cutting.rs`, an action
box of [Presets and action boxes](presets.md), decision 0067), on the group's settings, else the
user's defaults (the `cutting` presets' « Mes valeurs par défaut », else the app's: a 3.2 mm spacing
and a 10 mm margin, ⅛″ and ½″ in inches):

- **the problem type** in its band, « Barre », « Guillotine » or « Rectangle »
  (`cutting:problem:<k>`, in that order, OpenCutList's), a type the group cannot take greyed (a
  profile is cut as bars only; a sheet as any, its strips laid by their length as bars);
- **« Matériau »**: « Panneaux standards » (« Barres standards » for a profile), one row a
  format of the material used, every one at first, picked among those left (`cutting:formats`),
  with how many there are (empty for as many as needed), « Ajouter une taille… » choosing the
  material and closing the box; for a sheet cut as bars, its « Barres standards »
  instead, lengths typed (`cutting:lengths`); then « Chutes de panneau » or « Chutes de barre »,
  each its size and quantity (1 when empty), free and used first (`cutting:offcuts`). An offcut
  of a sheet cut as bars needs no width;
- **« Configuration »**: under « Scie », « Espacement » and « Marge » (`cutting:spacing`,
  `cutting:margin`): the least length between two parts (the saw's kerf) and from the edges
  (what the saw trims off). **Why** these names: they are the same for every type, a router's
  diameter or a margin kept clear as much as a saw's, so that switching types keeps them. Under
  « Plan », the type's own — the guillotine's « Étages » (2, 3, « Illimité »;
  `cutting:stages`) and « Premières coupes » (« Indifférent », across the length or the width;
  `cutting:first_cuts`) —, and « Chutes gardées », per type: « Toutes »,
  « Au moins » a size (`cutting:keep_size`; a length for bars, `cutting:keep_length`),
  « Aucune » (`cutting:keep`). « Rectangle » has no « Plan » of its own yet.

The handles of the lists of sizes are `size_list`'s: `<id>:<row>:<cell>`, `<id>:<row>:clear`,
`<id>:grip:<row>` (its rows moved by their grips), `<id>:add`, `<id>:remove:<row>`,
`<id>:pick:<k>`, `<id>:action`.

Its fields are typed in the document's unit, exact; one shown that does not read is outlined in red,
its tab marked, and greys « Calepinage »; the line above the buttons says so.
**« Calepinage »** (`cutting.ok`, the same text as the block's button, without « … »: the plan
comes next, not another box) sets the group's settings when they changed
(`Operation::SetCutting`) and its plan slides in, or is computed again in place. Its
« Préréglages » keep everything but the stock (`PROJECT_KEYS`: the formats, the strips' bars, the shelf).

Its plan **slides over the list** from the right in 0.2 s, as
OpenCutList's slides, **its title bar over the card's** (`kit::widgets::card_slide`, decision
0068: both drawn meanwhile, the card's frame and size kept): its title (« Calepinage · CP Bouleau
/ 18 »), then at the bar's right end the material's pencil (`parts_list_plan:edit`, its box),
« Calepinage… » (`parts_list_plan:again`: its box again, on
the settings it was computed with) and « Fermer » (`parts_list_plan:close`); closed, it slides out
to the right and the list is where it was; the 3D view stays beside it. The plan (`plan.rs`) is the solver's, for the
group's instance with its settings (the document's, else the user's defaults), its rows in their
group's order; **computed off the UI thread** (a thread on desktop, « Calcul du plan » meanwhile;
at once on the web for now, the kernel worker's later), **cached** per document under the key of
its instance — the parts, the stock and its costs, the settings —, so a plan opened again for
the same question is shown at once, and computed again when any of them changed. It shows:

- **a summary**: the sheets or bars used per stock (« Panneau 2440 x 1220 × 2 », « Chute … »),
  the efficiency (the parts' area or length over the stock's), the offcuts kept (count, area or
  length), the cuts (count, length), the cost when every stock used has a price;
- **each sheet or bar drawn**, identical ones once with their count: the parts in the material's
  colour, lighter, each its letter and its cutting size, a turned one marked « ↻ »; the kept
  offcuts hatched with their size. A part hovered lights; clicked, its occurrences are
  selected.

**Laid freely** (« Rectangle »), a plan has no cut tree: neither offcuts kept nor cuts in its
summary, none hatched. **Why**: its solver's plan is each sheet's placements only, the toolpaths
being the CAM's; its offcuts come with `skraft-packing`'s decision 0003, step 2.

**A part's letter** (`Row::number`, `Row::letter`: A, B… Z, AA…) is its row's place in its group,
in the order the rows come — the same on the plan and in the block's first column, « N° »,
whatever the list's sort.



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
