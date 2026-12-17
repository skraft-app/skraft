# One logic, one owner

- Status: accepted (2026-12-17)
- Design: [The tools' kit](../tools/kit.md), [Principles](../README.md#principles)

## Context

Skraft grows by features built one after the other, many ported from OpenCutList, each in its
own branch. A feature that needs what another already does tends to write it again for its
case: the copy works, the tests pass, and nothing ties it to the original. Over time one copy
is fixed and the other is not — a bug that shows only in the feature nobody was looking at,
and a fix that must first find every copy.

The audit of 0.0.17's work (`/sk-audit`, 2026-12-17) showed the three forms it takes:

- **An interaction piece written per tool**: the Profile's and the Prism's fillet grips had
  drifted (one placed at the corner's depth, not the other) before they were shared; the scan
  still finds copied blocks between « Trancher » and « Rogner », between the two copy tools.
- **A principle of operation walked again by a feature crossing it**: the stretch of parts
  made (`crates/model/src/generators/stretch.rs`) walks the stretched tree again, alongside
  `make_occurrences`, held in step by a comment (« As `make_occurrences` does »); the images
  of parts made are sorted three times per stretch.
- **A method missing on a type**: turning a stretch the canonical way, written in the twins'
  key and in the generators' grouping.

The app's interface had the same problem and solved it with its kit
([interface](../ui/interface.md#widgets)), a page listing it and a test refusing egui's raw
buttons: screens stopped drawing look-alikes.

## Decision

1. **A logic has one owner; the others call it.** A computation, an interaction piece or a
   principle of operation is written once. Its owner is, by kind: a kernel type's method for
   geometry on that type (`Stretch`, `Corner`, `Frame`…); the tools' kit
   ([docs/tools/kit.md](../tools/kit.md)) for what tools share; for a principle crossing
   features (how a stretch walks the tree, when a part made follows its source, the scope
   « Celle-ci / toutes »), the module its design page names.
2. **Before writing, search for the owner**: the kit's page, the principle's page and its
   `code:`, the methods of the types at hand, a grep of the logic's words.
3. **Close but not equal: share it, then vary it.** The existing one becomes the shared one,
   with a parameter for the difference, in the lowest crate both callers reach
   (`kernel` → `model` → `tools` → `apps/skraft`); never an adapted copy.
4. **A principle has one traversal.** A feature plugs into its owner's walk (a hook, a plan it
   reads) instead of walking again; the principle's page lists the features using it.
5. **Prose in step is a function to share.** A comment such as « as `x` does » over a second
   copy, or two copies kept alike by hand, is not allowed.
6. **When sharing costs more than it saves** (behaviours truly apart, a cost in a hot path),
   the case is discussed before it is written; the decision and its *Why* go to the owner's
   page.
7. **Checked as early as possible**: `/sk-audit main` on a branch before its merge (its copied
   blocks found by `jscpd`), not only once per release.

## Alternatives considered

- **Audit once per release, fix then.** What 0.0.17 did: by then the copies have callers and
  tests of their own, sometimes a drift already; folding them in is a branch each.
- **A test refusing the comments that keep copies in step.** Searched over the code: one real
  case. Copies show in the code, not in their comments; `jscpd` and the audit find them.
- **Sharing after the third copy** (the usual « rule of three »). Here the second copy is
  already the risk: two tools ported from one OpenCutList handler must behave alike, and a
  principle walked twice is two places to keep right.

## Consequences

- The tools' kit is a page of its own, listing what tools share; pieces still inside a tool
  (the profile grips in `profile.rs`) are listed where they are, moved when it helps.
- A feature crossing a principle may cost a change of the principle's owner (a hook, a plan)
  rather than a local walk: more work at first, one place to fix afterwards.
- The copies found before this decision are folded in branch by branch, not all at once.
