---
status: built
code: [apps/skraft/src/workspaces/common/dialogs/material.rs, apps/skraft/src/workspaces/common/cards/material.rs, apps/skraft/src/workspaces/common/cards/catalog.rs, apps/skraft/src/workspaces/common/cards/library.rs, apps/skraft/src/workspaces/drawing/cards/library.rs, apps/skraft/src/workspaces/common/cards/materials.rs, apps/skraft/src/workspaces/common/cards.rs, apps/skraft/src/workspaces/common/cards/, crates/tools/src/editor/library.rs, crates/model/src/document/, crates/model/src/ops/]
---

# Catalog cards

The cards listing a document's definitions, the library (the components, or on a sheet the
compositions) and « Matières », share one presentation (`catalog::show`); each says what its items are through a `Shelf`: name,
colours, picture, interaction, section headers.
**Why:** the first two had grown as copies of each other, and materials needed the same.

## What they share

- **Grid or list**, toggled at the right of the search row, a preference per card
  (`components_list`, `compositions_list`, `materials_list`). Only the rows in view are laid out,
  only the tiles in view drawn.
- **Two sections**, in use then unused, in natural order of names; the second, hidden when
  empty, has the « Purger » button.
- **Renamed in place**: a double-click (a material's opens its box instead), F2 on the item
  chosen, or its menu.

## The materials card

- **Three tabs**, the library's: « Matériaux », « Revêtements », « Finitions » (no counts:
  three would not fit the card's width), each with its own « + », which opens the box of a new
  item of its family ([The material box](#the-material-box)),
  « Aucune », search results and unused items
  ([Palette and materials](../render/look.md#palette-and-materials)).
- **« Aucune »** comes first, but under a search: it takes off what its tab's family lays (a
  part's material, a face's covering, a finish).
- **A click chooses** a material (`Editor::choose_material`): the paint tool's material, **the
  active tool unchanged** and the selection kept, so a selection can still be painted. Its
  entity info shows until the selection changes, something else is chosen, or a click in the
  view with another tool than Paint. **Why:** reading or editing a material must not start a
  tool.
- **The brush** over the picture of the item hovered or current starts the paint tool with it;
  so does its menu, which also opens its box (« Modifier »), renames, exports and deletes it.
  A double-click opens its box. The key B paints with the material chosen.
- **The entity info shows its first rows** (how many parts show it is the item's tip in the
  card, not repeated there), the others being its box's
  ([decision 0069](../decisions/0069-resource-editors-in-modal-boxes.md)): its family shown
  (« Type »), its name, its « Catégorie », a material's or a covering's « Aspect » (its colour
  and its texture side by side, [Textures](../render/look.md#textures)), a coat's « Couleur »,
  then « Modifier… », which opens its box (handle `info:material_edit`). A sequence's tile shows
  its coats as bands, the bottom one below.
- **Deleting a coat that sequences lay** asks first, saying how many: it leaves them.
- **The count** `×n` is how many placed parts of the model hold it, in any of their layers,
  each placement once (`Document::material_counts`).
- **Unused** means nothing refers to it. A material only on unused components stays in
  « Utilisées » with ×0, so that `Operation::PurgeMaterials` never takes paint from a component
  that may be placed again.

## The material box

An item of the catalog is edited in a modal box of its own, « Matériau · Chêne », opened from
anywhere by `Action::EditMaterial`: a double-click on it in the card, its menu's « Modifier »,
the entity info's « Modifier… », the cutting box's « Ajouter une taille », the pencil of a
group of the [parts list](parts-list.md) and of its cutting diagram's title bar; a new one by
`Action::NewMaterial`, the card's « + » (`workspaces/common/dialogs/material.rs`,
[decision 0069](../decisions/0069-resource-editors-in-modal-boxes.md)).

- **A draft, one step**: the box edits a copy of the document (its components shared), each
  field's operation applied to it as typed, a run on the same values of the item kept as one
  (`Dialog::apply`, on the `DraftOps` a component's box shares, `dialogs/draft.rs`). « Valider »
  applies them all to the document in one `Operation::Batch`, one undo; « Annuler », Esc,
  nothing. The look shows in the box, not in the view, until validated. A texture picked while
  it is open goes to the draft (`texture_read`). **Why:** a dozen steps in the history for one
  edit, and nothing to give up, when each field applied at once.
- **A new item is made in it**: « + » opens it on a draft that starts by its `AddMaterial` (its
  family's first type, the next free name, a wood's colour, `NEW_COLOR`), its id the one the
  document will give; « Créer » makes it, « Annuler » nothing. **Why:** a material made with a
  colour of its own, to be changed at once, was a step for nothing.
- **Two pages**, OpenCutList's « Générales » and « Texture », as tabs ending the title's band
  (`ModalParts::tabs`, handles `material_box:page:general`, `:look`); a sequence has the first
  only.
- **« Générales »**: on the body's ground (`ModalParts::intro`), « Nom » (focused, all of it
  selected, as the box opens), « Description » (lines, `live_area`) and « URL » (`live_link`, its
  « ↗ » opening it), both optional (`Operation::SetMaterialNotes`), « Catégorie » (what is under
  depends on it: a new one takes the user's defaults for it, `Action::SetMaterialKind`,
  `Preferences::material_defaults`), a sequence's « Couches » (« Ajouter une couche », then its
  coats as they lie, the top one first, each moved up or down or taken out). Then its type's
  values in tabs from the left on no ground (`ModalParts::tabs_with`, `TabsGround::Clear`), the
  « Préréglages » menu at their row's end ([Presets and action boxes](presets.md): the
  dictionary `material.<kind>`, `Action::MaterialPreset`, handle `material_box:presets`), shown
  for the types with standards; a category changed shows its first tab:
  - « Formats »: « Sens du fil » (« Aucun », « Suit la longueur »), a veneer's or an edge's
    one « Épaisseur », its standards as `size_list`s of one or two dimensions, no quantity, no
    grip (the model keeps them sorted: `TypeSpec::normalized`) — « Épaisseurs », « Épaisseurs
    brutes », « Formats » length x width, « Sections » width x thickness, « Longueurs »,
    « Largeurs » —, each with its « ? » ([decision 0064](../decisions/0064-material-standards-and-parts-list-groups.md));
  - « Attributs », a form of 6 label columns (`form_columns`): « Masse volumique » and « Prix »,
    each a `std_attributes`, OpenCutList's editor of standard attributes — the default first,
    then a row per value at a standard, its key chosen across the labels' column (a thickness, a
    section, a width, a format, or one with a format or a length: « 18 mm | 2500 mm x 1250 mm »,
    grouped by first part; each key once), its unit in a pill (`per_offered`: per piece or per
    length only where the key tells the stock to the piece, the metric ones first, the piece
    with them, a line, the imperial ones last; a density's mass in its unit's system, never
    mixed), its rows moved by their grips; no « + » without any standard. A new price per its
    type's measure (a sheet's area, solid wood's volume, a bar's length, a generic item the
    piece);
  - « Options de débit »: the « Surcote » of each of its dimensions, each with its « ? »;
  - « Propriétés »: its [properties](../model/properties.md), when some apply.
- **« Apparence »**: its « Couleur » across the fields — its image's mean, locked, under a
  texture —, but for a finish its « Texture » (its image, clicked for another, its badges turning
  it a quarter or taking it off; a dashed frame offering one), its « Taille réelle » under it; a
  coat's « Mode » (« Couvrant », « Teintant ») and « Intensité » (%).
- **What cannot be read**, a format without its width included, is outlined in red, its tab and
  its page marked, said above the foot, « Valider » greyed; it is never applied to the draft. An
  empty row is left out.
- Handles: `material_box:<field>` (`name`, `description`, `url`, `kind`, `directed`,
  `thickness`, `allowance_length`…), `material_box:<list>:…` (the lists' and the values' own,
  `docs/ui/interface.md#forms`), `material_box:tab:<formats|attributes|cutting|properties>`,
  `material_box.ok`, `material_box.cancel`.

