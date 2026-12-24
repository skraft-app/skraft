<!-- src: 39091ec87721 -->
# Files and documents

<!-- src: c486e5c1ee07 -->
## The start page

<!-- src: c956aeedb776 -->
At launch, the start page offers a “New Document”, to “Open a File” or to “Import a STEP or SKP
File”, and lists the “Recent Files”. You come back to it with a click on Skraft's logo, at the
top left of the title bar, or with “Start Page”, in the [“Command Palette”](palette.md).

<!-- src: 409cde4e85ba -->
![The start page](../images/en/files-01-start.png)

<!-- src: 6664e27b510b -->
## The “File” menu

<!-- src: ec068d16be2e -->
![The “File” menu](../images/en/files-02-menu.png)

<!-- src: 0b80b4b83e8e -->
- “New” opens an empty document in a new tab.
- “Open” opens a Skraft file (`.skraft`).
- “Import” opens a STEP file, which CAD software reads, or a SketchUp one (`.skp`), with its
  modules. What is hidden in SketchUp, directly or by its tag, comes hidden: it is shown from the
  “Navigator” ([The view](view.md)), and it does not count in the “Parts list” while it stays
  hidden.
- “Save” and “Save As” write the document to a `.skraft` file.
- “Close Tab” closes the document; if it has unsaved changes, Skraft offers to save them.
- “About Skraft” gives the version and the license, and “User Guide” opens this guide.
- “Quit” closes Skraft.

<!-- src: 06da0df1953d -->
The menu also lists the last files opened, to open again with a click.

<!-- src: f555d6d5c280 -->
Their shortcuts (⌘ on Mac, Ctrl elsewhere):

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
Skraft saves the modified documents by itself, a few seconds after each change, aside: the
document's file is written only by “Save”. If Skraft closes while these documents are not saved —
a stop on an error, the computer turned off, the browser tab closed —, it offers them at the next
launch, in “Recover Unsaved Work”: the list of the documents and the time they were last saved.

<!-- src: b834c26cbdc3 -->
- “Recover” opens them again, with their unsaved changes, to be saved afterwards.
- “Ignore” drops them.
- A click beside the box puts the question off to the next launch.

<!-- src: c5d00f13308f -->
After a stop on an error, the box gives its cause, and “Report the Error” copies its report and
opens a prefilled report on GitHub, for you to complete and send yourself (a GitHub account is
needed). This report is public: your name and those of your files are taken out of it, but read
it again before sending it. The very last seconds of work before the stop may be missing.

<!-- src: 546e3a1bbf9c -->
## Exporting

<!-- src: f5f8c0a62d08 -->
“Export” writes the model, or part of it, for other software: in STEP, with the exact solids;
in SKP for SketchUp; in STL or 3MF for 3D printing. These last three cut curved surfaces into
facets, finer or coarser as set by “Facets”.

<!-- src: fb2e95bf3f2f -->
For printing, 3MF is the most complete: each part is an object of its own, in its place, with
its colour, which the slicer moves or turns on its own; measurements are in millimetres. STL
puts everything in a single mesh, without colour; slicers read it in millimetres.

<!-- src: b1a30f26908f -->
The box opens again on the last export's format. The “Presets” menu keeps named formats ("STL
for the printer", "SKP for the client") taken back in one click, and “My defaults”.

<!-- src: e74644913a1e -->
![The “Export” box](../images/en/files-03-export.png)

<!-- src: 5d555dcfa23e -->
## The tabs

<!-- src: f645ff25ecae -->
Each open document has its tab in the title bar; a dot after the name flags unsaved changes.
The `+` opens a new document. “Next Tab” and “Previous Tab” go from one to the other, from the
keyboard Ctrl+Tab and Ctrl+Shift+Tab, on Mac too.

<!-- src: 822e41c0accd -->
![Two open documents](../images/en/files-04-tabs.png)

<!-- src: b25f423d967d -->
“Check for updates” tells whether a newer version is out.
