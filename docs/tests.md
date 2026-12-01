---
status: under way
code: [crates/model/src/tests/operations.rs, crates/model/src/tests/unsampled.txt, apps/skraft/src/guide_coverage.rs, guide/undocumented.txt, apps/skraft/src/kit/guard.rs, crates/i18n/src/tests.rs, crates/kernel/tests/kernel/solidcore_quirks.rs]
---

# Tests

`cargo test --workspace` is the whole suite. A crate's unit tests sit in its `src/` (a
`tests/` module when they need the crate's inside), its tests through the public API in its
`tests/` folder, one binary per crate (each binary links the whole kernel).

**Why** inventories besides the tests: counting what tests name says little here — nearly every
operation and protocol method is already named in some test. What holds is a list of what
must be covered, read from the code, checked by a test against what is covered.

## Inventories

An inventory test reads a closed list from the code and fails on any item neither covered nor
listed in its waiting list. A waiting list **only goes down**: an item covered must leave it
(the test says so), a new item comes with its coverage, or joins the list visibly in its diff.

| What | Covered when | Waiting list | Test |
|---|---|---|---|
| Commands of the menus | quoted in a page of the guide | `guide/undocumented.txt` | `apps/skraft/src/guide_coverage.rs` ([User guide](guide.md#coverage)) |
| Tools | their page follows the template | `guide/tools.txt` (`waiting`) | `apps/skraft/src/guide_coverage.rs` ([User guide](guide.md#tool-pages)) |
| Variants of `Operation` | their sample passes the checks below | `crates/model/src/tests/unsampled.txt` | `crates/model/src/tests/operations.rs` |
| Raw egui buttons outside `kit/` | none left | ceilings per file | `apps/skraft/src/kit/guard.rs` ([Interface](ui/interface.md#widgets)) |
| Catalog keys | the same keys in every catalog | — | `crates/i18n/src/tests.rs` |

## Samples

Every variant of `Operation` has, or waits for, a **sample**: a small document built through
`History`, and the operation to apply to it. Each sample passes the same checks:

- the operation comes back equal from its JSON (the journal's form);
- applied, it changes the document (a sample that changes nothing shows nothing);
- the document comes back equal from its file, and gives the same bytes saved twice
  ([File format](io/file-format.md));
- undo brings back the state and the revision before, redo those after
  ([Undo / redo](model/undo.md)).

The variants are read from the enum's source, a sample's variant from its JSON: no list to keep
by hand. A sample is the plainest case of its operation; its behaviour stays tested in the
topic's own tests.

## SolidCore's quirks

The kernel's known bugs are reproduced on SolidCore alone in
`crates/kernel/tests/kernel/solidcore_quirks.rs`, each test asserting the bug is still there: run
first on an upgrade ([Crates](README.md#toolchain-and-dependencies)).
