---
status: under way
code: [scripts/check.sh, crates/model/src/tests/operations.rs, crates/model/src/tests/unsampled.txt, crates/model/src/tests/crossed.rs, crates/model/src/tests/crossed.txt, apps/skraft/src/guide_coverage.rs, guide/undocumented.txt, apps/skraft/src/kit/guard.rs, crates/i18n/src/tests.rs, crates/kernel/tests/kernel/solidcore_quirks.rs, fuzz/src/lib.rs, scripts/fuzz.sh]
---

# Tests

`cargo nextest run --workspace` is the whole suite (`cargo test --workspace` runs the same
tests, more slowly). A crate's unit tests sit in its `src/` (a `tests/` module when they need the
crate's inside), its tests through the public API in its `tests/` folder, one binary per crate
(`tests/<crate>/main.rs` and its modules: each binary links the whole kernel).

## Running them

- **While working**: the tests of the topic only, by name — `cargo nextest run --workspace
  stretch` (always `--workspace`: `-p` rebuilds SolidCore, [Crates](README.md)). When they
  are in an integration binary (`crates/model/tests`, `crates/kernel/tests`), name it too —
  `cargo nextest run --workspace --test model stretch`: only that binary is built, not every
  crate above the one changed. Unit tests have no such selector short of `-p`: the name alone.
- **Before a merge**: `scripts/check.sh`, once, on the tree that lands on `main` — the
  branch's. When `main` has moved since the branch left it (the script says so), merge `main`
  into the branch first, then check: the `merge --no-ff` lands that same tree, and the
  branch's worktree has the cache warm. It runs what the diff from the branch's base calls for:

  | The diff touches | Runs | Takes (warm cache) |
  |---|---|---|
  | `docs/`, `.claude/`, `.github/`, `scripts/`, `*.md` at the root, only | nothing | 0 s |
  | `guide/` too | the guide's tests (its binary, `guide_coverage`), the translations left to lag | 5 to 10 s |
  | anything else | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, the whole suite, the web's crates for wasm | 15 s to 2 min, the build's |

  A clean tree checked is noted in the repository's git folder (`skraft-checked`, shared by the
  worktrees) and not checked again: the `merge --no-ff` of a branch checked lands the same
  tree. The web's crates (`skraft`, `skraft-kernel-worker`, `skraft-packing-worker`) are
  checked for wasm with any code: code gated on the target escapes every other check, and
  `main`'s web build once broke unseen. `--full` runs everything whatever the diff;
  `--release`, before a version's tag, holds the translations too, the
  guide's ([User guide](guide.md#translations)) and the interface's
  ([Texts](ui/texts.md#catching-up)). On a tree already checked in full, it runs those two
  only: Clippy, the suite and wasm would say the same again.

  A merge's tree checked after all on `main` is checked where the build cache is warm: the main
  worktree when it is on `main`, else a worktree on `main` made with the cache (`scripts/new-worktree.sh merge-main
  main`, removed, `main` kept, by `scripts/drop-worktree.sh merge-main`) — never a bare `git
  worktree add`, which builds everything again (several minutes).

  A new worktree compiles only what differs from main's last build: its files the same as
  main's take main's times (`scripts/same-times.py`), Cargo judging by them. `main`'s cache is
  brought up to date in the background once a merged worktree is dropped
  (`scripts/warm-main.sh`); a worktree asked for meanwhile waits for it.
- **On a pull request**: every check, in CI (`.github/workflows/checks.yml`), the guide's
  translations left to lag.

nextest runs every test in a process of its own, all side by side, where `cargo test` runs the
binaries one after another: the suite takes the time of its CPU over the cores, not the sum of
its binaries. A test over 2 s is flagged `SLOW` (`.config/nextest.toml`): split it — the stretch
fuzz shares its cases among 8 tests — or make it lighter. No doctests (`doctest = false` in each
crate): a doc example is not run; a test that has no test is turned off (`test = false`), an
empty binary costing its build all the same.

**Why** checks scoped by the diff: the tests run in 12 s, but a merge took tens of minutes
when every one also built everything again, and translated the guide and made its images again
for a change that touched neither. A finer scope (the crates changed and those using them)
would save seconds of the 12, the build being due anyway: not worth a missed test.

**Why** nextest: on 2026-11-30, 1150 tests ran in 54 s under `cargo test` (31 binaries in
turn, doctests compiled for none), in 14 s under nextest. The build after a change is the rest
(12 to 16 s), the whole tree's when the cache is cold (`main` moved: 1 to 2.5 min).

**Why** `--test` while working: a name filter runs fewer tests, but every test binary is built
first, and the build is the time. Measured on 2026-12-12, warm, after touching
`crates/model/src/lib.rs`: the filter alone 27 to 29 s (model, tools, the app's lib, control,
guide, mcp built again), `--test model` 6 s (model only); `--lib`, every library's unit tests,
saves 2 to 5 s only, every crate above the change being built all the same. `--workspace
--test` keeps the features unified as usual: the dependencies are not built again.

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

## Crossed operations

What follows an operation — the parts made again from their source, the linked machinings, the
moved sources ([Generators](model/generators.md)) — depends on what else the document holds,
which a sample leaves out. `crates/model/src/tests/crossed.rs` keeps **one document where it all
meets**: a cabinet and its copy, paneled, its equal sides sharing a part, its top rounded, its
bottom sliced, its shelf imprinted in both sides; a plank's equal slabs and a peg imprinted in
one tapered base. Every operation that changes the model is played on every place of it
(`plays`), about 950 cases. A refusal with a reason is an answer; else:

- its two passes agree ([the kernel](model/kernel.md)), never « out of step »;
- each part it changed has the shape its recipe gives, computed again apart;
- the document comes back equal from its file;
- one undo takes it back whole;
- where it moves nothing apart (a part detached, made unique, the whole stretched), the links
  stay seated, their sources filling what they cut.

**A new operation is added once**, in `plays`, where it applies, never combined by hand with the
others; a new mechanism following the operations joins the document. A test fails while a variant
of `Operation` is neither played nor in `APART`, the operations changing neither shapes nor
places.

`crossed.txt` lists what is known wrong, by cause; it only goes down: a case mended and still
listed fails too. The cases are shared among 16 tests. The long form also plays them on the
second copy of each part, and stretches the whole after each (about 35 s on every core): run it
after a change to what follows the operations, with
`cargo nextest run --workspace --run-ignored only -E 'test(/crossed/)'`.

## Fuzzing

A file can come from anyone ([File format](io/file-format.md#untrusted-files)): reading one
must never panic, abort, run out of memory or take seconds. `scripts/fuzz.sh <target> [seconds]`
feeds the reading with inputs libFuzzer mutates (`cargo-fuzz`), in `fuzz/`, a workspace of its
own:

| Target | Its input | What it reaches |
|---|---|---|
| `skraft_zip` | a `.skraft` file's bytes | the ZIP, its limits |
| `skraft_entries` | the file's entries (`\0@@ <name>\n` then the bytes), put into a ZIP as they come | the JSON, the document's checks, the B-reps |

Both open the file as the app does (`skraft_fuzz::open`): its view, its picture, its document,
then a display mesh of each of its solids. A kernel panic counts, although the desktop app
catches it: on the web it aborts the app. `skraft_entries` mutates three times in four through
its JSON (`skraft_fuzz::mutate_json`): a value changed — a number pushed to an extreme or taken
from elsewhere in the entry, an item dropped or doubled, a subtree copied over another — the
JSON kept valid; the fourth time its bytes.

The seeds are the guide's scenarios' models (`skraft-guide save`, [User guide](guide.md)), with
a dictionary of their keys; the corpus grows in `fuzz/corpus/`, kept between runs, ignored by
git. An input that fails, in `fuzz/artifacts/`, becomes a test in the crate where it fails, its
record a fixture when it needs one (`crates/kernel/tests/fixtures/absurd-vertex.json`).
`SKRAFT_FUZZ_REPORT=1` on a target run with `-runs=0` over a corpus says how far each input
went: refused and why, or read and its solids meshed.

It runs on demand, not in `scripts/check.sh` nor in CI: its first build takes some 40 minutes
(SolidCore built again with the coverage instrumentation, in `fuzz/target/`), then seconds.
Without a sanitizer (`-s none`): the repository's stable toolchain, safe Rust needing none.

**Why** a JSON-aware mutation: mutated byte by byte, the JSON breaks at once, and most inputs
stop at its syntax. On the same corpus, five minutes of it added 17 % of coverage, and twice
as many solids reached the mesher.

## SolidCore's quirks

The kernel's known bugs are reproduced on SolidCore alone in
`crates/kernel/tests/kernel/solidcore_quirks.rs`, each test asserting the bug is still there: run
first on an upgrade ([Crates](README.md#toolchain-and-dependencies)).
