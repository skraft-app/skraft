---
status: built
code: [crates/kernel/src/engine.rs, crates/kernel/src/job.rs, crates/kernel/src/lib.rs, crates/kernel/src/measures.rs, crates/model/src/ops/solver.rs, apps/kernel-worker/src/lib.rs, apps/skraft/src/system/worker.rs, apps/skraft/src/system/web_worker.rs, web/kernel-worker.js]
---

# The kernel: the SolidCore record, booleans, asynchronous jobs

How solids are stored (SolidCore's record, plain data), how booleans between parts in
different contexts are expressed, and how the kernel runs off the UI thread — prepared on the
UI thread, computed by a stateless service, committed back. For anyone touching `crates/kernel`
or the way an operation reaches it.

## Storing solids: the SolidCore record

- A solid is a **`solidcore_record::brep::Brep`**: plain data, `Clone` + `serde`, shared by
  `Arc`. The kernel (`solidcore::Kernel` + `solidcore::Brep`) is instantiated only for the
  duration of an operation: record → kernel → operation → record.
- Benefits: nearly free undo snapshots, direct saving, no kernel state to maintain. Cost: one
  conversion per operation (a part's recipe: one per input and one at the end,
  [Machinings and the recipe](data-model.md#machinings-and-the-recipe)).
- A solid's **volume and exact box**, once measured (`Solid::volume`, `Solid::bounds`), are
  kept with it, never saved: its record does not change. **Why:** `model.geometry` asks them
  at every call ([Volumes](../control-protocol.md#volumes)).
  The interface asks `Solid::known_bounds`, never `Solid::bounds`: the web's has no kernel, and
  the desktop's would compute on its thread. It gives the exact box once the scene has kept the
  one that came with the solid's display (`Solid::keep_bounds`), its vertices' until then.
- Every kernel runs with **all of SolidCore's opt-in fixes** of upstream SMLib defects
  (`UpstreamFixes::all()`, `engine::kernel()`; named once for the calls `solidcore-ops` makes,
  `session::set_fixes`), as SolidCraft runs them. **Why:** they are off by default (upstream's
  behaviour); without them a round too large ends as « not a closed solid » rather than the
  refusal naming the size that fits ([0042](../decisions/0042-body-nodes-operators.md)).

## Booleans across contexts

- The **target is changed in its own frame**: the tool is brought into the target part's frame
  by the relative transformation `inv(world(target)) · world(tool)`.
- **Subtract**: the tool becomes a **negative body** (a machining) of the target part, without
  destroying its geometry; **union**: the tool becomes a positive body of the target, its
  bodies kept and editable; **intersection**: a new part of one positive body, the common
  volume. A tool that is its single positive body comes as that body (its profile with it),
  any other as a composition of copies of its bodies ([Compositions](bodies.md#compositions)).
  `Operation::Boolean { targets, tools, op, scope, … }`: several targets and tools, each target
  with the tools reaching it ([Solid tools](../tools/solid-tools.md)).
- The change affects all occurrences of the target part or only this one ([Copies and propagation](data-model.md#copies-and-propagation)).
- The tool occurrence leaves the model (it lives on in the target's bodies) unless kept
  (« Conserver B »); the other occurrences of its part stay.

## Asynchronous kernel

The kernel does not run on the UI thread. **Why:** a heavy boolean does not freeze the
interface and, in the browser, a kernel panic (`panic = abort` in wasm) only kills the worker.

Decision record: [The kernel runs off the UI thread, as stateless jobs](../decisions/0001-asynchronous-kernel.md).

- **Pure kernel tasks.** An `Operation` applies in two steps:
  1. `Document::prepare` (UI thread) runs the operation with a *recorder* in place of the
     kernel: it validates everything (ids, cycles…), gathers the kernel calls into a `Job`
     (`kernel::Job`: deduplicated input records + `Task`s — primitive, transformation, boolean,
     recipe, stretch, display, STEP import) and returns placeholder solids, one per task: a
     placeholder handed to a later call names that task's output (`EARLIER | task`), so a
     primitive can be cut by a recipe in the same job. An operation with no kernel call
     (rename, group, move…) is **done at this step**, with no round trip;
  2. the `Job` goes to the kernel service, which returns for each solid produced its record
     **and its display** (mesh + snaps), in a single round trip;
  3. `Document::commit` replays the operation on the same document, handing out the results in
     order; `History::push` records it. Each call is made again as a task (the same code as the
     recorder's) and checked against the one recorded at its place (`FirstPass`): another — a
     solid placed otherwise, another solid — refuses the operation (`Refusal::OutOfStep`) rather
     than take an output computed for another call. A node's bodies are checked down to its
     leaves; how faces are named, and a level of its tree computed already on either side, are
     left out: the first pass decides them before the kernel answers, the shapes the same
     (`same_call`, `same_tree`). What the second pass would do that the first cannot know (a part
     made turned with its panel's frame, the machinings linked to a part made again) it leaves to
     an operation following it, in its undo step
     (`Outcome::then`; [0092](../decisions/0092-an-operation-s-second-pass-checks-its-calls.md)).

  The document, the history and the scene stay on the UI thread; the service is stateless.
- **One service, three executions** (`kernel::KernelService`: `submit(id, job)`, `poll()`,
  and `progress()`, `cancel(id)`, [Loading a model](../ui/loading.md)): `Inline` (synchronous,
  tests), `Pool` (a thread per core, desktop), Web Worker (browser, in the app). Each result
  wakes the UI (`request_repaint`). Tests and benches that choose when the kernel answers hold
  the jobs in `Held`, which runs them on every core when asked.
- **During a computation**: one operation at a time; navigation and hovering stay active, tool
  clicks, editing shortcuts, undo / redo are ignored; the status bar says it is computing and
  the cursor waits. Esc abandons: the result will be dropped, and with it the step of
  the operation it followed (`Outcome::then`), taken back whole as when it fails. Compound actions (ungrouping
  several occurrences) go through an internal queue, one operation at a time. Replacing a copy by
  an array (`Command::Replace`) restores the copy if the array fails or is abandoned.
- **Meshes**: the scene keeps the mesh of every solid still held by the history (undo / redo do
  not remesh), within the history's memory cap ([Memory cap](undo.md#memory-cap)). A solid
  without a mesh (an opened file) is asked from the service (one task per solid), drawn in the
  meantime by the edges of its bounding box (computed on the record, without the kernel); the
  document stays usable.
- **Web**: two wasm for the model (a third, the cutting solvers' own, in its worker:
  [Cutting solvers](packing.md#in-skraft)). `apps/kernel-worker` (the kernel alone) runs in a module Web Worker
  (`web/kernel-worker.js`); the UI's wasm does not hold SolidCore: `kernel` has an `engine`
  feature (execution: `solidcore`, `-convert`, `-tess`); without it, it only exposes the types
  (`Solid`, `Mesh`, `Snaps`, `Job`…) and `solidcore-record`. Messages in **MessagePack**
  (`rmp-serde`, named fields: the record has tagged enums, postcard or bincode do not fit), in
  transferred `ArrayBuffer`s. If the worker crashes, its current work fails (a message in the
  status bar), it is restarted and the other tasks in flight are sent to it again.
- **Testing the recovery**: **Debug › Crash the kernel** menu (task `Task::Panic`, followed by a
  normal task that must succeed). The menu is always there in a dev build; in a release build it is
  turned on at launch: `?debug` in the page's address, `SKRAFT_DEBUG` in the environment on the
  desktop.

## Measures

`Task::Measure` measures a solid: its volume, the area of each face and the length of each edge, in
the order of its record (`Measures`). They are integrated on the exact geometry, so a curved face or
edge is not approximated by its mesh.

- **They are kept with the solid** (`Solid::keep_measures`, `known_measures`). A record never
  changes, so a solid is measured once, and the copies of a part share the result. They are not
  written to the file.
- **They run in the background**, one job at a time (`editor/measures.rs`): first what the tool asks
  for (`Tool::measured`), then the component shown by the entity info card. A job is canceled when
  nothing it measures is needed anymore. The card waits until a file has finished loading.
- **A failure is kept apart**: a face or an edge that cannot be measured is `None`, and the rest
  stays valid.

The [measuring tools](../tools/measure-size.md) and the entity info card use them.
