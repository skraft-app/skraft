<!-- src: fb6843c23d1e -->
# Going further

<!-- src: 68576e0911a3 -->
Three commands of the [“Command Palette”](palette.md) help to understand what Skraft does: to report a
problem, measure a slowness, or let a program drive the app.

<!-- src: 5df607d18554 -->
## The render statistics

<!-- src: a28b6c8f99c0 -->
“Render Statistics” shows, in a corner of the view, what drawing it costs: the frames per
second, the time of each frame, the triangles and lines drawn. Useful to say, when reporting a
slowness, where it lies. The same command hides them.

<!-- src: e8e31fc35a8c -->
The first line names the graphics card used: a computer may have two. In a browser, it is not known
and the line is missing.

<!-- src: 11563a286fc8 -->
“Instances” counts the parts drawn in the frame, “Off the view” those left out because they lie
outside the view: zooming in on a part of the model, the first goes down, the second up.
“Refined parts” counts the parts seen closely, drawn with finer facets, and the finest tier used
(from 1 to 4).

<!-- src: cb1c96a19cb1 -->
![The render statistics](../images/en/advanced-01-stats.png)

<!-- src: 40372923dec4 -->
## The journal

<!-- src: 34f7521556cb -->
“Journal” opens a window listing what the document went through: the clicks and the typing,
the tools chosen, the operations done and the kernel's computations, with their time.

<!-- src: 2fe62bcf16b2 -->
![The journal of a document where a cuboid was just drawn](../images/en/advanced-02-journal.png)

<!-- src: 6153144f665c -->
The lists at the top choose which events to show, and whose: the “User”, the “Pilot” (remote
control) or “All”. “Copy” copies the events shown, to attach to a problem report. The second tab
lists the computations the kernel failed; “Copy Job” copies one, enough to replay it and fix it.

<!-- src: b19061d5630f -->
## Remote control

<!-- src: dc62f79d711e -->
“Remote Control” lets a program on this computer — a script, an AI assistant — drive Skraft:
choose the tools, click, read the model. It is off by default, and accepts only the computer's
own programs. The web version does not have it.

<!-- src: 9c827faa153c -->
Its mark, in the title bar left of the “Preferences”, is grey while it is off; a click opens its
menu: “Turn On Remote Control”, “Copy the MCP Configuration” or the page “Connect an AI
Assistant”. On, the mark is green and flashes at each request; its menu then offers, in this
order, to “Stop Remote Control”, then to “Open the Control Console” or to “Open the Journal”,
and last to “Copy a Test Command” or to “Copy the MCP Configuration”. It is also set in the
“Preferences”, “General” tab: “Remote control” and “Remote control port”. In the journal, what
the pilot did is marked as such.

<!-- src: 76447214808d -->
An AI assistant connects to it once and for all, then models in Skraft:
[Connecting an AI assistant](ai-assistant.md).

<!-- src: a7073f621c3e -->
### The control console

<!-- src: cf59e6366017 -->
“Open the Control Console” opens, in the browser, the “Control Console”: a way to try by hand
what a program can ask of Skraft, without writing or installing anything.

<!-- src: e0704201af76 -->
- On the left, the control's “Methods”, sorted in a tree by what they act on: `model`, then its
  components (`.components`), their bodies (`.bodies`)… Each is named there by its verb (`list`,
  `edit`…), and says whether it only reads (“reads”) or changes something (“changes”). The
  “Filter” field searches their full names.
- In the middle, the method chosen: what it does, then its parameters in a “Form” (a point is
  entered as three numbers, a list grows with “Add”), or in “JSON” for whoever prefers to write
  it. “Send” (⌘ Enter, or Ctrl Enter) runs it in Skraft, as if a program had asked: what it does
  shows in the window and is undone like the rest.
- Below, Skraft's “Response”, which unfolds; for `app.screenshot`, the image of the view.
- The “History” keeps the last calls: a click loads one again, its parameters included.

<!-- src: 6bdfac98ac4b -->
For instance, `tool.input` with the inputs `tool` → `cuboid`, two `click` at the points
`0, 0, 0` and `600, 400, 0`, then `vcb` → `18` draws a 600 × 400 × 18 mm panel.

<!-- src: b0030f5afc0a -->
The console works only while remote control is on, and only when opened from that menu: the
address it opens holds the key Skraft changes at each launch. If Skraft was launched again, the
console says so; just open it again from the menu.
