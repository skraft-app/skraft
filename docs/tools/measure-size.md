---
status: built
code: [crates/tools/src/tools/measure_length.rs, crates/tools/src/tools/measure_size.rs, crates/tools/src/tools/kit/taken.rs, crates/tools/src/tools/kit/total.rs, crates/tools/src/tools/kit/sweep.rs, crates/tools/src/measured.rs, crates/tools/src/editor/measures.rs, crates/kernel/src/measures.rs]
---

# Measure length, area and volume

Three tools of the « Mesurer » group, with no shortcut, measure what exists in the model:

| Tool | Takes | Says |
|---|---|---|
| `MeasureLength` (« Mesurer une longueur ») | Edges | Their length, or a face's perimeter |
| `MeasureSurface` (« Mesurer une surface ») | Faces, or whole parts | Their area |
| `MeasureVolume` (« Mesurer un volume ») | Parts, modules, an open part's bodies | Their volume, and their mass when their materials have a density |

The [tape measure](tape-measure.md) measures from one point to another instead. Nothing these tools
measure is saved, and a measure does not change the model.

## One total, at the center

The view shows one label: the total of everything taken, with the number of elements when there are
several. It is at the center of the box around them (`kit/total.rs`). When that point is outside
the part of the view that the panels leave free, the label moves to the nearest visible point.

Nothing is said about what is under the cursor, which is only tinted. **Why**: next to the total of
several elements, a second number that follows the cursor was read as the result.

Each measure is written with its unit, chosen for its size (`Units::measured_length`, `area`,
`volume`). A length is in the model's unit below one meter and in meters from there, or in feet from
ten feet in an imperial model. **Why**: a total can be much longer than any part, and it is read,
not typed back into a field.

A perimeter is never written next to an area. **Why**: it is a length, so it has its own tool.

Length and area are magenta, as in the other measuring tools, and paler under the cursor. Volume
uses the selection's blue over the whole solid (`Mark::Measured`), without the selection box.
**Why**: a box around the parts suggested that the box was being measured.

## Edges and faces

Edges and faces are not a selection, so the tool keeps them itself (`kit/taken.rs`). A click takes
what is under the cursor and drops the rest. Shift adds it, or removes it when all of it is already
taken. A drag takes what it passes over. With Shift, the first element it meets decides whether the
drag adds or removes. Esc cancels the drag, then clears the measure. An element is dropped as soon
as its solid changes.

## Length

- **Near an edge**, a click takes the edge and the edges that continue it tangentially
  (`tangent_chain`, shared with [Round](rounds.md)). It follows smooth edges too, which Round leaves
  out.
- **On a face**, it takes the whole contour, holes included (`Solid::face_contour`). The seam of a
  cylinder is not part of it.
- **A drag** takes only the edges it crosses. **Why**: it has to cross faces to go from one edge to
  the next.

Each edge counts once, even between two faces that are both taken. **Why**: the total is the length
of what is drawn in magenta. Two parts that touch each keep their own edge.

The label says « Périmètre » when the edges taken are exactly the contour of one face, however they
were taken.

**Known limit**: one edge of a tangent chain cannot be measured alone. Round uses Shift for that,
but Shift adds here.

## Area and volume of parts

Parts, modules and bodies are the shared selection, taken by the `Picker` with its rectangle and its
tree drop-up ([Selection](selection.md)). What was selected before the tool started is measured at
once. When the tool is left, a selection made in it is let go (`Tool::lets_go`), and one that was
there before and has not changed is kept. **Why**: it is not drawn as a selection, so finding it
selected afterwards was a surprise.

The area tool starts on faces. Its scope offers « Contexte », « Pièces » and « Faces »
([Faces](selection.md#faces)). Hidden parts are not counted.

## The measures

The kernel computes them exactly, in the background, and keeps them with each solid
([Measures](../model/kernel.md#measures)). `Measured::total` adds them up, and it is the only place
that does. The tools use it, and so does the entity info card, which gives the volume and mass of
the part or module selected. A mass is given only when every part has a density.

The label appears once every measure is known. If that takes long, it says that the measure is under
way. If the kernel cannot measure one of the solids, it says so and gives no partial total.
