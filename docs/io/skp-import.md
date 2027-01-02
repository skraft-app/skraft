---
status: built
code: [crates/kernel/src/skp.rs, crates/kernel/src/polyhedron.rs, crates/model/src/io/skp.rs, crates/tools/src/editor/document.rs, apps/skraft/src/system/file.rs, apps/import/src/main.rs]
---

# SketchUp import

**File › Importer…** (`file.import`, Cmd+I) places a SketchUp file (`.skp`, any release from 3
to 2027) **in the model**, as a [STEP import](step-import.md) does: in the active context, as one
occurrence, selected, one step to undo. Its structure comes one to one: definitions shared by
their instances, transformations, the materials painted on instances and faces, with their
textures.

Decision record: [Read SketchUp files directly with skpwright, in the kernel](../decisions/0043-sketchup-files-read-with-skpwright.md).

## Reading

**Read by the kernel**, as a job (`Task::ImportSkp { bytes }` → `Output::Skp`,
`crates/kernel/src/skp.rs`), off the UI thread natively and in the worker on the web, by
[skpwright](https://github.com/hew3d/skpwright) (a clean-room `.skp` reader: the 2017-style
stream container of releases 3 to 2020, the ZIP container of 2021 and later). From its model:

- a definition's entities are its geometry run (`GeometryRun::def_index`, linked to the
  definition by `Model::definition_links`); the model's own, the run of no definition and the
  instances outside every run;
- the faces with their loops, in mm from the file's own inches (`Mesh::vertices_in`: metres
  lose the last bits), and their normal; hidden ones too (hidden, or on a hidden tag) where
  they join a face shown by an edge, a set of joined faces hidden throughout left out (a
  reference plane set aside). **Why:** SketchUp's solids count their hidden faces (quirk sheet
  `hidden-faces-close-solids` of the SketchUp API quirks base): left out, a cube with a hidden
  face came open, so excluded; a hidden stray, which SketchUp calls non-manifold, stays
  harmless here;
- the instances: their definition, their 13-value transform (a 3×3 by rows, the
  translation in inches, a homogeneous weight dividing it all), their material, their name (a
  definition's instances found by persistent id in `Model::instances`), and whether they are
  hidden — hidden, or on a hidden tag (`SkpChild::hidden`): the occurrence comes hidden
  (`Occurrence::hidden`, [Hiding](../tools/interaction.md#hiding)), out of the [parts
  list](../ui/parts-list.md) as OpenCutList leaves it out, there to be shown again. **Why:**
  issue #31, hidden components lost; Skraft has no tags, so a hidden tag hides its instances;
- a definition's `Behaviour::extra` is SketchUp's `no_scale_mask` (checked against SketchUp on
  every bit), which becomes the component's `no_stretch` ([Stretch](../tools/stretch.md));
  groups' definitions are not `named`; image definitions are left out.

## Scales

An instance's transformation is split into the rigid T of its occurrence (rotation, maybe a
mirror, and the translation) and a scale (or a shear) **baked into the geometry**, the child
definition taken at that scale: one component per (definition, scale), [Data
model](../model/data-model.md). The kernel walks this plan from the model's entities down and
numbers each node after those it places.

## Solids

`Solid::from_polyhedron` (`crates/kernel/src/polyhedron.rs`), for each node with faces, in
parallel (`parallel_map`, reporting `Progress::Bodies`): the faces become the STEP entities of a
B-rep, in memory (a plane per face, a line per edge shared by its two faces, one closed shell
per set of joined faces: a `MANIFOLD_SOLID_BREP`, or a `SHELL_BASED_SURFACE_MODEL` for several
lumps), read by SolidCore's STEP topology reader (`solidcore_step::topology::read_solid`)
**from their topology only**. An edge drawn on a face without splitting it is taken out
first: SketchUp runs the face's loop along it and back, ending inside the face (a spur: dropped)
or joining the border to a hole (a bridge: the loop parted into the border and the hole, the
largest loop the outer one). Loops are turned to agree with the normals, then the faces of each
lump turned alike across their edges (SketchUp keeps reversed faces in solids), the lump turned
inside out if its volume is negative.

**Only closed solids are kept**, checked before the kernel by counting (each edge between
exactly two faces): a definition open, non-manifold or that the reader refuses is excluded and
reported (its instances dropped). **Why:** falling back to stitching by geometry on the open
ones is slow — measured on a 1373-definition apartment (52 k faces), 100 s, up to 60 s for one
definition of 2668 faces, with SolidCore's former `step-brep`; the count rejects them at once.

## Model

`Document::from_skp` (`crates/model/src/io/skp.rs`): a node's faces make a part, its
instances a module; both: a module whose first occurrence is the part of its faces
(« Name (faces) »). The fragment's root, named after the file, holds the model's own faces (a
part) and its top instances; [`Operation::Insert`](step-import.md#insertion) places it.

## Axes

OpenCutList reads a part by the sizes of its box, whatever its axes: the largest is its length, the
smallest its thickness, unless the part's axes are locked (`orientation_locked_on_axis`). **A part
imported takes these axes** ([decision 0108](../decisions/0108-skp-parts-take-opencutlist-s-axes.md)):
red along its largest size, blue along its smallest, equal ones in the file's order
(`orient::axes_by_size`). Locked, or already so, it keeps the file's; locked, the parts list does
not ask to check them (`Part::axes_kept`, [Orientation](../ui/parts-list.md#orientation)). Groups and files without
OpenCutList's data follow the same rule. A module keeps the file's axes.

It is a quarter turn about the component's origin. The kernel builds the solid in its final axes, so
the part stays plain and costs nothing more; `SkpPart::axes` goes back to the file's, and the model
places the part through it: nothing moves. The stretch locks turn with the axes. OpenCutList's option
that turns this reading off for a whole model is not read.

## Materials

A material used by an instance or a face becomes an item of the document's catalog
([decision 0057](../decisions/0057-materials-on-the-definition-typed-sources.md)): its name, its
colour (a texture's average colour), and its **texture**, the image (PNG or JPEG, as the file
holds it) among the document's assets laid at the real size SketchUp gives it
([Textures](../render/look.md#textures): a box projection in the part's axes, not SketchUp's
per-face placement) — but for a finish, which has its colour alone. Its family comes from **where it is laid**, and from **OpenCutList's
type** of it when it has one (`ladb_opencutlist` › `type`, `SkpMaterial::ocl_type`, among
its attributes `SkpMaterial::ocl`):

| Type (OCL) | On an instance | On a face |
|---|---|---|
| none, 5 hardware (bought, later) | material « Générique » | finish |
| 1 solid wood | material « Bois massif » | finish |
| 2 sheet good | material « Panneau » | finish |
| 3 dimensional | material « Profilé » | finish |
| 4 edge | finish (its look) | covering « Chant » |
| 6 veneer | finish (its look) | covering « Placage » |
| 7 machining | finish | finish |

One item per material and type (`Items`, `crates/model/src/io/skp.rs`): a material laid both
ways is two items of one name. Its type takes OpenCutList's values for it (`ocl_spec`), read
as OpenCutList writes them (`18 mm;27 mm`, `2800 mm x 2070 mm`, inches and feet): standard
thicknesses, sizes, sections, widths and lengths, the thickness of an edge or a veneer, the
allowances (`length_increase`, `width_increase`, `thickness_increase`) and `grained`
([decision 0064](../decisions/0064-material-standards-and-parts-list-groups.md)), and its
prices and densities (`ocl_rates`: `std_prices`, `std_volumic_masses`, JSON lists of `{val,
dim}`, the value with its unit — `12.5 $_m2`, `680 kg_m3`; m3, ft3, fbm, m2, ft2, m, ft or the
piece —, the key in inches, `;` between its parts); a value that does not read is left out. SketchUp 2026 keeps a material's dictionaries in its
`materials/<name>/material.xml`, which skpwright does not read: the kernel reads
OpenCutList's attributes there (`ocl_in_xml`), from the records for older files (quirk sheet
`skp2026-material-dictionaries-in-xml` of the SketchUp API quirks base).

An instance's item goes on its **part** (on the definition), where its family goes: a part
takes the one of the nearest instance above it that has one
(`Document::settle_occurrence_paints`); a definition reached in several stays one part for the
one most of its placements take, and gets a copy for each other, made from the part as it was
— the instance pointed at its copy where it stands, the modules on the way made their own
only when their copies differ. A **face's** goes on its part, its covering or its finish
(`Part::coverings`, `Part::faces`, by the face's index in the solid's record): the material of
its side facing out — a face SketchUp holds reversed shows its back —, none when only its inner
side is painted (unseen in SketchUp too). The kernel finds each face again in the built solid by
its vertices (`painted` in `crates/kernel/src/skp.rs`).

## Parts' cutting options

What OpenCutList sets on a definition (its dictionary `ladb_opencutlist`,
`SkpDefinition::ocl`, in the records of every release) comes on the part of its faces
(`ocl_part`, `crates/model/src/io/skp.rs`), at each of its scales and in each of its materials:

- its allowances (`length_increase`, `width_increase`, `thickness_increase`), the part's own
  ([Allowances](../ui/parts-list.md#allowances)), never scaled; one that is negative or does not
  read is 0;
- its layers (`thickness_layer_count`), the part's [layers](../ui/parts-list.md#layers);
- `symmetrical`, the component's `symmetric`.

They need no conversion, the part's axes being those OpenCutList reads it along ([Axes](#axes)).

A definition without faces of its own is a module here, and its attributes are left out, though
OpenCutList counts it as one part when its faces are in groups inside it.

## In the app

As a STEP import: the loading window while the kernel reads (« Lecture du fichier », then the
solids built, « Lecture des corps »), cancellable; a toast with the parts imported (under it,
the occurrences that come hidden), then a warning toast with the count of definitions
excluded. `skraft-import model.skp [out.skraft]` (`apps/import`) does the same from the command
line, into an empty model, and prints counts, timings (reading, building, the slowest builds),
the occurrences hidden and what was left out.

Measured on the apartment above (24 MB, SketchUp 2026): read 0.5 s, solids 2.6 s on all
cores, 1527 placed parts.

## Scope

- **Curves stay facets**: a hole of 24 segments is 24 planar faces, as SketchUp draws it,
  though the file gives the arcs (`Curve::arc`).
- **Not carried**: tags, faces hidden throughout their set, attributes (OpenCutList's others included: grain, tags, price…), edges
  alone, images, texts, dimensions, a texture's placement on each face (Skraft projects it on
  the part's box).
