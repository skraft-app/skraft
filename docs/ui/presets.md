---
status: built
code: [apps/skraft/src/presets.rs, apps/skraft/src/kit/widgets/preset.rs, apps/skraft/src/app/dialogs.rs, apps/skraft/src/prefs.rs, apps/skraft/src/dialogs/kit_gallery.rs]
---

# Presets and action boxes

An action with settings — a cutting diagram, an export — asks for them in **a box before it runs**,
and its result offers to run it again through the same box. The box's **« Préréglages »** menu
takes settings back from the app's values, the user's defaults or a named preset, and saves
the box's settings into them. As OpenCutList's boxes and presets. Decision record:
[Presets and action boxes](../decisions/0067-presets-and-action-boxes.md).

## The values, in layers

A box opens on, from the bottom up:

1. **« Valeurs d'origine »**, the app's: `Preset::origin(units)`, by the document's unit system
   (`presets::imperial`: inches and feet), never stored;
2. **« Mes valeurs par défaut »**, the user's;
3. **the action's last settings**: in the document when they are the project's (a cutting
   diagram's), else in the preferences (`Presets::last`, `set_last`: an export's).

A stored layer is a JSON object **laid over the one below key by key** (`lay`): an object's keys
one by one, those the layer below lacks added, anything else replaced; the result read into the
settings' type. A key the layer lacks — an option a later version added — keeps the value below;
a key no longer in the type is dropped when read. A layer that does not read back (a value of
another type) is skipped whole, the layers under it kept. Lengths are millimetres, as the model's:
nothing to convert.

**Why** layers rather than copies: a preset saved before an option existed would lack it; laid
over the app's values, it takes theirs.

## The presets

`Preferences::presets` (`presets::Presets`): per **dictionary**, a kind of action's settings
(`Preset::DICTIONARY`: `cutting`, `export`, `print`, `print_list`, `flat_sheets`), a `Dictionary` — `mine`, the user's defaults;
`named`, the named presets by name (the cutting diagram's: `cutting`,
[Parts list](parts-list.md#a-groups-cutting-diagram); the export's: `export`, [Export](../io/export.md); the flat files' layers': `flat.dxf` and `flat.svg`,
[DXF and SVG files](../io/flat-export.md#the-layers), and a diagram's overflow: `flat_sheets`, its last value only; a diagram's print's: `print`,
[Printing](../io/printing.md#cutting-diagrams); the list's: `print_list`, [Printing](../io/printing.md#the-parts-list);
a material type's: `material.<kind>`, [Catalog cards](catalog.md)); `last`, the last run's settings when they are not the
project's. A dictionary may be named at run time (`Dict`, `names_in`, `mine_in`, `last_in`, `handle_in`), its app
values given by its caller: a flat format's; a material type's, OpenCutList's workshop values of that type
(`Preferences::material_origin`). The material types' defaults an older build kept
(`Preferences::material_defaults`, a map by type) are read once into their « Mes valeurs par
défaut », unless set since, and never written again. An empty dictionary is dropped, and empty presets leave the preferences file as it
was.

**The project's keys never go into a preset** (`Preset::PROJECT_KEYS`, top level: a cutting
diagram's formats offered, their quantities, the offcuts on the shelf); restoring a preset leaves
the box's as they are.

A name is refused empty or another preset's of the dictionary (`name_refusal`: « Donnez-lui un
nom », « Un préréglage porte déjà ce nom »), its spaces around trimmed. `Presets::handle` does
what the menu decided on the box's settings: restores (`Handled::Fill`), saves, creates, renames,
deletes (`Handled::Changed`, a toast's text; the preferences to write), or refuses
(`Handled::Refused`: a name taken, a preset gone meanwhile); `Handled::filled` says the last two in
a toast and gives the settings to fill the box with.

## The « Préréglages » menu

`kit::widgets::PresetMenu`, kept by the box that shows it: a small button « Préréglages »,
its icon (sliders) before it and a chevron after it (handle `<id>:presets`), its menu —

- *Reprendre*: « Valeurs d'origine » (`<id>:preset:origin`), « Mes valeurs par défaut »
  (`:mine`), each named preset (`:named:<k>`), in order;
- *Enregistrer dans*: « Mes valeurs par défaut » (`:save_mine`), each named preset
  (`:save:<k>`), « Nouveau préréglage… » (`:new`);
- with named presets, the submenus « Renommer » and « Supprimer », each listing them
  (`:rename:<k>`, `:delete:<k>`).

**Restoring fills the box only**: nothing runs before its button. Saving into a preset that
exists (mine included) and deleting one ask first; a new preset and a renamed one ask their name
(field `<id>:preset_name`, the reason it is refused under it, « Créer » greyed meanwhile), in a
box over the action's; Esc closes that box alone.

**Why** a menu of lists rather than OpenCutList's mini-tools on each row: the kit has no pencil
nor disk icons, and a menu opened from a row of a menu would close its parent; one click still
restores.

## The action box

`kit::widgets::ActionBox`, a form ([Modal boxes](interface.md#modal-boxes)): in its band, its title and what it
acts on (« Calepinage · CP Bouleau / 18 »); at the title's right end the « Préréglages » menu and
« Aide », a question mark before it (`<id>:help`: its page of the user guide on the web,
`app::guide_page_url`); the
setting commanding the others, if any (`command`, `BoxPart::Command`); its tabs when it has
some, its `scope` atop each (a `notice`: its action limited to some of what it could act on, the
parts checked of a group), the ribbon's (`<id>:tab:<k>`; the tab shown comes back the next time, kept by egui;
those `wrong` marked); its settings; at its foot a side button if any (the kit's gallery has one,
`<id>:side`), then « Annuler » and the action's button against the right edge (`<id>.cancel`,
`<id>.ok`; greyed while its settings cannot run). Enter runs it, typed in a field too, Esc
cancels; neither while its menu or the box over it is open, nor when the menu decided something
that frame. A click beside it does nothing. It answers `BoxAnswer::{Open,
Cancel, Run, Side}`, and what its menu decided.

The kit's gallery shows both (Menus tab, `gallery:presets`, `gallery:action_box`), on presets of
its own that live as long as the gallery.
