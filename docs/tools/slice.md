---
status: built
code: [crates/tools/src/tools/slice.rs, crates/tools/src/tools/cut_plane.rs, crates/kernel/src/slab.rs, crates/model/src/generators.rs]
---

# Slice

« Trancher » (the ribbon's « Remodeler » group, after « Réorienter ») cuts parts by parallel
planes: every slab kept as a part (« Trancher » mode), or one side only (« Couper »). What it
makes is a **generator** ([Generators](../model/generators.md)): each part sliced becomes a
module « Tranchage#n » holding the slabs, each part cut stays itself, shortened; both follow
their source and their planes. The interaction
is OpenCutList's `SmartReshapeSliceActionHandler`'s, its states, picking, previews and keys
(a ported tool copies its interaction); what OCL does not have is the history.

## The steps

The steps bar, as OCL's: the parts; the reference — one step, or one per point and one to
validate them by three points —; the plane; then, cutting, the side kept.

- **The parts**: as the copy tools pick ([Selection](selection.md)): the selection, else a click
  on a part or a module (every part under it); Shift adds, a drag selects in a rectangle.
- **The reference**, by the option « Référence »:
  - **« Face »**: a face anywhere in the model, its plane; its outline drawn in magenta, 2 px,
    a little towards the eye so that it reads over the part's edges, dashed where hidden.
  - **« 3 points »**: each point clicked on what the inferences give; from the first, the plane's
    trace drawn, from two the triangle with its three sides alike (OCL's). The arrows lock the
    next point on an axis through the last (↓ unlocks it). The third point validates the plane.
  - **The arrows** (→ red, ← green, ↑ blue, in the axes chosen by « Axes ») take instead the end
    of the selection's box along that axis nearest the cursor; ↓ goes back to the plane picked.
- **The plane**: parallel to the reference at the cursor's distance, inferred on the model, or
  the distance typed. The measure from the reference to the plane is drawn dotted, a dot at
  each end, its length written on it, centred on the plane drawn. A click slices, or, cutting,
  goes on to the side. Shift, cutting, takes the last distance again.
- **The side** (« Couper »): always one, the side of the plane the cursor is on, shown by an
  arrow from the plane; the part kept drawn as the kernel computes it, the rest hidden. The
  parts taken wholly on the side left, at any depth, are hidden too and erased with the cut
  (`removed`, OCL's `_get_removed_part_defs`): out of the module holding them — this occurrence
  of it, its modules made their own first, or all of them, by « Portée ». A click cuts.

## Spreading the planes

In « Trancher » mode, the measurements box takes more than a distance, over the selection's
extent from its end nearest the reference (OCL's `_set_distribution`):

- **`5x`**: five planes, **`/5`**: five pieces;
- **spacings** `600;` the first pieces, `;300` the last, the others sharing what is left;
- **Shift with + / −**: one plane more or fewer.

A click or Enter slices. A spreading over **one part** is kept as its rule — each cut a share of
the part's extent plus an offset —, so a top stretched keeps equal slats; over several parts,
the planes where they are. The measure then runs the whole selection, a dot at its ends and at
each plane.

## What it makes

`Operation::Generate`, one `Slice { frame, cuts, dropped }` per part crossed, in the part's
axes: `frame` its planes' frame (`frame_across`, Z along their normal), `cuts` its planes as
bounds along Z (`At`, or `Extent` for a spreading), `dropped` the slabs not kept (cutting: the
other side). Cutting keeps one slab: the part makes it itself, no module, the part count
unchanged ([Making and changing them](../model/generators.md#making-and-changing-them)).
**« Portée »** (the other modifier switches it, OCL's « make unique »): this occurrence only,
the others keeping the whole part (a part placed elsewhere too copied first), or all of them.
Occurrences of one part sliced alike are **twins**: one generator for them, as OCL's twin
groups; the parts taken that no plane crosses keep their shape ([Twins](../model/twins.md)). The slabs are kernel tasks
([Recomputing](../model/generators.md#recomputing)); those the preview computed are taken as
they are.

**Refused**: a plane crossing no part (« Le plan ne traverse aucune pièce »), more pieces than
the extent holds, a divisor below 2, three points making no plane.

## Editing the slicing

A double-click on a slab opens it; in it, a double-click on its generated body opens its menu:
**« Modifier le tranchage »** opens the generator with « Trancher » at its last step (no pick
step), its source in the stead of the slab, the other slabs hidden, its planes shown as they
slice (the plane picked again, distances, spreadings, the side, the reference by a face of the
source or the arrows). Esc steps back to the reference, then leaves it; a click off the grey
box or Enter applies the changes in one step ([In the editor](../model/generators.md#in-the-editor)).
**« Éditer la source »** opens the source, its bodies edited as a composition's.

Not yet: OCL's « réutiliser la définition », equal slabs of one part sharing one part.
