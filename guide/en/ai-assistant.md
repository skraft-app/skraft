<!-- src: 97a12305ed9c -->
# Connecting an AI assistant

<!-- src: 9cfb05bcb678 -->
An AI assistant that can use MCP servers (Claude, for instance) can model in Skraft: describe
a part to it, it draws it; ask it for the dimensions of a piece of furniture, it reads them.
This page explains how to connect it, once and for all.

<!-- src: e9223f50b646 -->
## What it takes

<!-- src: 40fe1510b57b -->
- **Skraft installed** on the computer, on macOS, Windows or Linux
  ([Installing Skraft](install.md)). The web version cannot serve an assistant.
- **On macOS, Skraft opened once** and allowed ("Open Anyway", see
  [Installing Skraft](install.md)): until macOS has allowed it, it stops Skraft when the
  assistant launches it, without a message.
- **An assistant that can use MCP servers**: Claude Desktop, Claude Code, or another one whose
  documentation says so.

<!-- src: 0f2385134e3a -->
Skraft serves the assistant: the assistant launches the app with the `--mcp` option, and that
is how they talk. So it needs two things: the app's path, and this option.

<!-- src: 507f745fe9ea -->
## The app's path

<!-- src: d0fdbd9d11f4 -->
Depending on the system:

<!-- src: 8c598b129f3b -->
- macOS: `/Applications/Skraft.app/Contents/MacOS/skraft`
- Windows: `C:\Program Files\Skraft\skraft.exe`
- Linux: the downloaded AppImage file, wherever it was put

<!-- src: 7d84533308a2 -->
The simplest is to let Skraft write it: click the remote control mark, in the title bar left of
the “Preferences”, then choose “Copy the MCP Configuration”. The clipboard receives the whole configuration, with the app's path on this computer: all that is
left is to paste it.

<!-- src: 6954b8fb092b -->
## In Claude Desktop

<!-- src: 704873eb5e5a -->
1. Open Claude Desktop's settings, "Developer", then "Edit Config": the file
   `claude_desktop_config.json` opens.
2. Paste into it the configuration copied by Skraft, or write it by hand:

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

<!-- src: 96572ffbebc9 -->
   If the file already holds other servers, add only the `"skraft"` entry inside
   `"mcpServers"`.
3. Restart Claude Desktop.

<!-- src: 02bc9a3c870d -->
On Windows, the path is written with doubled backslashes:
`"C:\\Program Files\\Skraft\\skraft.exe"`.

<!-- src: cdd8a7a41223 -->
## In Claude Code

<!-- src: 8c6656645fa8 -->
One command is enough:

<!-- src: 0e9b30c60c6d -->
```sh
claude mcp add skraft -- /Applications/Skraft.app/Contents/MacOS/skraft --mcp
```

<!-- src: d4e2b7fdeebd -->
## In another assistant

<!-- src: c5eada041f74 -->
It asks for the same thing, in another form: as the command, the app's path; as the argument,
`--mcp`.

<!-- src: ff2b5a19fbe6 -->
## Working with the assistant

<!-- src: a644b3fdbdc3 -->
**Skraft open, “Remote Control” on** (“Turn On Remote Control”, in the mark's menu): the
assistant works in its window. What it does shows as
it goes and is undone like the rest; in the “Journal”, its actions are marked as the
“Pilot”'s. “Remote Control” stays on from one launch to the next, until it is stopped (“Stop
Remote Control”, in the mark's menu).

<!-- src: dee4fa2906a3 -->
**Otherwise**, the assistant works alone on a document of its own, without a window. To keep
its work, ask it to save it to a file, to open afterwards in Skraft.

<!-- src: 5cd364e08503 -->
Then just talk to it as to someone holding the mouse: "draw a 600 × 400 × 18 mm panel", "how
thick is the top shelf?", "paint the uprights in oak".

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 779e8177391c -->
- The assistant learns Skraft from Skraft itself: the way to model, its pitfalls, and the pages
  of this guide, those of the installed version. Nothing else to give it; for it to start at
  once, just ask it to "read Skraft's skill".
- It places the points at the dimensions it has computed, to the millimetre, without snapping
  to what passes nearby: its parts land where it planned them.
- Remote control accepts only the computer's own programs, never the network's. It is off by
  default.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 56bf98a95c0c -->
- [Going further](advanced.md): remote control and the journal.
- [Installing Skraft](install.md)
