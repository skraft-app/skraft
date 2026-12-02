# A material and a part are edited in a box of their own, opened from anywhere

- Status: proposed (2026-12-02; steps 1 and 2 built)
- Design: [Materials catalog](../ui/catalog.md), [Components library](../ui/components-library.md),
  [Interface](../ui/interface.md#modal-boxes)

## Context

The entity info edits whatever is chosen or selected: a part, an occurrence, a body, a material,
a component of the library. Sharing one card is worth keeping: one place, whatever the entity.
But a material grew there to a dozen rows and more (decisions
[0057](0057-materials-on-the-definition-typed-sources.md),
[0064](0064-material-standards-and-parts-list-groups.md),
[0067](0067-presets-and-action-boxes.md)): its type, its standards as `;`-separated lists, its
allowances, its direction, its presets, its prices and densities at each standard, its look.
In a column of 270 pt the lists are cut, the rows of prices squeezed; the card stands at a
fixed place, often far from what was clicked; and a material is edited from the « Matières »
card only, while the parts list and a cutting plan are where its standards are missed.

A new material made by « + » took a colour of its own and a generated name, to be changed at
once in the entity info.

## Decision

- **Two jobs, two places.** The entity info reads and adjusts what is designated, briefly: a
  material's type, name, category and look (a coat its colour), then « Modifier… ». Its full
  editing — description and URL, standards, allowances, direction, presets, prices, densities,
  properties, a texture's size, a coat's blend and intensity, a sequence's coats — is a **modal
  box of its own**, as OpenCutList's « Modifier la matière »: two pages, « Générales » (name,
  description, URL, category, then its type's values in tabs, « Formats », « Attributs »,
  « Options de débit », « Propriétés », the presets at their row's end) and « Apparence » (its
  colour and texture at ease).
- **Opened from anywhere** by one entry, on a material of the document: the « Matières » card
  (a double click on an item, its menu's « Modifier »), the entity info's « Modifier… », the
  cutting box's « Ajouter une taille », the parts list's group and a cutting plan's title bar
  (step 2).
- **« Valider » or « Annuler »**: the box edits a draft — a copy of the document, cheap, its
  components shared —, the operations its fields make applied to the draft as they come and
  kept; « Valider » applies them all to the document in one step (`Operation::Batch`), one
  undo; « Annuler », Esc, nothing. The look shows in the box, not in the view, until
  validated.
- **A new item is made in the box**: « + » opens it empty, its family's first type, the next
  free name, its colour to choose or a texture to give before it exists; « Annuler » makes
  nothing. Its draft starts by the `AddMaterial` of the item, whose id is the one the document
  will give, the draft being a copy of it.
- **A part's box, next** (step 3): its name, its material and finish picked in a list with
  their swatches, as OpenCutList's selector, its source, and later what OpenCutList set per
  part (grain, edges, labels…).
- **Built on the kit, as OpenCutList's widgets**: every field in one frame with its tools
  (`TextInput`, `abstract-textinput`: the « × » in every field, a grip, a unit's pill, a link's
  « ↗ »), the lists of rows in one mould (`list_frame`: their « − », « + », « ? » and grips),
  the values at standards as OpenCutList's editor (`std_attributes`), the tabs a `TabStrip` of
  the kit.

## Steps

1. The material box, editing and new, the entity info cut to its first rows and « Modifier… »;
   the « Matières » card, the entity info and the cutting box open it. Built: a material's
   description and URL added (optional, `SetMaterialNotes`).
2. The parts list's groups and a cutting plan's title bar open it. Built: a pencil, as
   OpenCutList's mini-tool, in the summary's rows, the blocks' titles and the plan's title bar
   (`kit::icons::EDIT`).
3. The part's box, from the library, the entity info and the parts list's rows.

## Alternatives

- **A card's face sliding over the « Matières » card** ([0068](0068-card-faces-slide.md)):
  close to what was clicked, but as narrow as its column, and out of reach from the parts list
  and a cutting plan: the plan already slides over the list, a third face would be needed.
  Kept for browsing a material later (its parts, where it is used), not to edit it.
- **A popover beside the item clicked**: next to what was clicked, but its anchor to do again
  from every place that opens it, and a sheet on a phone anyway.
- **Each field applied at once, as the entity info did**: the look seen in the view while it
  changes, but a dozen steps in the history for one edit, and nothing to give up; a new item
  would exist before it is named.

## Consequences

- The entity info's material rows are split: the first ones stay there, the others move to
  the box, drawn there on the kit's form against the draft (`workspaces/common/dialogs/material.rs`).
- A double-click on a material opens its box; it is renamed by F2 or its menu.
- The kit grew for it, for every box: `TextInput`, `list_frame` (grips, `move_row`),
  `std_attributes`, `live_area`, `live_link`, `form_columns` (forms are 4 / 7 / 1 columns),
  `FormField::help`, `ChoiceList::rich`, `TabStrip` moved from the ribbon into the kit
  (`TabsAlign`, `TabsGround`, its height, its tools), `ModalParts::intro` and `tabs_with`.
- A texture picked while the box is open goes to the draft of the item it was picked for.
- The materials made by « + » no longer take colours in turn: the box's starts as a wood's
  (`NEW_COLOR`), changed there.
