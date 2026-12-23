---
status: under way (flat faces built, in the kernel only; no export nor nesting uses it yet)
code: [crates/kernel/src/projection/, crates/kernel/src/clip.rs, crates/kernel/tests/kernel/projection.rs]
---

# Projection and machinings

A solid seen flat along a direction: its outline, the regions seen at each depth, and the
machinings read on them. For nesting, the DXF and SVG files of a CNC, a CAM later. Decision
record: [0094](../decisions/0094-a-part-projected-its-machinings-read-on-the-final-shape.md).

`Task::Project { solid, projection }` gives an `Output::Projection`; `Solid::project` is the same
at once. The task holds a **frame** (seen from its Z, laid on its X and Y: a standard view's or a
picked face's alike), the **overflow** asked for, and the part's **machining bodies**, if any. A
solid that cannot be projected fails its own output, not the job.

## What is read

- **The final shape alone**: SolidCore's faces across the view (`parallel_faces`), as exact
  regions of lines, arcs, conics and splines (`Region2`), each with its level.
- **What a higher face hides is cut off it.** Polygons tell which faces are really under another
  (`clip`, facets within a micrometre of the arcs); only those are cut, by SolidCore's exact
  boolean.
- **What the projection does not tell** is said (`Missed`): the faces neither across the view nor
  along it (a chamfer, a round), not projected yet, so that the outline may lack what they cover;
  the area hidden (an undercut). With neither, nor a cross bore, the outline × the thickness less
  what both sides clear is the solid's volume.
- **Cross bores**: the whole round holes not along the view (a dowel's in an edge), in the frame.

Not yet: slanted faces projected exactly, curved ones from their mesh. A solid with no flat face
across the view is refused.

## Side by side

The regions seen lie side by side: a wall between two is one border, run once each way. `Tiling`
cuts the borders at each other's corners, pairs the pieces lying on one another, and gives what
any set of regions covers as the pieces without a twin inside the set, chained: exact, and
**without a boolean**. A piece with no twin at all is the part's edge: a machining with one is
**open**. The holes through are tiles too, once found.

**Why**: a boolean of planar regions builds two B-reps; one against a board drilled 60 times
takes 80 ms, two discs 5. The board of the decision's trial took 2.4 s a side with them, 23 ms so;
on 1 234 parts of real files, a side takes 0.2 ms (median), 20 ms at the 99th percentile.

## Machinings

A **machining** is a place cleared to one depth, whatever is deeper inside it: a counterbore and
the hole at its bottom are two. A place with no floor of its own at a depth is a deeper
machining's. Its **kind**:

- **Bores**: the circles its walls lie on, when their discs, cut by the outline, cover exactly the
  place. One circle, or several overlapping (a Cabineo's three), each running past the edge or
  not. A wall straight, or bulging in, is no bore's: a rounded pocket, a slot are pockets.
- **Pocket**: any other.

### The tool's trace

Beside its **trace** (what is missing in the part), a machining has its **tool's** (what is run
over). A closed one's is its own. An open one's is the first of these that holds (`ToolSource`):

1. **the bodies'**: the footprints of the machining bodies reaching from the top to its floor (or
   past), when, cut by the outline, they cover exactly the place. A body moved since, or cutting
   only a part of it, does not;
2. **the arcs'**: its bores' whole discs;
3. **the walls'**, for an overflow asked for: its open sides moved out by it, its walls carried on
   along their line or circle (`profile::offset_sides`); open all round, the whole outline is
   moved out, what stands in the middle spared. Kept only if it runs over nothing more of the
   part;
4. **its own trace**, `Refused` when an overflow was asked for.

**Why** the bodies are compared with the final shape rather than trusted: the shape is what the
part is; a body may be shared, moved, or cut by another.

## Limits

- A bore leaving no wall is known by its body only; one through the edge is a notch of the
  outline.
- A faceted shape's circles are polygons: its bores are pockets.
