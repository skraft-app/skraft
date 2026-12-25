<!-- src: 97a12305ed9c -->
# Connecting an AI assistant

<!-- src: 9cfb05bcb678 -->
An AI assistant that supports MCP servers, such as Claude, can model in Skraft. Describe a part and
the assistant draws it, or ask for the dimensions of a piece of furniture and it reads them from the
model. This page explains how to connect your assistant. You only need to do it once.

<!-- src: e9223f50b646 -->
## What you need

<!-- src: 40fe1510b57b -->
- **Skraft installed** on your computer, on macOS, Windows or Linux (see [Installing
  Skraft](install.md)). Assistants cannot use the web version.
- **On macOS, Skraft opened once** and allowed to run ("Open Anyway", see [Installing
  Skraft](install.md)). Until you do this, macOS blocks Skraft without any message when the
  assistant tries to start it.
- **An assistant that supports MCP servers**: Claude Desktop, Claude Code or any other assistant
  whose documentation says it does.

<!-- src: 0f2385134e3a -->
Skraft acts as a server for the assistant. The assistant starts the app with the `--mcp` option and
communicates with it that way. It therefore needs two things: the path to the app and this option.

<!-- src: 507f745fe9ea -->
## The path to the app

<!-- src: d0fdbd9d11f4 -->
The path depends on your system:

<!-- src: 8c598b129f3b -->
- macOS: `/Applications/Skraft.app/Contents/MacOS/skraft`
- Windows: `C:\Program Files\Skraft\skraft.exe`
- Linux: the AppImage file you downloaded, wherever you put it

<!-- src: 7d84533308a2 -->
The easiest way is to let Skraft write it for you. Click the remote control icon in the title bar,
to the left of the “Preferences”, then choose “Copy the MCP Configuration”. This copies the complete
configuration, including the path to the app on your computer. All you have to do is paste it.

<!-- src: 6954b8fb092b -->
## In Claude Desktop

<!-- src: 704873eb5e5a -->
1. In the Claude Desktop settings, choose "Developer", then "Edit Config" to open the file
   `claude_desktop_config.json`.
2. Paste the configuration you copied from Skraft, or type it yourself:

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
   If the file already contains other servers, only add the `"skraft"` entry inside `"mcpServers"`.
3. Restart Claude Desktop.

<!-- src: 02bc9a3c870d -->
On Windows, double the backslashes in the path: `"C:\\Program Files\\Skraft\\skraft.exe"`.

<!-- src: cdd8a7a41223 -->
## In Claude Code

<!-- src: 8c6656645fa8 -->
Run this command:

<!-- src: 0e9b30c60c6d -->
```sh
claude mcp add skraft -- /Applications/Skraft.app/Contents/MacOS/skraft --mcp
```

<!-- src: d4e2b7fdeebd -->
## In another assistant

<!-- src: c5eada041f74 -->
Other assistants need the same information, in a different form. The command is the path to the app,
and the argument is `--mcp`.

<!-- src: ff2b5a19fbe6 -->
## Working with the assistant

<!-- src: a644b3fdbdc3 -->
**If Skraft is open and “Remote Control” is on** (choose “Turn On Remote Control” in the menu of the
icon), the assistant works in the Skraft window. You see what it does as it happens, and can undo it
like anything else. In the “Journal”, its actions are attributed to “Remote control”. “Remote
Control” stays on the next time you start Skraft, until you choose “Stop Remote Control” in the menu
of the icon.

<!-- src: dee4fa2906a3 -->
**Otherwise**, the assistant works on its own document, without a window. To keep its work, ask it
to save the document to a file, which you can then open in Skraft.

<!-- src: 5cd364e08503 -->
Then talk to it as you would to someone holding the mouse: "draw a 600 × 400 × 18 mm panel", "how
thick is the top shelf?", "paint the uprights in oak".

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 779e8177391c -->
- The assistant learns how to use Skraft from Skraft itself: how to model, what to watch out for,
  and the pages of this guide for the version you have installed. You do not need to give it
  anything else. To get it started right away, ask it to "read Skraft's skill".
- It places points at the exact dimensions it has calculated, to the millimeter, without snapping to
  anything nearby. Its parts end up exactly where it planned them.
- Remote control only accepts programs running on your computer, never from the network. It is off
  by default.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 56bf98a95c0c -->
- [Going further](advanced.md): remote control and the journal.
- [Installing Skraft](install.md)
