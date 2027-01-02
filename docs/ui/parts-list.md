---
status: built
code: [apps/skraft/src/workspaces/parts/table.rs, apps/skraft/src/workspaces/parts/table/moved.rs, apps/skraft/src/workspaces/parts/diagram.rs, apps/skraft/src/workspaces/parts/diagram/draw.rs, crates/model/src/cutlist.rs, crates/kernel/src/bent.rs, crates/model/src/cutting.rs, apps/skraft/src/app.rs, apps/skraft/src/app/, apps/skraft/src/workspaces.rs, crates/tools/src/editor/library.rs, crates/tools/src/editor/flat_parts.rs, apps/skraft/src/workspaces/common/dialogs/component.rs, apps/skraft/src/workspaces/common/parts_table.rs, apps/skraft/src/workspaces/parts/dialogs/lay_out.rs, apps/skraft/src/workspaces/drawing/sheet/lay_out.rs, apps/skraft/src/workspaces/common/lay_out.rs]
---

# Parts list

The « Liste des pièces » workspace ([Workspaces](workspaces.md)): the model's parts in a table on
the left of the central area, the 3D view on the right. A first step towards a cut list: what is
placed, in which material, of which size, how many.

## Rows

- **The tree walked by the components' source** (`Document::listed`,
  [decision 0057](../decisions/0057-materials-on-the-definition-typed-sources.md)): a part
  « Fabriqué » is a row, a module « Fabriqué » is gone through; a component « Acheté », part
  or module, is **one row, not gone through** (a drawer slide: one article, whatever its
  parts), an article without material, in the bought items' group — a part bought too, out of its
  material's group and its diagrams; a component « Existant » is **no row, not gone through** (a
  wall, a fridge). The source is chosen in the part's box or the entity info (« Provenance »).
- **One row per component** so reached: its occurrences, at any depth. Its material is the
  part's (`Part::material`, what it is made of, not its finish: two copies in two materials
  are two parts); a component bought has none (« — »): what identifies it (a reference, a
  supplier, a price) comes later. **Hidden occurrences are left out**, with all they hold
  (`Document::listed`), the cutting diagrams with them; « Voir les éléments masqués » changes
  nothing here. **Why:** OpenCutList's rule, where hiding sets a variant or a jig aside; a
  SketchUp file's hidden instances come in hidden ([SketchUp import](../io/skp-import.md)).
  Components not placed are not listed.
- **A row per hand** (OpenCutList's flipped parts): the occurrences placed mirrored — an odd
  number of mirrors along their path, the sign of their world placement's determinant
  (`Listed::mirrored`) — are a row of their own (`Row::mirrored`, its key `RowKey`: component
  and hand), with its own number; the same name, and the copy tools' mirror
  icon at the name's right end, an `info_mark` (the kit's info ink, a blue), an
  `info_separator` between it and the pencil (OpenCutList's info icons before its mini-tools; « Cette pièce est en miroir par
  rapport à sa définition »). Components bought alike. **Unless symmetric**
  (`Component::symmetric`, the box's « Symétrique », OpenCutList's `symmetrical`): its
  occurrences then make one row whatever their hand. **Why** never guessed, not even for a
  part that fills its box: an edge banded on one side only makes a plain board's mirror
  another part.
- **Columns**: name (the part's), material (« Matériau »; « Aucune » when none), length, width, thickness —
  the box of the part's final B-rep along its red, green and blue axes (the scene's
  exact bounds, else the shape's vertices; « — » while the kernel computes it), a module's
  the box of its parts' boxes in its axes —, quantity (its
  occurrences, or the pieces to cut of a part in [layers](#layers)). Lengths in the document's units; their
  symbol, when the document shows it, is in the column's header (« Longueur (mm) »), not in each
  cell. The columns are as wide as a number at the document's decimals.
- **Grouped by material and standard dimension**
  ([decision 0064](../decisions/0064-material-standards-and-parts-list-groups.md), `groups`):
  a part's dimension matched to its material's standards (`MaterialSpec::standard`), within
  the document's precision (half its last decimal shown: 17.98 is 18 at no decimal): a sheet by
  its thickness, a profile by its section either way round, solid wood by the smallest rough
  thickness covering the part's plus its thickness allowance; a generic material, one group. In
  the [sort strategy](#sorting)'s order; then the parts without material (« Sans matériau »),
  then the components bought (« Articles à acheter »), last. A part whose size is not known yet
  goes by its material alone.
- **A block per group**, as OpenCutList's cut list (one table per group, not one table of
  foldable rows): the kit's `band_block`, its left band the group's category's colour
  (OpenCutList's: solid wood green, sheet amber, profile pink, bought dark grey, generic and none
  grey), square cornered. Its title, at its rows' size: its eye first, its type's icon (as its summary row's,
  `kind_of`), the material's swatch (none for the bought items: their type's icon says them),
  its name and the slash in the regular weight, its dimension in the titles' bold
  (« CP Bouleau / **18** », `group_title`), « Sans matériau » and the bought items' title regular; its count and total are the summary's, not
  repeated; « Calepinage… » at its right end for a sheet or a profile, a mini button after the
  cutting diagram's icon. Its title row closed by a
  line in the outline's colour (`band_block`).
  **Off standard** (`Fit::Off`): the dimension in the warning's colour, then one zone
  (`warning_flag`, OpenCutList's): « Épaisseur non standard » / « Section non standard » and,
  after a thin line, its « + », which adds the dimension to the material's standards
  (`Operation::SetMaterialSpec`; handle `parts_list_add:<k>`). A material declaring none (`Fit::Undeclared`) groups
  by the real dimension, unflagged.
- **Its table ruled, not striped**: a line under each row but the last (the block's frame
  closes it) and between the columns, in the outlines' colour, numbers off the right border, the
  letters of « N° » centred, in the text's ink — on their colours in a cutting diagram's list
  only, where the colours are the diagram's (`grid`); right under its title, no margin above nor below; its header row a little taller
  than its rows, its titles centred but the name's. **Why:** rows of alternate grounds
  broke the reading (asked on 2026-12-01); OpenCutList's tables are ruled.
- **Its columns, its category's** (`Group::columns`, OpenCutList's per type): name, quantity,
  then a sheet's length and width (its thickness in the title), solid wood's length, width and
  thickness, a profile's length (its section in the title), a generic material's or none's three,
  a bought item none. When a part of the group is cut larger than it is, the cutting dimensions
  come before the parts', under titles of their own ([Allowances](#allowances)). At
  the name's right end, what the row is — mirrored (the info mark), bent
  ([Bent parts](#bent-parts)), in [layers](#layers) —, a
  short line, then which way its length runs, or the warning that its axes are to check
  ([Orientation](#orientation)), a pencil (`parts_list_row_edit:<component>`) that opens
  [the part's box](#a-parts-box), as a click on the row does, and last its check box
  ([Checked parts](#checked-parts)). No material column: the block says it. A block narrower than its columns
  scrolls sideways on its own; on a phone or under a finger the whole list does, as wide as its
  widest block, the summary included ([Touch screens](touch.md#lists)).
- **The summary first** (« Récapitulatif »), ruled as the blocks, each row its group's band
  (`row_band`, its block's colour) but the totals', its title row dark
  (`BlockLook::Strong`: the theme's dark, the title bar's, as OpenCutList's dark summary), its eye
  before its title (`parts_list_summary_hide`): hidden, its title alone (`BlockLook::StrongDimmed`),
  and left out of the printed list. A row per group: its type in an untitled column of its own,
  as wide as its icon (`kind_of`: its material's type's icon, the basket for the bought items, none
  without material; OpenCutList's « Type »), then « Matériau / Dimensions »: the material's
  swatch, the « Aucune » swatch without material, none for the bought items, the titles lined
  up, its
  title (as its block's, `group_title`: the dimension in bold; off standard, the dimension in the warning's colour, then the warning
  mark alone, its text in its tip) and at the cell's right end its mini-tools, OpenCutList's —
  an arrow to its block (« Aller au groupe »), a pencil opening its material's box
  (`parts_list_edit:<k>`, « Modifier la matière « … » », none for the bought items nor « Sans matériau »),
  its eye — close together (16 pt, 2 pt apart), the kit's `Look::Mini`: fainter than the faint
  text, the strong text's hovered, and the arrow too while its row is hovered (what a click on the
  row does) —, its count (« Qté »), its total in its column (« Surface »,
  « Volume », « Longueur », each shown when a group has one, its unit in its header: m², m³ at
  three decimals, m — ft², ft³, ft in inches or feet; a sheet's area, solid wood's volume at its
  rough thickness, a profile's length — all at the cutting dimensions, the parts and their
  allowances, as OpenCutList's cutting totals, under « Σ Débit »), its mass (« Masse (kg) ») and cost (« Coût (€) »,
  the document's symbol and decimals, [Properties](../model/properties.md#money)), each shown when a group has one: its stock's volume times its
  material's density and price at its standard (`share_of`, docs/decisions/0064); a last row
  « Total » sums the masses and the costs. A click on a row, but on a mini-tool, does as its
  arrow, the default: the list scrolls to its block, shown again first when it is hidden, and
  lights it a moment — the selection's outline and a faint fill, held 0.6 s then fading out in
  0.9 s (`light_up`) — so that the eye finds it. Wider than the list, it scrolls sideways on
  its own, as a block (under a finger, with the whole list).
- **Hidden** (the eye, in the summary or the block's title; the summary's own in its title): the block dimmed, its title alone,
  its row in the summary weak with a struck eye; per document, for the session
  (`PartsListState::hidden`). **Why:** OpenCutList's, a group set aside rather than folded; it
  will leave the group out of exports and prints.
- **Sorted** by the document's strategy ([Sorting](#sorting)); the headers sort nothing.
- **Kept** per document (`Doc::parts_list`: the strategy, the groups hidden, the groups for the history's revision —
  built again while a shape is not known yet).

### Orientation

A part's axes say which of its sizes is its length, its width and its thickness
([A part's axes](../model/data-model.md#a-parts-axes)). The list shows how it reads them, and
changes them (`cutlist::orientation`, `Row::{suspect, cross_grain, turns}`). Nothing is turned
without being asked.

- **The warning**, a triangle in the warning's colour (`suspect`): the thickness is larger than the
  width. It does not show when the material says that the part is right: a strip narrower than its
  sheet is thick, its thickness being one the sheet is sold in, or a profile whose section is a
  standard one, either way round.
- **Its menu**, a click on the triangle:
  - « Réorienter en 600 x 300 x 18 », one entry per reading proposed (`Turn`), named by the
    dimensions the row will have. The first goes by the sizes: the length along the longest side,
    the thickness along the one side as thick as the sheets sold, else along the smallest. The
    second keeps the length and swaps the two others. A part bent and laid flat has its
    thickness from its sheet, so only its length and its width swap;
  - « Réorienter dans la vue », the tool ([Reorient](../tools/reorient.md));
  - « Ignorer l'alerte d'orientation » (below);
  - « Réorienter les 3 pièces signalées », when the list shows several: each goes by its sizes, in
    one undo.
- **The double arrow**, on every other part whose length and width can swap (`length_toggle`): level when the
  length is along the longer side, upright when it is along the shorter one. A click swaps the two, and a
  second one puts them back. Its tip adds « Travers fil » when the material has a grain
  (`MaterialSpec::is_directed`), and a printed list then marks the row (`Mark::CrossGrain`). A square part has
  no arrow, nor has a profile along its bar: its length is the bar's.
- **The warning ignored** (`Part::axes_kept`, `Operation::SetAxesKept`): the part is thicker than it is wide
  on purpose. It has neither triangle nor arrow. The box's page « Axes » has the same option
  ([A part's box](#a-parts-box)). Turning the axes clears it, since the new ones are to be judged
  again; moving their origin does not. A SketchUp part whose axes OpenCutList locks comes with it
  ([SketchUp import](../io/skp-import.md#axes)).
- **A part turned from the list is followed** (`table/moved.rs`): the list is sorted again at once, its row is
  lit as a block the summary goes to (`light_up`), and the list scrolls to it when it is out of
  sight. A row that keeps its place is not lit.
- **A row hovered shows its length in the view**: the white arrow of « Réorienter » on each of its parts
  (`reorient::draw_lengths`). Hovering the row's mini-tools, or opening the triangle's menu, keeps the row
  hovered.

**Why:**

- *Sorted again at once*: the list is in the order to cut in. Holding the order until the pointer left
  the list was tried and dropped: nobody links leaving a list with a sort.
- *One click for the two ways, the rest in the tool*: length against width is the grain's question, asked
  part by part. A menu on every row was tried, and was heavier than the question.
- *An option, not a looser rule*: a part thicker than it is wide is nearly always misread, so only the
  user can say that one is not.

### Bent parts

A part bent from a sheet is listed as the sheet it is cut from: its thickness and its size laid flat.
An information mark (`bent`, a strip bent square) says so at the end of its name, on the screen and on
paper. Its tip also gives the box of the part as it stands. Decision record:
[0104](../decisions/0104-a-bent-part-is-listed-laid-flat.md).

- **Which parts**: those whose material is a sheet and whose shape is a bent one (`Mesh::bent`, from the
  same two skins as [the core](../render/look.md#bent-sheets)). Solid wood is cut out of its box and
  keeps it.
- **One sheet, and the middle of its thickness keeps its length.** `Bent { thickness, flat }` is read on
  the section across the bend. The points of the display mesh lie on the exact surfaces. They are joined
  by arcs through them and their normals, so flats and cylinders come out right to a thousandth of a
  millimeter. A free curve is close, not exact.
- **What is cut in it does not change its size**: a groove across the whole sheet splits a skin in two,
  and the other skin puts the pieces back in place.
- **Length, width and thickness follow the part's axes, and them alone** (`Flat::lie`,
  [0106](../decisions/0106-a-bent-part-lies-by-its-axes-alone.md)), so the grain keeps its direction and
  « Réorienter » changes them as it does a flat part's. The bend runs along one of the axes. The thickness is
  along the one of the two others that the sheet faces (blue first, then green, when it faces both alike).
  The length is along the bend when the bend is along red, and the developed size otherwise. When the bend is
  askew to the part's axes, the nearest axis decides: the size is right, but the grain is not.
- **Bent, but not laid flat** (`flat` is none): a cone, a tube closed on itself, a shell curved both
  ways. The row keeps the dimensions of the box, and the tip says so.
- **Everything the row feeds follows**: groups, totals, mass, cost and cutting diagrams. A diagram draws
  the bent part laid flat, with what is cut in it ([The parts' shapes](#the-parts-shapes)).
- **When it is known**: with the part's final display mesh, in the kernel's thread (`Display::bent`,
  kept by the solid, `Solid::known_bent`). Until then the row is `pending`: it shows the box, and the
  list is built again as displays arrive.

### Allowances

What is added to a part to cut it: its material's allowances, then its own (`Part::allowances`,
`Operation::SetAllowances`), as in OpenCutList
([0107](../decisions/0107-a-part-s-own-cutting-options.md)). The model stays as drawn.

- **Where they count** is the material's to say (`MaterialSpec::takes_allowance`): the three dimensions of
  solid wood, a sheet's length and width, a profile's length. Elsewhere a part's allowance is kept but has no
  effect. Solid wood's thickness allowances come before its rough thickness is chosen (`MaterialSpec::standard`).
- **`Row::cut`** holds what is added in all, `Row::own_cut` the part's share of it. The groups, the totals
  and the cutting diagrams read the cutting dimensions from `Row::cut_size`.
- **Two title rows** (`parts_table::spans`, as OpenCutList's) once a part of the group is cut larger: « Débit » over
  the cutting dimensions, « Capable » over the part's own, the short « Long. », « Larg. », « Épais. » under them.
- **In bold, only where it differs** from the part's own dimension (`Row::cut_larger`), in the list, on
  paper and on the diagrams. **Why** not in red, as OpenCutList: red is for errors here.
- **A mark** at the left of the cell tells an allowance of the part's own (`own_allowance`): a dashed square in a
  plain one, a full square inside when the material adds one too. Its tip gives both values. The column does not
  grow for it, unless the number would no longer fit.

### Layers

A part drawn whole and glued up from several pieces over one another in its thickness (`Part::layers`,
`Operation::SetLayers`, from 1 to `MAX_LAYERS`), for sheets and solid wood (`MaterialSpec::takes_layers`), as
OpenCutList's ([0107](../decisions/0107-a-part-s-own-cutting-options.md)).

- **A row gives one layer's dimensions**: the part's length and width, and its thickness divided by the number
  of layers. The part joins the group of that thickness. The allowances are each layer's.
- **The quantity counts the pieces to cut** (`Row::quantity`: the occurrences, `Row::placed`, times the
  layers), and so do the totals and the diagrams. A blue asterisk before it says that it is computed, and its
  tip gives the sum (« 2 pièces x 3 couches = 6 »).
- **A mark** (`layers`, two sheets over one another) at the end of the name, on the screen, on paper and on the
  diagrams (`parts_table::made_marks`, with the bent parts' mark).
- **A bent part's layers all have the outermost one's length** (`Bent::layer_size`): the length at the middle of
  the part, plus the angle it turns by (`Flat::turn`) times the distance from there to the middle of that
  layer. An S that turns back as much as it turned has layers of equal length.
- **On a diagram, only what runs through the part is drawn on its layers.** A layer of a bent part is a plain
  rectangle, unless the part turns by nothing. The warning mark tells what is left out, and the tip says that
  it is to be made once the layers are glued up. The copies of a row are dealt layer by layer
  (`Row::occurrence_of`): all the layers of a part light up the same occurrence.

## Sorting

[Decision 0081](../decisions/0081-parts-list-sort-strategy.md), OpenCutList's sort strategy:

- **Two strategies** (`cutlist::PartsSort`), each an ordered list of keys, each ascending or
  descending: the groups' (« Type de la matière », « Nom de la matière », « Largeur standard »,
  « Épaisseur standard ») and the parts' within each group (« Épaisseur », « Longueur »,
  « Largeur », « Quantité », « Nom »). The first key decides, the next ones between equals;
  equal on all, the model's order. By default OpenCutList's: the groups by type and name, the
  widest and thickest first; the parts the thickest, longest, widest and most numerous first,
  then by name. The parts without material, then the bought items, stay last.
- **Lengths compared as shown**, rounded to the document's last decimal (`arrange`): a part
  18.0004 thick is 18 thick, and the next key decides. Names compare as the navigator's
  ([Sorting](interface.md#sorting), `NameKey`): case and accents ignored, numbers as numbers.
- **The numbers follow it** ([Numbering](#numbering)), on the list, its print and the cutting
  diagrams, whose lists of parts are in that order too.
- **In the document** (`Document::parts_options`, a `cutlist::PartsOptions`: the strategies and
  the numbering), set by `Operation::SetPartsOptions`: undone as any change, each validation a step
  of its own ([decision 0097](../decisions/0097-parts-list-options-in-the-document.md)). A document
  without options follows the user's defaults (« Mes valeurs par défaut »).
- **Set in « Options »** (the gear at the list's title bar's right end, `parts_list:options`;
  `parts/dialogs/options.rs`), an action box of [Presets and action boxes](presets.md): its
  « Tri » tab, each strategy a section, its keys in a `sort_list` two thirds of the box's width,
  centred, each key a box dragged into its place, its direction's button at its right end; its
  « Numérotation » tab ([Numbering](#numbering)). « Valider » sets the document's options,
  « Préréglages » keep them (dictionary `parts_sort`).

## Numbering

A row's number (« N° ») is the mark a part is told by: on the list, its print, the cutting diagrams
and their exports. [Decision 0097](../decisions/0097-parts-list-options-in-the-document.md),
OpenCutList's two options (`cutlist::Numbering`, the « Numérotation » tab):

- **« Repères »** (`NumberStyle`): letters (A, B… Z, AA…), the default, or numbers from 1.
- **« Suite »** (`continuous`): by group, the default, each group starting again, so that parts of
  two groups may be marked alike; or continuous, one sequence through the groups in their order,
  the bought items last, no two rows alike.

`cutlist::arrange` sorts the groups and gives each row its place (`Row::number`) and what it is
written with (`Row::numbered`); `Row::number_text` writes it, everywhere. The colour on the
diagrams is the place's: continuous, two groups no longer share theirs. A part added or
resized may shift the numbers after it: none is held yet.

## The cut list and the diagrams' settings, in the model

The rows and their groups — their standards, totals, masses and costs — are computed by the
model (`skraft_model::cutlist`: `rows`, `groups`, in the order their first rows come), which
the list shows, sorted by its strategy ([Sorting](#sorting)), and from which the cutting diagrams are
built ([decision 0066](../decisions/0066-cutting-plans-in-the-parts-list.md)). A group's diagram
settings (`skraft_model::cutting::CuttingSettings`: spacing, margin, stages, first cuts, offcuts
to keep, the formats offered and their quantities, the offcuts on the shelf, and how the diagram is
drawn: its origin, its parts' shapes, its first cuts lit; by default a
spacing of 3.2, a margin of 10, three stages, every offcut kept) are kept per group in the document
(`Document::cutting`, `Operation::SetCutting`), its dimension matched at the document's precision
as the group's is (whichever of its parts gives it), and go with their material when it is deleted.
`cutting::instance` builds the solver's instance of a group: its rows at their cutting
dimensions in tenths of a millimetre, turned only when the material has no direction; the
material's formats (a sheet's) or lengths (a profile's) as the settings offer them, each at its
price per piece in hundredths of the currency (looked up at the group's standard and that
format or length), then the shelf's offcuts, free; `NoDiagram` for a group not cut from stock, one
without stock, or one whose sizes the kernel is still computing.

## A group's cutting diagram

A sheet's or a profile's block has « Calepinage… » at its title's right end (handle
`parts_list_diagram:<k>`), a mini button after the cutting diagram's
icon (`icons::CUTTING_DIAGRAM`: parts apart, the same whatever the problem type, the box's type
bar showing that); while some of the group's parts are checked, its icon `CUTTING_DIAGRAM_CHECKED`
(a check in place of its third panel, OpenCutList's icon changing): the diagram is then theirs
alone ([Checked parts](#checked-parts)). It opens **the diagram's box** first (`parts/dialogs/cutting.rs`, an action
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
  a line with no title, the type's own — the guillotine's « Niveaux » (2, 3, « Illimité »;
  `cutting:stages`), « Premières coupes » (« Indifférent », « Horizontales » or « Verticales » as the diagram
  draws them, the sheet's length across — OpenCutList's words, « across the width » having
  read both ways; `cutting:first_cuts`) and « Tri des niveaux » (« Par taille décroissante »,
  the default, or « Par densité décroissante »; `cutting:stage_order`: OpenCutList's, by
  PackingSolver's criteria, which the solver applies, docs/model/packing.md) —, and « Chutes
  gardées », per type: « Toutes »,
  « Au moins » a size (`cutting:keep_size`; a length for bars, `cutting:keep_length`),
  « Aucune » (`cutting:keep`). « Rectangle » has none of its own yet. Under
  « Affichage », how the diagram is drawn, which never computes it again: « Origine »
  (`cutting:origin`), the sheet's corner it is measured and drawn from (« En haut à gauche »,
  « En bas à gauche », « En haut à droite », « En bas à droite »; a bar's end, « À gauche » or
  « À droite »: `Origin`, OpenCutList's `origin_corner`), a sheet's « Formes des pièces »
  (`cutting:shapes`, [The parts' shapes](#the-parts-shapes)), and for the guillotine « Mise en
  évidence » (`cutting:highlight`): « Aucune », the cuts lit when hovered only, or « Premières
  coupes », the first stage's lit always (OpenCutList's `highlight_primary_cuts`). **Why** the
  origin in the group's settings and its presets, not the user's preferences: OpenCutList's, and
  a project may cut one material on one machine and another elsewhere; nesting, when it comes,
  will lay from that corner and take it into its instance.

The handles of the lists of sizes are `size_list`'s: `<id>:<row>:<cell>`, `<id>:<row>:clear`,
`<id>:grip:<row>` (its rows moved by their grips), `<id>:add`, `<id>:remove:<row>`,
`<id>:pick:<k>`, `<id>:action`.

Its fields are typed in the document's unit, exact; one shown that does not read is outlined in red,
its tab marked, and greys « Calepinage »; the line above the buttons says so.
**« Calepinage »** (`cutting.ok`, the same text as the block's button, without « … »: the diagram
comes next, not another box) sets the group's settings when they changed
(`Operation::SetCutting`) and its diagram slides in, or is computed again in place. Its
« Préréglages » keep everything but the stock (`PROJECT_KEYS`: the formats, the strips' bars, the shelf).

Its diagram **slides over the list** from the right in 0.2 s, as
OpenCutList's slides, **its title bar over the card's** (`kit::widgets::card_slide`, decision
0068: both drawn meanwhile, the card's frame and size kept): its title (« Calepinage · CP Bouleau
/ 18 »), then at the bar's right end the material's pencil (`parts_list_diagram:edit`, its box),
the export's icon (`parts_list_diagram:export`), whose menu offers « PDF » (`:pdf`,
[Printing](../io/printing.md#cutting-diagrams)), « DXF » and « SVG » (`:dxf`, `:svg`, greyed for bars:
[its sheets' files](../io/flat-export.md#a-diagrams-sheets)), the printer's (`:print`), each its box first,
« Calepinage… » (`parts_list_diagram:again`, after the cutting diagram's icon as the block's: its box again, on
the settings it was computed with) and « Fermer » (`parts_list_diagram:close`); closed, it slides out
to the right and the list is where it was; the 3D view stays beside it. The diagram (`diagram.rs`) draws the solver's solution for the
group's instance with its settings (the document's, else the user's defaults), its rows in their
group's order; **computed off the UI thread** (a thread on desktop, « Calcul du calepinage » and its
spinner meanwhile, in the middle of the face;
in the solvers' web worker on the web, [0071](../decisions/0071-cutting-diagrams-in-a-web-worker-of-their-own.md)), **cached** per document under the key of
its instance — the parts, the stock and its costs, the settings —, so a diagram opened again for
the same question is shown at once, and computed again when any of them changed. A stock too
small for every part still gives a diagram: the solvers place what it holds
([skraft-packing's 0006](https://github.com/skraft-app/skraft-packing/blob/main/docs/decisions/0006-short-stock-places-what-it-can.md)),
and the summary lists the rest.

**Thumbnails beside what is chosen** ([0072](../decisions/0072-cutting-diagram-thumbnails-and-one-bin-shown.md)):
a column of tiles on the left (`kit::widgets::tile_outline`, the chosen one's outline in the
accent), what is chosen large on the right, scrolled on its own (both ways under a finger, its parts'
block as wide as its columns); under 480 pt of width the tiles
go to a strip on top, the large one across the whole width. The arrows go from one to the next
while the pointer is over the diagram, nothing typed; the one chosen is kept per group while the
diagram is computed again (the summary when there are fewer). Sheets and bars alike:

- **the summary's tile first, chosen at first** (`parts_list_diagram_summary`): the efficiency
  (the parts' area or length over the stock's used) large, the sheets or bars used
  (« 3 panneaux »), « Récapitulatif » under it, in the error's colour when parts are not placed.
  Chosen, the large column holds three blocks, tables as the list's (`table::text_table`, no
  category's band, 4 pt from the column's edges): « Stock », each format and offcut the solver
  could use, in its order — « Disponibles », « Utilisés », « Restants » (« — »: as many as
  needed), the unused ones faint (`parts_list_diagram_stock`); « Résultat », the efficiency, the
  offcuts kept (count, area or length), the cuts (count, length), the cost when every stock used
  has a price (`parts_list_diagram_figures`); « Pièces non placées », when there are some, each
  row's pieces the solvers left out (`skraft_packing::unplaced`) with their « Raison »: « Plus
  grande que tous les formats », or « Stock épuisé » (`parts_list_diagram_unplaced`);
- **then a tile per layout** (`parts_list_diagram_bin:<i>`), identical sheets or bars once, their
  « ×n » on its corner (`kit::widgets::count_badge`), **in the solver's order** (the shelf's
  offcuts first, then the formats as the « Matériau » tab lists them, each the fullest first;
  the stock's rows in the same order): its pieces in their colours, its number and efficiency
  under it, its name in its tip;
- **all at one scale**, the thumbnails' and the large one's: the longest stock across the room,
  the widest (a sheet higher than long too) at most as high as the room (a thumbnail 120 pt);
  a narrower one centred. Their proportions hold from one to the next;
- **a sheet or bar chosen, drawn large** (`parts_list_diagram_shown`), its size outside it on the
  origin's sides as OpenCutList's bins (the length along the edge across, the width turned a
  quarter down the other; a bar's length over it, its pieces' under it), the same room kept on
  both sides; under it, across the column, its name and count at the left, its efficiency at the
  right, one under the other when both do not fit; then « Pièces » (`parts_list_diagram_pieces`),
  the list's table for the parts laid on it, their quantity on one of them, sorted as the list,
  its handles `parts_list_diagram_row:<component>`…: a row hovered lights its pieces on the
  drawing and marks them in the view, on every identical one; clicked, the part's box.

Each sheet or bar is drawn (`diagram/draw.rs`, as OpenCutList's `cutlist_packing_worker.rb`
draws them) **mirrored to its origin** (`Frame`: the solver lays from its own corner), the origin
a small cross on its corner, what the margins leave dashed (OpenCutList's `bin-trimming`; a
bar's two ends). On it:

- **the parts in their number's colour** (`skraft_theme::part_colors`, [Look](../render/look.md#part-colours)):
  a soft fill, a deeper outline; their number in the middle, sized to the room; their **cutting
  dimensions as OpenCutList places them**, along the edges on the origin's side, at their far
  ends — from the top left, the length at the top right, the width turned a quarter at the
  bottom left —, placed by their figures' ink so as to stand as far from both edges of their
  corner (`dim_spots`), sized to the room, dropped when they do not fit or touch the number, in
  bold when an [allowance](#allowances) makes them differ from the part's; a turned part marked
  « ↻ » in its origin's corner. A bar's lengths are written under it. The kept offcuts are
  hatched lightly, their sizes over them as a part's, in the faint ink;
- **the saw's cuts** (a guillotine's or a bar's; none laid freely), at their kerf, one point at
  least, easy to hover (seven points across): the tree's cuts (`Cut::cuts`) and **the trims on
  the origin's two sides**, the first in the way of the diagram's first cuts (the tree's, else the
  setting's), across the whole sheet, the second along what the first left; a cut reaching the
  far margin runs on to the sheet's edge. Hovered, a cut lights — grey a trim, rose a first cut,
  the accent the others — and its tip says what it is (« Coupe de rive », « Première coupe »,
  « Coupe · étage n », a bar's « Coupe »), where it is from the origin, its length and the kerf.
  The summary counts the cuts as drawn. **Why** no trim on the far sides: what lies there is an
  offcut, its margin with it (`skraft-packing` joins the far margin to the offcuts that touch
  it); a cut is never made there;
- a part hovered lights — **outlined in the accent, its fill kept** (`draw::lit`), inwards on its
  cutting rectangle whatever its shape, a thin line of the ground's colour within, but on a small
  part. **Why** not a fill: it would read as another number's colour, and hide the part's own —
  and **marks its own occurrence in the view** (on each identical sheet drawn once): the copies
  of an item are alike to the solver, so they are dealt in the diagram's order, sheet by sheet,
  the n-th piece of a row its n-th occurrence (`copies`, OpenCutList's `position_in_batch`);
  clicked, its box opens.

### The parts' shapes

A sheet's parts are drawn by **their own shape seen flat, in the rectangle they are cut in**
(`PartShapes`, OpenCutList's « Formes des pièces »): « Face » (the default) from the top of their
thickness, « Contre-face » from under it, « Rectangle » the rectangle alone. For the guillotine
as for « Rectangle »; bars keep their rectangles. The setting changes the drawing only: the
solvers lay rectangles whatever it is.

- **The shape** is the kernel's [projection](../model/projection.md), without the machining
  bodies: its outline and holes, filled in the part's colour, and the traces of the machinings that
  do not run through, darker; a thumbnail leaves these out. A bent sheet is
  [laid flat](../model/projection.md#bent-sheets) first (`cutlist::cut_flat`). The rectangle stays around it, faint,
  the shape in its middle: what shows between is waste, the allowances included.
- **Nothing is left out silently** ([0105](../decisions/0105-a-diagram-draws-all-of-a-part.md)). What a
  tool going straight down does not clear to one depth
  ([`Projection::shaped`](../model/projection.md#what-is-not-cut-straight-down)) is hatched, with a dashed
  border: slopes, rounds, grooves and bores in the edges, and in a bent part what is to be made or trimmed
  after bending. A stretch of the outline whose walls lean is dashed too. The part's tip says what the
  hatches mean and how deep they go (`Ctx::notes`), and that the part is also machined from its other side.
- **A warning mark** (`draw::marks`), in the corner opposite the origin's, tells that something is not
  drawn: a face could not be read, or the whole shape, and the rectangle stands in for it. It also tells what
  is to be made on a part in [layers](#layers) once they are glued up.
- **How a part is made**, bent or in layers, is marked as in the list in that same corner, beside the warning
  mark (`draw::marks`), in color on the screen and in ink on paper. Its tip says what the list's does.
- **Its hand is kept**: turned with the part, it is mirrored for a part's other hand alone
  (`Row::mirrored`), never to the diagram's origin (`draw::laid`). « Contre-face » turns the part over
  in its width, its length kept along X, as the flat export's tools do (`along_part`).
- **Seen in the background** (`editor/flat_parts.rs`): the diagram shown asks for the parts it
  lacks (`Action::SeeFlat`, `Editor::see_flat`), a few at a time and none while an operation or a
  preview is computed; each is kept by its shape and side (both sides
  are asked for, the one shown first), as points and triangles, while the
  document has that shape.
- **The rectangle is drawn** until the shape has come, when it cannot be made, or when it is
  more than half a millimetre off the part's dimensions: something of it was missed. A PDF
  waits for the shapes as for the solution.

**Laid freely** (« Rectangle »), a diagram has no cut tree: neither offcuts kept nor cuts in its
summary, none hatched. **Why**: its solver's solution is each sheet's placements only, the toolpaths
being the CAM's; its offcuts come with `skraft-packing`'s decision 0003, step 2.

**A part's number** ([Numbering](#numbering)) is the same on the diagram and in the first column, « N° », of
the list's block and of the diagram's own list, where it is drawn on its colour (`diagram::part_colors`).



## Selection

One way, OpenCutList's (decision 0069): **the 3D view's selection filters the list**, the list
selects nothing in the view; it checks parts of its own ([Checked parts](#checked-parts)).

- **Selected, the selection's parts only**: each row its occurrences selected — picked at any
  depth, itself or a module above it (a level of the tree drop-up), or under an occurrence
  selected in the context edited (`selected_path`, `leads_to`) —, its quantity theirs, the groups,
  totals and diagrams theirs; a line says so above the summary (« Pièces de la sélection
  seulement »). A selection holding no part (a guide): the whole model. Built again when the
  selection changes (`selection_key`). Each part keeps its whole model's number (decision 0082).
- **A row clicked opens [the part's box](#a-parts-box)**, as its pencil, the pencil lit while
  the row is hovered; **a row hovered marks its occurrences in the view**, as a navigator's row
  (`Editor::set_parts_hover`, `Action::HoverParts`).

## Checked parts

[Decision 0083](../decisions/0083-parts-list-checked-parts.md), OpenCutList's selection of parts
(`selectionPartIds`): **parts checked in the list**, apart from the 3D selection
(`PartsListState::checked`, `Checked`).

- **A check box per row**, its last mini-tool, after the pencil (`parts_list_row_check:<component>`,
  `:mirrored` after it), lit when checked (`Look::Mini { hot }`; icons `CHECK_BOX`,
  `CHECK_BOX_CHECKED`); a click checks or unchecks its row, a double click the whole group. **The
  group's**, at the right end of the « Nom » header (`parts_list_check:<k>`): empty, checked when
  all are, a dash when some are (`CHECK_BOX_MIXED`); clicked, it checks every row, or unchecks
  them when some are.
- **One group at a time**: a row checked in another group unchecks the first's.
- **The group's cutting diagram lays out the parts checked alone** (`PartsListState::shown_group`):
  « Calepinage… » its checked icon and its tip saying so; its box a `notice` atop every tab
  (`ActionBox::scope`, OpenCutList's info alert: « Ce calepinage se limite aux 2 pièces
  cochées. »); the diagram's title, on screen and printed, how many (« Calepinage · CP / 18 ·
  2 pièces cochées »). The list being under the diagram, the parts checked cannot change while
  it shows. Every box acting on the parts checked says so with the same notice.
- **A row checked**: the selection's fill (egui's selected row, its text in the selection's
  colour); **hovered with others checked**, every row checked lit with it and all their
  occurrences marked in the view; **clicked, or its pencil, with others checked**, one box for
  all their parts ([A part's box](#a-parts-box), `Action::EditComponents`), the pencil's tip
  saying how many (« Modifier les 2 pièces cochées »).
- **For the session**, per document, never in the file. **Another selection or search unchecks
  every part**, as OpenCutList's « Générer »; a part leaving its group (its material changed,
  gone) is dropped from the parts checked.
- No shortcut: checking is the mouse's.

## Laying out

« Mettre en plan… », the drawing's icon in the list's title bar (`parts_list:lay_out`), makes a sheet
of the list's parts and opens it in the « Mise en plan » workspace
([decision 0099](../decisions/0099-drawing-the-parts-of-a-view-on-its-sheet.md), OpenCutList's « Layout »).
A group's own button, after « Calepinage… » (`parts_list_lay_out:<k>`), does it for the group.

- **An action box** (`parts/dialogs/lay_out.rs`) asks for the parts, what is drawn of them, and the
  sheet. The parts offered are the whole model, those the list shows when a selection, a search or a hidden
  group leaves some out, and those checked. The last of these that applies is chosen at first.
- **From a group** (`PartsListState::group_scope`), the parts laid out are the first of these that applies: its parts checked; those
  the list shows, when a selection or a search leaves some out; the whole group. The first two are a fixed
  list, and a notice says so, as in the cutting diagram's box. The whole group is a rule
  (`Subject::Groups`), which follows the model.
- **It opens on the last settings used**, kept in the preferences, with the « Préréglages » menu
  ([Presets](presets.md), dictionary `lay_out`). They include the paper but not what belongs to the document: the
  parts, the title and the presentation. What the sheets show is kept **twice**, for several parts and for
  one part's sheet, because what suits one does not suit the other. The app's values:

  | | Several parts | One part, or one sheet per part |
  |---|---|---|
  | « Vues » | isometric | three views and isometric |
  | « Cotes » (with three views: none, overall, or overall and machinings) | overall | overall |
  | « Repères » | on each occurrence | none |
  | « Nomenclature » | one table | one table |

- **The sheet**: its « Titre » (the document's or the part's name; empty, no title), its presentation (the
  one shown, or a new one), its paper and orientation (the last ones used, else those of the presentation's last sheet).
- **« Une par pièce »** makes a sheet for each part made, in the list's order, titled with its name.
  Components bought get none.

**The sheets** (`sheet::lay_out`, `Operation::AddDrawnSheets`, one step to undo;
[decision 0101](../decisions/0101-drawing-sheets-laid-out-ready-to-use.md)) are arranged by one rule:

- 10 mm are left clear at the edges, and the title is centered at the top: a text holding `{sheet}`, so
  it follows the sheet's name.
- **The view and the table** go side by side, the table in the top right corner, or one above the other,
  the table at the bottom: whichever gives the larger view (`arrange`). One part's row is always at the
  bottom, at the same place on every sheet.
- **Three views** (`Block`): the first one, one projected to its right, one projected below it (above it in
  third-angle projection), and the isometric one in the corner left. They have the largest standard scale
  that fits; the isometric one may be smaller, down to 0.4 of it. A part is seen **from above** in its own
  axes, its length across the sheet; an assembly from the front.
- **The overall dimensions** ([Drawing](drawing.md#overall-dimensions)): length and width on the first
  view, thickness on the one at its right, outside the views, on the side where no view is projected. An
  isometric view has none.
- **The machinings' dimensions** ([Drawing](drawing.md#machining-dimensions)), on a sheet of one part: closer
  to the view than the overall ones, on the same sides, and the notes on the opposite side. The scale leaves room for them.
- **The marks** go on the isometric view when there is one, because every part shows there.

The box is the parts list's and the sheet the drawing's: `workspaces/common/lay_out.rs` holds what one asks
of the other.

## Filtering

[Decision 0082](../decisions/0082-parts-list-filter.md): **a search over the list**, the kit's
`search::field` above it, not scrolled (handle `parts_list:search`; Escape or its ✕ clears it).

- **What it keeps** (`Filter::keeps`, `search::Matcher::words`): the parts whose name or
  material's name holds each word typed, case and accents ignored (« chene mont »: the oak
  uprights); a group none of whose parts is left goes. Not by letter: one alone would find
  every name holding it.
- **It drives everything, as the selection does**: the summary, the totals, the print and the
  cutting diagrams see the parts left; with a selection, both apply. A line says so above the
  summary (« Pièces de la recherche seulement »); nothing left, « Aucune pièce ne correspond à
  la recherche ».
- **The numbers are the whole model's** (`keep_numbers`): the groups built and numbered over
  every part first, the parts left then given theirs: a part keeps its number whatever the
  selection or the search leaves, on the list and its diagrams.
- **For the session**, per document (`PartsListState::filter`), never in the file. A
  structure (`Filter`): the text now, edges, badges and attributes with their features.
## A part's box

A part's or a module's box ([decision 0069](../decisions/0069-resource-editors-in-modal-boxes.md),
`workspaces/common/dialogs/component.rs`), OpenCutList's « Propriétés de la pièce »: « Pièce ·
Étagère » or « Module · Caisson ». Opened from the parts list's rows and diagrams, the entity
info's « Modifier… » (`info:component_edit`) and the library (a double click, its menu's
« Modifier »), on a component of the document but the model.

- **Its view** on top: the draft's look of it, drawn off screen as the library's thumbnails
  (`Thumbnails::preview`, its own picture and texture, drawn again when what it shows or how
  changes, freed once the box is closed), on the box's ground, unframed. Its scale is the one
  framing it from the view chosen (the box opening: iso), kept while it turns; turned, moved
  and zoomed as the 3D view, by the navigation preferences ([Navigation
  styles](navigation-styles.md): the style's buttons and modifiers, the trackpad's scroll, the
  wheel, a pinch, their speeds and directions), the left button turning it and Shift moving it
  (no tool here). Down its left side, centred, « Vue isométrique », « Vue de dessus », « Vue de
  face », « Vue de droite », then « Tout voir » (or a double click): framed again from where it
  looks, its move and zoom undone.
- **« Générales »**: its name (none empty, none another component's), a part's material
  (`material_choice`: « Aucune », a line, each material its type's icon and its swatch, as
  OpenCutList's list; no « Créer… ») and finish, its source,
  its description and URL (optional, `Operation::SetComponentNotes`). A page « Propriétés » when it has some.
- **« Axes »**, check boxes: « Symétrique » (`Operation::SetSymmetric`: its mirrored occurrences
  counted with the others, [Rows](#rows)) and, for a part, « Ignorer l'alerte d'orientation »
  (`Operation::SetAxesKept`, [Orientation](#orientation)).
- **« Options de débit »**, for a part made from a material that takes some: « Nombre de couches »
  ([Layers](#layers)), then its [allowances](#allowances). Each is a sum (`Form::sum`): the material's, greyed,
  its pencil opening the material's box over this one, then the part's. The two columns have the icons of the
  list's marks as titles. A dimension that takes no allowance has no row, and a part that takes none at all has
  no such page. Once the material is validated, the changes made here are done again on the new document
  (`Dialog::rebase`).
- **It opens on the page last chosen** (`App::component_page`, until the app closes), as OpenCutList's; on
  « Générales » when the component has no such page.
- **Edited on a draft** as the material's box: « Valider » applies what was done in one step
  (`Operation::Batch`), « Annuler », Esc, nothing.
- **Several parts at once** (`Dialog::edit_many`, the parts checked: [Checked parts](#checked-parts)):
  « Propriétés · 2 pièces », the `notice` atop (« Ces modifications s'appliquent aux 2 pièces
  cochées. »); no view, no name, no « Propriétés » page (each component's own); the material and
  finish when all are parts. A value they share is shown, else « Plusieurs valeurs »: in the
  lists' fields (`material_choice_mixed`, `Form::list_mixed`), as the empty description's or
  URL's placeholder, the check boxes of « Axes » ticked half (egui's mixed mark; clicked, all, or
  none once all are; the warning's only when all are parts). A value picked or typed is set on each; a description or URL left as it opened keeps
  each one's own (an empty field cannot clear them all). Two changes in a row are one only on
  the same component.

## The stage

At first no side panel is shown: the table over half the area, the view over the other half
(the panels come back from the View menu or the preferences, in their places). The table is a
card titled « Liste des pièces », its title bar the side panels' (`title_bar`;
no chevron: it is neither folded nor moved; at its right end the export's and the printer's
icons, `parts_list:pdf` and `:print`, [Printing](../io/printing.md#the-parts-list)), from the
left column (or the area's edge) to the 3D view; the view goes on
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

The fixed group: Select. One tab, « Liste »: the Reshape group with « Réorienter » alone (a part's
axes give its length, width and thickness in the table, its warning's menu starting it: [Orientation](#orientation)),
then the View group (zoom extents pinned, the standard views in its menu).

## Driving

Handles ([Control protocol](../control-protocol.md)): `parts_list` (the card),
`parts_list_header:<column>` (`name`, `material`, `length`, `width`, `thickness`, `quantity`),
`parts_list_row:<component>` (`:mirrored` after it: its mirrored occurrences' row),
`parts_list_row_check:<component>` and `parts_list_check:<k>` (the check boxes),
`parts_list_row_axes:<component>` (the double arrow or the triangle) and its menu's
`parts_list_axes_turn:<k>`, `parts_list_axes_tool`, `parts_list_axes_keep`,
`parts_list_axes_all`, `stage_split`.
