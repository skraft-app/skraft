# Flat files are laid out line by line: a layer's name, its stroke, its fill

- Status: accepted (2026-12-23; built)
- Design: [DXF and SVG files of a part](../io/flat-export.md), [Export Flat](../tools/export-flat.md),
  [Presets and action boxes](../ui/presets.md)
- Makes point 8 of [0094](0094-a-part-projected-its-machinings-read-on-the-final-shape.md) precise:
  the plain table first, its conditions later

## Context

The 3D tool writes fixed layers in fixed colours. The cutting diagrams are to be written as
DXF and SVG too, and must not have a second layout of their own. Each machine and each CAM wants
its layers named its way, and some read the colours: a Shaper Origin takes the kind of cut from
an SVG's stroke and fill. OpenCutList answers with a stroke and a fill per kind of line, its layers'
names fixed.

## Decision

1. **One layout for both exports** (`FlatLayout`): the part's file from the 3D tool, the sheet's from
   its cutting diagram. Its settings are the user's, kept in the preferences as the last used, with
   the « Préréglages » menu, apart for each format (`flat.dxf`, `flat.svg`): a DXF has no fill, an SVG no depth
   in Z. No preset for a given machine is shipped.
2. **A table, a row per kind of line**: written or not, the layer's name, the stroke's colour, the
   fill's colour, each colour possibly none.

   | Kind | Default name |
   |---|---|
   | Outline | `CONTOUR` |
   | Cutout (through, no bore) | `DECOUPE` |
   | Through bore | `PERCAGE_{diameter}_TRAVERSANT` |
   | Blind bore | `PERCAGE_{diameter}_{depth}` |
   | Pocket | `POCHE_{depth}` |
   | Shaped (slopes, countersinks, rounds) | `RELIEF` |
   | Part's text | `TEXTE`, not written |
   | Sheet, offcuts, cuts | the cutting diagram's only |

3. **A bore is neither a pocket nor a cutout**: another tool makes it. Its layer tells its
   diameter, a blind one's its depth too. A name without a variable puts them all on one layer.
4. **The default colours are today's**: strokes, no fill.
5. **Filled, what is deeper is drawn over**: the outline, the pockets and bores from the shallowest,
   what runs through last. A hole is seen by its own fill, as OpenCutList's.
6. **A DXF has no fill**, and its strokes take the nearest of AutoCAD's 255 indexed colours: true
   colours came with a later version than the one written.
7. **Beside the table**: the unit, and for a DXF the contours flat or at their depth in
   Z. The origin, the overflow and the side stay with each export: they are the part's or the
   sheet's.
8. **The tool's preview shows what is written**, in its own colours, read better on a part than the
   file's; a kind left out of the file is not drawn.
9. **The tool still writes on a click.** Its bar gains « Calques… », which opens the box. The
   format is chosen before: by the tool, one for each (« Exporter en DXF », « Exporter en SVG »), or in a
   diagram's export menu; never in the box.
10. **A name's variables are keys**, the same in every language, shown as badges in the app's.

## Alternatives considered

- **Ordered rules with conditions at once** (« a bore of 5 → `TOURILLON` »): what 0094 aims at, but
  a box harder to read for whoever only wants colours. They can come as rows added to the table.
- **A preset for each known machine**: to be kept in step with makers' software; the user's own
  presets do.
- **Blocks, a part each**, as OpenCutList's DXF: handy to move a part in a drawing program, not
  needed to machine it. Put off.
- **The format as an option** of one tool and its box, a preset holding both: fills show and go with
  it, and a preset made for an SVG sets a DXF up wrong.
- **A layout for each export**: two tables to keep alike by hand.
