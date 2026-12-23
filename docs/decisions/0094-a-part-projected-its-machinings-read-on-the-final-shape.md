# A part is projected exactly, its machinings read on its final shape

- Status: accepted (2026-12-23; discussed on 2026-12-23 over a throwaway trial; the
  projection, its machinings and the 3D tool with its DXF and SVG, built)
- Design: [Projection and machinings](../model/projection.md),
  [Bodies](../model/bodies.md#the-cut-list-reads-the-final), [Export](../io/export.md),
  [Cutting solvers](../model/packing.md)

## Context

Three needs ask for a part seen flat, with its depths: nesting (« Imbriqué »,
[0067](0067-presets-and-action-boxes.md)), a DXF or SVG for a 3-axis CNC, and a CAM of our own,
perhaps, later. OpenCutList has it (`CommonDrawingProjectionWorker`): SketchUp's faces made
polygons, sorted by depth, cut from the top down with Clipper, circles found again afterwards.

Three things it taught:

- **The face projected is chosen**: a standard view, or a face and an edge picked in the 3D view,
  the projection previewed in place (`SmartExportPart2dActionHandler`).
- **Some machinings must run over the part's edge.** A Cabineo is three overlapping bores Ø 15,
  the last one across the edge. Drawn as a volume of its own, a machining keeps its overflow; a
  STEP import or a shape flattened has lost it. The overflow OpenCutList computes (the pocket's
  open border thickened) has side effects.
- **Its layers are fixed**, where each CAM and each workshop wants its own.

Skraft's shapes are exact and their machinings already cut. SolidCore reads a body's faces
parallel to a plane as exact regions (`parallel_faces`) and has an exact boolean of planar
regions of lines, arcs and conics (`planar_regions_boolean`).

### The trial

On SolidCore as pinned (`4e4a075`), 2026-12-23:

- **A Cabineo** (Ø 15, 11.2 mm apart, 3.9 mm over the edge, 11 mm deep) cut by three cylinders,
  by one body, then written to STEP and read back: the same three bores each time, one
  overflowing. 150 more at random places, angles and overflows: three bores and an overflow
  found in each.
- **1 234 parts of 26 real files**: no projection failed. The volume check (point 6) holds on
  1 119; 110 have slanted or curved faces; 4 have undercuts; one is 1.2 mm³ off, unexplained.
  Machinings were refused on 22 of 2 468 sides: 14 pockets open all round, 7 overflows that
  would have bitten the part, 1 boolean failed. These files hold few bores (40): they prove the
  projection more than the bores.
- **Time**: 2 to 3 ms a part (median, both sides); 2.4 s a side for a board of 60 holes and 6
  Cabineos; 17 s at worst (1 753 faces). Each boolean ran against the whole part, one after
  the other.

## Decision

1. **One kernel task projects a solid in a frame** (a plane and its X direction). The six
   standard views are frames made from the part's axes; the 3D tool makes one from the face and
   the edge picked. The frame belongs to the export or the diagram, not to the part. Nesting
   takes the top or the underside.
2. **The final shape is the truth.** The projection is the outline, its holes, and the regions
   seen at each depth. A part modelled in one body, imported or flattened gives what the same
   part made of machinings gives, but for one thing: overlapping machinings are written apart
   only where they were drawn as bodies of their own (4).
3. **The machinings are data of their own**, knowing nothing of DXF: a kind (bore, pocket,
   outline), a depth, through or not, and for a bore its axis and diameter. Bores in the edges are
   in the list from the start, though a flat DXF may not state them. Files, and a CAM later,
   read this list.
4. **A machining has two traces**: the *part's*, what is missing in the final shape, and the
   *tool's*, what the tool runs over, overflow included, with where it comes from. The first
   source that holds gives the tool's:
   1. the **negative body**'s own footprint, when there is one, each body a cut of its own;
      drawn flush with the edge, its overflow is computed (3), the others' left as drawn;
   2. **the geometry left**: the circles the pocket's arcs lie on, when their discs, cut by the
      outline, are exactly the pocket. The discs whole, joined in one contour. (First built as
      a bore each, as the trial did: changed at the first use, since a Cabineo milled in one go
      could then not be asked for. Three circles are three bodies drawn.)
   3. **an overflow computed**, when asked for: the walls carried on past the edge along
      themselves, not the border thickened. A pocket open all round
      (a tenon's shoulder, a raised panel) has no wall to carry on: it runs over the whole
      outline, moved out by the overflow.
5. **A guard on every source**: the tool's trace never runs over material the final shape keeps
   at that depth. One that does is dropped for the next source; with none left, the part's
   trace stands and the machining is reported.
6. **What the projection misses is said**: a bore in an edge, an undercut, a slanted or curved
   face, read on the faces themselves. With none, outline × thickness less what both sides take
   away is the part's volume: the tests check it, the app need not measure it (150 ms on the
   trial's drilled board).
7. **Slanted and curved faces are projected exactly**, by their edges, a curved one first cut where
   it turns from the view; a round's depths alone come from its mesh. One that no plane cuts so is
   said missed (point 6), not approximated: its silhouette by the mesh would pair with no
   neighbour's border. None is given as a pocket of one depth.
8. **DXF is laid out by the user's rules**: an ordered list, the first that matches a machining
   (kind, diameter, depth, side) giving its layer, by a name with variables, and its drawing
   (circle, centre point, polyline). Beside it, the unit, Z flat or at depth, arcs kept or cut in
   segments, the origin, pockets cumulated or apart, the overflow. Kept as named presets
   ([0067](0067-presets-and-action-boxes.md)), a few given. SVG takes the same machinings.
9. **Nesting takes the outline joined with the tool's traces**, so that no overflow cuts into a
   neighbour. Its arcs are cut in segments outwards, never inside the part. **A part machined on
   both sides is nested on the side chosen for it**, with a warning naming the machinings left on
   the other: they need the part turned over.
10. **Speed is a condition**: under 10 ms for a usual part, under 100 ms for the trial's drilled
    board, off the UI thread, kept per shape and frame. The means to try: isolated holes
    recognised without a boolean, each region compared with its neighbours only.

**In steps**, each usable: the projection and its machinings, to the targets of point 10; the 3D
tool, with a plain DXF and SVG; the rules and the export from the parts list; nesting, with its
solver's own decision in `skraft-packing`; a whole sheet's DXF with its machinings.

## Alternatives considered

- **The machinings read from the negative bodies**: exact and named, but nothing for an import or
  a part modelled in one body. They remain the best source of the overflow.
- **OpenCutList's worker ported on polygons** (`i_overlay`): faster and tolerant, but it loses
  the arcs' centres, by which a Cabineo's bores are found again. Kept as a possible fallback
  where an exact boolean fails.
- **The outline from hidden lines** (SolidCore's `hlr`, the drawing's): lines, not regions, and
  no depths.
- **Fixed layers with a few options**, as OpenCutList: no CAM is aimed at, so none would suit.
- **A script to lay the DXF out**: any layout, but a language to learn, document and keep
  running; to see again if the rules fall short.
- **G-code**: tools, feeds and toolpaths are the CAM's.

## Consequences

- **A bore with no wall left is not found** without its body, and one through the edge is a
  notch of the outline: nothing says whether to drill it or cut it. Naming a machining by
  hand in the 3D tool may come later.
- **A faceted shape** (some SketchUp imports) has no arcs: they are to be fitted first, within a
  tolerance.
- **Joining the overflows to the outline wastes some material** in nesting; letting them overlap in
  the waste is the solver's, later.
- SolidCore converts and checks a DXF's entities; writing the file looks to be ours.
- Telling the machinings left on the other side costs its projection.
- A pocket open all round widens the part on the sheet by its overflow on every side.

## Open

- The targets of point 10, once the first step is measured.
