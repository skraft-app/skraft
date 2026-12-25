---
status: under way
code: [.claude/skills/sk-translate-guide/SKILL.md, .claude/skills/sk-changelog/SKILL.md, guide/en, locales/en.yml, CHANGELOG.md]
---

# Writing English

How to write the English that people read: the user guide (`guide/en/`), the changelog, the
interface's texts, commit messages and these pages. The project thinks in French, so its
English tends to be French with English words. This page says how to avoid that.

**The test**: would someone who has never seen the French understand the sentence on first
reading, and would a native speaker have written it that way?

## Rules

1. **Translate the meaning, not the sentence.** Read the whole French segment, put it aside,
   then say the same thing in English. Reorder, split or merge sentences freely. What must
   survive is every fact, not the word order.
2. **Name the thing.** English does not carry a noun over with "the one", "the ones", "that of"
   or a bare number. Repeat the noun: "the 18 mm parts", not "the 18 ones".
3. **One idea per sentence.** Split at the French colon or semicolon. A colon in English
   introduces a list or an explanation. It does not join two statements.
4. **Give every sentence a subject and a verb**, commit bodies included. No "Hovered, a row
   lights up its parts": write "Hover over a row to highlight its parts".
5. **Address the reader.** In the guide, "you" and the imperative: "Click the row to open…",
   not "A click on the row opens…".
6. **Put the main point first**, then the condition or the exception. Leave out asides that
   repeat what the sentence already says.
7. **Use the ordinary word**: a table *appears*, a button *is* on the right, a setting *is
   saved*. Tables do not "show", titles do not "carry" or "bear", and pages do not "recall".
8. **Write units** where a bare number could be read as a quantity: "18 mm thick", not "of 18".
   Values to type stay exactly as the user types them (`18;300`).
9. **American English only**, spelling and words: color, center, gray, millimeter, modeling.
   Never mix it with British English, even within a file that still holds some: new text is
   American, and a text you rewrite becomes American. A label quoted from the interface is
   copied from `locales/en.yml` as it is, until the label itself is corrected there.

## Phrases to replace

| Instead of | Write |
|---|---|
| The parts are grouped as they are bought: the 18 ones of a sheet together, the 22 ones apart. | Parts are grouped the way you buy the material: all parts cut from 18 mm sheets are in one group, those cut from 22 mm sheets in another. |
| The “Summary” gives each group on a line. | The “Summary” provides an overview, with one line per group. |
| The table shows on the left. | The table appears on the left. |
| The button which bears the workspace's name | The button labeled with the workspace's name |
| Hidden parts not counted | Hidden parts are not counted |
| A dot clicked again lets its face go. | Click a dot again to deselect its face. |
| Panels of a thickness | Panels of a given thickness |
| Dates are written the way of the interface's language. | Dates follow the format of the interface language. |
| The whole step goes now, what was undone before it still to redo. | The whole step is now rolled back. Earlier undone steps can still be redone. |

## Before handing over

Read the English alone, without the French beside it, and rewrite every sentence that has to
be read twice. Then check it against the French once more: no fact lost, none added.

**Why** a page and not a test: the checks of the guide hold what can be counted (every segment
translated, every label exact). Whether a sentence reads well takes a reader.
