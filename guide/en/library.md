<!-- src: b360064f49eb -->
# The library

<!-- src: e4ab1b77720a -->
The “Library” panel shows the document's parts and assemblies, each with the number of its
instances in the model. It is hidden at first: it is shown through the
[“Command Palette”](palette.md): “Library Panel”. On a sheet of the
[drawing](annotate.md#compositions), the same panel shows the compositions.

<!-- src: 1c54747fd483 -->
Two tabs, “Parts” and “Assemblies”, each with the number of what it shows. In each, “In Model”
lists what is placed; “Unused”, what no longer is: a part erased or replaced stays there, ready
to be placed again.

<!-- src: 19f0c90fd570 -->
![The library: two parts in the model](../images/en/library-01-panel.png)

<!-- src: 18cb09b89a54 -->
The “Search” field keeps only the names holding what is typed, ignoring case and accents:
`etag` finds “Étagère”. On its right, “Thumbnails” shows each part as a picture, “List” one row
per part.

<!-- src: 7be3e1b69aac -->
## Placing a part

<!-- src: 59fd802cf756 -->
Dragging a part or an assembly from the library into the view places one more instance of it:
it follows the pointer, held by the origin of its axes, with the inferences of
[“Move”](move.md); a click puts it down, Esc gives it up. It is placed in the assembly open, if
there is one, otherwise in the model.

<!-- src: b9e60afa64b5 -->
![One more instance of the large block, taken from the library](../images/en/library-02-placed.png)

<!-- src: 0390b0fc5d07 -->
## Managing the parts

<!-- src: dc5fd41ec9be -->
A click on a part chooses it: the “Entity Info” shows it, its name, its material, its
dimensions, to be changed there. A double-click, or “Edit” in its menu (right click), opens
[its box](parts.md#editing-a-part): its name, its material, its source, its description.

<!-- src: 111e43ebf672 -->
The menu also offers:

<!-- src: d92e57e9bfd1 -->
- “Select Instances”: selects in the view all the instances of the part;
- “Replace Selection”: the instances selected in the view become instances of this part, each
  in its place;
- “Rename”, or F2 on the part chosen: renames it in place;
- “Delete”: deletes the part and all its instances.

<!-- src: d60943740870 -->
![“Replace Selection”: the small block replaced by the large one, unused](../images/en/library-03-replaced.png)

<!-- src: d75e6407db70 -->
“Purge”, at the head of the “Unused”, or “Purge Unused” in the “Command Palette”, takes out of
the document everything no longer used.

<!-- src: 2bbe0e112703 -->
![After the purge](../images/en/library-04-purged.png)

<!-- src: 937c565dd81f -->
While a part is open, the library is greyed out: close it to place or manage the parts. The
assembly open, and those holding it, are greyed out too: they are not placed into themselves.
