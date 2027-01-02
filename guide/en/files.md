<!-- src: 39091ec87721 -->
# Files and documents

<!-- src: c486e5c1ee07 -->
## The start page

<!-- src: c956aeedb776 -->
The start page appears when you launch Skraft. It lets you create a “New Document”, “Open a File” or
“Import a STEP or SKP File”, and lists your “Recent Files”. To return to it later, click the Skraft
logo at the top left of the title bar, or choose “Start Page” in the [“Command
Palette”](palette.md).

<!-- src: 409cde4e85ba -->
![The start page](../images/en/files-01-start.png)

<!-- src: 6664e27b510b -->
## The “File” menu

<!-- src: ec068d16be2e -->
![The “File” menu](../images/en/files-02-menu.png)

<!-- src: d5c399a380bb -->
- “New” opens an empty document in a new tab.
- “Open” opens a Skraft file (`.skraft`), or the Skraft files in a `.zip` archive. A model opened from
  an archive does not have a file of its own yet, so “Save” asks you where to save it.
- “Import” opens a STEP file, a format that CAD software can read, or a SketchUp file (`.skp`),
  including its modules. Anything hidden in SketchUp, either directly or by its tag, is also hidden
  in Skraft. You can show it from the “Navigator” (see [The view](view.md)). It is not counted in
  the “Parts list” as long as it stays hidden. The allowances, the number of layers and the
  “Symmetric” setting given to a part in OpenCutList are imported with it. As in OpenCutList, the
  largest dimension of a part becomes its length and the smallest its thickness, unless its axes are
  locked there. You can change them afterward with “Reorient”.
- “Save” and “Save As” save the document to a `.skraft` file. Some websites, including GitHub, do not
  accept this file type. To attach a model there, first compress its file to a `.zip` in the Finder or
  File Explorer.
- “Close Tab” closes the document. If it has unsaved changes, Skraft offers to save them.
- “About Skraft” shows the version and the license, and “User Guide” opens this guide.
- “Quit” closes Skraft.

<!-- src: 06da0df1953d -->
The menu also lists the files you opened most recently. Click one to open it again.

<!-- src: f555d6d5c280 -->
These are the shortcuts (use ⌘ on a Mac and Ctrl on other systems):

<!-- src: d9c4304d30b8 -->
| Command | Shortcut |
|---|---|
| “New” | ⌘N or ⌘T |
| “Open” | ⌘O |
| “Import” | ⌘I |
| “Export” | ⌘E |
| “Save” | ⌘S |
| “Save As” | ⇧⌘S |
| “Close Tab” | ⌘W |

<!-- src: 7da33bfa7958 -->
## Automatic saving

<!-- src: 0505b1b61304 -->
Skraft automatically saves a copy of any document you have changed, a few seconds after each change.
This copy is separate: only “Save” writes to the document's own file. Skraft may close before you
have saved, because of an error, because the computer was turned off or because the browser tab was
closed. In that case, it offers to recover your documents the next time you launch it. The “Recover
Unsaved Work” dialog lists them, with the time each one was last saved automatically.

<!-- src: b834c26cbdc3 -->
- “Recover” reopens the documents with their unsaved changes. You can then save them.
- “Ignore” discards them.
- If you click outside the dialog, Skraft asks again the next time you launch it.

<!-- src: c5d00f13308f -->
If Skraft stopped because of an error, the dialog also shows the cause. “Report the Error” copies
the error report and opens a prefilled issue on GitHub, which you complete and send yourself (you
need a GitHub account). The issue is public. Your name and the names of your files are removed from
the report, but read it through before you send it. The last few seconds of work before the error
may be missing.

<!-- src: 546e3a1bbf9c -->
## Exporting

<!-- src: f5f8c0a62d08 -->
“Export” saves all or part of the model for use in other software. STEP keeps the exact solids, SKP
is for SketchUp, and STL and 3MF are for 3D printing. SKP, STL and 3MF turn curved surfaces into
flat facets. Use “Facets” to choose how fine they are.

<!-- src: fb2e95bf3f2f -->
For 3D printing, 3MF is the most complete format. Each part is a separate object, in its place and
with its color, so you can move or rotate it individually in your slicer. Measurements are in
millimeters. STL combines everything into a single mesh without colors, and slicers read its
measurements as millimeters.

<!-- src: b1a30f26908f -->
The dialog opens with the format you last used. Use the “Presets” menu to save formats under a name,
such as "STL for the printer" or "SKP for the client", and apply them in one click. The menu also
contains “My defaults”.

<!-- src: e74644913a1e -->
![The “Export” dialog](../images/en/files-03-export.png)

<!-- src: 5d555dcfa23e -->
## Tabs

<!-- src: f645ff25ecae -->
Each open document has a tab in the title bar. A dot after the name means that the document has
unsaved changes. Click `+` to open a new document. Use “Next Tab” and “Previous Tab” to switch
between documents, or press Ctrl+Tab and Ctrl+Shift+Tab. These shortcuts use Ctrl on a Mac too.

<!-- src: 822e41c0accd -->
![Two open documents](../images/en/files-04-tabs.png)

<!-- src: b25f423d967d -->
Use “Check for updates” to find out whether a newer version is available.
