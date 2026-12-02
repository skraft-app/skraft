# Presets and action boxes: an action's settings asked before it runs, kept by name

- Status: proposed (2026-12-01; step 1 built: the presets, the layers, the kit's action box
  and presets' menu; step 2 built: the cutting plan's box, its problem type; step 3 built: the export box; step 4 built: the material types' defaults; 2026-12-02:
  « Rectangle » in the box, its solver `skraft-packing`'s decision 0003)
- Design: [Presets and action boxes](../ui/presets.md), [Interface](../ui/interface.md#widgets), [Parts
  list](../ui/parts-list.md) (the cutting plan's box), [Export](../io/export.md)
- Amends [0066](0066-cutting-plans-in-the-parts-list.md)'s step 3 (the plan's settings: a box
  before the plan, not a section in it); follows [0026](0026-navigation-styles-presets.md)
  (presets of navigation styles, functions of the app: another thing)

## Context

An action with settings asks for them first: a cutting plan (kerf, trim, stages, stock), an
export (format, what goes out, how fine), and later a print, a plan's export, labels. Skraft
asks each its own way: the export box keeps its choice for the session only (`Choice`); the
cutting plan's settings, step 3 of decision 0066 as first built, unfold in the plan and
recompute at each change, a single « Enregistrer comme valeurs par défaut » keeping them in the
preferences (`cutting_defaults`); a material type's defaults have their own two buttons in the
entity info (`material_defaults`, decision 0064). Three mechanisms, each with one set of
defaults.

OpenCutList does it one way for all (`plugin.rb`'s presets, `jquery.ladb.widget-preset.js`, the
cut list tab's `packingGroup`), and the user found it fluid:

- **A box before the action.** « Calepinage… » on a group opens a modal box on the group's last
  settings; « Générer » keeps them as the group's, closes the box and computes, the progress
  showing the best plan so far; the plan slides in; its « Calepinage » button opens the same box
  again, on the settings just used, and the loop starts over. Every action with settings does
  the same: export, estimate, layout, labels, the plan's export, the smart tools' options, the
  importers.
- **Three layers of values.** The app's (« Valeurs d'origine », one per unit system), the
  user's (« Mes valeurs par défaut », in SketchUp's preferences) and the model's (the action's
  last settings, per group for a plan). Each layer is laid over the one before, key by key: an
  option a new version adds takes the layer below's value.
- **Named presets**, global, per kind of action (a « dictionary »): « Scie sur table », « CNC
  fraise 6 ». A key can be kept out of them (the stock: a project's formats and offcuts are not
  a habit).
- **One menu** in each box's header, « Préréglages »: restore from the app's values, from mine
  (saving them there), from a named one (overwrite, rename, delete it), save into a new one.
  Restoring only fills the box: nothing runs before its button.
- **A problem type chooses the settings shown.** The plan's box has a « Type de problème »
  in its header (`problem_type`): « Barre » (`onedimensional`), « Guillotine »
  (`rectangleguillotine`), « Rectangle » (`rectangle`: rectangles placed freely, not cut through)
  and « Imbriqué » (`irregular`: the parts' true outlines nested, for a CNC); each type has its own settings, named by
  it (`rectangleguillotine_number_of_stages`, `irregular_allowed_rotations`), shown when it is
  chosen, the common ones (kerf, trim) always. One object holds them all: a preset keeps the type
  and every type's settings, so switching back finds them as left. A type the group's material
  cannot take (a sheet type for a profile) is greyed, and a stored one it cannot take falls to
  one it can (`fnValidProblemType`).
- **Shared**: the settings tab exports the presets to a JSON file and imports them, picked one
  by one.

## Decision

### An action box: the settings, then the action

**An action with settings opens a box first** (`kit::action_box`, the kit's modal box): its
title and subject (« Calepinage » · « CP Bouleau / 18 »); in its header the « Préréglages »
menu and a link to its guide page; its settings, in tabs when they are many (the last tab
opened comes back); at its foot an optional side button (« Modifier la matière »), « Annuler »
and the action's (« Calculer », « Exporter »). Enter runs it, Esc cancels. **Running keeps the
settings** as the action's last (below), closes the box and runs; the result offers to **run it
again** (« Relancer »), which opens the same box on those settings.

**Why:** the settings are read once, before a computation that may last; the result is not
recomputed at each keystroke into a field (a plan takes up to seconds), and the box is the
one place to read what an action will do. Every action alike, the user learns one gesture.

### Three layers, one more for the project

The settings a box opens on are, from the bottom up:

1. **« Valeurs d'origine »**: the app's, a function of the settings' type and of the document's
   unit system (a 3.2 mm kerf, or ⅛″), never stored;
2. **« Mes valeurs par défaut »**: the user's, in the preferences;
3. **the action's last settings**: kept where the action belongs — **in the document** when
   they are the project's (a group's cutting plan: its stock, its offcuts; decision 0066's
   `Document::cutting`), **in the preferences** otherwise (an export: running it does not make
   the document modified).

**Laid over key by key**, as OpenCutList's: a layer stored as a JSON object is merged onto the
one below's, then read into the settings' type; a key it lacks (an option added by a later
version) takes the value below, one it has that is gone is dropped. Lengths in millimetres,
the model's unit: no conversion when stored (OpenCutList stores them with their unit).

### Named presets, in the preferences

**Per dictionary** (one per kind of action: `cutting`, `export`, `material.<kind>`…), the
user's defaults and **named presets**: `Preferences::presets: BTreeMap<dictionary, Presets {
mine: Option<Value>, named: BTreeMap<name, Value> }>`. A settings type says what a preset
keeps (`trait Preset`: its dictionary, its app values, `to_preset` without the project's
keys); **the project's keys never go into a preset** — a cutting plan's formats offered,
their quantities, the offcuts on the shelf. A named preset is laid over the app's values, as
mine.

### The « Préréglages » menu

**A kit widget** (`kit::preset_menu`), in each action box's header, and wherever defaults are
kept alone (a material type's in the entity info):

- *Reprendre*: « Valeurs d'origine »; « Mes valeurs par défaut », with « Enregistrer » beside
  it; each named preset, with « Remplacer », « Renommer », « Supprimer » beside it;
- *Enregistrer dans*: « Nouveau préréglage » (its name asked, another's refused).

**Restoring fills the box only**: the action runs on its button. Replacing or deleting asks
first. The project's keys stay as they are when a preset is restored.

### A box's type: one object, the settings of each type

**An action may have types**, each with settings of its own: the cutting plan's **problem
type**, OpenCutList's four —

- « Barre »: lengths on bars (`skraft-packing`'s `linear`, built);
- « Guillotine »: rectangles on sheets, every cut through the piece, in stages (`sheet`,
  built);
- « Rectangle »: rectangles on sheets placed freely, not cut through (a CNC, a laser;
  `rectangle`, built: guillotine plans for now, `skraft-packing`'s decision 0003);
- « Imbriqué »: the parts' true outlines nested on sheets, turned and mirrored as allowed (a
  CNC; no solver yet, and it needs the parts' outlines from the kernel).

The type is **a setting like the others, chosen in the box's header** (the kit's `segmented`), and
**the settings shown follow it**: the common ones always (kerf, trim), each type's own when it
is chosen (the guillotine's stages, first cuts, offcuts kept at a length and a width; the bars'
offcuts kept at a length; the rectangle's offcut mode; the nesting's rotations allowed, its
mirroring, its offcut mode). **A type without a solver is not offered**: « Rectangle » and
« Imbriqué » enter the box with their solvers, each with its own decision, their settings then
added to the object (an option added: the layers give it its value). « Rectangle » came in with
no setting of its own: its offcut mode waits for its solver's offcuts (0003's step 2).

**One settings object holds the type and every type's settings** (`CuttingSettings { problem,
kerf, trim, bars: Bars { .. }, guillotine: Guillotine { .. }, .. }`, later `rectangle`,
`irregular`), stored, laid over and kept
in presets whole: switching to another type and back finds its settings as left, and a preset
carries one habit for each (« Atelier »: guillotine in 3 stages, bars with 300 mm offcuts kept).
**A sheet group takes every type**, « Barre » too (strips: its parts laid by their length, on
lengths given in the box's stock, as OpenCutList's); **a profile group « Barre » only**. **A type
the group cannot take is greyed** (its tip says why: a profile is not cut as sheets),
and one stored or restored that the group cannot take falls to the first it can, as
OpenCutList's `fnValidProblemType`; a group which can take one type only shows it, unchosen.

**Why:** the settings depend on the type, not on the material's category: the same sheets are
cut by a saw (« Guillotine ») or a CNC (« Rectangle », « Imbriqué »), a profile only as bars. Sections
of presets per material kind (OpenCutList's `section`, kept for its other dictionaries) are not
needed: the type is in the values.

### The cutting plan on it (0066's step 3, again)

« Calepinage » on a group opens its box on the group's settings (else mine, else the app's):
the problem type in its header; tabs « Stock » (the material's formats offered and their
quantities, the offcuts on the shelf, « Modifier la matière ») and « Coupe » (kerf, trim, and
the type's own). « Calculer » sets the group's settings (`Operation::SetCutting`, when they
changed) and the plan slides in, computed or taken from the cache; its header's « Relancer »
opens the box again and the plan is replaced in place. The settings unfolded in the plan go;
`Preferences::cutting_defaults` goes for the `cutting` dictionary's « Mes valeurs par
défaut ». The progress and its « Arrêter », the best plan so far, are 0066's, in the plan.

### Then the others

- **The export box** becomes an action box: its last settings in the preferences (no longer
  for the session only), its presets (« STL pour l'imprimante », « SKP 2017 pour le client »).
- **A material type's defaults** (decision 0064) become the `material.<kind>` dictionaries:
  the entity info's « Valeurs par défaut » row shows the preset menu (named presets of
  standards: « CP du fournisseur A »); `Preferences::material_defaults` is read once into
  their « Mes valeurs par défaut », then dropped.
- **Later**, each when it comes: a tool's options (`tool_options`) as presets; the presets
  exported to a file and imported, picked one by one, in the preferences; the print, the
  plan's export, labels as action boxes.

### In steps

1. **The ground**: `Preset`, the layers' merge, `Preferences::presets`; the kit's `action_box`
   and `preset_menu`, in the kit's gallery; their tests (the merge, the project's keys kept
   out, a preset renamed onto another's name refused).
2. **The cutting plan**: its box, « Calculer », « Relancer »; the guide's page.
3. **The export box**.
4. **The material types' defaults**.

## Alternatives considered

- **The settings in the result, recomputed at each change** (0066's step 3 as first built):
  a plan recomputed at each keystroke, the settings mixed with what they produced; a box
  before is read once and can be cancelled.
- **Only « Mes valeurs par défaut »**: one habit per action, where a workshop has several
  (two saws, a CNC; a supplier's formats); named presets cost one menu.
- **Presets in the document**: a habit is the user's, from one project to the next; the
  project's own settings already are the last layer.
- **The units stored with the values**, as OpenCutList's: the model counts in millimetres,
  the fields show the document's units; nothing to convert.
- **A preset as a full copy, not a layer**: an option added later would be missing from every
  saved preset; laid over the app's values, it takes their value.
- **The type deduced from the material's category, not chosen** (0066 as first built): one type
  per category, and no room for a second way to cut the same material.
- **Presets in sections per type**: a habit covers every type at once; the type is one value
  more.
- **A box of its own per action, each with its own menu**: three mechanisms already; one
  kit widget, one gesture.

## Consequences

- The kit gains two widgets, used by every action with settings: a new one is built on them.
- The preferences file gains `presets`; `cutting_defaults` (never released) goes,
  `material_defaults` is read back once into them.
- The export's choice outlives the session.
- The cutting plan's settings section, built and not committed, moves into the box.
- `CuttingSettings` (decision 0066, built on its branch, not released) is reshaped around its
  problem type: the common settings, then one struct per type.
- « Rectangle » and « Imbriqué » get solvers of our own, in `skraft-packing` beside the bars'
  and the guillotine's, as decision 0062 chose (PackingSolver as the yardstick, not a
  dependency), each with its own decision; « Imbriqué » also needs the parts' outlines from the
  kernel.
