# A solid seen closely is drawn from a finer mesh

- Status: accepted (2026-12-16; built)
- Design: [Display](../render/display.md#tessellation)

## Context

A solid's display mesh stands 0.1 mm at most off its exact surfaces, no facet turning more than
20° ([Tessellation](../render/display.md#tessellation)), whatever the view: one mesh per solid,
meshed once ([0004](0004-part-mesh-as-instanced-rendering-unit.md)). Seen closely, its facets
show, and a line drawn exactly — a body's profile, sampled finely — runs off its edges, which are
the mesh's polylines.

Three ways were tried and measured (2026-12-15 and 16, `bench_mesh_chord`,
`bench_render_step`):

- **The profile sampled as the mesher samples an edge.** As many segments, but the points slide
  along the arc: SolidCore halves each edge in its own parameter (an arc by angle, or rational),
  which the profile alone does not tell. Seen closely, two polygons crossing.
- **The lines follow the zoom, not the faces**: the arcs of the edges drawn on their circles in
  the shader, in 1 to 8 pieces chosen per mesh and per frame, the profile sampled to a quarter
  pixel. Edges and profiles then run on each other, for +4 to +12 % of a frame on Cruise. But the
  faces keep their facets: an arc bowing away from the eye sinks behind them, and the gap
  between a smooth line and a faceted silhouette grows with the zoom — a limit of the approach,
  not a bug.
- **A finer mesh everywhere**: at 0.02 mm, ×1.6 to ×2.7 the triangles of curved models (ZeRotor
  206 k → 556 k), the gap only put five times further.

SolidCraft, on the same kernel, refines by the view (its `crates/ui-egui/src/display_lod.rs`,
its issue #1320): a body seen closely is meshed again, finer, off the interface's thread, and
drawn from that mesh, faces and edges alike.

## Decision

1. **A reference mesh and display tiers.** Each solid keeps its mesh at 0.1 mm / 20°, the
   *reference*: what tools infer on, what picks, what the drawing's hidden lines, the section
   cuts, the exports and the stretch previews read. It is also tier 0 of the display. Tier `k`
   (1 to 4) halves the chord `k` times and divides the angle by √2 `k` times (a sag goes with the
   square of the angle): 0.05, 0.025, 0.0125, 0.00625 mm. **Display only**: a tier changes
   nothing but what is drawn.
2. **A tier per part, per frame.** The rendering unit stays a part's mesh, instanced at all its
   occurrences ([0004](0004-part-mesh-as-instanced-rendering-unit.md)): its tier is chosen for
   the occurrence that comes nearest the eye. Its error is the reference chord in pixels where
   its box comes nearest the eye (0 off screen or under 32 px across). Refined past 1 px, to the
   first tier under 0.75 px; stepped back under 0.175 px, to the coarsest under 0.35 px: the band
   between keeps an orbit or a zoom by up to 2× from flipping tiers (SolidCraft's constants).
3. **Meshed in the kernel's worker, after the user's jobs.** A tier is a display job like the
   others (`Task::Display`, `Quality::Tier`): in the desktop pool's background queue, two at
   most at a time — one on the web, whose worker runs its jobs in order —, none asked while an
   operation, a preview or a document's meshes are computed; the parts that need it most
   first. Until it comes, the part keeps the tier it has.
4. **Swapped in once the camera stands still** (200 ms): a swap uploads the part's mesh again;
   while the view moves, nothing changes tier.
5. **Bounded**: a budget of the triangles the tiers add to a frame, **every occurrence of a
   refined part counted** (4 M, 1.5 M on the web: a part that would pass it takes a coarser
   tier), a cache of tiers kept by solid as the reference meshes are (768 MB, the least
   recently shown dropped first). SolidCraft's budget (6 M) counts each body once: here a part
   is one mesh drawn at all its occurrences, and Cruise seen closely went from 17.6 to 61 ms
   a frame, its screws refined tens of times over.
6. **Edges and silhouettes from the tier's mesh**: on its faces, as now. The faces stay pushed
   back by their slope ([0046](0046-faces-pushed-back-in-their-shader.md)).
7. **Lines drawn exactly follow the view**: a profile's arcs (the body's, the Profile tool's,
   the shapes' previews) sampled so that their chords stand half a pixel off them at most, every
   frame, as SolidCraft's sketches. Between two tiers the faces stand under 1 px off them.

## Alternatives considered

- **The lines alone follow the zoom** (above): built as a prototype, dropped. Its shader work
  (arcs in pieces, a level per mesh, arcs pulled towards the eye) is not needed once the faces
  are fine enough; the profile's sampling stays (point 7).
- **A finer mesh for every solid**: up to ×2.7 the triangles and the meshing time of curved
  models for a gap only moved further.
- **A tier per occurrence**: the nearest occurrence alone refined, the others kept coarse; but a
  part is one buffer drawn at all its occurrences in one call ([0011](0011-per-occurrence-costs-instances-and-indexes.md)):
  a second buffer and a second draw per refined occurrence. The tier per part costs triangles
  only where a part is both copied many times and seen closely.
- **Tessellation on the GPU**: wgpu has no tessellation stage; SolidCraft's GPU evaluates its
  plans' points, the density still chosen on the CPU. Not needed to choose by the view.
- **A preference of quality** (SolidCraft's « Surfaces courbes », Coarse to Ultra): the tiers
  make the base matter less; left for later, if a user asks.

## Consequences

- [0004](0004-part-mesh-as-instanced-rendering-unit.md)'s « an unchanged solid is never
  tessellated again » holds for its reference mesh; its tiers are meshed when seen closely, and
  kept as it is.
- The scene keeps, per part, the tier drawn; the renderer receives the tier's mesh under the
  part's key, its revision changing with the tier.
- A pick, an inference or a measure reads the reference: a point may lie up to 0.1 mm off the
  surface drawn, under the pixel where it is seen at the tier's scale.
- The web meshes its tiers in its kernel worker, as its other display jobs.
- Code adapted from SolidCraft's (`display_lod.rs`, `display_quality.rs`, MIT OR Apache-2.0)
  keeps its notice: credited in the README and `THIRD-PARTY-LICENSES.txt`
  (`licenses/solidcraft-MIT.txt`), as the rendering's other borrowings; nothing from its
  `ui-kit`, `look` or `theme` crates (CONTRIBUTING.md).
- Measured (`bench_render_step`, `BENCH_ZOOM=12`, M1, 3024×1964): seen whole, nothing refined;
  seen closely, ZeRotor 3.9 → 4.7 ms a frame, Cruise 17.6 → 21.7 ms (55 parts, +2.2 M
  triangles, 55 → 91 MB on the GPU, meshed in 1.8 s on every core).
