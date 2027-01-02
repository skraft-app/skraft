---
name: sk-translate-guide
description: Translate the Skraft user guide (guide/fr, the French reference) into another language, segment by segment — only the segments missing or gone stale — with the interface's words taken from that language's catalog, then make its images. Use before a version's tag (the `/sk-changelog` skill's check says the translations lag), when the user asks to translate the guide or to bring a translation up to date, or when `scripts/check.sh --release` fails on the translations.
argument-hint: "<language, e.g. en>"
---

# Translating the user guide

The guide's pages are written in French (`guide/fr/`), the reference. A translation lives in
`guide/<language>/`, one page per French page, same file name. How it is checked:
`docs/guide.md#translations`. The translations catch up **before a version's tag**, not at each
change of the French: between two tags they lag, and `scripts/check.sh` says by how much.

## Steps

1. **Language.** The argument; else ask. Its catalog `locales/<language>.yml` must exist (the
   interface's words come from it). A new language: create `guide/<language>/`.
2. **What to do.** `cargo build --workspace` first (never `cargo run -p`, it rebuilds SolidCore
   from scratch), then `target/debug/skraft-guide status <language>`: page by page, the
   French segments to translate, each with its mark (`<!-- src: <fingerprint> -->`), and the
   translated segments gone stale (their French changed or went). Nothing to do when every
   page says `ok`. Then `target/debug/skraft-guide catalogs`: the texts missing from
   `locales/<language>.yml` are translated before the guide, which quotes them
   (`docs/ui/texts.md#catching-up`).
3. **The interface's words.** `target/debug/skraft-guide labels <language>`: every word
   the French pages quote between « », with its text in that language. Quote that text exactly,
   between “ ” (« » are French only). When two texts are given, pick the one of the key that
   fits the sentence (« Annuler » undoing is `menu.edit.undo`, “Undo”; in a dialog, “Cancel”).
4. **Translate only what `status` lists**, in place in `guide/<language>/<page>`:
   - each segment under its mark, the mark on the line before it, a blank line between
     segments, in the French order;
   - a segment listed may be translated already, under the same fingerprint, on another page or
     in git's history (a passage moved): take that text, its links brought up to date;
   - a stale segment: translate its new French and replace its mark; a segment whose French
     went: delete it with its mark;
   - leave every other segment as it is, unless the user asks to rewrite a page that reads
     badly: then rewrite its segments under their marks, unchanged (a mark follows the French,
     not the translation).
5. **How to translate.** The meaning, not the words: write what a native speaker would have
   written, reordering and splitting sentences freely inside a segment. For English, read
   `docs/english.md` first and follow it; its rules on calques hold for any language. For German, `docs/german.md` too. For
   anyone, as the French is: the user's words, not the code's. Keep the structure (one heading for one heading, one list for one list), the values typed
   (`18;300`, `<582;0;0>`, `x2`) and the code blocks unchanged. Images: the same file names,
   from `../images/<language>/`; their alt text translated. Keys named by their platform
   names (Option on Mac, Ctrl elsewhere).
6. **Check the texts.** Read the translation alone, without the French, and rewrite what has to
   be read twice; then check against the French that no fact was lost or added. A heading
   reworded changes its anchor: `grep` the links to it (`<page>.md#…`, `#…`). `target/debug/skraft-guide status <language>` says `ok` for every
   page; `SKRAFT_GUIDE_STRICT=1 cargo nextest run --workspace -E 'package(skraft-guide)'`
   passes but for images not made yet (`apps/guide/tests/guide/translations.rs`, `pages.rs`:
   the quoted words, the images; without `SKRAFT_GUIDE_STRICT` they hold French only).
7. **Images.** Only the scenarios that changed since the language's images were last made
   (the last `v*` tag: `git diff --name-only $(git describe --tags --abbrev=0 --match 'v*') --
   guide/scenarios guide/images/fr`; a French image's scenario is the one naming its shot,
   `grep -l '"<shot>"' guide/scenarios/*.json`), plus those of the images the strict check
   says are not made: `scripts/guide-shots.sh --language <language> <scenario>…` makes them in
   `guide/images/<language>/` (the app launched in that language; say first that windows will
   open). Never the whole guide without the user asking. Look at each image made; then the
   strict check above passes whole.
8. **Report** to the user what was translated (pages, segments) and what to read. Do not
   commit unless asked.
