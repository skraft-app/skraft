# Material standards, typed by family and type; the parts list grouped by them

- Status: accepted (2026-11-30; step 1 built: the typed items, their fields edited, the
  defaults per type, OpenCutList's standards read from SketchUp files; step 2 built 2026-12-01:
  the parts list grouped; step 3 built 2026-12-01: prices and densities, beside the type rather
  than in it — see *Step 3*)
- Design: [Parts list](../ui/parts-list.md), [Palette and materials](../render/look.md#palette-and-materials),
  [Data model](../model/data-model.md)
- Follows [0057](0057-materials-on-the-definition-typed-sources.md); ground for
  [0062](0062-cutting-plans-our-own-solver-measured-against-packingsolver.md)'s cutting plans

## Context

The parts list has one row per part, with its material and its sizes. A workshop reads it by
what it buys: « CP Bouleau, 18 mm », « Tasseau, 45 × 70 », each group a stock to cut, to price
and, later, to lay out. OpenCutList groups its cut list so: by material and **standard
dimension**, a material carrying its standard thicknesses, sizes and sections, its allowances
and its prices (`model/attributes/material_attributes.rb`, `helper/estimation_helper.rb`).

A material has a type since 0057 (« Générique », « Bois massif », « Panneau », « Profilé »; a
covering « Générique », « Placage », « Chant »), but no data of it. OpenCutList stores every
attribute on every material and lets each type ignore those it does not use. And Skraft is not
a woodworking modeller ([README](../README.md)): a steel sheet or an aluminium tube must fit
the same frame as a plywood panel. Decided on 2026-11-30 (questions / answers).

## Decision

### A type is the form a material is bought in

A material's type says how it comes to the workshop, not what substance it is: « Panneau » a
plate (plywood, steel sheet, acrylic), « Profilé » a bar (timber, tube, extrusion), « Bois
massif » a rough board, « Générique » nothing to cut from. One item is one form, as 0057
already has it: « Chêne massif » (a material) and « Placage chêne » (a covering) are two items.
What the type holds is what that form is measured by; nothing is specific to wood but solid
wood's own type.

### Typed by family, then by type

The item's data is one enum, by family then by type: each type carries its own fields, no
other. It replaces `kind`, `blend`, `intensity` and `coats`, which every item carries today
for the coats and sequences alone.

```
Material { name, color, props, spec: Spec }
Spec = Material { texture?, kind: MaterialSpec }
     | Covering { texture?, kind: CoveringSpec }
     | Finish(FinishSpec)                        no texture: a finish has none (0057)
MaterialSpec = Generic
             | Solid   { thicknesses, allowances: L W T, directed, prices, densities }
             | Sheet   { thicknesses, formats (L × W), allowances: L W, directed, prices, densities }
             | Profile { sections (W × T), lengths, allowance: L, prices, densities }
CoveringSpec = Generic
             | Veneer  { thickness, formats, allowances: L W, directed, prices, densities }
             | Edge    { thickness, widths, lengths, allowances: L W, prices, densities }
FinishSpec   = Coat { blend, intensity } | Sequence { coats }
```

Two rules of 0057, checked by the code today, hold by construction: a finish has no texture
(no field for it), and a type changes only within its family (a change replaces the
`MaterialSpec`, `CoveringSpec` or `FinishSpec`, never the family). `MaterialKind` stays, the
variant without its data, for tabs, filters and sorting.

**A type change** keeps what means the same in both types (thicknesses, formats, the
direction, the prices and densities whose keys still apply) and drops the rest, without
asking: the undo brings it back. Nothing is kept aside for a return to the former type.

### Standards, allowances, prices: OpenCutList's organisation

- **Standard dimensions**, per type as above. An edge and a veneer have **one thickness**
  (two thicknesses are two products, two items), an edge being measured as a bar (widths,
  lengths), a veneer as a sheet (formats).
- **Allowances** per type, as OpenCutList's: length, width and thickness for solid wood;
  length and width for a sheet, a veneer, an edge; length for a profile. Only solid wood's
  thickness allowance takes part in choosing the standard; the others enlarge what is cut and
  estimated, not the group.
- **Values at a standard** — prices and densities — are a default and values by **standard
  key**: `Rated<Key, V> { default: Option<V>, by_std: [(Key, V)] }`. The key is typed per type,
  its second part optional:

  | Type | Key |
  |---|---|
  | Solid | thickness |
  | Sheet | thickness, format? |
  | Profile | section, length? |
  | Edge | width, length? |
  | Veneer | format |

  A value is looked up by the full key, then by its first part alone (a sheet's thickness,
  whatever its format), then the default: OpenCutList's `_get_std_price`.
- **A price or a density is given in any of OpenCutList's units** — per m³, ft³, board foot,
  m², ft², m, ft, or per piece (a sheet, a bar); a density in kg or lb over the same — and
  always **converted to a value per volume** from the stock's standard dimensions (per m²
  divided by the thickness, per metre by the section, per piece by the stock's volume), as
  OpenCutList's `_uv_to_inch3`. One conversion, in the model, for the estimate and the plans.
- **One currency per document**, a setting: prices carry an amount, not a currency (since
  2027-01-01 its symbol alone, [Properties](../model/properties.md#money)).

### Where they live

On the item, in the document's table, like its colour or its texture. Every new item of a
type starts from **defaults per type** in the user's preferences (OpenCutList's
`materials_material_attributes` defaults). A library of materials shared across documents
comes later; the standards being on the item, it changes nothing here.

What is on the shelf (offcuts, limited quantities) and how it is cut (kerf, trim, stages:
the cutting plans' workshop criteria, 0063 on its branch) are not the material's: they go with the
cutting plan, its settings remembered per group. A material's formats and lengths are the
plan's default stock, unlimited.

### The parts list, grouped

- **A group per material and standard dimension**, each a foldable section with its header
  (« CP Bouleau · 18 mm ») and its totals (parts, area or volume; cost later):
  - a sheet: its part's thickness among the standard thicknesses;
  - a profile: its section (width × thickness) among the standard sections, either way round;
  - solid wood: the smallest standard thickness at least the part's thickness plus its
    thickness allowance;
  - a generic material: one group per material;
  - bought components ([0057](0057-materials-on-the-definition-typed-sources.md)): a group of
    their own; parts without material: a last group.
- **The part's axes decide** which size is the thickness (blue), the length (red), the width
  (green): no automatic reorientation. A part whose « thickness » is larger than its width is
  flagged; « Réorienter » sets it right.
- **Compared within a tolerance**, the document's length precision: 17.98 mm is 18 mm, its tooltip
  telling the real size, as OpenCutList's.
- **Off standard**: a part whose dimension is not among its material's standards makes a group
  at its real dimension, flagged (« Épaisseur non standard », « Section non standard »), with
  « Ajouter l'épaisseur 17 mm » adding it to the material's standards (an operation, undone
  as any). Solid wood is off standard only past its largest thickness.
- **A material without standards** groups its parts by their real dimension, without a flag:
  nothing was declared, nothing is wrong.
- Coverings are listed once faces have stable names (0057); their standards are defined now.

### In steps

1. The typed `Spec` (the model, the file, the operations, the imports), the types' fields
   edited in the entity info, the defaults per type in the preferences.
2. The parts list grouped, with the flags and « Ajouter ».
3. Prices and densities: the units, the lookup, the conversion, totals of mass and cost.

Later, with their own decision: cut prices, OpenCutList's `raw_estimated` and multiplier (the
estimate), the shared library of materials, coverings in the list.

### Step 3: where the prices and densities went

Built on 2026-12-01, the prices and densities sit **beside the type, on the material or the
covering** (`Spec::Material { texture, kind, rates }`), not in each type's variant: a generic
material may then have a price too (per piece: a price per part), and they are kept when the
type changes, their keys standards that may still apply. Their keys are typed standards
(`Std`: a thickness, a section, a width, a format, a length), a first part and maybe a second
(`AtStd { key, then, value }`), looked up as decided. A group's mass and cost are its stock's
volume at its cutting dimensions times the value per mm³ at its standard, the stock's
dimensions converting it (a sheet's first format, a profile's first length, a generic part its
own box). The entity info edits them as OpenCutList's editor of standard attributes: a default,
then rows added at chosen keys, first parts or whole keys (a thickness and a format), each its
unit; a density per standard matters when it is given per length, area or piece (a tube's kg/m
by section, a sheet's kg/m² by thickness), seldom per m³ — rows only when added keep it light.

## Alternatives considered

- **Every attribute on every material, each type ignoring the others** (OpenCutList's): values
  nobody sees, kept across type changes, read by mistake; the compiler can tell none apart.
- **Standards as typed properties** ([0040](0040-typed-properties-schema-optional.md)): what
  Skraft's code reads stays typed fields.
- **`texture: Option` beside the spec**: a finish could carry one, as today, the rule checked at
  run time.
- **A woodworking modeller's vocabulary** (types for wood only, other materials generic): a
  steel sheet or an aluminium tube could not be grouped nor laid out.
- **Thicknesses per format, or formats per thickness** in a table: exact, heavy to fill in for
  the usual case; the price key (thickness, format) already prices a format apart.
- **Standards in a library outside the document only**: a file would not hold its own
  materials; the library comes later, as a source of items copied in.
- **Offcuts and quantities on the material**: they describe a shelf at a moment, not the
  material.
- **Automatic reorientation** (OpenCutList's option, the smallest size the thickness): the
  part's axes are Skraft's convention, which the parts list already reads, and the direction
  needs a reliable length.
- **A material without standards flagged**: every new sheet good's parts would be flagged.
- **Keeping the former type's data aside**, to find it again on a return: OpenCutList's store
  everything, by another way.

## Consequences

- **Files**: the item's fields change (format v1 until 0.1.0, no compatibility code): earlier
  files with materials break, and the changelog says so.
- The SketchUp import reads OpenCutList's attributes into the typed fields (its strings of
  dimensions and its `std_prices` into keys and units).
- The paint tool, the materials card and the purge read the family from the `Spec`.
- The cutting plans ([0062](0062-cutting-plans-our-own-solver-measured-against-packingsolver.md))
  take their stock from the group's material: formats, lengths, prices.
