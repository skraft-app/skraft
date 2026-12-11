# A panel's edges along a circular arc are exact

- Status: accepted (2026-12-10; discussed on 2026-12-10 over a trial and a drawing)
- Revised on 2026-12-11 (point 4): a concave arc's chords all on one plane, through its offset
  ends — through the arc's points, they crossed its cut's cylinder nearly tangent, a boolean of
  up to a second; a corner along an arc judged by its tangent, not its first chord.
- Design: [Paneling](../tools/paneling.md)
- Amends [0078](0078-generators-parts-made-from-a-source.md) point 33 (outlines along a curved
  face were its chords) and drops its alternative « Exact curved outlines »

## Context

« Panneauter » cuts a curved face of the source in facets, as OpenCutList's SketchUp mesh has
them, each bounding its planar neighbour square through their edge (0078, point 33). Tried on
a box with rounded vertical edges and on a cylinder, it showed three faults:

- **The look**: a panel's edge along a round is a run of chords, tens of faces (66 for a cap of
  a cylinder Ø 600), heavy to draw, to round, to machine and to list.
- **The cost**: the facets were most of a curved source's time (fixed apart: their mesh made
  in linear time, once per job).
- **A wrong outward panel**: each chord's square plane, nearly along the straight side the
  round leaves, bounds the panel along that whole side. A bottom lined outward after its sides,
  which has to run 18 mm under their edges, ran 11 mm at most on the short side, 0 at the
  rounds: the sides' edges were left uncovered.

A trial (2026-12-10) computed the panels with the chords bounding nothing and cut each round's
sector off with an exact solid: every boolean held, tangent junctions included; a cap of a
cylinder came out as 3 faces, its volume the exact one; the time was of the faceted solids'
order.

## Decision

1. **A circular arc of a face's outer loop bounds its panel exactly**, by a cylindrical or
   conical face, named by the curved face of the source across it (`Edge(tag)`, as a straight
   edge's), so that a round or an imprint over it holds. Other curves (ellipses, splines) are
   still cut in facets, as 0078 point 33 says.
2. **Its offset is its neighbours'**: a run of arcs between two straight edges of the loop is
   offset, out of the face, by what those edges' panel sides are: by the thickness where the
   panel runs under or over a neighbour's edge, by none where it stops on the face's outline,
   inward by the thickness where it butts against a neighbour inside the volume; the
   junctions are then without a step. With a mitre the sides' offset changes across the
   thickness, and the arc's edge is a cone following them. Decided on 2026-12-10, against the
   arc's own outline (a step back from the overhang to the arc) and against the thickness
   always (a step out where the neighbours do not overhang, and a cylinder's cap sticking out
   of the cylinder).
3. **Neighbours that disagree, or none**: a run whose two straight edges are offset unalike,
   or a loop of arcs only (a cylinder's cap), keeps the source's own outline, with no offset:
   a step at the end whose neighbour overhangs; a cap flush with its cylinder.
4. **How it is made**: OCL's algorithm runs as before, a convex arc's chords pushed out of
   reach (they bound nothing), a concave arc's all on the plane through its offset edge's ends at
   both levels (it holds the arc, meets the neighbours where the edge does, and crosses the
   cut's cylinder at a clear angle); a corner along an arc reflex or not by the arc's tangent,
   not by its first chord's turn; the polyhedron it gives is made
   a solid, then each arc cuts off what lies beyond its edge, between the two rays from its
   centre through its ends, by a boolean (`Difference`): a prism of that sector when the edge is
   square to the face (`extrude_region`), else the sector's profile turned about the arc's axis
   (`revolve`, a cone). At a concave run's end with a step, what lies past the neighbour's side,
   over that neighbour's edge, is cut off too. A face whose outline is one whole circle is the disc across
   the thickness, at once. A step, where there is one, lies on a ray, named as a zone.
5. **The tool's preview is the kernel's**: a panel along an arc is asked of the kernel
   (`Task::Panel`, as « Trancher » asks its slabs) and drawn once made; the others are drawn at
   once, as before.

## Alternatives

- **The facets, as OCL's** (0078 point 33): the faults above.
- **The face's whole outline extruded**, intersected with the panel: cuts an outward panel's
  overhang along its straight edges too.
- **The arc's own outline**, the overhang stopping square where the round starts (a step):
  drawn and set aside, the step showing at every round.
- **The arc offset by the thickness always**: a step out where the neighbours do not overhang.
- **The panel's whole shape by booleans** (the alternative of 0078): OCL's joints and corner
  yields are kept, the booleans only cut the arcs.

## Consequences

- A panel along a round costs a cutter and a boolean per arc (measured: a cutter 6 to 14 ms, a
  difference 3 to 52 ms; a top with four rounds about 100 ms, its faceted polyhedron 5 ms); a
  cylinder's cap, made at once, 5 ms against 20. Its solid has a few faces instead of tens:
  lighter to draw and to work on afterwards.
- The panels of a curved source change shape (exact arcs, outward overhangs whole): no format
  change, the parameters stored are the same; a document reopened computes its panels again.
- Ellipses and splines keep the facets and their outward fault, until a curve other than an arc
  is offset the same way.
