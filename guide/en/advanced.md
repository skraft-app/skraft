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

<!-- src: 74bdd24fa2b7 -->
While it is on, a mark in the title bar says so; its menu offers to “Copy a Test Command” or to
“Copy the MCP Configuration” (see below), to open the “Journal” or to “Stop Remote Control”. In
the journal, what the pilot did is marked as such.

<!-- src: d3d553924a3c -->
### Connecting an AI assistant

<!-- src: 442082654014 -->
An AI assistant that can use MCP servers (Claude, for instance) can model in Skraft: describe
a part to it, it draws it; ask it for the dimensions of a piece of furniture, it reads them.
Skraft serves it: the assistant launches the app with the `--mcp` option, and that is how they
talk. The app's path, depending on the system:

<!-- src: 8c598b129f3b -->
- macOS: `/Applications/Skraft.app/Contents/MacOS/skraft`
- Windows: `C:\Program Files\Skraft\skraft.exe`
- Linux: the downloaded AppImage file, wherever it was put

<!-- src: 717d6aab53a8 -->
In Claude Desktop, this server is added to its configuration file
(`claude_desktop_config.json`, opened from its settings, "Developer", "Edit Config"), then
Claude Desktop is restarted:

<!-- src: 3ec5dc740a1d -->
```json
{
  "mcpServers": {
    "skraft": {
      "command": "/Applications/Skraft.app/Contents/MacOS/skraft",
      "args": ["--mcp"]
    }
  }
}
```

<!-- src: 35a90b33d2cb -->
Rather than copying this text by hand, “Copy the MCP Configuration”, in the remote control mark's
menu, puts it on the clipboard, with the app's path on this computer: all that is left is to
paste it.

<!-- src: c0c7dd84516f -->
On Windows, the path is written with doubled backslashes:
`"C:\\Program Files\\Skraft\\skraft.exe"`. In Claude Code, one command is enough:

<!-- src: 0e9b30c60c6d -->
```sh
claude mcp add skraft -- /Applications/Skraft.app/Contents/MacOS/skraft --mcp
```

<!-- src: ff665da37f99 -->
Another assistant asks for the same: as the command, the app's path; as the argument, `--mcp`.

<!-- src: 641154a70a3b -->
If Skraft is open with “Remote Control” on, the assistant works in its window: what it does
shows as it goes, is undone like the rest, and the journal marks it as the pilot's. Otherwise,
it works alone on a document of its own, without a window: to keep its work, ask it to save it
to a file, to open afterwards in Skraft. “Remote Control” stays on from one launch to the next,
until it is stopped.
