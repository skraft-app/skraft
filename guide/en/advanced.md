<!-- src: fb6843c23d1e -->
# Going further

<!-- src: 68576e0911a3 -->
Three commands in the [“Command Palette”](palette.md) let you see what Skraft is doing. Use them to
report a problem, find out why something is slow, or let a program control the app.

<!-- src: 5df607d18554 -->
## Render statistics

<!-- src: a28b6c8f99c0 -->
“Render Statistics” shows, in a corner of the view, how much work it takes to draw the model: the
number of frames per second, the time per frame, and the number of triangles and lines. When you
report that Skraft is slow, these figures help to find the cause. Use the same command to hide them.

<!-- src: e8e31fc35a8c -->
The first line is the name of the graphics card in use, since some computers have two. This line is
missing in the browser, where the name is not available.

<!-- src: 11563a286fc8 -->
“Instances” is the number of parts drawn, and “Off the view” is the number of parts skipped because
they are outside the view. When you zoom in on one area of the model, the first number goes down and
the second goes up. “Refined parts” is the number of parts seen up close, which are drawn with finer
facets, followed by the finest level in use (from 1 to 4).

<!-- src: cb1c96a19cb1 -->
![Render statistics](../images/en/advanced-01-stats.png)

<!-- src: 40372923dec4 -->
## The journal

<!-- src: 34f7521556cb -->
“Journal” opens a window that lists everything that happened in the document: clicks, typed values,
tools chosen, operations and kernel computations, with the time each took. The kernel is the part of
Skraft that computes solids.

<!-- src: 2fe62bcf16b2 -->
![The journal of a document after drawing a cuboid](../images/en/advanced-02-journal.png)

<!-- src: 6153144f665c -->
Use the lists at the top to choose which events to show, and whether to show those of the “User”,
those of the “Pilot” (remote control) or “All”. “Copy” copies the events displayed, so that you can
attach them to a problem report. The second tab lists the computations that failed. “Copy Job”
copies one of them, with everything needed to reproduce and fix the problem.

<!-- src: b19061d5630f -->
## Remote control

<!-- src: dc62f79d711e -->
“Remote Control” lets a program on your computer, such as a script or an AI assistant, control
Skraft: choose tools, click and read the model. It is off by default, and only accepts programs
running on the same computer. It is not available in the web version.

<!-- src: 9c827faa153c -->
The remote control icon is in the title bar, to the left of the “Preferences”. It is gray when
remote control is off. Click it to open a menu with “Turn On Remote Control”, “Copy the MCP
Configuration” and the “Connect an AI Assistant” page. When remote control is on, the icon is green
and flashes at each request. The menu then contains, in this order, “Stop Remote Control”, “Open the
Control Console”, “Open the Journal”, “Copy a Test Command” and “Copy the MCP Configuration”. You
can also use the “Remote control” and “Remote control port” settings in the “General” tab of the
“Preferences”. In the journal, everything done by remote control is marked as such.

<!-- src: 76447214808d -->
You only need to connect an AI assistant once. It can then model in Skraft whenever you like: see
[Connecting an AI assistant](ai-assistant.md).

<!-- src: a7073f621c3e -->
### The control console

<!-- src: cf59e6366017 -->
“Open the Control Console” opens the “Control Console” in your browser. There, you can try out by
hand everything a program can ask Skraft to do, without writing or installing anything.

<!-- src: e0704201af76 -->
- The “Methods” are on the left, in a tree arranged by what they act on: `model`, then its
  components (`.components`), their bodies (`.bodies`) and so on. Each method is named by its verb
  (`list`, `edit`…) and marked “reads” if it only reads, or “changes” if it changes something. Use
  the “Filter” field to search by full name.
- The selected method is in the middle, with a description followed by its parameters. Fill them in
  with the “Form”, where a point is three numbers and “Add” makes a list longer, or write them as
  “JSON” if you prefer. “Send” (⌘ Enter, or Ctrl Enter) runs the method in Skraft, as if a program
  had requested it. You see the result in the Skraft window and can undo it like anything else.
- The “Response” from Skraft is below, and you can expand it. For `app.screenshot`, it is the image
  of the view.
- The “History” keeps your latest calls. Click one to load it again with its parameters.

<!-- src: 6bdfac98ac4b -->
For example, you can draw a 600 × 400 × 18 mm panel with `tool.input` and these inputs: `tool` →
`cuboid`, two `click` inputs at the points `0, 0, 0` and `600, 400, 0`, then `vcb` → `18`.

<!-- src: b0030f5afc0a -->
The console only works while remote control is on, and only if you open it from the menu, because
its address contains a key that changes each time Skraft starts. If you have restarted Skraft, the
console tells you so. Simply open it again from the menu.
