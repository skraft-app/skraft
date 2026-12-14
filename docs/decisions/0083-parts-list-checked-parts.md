# Parts are checked in the parts list, apart from the 3D selection

- Status: accepted (2026-12-14; steps 1 and 2 built)
- Design: [Parts list](../ui/parts-list.md#checked-parts)
- Follows [0069](0069-resource-editors-in-modal-boxes.md) (the 3D selection filters the list,
  which selects nothing) and [0082](0082-parts-list-filter.md) (the search)

## Context

OpenCutList lets a user tick some parts of a group (`selectionPartIds` in
`jquery.ladb.tab-cutlist.js`): its row actions then act on all of them — one properties box with
the values they share, their highlight, their drawing — and its cutting diagrams lay out only
them. The list here had no such subset: the 3D selection and the search filter it, but a
diagram of some parts of a group, or one change of material for five of its parts, meant
selecting them in the view one by one.

## Decision

- **Check boxes in the list, apart from the 3D selection**: the list's own set of rows. Checked,
  a part is not selected in the view: the 3D selection filters the list, so selecting there would
  narrow the list down to the rows checked.
- **OpenCutList's interaction**: the box a row's last mini-tool, after its pencil; the group's
  at the right of the name's header (checks all, or unchecks all when some are); a double click
  on a row's box checks or unchecks the group. One group at a time.
- **Another selection or search unchecks every part**, as OpenCutList's « Générer » does: the
  parts checked were picked among the rows shown.
- **For the session**, never in the file. No shortcut.
- **What a row checked does**, in three steps, each merged alone:
  1. the boxes and their state; a row checked hovered lights and marks every row checked
     (built);
  2. the group's cutting diagram of the parts checked only, its button and box saying so
     (built);
  3. a row checked clicked, or its pencil, opens one box for all the parts checked, a field
     whose values differ shown as such, « Valider » applying only the fields changed, in one
     step.

## Alternatives considered

- **Checking selects in the view** (one selection): the list, filtered by the 3D selection,
  would shrink to the rows checked at the first box.
- **Checked parts across groups**: a properties box for any parts, but a cutting diagram of a
  subset of one group only; OpenCutList keeps one group, and so does the group's header box.
- **Kept through a new search or selection**: a search typed would keep parts out of sight
  checked, the actions then acting on rows not shown.
