---
name: translate-guide
description: Translate the Skraft user guide (guide/fr, the French reference) into another language, segment by segment — only the segments missing or gone stale — with the interface's words taken from that language's catalog, then make its images. Use when the user asks to translate the guide, to bring a translation up to date, or when the translations test fails.
argument-hint: "<language, e.g. en>"
---

# Translating the user guide

The guide's pages are written in French (`guide/fr/`), the reference. A translation lives in
`guide/<language>/`, one page per French page, same file name. How it is checked:
`docs/guide.md#translations`.

## Steps

1. **Language.** The argument; else ask. Its catalog `locales/<language>.yml` must exist (the
   interface's words come from it). A new language: create `guide/<language>/`.
2. **What to do.** `cargo build --workspace` first (never `cargo run -p`, it rebuilds SolidCore
   from scratch), then `target/debug/skraft-guide status <language>`: page by page, the
   French segments to translate, each with its mark (`<!-- src: <fingerprint> -->`), and the
   translated segments gone stale (their French changed or went). Nothing to do when every
   page says `ok`.
3. **The interface's words.** `target/debug/skraft-guide labels <language>`: every word
   the French pages quote between « », with its text in that language. Quote that text exactly,
   between “ ” (« » are French only). When two texts are given, pick the one of the key that
   fits the sentence (« Annuler » undoing is `menu.edit.undo`, “Undo”; in a dialog, “Cancel”).
4. **Translate only what `status` lists**, in place in `guide/<language>/<page>`:
   - each segment under its mark, the mark on the line before it, a blank line between
     segments, in the French order;
   - a stale segment: translate its new French and replace its mark; a segment whose French
     went: delete it with its mark;
   - leave every other segment as it is, even if you would word it otherwise: it was read.
5. **How to translate.** For anyone, as the French is: the user's words, not the code's.
   Keep the structure (one heading for one heading, one list for one list), the values typed
   (`18;300`, `<582;0;0>`, `2x`) and the code blocks unchanged. Images: the same file names,
   from `../images/<language>/`; their alt text translated. Keys named by their platform
   names (Option on Mac, Ctrl elsewhere).
6. **Check.** `target/debug/skraft-guide status <language>` says `ok` for every page;
   `cargo nextest run --workspace -E 'package(skraft-guide)'` passes
   (`apps/guide/tests/guide/translations.rs`, `pages.rs`: the quoted words, the images).
7. **Images.** `scripts/guide-shots.sh --language <language>` makes them in
   `guide/images/<language>/` (the app launched in that language). Look at one or two.
8. **Report** to the user what was translated (pages, segments) and what to read. Do not
   commit unless asked.
