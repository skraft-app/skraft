---
status: under way
code: [.claude/skills/sk-translate-guide/SKILL.md, guide/de, locales/de.yml]
---

# Writing German

How to write the German of the user guide (`guide/de/`). The rules of
[Writing English](english.md) hold here too: translate the meaning and not the sentence, one
idea per sentence, name the thing, the main point first, the ordinary word. This page adds what
is particular to German. The word for each notion is in the
[German glossary](ui/texts.md#german-glossary).

**The test**: would a German-speaking cabinetmaker have written the sentence that way, without
ever having seen the French?

## Rules

1. **Steps are in the infinitive**: "Eine Fläche anklicken." A sentence that must address the
   reader says "Sie", never "du" nor "man" where "Sie" fits.
2. **A step is a full instruction.** Several actions in a row are joined with "und" or split into
   sentences, not strung together with "dann": "Die Tiefe eingeben, zum Beispiel `100`, und mit
   der Eingabetaste bestätigen."
3. **The result comes in its own sentence**, not after a colon: "Eine Fläche anklicken. Die Ebene
   wird auf diese Fläche gesetzt." A colon introduces a list, an example or a term's definition.
4. **Say what results with "sodass"**, not with "um … zu" when the subject is not the one acting:
   "schneidet die Ansicht auf, sodass das Innere der Teile sichtbar wird".
5. **A verb rather than a participle or a noun**: "Wenn Sie eine andere Tiefe eingeben, …", not
   "Eine andere Tiefe, `60`, verschiebt sie". No elliptical clause without a verb in running text.
   A caption, a table cell and a list's short definition may go without.
6. **Name the thing** instead of "die von 18", "derjenige", "das andere" or a "sie" whose noun is
   far away: "die 18 mm dicken Teile". The French "on" and "c'est là que" have no counterpart.
7. **No French figures**: things do not "nehmen", "tragen", "behalten" or "loslassen" what they
   select, show, keep or deselect. A tool *wählt … aus*, a button *ist beschriftet mit*, a setting
   *bleibt gespeichert*, a selection *wird aufgehoben*.
8. **Units** where a bare number could be read as a quantity: "18 mm dick". Values to type stay
   exactly as the user types them (`18;300`).
9. **Headings without an article** when they name a rubric: "Optionen", "Tasten".

## Fixed wordings

The same thing is said the same way on every page.

| For | Write |
|---|---|
| Where a command is | Der Befehl befindet sich auf der Registerkarte “Prüfen” in der Gruppe “Schnitt”. |
| A command in a group's menu | Der Befehl befindet sich auf der Registerkarte “Bauen” im Menü ▾ der Gruppe “Umgestalten”. |
| Its shortcut | Tastenkürzel: S. |
| No shortcut | Ein Tastenkürzel ist standardmäßig nicht belegt. |
| Confirming a value | mit der Eingabetaste bestätigen |
| Going back a step | einen Schritt zurückgehen |
| A key held down | bei gedrückter Umschalttaste |
| The pointer over something | den Mauszeiger auf … bewegen |
| Undoing in one go | Rückgängig zu machen ist dabei nur ein einziger Schritt. |

## Before handing over

Read the German alone, without the French beside it, and rewrite every sentence that has to be
read twice. Then check it against the French once more: no fact lost, none added.

**Why** these rules: a German-speaking reader found the first translation too close to the French
([#67](https://github.com/skraft-app/skraft/issues/67)), and approved the infinitive and the
page `guide/de/section.md` rewritten this way.
