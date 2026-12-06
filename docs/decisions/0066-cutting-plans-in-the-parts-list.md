# Cutting plans in the app: a group's plan beside the parts list

- Status: proposed (2026-12-01; step 1 built: the cut list and the plans' settings in the model,
  the solver's instance of a group; step 2 built: the plan sliding over the list, computed on a
  thread on desktop and cached, drawn; on the web in a worker of its own since
  [0071](0071-cutting-diagrams-in-a-web-worker-of-their-own.md); step 3 built as
  decision 0067's action box: the settings asked before the plan, their presets)
- Design: [Parts list](../ui/parts-list.md), [Cutting plans](../model/packing.md) (on the
  solver's branch)
- Follows [0062](0062-cutting-plans-our-own-solver-measured-against-packingsolver.md) and
  0063 (the solver and its workshop criteria, on their branch) and
  [0064](0064-material-standards-and-parts-list-groups.md) (the groups, the formats and prices)

## Context

The solver lays lengths on bars and parts on sheets (`skraft-packing`, decisions 0062 and 0063):
a cut tree in 2, 3 or unlimited stages, a stock of formats and offcuts at a cost, a kerf, a
trim, the offcuts kept. On 49 real cut lists from OpenCutList models it uses as many sheets
and bars as OpenCutList. Nothing in the app calls it yet.

The parts list now groups the parts by material and standard dimension (decision 0064), each
group with its cutting dimensions, its material's formats and lengths, its prices. That is
what a cutting plan needs. OpenCutList offers one per group of sheet goods, veneers, dimensional
lumber and edge banding (« Calepinage… » in the group's title): a box of settings (kerf,
trim, stages, first cuts, the stock: standard formats and offcuts on the shelf, the offcuts to
keep), then the plan — a summary (sheets used per format, efficiency, cost, cuts) and each sheet
or bar drawn, its parts numbered, its offcuts and cuts — to print or export.

## Decision

### Which groups

**A group of sheet or profile material** has a plan: 2D (sheets) for a « Panneau », 1D (bars)
for a « Profilé », as OpenCutList's; standard or off standard, as long as its material has a
format or a length to cut from (else the button is there, greyed, its tip saying so). Not solid
wood (OpenCutList has none: rough boards are not standard sheets), nor generic, bought or
unpainted parts. Veneers and edge bandings follow when coverings enter the parts list.

### Where

**A « Calepinage » button in the group block's title** (a mini-tool beside its eye). As
OpenCutList's slides, the group's plan **slides over the list in the « Liste des pièces »
card**: its title the group's (« Calepinage · CP Bouleau / 18 »), a back arrow returning to the
list where it was; the 3D view stays beside it. A part hovered in the plan lights its
occurrences in the view; a part clicked selects them, as a row does.

### What the solver is given

Built by the model from the group (no solver call reads the document; `skraft-packing` stays
without dependency):

- **The parts**: the group's rows at their cutting dimensions (the parts and their
  allowances), their quantities; turned only when the material has no direction
  (`SheetItem::rotate = !directed`). Lengths in tenths of a millimetre, integers.
- **The stock**: the material's formats (a sheet's) or lengths (a profile's), as many as needed,
  then the offcuts on the shelf the plan's settings list (sizes and quantity, free). **A
  format's cost** is its price (decision 0064) looked up at the group's thickness and that
  format (or section and length), converted by the model to the format's price per piece, in
  hundredths of the document's currency: one integer per stock. Without a price, the solver's
  default, its area or length.
- **The settings**, below.

### The plan's settings: per group, in the document

Kerf, trim, stages (2, 3, unlimited) and the first cuts' direction, the offcuts to keep (a
length and a width; every offcut by default, decision 0063), the formats offered (all the
material's by default, some unchecked), the quantity of each when limited, the offcuts on the
shelf. **Kept in the document per group** (its material and standard dimension), as OpenCutList
keeps them in the model per material and dimension; a new group's from the user's
preferences (the kerf of their saw, their trim). In the file: a table `cutting` beside the
catalog, optional, added without a revision step (nothing older to convert).

### When it runs, what is kept

**Off the UI thread**, as the kernel's jobs: a thread on desktop, the kernel worker on the
web; a progress and « Annuler »; the best plan so far shown while it searches. **The plan is not
saved in the file**, but **cached**, as OpenCutList's: per document, under the key of what it
was computed from — the instance given to the solver (the parts, the stock and its costs, the
settings). Opening a group's plan again shows the cached one at once when that key has not
changed, whatever was edited elsewhere; when it has, the plan is computed again. **Why:**
saved, a plan would go stale with every edit; cached on its instance, it is never computed twice
for the same question nor shown for another.

### What is shown

- **A summary first**: per format, the sheets or bars used; the efficiency (the parts' area or
  length over the stock's); the offcuts kept (count, area); the cuts (count, length); the cost.
- **Each sheet or bar drawn** (the kit's 2D painting, the drawing workspace's look): its outline
  and trims, its parts with their number and their dimensions, a turned part marked, the
  direction shown when the material has one, the offcuts hatched with their sizes, the waste.
  Identical sheets once, with their count (« ×3 »), as OpenCutList's.
- **A part's number**: a letter per row of the group (A, B, C…, in the block's order), shown
  in a first column of the block (« N° ») and on the plan.

### In steps

1. **The cut list in the model**: the groups move from the parts list's display code to the
   model (`crates/model`, one cut list the list and the plans both read, its tests with it; no
   change seen); the solver's crate merged once its
   own work is; the instance built from a group, with its tests; the plan's settings in the
   document and their operation.
2. **The plan's view**: the button, the slide over the list, the summary, the sheets and bars
   drawn, the run off the UI thread, the cache, the cross-lighting with the 3D view.
3. **The settings' box**: the settings edited per group, the offcuts on the shelf, the
   preferences' defaults.

Later, each with its own decision: printing and exporting a plan (PDF, SVG; perhaps as a
drawing sheet), labels, offcuts carried from one project to another, the coverings' plans,
an « Améliorer » that searches longer.

## Alternatives considered

- **A modal box over the app**: the list and the model hidden while the plan is read.
- **The plan in place of the 3D view** (first proposed): the list kept in sight, but the view of
  the parts the plan cuts lost; a slide over the list, as OpenCutList's, keeps the model.
- **A workspace of its own** (« Débit »): one more place to go; the plan belongs to its group,
  in the list.
- **A plan for every group at once**: a sheet group is planned when asked; dozens of groups
  would run for long, most never read.
- **The plan saved in the file**: stale after any edit, and heavy; computed again in a moment.
- **The settings in the preferences only**: a project's stock and offcuts are the project's;
  the preferences give a new group's defaults.
- **The settings per material** rather than per group: an 18 and a 10 mm plywood are not cut
  from the same formats nor with the same offcuts; OpenCutList keeps them per dimension.
- **Solid wood planned as sheets**: rough boards have no standard format; OpenCutList offers none.
- **The groups left in the app's code**: the plan's instance and the list would compute the same
  groups twice, apart.

## Consequences

- The model takes `skraft-packing` as a dependency (no dependency of its own, built for the web).
- The file gets an optional `cutting` table; a document without it opens as before.
- The parts list's code shrinks to its display; its groups' tests move with them.
- The web build runs the solver in a web worker of its own, not the kernel's
  ([0071](0071-cutting-diagrams-in-a-web-worker-of-their-own.md)).
- The plan's look, the dark theme's included, is OpenCutList's since 2026-12-03 (each part in
  its letter's colour, the origin chosen, the saw's cuts hovered:
  [Parts list](../ui/parts-list.md#a-groups-cutting-plan)); printing still waits.
