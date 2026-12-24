---
status: built
code: [crates/kernel/src/flat_file/, crates/kernel/tests/kernel/flat_file.rs, crates/tools/src/tools/export_flat.rs, crates/tools/src/editor/mod.rs, crates/tools/src/editor/flat_parts.rs, apps/skraft/src/workspaces/common/dialogs/flat_layers.rs, apps/skraft/src/workspaces/parts/diagram/flat.rs, apps/skraft/src/system/file.rs]
---

# DXF and SVG files of a part, of a sheet

A part, or a cutting diagram's sheet with its parts, seen flat as closed contours by layer, for a
CNC, a CAM or a laser cutter. Made of its [projection](../model/projection.md), without the kernel's engine: the web's interface, which has
none, writes them too. « Exporter en DXF » and « Exporter en SVG » ([their page](../tools/export-flat.md)) write a
part's, the parts list a [diagram's](#a-diagrams-sheets).
Decision records:
[0094](../decisions/0094-a-part-projected-its-machinings-read-on-the-final-shape.md),
[0095](../decisions/0095-flat-files-laid-out-line-by-line.md).

## The drawing

`FlatDrawing::new(projection, origin, layout, text)` is what both formats write: layers of areas (a
contour and those of its holes) in millimetres, Y up, each at its depth; `text`, the part's name.

- **A cut is written as the tool runs over it**, its overflow included: a contour for each body
  drawn ([Its cuts](../model/projection.md#its-cuts)).
- **A pocket is written whole**, a deeper one inside it included.
- **Left out**: the cross bores (a flat file has nowhere to state them) and the faces missed.
- **The origin** is the outline's lower left corner, from its exact bounds (`Projection::bounds`:
  an overflow may lie below zero), or the part's own.

## The layers

A `FlatLayout` says how the file is laid out: its format, its unit, whether a DXF's contours are at
their depth in Z, and a `LineStyle` for each kind of line — written or not, its layer's name, its
stroke, its fill, either colour possibly none.

| Kind | `FlatLayout` | Default layer | Default stroke |
|---|---|---|---|
| Outline | `outline` | `CONTOUR` | blue |
| Cutout: through, no bore | `through` | `DECOUPE` | magenta |
| Through bore | `through_bore` | `PERCAGE_15.0_TRAVERSANT` | magenta |
| Blind bore | `bore` | `PERCAGE_15.0_11.0` | light blue |
| Pocket | `pocket` | `POCHE_11.0` | light blue |
| Slopes, countersinks, rounds: no one depth, to look at, not to machine | `shaped` | `RELIEF` | grey |
| The part's name (on a sheet its letter), centred on the outline; not written by default | `text` | `TEXTE` | green |
| A sheet's edge | `sheet` | `PANNEAU` | blue |
| A sheet's offcuts kept; not written by default | `offcut` | `CHUTE` | grey |
| A sheet's cuts, a line in the middle of each kerf; not written by default | `cut` | `COUPE` | red |

- **A name** may hold `{depth}` and `{diameter}`, the machining's in the file's unit, one decimal at
  least, three at most in millimetres (a through bore's depth is the part's thickness). It is
  written without accents nor spaces, its capitals as typed (`layer_name`); empty, it is `0`, the
  DXF's own layer.
- **One name, two looks**: two kinds may share a layer's name, each keeping its colours — a second
  group in an SVG, a colour of their own on a DXF's entities.
- **Drawn over one another**: the sheet, its offcuts, the outlines, the blind cuts from the
  shallowest, what has no one depth, what runs through, the texts, the cuts. Filled, a hole
  is so seen in the part. An area is filled but for its holes.
- **A text has one colour**, its stroke's; its height fits the outline, 10 mm at most.

**The box « Calques »** (`flat_layers.rs`) sets it: an [action box](../ui/presets.md), a row for each
kind. Its settings are the user's, for every document: the last ones in the preferences, the presets
apart for each format, in
the dictionaries `flat.dxf` and `flat.svg` (`flat_layers::dictionary`): the format is not in a preset, nor the
depths in Z in an SVG's. **Why** apart: a DXF has no fill, an SVG no depth; a preset for one says nothing
true of the other. The app's values are `skraft_tools::flat_layout`: strokes alone, the names
from the catalogs, inches for a document in inches or feet. A name keeps its
variables as keys, the same in every language, each shown as a badge in the app's (`badge_field`,
[Interface](../ui/interface.md#widgets)): a preset reads in any. A name empty, or with a variable its
kind does not have, is refused. The sheets' three rows show for a diagram only.

## A diagram's sheets

`diagram/flat.rs`, from the menu of the diagram's export button (« DXF », « SVG »): the same box,
with the last settings and the presets of that format, then the files.

- **A file a sheet**, identical ones once, their count in the name (`Panneau 01 (x3).svg`); its origin
  is the sheet's lower left corner, Y up. Bars have none: a list of lengths has nothing to machine.
- **The side** is the one the diagram draws (« Formes des pièces »,
  [Parts list](../ui/parts-list.md#a-groups-cutting-diagram)); « Rectangle » writes the cutting
  rectangles alone. `FlatDrawing::of_sheet` lays each part's projection where the diagram has it,
  turned or mirrored (an arc's bulge changes sign).
- **The overflow** asked for is at most the spacing between parts, as OpenCutList's: beyond, the tool bites
  the next one. It is kept apart from the layout (`flat_sheets`), the tool having its own.
- **The parts are seen by the kernel**, a few at a time (`Editor::see_for_files`), once a component, then the files are
  written (`write_sheets`); another document opened in its place meanwhile gives them up. Each is seen from its other side too, only to tell of machinings there.
- **Warned about**, the files written all the same: machinings on the other side, a drawn overflow
  wider than the spacing, a part whose shape cannot be read or does not fit its rectangle
  (written as its rectangle).
- **One file** is saved where the user says; **several** go to a new folder in the one picked, never over
  another's (« (2) »), or on the web in a zip (`file::export_files`).

## Contours

A whole circle stays a circle. Any other contour is a list of corners, each with the **bulge** of
what goes to the next (the tangent of a quarter of the arc's angle, 0 when straight). An arc over
half a turn is cut in two, a bulge growing without bound near a full one. Conics and splines are cut into
segments a hundredth of a millimetre from them at most.

## DXF

AutoCAD 2000 (`AC1015`): `CIRCLE`, closed `LWPOLYLINE` with bulges, and `TEXT`. **Why** that version: the
oldest whose layer names may hold a `.`, and widely read. It is refused by AutoCAD without its
tables, block records and root dictionary: they are written, and no more. The unit is stated
(`$INSUNITS`, `$MEASUREMENT`).

- **Z**: 0 throughout, or the part's top at 0 and each contour at its depth, below. What has no one
  depth stays at 0.
- **Colours**: the nearest of the 255 indexed ones; true colours came with a later version. Black and
  none are 7, which a reader shows black or white by its ground. No fill.
- **Text**: in ASCII, `\U+00E9` for what is not.

Checked with `ezdxf`, outside the tests: 620 views of real parts read back without an error, their
extents and contours the projection's.

## SVG

Its `viewBox` in the file's unit, its size in millimetres, centimetres or inches (an SVG has neither
metres nor feet), Y turned down; a group per layer, one Inkscape takes as its layer, with its
stroke and its fill; arcs as arcs. The view covers the overflows.

**The part's own origin is marked** (`FlatDrawing::anchored`, `ANCHOR`): a red right triangle over the
rest, in no layer, its right angle at the origin, 5 mm along X and 10 along Y, as OpenCutList's; the
view covers it. **Why**: a Shaper Origin takes it for the design's own origin; without it, it takes the lower
left corner. So neither a file from the corner nor a sheet has one; a DXF, whose zero is read, neither.
