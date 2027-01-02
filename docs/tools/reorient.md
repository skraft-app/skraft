# Reorient

« Réorienter » gives the part or module clicked new axes, after OpenCutList's SmartAxes. Nothing
moves in the world ([decision 0054](../decisions/0054-changing-a-components-axes.md),
[A part's axes](../model/data-model.md#a-parts-axes)). The change reaches every occurrence of the
component; a module's parts keep their own axes. A part a generator made (a panel, a slab) keeps
the axes given through its generator's changes, the generator reading them from the part
([decision 0085](../decisions/0085-generators-keep-their-frames.md)).

## Modes

The bar's « Mode », saved with the tool; Tab goes to the next.

- **Longueur ↔ Largeur**: a quarter turn about blue, clockwise seen from the front; the other
  modifier (Command on macOS, Alt elsewhere) held turns it the other way.
- **Face ↔ Dos**: a half turn about red.
- **Adapter**: blue on the normal of the flat face aimed at, red on its side within 8 pixels of the
  cursor, else its longest side (the nearest to the current red on a tie), the face on green's
  side. The other modifier (Command on macOS, Alt elsewhere) held reverses red. The origin stays. A
  slanted face gives oblique axes; a curved one is refused. Shift pressed over a face holds it with
  its target, as OpenCutList's locked picker: red then goes along the straight line under the
  cursor anywhere (an edge of another part, a guide line, an axis) when it lies in the face's
  plane, else along the face's side aimed at as before. Only lines are aimed at: no point is
  inferred, so none is tracked.
- **Origine**: the point inferred under the cursor becomes the origin, an outline's corner included.
  Shift pressed over a target holds it, as OpenCutList's locked picker: the origin then goes on
  any point inferred, on another part or in space. The click, or Shift released, lets it go.

## What it shows

As SmartAxes, the tool shows the target **as it is**: highlighted with the other occurrences of its
component, its axes, a white arrow along its length on its back (dashed, hidden when behind) and
on its front, its box dotted. A tooltip gives its name, material and size, and how many occurrences the change reaches.

A part bent from a sheet is read laid flat, as the parts list reads it
([Bent parts](../ui/parts-list.md#bent-parts)): its size, its arrows and what a swap or a half turn does follow
the way the sheet lies in the part's axes (`Flat::lie`), not its box. A part standing on its edge therefore has
its arrows on its two faces.

The parts list draws the same white arrows on the parts of its row hovered (`reorient::draw_lengths`), and
swaps or turns a part's axes without the tool ([Orientation](../ui/parts-list.md#orientation)).

What a click would give is drawn over that, in magenta:

- **Longueur ↔ Largeur**: a small curved arrow in the corner of the face towards the eye, from
  the side the arrow points at to the side it will point at. It leaves the corner when the face
  is too small on screen to hold it.
- **Face ↔ Dos**: a ring about red at the arrow's tip, with two heads: a half turn has no
  direction.
- **Adapter**: the face and the edge aimed at, the new front arrow filled, the new box dashed and
  the new axes. A guide line or an axis aimed at is highlighted as the tape's: a guide in
  magenta, an axis bolder in its colour along all it shows. The current axes are left out, as in
  OpenCutList.
- **Origine**: the axes at the point aimed at.

## Why

- **The other modifier reverses red**, where OpenCutList uses Ctrl / Option: that key already holds
  the tree's parent level ([Selection](selection.md)).
- **A turn seen edge on is opened a little**: true to the axes it would flatten into a line, in
  the top view above all for the ring.
- **Axes already right are a message**, not an empty step in the history.
