# Cutting solvers

The solvers that lay lengths on bars and parts on sheets — guillotine cuts, spacing, margins,
stages, several stocks at a cost, offcuts kept —, their lower bounds, the checker of every solution
and the bench that measures them live in a repository of their own:
[skraft-app/skraft-packing](https://github.com/skraft-app/skraft-packing). How they work:
[its design page](https://github.com/skraft-app/skraft-packing/blob/main/docs/model/packing.md);
what was tried and measured: [its experiments](https://github.com/skraft-app/skraft-packing/blob/main/docs/experiments.md).

## In Skraft

- **A pinned dependency**: `skraft-packing` in the workspace's `Cargo.toml`, by a git `rev`;
  `model` builds the solvers' instances from a parts list group (`crates/model/src/cutting.rs`)
  and the app shows their diagrams ([Cutting plans in the parts list](../decisions/0066-cutting-plans-in-the-parts-list.md)):
  `linear` for « Barre », `sheet` for « Guillotine », `rectangle` for « Rectangle ».
  It is built optimised in the dev profile too.
- **Off the interface's thread**: a diagram is computed on a thread on desktop, and on the web
  in a worker of its own, `apps/packing-worker` (`web/packing-worker.js`, built into
  `dist/web/packing/`), started at a document's first diagram
  ([0071](../decisions/0071-cutting-diagrams-in-a-web-worker-of-their-own.md)). It is sent a
  problem's name and the solver's instance in MessagePack (the solvers' feature `serde`) and
  answers a `Result<Solution, String>`: a stock too small is no error, the solution places what
  it holds and `skraft_packing::unplaced` tells the rest; a diagram given up, or a solver's panic, terminates
  the worker and the next diagram starts another (`apps/skraft/src/system/packing.rs`, on the
  app's web workers' `system/web_worker.rs`, as the kernel's and the images').
- **Units**: the solvers take integers; Skraft gives them lengths in tenths of a millimetre and
  a stock's cost from its material's price ([0064](../decisions/0064-material-standards-and-parts-list-groups.md)),
  converted by the model: the solvers see one integer cost per stock.
- **Working on both at once**: a `[patch."https://github.com/skraft-app/skraft-packing"]`
  section in `Cargo.toml` pointing at a local checkout, removed before committing; a change of
  the solvers lands in their repository first, then Skraft moves its `rev`.

**Why** a repository of their own (2026-12-01): the solvers build in seconds without the
modeller, keep their experiments, attempts and rules apart, and Skraft takes them as it takes
SolidCore. Their decisions, first taken here as
[0062](../decisions/0062-cutting-plans-our-own-solver-measured-against-packingsolver.md) and
[0063](../decisions/0063-cutting-plans-workshop-criteria.md), go on in their repository
([its decisions](https://github.com/skraft-app/skraft-packing/tree/main/docs/decisions), from
0001); the copies here are no longer updated.
