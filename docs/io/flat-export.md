---
status: built
code: [crates/kernel/src/flat_file/, crates/kernel/tests/kernel/flat_file.rs, crates/tools/src/tools/export_flat.rs, crates/tools/src/editor/mod.rs]
---

# DXF and SVG files of a part

A part seen flat as closed contours by layer, for a CNC, a CAM or a laser cutter. Made of its
[projection](../model/projection.md), without the kernel's engine: the web's interface, which has
none, writes them too. « Exporter à plat » ([its page](../tools/export-flat.md)) writes them.
Decision record:
[0094](../decisions/0094-a-part-projected-its-machinings-read-on-the-final-shape.md).

## The drawing

`FlatDrawing::new(projection, origin, names)` is what both formats write: layers of contours, in
millimetres, Y up, all at Z 0. The layers' names come from the caller, in the user's language
(`tool.export_flat.layer.*`), put in capitals without accents nor spaces (`layer_name`).

| Layer | What it holds |
|---|---|
| `CONTOUR` | the outline |
| `TRAVERSANT` | the cuts running right through |
| `POCHE_11.0` | the cuts at that depth: one layer a depth, one decimal at least, three at most |
| `INDICATIF` | slopes, countersinks and rounds, which have no one depth: to look at, not to machine |

- **A cut is written as the tool runs over it**, its overflow included: a contour for each body
  drawn ([Its cuts](../model/projection.md#its-cuts)).
- **A pocket is written whole**, a deeper one inside it included.
- **Left out**: the cross bores (a flat file has nowhere to state them) and the faces missed.
- **The origin** is the outline's lower left corner, from its exact bounds (`Projection::bounds`:
  an overflow may lie below zero), or the part's own.

## Contours

A whole circle stays a circle. Any other contour is a list of corners, each with the **bulge** of
what goes to the next (the tangent of a quarter of the arc's angle, 0 when straight). An arc over
half a turn is cut in two, a bulge growing without bound near a full one. Conics and splines are cut into
segments a hundredth of a millimetre from them at most.

## DXF

AutoCAD 2000 (`AC1015`): `CIRCLE`, and closed `LWPOLYLINE` with bulges. **Why** that version: the
oldest whose layer names may hold a `.`, and widely read. It is refused by AutoCAD without its
tables, block records and root dictionary: they are written, and no more. The unit is stated
(`$INSUNITS`, `$MEASUREMENT`).

Checked with `ezdxf`, outside the tests: 620 views of real parts read back without an error, their
extents and contours the projection's.

## SVG

Its size in millimetres, its `viewBox` in the same unit, Y turned down; a group per layer, one
Inkscape takes as its layer; arcs as arcs, strokes alone. The view covers the overflows.
