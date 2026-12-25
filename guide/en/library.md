<!-- src: b360064f49eb -->
# The library

<!-- src: 4ba5e3a10460 -->
The “Library” panel lists the parts and modules in the document, and shows how many instances of
each there are in the model. The panel is hidden at first. To open it, choose “Library Panel” in the
[“Command Palette”](palette.md). On a [drawing](annotate.md#compositions) sheet, the same panel
lists the compositions.

<!-- src: 07fa740d1c29 -->
The panel has two tabs, “Parts” and “Modules”, each showing how many items it lists. In each tab,
“In Model” lists what is placed in the model, and “Unused” lists what no longer is. If you erase or
replace a part, it stays there, ready to be placed again.

<!-- src: 19f0c90fd570 -->
![The library, with two parts in the model](../images/en/library-01-panel.png)

<!-- src: 77cee49c372f -->
Type in the “Search” field to only see the names that contain what you type. Capitals and accents
are ignored: `etag` finds "Étagère". The buttons on the right of the field set how parts are
displayed: “Thumbnails” shows a picture of each part, and “List” shows one row per part.

<!-- src: 7be3e1b69aac -->
## Placing a part

<!-- src: 37190506cbf6 -->
To add an instance of a part or module, drag it from the library into the view. It follows the
pointer, which holds it by the origin of its axes, and it snaps to points and alignments as with
[“Move”](move.md). Click to place it, or press Esc to cancel. The instance goes into the module you
have opened or, if none is open, into the model.

<!-- src: b9e60afa64b5 -->
![Another instance of the large block, placed from the library](../images/en/library-02-placed.png)

<!-- src: 0390b0fc5d07 -->
## Managing the parts

<!-- src: dc5fd41ec9be -->
Click a part to choose it. Its name, material and dimensions appear in the “Entity Info”, where you
can change them. To open [its properties](parts.md#editing-a-part), double-click it, or right-click
it and choose “Edit”. There you can change its name, material, source and description.

<!-- src: 111e43ebf672 -->
The menu also has these commands:

<!-- src: d92e57e9bfd1 -->
- “Select Instances”: select all the instances of the part in the view.
- “Replace Selection”: replace the instances selected in the view with instances of this part. Each
  new instance takes the place of the old one.
- “Rename”, or F2 when the part is chosen: rename the part directly in the library.
- “Delete”: delete the part and all its instances.

<!-- src: d60943740870 -->
![After “Replace Selection”, the large block has replaced the small one, which is now unused](../images/en/library-03-replaced.png)

<!-- src: d75e6407db70 -->
To remove everything that is no longer used from the document, click “Purge” at the top of the
“Unused” section, or choose “Purge Unused” in the “Command Palette”.

<!-- src: 2bbe0e112703 -->
![The library after purging](../images/en/library-04-purged.png)

<!-- src: 82bad205bd4e -->
While a part is open, the library is grayed out. Close the part to place or manage parts. The module
you have opened and the modules that contain it are also grayed out, because you cannot place a
module inside itself.
