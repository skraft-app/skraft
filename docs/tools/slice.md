---
status: built
code: [crates/tools/src/tools/slice.rs, crates/tools/src/tools/kit/cut_plane.rs, crates/kernel/src/slab.rs, crates/model/src/generators/]
---

# Slice

« Trancher » (the ribbon's « Remodeler » group, its section with « Rogner ») cuts parts by
parallel planes, every slab kept as a part. What it makes is a **generator**
([Generators](../model/generators.md)): each part sliced becomes a module « Tranchage#n »
holding the slabs, which follow their source and their planes. The interaction is OpenCutList's
`SmartReshapeSliceActionHandler`'s in its « slice » mode, its states, picking, previews and keys
(a ported tool copies its interaction); what OCL does not have is the history. OCL's « cut »
mode, one side kept, is a tool of its own, [« Rogner »](trim.md).

**The cut plane** (`cut_plane.rs`, `CutPlane`) is what the two tools share: the pick, the
reference, the plane, the generator open at rest and their drawings; each tool keeps the steps
past the plane, its texts and what it makes, with no test of a mode. **Why** two tools and not
OCL's mode: their results differ in kind — a module of slabs, the part counted again, against
the part itself shortened — and so do their steps (a spreading here, a side there); switching
from one to the other in one tool was odd, and opening a cut again offered to turn it into a
slicing.

## The steps

The steps bar, as OCL's: the parts; the reference — one step, or one per point and one to
validate them by three points —; the plane. The first three are the cut plane's, « Rogner »'s
too.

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
  each end, its length written on it, centred on the plane drawn. A click slices.

## Spreading the planes

The measurements box takes more than a distance, over the selection's
extent from its end nearest the reference (OCL's `_set_distribution`):

- **`5x`**: five planes, **`/5`**: five pieces;
- **spacings** `600;` the first pieces, `;300` the last, the others sharing what is left;
- **Shift with + / −**: one plane more or fewer.

A click or Enter slices. A spreading over **one part** is kept as its rule — each cut a share of
the part's extent plus an offset —, so a top stretched keeps equal slats; over several parts,
the planes where they are. The measure then runs the whole selection, a dot at its ends and at
each plane.

## Slicing again

Right after it slices, the tool is the previous tool ([The previous
tool](interaction.md#the-previous-tool)): another value typed — a distance, `5x`, `/5`,
spacings — slices again in its place, from the parts and reference it sliced
(`SliceTool::done`, the tool as it was, its parts kept: `CutPlane::kept`); a distance after
planes spread makes one plane, planes spread are sliced at once (`Replays::play`). The next
slicing keeps what was typed last.

## What it makes

`Operation::Generate`, one `Slice { frame, cuts, dropped, reuse }` per part crossed, in the part's
axes: `frame` its planes' frame (`frame_across`, Z along their normal), `cuts` its planes as
bounds along Z (`At`, or `Extent` for a spreading), `dropped` empty: every slab kept
(« Rogner » drops one).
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
slice (the plane picked again, distances, spreadings, the reference by a face of the source or
the arrows). The tool is read from the generator (`generator_tool`): « Trancher » when it keeps
every slab, « Rogner » when it drops one. Esc steps back to the reference, then leaves it; a click off the grey
box or Enter applies the changes in one step ([In the editor](../model/generators.md#in-the-editor)).
**« Éditer la pièce source »** opens the source, its bodies edited as a composition's.

## Equal slabs

**« Réutiliser les pièces »** (an option of the tool, on by default; OCL's « réutiliser la
définition »): the slabs of one part equal to each other share **one part**, placed once for
each — a board in `/4` gives one part four times in the parts list. Equal by a motion only,
never mirrored (OCL's): a slab that is not its own mirror image is another part to make. The
kernel compares them on their B-reps, curved faces included (`Solid::congruent_to`).

- **When the slicing is made or changed** (« Modifier le tranchage »), the slabs there already
  too: a cut changed to `/4` gives one part. Only parts **as made** share: a slab given a round,
  a body, a covering, its own material, finish, properties or notes keeps its part.
- **A change of the source** never groups them: a slab no longer equal to the others gets a part
  of its own, and stays so.
- **The parts left are numbered again**, in order, from the first number free for all
  (« Plateau#1 », « Plateau#2 »…: OCL's), a part renamed otherwise keeping its name.

Where the model keeps it: [Generators](../model/generators.md#recomputing),
[0078](../decisions/0078-generators-parts-made-from-a-source.md) points 39 and 40.
