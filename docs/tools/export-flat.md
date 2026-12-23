---
status: built
code: [crates/tools/src/tools/export_flat.rs, crates/tools/src/tools/kit/face_aim.rs, crates/tools/src/editor/mod.rs, apps/skraft/src/app/frame.rs, apps/skraft/src/workspaces/common/viewport/options.rs]
---

# Export Flat

« Exporter à plat » shows a part seen flat from the face aimed at, over the part itself, and
writes it as a DXF or an SVG on a click. After OpenCutList's `SmartExportPart2dActionHandler`. What
is read of the part: [Projection and machinings](../model/projection.md); what is written:
[DXF and SVG files of a part](../io/flat-export.md).

## Aiming

- **The face under the cursor** gives the side seen: any planar face, of a part at any depth, not
  the six standard views only. A curved one is refused, said by the pointer and on a click.
- **X runs along the part's length** laid on the face, its width on a face across the length; along
  the face's side within 8 pixels of the cursor, when there is one. The other modifier (Command on
  macOS, Alt elsewhere) held reverses it.
- **Shift pressed holds the face**: X is then taken along any straight line in its plane, another
  part's edge, a guide or an axis. Shared with « Réorienter »
  ([The tools' kit](kit.md#planes)).
- **A part placed mirrored** is seen as it stands: its file is the mirrored part's.

## What it shows

Asked of the kernel as the aim changes (`Preview::projection`, `Editor::update_projection`), the
last 16 kept, so that going back to a face shows it at once, until the tool is left or the
document changes: they hold their parts' solids. A part that takes long shows a wait
mark on its face.

| Drawn | Look |
|---|---|
| The outline, at the part's highest point | blue |
| What runs through, on the underside | violet |
| What is cleared, at its depth | light blue |
| Slopes, countersinks, rounds, along themselves | light blue, dotted |
| An overflow drawn, or found from a bore's circle | magenta, dashed |
| An overflow computed | orange, dashed |
| Faces not read | red |
| The file's origin and axes; its extent | red and green arrows; dashed box |

**The cuts are drawn as written**, each contour whole: what is seen is the file. **Why** at their
depth and not laid on the face: a depth read wrong is seen at once.

**A kind of line the file leaves out is not drawn** ([The layers](../io/flat-export.md#the-layers)). The
colours are the tool's own, whatever the file's: a white fill or no stroke would not read on a part.

A tip names the part and its side, its size so seen, its bores, pockets and cutouts, then what the
file leaves out: faces not read, an undercut, bores in the edges, an overflow refused.

## Options

In the option bar, remembered; Tab turns the format.

| Option | Key | |
|---|---|---|
| « Format » | `format` | `dxf` or `svg` |
| « Origine » | `origin` | The outline's lower left corner, or the part's origin |
| « Débord calculé » | `overflow` | How far an open pocket whose overflow is not drawn is carried past the edge; 0: none. Typed too. A negative one is refused (`Tool::option_refused`) |

« Calques… » (handle `option:layers`), last in the bar, opens the box of the file's layers; its
« Format » is the bar's, which it sets when applied (`Editor::flat_format`, `set_flat_format`), the
rest is `Editor::set_flat_layout`, from the preferences.

## The click

`Command::ExportFlat` writes the file at once when the preview's projection is known. Otherwise it
asks for its own, kept by its job: the cursor may go on elsewhere; the same
file clicked again meanwhile is not asked twice. The app then opens the
system's save panel (a download on the web), as for the other exports. The name offered is the
part's and its side, « Pièce#1 - DESSUS.dxf », the part's alone for a slanted face. The tool stays.

**Why** no box at the click: what depends on the part is in the bar, and what it changes is seen on
the part; the layers are set once for a machine, in a box of their own.
