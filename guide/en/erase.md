<!-- src: f620cc43c3c1 -->
# Erase

<!-- src: 0b1b00c51cc7 -->
“Erase” erases with a click the part, the module or the guide under the pointer, or everything
the mouse passes over while dragging. With Shift held, it hides instead of erasing, or shows a
hidden part again.

<!-- src: cf5e5d7caea9 -->
Where: the “Selection” group, on the left of the ribbon, in every tab. Shortcut: E.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: ffb9fe53299f -->
1. Choose “Erase”.

<!-- src: f6d362e9ef50 -->
   ![“Erase” in the ribbon's “Selection” group](../images/en/erase-01-tool.png)

<!-- src: 8ff5fe604593 -->
2. Click what to erase: here the middle board.

<!-- src: 6dd922e3968b -->
   ![The middle board erased](../images/en/erase-03-erased.png)

<!-- src: 034600253e44 -->
To erase several, drag the mouse over them: everything it passes over is erased on release.
Escape, before releasing, gives it up.

<!-- src: a5f6779984ea -->
The current selection is not erased: the tool lets it go when it starts. To erase the
selection, it is the Delete key, or “Erase” in the “Edit” menu ([Editing](editing.md)).

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: a8e0f95ff8d0 -->
“Erase” takes no typed value.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: d0f87a7fb43d -->
![The “Selection” option of “Erase”, numbered as below](../images/en/erase-02-options.png)

<!-- src: 75677a3010b7 -->
1. **“Selection”: “Context”**: a click erases the part or the module under the pointer, at the
   level of the context open.
2. **“Selection”: “Parts”**: a click erases the part under the pointer, at any depth.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: 56677e362367 -->
| Step | Key | Effect |
|---|---|---|
| Any | Shift held | Hide instead of erasing; show a hidden part again |
| Any | drag | Erase everything passed over, on release |
| Dragging | Escape | Give it up |
| Any | Tab | Switch from “Context” to “Parts”, and back |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 6d24c8a1f2fa -->
- A hidden part stays in the model, but leaves the “Parts list” while it is hidden; it is
  brought back from the “Navigator” ([The view](view.md)).
- With “Show Hidden Items”, hidden parts show see-through: with Shift held, a click shows one
  again, which already looks, under the pointer, as it will come back. Dragging, the first part
  touched decides for all: visible, the gesture hides; hidden, it shows again.
- Erasing is undone as the rest: “Undo” (⌘Z).

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: d27e7f41b2ef -->
- [Select](select.md): take parts to act on them.
- [Editing](editing.md): erase the selection, undo.
