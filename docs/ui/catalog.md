---
status: built
code: [apps/skraft/src/workspaces/common/cards/catalog.rs, apps/skraft/src/workspaces/common/cards/library.rs, apps/skraft/src/workspaces/drawing/cards/library.rs, apps/skraft/src/workspaces/common/cards/materials.rs, apps/skraft/src/workspaces/common/cards.rs, apps/skraft/src/workspaces/common/cards/, crates/tools/src/editor/library.rs, crates/model/src/document/, crates/model/src/ops/]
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
- **Renamed in place**: a double-click, F2 on the item chosen, or its menu.

## The materials card

- **Three tabs**, the library's: « Matériaux », « Revêtements », « Finitions » (no counts:
  three would not fit the card's width), each with its own « + » (an item of its family, its first type),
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
  so does its menu, which also renames, exports and deletes it. The key B paints with the
  material chosen.
- **The entity info edits it** (how many parts show it is the item's tip in the card, not
  repeated there): its family shown (« Type »), its name, a material's or a covering's
  « Catégorie » among its family's (« Générique », « Bois massif », « Panneau », « Profilé »;
  « Générique », « Placage », « Chant »; « Couche », « Séquence »), a new one taking the user's
  defaults for it (`Action::SetMaterialKind`: `Preferences::material_defaults`, the « Mes valeurs
  par défaut » of its type's presets laid over OpenCutList's workshop values in the document's
  system), then its type's values
  ([decision 0064](../decisions/0064-material-standards-and-parts-list-groups.md)): standards
  as `;`-separated lengths or pairs (« Épaisseurs », « Épaisseurs brutes », « Formats »
  length x width, « Sections » width x thickness, « Longueurs », « Largeurs »), an edge's or a
  veneer's « Épaisseur », the « Surcote » of each of its dimensions, « Sens »; « Valeurs par
  défaut »: its type's « Préréglages » menu ([Presets and action boxes](presets.md), the
  dictionary `material.<kind>`: `prefs::material_dictionary`; handle `info:material:presets`,
  `Action::MaterialPreset`) — its values saved into « Mes valeurs par défaut », a new material's
  of that type, or into a named set (« CP du fournisseur A »), restored from either or from
  OpenCutList's (« Valeurs d'origine »), the type's values replaced (`SetMaterialSpec`); a
  material's or a covering's « Prix » and « Masse volumique », each as OpenCutList's editor of
  standard attributes (`rated_rows`): a row « Par défaut », then a row per value given at a
  standard — its key chosen in a list (a thickness, a section, a width, a format, or one with a
  format or a length: « 18 / 2500 x 1250 »; each key once), its amount, its unit, its « × » —,
  then « Ajouter » (handle `info:rate_add:price`, `:density`), which opens a row at the first key
  free, kept once its amount is typed. The units a row offers are those its key gives meaning
  to (`per_offered`): per piece or per length only where the key tells the stock to the piece (a
  sheet with its format, a bar with its length, a veneer's format), the metric ones first, the
  piece with them, a line, the imperial ones last (handle `info:rate_unit:<price|density>:<row>`); a density's mass in its unit's system, never mixed
  (kg over m³, m², m or the piece; lb over ft³, board foot, ft², ft or the piece, last), as
  OpenCutList offers them; a new price per its type's
  measure (a sheet's area, solid wood's volume, a bar's length, a generic item the piece); a coat's « Mode » (« Couvrant », « Teintant ») and
  « Intensité » (%); a sequence's « Couches »: « Ajouter une couche » (among the coats, laid on top),
  then its coats as they lie, the top one first, each moved up or down or taken out; a finish's
  « Couleur » but for a sequence; a material's or a covering's « Aspect », its colour and its texture side by
  side ([Textures](../render/look.md#textures)), then the texture's width and height; its [properties](../model/properties.md). A sequence's tile shows
  its coats as bands, the bottom one below.
- **Deleting a coat that sequences lay** asks first, saying how many: it leaves them.
- **The count** `×n` is how many placed parts of the model hold it, in any of their layers,
  each placement once (`Document::material_counts`).
- **Unused** means nothing refers to it. A material only on unused components stays in
  « Utilisées » with ×0, so that `Operation::PurgeMaterials` never takes paint from a component
  that may be placed again.
