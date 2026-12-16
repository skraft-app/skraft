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

<!-- src: 3bf7e93ed143 -->
Its mark, in the title bar left of the “Preferences”, is grey while it is off; a click opens its
menu: “Turn On Remote Control”, “Copy the MCP Configuration” or the page “Connect an AI
Assistant”. On, the mark is green and flashes at each request; its menu then offers to “Copy a
Test Command” or the MCP configuration, to open the “Journal” or to “Stop Remote Control”. It is
also set in the “Preferences”, “General” tab: “Remote control” and “Remote control port”. In the
journal, what the pilot did is marked as such.

<!-- src: 76447214808d -->
An AI assistant connects to it once and for all, then models in Skraft:
[Connecting an AI assistant](ai-assistant.md).
