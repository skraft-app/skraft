---
status: built
code: [crates/tools/src/scene.rs, crates/tools/src/bvh.rs, crates/kernel/src/ray.rs, crates/tools/src/editor/view.rs, crates/render/src/lib.rs, crates/render/src/shader.wgsl, crates/kernel/src/fast_hash.rs, apps/skraft/src/workspaces/common/viewport.rs, apps/skraft/src/workspaces/common/viewport/making.rs, apps/skraft/src/workspaces/common/viewport/sheet_pictures.rs, apps/skraft/src/system/gpu.rs, apps/skraft/src/system/gpu_errors.rs, apps/skraft/src/lib.rs]
---

# Display

How the document becomes pixels: the unit the GPU draws (a part's mesh, instanced per
occurrence), how the display scene indexes what is placed so that picking and drawing stay
cheap on large models, how precision is kept far from the origin, and how lines (edges, guides,
previews) are drawn wide and dashed. The colours, section and x-ray are in
[Rendering and look](look.md); what tools draw over the model, in [Drawing helpers](drawer.md).

## The definition as the rendering unit

A component is an instanced mesh: the display follows the model. With the model of
[Data model](../model/data-model.md), only a part has geometry (its final B-rep), a module
has none. The rendering unit is therefore **a part's final B-rep** — one buffer per part, drawn
by instancing with the matrices of all its occurrences. Changing a part sends only its own
triangles to the GPU. Below, "a definition" thus reads "a part". **Mirror**: a mirrored
occurrence flips the winding of the triangles; the sign of the determinant is passed to the
shader (`n0.w`), which derives the front faces from it (test
`a_mirrored_placement_shows_its_outside`).

```
Level 1 (CPU, tools)   Arc<Solid> → Arc<Mesh>      tessellation cached per solid: an unchanged
                                                   solid is never tessellated again
Level 2 (GPU, render)  Definition → GpuMesh        concatenation of the meshes of ITS direct
                       + ranges [solid → indices]  solids; merged again (copy) if it changes
Drawing                1 instanced draw per definition, with the N world matrices of all its
                       occurrences in the scene (nesting included)
```

- A definition's buffer only holds its **direct solids**; its subgroups have their own, drawn
  with the composed transformations.

Decision record: [Render a part's final B-rep as one instanced mesh](../decisions/0004-part-mesh-as-instanced-rendering-unit.md).

### Tessellation

A solid's reference display mesh (`Solid::display`, in the kernel's worker) stands **0.1 mm at
most off the exact surfaces** (`DISPLAY_CHORD`), no facet turning more than **20°**
(`solidcore_tess::DISPLAY_ANGLE`: a full circle has 18 facets at least, small radii look
round). The same tolerance for every solid, whatever its size: a body drawn alone (one of a
combined part's bodies being edited, its ghost) and the part it ends in are faceted alike. The
SketchUp and mesh exports' « Normales » facets are these.

While a document loads, a coarser preview comes first, at a hundredth of each solid's box
diagonal ([Loading](../ui/loading.md)).

**Why:** a chord in proportion to the solid (a thousandth of its diagonal, before) faceted one
arc twice as coarsely in a 2 m part as in its 100 mm body alone. Measured on real models
(`bench_mesh_chord`, model tests, ignored): furniture as many triangles or up to half as many
more where large parts are curved, mechanical STEP assemblies (small bodies) as many or fewer;
a 10° turn would double them everywhere.

### Display tiers

Seen closely, a part is drawn from a finer mesh, a **display tier**
([0088](../decisions/0088-display-meshes-refined-by-the-view.md)): tier `k` (1 to 4,
`DISPLAY_TIERS`) halves the reference's chord `k` times and divides its angle by √2 `k` times
(0.05 to 0.006 mm), its mesh alone (`Quality::Tier`, no snaps). **Display only**: the
reference mesh stays what is picked, inferred on and measured, what the drawing's hidden lines,
the section cuts, the exports and the stretch previews read; a tier is drawn instead
(`PartMesh::drawn`), about the reference's origin, its edges and silhouettes its own.

- **The tier of a part** (`display_lod.rs`, after SolidCraft's): `Editor::view` tells what is
  drawn; each part's error is the reference's chord in physical pixels where its occurrences
  come nearest the eye (0 off screen, or under 32 px across). Refined past 1 px, to the first
  tier under 0.75 px; stepped back under 0.175 px, to the coarsest tier under 0.35 px: an orbit
  or a zoom by up to 2× flips no tier. One tier per part, for all its occurrences (the part is
  one instanced mesh).
- **Once the view stands still** (200 ms; the viewport asks for that frame): the scene's tiers
  are drawn (the part's revision changes, the renderer uploads it again), the others asked of
  the kernel as display jobs (its background queue), the parts that need it most first: two at
  a time, one on the web (whose worker runs its jobs in order), none while an operation, a
  preview or a document's meshes are computed.
- **Bounded**: the triangles the tiers add to a frame, every occurrence of a refined part in
  view counted ([In view](#in-view)), stay under 4 M (1.5 M on the web): a part past it takes a
  coarser tier. The tiers
  kept (by solid, as the reference meshes) stay under 768 MB, the least recently shown dropped.
- **Lines drawn exactly follow the view**: a profile's arcs (a body's, the Profile tool's, the
  shapes' previews) are sampled each frame so that their chords stand 0.5 px off them at most
  (`Drawer::outline_points`, `OUTLINE_SAG_PX`); between two tiers the faces stand under 1 px
  off them.

Measured (`bench_render_step`, `BENCH_ZOOM=12` for a close view, `BENCH_NO_TIERS` without, M1,
3024×1964): seen whole, Cruise and ZeRotor refine nothing (frames as before); seen closely,
before the placements off the view were left out, ZeRotor 3.9 → 4.7 ms (8 parts refined,
meshed in 0.13 s), Cruise 17.6 → 21.7 ms (55 parts, +2.2 M triangles a frame, 55 → 91 MB on
the GPU, meshed in 1.8 s on every core).

**Why:** facets show when seen closely, and a line drawn exactly runs off them; the lines alone
following the zoom (arcs drawn on their circles in the shader) left them off the faceted
faces, more so the closer; a finer mesh everywhere cost up to ×2.7 the triangles of curved
models for a gap only put further (decision 0088's alternatives).

### In view

A placement whose mesh's box lies off the view is not drawn (`in_view`, in the renderer, for
every picture: the viewport, a capture, a thumbnail): its eight corners taken to clip
coordinates, it is left out when they all lie outside one plane of the view — the sides
widened by 8 px (`IN_VIEW_MARGIN_PX`: its edges are widened on screen), the near and far
planes. Conservative: a box across a corner of the view is kept. Each test is linear in the
corner, so a box around the eye or behind it is judged right. The highlights are drawn as they
are (a few parts). The render statistics count the placements left out (`Stats::culled`).

Measured (`bench_render_step`, M1, 3024×1964, the display tiers on): seen whole, nothing left
out, frames as before; seen closely (`BENCH_ZOOM=12`), Cruise 21.5 → 12.5 ms a frame (1 069
placements drawn of 2 791, 9.8 → 2.7 M triangles; 60 parts refined instead of 55, the budget
counting those in view), ZeRotor 4.2 → 3.9 ms (44 of 93).

## Highlight and boxes

A selected solid is selected along a path (a single occurrence); it is drawn again on top with
its index range and that occurrence's matrix. A selected occurrence (**part or module**) also
shows the bounding box of its content, in its own axes, dashed in the selection's colour
(`ThemeColor::Selected`) and depth-tested, drawn by the editor through the drawer
(`Drawer::oriented_boxes` into `View.drawing`, [Drawing helpers](drawer.md)); it follows the
move tool's ghost, and is not drawn with the stretch, copy along a line, copy as a grid and
distribute tools (which draw their own boxes). The part open, else the module being edited,
shows the same box in grey (`ThemeColor::ContextBox`), a little larger. A part in it is bounded
by its box's corners moved by its placement when that keeps the axes, else by its mesh's points
(`placed_bounds`): its box turned would hold far more than it (a panel made in its own axes,
laid at an angle). The bounds under an occurrence (zoom to it) are read alike.

## Scale

What is drawn or listed per occurrence costs one GPU instance, never draw calls or CPU-built
geometry. Runs of highlights of the same part are drawn in one instanced call; a box outline is
one instance of the unit cube (`Frame::boxes`), its edges dashed by the shader from every corner
(each half edge anchored, its dashes even on screen); the navigator only lays out the rows in view.
Lookups over a selection or a module go through sets or an index (`ContextIndex`), never a
search per occurrence. The renderer keeps every buffer within the device's limit (what does not
fit is dropped, the device is not lost).

**Why:** models of tens of thousands of occurrences (arrays, imports) must stay interactive:
any cost per occurrence, per frame or per mouse move, multiplies by that count.

Decision record: [Per-occurrence costs: instances and indexes](../decisions/0011-per-occurrence-costs-instances-and-indexes.md).

### Spatial index

No query per mouse move tests every placement. Each `DisplayScene::sync` rebuilds an index of
the placed meshes (`scene.rs`, `SceneIndex`): their world boxes in a linear BVH (`bvh.rs`:
Morton order of the centres, one scale on the three axes, cut where the highest differing bit
of the codes turns on, down to 4 items per leaf, built in O(n log n) by one integer sort; the
leaves keep their items' boxes and hand out only those that pass the test; when only boxes
changed — occurrences moved, meshes come in — it is refit instead, and built again once its
nodes' areas grow half again what they were at build), and the same entries sorted by
occurrence path (an occurrence's parts, at any depth, form a run).

- Picking walks the BVH nearest box first and skips boxes beyond the best hit (plus its tie
  tolerance); inferences take the meshes near the ray (`inferable_where`), the rectangle
  selection those whose box seen meets the rectangle (`parts_where`; a window takes an entity
  only when every part under it, counted by `parts_under`, lies inside); lookups by path
  (`inferable_at`, `part_at`, `inferable_of`) search the sorted run. Results keep the scene's
  order (ties, candidates), as a brute-force scan gives them (tests
  `the_scene_index_picks_as_a_scan_does`, `the_rectangle_takes_what_a_scan_takes`,
  `the_meshes_near_the_ray_are_those_a_scan_finds`).
- The stretch's preview compares the document it sketches with the current one by
  `Document::placed_changes`, which skips what both share; it counts placements over the
  distinct modules (`count_placed`), not per path; the stretch tool keeps its target while
  the scene's generation, the occurrences and the axes stay.
- The maps and sets keyed by ids or addresses on these paths (a module's index, the
  selection, the scene's) hash with `FastMap` / `FastSet` (kernel, `fast_hash.rs`): a
  multiplicative hash, several times cheaper than SipHash, whose resistance to chosen keys a
  desktop modeller does not need.
- An operation on a few occurrences among many finds them by the module's index
  (`positions_of`), and a move changes them in place, keeping it.

### Meshes coming in

The document unchanged, a display coming from the kernel is taken in by
`DisplayScene::refresh_meshes`, not a sync — only the definitions drawing that solid change (the
scene keeps, by solid, the definitions using it), then the boxes of their placements (each
definition's run of index entries), the BVH refit (rebuilt only when a mesh gains or loses its
box) and the scene's bounds; the placements, guides and recipe stay (test
`meshes_taken_in_leave_the_scene_a_sync_would`). `placed_guides` returns at once for a model
without guides.

### The selection drawn

Its marks, its occurrences' boxes (in their own axes, one per component) and the set of its ids
are worked out once (`SelectionDrawing`) and kept while the scene's generation, the context, the
selection and the recipe shown stay; a move's ghost is the same moved (test
`the_selection_drawn_follows_what_it_hangs_on`). `ContextIndex` searches the module's own
index instead of building one.

### Occurrences by id

`Module::children` is private; a search by id (`child`, `position`) goes through an
index (id → position) built after a few searches since the last change to the list
(`children_mut` drops it; a clone keeps it), so that a search per occurrence stays linear in
all. Below 16 occurrences, a scan.

## Coincident faces

Picking takes the nearest hit, but hits within `tie_tolerance` along the ray (1 µm + 1 ppm of
the distance) are a tie, broken in a fixed order: the solid the ray enters (outward normal
against the ray, from the vertex normals) before one it leaves (seen through a section, from
inside), then the smaller bounding box, then the scene order.

**Why:** the choice must not flicker from one pixel to the next, and the same rule serves every
tool (selection, inferences, paint, booleans).

A ray never passes between two triangles of a face (`TriangleRay`): both find it on the same side
of the edge they share, so the middle of a face, often on its mesh's diagonal, is always picked.

Not yet: reaching the other solid of a tie (cycling, a list under the cursor).

## Renderer and document

- **`render` does not know the document**: it receives meshes by key (the definition's id) with
  a revision, and a list of batches `(key, matrices)` + highlights + preview lines. It is
  `tools` (the display scene) that flattens the document and decides the revisions.
- `render` draws into **its own off-screen target** (MSAA ×4 colour + depth, resolved into a
  texture): the app shows it as an egui image. Rendering is thus independent of egui and
  testable without a window.

## The renderer made at launch

On the desktop, the renderer is made on a thread of its own from the app's launch
(`Viewport::prepare`, `viewport/making.rs`), while the start page shows. A view shown before it is
there keeps the interface alive: the theme's view ground, then after 0.3 s « Préparation de la vue
3D… » in its middle, until its first picture. A renderer made again (the light mode turned on or
off) leaves the last picture meanwhile. A PDF's pictures and a capture wait for it, `app.wait`'s
`idle` too; quitting waits for its thread.

**Why:** each of its pipelines has the driver compile its shaders. On an M1, ≈ 1.2 s when Metal's
cache has none of them — a first launch, shaders changed —, ≈ 20 ms after; made with the first
view, that second froze the window with nothing said.

On the web, it is made with the first view: there is no thread to make it on.

## Desktop

wgpu takes Metal on macOS, Direct3D 12 on Windows (`apps/skraft/src/lib.rs`, `wgpu_options`:
Intel's Vulkan driver crashes the app at launch; `WGPU_BACKEND` still chooses another), and on
Linux Vulkan, or OpenGL where no Vulkan driver is found (an old card, a virtual machine, the
driver not installed).

- **On OpenGL, the adapter's own limits**: egui asks WebGL2's of an OpenGL adapter, which have
  no storage buffers; the device asks for all the adapter has instead, so an OpenGL 4.3 driver
  draws.
- **On Intel's Iris Xe, resources made zeroed**: on Direct3D 12, wgpu makes its textures without
  clearing their memory, and this driver never writes a block whose texels are all zero, so what
  the memory held shows — black squares in the icons, after some use
  ([wgpu #10651](https://github.com/gfx-rs/wgpu/issues/10651)). A fork,
  [skraft-app/wgpu](https://github.com/skraft-app/wgpu) branch `skraft` (one commit on 30.0.2),
  has them cleared on that GPU; `Cargo.toml` patches wgpu's crates with it, by `rev`: a wgpu
  upgrade carries the commit over, until wgpu fixes it.
- **No usable graphics card**: Windows then gives its software renderer (WARP, « Microsoft Basic
  Render Driver »: a card older than Direct3D 12's feature level 11_0), Linux Mesa's. It draws,
  slowly: a toast says so at launch (`system::gpu::software`) and offers the light quality, until
  that one is chosen. Not set on its own: a fast processor copes.
- **A device that cannot draw says so**: the shaders read storage buffers — 3 in the fragment
  stage (palette, texture entries, finishes), 1 in the vertex stage (the edges' segments),
  `render::STORAGE_BUFFERS_PER_STAGE` and `render::missing`. Where the device lacks them (an
  OpenGL driver older than 4.3), no renderer is made: the 3D view shows, on the theme's view
  ground, a message naming the driver to install in place of its picture, and the log says
  what the GPU lacks. Modelling goes on; the pictures drawn elsewhere (thumbnails, a sheet's
  views, captures) stay empty.

**Why:** a renderer made on a device without them was a validation error, a crash as soon as
the first view was shown (a new part) — on any OpenGL driver while egui's limits were asked.

## Web

On the web, **WebGPU only**: wgpu is built without its WebGL backend (eframe's
`wgpu_no_default_features`, egui-wgpu without its default `wgpu/webgl`), and a browser without
`navigator.gpu` gets a message on the loading screen (`apps/skraft/src/lib.rs`, `start`;
[Loading the web app](../ui/loading.md#loading-the-web-app)), as does one whose `navigator.gpu`
gives no adapter — Chrome blocks some GPUs (Samsung's Xclipse, in a Galaxy A55, works once
`chrome://flags` « Unsafe WebGPU Support » is on; in Chrome, the message says so) — and a start
that fails otherwise.
The adapter is asked before eframe starts: where it gets none, wgpu drops its WebGPU backend
and its error speaks of backends not compiled in.
**Why:** the shader reads its palette and texture entries from storage buffers, which WebGL2
does not have, so the app could not draw there anyway; the backend only weighed on the UI's
wasm (naga's WGSL → GLSL translation, wgpu-core, the GLES hal: ~1.7 MB of code).

## GPU memory

What the renderer holds on the GPU, by kind (`Renderer::gpu_memory`, `GpuMemory`): the
viewport's **target** (its multisampled colour and depth, its resolved picture), the
target kept for **pictures** ([below](#pictures)), the **textures**' array, the **meshes**,
every document's, and the **buffers** rewritten each frame, the
[shadows](look.md#shadows)' map counted with them (grown to the next power of two,
shrunk back once four times too large for 120 frames running, `Dynamic`). Each is computed from its
resources' size, format, samples, layers and mip levels (`texture_bytes`): what they need at
least, the driver's padding, egui's textures and the surface apart. The app adds the pictures it
keeps (the drawing's views, `Picture::bytes`; the thumbnails, `Thumbnails::gpu_bytes`). The
render statistics show the total and its parts ([Look](look.md#render-statistics)); on the web,
each frame redrawn notes it for a crash's report
([When the app dies](../ui/loading.md#when-the-app-dies)).

Measured (desktop, dev build): `ZeBigApparment.skraft`, 121.8 MB — the target 64.1 MB
(1264 × 1476 pixels), the textures 48.0 MB, the meshes 9.2 MB; `ZeBiblio.skraft`, 48.9 MB —
32.4, 16.0 and 0.25 MB. The target takes 36 bytes a pixel (colour and depth four times over,
then the resolved picture): some 60 MB at 1920 × 1080 whatever the model; a texture 5.6 MB
(1024² and its mip levels). The meshes weigh little.

The textures' array holds one texel when no material has a texture: a binding needs one, and a
full layer took 5.6 MB for nothing.

**Why:** an integrated GPU sharing a few GB of memory (an Intel UHD 620 beside 4 GB, in Firefox)
refused an allocation at that scale; knowing what takes what comes before cutting it.

### Pictures

A picture apart from the view (a thumbnail, a sheet's view, a capture, a PDF's view) keeps its
resolved texture only. It is drawn by **tiles** of 2 048 pixels a side at most
(`Renderer::render_picture`): each in one target the renderer keeps, its projection narrowed to
the tile (`tile_window`), then copied to its place. The target only grows, by steps of 256
pixels, so that it serves pictures of every size; it takes 151 MB at most, and goes once a
sheet's views are drawn, after a capture and after each of a PDF's pictures
(`release_picture_targets`).

**Why:** a target of the picture's own size took 537 MB for a sheet's view zoomed in (4 096
pixels a side), beside the view's; and views of different sizes each had it made again, the
former ones still held by the GPU at work. An integrated GPU refused the allocation.

### Out of memory

wgpu panics on an error of its device. On the desktop, `system::gpu_errors` takes them: an
allocation refused does not end the app, nor do the errors that follow from the resource missing
(logged); any other still panics, a fault of ours. The first is written to `crash.log`, whose
entries name the GPU drawn with: a computer may have two. At the next frame
(`lighten_when_out_of_memory`), the renderer and every picture are freed, the [light
mode](#light-mode) is set in the preferences, and a toast says so. Refused again in the light
mode, it gives up by steps (`GivenUp`), until the quality changes: the sheets' views are no longer
drawn, then nothing is, the 3D view included, and no renderer is made. The toast says to save, and
a note stays on the stage (`overlay::stage_note`): over the sheet, in place of the 3D view. On the
web, the page's overlay tells it ([When the app dies](../ui/loading.md#when-the-app-dies)).

**Why:** the picture refused may be any of them, and a window drawn with an invalid one does not
show at all: all go. The GPU gives their memory back only once done with them, so it is waited for
before anything is made again. A view that does not fit even alone would be made and refused at
every frame: hence the steps, which end. The light mode is set on its own here, not on a guess
about the GPU: it just ran out.

### GPU lost

The driver reset, updated or at fault, the device is gone for good and wgpu says nothing more:
egui's next frame would panic on a buffer it cannot make, a message that misleads. On the
desktop, `system::gpu_errors` notes the loss when wgpu tells it, and the frame's end
(`end_when_gpu_lost`) writes the modified documents at once
([Autosave](../io/autosave.md#what-is-saved-and-when)), then ends the app as a crash does: why in
`crash.log`, with Direct3D's own reason (`GetDeviceRemovedReason`), a box saying so, the documents
offered back at the next launch. A panic that comes first is told as the loss, its own message kept
in the log. On the web, the page's overlay tells it.

**Why:** eframe makes its device once, at launch: it cannot be given another, so the app cannot go
on. The callback only notes: wgpu calls it in the middle of a call of ours.

### Light mode

For a modest GPU, the renderer draws at `Quality::Light` (`Renderer::with_quality`): **one
sample a pixel** — drawn straight into the resolved picture, no multisampled colour, a depth of
one sample: the target 8 bytes a pixel, not 36 — and **textures of half the side**, their
largest mip level left out (a quarter of the memory; the images still decoded at
`TEXTURE_SIZE`, the shader reading the layers' side from the texture). Edges are not smoothed.
`ZeBigApparment.skraft`: 121.8 → 36.0 MB (target 64.1 → 14.2, textures 48 → 12).

The Preferences' **Rendu** tab sets it: *Qualité*, « Lissée » or « Légère » (`light_mode`), what
each means written under it, and the render statistics. It is taken at once
(`Viewport::set_quality`): the renderer goes, the next one sends the meshes and the textures
again — it has none of them — and the view's texture is pointed at its target. On the web, after a GPU out of memory, the
page's overlay offers **Recharger en mode léger** (after a GPU lost too, as a second choice), which sets that preference in the stored ones
and reloads ([When the app dies](../ui/loading.md#when-the-app-dies)); on the desktop, it is set
[then](#out-of-memory). Never beforehand: the
browser does not say whether a GPU is integrated (`GPUAdapter.info` names a vendor only), and
an integrated GPU that copes would lose its smoothing for nothing.

**Why:** the multisampled target is most of what a view takes whatever the model, and
textures come next; meshes weigh little.

## Precision

The GPU only has `f32`; neither WebGPU, WebGL2 nor Metal offer `f64`.

- **Camera-relative rendering**: view, placements and lines are in `f64`; each
  `view × world × recentring` is computed in `f64` on the CPU and only then converted to `f32`
  (the instance buffer is rewritten every frame anyway); the shader only applies the
  projection.
- **Recentred meshes**: the kernel's `Mesh` is in `f32` relative to its centre (`origin` in
  `f64`), and a definition's GPU mesh is relative to the centre of its solids.
- **Reversed depth** (near → 1, far → 0) in a `Depth32Float`: nearly uniform precision; the
  projection given must be reversed (`glam::camera::rh::proj::directx::perspective_infinite_reverse`).
- Checked by a test: the same scene 100 km from the origin gives the same image.

## Wide lines

Hardware lines are one pixel wide (half a point on a high-density screen), and WebGPU has no
line width (Metal has none at all). Edges, axes and tool previews are therefore quads (two
triangles per segment) widened on screen by the vertex shader, after clipping the segment in
front of the eye. Widths are in points (`EDGE_WIDTH` 1.5; `LINE_WIDTH` 1.5; `BOLD_WIDTH` 3;
`GRID_WIDTH` 1, the grid's lines, computed by its fragment shader: [Grid](look.md#grid)) and
multiplied by the screen's pixel density (`Frame::pixels_per_point`): the same apparent
thickness everywhere.

A quad runs half its width past each end of its segment (`wide`'s `lengthen`), so that joints
have no notch; not a see-through tangent edge's ([Tangent edges](look.md#tangent-edges)),
whose joints would be laid twice.

### Dashes

A `Line` may be **dashed** (`Dash { pattern, lay }`: a pattern in points — dash, gap, dash,
gap — and how it lies, `Lay`); the fragment shader discards the gaps. All but the guides' are
**laid on the segment itself**: the vertex shader passes a distance along it with
perspective-correct interpolation (`LineOut::laid`). Three ways:

- **Anchored** (`Lay::Anchored`: a tool's dashed lines; a box's half edges, always): a dash at
  both ends, the number of periods set by the length on screen, the pattern stretched to fit;
  dashes evenly spread on the segment, shorter on screen as it runs away; they jump when the
  count of periods changes, a period's worth of zoom apart. A box's half edges spread theirs
  evenly on screen instead (`LAY_ANCHORED_SCREEN`): as long on screen all along, sliding a little
  along the edge as the view orbits, held at the corners — a frame, not geometry, its dashes
  no longer shrinking to dots as an edge runs away (ADR 0032). A segment running behind the eye,
  cut next to it, would have its cut end millions of pixels away and its dashes spread over
  that length, too small to see: its dashes are laid on screen from its end in front instead,
  unstretched, that end anchored as it is (`line_out`).
- **In model units** (`Lay::Model(phase)`: curves, hidden parts but an anchored line's in its
  own stipple, every other dashed line): the
  pattern at `phase` model units at `a`, its period the power of two (model units) nearest to
  the pattern's length **at the view's focus** (`Frame::model_per_point`, the orbit centre's
  scale): one period for the whole picture, so the dashes are regular on the line, shorter on
  screen as it runs away (as the anchored ones), unchanged as the view orbits or pans, doubled
  or halved as it zooms, a factor two apart. Where they would be a few pixels long (towards a
  vanishing point) they fade, from 6 to 3 pixels a period (the screen derivatives of the laid
  distance), into a line inked as much as they ink it, rather than shimmer. The distance is
  laid from the segment's nearer end (where a model unit is the most pixels, so the float keeps
  the dashes there), the phase there passed in two parts (high, low; computed in `f64`) and
  taken modulo the period exactly (powers of two: `wrap`), so a line far from its phase's
  origin keeps its dashes.
- **On screen** (`Lay::Screen(phase)`: the guides, `Pen::guide`): the distance along the
  segment on screen, interpolated linearly on screen, from a phase in points at `a`: dashes as
  long on screen everywhere, held still as the view pans, sliding along the guide as it orbits.

**Why:** dashes spread evenly on screen slide along a receding line as the view orbits
("swimming"); laid on the segment, they hold still on it. One period for the picture, rather
than one chosen pixel by pixel, keeps a receding line's dashes one size along it. The guides are
the exception by the user's choice: as long on screen, swimming, rather than shrinking as they
run away.

Decision record: [Dashes laid on the segment](../decisions/0032-dashes-laid-on-the-segment.md).

### Depth of lines

- A parallel projection's depth range is that of what is drawn (`View::bounds`,
  `Editor::drawn_bounds`): the scene's bounds, the open part's bodies included, grown by what a
  tool previews out of them (a part moved, its copies, a shape drawn), which would be cut off
  otherwise. Zoom extents keeps the scene's own. In perspective the depth has no end: not
  worked out.
- Lines that run past a parallel projection's depth range (infinite guides and axes) are
  clamped to it, not cut: the line pipeline uses `unclipped_depth` where the device has
  `DEPTH_CLIP_CONTROL` (`render::OPTIONAL_FEATURES`, which the app asks egui's device for).
- A quad has the depth of its centre line, while a pixel away a neighbouring face can be
  nearer (inner corners, faces seen at a glance): the widened part would sink into it. Lines are
  drawn **at their own depth** and the faces are **pushed back by their own slope**, in their
  vertex shader (`pushed_back`): each vertex keeps its pixel, and its depth is pushed back by
  what its face gains over 7/8 of an edge's half width (`FACE_PUSH`), then by 8 depth steps in
  their pipelines (`FACE_STEPS`: the `f32` rounding between a face and what lies on it).
  Measured on screen, the same at every zoom, in perspective as in parallel.
  - In parallel, the push is the size of a pixel times the tangent of the angle between the
    face's normal and the view, capped at 50 where the face is seen edge on.
  - In perspective, it is taken off the depth buffer's value, not off the position: a plane's
    depth there is linear on screen, so its slope is one value for the whole plane, and the push
    stays exact between the vertices, however far apart they are and even behind the eye. A
    vertex is pushed back by half its depth at most (`MOST_PUSHED`). **Why**: each vertex used
    to be moved along its ray by its own push, which grows with the distance. On a 2 m part seen
    from a few centimetres, the push interpolated between its ends was up to 20 times too large,
    and the end of a part lying against it came through its top (issue #87).
  - An edge on a face draws (nearly) whole over it at any angle; what lies behind a face shows
    where it is nearer than about (7/8 + 1) half widths of the face's slope — the face recedes
    across the edge's quad too. A concealed hinge 5 mm behind a door's face is hidden at 12.7 m
    seen 25° off the door's normal; farther, or more at a glance, it shows.
  - An edge's quad runs half a width past each end **along the edge's own depth** (linear on
    screen), else its depth would be stretched over the segment and its nearer end would sink
    into the face beside it. Not for a segment under 4 half widths on screen: seen end on, its
    tip would rise through what hides it.
  - The **lifted lines** — the model's axes, the lines drawn `x_ray` (a shape drawn, a move's
    line, a measure, a dimension, the body hovered in the navigator) — have their own pass, after
    the edges and the tools' lines: tested against the depth a hair nearer (`AXIS_LIFT`, 10⁻⁵ of
    the depth), so such a line always wins over an edge it lies on and stays hidden behind any
    face in front of it; no depth written. Blended at its alpha when its pen is (an axis: a
    negative half takes the colour of what it covers), else mixed with the background first, as
    a scene line is. **Why**: at the same depth as an edge, a line lying on it lost to it here
    and there, and its hidden part showed in dashes along it. In the pass, drawn in order: **the
    axes first**, then the editor's and the tool's lifted lines, which lie over them where they
    run along one (a reference picked on an edge along an axis); the axes drawn last covered
    them.
    An axis is cut where its depth doubles (`push_axis`): one quad from next to the eye to far away would round its far part
    by more than the lift.
  - An **edge whose two faces turn away** is not drawn: its closed solid hides it, however close
    behind its faces (drawn for a ghost, seen through) — a small part's far edges.
  - The **section caps** write their own depth, which the pipelines' steps do not reach: their
    shader pushes it back as much (`pushed`, the slope from the depth's screen derivatives).
  - A **line wider than an edge** (`BOLD_WIDTH`) is lifted towards the eye by the pixels of its
    half width the faces' push does not cover, measured at its depth (scaling towards the eye in
    perspective, translation along the view axis in parallel: the pixel does not move).
  - Tests: the edges of a pocket are not buried; a panel's edges 2 mm behind another, seen from
    afar, stay hidden; a batten's end against a 2 m rib does not come through the rib's top,
    seen from close to it; a hinge's cup 5 mm behind a door changes no pixel from 12.7 m (25°) to
    0.6 m (75°); every B-rep edge segment finds its two triangles.
- **Storage**: a mesh's segments (B-rep edges, outline candidates) in a storage buffer, 64 bytes
  each — the ends, the outward normals of the two triangles along it (`Segment`) —, read by the
  vertex shader by its vertex index, each a quad of 4 corners indexed by one buffer shared by
  every mesh (`SegmentIndices`), so the GPU shades the corners its triangles share once.
- The depth buffer is `Depth32FloatStencil8` when the device has it (`OPTIONAL_FEATURES`): with
  reversed depth and the near plane a thousandth of the distance, a 24-bit one steps by about
  2 mm at 30 m.

**Why:** lines used to be pulled towards the eye by 3 half widths measured at their depth — in
perspective a constant share of the depth (about 0.5 %), in parallel a few pixels' worth of
model units. Zoomed out, that outgrew a panel's thickness and the gaps between parts: the edges
behind came through the faces, whole or as slivers where they crossed a slanted face (the
"staircase" of a curve's segments). Pushing the faces back by their own slope is measured on
screen (SolidCraft's `FACE_BIAS`, its issue #1434), but worked out in the shader: a GPU's slope
bias is its own (Apple's is several times WebGPU's: 0.25 px of it let a hinge 5 mm behind a door
through at 12 m).

**Cost** (`bench_render_step`, `crates/tools/src/bench.rs`: Cruise_Assembly.step, 2 789
placements, 0.15 M edge segments, Apple M1, 3024 × 1964): 23.5 ms a frame (30.3 ms with the
quads' corners as vertices), 11.5 ms without outlines; the meshes 64.5 MB on the GPU (206.8 MB
before: a corner's vertex of 56 bytes, six per outline candidate).

Decision record: [Faces pushed back by their slope, in their shader](../decisions/0046-faces-pushed-back-in-their-shader.md).
