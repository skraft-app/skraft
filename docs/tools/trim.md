---
status: built
code: [crates/tools/src/tools/trim.rs, crates/tools/src/tools/kit/cut_plane.rs, crates/model/src/generators/]
---

# Trim

« Rogner » (the ribbon's « Remodeler » group, its section with « Trancher ») cuts parts by a
plane and keeps one side: OpenCutList's `SmartReshapeSliceActionHandler` in its « cut » mode,
its states, picking, previews and keys, made a tool of its own (why: [Slice](slice.md)). What it
makes is a [generator](../model/generators.md) keeping one slab: the part makes it itself, no
module, the part count unchanged ([Making and changing them](../model/generators.md#making-and-changing-them)),
the part following its source and its plane.

## The steps

The steps bar, as OCL's: the parts; the reference; the plane — these three the cut plane's,
as [« Trancher »](slice.md#the-steps) has them —; then the side kept.

- **The plane**: a click, or a distance typed, goes on to the side; a plane crossing no part
  is refused at once. Shift takes the last distance again (OCL's `@@last_cut_distance`), on the
  cursor's side. No spreading: one plane.
- **The side**: always one, the side of the plane the cursor is on — at first the one towards
  the reference, what the distance measured —, shown by an arrow from the plane; the part kept
  drawn as the kernel computes it, the rest hidden. The parts taken wholly on the side left,
  at any depth, are hidden too and erased with the trim (`removed`, OCL's
  `_get_removed_part_defs`): out of the module holding them — this occurrence of it, its
  modules made their own first, or all of them, by « Portée ». A click trims. Esc goes back to
  the plane.

## Trimming again

Right after it trims, the tool is the previous tool ([The previous
tool](interaction.md#the-previous-tool)): another distance typed trims again in its place,
from the parts and reference it trimmed, on the side kept (`TrimTool::done`; `Replays::play`
trims at once, the side not asked again). Shift then takes that distance.

## What it makes

`Operation::Generate`, one `Slice { frame, cuts: [At(d)], dropped: [k], reuse: false }` per
part crossed, in the part's axes, `dropped` the slab of the side left; `removed` the parts
erased, `kept` the others taken (twins: [Twins](../model/twins.md)). « Portée » as « Trancher »'s. The history
says « Rogner ».

**Refused**: a plane crossing no part (« Le plan ne traverse aucune pièce »), three points
making no plane.

## Editing the trimming

A double-click on the part opens it; in it, a double-click on its generated body opens its
menu: **« Modifier le rognage »** opens the generator with « Rogner » at rest (no pick step),
its source in the stead of the part, its plane shown with the measure across the source and
the arrow of the side kept beside it. A distance typed applies at once, on the same side; a
click on the plane takes it again to move it, then to the side; a face of the source, or an
arrow, takes another reference. Esc steps back, then leaves it; a click off the grey box or
Enter applies the changes in one step ([In the editor](../model/generators.md#in-the-editor)).
