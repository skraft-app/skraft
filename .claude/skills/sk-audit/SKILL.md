---
name: sk-audit
description: Audit the quality of Skraft's code — duplicates, a helper written again elsewhere, look-alikes of the kit's widgets, dead or obsolete code, tangled functions, costly patterns, code drifting from its design page — and report the findings ranked, without fixing them. Use when the user asks for a code quality check, a hunt for duplicates or a clean-up review of the codebase or part of it (not of a diff: that is /simplify or /code-review).
argument-hint: "[all | <rev> | <path>...]"
---

# Auditing the code's quality

`/simplify` and `/code-review` look at a diff. This audit looks at the code as it stands: what
went in over many branches and only shows across them — a helper written twice, a look drawn by
hand next to the kit's, a function grown to 300 lines, a comment citing a page that moved.

It **reports**; it does not fix. The user picks what is treated, each fix in its own branch.

What the tests and `scripts/check.sh` already hold is not reported: rustfmt, Clippy's default
lints, the raw egui buttons outside `kit/` (`kit/guard.rs`), the catalogs' keys, placeholders
and ellipses (`crates/i18n`), the guide's coverage.

## Steps

1. **Scope.** The argument, passed as is to the scan: none, the Rust files changed since the
   latest `v*` tag (the audit of a release's work); `all`, the whole workspace; a revision, the
   files changed since it — `main` on a branch before its merge (CLAUDE.md): there, what the
   branch adds weighs most, a copy dealt with before it gets callers of its own; paths, the
   files under them (`crates/tools`, `apps/skraft/src/workspaces/parts`). For `all`, say first that it reads ~400 files with one
   agent per area, and go on only on the user's yes.

2. **Mechanical pass.** `.claude/skills/sk-audit/scan.sh <argument>` (a Clippy build: a minute
   on a warm cache). It writes its lists under `target/sk-audit/` and prints, for the scope:
   Clippy past its default lints (long and tangled functions, clones, values passed by value),
   dead links between code and `docs/`, functions of the same name in several files (trait
   methods and tests left out), copied blocks (when `jscpd` is installed), unused
   dependencies (when `cargo-machete` is), the largest files. These are **candidates**, never
   findings: a same name is often a delegation (`Editor::group_bodies` calling the model's),
   a long function a flat `match` that reads fine. When a tool is missing, say so in the report
   with its install line; do not install it.

3. **Review by reading**, against the checklist below, starting from the candidates and going
   past them. Group the scope's files by area:

   | Area | Files |
   |---|---|
   | kernel | `crates/kernel` |
   | model | `crates/model` |
   | tools | `crates/tools` |
   | render and the small crates | `crates/render`, `crates/control`, `crates/i18n`, `crates/theme` |
   | the app's layer | `apps/skraft/src` but `workspaces/` |
   | the workspaces | `apps/skraft/src/workspaces` |
   | the other apps | `apps/*` but `skraft` |

   One area, or fewer than ~40 files: review alone. Otherwise one `general-purpose` agent per
   area, all in one message so they run in parallel. Each is given its files, the scan's lines
   that touch them (`target/sk-audit/*.txt`), the checklist, the finding format of step 5 and
   the rule *read both sides of a duplicate before calling it one; report nothing you have not
   read at its line*. Each returns its findings, not its reading.

4. **Verify.** Every finding kept is read again at its line, by you, not by the agent that
   found it: still there, really the same behaviour for a duplicate, not a choice a page or a
   decision record states (`docs/decisions/`, the page whose `code:` lists the file). Drop
   what does not hold; merge what several areas found.

5. **Report**, in the user's language, to `target/sk-audit/report.md` and in the conversation,
   ranked:

   - **À corriger / To fix** — a real duplicate that has already drifted (one copy fixed, not
     the other), a look-alike of a kit widget, a principle walked again beside its owner, code
     contradicting its page, a cost in a hot path.
   - **À considérer / Worth doing** — a duplicate still identical, a function worth splitting, a
     helper in the wrong crate, dead code.
   - **Mineur / Minor** — naming, a stale comment.

   Each finding: `file:line` (both sides for a duplicate), what, why it matters here, the fix
   proposed and its size (a line, a function, a branch). At most ~25, the most useful first; the
   rest counted, in the file. Then the scan's totals in one line, and the tools missing.

6. **Then stop.** Ask which findings to treat. A fix is a branch of its own
   (`scripts/new-worktree.sh <name>`), one change per commit. When `docs/REVIEW.md` exists (it
   is private, not every contributor has it), offer to add the findings put off to it; write
   there only on the user's yes.

## Checklist

**Duplicates** (decision 0089, one logic, one owner).
- A logic written outside its owner: a helper, grip, snap or tree walk the tools' kit
  (`docs/tools/kit.md`), a kernel type's method or a principle's page already holds; a walk
  kept in step with another by a comment (« as `x` does »). The fix calls the owner, extended
  by a parameter if need be.
- The same computation in two places, under one name or two: geometry (projections, a point
  on a plane, tolerances, circle and arc points), a path or selection walk, a unit conversion,
  a text built the same way. Which copy should stay, and in which crate: the lowest one both
  callers reach (`kernel` → `model` → `tools` → `apps/skraft`).
- Copied blocks between tools (`crates/tools/src/tools/`): states, previews, option handling a
  shared helper or the `Tool` trait's default could hold.
- In the app: a widget drawn by hand with the painter (`ui.painter()`, `allocate_exact_size` +
  rect + text) that looks like one of the kit's — `kit/guard.rs` only catches egui's buttons.
  `docs/ui/interface.md#widgets` lists the kit; two screens drawing alike move there.

**Place.** Logic in a layer above where it belongs (geometry in `apps/skraft`, document rules
in `tools`); a `pub` item only its own module or tests use; a user-facing text built in code
(`format!` of words, a literal `&str` shown) instead of a catalog key.

**Dead and obsolete.** `#[allow(dead_code)]`, `#[allow(unused…)]`, code commented out,
`TODO`/`FIXME`/`XXX` (what is not built goes to `docs/REVIEW.md`, not the code), a parameter
always passed the same value, a branch no caller reaches, compatibility code for a file format
older than v1's current revision (`docs/io/file-format.md#revisions`).

**Complexity.** A function past ~150 lines or deeply nested, where a split names its steps; a
file past ~2000 lines mixing several topics; a `match` whose arms repeat.

**Cost** (`docs/README.md`: performance is part of the design). Work repeated each frame that
could be kept; a clone, a `Vec` or a `String` allocated in a loop over occurrences, faces or
mesh vertices; a search through a list where an index exists
(`docs/decisions/0011-per-occurrence-costs-instances-and-indexes.md`); a kernel call on the UI
thread (`docs/model/kernel.md`).

**Docs.** Code that does otherwise than its page says (the page whose front matter's `code:`
lists the file); a comment not in English, or telling the history ("now", "used to", "was")
rather than the present; a page cited without its path.

**Errors.** `unwrap`/`expect` on data from a file, the user or the network outside tests; an
error dropped silently (`let _ =` on a `Result`, `.ok()` discarding what the user should see).
