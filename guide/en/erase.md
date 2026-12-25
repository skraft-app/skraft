<!-- src: f620cc43c3c1 -->
# Erase

<!-- src: 0b1b00c51cc7 -->
Click with “Erase” to erase the part, module or guide under the pointer, or drag to erase everything
the pointer passes over. Hold Shift to hide parts instead of erasing them, or to show a hidden part
again.

<!-- src: cf5e5d7caea9 -->
Where: “Selection” group, on the left of the ribbon, in every tab. Shortcut: E.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: ffb9fe53299f -->
1. Choose “Erase”.

<!-- src: f6d362e9ef50 -->
   ![“Erase” in the ribbon's “Selection” group](../images/en/erase-01-tool.png)

<!-- src: 8ff5fe604593 -->
2. Click what you want to erase, here the middle board.

<!-- src: 6dd922e3968b -->
   ![The middle board has been erased](../images/en/erase-03-erased.png)

<!-- src: 034600253e44 -->
To erase several items, drag over them. Everything the pointer passes over is erased when you
release the button. To cancel, press Esc before you release it.

<!-- src: a5f6779984ea -->
“Erase” does not erase the current selection: it clears it when the tool starts. To erase the
selection, press Delete or choose “Erase” from the “Edit” menu ([Editing](editing.md)).

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: a8e0f95ff8d0 -->
You cannot type a value with “Erase”.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: d0f87a7fb43d -->
![The “Selection” option of “Erase”, numbered as below](../images/en/erase-02-options.png)

<!-- src: 75677a3010b7 -->
1. **“Selection”: “Context”**: click to erase the part or module under the pointer, at the level you
   have opened.
2. **“Selection”: “Parts”**: click to erase the part under the pointer, no matter how deeply it is
   nested.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: 56677e362367 -->
| Step | Key | Effect |
|---|---|---|
| Any | Hold Shift | Hide instead of erasing, or show a hidden part again |
| Any | Drag | Erase everything the pointer passes over, when you release the button |
| Dragging | Esc | Cancel |
| Any | Tab | Switch between “Context” and “Parts” |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 6d24c8a1f2fa -->
- A hidden part stays in the model, but it is left out of the “Parts list” for as long as it is
  hidden. You can show it again from the “Navigator” ([The view](view.md)).
- With “Show Hidden Items”, hidden parts appear see-through. Hold Shift and click one to show it
  again. When you hover over it, you already see it as it will look. If you drag, the first part you
  touch decides what happens to all of them: if it is visible, the parts are hidden; if it is
  hidden, they are shown again.
- You can undo erasing like any other change, with “Undo” (⌘Z).

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: d27e7f41b2ef -->
- [Select](select.md): select parts to work on them.
- [Editing](editing.md): erase the selection, undo.
