# The web computes the cutting diagrams in a web worker of their own

- Status: accepted (2026-12-03; built)
- Design: [Cutting solvers](../model/packing.md#in-skraft), [Parts list](../ui/parts-list.md#a-groups-cutting-diagram)
- Amends [0066](0066-cutting-plans-in-the-parts-list.md), which planned them in the kernel's
  worker

## Context

A group's cutting diagram is computed on a thread on desktop. The web has no thread: it
computed the diagram at once, in the frame, and a large group froze the page while the solver
searched. Decision 0066 planned a second kind of job in the kernel's web worker
([The kernel](../model/kernel.md)).

## Decision

- **A worker of the solvers' own**: `apps/packing-worker` (the `skraft-packing` solvers alone,
  with `serde` and `rmp-serde`) in a module Web Worker, `web/packing-worker.js`, built into
  `dist/web/packing/` beside the kernel's. It is started at a document's first diagram, not at
  the page's load.
- **The protocol**: a problem's name (`guillotine`, `rectangle`, `linear`) and the solver's
  `Instance` in MessagePack in; a `Result<Solution, String>` in MessagePack out. The instances
  and solutions cross by the solvers' optional feature `serde`, their only dependency.
- **Given up, a diagram stops its worker**: asking another group's diagram while one is
  computed terminates the worker, and the next one starts another. A trap (a solver's panic)
  fails the diagram, and the worker is replaced the same way.
- **The UI follows one path on both targets** (`Solutions` in `workspaces/parts/diagram.rs`):
  the diagram started, its answer taken in at a later frame and cached under its instance's
  key; only how it is started differs, a thread or the worker.

## Alternatives considered

- **A second kind of job in the kernel's worker** (0066's plan): the worker runs its jobs one
  at a time, so a long diagram would hold the model's operations behind it; and a diagram given
  up could be stopped only by terminating that worker, its caches (meshes, solids) lost with it.
- **The diagram computed in slices across frames**: the solvers would have to be written to
  pause and resume, for a page that still runs slower while they search.
- **Threads in wasm** (`SharedArrayBuffer`, `wasm-bindgen-rayon`): they need the page served
  cross-origin isolated (COOP/COEP headers, which GitHub Pages does not set) and a nightly
  toolchain's atomics; one worker does what a diagram needs.

## Consequences

- A third wasm on the web, small (the solvers have no dependency but `serde`), loaded only
  when a diagram is asked.
- The solvers' `Instance` and `Solution` are serialisable (feature `serde`), so a change to
  their fields changes the messages too; the UI and the worker are built from the same
  revision, so nothing older is ever read.
- A progress and « Annuler », and the best plan shown while it searches (0066), need the solvers
  to report as they go: a message from the worker, later.
