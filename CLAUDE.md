# Skraft

A simple, intuitive 3D modeller on real solids: exact B-reps computed by the SolidCore kernel,
100 % Rust, native (macOS, Windows, Linux) and WebAssembly. How it is designed: start at
[docs/README.md](docs/README.md), then read only the page of the topic at hand.

## Build, run, test

- `cargo build --workspace`, `cargo nextest run --workspace`: always `--workspace`, never
  `-p <crate>` (it unifies the dependencies' features differently and rebuilds SolidCore from
  scratch); a program runs with `cargo run --bin <name>`, its dependencies' features its own
  package's (a worktree clones a `cargo build --workspace`'s cache: after a `cargo clean`,
  build main so, not only `cargo run`). While working, only the topic's tests, by name; before
  a merge, `scripts/check.sh` once, on the tree that lands on `main` (`main` moved: merge it
  into the branch first): the checks the diff calls
  for, none for docs, the guide's for the guide, all for code
  ([docs/tests.md](docs/tests.md#running-them)).
- Run the app from the debug build, `cargo run --bin skraft` (`target/debug/skraft`); never
  `--release` to try something (a full rebuild).
- Web: `scripts/build-web.sh` (into `dist/web`), then `scripts/serve-web.sh` (`--https` for a
  phone or a tablet on the local network: [docs/ui/touch.md](docs/ui/touch.md)).
- User guide (`guide/`): `cargo run --bin skraft-guide -- check` plays its scenarios,
  `scripts/guide-shots.sh` makes its images again ([docs/guide.md](docs/guide.md)).
- Drive a running app: launch it with `SKRAFT_CONTROL=1` (and `SKRAFT_CONTROL_PORT` for a port
  of its own), then `scripts/control.sh <method> [json]` or the `skraft-mcp` server
  ([docs/control-protocol.md](docs/control-protocol.md)). Before the first input, check that
  `app.state`'s `instance.pid` is the app just launched: on a port already taken, it starts
  without its channel and the other app answers. In Air, the app « Instances Skraft »
  (`.air/apps/`) lists the running apps and launches, saves or stops one.
- One worktree per piece of work: `scripts/new-worktree.sh <name> [--build]` makes
  `../skraft-<name>` with main's build cache; `scripts/drop-worktree.sh <name> [--unmerged]`
  removes it, its cache and its branch.
- Code quality: `/sk-audit [all | <rev> | <path>]` reports duplicates, look-alikes of the kit,
  dead code, costs and drift from the docs, ranked, without fixing them (since the last tag by
  default). Before a code branch's merge, `/sk-audit main` on it: its copies and logics
  without their owner are dealt with in the branch, before they get callers of their own.
- Once merged (or given up): `/sk-close [<name>]` closes the piece of work: what landed, what was
  learned and where it goes, what is left, its worktree.

## Crates

`crates/`: `kernel` (SolidCore, the B-rep record) → `model` (document, operations) and `render`
(wgpu, no egui, no document) → `tools` (editor, tools and their kit `tools/kit/`, inferences; no
GPU) → `apps/skraft`
(egui app). Also `control` (control protocol), `i18n`, `theme`, `guide-files` (the guide's
folder and images' densities, for `apps/guide` and `apps/guide-site`); `apps/kernel-worker` (the
kernel in a web worker), `apps/packing-worker` (the cutting solvers in another), `apps/import` (a `.skp` or STEP file to a `.skraft` file),
`apps/skraft-mcp` (MCP server over the control protocol, shipped as the app's `skraft --mcp`),
`apps/guide` (the user guide's scenarios, [docs/guide.md](docs/guide.md)). The cutting solvers are a repository of their
own, `skraft-packing`, pinned in `Cargo.toml` ([docs/model/packing.md](docs/model/packing.md)):
work on them there, with its bench and its rules.

`apps/skraft/src`: the app's layer (`kit/`, `window/`, `dialogs/`, `system/`) and the
workspaces' (`workspaces/common/`, then one folder per workspace, each with `cards/` and
`dialogs/`); where a new file goes: [docs/ui/interface.md](docs/ui/interface.md#the-apps-code).

## Conventions

- **Docs and code comments in English.** User-facing texts only in the catalogs,
  `locales/fr.yml` (the reference) and `locales/en.yml` with the same keys (a test checks it) —
  the other languages (`locales/de.yml`) are caught up before a version's tag only
  ([docs/ui/texts.md](docs/ui/texts.md#catching-up)) —
  never literal strings in the code. No `…` in the catalogs: the code appends it.
- **Natural English, not translated French** ([docs/english.md](docs/english.md)): read it
  before writing the guide's English, a changelog entry, an English text of the catalogs or a
  docs page. Commit messages too: full sentences, every one with its subject and its verb.
- **Action tools are named by an infinitive verb** (« Copier en ligne », « Unir »); the drawing
  tools by what they make (« Cuboïde », « Prisme »), their « Dessiner » group giving the verb.
- **A tool ported from OpenCutList copies its interaction** (states, picking, previews, keys),
  not only its algorithm.
- **Interface elements are built once, in `apps/skraft/src/kit/`**: before drawing a button,
  field, row, card, modal box or 2D overlay, read
  [docs/ui/interface.md#widgets](docs/ui/interface.md#widgets) and take the kit's widget
  (`IconButton`, `segmented`, `option_button`, `LabelButton`, `framed_field`…). No raw
  `egui::Button`, `ui.button`, `selectable_label` or `.selected()` outside `kit/`: when the kit
  lacks a variant (a size, a lit state, a look), add it to the kit's widget and its doc line,
  then use it — never a local look-alike. What two screens draw alike moves there.
- **One logic, one owner** ([0089](docs/decisions/0089-one-logic-one-owner.md)): a
  computation, an interaction piece or a principle of operation is written once, in its owner;
  every other place calls it — copies drift apart, and each drift is a bug.
  - *Owners*: a kernel type's method for geometry on it (`Stretch`, `Corner`, `Frame`…); the
    tools' kit for what tools share (picking, boxes, planes, grips, snaps:
    [docs/tools/kit.md](docs/tools/kit.md)); for a principle crossing features (how a stretch
    walks the tree, when a part made follows its source, the scope « Celle-ci / toutes »), the
    module its design page names.
  - *Before writing* a helper, a grip, a snap or a walk of the tree, search for its owner: the
    kit's page, the principle's page and its `code:`, the methods of the types at hand, a grep
    of the logic's words.
  - *Close but not equal*: make the existing one the shared one, a parameter for the
    difference, in the lowest crate both callers reach; never an adapted copy.
  - *A principle has one traversal*, its owner's: a feature plugs into it (a hook, a plan it
    reads) instead of walking again; the principle's page lists the features using it.
  - A comment « as `x` does » over a second copy, or two copies kept alike by hand, is a
    function to share, not a note.
  - *When sharing costs more than it saves* (behaviours truly apart, a cost in a hot path), ask
    before writing; the decision and its *Why* go to the owner's page.
- **Performance is part of the design**: measure (bench, timing tests) and optimise where it
  helps.
- **Versions**: `0.0.x` are test builds, x going up by one at each build sent to testers,
  a number never reused. **File format v1 until `0.1.0`**, the version that locks it: no
  format version bumps nor compatibility code in the model; a mechanical change may bring a
  step on the JSON that converts older files (the manifest's `revision`,
  [docs/io/file-format.md](docs/io/file-format.md#revisions)), all dropped at `0.1.0`;
  otherwise a build that breaks older files says so in its changelog entry.
- **Design docs** ([docs/](docs/README.md)): a page describes the present state; a short
  *Why* keeps the reasons that still hold; structuring decisions and their alternatives go to
  `docs/decisions/`. Code comments cite a page by its path (`docs/model/bodies.md`). A change
  of design updates its page in the same branch.
- `docs/REVIEW.md` is private (ignored by git, linked into every worktree): the todo, risks
  and reviews. What is not built yet goes there, not into the design pages.
- **A feature brings its page in the user guide** (`guide/fr/`, French, for anyone), with its
  scenario and its images, in the same branch: a test fails while a command is neither quoted
  in a page nor listed in `guide/undocumented.txt`, a list that only goes down
  ([docs/guide.md](docs/guide.md#coverage)); its files (page, scenario, shots) named in
  English, the French being the text only, its images made again for the scenarios it
  touches only. French is written; the other languages (`guide/en/`, `guide/de/`) catch up before a
  version's tag, with `/sk-translate-guide <language>` and their images: between two tags they
  may lag, `scripts/check.sh --release` refusing a tag while they do
  ([docs/guide.md](docs/guide.md#translations)).
- `CHANGELOG.md`: one entry per `v*` tag, for users, written with the `/sk-changelog` skill,
  which runs `scripts/check.sh --release` first. A commit that answers an issue quotes it
  (`#84`): the entry credits who opened it from there, as [CONTRIBUTING.md](CONTRIBUTING.md)
  promises (`scripts/changelog.sh --uncredited` lists who is missing).
- **The project's Claude Code skills** (`.claude/skills/`, shared with every contributor) are
  named `sk-<name>` (`/sk-changelog`), apart from Claude Code's own commands. They rely only on
  what the repository holds, never on the private `docs/REVIEW.md` unless it exists.
