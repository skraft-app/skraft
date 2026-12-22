---
status: built
code: [apps/skraft/src/commands.rs, apps/skraft/src/app.rs, apps/skraft/src/app/, apps/skraft/src/workspaces/drawing/commands.rs, apps/skraft/src/system/control.rs, apps/skraft/src/window/titlebar.rs, crates/control/src/server.rs]
---

# Command registry and external driving

Every action of the interface is a command of one registry, by a stable id: the title bar, the
ribbon, the view bar, the native menu, the command palette, the keyboard and the control channel
all go through it. This page covers the registry, the changeable shortcuts, the command palette
and the control channel that lets a script drive the app; the protocol spoken on that channel
has its own page ([Control protocol](../control-protocol.md)).

## Registry

- `apps/skraft/src/commands.rs` (`COMMANDS`): every command has a **stable id** (`edit.undo`,
  `tool.move`, `view.top`…), a label (a catalog text), its menu (`commands::Menu`) and a default
  shortcut. The app says whether it is enabled (or checked) and runs it. The File menu (title
  bar, macOS menu bar, [Title bar and native menus](title-bar.md)), the ribbon
  ([Workspaces and ribbon](ribbon.md)), the view bar ([View bar](view-bar.md)) and the keyboard
  come from it (the active tool's own keys — Esc, arrows, Tab, Delete, typed values — stay apart:
  the editor reads them).
- **A refusal**: a command the selection reaches but the model refuses (« Dégrouper » on a
  machining that spares material, [Bodies](../model/bodies.md)) is disabled with why
  (`App::refusal`, `CommandView::refusal`): under its name in the ribbon's tip, beside its row
  in a menu, the right-click menu's entry alike (`MenuEntry::refused`); `run` answers it. The
  macOS menu bar has no tips: greyed only. **Why:** a command left enabled to fail on a click
  told the reason only in the journal.
- **Menus**: only File is shown as a menu; Edit, View, Tools, Solids group the commands (the
  shortcut preferences), Debug only with the debug menu (a dev build; in a release build `?debug`, `SKRAFT_DEBUG`).

## Shortcuts and command palette

- **The workspace's commands**: the shortcuts, the palette, the menus and `run` reach only the
  commands available in the shown document's workspace; a key runs the one available there, so
  one key may serve two workspaces ([Workspaces](workspaces.md#commands-available)).
- **A workspace's own commands**: the app's layer knows no workspace
  ([Application interface](interface.md#the-apps-code)): whether the drawing's commands can run,
  their state and running them are the drawing workspace's (`workspaces/drawing/commands.rs`),
  asked before the app's and the model's.
- **Changeable shortcuts**: preference `shortcuts: id → shortcut` (absent = default, empty =
  none), *Shortcuts* tab of the preferences (conflicts flagged: two commands some workspace has
  both of). The defaults: [Application interface](interface.md#shortcuts).
- **Command palette**: Cmd/Ctrl+K, searches labels and ids (accents ignored), Enter runs. It
  holds every enabled command of the workspace, the debug ones with the debug menu. A modal list
  ([Modal boxes](interface.md#modal-boxes)): Esc, a click beside it (which does nothing else) or
  its shortcut again closes it.
- **Search by key** (the palette and the *Shortcuts* tab, `commands::search`): a query that
  reads as one shortcut (`commands::shortcut_query`: one key by its name or as shown, its
  modifiers by their stored, macOS or shown names, `skraft_i18n::Key::names` — the user guide's
  search reads keys by them too ([User guide](../guide.md#search)) —, in any order: `b`, `⇧⌘Z`,
  `maj+z`) lists
  first the commands it is the shortcut of, under « Raccourci ⇧⌘Z », then those its words
  find, under their menus.

## External driving

- **Control channel** (desktop): an HTTP server on the **loopback** interface (127.0.0.1, port:
  preference `remote_port`, default 7858; `SKRAFT_CONTROL_PORT` for one launch), **off by
  default**. A new port (typed, or dragged and released, in the preferences) restarts it only if
  it is on and the port changed.
- Switched on and off while the app runs — the title bar's mark, command `app.remote_control`
  (checked while on), the *General* tab of the preferences (its last rows, the switch and
  the port) — and remembered (preference `remote_control`);
  `SKRAFT_CONTROL=1` starts it for one launch without changing the preference. Stopping it frees
  the port (the listener's thread ends; requests on their way get a 503); a script may stop it
  with `app.run` on `app.remote_control` (its answer still comes).
- The **title bar** always shows its mark on the desktop (left of the preferences; off in the
  guide's images, as a reader first sees it): faint while off, green while on, flashing at each request; in red when it
  could not start (port taken), still counted as on. A click opens its menu, never switches it:
  - off: what it is for, start it, copy the MCP configuration (this executable with `--mcp`, as
    Claude Desktop's file takes it; an AppImage's own path: an assistant starts its own app, the
    channel need not run), the guide's page « Connecter un assistant d'IA »;
  - on: the address and requests served; stop it (try again first, when it could not start);
    open the console in the browser (its token in the address,
    [Console](../control-protocol.md#console)), open the journal; copy a `curl` calling
    `app.ping` (reading the token file), copy the MCP configuration — what changes the channel
    first, then what looks into it, then what is taken elsewhere, each group apart.

  A copy says so in a toast. **Why** always there: connecting an AI assistant is a feature of
  the product, and a mark only shown once on left the way to start it to those who knew it;
  a menu rather than a switch, as a server started by a stray click would say nothing of what
  it opens.
- Its requests, token and methods: [Control protocol](../control-protocol.md) (one route,
  `POST /call`). Each request is handed to the UI thread, which answers at its next frame, the window shown
  or not ([Control protocol](../control-protocol.md#desktop-http-on-the-loopback-interface)).
