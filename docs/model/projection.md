---
status: under way (planar faces and cones along the view built; no export nor nesting uses it yet)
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
  (`clip`, facets within a micrometre of the arcs), and the higher of two is read at the centroid
  of what they share, a solid's faces never crossing; only those are cut, by SolidCore's exact
  boolean, or by the polygons themselves (a nanometre's grid) when every border is straight.
- **What the projection does not tell** is said (`Missed`): the curved faces neither along the view
  nor on a cone along it (a round), not projected yet; the area hidden (an undercut). With
  neither, nor a cross bore, the outline × the thickness less what both sides clear is the solid's
  volume.
- **The depths run from the solid's highest point**, a slope's or a curved face's edge as well as a
  flat face.
- **Cross bores**: the whole round holes not along the view (a dowel's in an edge), in the frame.

Not yet: the other curved faces. A solid with no face to project turned to the view is refused.

## Slanted faces

A slanted planar face is seen as a **slope** (`Slope`): its region, and its depth at each point (a
depth at the frame's origin, and what it gains along X and Y). Exact: the face is read in its own
plane and laid on the view's, an affine map, by its control points; an arc becomes conics, and a
conic that comes out round an arc again (a bore along the view through a slope, whose floor shares
the circle). A face of straight edges is laid by its corners, read from the record: a faceted
shape has thousands, each in its own plane.

A slope is no machining, having no depth of its own. Wholly deeper than a pocket's floor, it is in
the place that pocket clears; else the pocket's tool must spare it.

## Cones

A face on a cone along the view is turned one way all over: seen flat, it covers what its edges go
round, exactly, nothing sampled but the edges a boolean traced. It is a countersink, a chamfered
rim, a drill's tip, or standing, a pin's end (`Cone`: its region, its centre, the radii it runs
between, its depth by the radius).

- **Its edges**: a circle about the view, an arc; a line, a line; a curve traced by a boolean, by
  where it runs: on a bore's wall, the bore's circle; about the cone's axis, a circle; in a plane
  along the view (a countersink cut by the part's edge), a line. With any other, the face is
  missed.
- **A cone held as a spline**, as many STEP files hold them (half of one, even), is the one
  SolidCore proves it is (`analytic_label`).
- Like a slope, it is **no machining**: a countersunk hole is a bore of its own radius, the
  countersink told beside. But **a drill's tip**, a cone down to its apex, is the floor of its bore,
  whose depth is where the tip starts.

## Side by side

The regions seen lie side by side: a wall between two is one border, run once each way. `Tiling`
cuts the borders at each other's corners, pairs the pieces lying on one another, and gives what
any set of regions covers as the pieces without a twin inside the set, chained: exact, and
**without a boolean**. A piece with no twin at all is the part's edge: a machining with one is
**open**. The holes are tiles too, less the pieces standing in them. One **runs through** only if no
face turned away lies under it: else something not projected is in it (a dish, a slanted bore),
and it is covered.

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
- A hole through whose rims are rounded on both sides is seen as wide as its rounds, until they are
  projected (`Missed::faces` tells); rounded on one side, it is not given.
- A free curve shared by a slope and the floor under it (an oval pocket's in a slope) may be split
  differently on each: they are then not joined.
- A faceted shape's circles are polygons: its bores are pockets.
