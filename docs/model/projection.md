---
status: under way (built, written as DXF and SVG, drawn on the cutting diagrams; nesting does not use it yet)
code: [crates/kernel/src/projection/, crates/kernel/src/clip.rs, crates/kernel/tests/kernel/projection.rs]
---

# Projection and machinings

A solid seen flat along a direction: its outline, the regions seen at each depth, and the
machinings read on them. For the [DXF and SVG files](../io/flat-export.md) of a CNC, nesting and a CAM later. Decision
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
- **What the projection does not tell** is said (`Missed`): the faces it could not
  project (see [Curved faces](#curved-faces)); the area hidden (an undercut). With neither, nor a
  cross bore, the outline × the thickness less what both sides clear is the solid's
  volume.
- **The depths run from the solid's highest point**, a slope's or a curved face's edge as well as a
  flat face.
- **Cross bores**: the whole round holes not along the view (a dowel's in an edge), in the frame.

A solid with no face to project turned to the view is refused.

## Slanted faces

A slanted planar face is seen as a **slope** (`Slope`): its region, and its depth at each point (a
depth at the frame's origin, and what it gains along X and Y). Exact: the face is read in its own
plane and laid on the view's, an affine map, by its control points; an arc becomes conics, and a
conic that comes out round an arc again (a bore along the view through a slope, whose floor shares
the circle). A face of straight edges is laid by its corners, read from the record: a faceted
shape has thousands, each in its own plane.

A slope is no machining, having no depth of its own. Wholly deeper than a pocket's floor, it is in
the place that pocket clears; else the pocket's tool must spare it.

## Curved faces

A curved face **turned one way all over** covers, seen flat, exactly what its edges go round: its
region needs its edges alone. Its display mesh tells which way it is turned, and that it is not
folded over itself.

- **One turned both ways is first cut where it turns** (`split_faces`): a cylinder not along the
  view, by the plane through its axis; a ball, a ring lying flat, by the plane of its middle. A
  half-rounded edge, a dowel lying down are then seen to their silhouette. The other surfaces (a
  cone or a ring askew, a free one) turn along no plane: those turned both ways are **missed**.
- **Its edges**: a line, a line; a circle about the view, an arc; one seen at a slant, conics; a
  curve traced by a boolean, by where it runs: on a bore's wall, the bore's circle; about the
  face's axis, a circle; in a plane along the view (the part's edge), a line. A free curve is
  projected by SolidCore, or, when it cannot, by cubics through 33 of its points, of its tangents.
- **A surface held as a spline**, as many STEP files hold them, is the one SolidCore proves it is
  (`analytic_label`).

A **round** (`Round`) is any such face but a cone along the view: its region, its shallowest and
its deepest, those two by its mesh, so near. It is no machining, but **a bowl**, its rim its
highest all round, is the floor of the bore it ends (a ball-nosed cutter's).

**Why** not the silhouette by the mesh: its chords would stand in the outline, and their borders
would pair with no neighbour's.

**Cost**: a cut takes 2 to 900 ms, by the plane; a mechanical part of 200 to 300 faces with dozens
of rounds, 1 to 6 s a side.

## Cones

A face on a cone along the view is turned one way all over. It is a countersink, a chamfered
rim, a drill's tip, or standing, a pin's end (`Cone`: its region, its centre, the radii it runs
between, its depth by the radius).

Its depths are exact. Like a slope, it is **no machining**: a countersunk hole is a bore of its
own radius, the countersink told beside. But **a drill's tip**, a cone down to its apex, is the
floor of its bore, whose depth is where the tip starts.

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
on 1 234 parts of real files, a side takes 0.2 ms (median), 36 ms at the 99th percentile,
one file of mechanical parts apart (120 ms, median).

## Machinings

A **machining** is a place cleared to one depth, whatever is deeper inside it: a counterbore and
the hole at its bottom are two. A place with no floor of its own at a depth is a deeper
machining's. It is made of:

- **Bores**: round holes along the view, each running past the edge or not. One when its walls
  lie on one circle whose disc, cut by the outline, covers exactly the place; several, or one
  beside a pocket, when each was drawn as a body of its own.
- **Pocket**: any other, overlapping bores in one shape among them.

### Its cuts

Beside its **trace** (what is missing in the part), a machining has its **cuts**, what its tool
runs over: **one for each body drawn**, one alone when no body tells. Each says where it comes from
(`ToolSource`).

**By the bodies**: those reaching from the top to its floor (or past), when their footprints, cut by
the outline, cover exactly the place. A body moved since, or cutting only a part of it, does not.
Those going deeper count in the comparison but are cuts of the deeper machining only. Each cut is:

1. its body's footprint (`Body`), its overflow the one drawn;
2. when it is drawn flush with the edge, the same with its sides along the edge moved out by the
   overflow asked for (`Walls`, below): the other bodies of the place stay as drawn.

**Else by the shape**, the first of these that holds:

1. for a closed one, its own trace (`Trace`);
2. the whole discs of the circles its walls lie on, joined in one contour of exact arcs (`Arcs`);
3. for an overflow asked for, its trace with its open sides moved out by it (`Walls`).

Sides are moved out with the walls carried on along their line or circle
(`profile::offset_sides`); open all round, the whole outline is moved out, what stands in the
middle spared. Kept only if it runs over nothing more of the part: else the cut stays unmoved,
`Refused`.

**Why** a contour a body: three overlapping bores (a Cabineo) are drilled one by one or milled in
one go, and only the one drawing knows which. Drawn as three bodies they are three circles; as one
body or grouped into a composition, or in a shape that lost its bodies (a STEP file, a part
flattened), one contour. Finding the circles again in one shape would leave no way to ask for the
other.

**Why** the bodies are compared with the final shape rather than trusted: the shape is what the
part is; a body may be shared, moved, or cut by another.

## Limits

- A bore leaving no wall is known by its body only; one through the edge is a notch of the
  outline.
- Around a face missed, the outline and the machinings may be wrong: a hole through may be seen as
  wide as its rims (`Missed::faces` tells).
- A free curve shared by a slope and the floor under it (an oval pocket's in a slope) may be split
  differently on each: they are then not joined.
- A faceted shape's circles are polygons: its bores are pockets.
