# What gathers parts is a « Module »

- Status: accepted (2026-12-07; built)
- Design: [Data model](../model/data-model.md), [Components library](../ui/components-library.md),
  [Ribbon](../ui/ribbon.md), [File format](../io/file-format.md#revisions)
- Amends [0005](0005-parts-assemblies-occurrences.md) (the noun) and
  [0073](0073-group-and-compositions.md) (parts give a module)

## Context

The component holding occurrences of other components was an « assemblage » (« assembly »). In
woodworking the word first names a joint — mortise and tenon, dovetail, dowel — and Skraft
already makes those: a part may be its own tenon, links seat a mortise around it
([bodies](../model/bodies.md#links)), machining types are to come. A feature about joints
would have met the word taken. Since 0073 the verb is « Grouper »: no button says « Créer un
assemblage » any more, the noun need not follow a verb.

## Decision

- **« Module »**, in French and English alike: the component that gathers parts, the root of
  the model included. It says what the object is — a unit made once and placed again (a
  kitchen unit, a carcass) — and fits a general modeller, not only woodworking.
- **« Composition » stays for an arrangement inside one level**: the bodies of an open part,
  elements on a sheet. A module gathers parts, the cut list's items: a level above them, a
  noun of its own.
- **The ribbon's tab « Assembler » becomes « Composer »** (`compose`); the workspace's
  description keeps « assembler les pièces », the verb's general sense.
- **The code follows** (as in 0073): `Module`, `ComponentKind::Module`, `root_module`,
  `EntityKind::Module`, the control protocol's kind `module`. A file's `assembly` keys become
  `module` by the format's revision 4. The kernel keeps STEP's vocabulary (product structure,
  assembly usage).

## Alternatives

- **Keep « Assemblage »**: CAD's usual word (SolidWorks, Fusion, Onshape, FreeCAD), known at
  once by who comes from them; refused for the clash with joints.
- **« Ensemble »** (French industry's: dessin d'ensemble, sous-ensemble): clear and familiar,
  but an everyday word in sentences (« l'ensemble des corps »), and no English of its own.
- **« Composition »**, one noun for everything « Grouper » makes: the library shows a part's
  level and a sheet's under one word, and the hierarchy reads « a composition holds parts
  holding compositions » — the part, the cut list's boundary, lost between two alike.
- **« Groupe »**: refused by 0073 (a SketchUp group is unique, Skraft's are shared).

## Consequences

- « Module » also names a Rust module in the code's comments (« module doc »): told apart by
  context.
- A control client reading the kind `assembly` reads `module`; a guide scenario showing the
  tab by `ribbon_tab:assemble` uses `ribbon_tab:compose`.
- Older files open through the revision step; older journals naming the old operations' fields
  no longer replay.
