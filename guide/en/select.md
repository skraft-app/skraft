<!-- src: 68bd9a13669e -->
# Select

<!-- src: 80cf1845acb2 -->
“Select” takes parts and modules in the view, to act on them next: move them, copy them, erase
them, set their material in the “Entity Info”. It is the tool you come back to after each other
one.

<!-- src: 8bac88fe64cc -->
Where: the “Selection” group, on the left of the ribbon, in every tab. Shortcut: Space.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: f35fcf0104dd -->
1. Choose “Select”, or press Space.

<!-- src: 7522a8d86ec8 -->
   ![“Select” in the ribbon's “Selection” group](../images/en/select-01-tool.png)

<!-- src: ffbba751f34e -->
2. Click a part: it is selected, its edges in blue.

<!-- src: 7da63c31fd65 -->
   ![The middle board selected](../images/en/select-03-picked.png)

<!-- src: f9bf61db2d89 -->
3. To take several, drag a rectangle. Dragged to the right, it takes what it holds wholly;
   dragged to the left, what it touches.

<!-- src: 54332b63ca9b -->
   ![Seen from above, a rectangle dragged to the right took the first two boards](../images/en/select-04-window.png)

<!-- src: da0f59da28f7 -->
Shift + click adds a part to the selection, or takes it out. A click in the void empties the
selection.

<!-- src: 39866074da0e -->
A double click on a module goes into it: its parts are then taken one by one. A double click on
a part opens it, to work on its solids. A click outside the item open, or a double click in the
void, goes back out one level ([How Skraft models](modelling.md)).

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 16123778f40f -->
“Select” takes no typed value.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 99d85e67f092 -->
The option shows in the context's card, under the ribbon, and is kept from one time to the next.
It holds for every tool that takes parts.

<!-- src: 3c73c4e319a8 -->
![The “Selection” option, numbered as below](../images/en/select-02-options.png)

<!-- src: 2650b3a8dd88 -->
1. **“Selection”: “Context”**: a click takes the part or the module under the pointer, at the
   level of the context open: in the model, a module is taken whole.
2. **“Selection”: “Parts”**: a click takes the part under the pointer, at any depth, without
   going into its modules. A list, under the pointer, then lets you go up to one of the modules
   holding it.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: 56caf0124743 -->
| Step | Key | Effect |
|---|---|---|
| Any | Shift + click | Add or remove a part |
| Any | drag to the right | Window: take what the rectangle holds wholly |
| Any | drag to the left | Crossing: take what the rectangle touches |
| Any | double click | Go into a module, open a part, or go out of it |
| Any | Tab | Switch from “Context” to “Parts”, and back |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: c7b8f0425508 -->
- A guide near the pointer is taken before the part under it.
- In an open part, the click and the rectangle take its bodies, blanks and machinings alike, in
  the same way ([Grouping and ungrouping](bodies.md)).
- “Select All” (⌘A) takes everything at the level open ([Editing](editing.md)).
- Changing the “Selection” option empties the selection.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: fdd6076072a8 -->
- [Erase](erase.md): erase with a click.
- [Editing](editing.md): cut, copy, paste, erase the selection.
- [How Skraft models](modelling.md): modules, open parts.
