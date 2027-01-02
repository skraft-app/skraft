---
status: built
code: [skills/skraft-modeling/SKILL.md, apps/skraft-mcp/src/docs.rs, apps/skraft-mcp/build.rs, crates/control/src/lib.rs, crates/control/src/params.rs, crates/control/src/editor.rs, crates/control/src/json.rs, crates/control/src/server.rs, crates/control/src/console.rs, crates/control/src/console.html, crates/control/src/instances.rs, crates/control/src/record.rs, crates/tools/src/editor/journal.rs, apps/skraft/src/system/control.rs, apps/skraft/src/system/awake.rs, apps/skraft/src/app/remote.rs, apps/skraft/src/system/driving.rs, apps/skraft/src/kit/handles.rs, apps/skraft/src/system/web.rs, apps/skraft/src/system/identity.rs, apps/skraft/src/dialogs/journal_window.rs, apps/skraft/build.rs, apps/skraft-mcp/src/lib.rs, apps/skraft-mcp/src/main.rs, apps/skraft-mcp/src/mcp.rs, apps/skraft/src/main.rs, apps/skraft-mcp/src/backend.rs, scripts/control.sh, .air/apps/skraft-instances.mjs]
---

# Control protocol

The protocol an agent, a script or a test drives the app with: the active tool, its preview and
inferences, the geometry, the journal, real input into the window. One method set reached over
loopback HTTP (desktop), from JavaScript in the page (web), and through an MCP server. It grows
the control channel of [Command registry and external driving](ui/commands.md), which stays off
by default: the title bar's mark starts it, an AI assistant's way in (the guide's
`ai-assistant.md`).

After SolidCraft's control channel and MCP server (`crates/control`, `crates/mcp`,
`crates/mcp-server`, `docs/control-protocol.md`, `docs/mcp.md`, `docs/browser-api.md` there).

Decision record: [One control protocol, several transports](decisions/0020-control-protocol-one-method-set.md).

## Principles

- **One method set, several transports.** A request is a method and JSON parameters,
  `{"method": "model.geometry", "params": {…}}`; the reply `{"ok": true, "result": …}` or
  `{"ok": false, "error": "…"}`. The same methods are reached over loopback HTTP (desktop),
  from JavaScript in the page (web), and through MCP (each tool a method). A method is written
  once, as a handler on the UI thread.
- **Typed and self-describing.** Each method's parameters and result are Rust types (`serde`,
  `schemars`): the JSON Schemas come from them (`app.methods` lists them, the MCP tools'
  `inputSchema`). Strict: an unknown field or a wrong type is refused, naming the field, and
  nothing runs; every field is optional with a default.
- **What runs headless says so.** The methods split into namespaces by what they need: the
  model and the tools run on an `Editor` without a window, the `ui.*` ones need the window. A
  headless backend serves all but the window's.
- **No waiting by guess.** Every reply that may change the model carries the document's
  `revision`; `app.wait` returns when the revision moves past a value, or when the editor is
  idle (no kernel job, no load, the 3D view's renderer made) — never a `sleep` in a script.
- **Bounded replies.** Filters (`ids`, `selection`), opt-in heavy parts (`brep`, `mesh`),
  paging (`offset`, `limit`): an agent's context is small.
- **Everything undoable.** Methods that change the document go through `Editor` and its
  history, as the user's actions do.

## Methods

**Names.** A method's name is the path to what it acts on, then its verb: `model.*` and
`drawing.*` for a document's data, following its collections, plural, from the root
(`model.components.bodies.edit`: a body of a component); its parameters name the
item at each level (`component`, `body`). Items and their occurrences: a collection's
`occurrences` (`model.components.occurrences`, `model.components.bodies.occurrences`). A
collection's listing is its `list`; an item's properties are set by its `edit`, any of them, the
others kept, in one undo. What is no
document's data takes a root of its own: `app.*` (the app, its documents), `tool.*`, `view.*`,
`journal.*`, `ui.*`. The MCP tools are the same names, `.` written `_`. **Why:** the path says
where an item lives, so that two of a name stay apart (a module, a composition of bodies, a
drawing's composition), and a client finds a level's methods together, as SketchUp's
`model.definitions[…]`.

| Namespace | Methods | Headless |
|---|---|---|
| `app.*` | `ping`, `methods` (names, descriptions, schemas, whether each only `reads`, headless or not), `state` (the active document — name, path, modified, revision, busy, idle, workspace —, tool, status, selection, the level open — `context`, `open_part`, `open_composition` —, `links` (the sources `off`, the linked bodies `broken`, the seated parts in `overlaps`), toasts, `naming` (the naming dialog open: its `target` — `component`, or `part` and `body` —, `title`, `name`), `instance`; its document's part, `editor::document_state` — the editor's, `editor::state`, with modified, path and id —, shared with a headless session), `instances`, `wait` (`revision` other than n, and / or `idle`, with a timeout: 10 s by default, 2 min at most), `save` (below), `commands` (the registry: id, label, enabled, checked, shortcut), `run` (a command id, available in the document's workspace), `docs` (`action`: list, new, switch, close — `index`, `force`), `workspace` (the workspaces listed — id, label, under way, stage — and the active document's; `id`: shows it in that one, [Workspaces](ui/workspaces.md)), `screenshot` (the viewport, PNG: as drawn, at the screen's density; with `size` — `[width, height]` pixels, desktop — rendered again off screen as « Capturer » renders it, [Capture](ui/capture.md), framed by the largest frame of its ratio centred in the view's free part, with no margin: where zoom extents puts the model) | `ping`, `methods`, `state`, `instances`, `wait`, `save` |
| `model.*` | `document` (the recipe: the document's JSON, B-reps inline — `Document::to_json` —, not saved; `brep` for the records in full, else their counts), `geometry` (per placed part: path, part, name, occurrence name, hidden, material, finish, world transform, pieces, topology counts, bounds local and world, volume, `children` — the occurrences of its bodies, each its `id`, its `body`, its `nature` (`extrusion`, `revolution`, `solid`, `composition`, `round`, `chamfer`) and name, a composition's `children`, a body node's `node`: blend, size, edges, `refused` —; `ids` / `selection` filters, `offset` / `limit` paging — 100 by default, 2 000 at most —, `stale` while the kernel computes; `brep`: the SolidCore record; `mesh`: the display mesh, an approximation) | yes |
| `model.components.*` | the document's components library ([Components library](ui/components-library.md)): `list` (every part and module — id, name, kind, named, source: `made`, `bought`, `existing` —, its count in the model, unused or not, the one chosen), `place` (`component`: carried at the cursor by the origin of its axes, put down by a `tool.input` click), `select` (its occurrences under the active context), `replace` (the selection by it), `delete` (with all its occurrences), `purge` (the unused), `edit` (`component`, any of `name` — trimmed, never empty, unique, `Operation::RenameComponent` —, `description` and `url` — `SetComponentNotes` —, `source` — `made`, `bought`, `existing`, `SetSource` —, `symmetric` — `SetSymmetric` —, a part's own cutting `allowances` — any of `length`, `width`, `thickness`, mm, `SetAllowances` —, the `layers` it is glued up from — `SetLayers` —, a part's `axes_kept` — `SetAxesKept`: the parts list does not ask to check its axes —; answers them all), `occurrences.edit` (`path`: an occurrence from the root, `model.geometry`'s; `name`, its own — `RenameComponentOccurrence` —, trimmed, empty to clear) | yes |
| `model.components.bodies.*` | a part's bodies and their occurrences ([Bodies](model/bodies.md); the code's `Body` and `BodyOccurrence`): `edit` (`component`, `body`: a `children` item's `body` in `model.geometry`; `name`, every occurrence of it showing it — `RenameBody`, [Body names](model/bodies.md#body-names) —, trimmed, empty to name it automatically again), `occurrences.edit` (`component`, `occurrence`: a `children` item's `id`, a composition's child too; `name`, its own — `RenameBodyOccurrence` —, trimmed, empty to clear; `sign`, `positive` / `negative` / `intersect` — `SetSign` on every occurrence of the part, a body of its own, the part placed somewhere); each answers the revision and what it set | yes |
| `model.materials.*` | the document's catalog ([Catalog](ui/catalog.md)): `list` (every material, covering and finish — id, name, family, kind, colour, texture with its image, real size and rotation, core, description, URL, how many placed parts show it —, the one « Peindre » lays); as the « Matières » card and an item's box change it, each call one undo: `add` (`name`, `kind` — its family's type, default `generic` —, `color` — default a wood's —; answers its id), `edit` (any of `name`, `color` — refused while textured —, `kind` within its family, `description`, `url`, `texture`: an image from `path` or base64 `data`, its real `size` in mm and `rotation_deg`, or `null` to take it off; `core`, a sheet's or a solid wood's look where it is cut ([Cores](render/look.md#cores)): one of `ready`, `color`, `texture`, with `tinted` and `uniform` for an image, or `null`), `choose` (what « Peindre » lays; none: « Aucune »), `delete`, `purge` (what nothing refers to) | yes |
| `model.context.*` | the level open and what is selected in it, by id, as the user's double-clicks, Esc and clicks reach them: `open` (`ids` opened in turn: an occurrence of the module edited, of a part, a composition or a body node of the part open; refused at the first that cannot be), `close` (one level, `levels`, or `all`; nothing selected), `select` (`ids` of the level open — occurrences, bodies, guides —, `add`; refused, nothing changed, naming one not there); each answers `app.state`'s editor part | yes |
| `tool.*` | `list` (every tool: its id, its name, its page in the user guide — `guide/tools.txt`'s, `skraft_guide_files::tool_pages`), `state` (tool, status, busy, revision, copying, the [cursor](ui/cursors.md), the VCB's label and value shown, takes typing, axis and face locks, options with their choices, selection, the last inference; the preview's `drawing` with `preview`, heavy), `input` (a list of inputs, below) | yes |
| `view.*` | `camera` (read, with its `yaw_deg`, `pitch_deg` and `roll_deg`; set: `perspective`, `view` — a standard view —, `eye` + `target` — the camera levelled, no roll —, `fov_deg` or `height`, `fit`), `project` (world points → pixels, and whether each is in view), `pick` (pixels or world points → path, part, name, B-rep face, point, normal, distance) | yes (a virtual viewport) |
| `journal.*` | `log`, `failures`, `record` (below) | yes |
| `ui.*` | real egui events (`click`, `move`, `drag`, `touch`, `key`, `text`, `scroll`; `drop`: files by path carried over the window, dropped or left hovering, as the system's drag and drop), `handles`, `screenshot` (the whole window, PNG), `messages` (the status bar's) | no: the window |

### Volumes

`model.geometry` measures each part's volume (and its exact box while the scene has none yet)
with the kernel on the thread answering it — the window's on desktop —, the one exception to
[a kernel off the UI thread](model/kernel.md#asynchronous-kernel); `volume: false` skips them.
A measure is kept with its solid (`Solid::volume`, `Solid::bounds`): a part is measured once,
at the first call after it changed, not at every call. **Why:** a method answers between two
frames, a job's round trip would make it wait for the kernel's worker; once measured, a call
over 100 cylinders takes 1 ms instead of 200 (2026-12-17). The web gives no volume
([below](#web-windowskraft)).

### Saving

`app.save` writes the active document to its file, or to `path`, which then becomes its file,
as « Enregistrer sous »: `path` absolute (the control channel has no folder of the client's;
the MCP server makes a relative one absolute, [below](#mcp-skraft---mcp)), `.skraft` added when missing; another file
already there is refused unless `force`, its own file rewritten. It answers once written,
`path` and the `revision` saved; the document is no longer modified. The window saves it as
« Enregistrer » does (its picture drawn, the view kept, the toast); a headless session keeps
the camera as it is, the rest of the view and the picture as its `--in` file had them. The
browser refuses it: a save is a download there, the user's. **Why:** an agent modelling
headless lost its work when the session ended (issue #7, 2026-11-27).

### Textures

`model.materials.edit` gives an item the image of `texture.path` (absolute, as `app.save`'s path;
the MCP server makes a relative one absolute; desktop only) or of `texture.data` (base64,
the web's way too), a PNG or a JPEG; as an image chosen in the box, the item's colour becomes
its mean, its real size kept if it had one, else 600 mm wide and as high as the image's
proportions say (`skraft_tools::texture`). **Why:** the box takes an image only through the
system's file dialog, which a pilot cannot drive (2026-12-02).

### Tool input and the view

`tool.input` feeds `Editor::input` directly: deterministic, no window focus, the same calls as
the `tools` tests (`click(e, p)`). Inputs: `hover`, `click`, `double_click`, `drag` (`from`,
`to`, `steps`), `key` (`name`), `vcb` (typed, then Enter), `tool` (by its id,
`ToolKind::from_id`), `option` (`key`, `value` as `tool.state` shows it: `{"choice": …}`,
`{"toggle": …}`, `{"length": …}`, `{"angle": …}`, `{"count": …}`; `enabled` false there: greyed in the bar, without effect now; refused when the tool has no such option, or the value is
not of its kind or among its choices), `shift` (`true`: Shift held for the inputs after, until
`false`, whatever the window's keyboard says — a gesture's variant: a profile's corner keeping
its sides, a side offsetting the whole outline. It does not turn a click into a Shift+click: to give a tool
several parts, as Subtract its tool parts, run it once for each part) — each pointer at a world point (`at`) or a pixel (`px`, the viewport's
points, origin top left), moved by `offset_px` if given (a grip drawn a set distance on screen
from a point: a sharp corner's fillet grip); a `hover` counts as the cursor resting there (`Editor::rest`: Stretch takes the axis of a grip rested on), since a pilot has no clock; a click is a hover then the click, as the viewport gives them; the
first input refused stops the rest. `view.camera` in the window adds `pixels_per_point`, a
screenshot's scale.

Every editor method first takes in what the kernel finished (`Editor::poll`: a headless session
has no frames), and *idle* waits for the meshes too (`Editor::meshing`): a pick or an inference
after a change needs them. It waits for the previews the kernel computes as well
(`Editor::previewing`): a round, a chamfer or a taper given a size then Enter applies only once
its preview has come — otherwise the next tool chosen applies it then, while its own inputs
find the editor busy. On a sheet, it waits for its views' lines and pictures as well.
Each input of a `tool.input` call is given once the editor is idle — what the one before it made
computed, meshed, previewed —, as a user waits to see it before going on
(`skraft_control::editor::ToolInputRun`); its answer says each input's `status` the first time
only (a call drawing four legs says each step once). In the window, a call waiting is taken up again at the
frame the editor is idle, as an `app.wait`; 2 minutes in all at most (`TOOL_INPUT_WAIT`), then
refused naming the input waited for, those after it not given. A headless session's kernel runs
inline: nothing to wait for. **Why:** in the window the kernel computes in the background; an
input given while it did was lost, unsaid — a table's four legs in one call made none
(2026-12-19). An Esc meant to abandon a computation waits for it too: a pilot does not abandon.
Between calls, `app.wait` with `idle` before reading what a change made.

The level open and the selection have their own methods (`context.*`), by id, rather than
double-clicks, Esc and clicks at world points. **Why:** driving body nodes (2026-11-20), a
part opened by a double-click at a point that projected elsewhere opened nothing or another
level, and a tool's options and the bodies' sign could only be set through the window.

`Camera::project` is in `f64`, the exact inverse of `Camera::ray`: a world point clicked lands
on itself, to 1e-9. **Why:** going through the GPU's `f32` matrix, a box clicked at 600 × 400
came out 599.99995.

What the tool infers at a world point's pixel is that point, exactly (`Editor::set_pilot_points`,
`Inference::piloted`, in `Cx::query`): a box clicked at 400 × 300 is 400 × 300, not
399.99999999999955. Inferred within a thousandth of a pixel of it, the inference is kept with
the point (an endpoint's kind, its edge, its lines); farther — an axis or a vertex snapped to
near it, the ground behind empty space, a face before it —, the point is taken alone, on the
face hit when it lies on its plane (the tools orient themselves on it), else on none (the tool's
plane's orientation, at the point's height). `snap: true` on a pointer keeps the inference as the
pixel gives it, a cursor's: the point only where the inference lands on it. A point kept on a
line or a plane — an axis lock, Rotate's protractor — stays inferred. The tools' own rays
(Stretch's grips, Rotate's protractor, Copy along a grid, Measure) still go through the pixel.
**Why:** the round trip, exact to 1e-9, still left its dust in the B-rep and the cut list
dimensions (issue #7, 2026-11-27); and taking the inference farther made an agent's points land
elsewhere — a table leg's corner 50 mm from the origin snapped onto the red axis seen from afar,
a stool's seat clicked in the air built on the ground (2026-12-19). A pilot means its numbers;
picks (an edge, a face) still take what the camera sees at the pixel.

The shape tools' own snaps follow the same rule (`Cx::exact_at`, `Cx::within`): the Cuboid's
square, a round base's axes and the Prism's foot of a corner leave an exact point alone; a
corner of the Prism closes its outline, and a grip of it is taken, only by the point itself, in
space, not by one near it on screen. A pointer moved by `offset_px` means a pixel, not its
point: it takes the grip drawn there. **Why:** in a new document's view a pixel is 5.5 mm: a
40 mm side of a prism closed the outline a corner too soon, a 400 × 430 base came out square
(issue #66, 2026-12-23).

### Journal and recording

The editor keeps a **journal** (`crates/tools/src/editor/journal.rs`, `Editor::journal`): a ring
of the last 1 000 entries, numbered — inputs (hovers in a row are one entry, counted), tools,
options, operations applied (revision) or failed (why), operation jobs back (ms, error), mesh
jobs failed, undo, redo; and the last 20 **kernel failures**, each with its `Job` (input solids
and tasks, serialisable): an operation's job that failed, a recipe that skipped bodies
(`Output::Recipe::failed`), a mesh refused.

- `journal.log` (`since`, `limit`: 200 by default) gives the entries, each with its `origin`
  (`user` / `control`) and `client`.
- `journal.failures` (`seq`: one in full) gives the failures; a `job` read back and given to
  `skraft_kernel::run` fails again, headless.
- **Recording**: `journal.record` `start` keeps the document (its JSON) and the tool, then each
  call from outside — `input`, `set_tool`, `set_tool_option`, Shift / copy / Alt changed, undo,
  redo — with the camera and viewport they were given in when they changed (hovers in a row:
  the last); `Editor::depth` leaves out what the editor calls itself (its own hovers, a tool it
  goes back to), so playing them again does not do it twice. `stop` writes a test of
  `crates/tools/tests/<name>.rs` (the document beside it as `<name>.skraft`): the editor with
  the kernel inline, the view set, each input after a `poll` (a frame), the revision and the
  parts reached checked. Not recorded: what panels do besides (the navigator's selection,
  entering a component from it).
- **Journal window** (`apps/skraft/src/dialogs/journal_window.rs`, command `app.journal`: the control
  channel's mark's menu, the command palette): reads the shown tab's journal directly, channel
  on or off — its events (filtered by two lists: « Quoi », the kinds — inputs, hovers among
  them, left out at first, tools, operations, jobs —, and « Qui », the origin — Tous /
  Utilisateur / Pilote —; following the last; failed
  ones in red; the pilot's marked with the channel's green mark, the client on hover; copied as
  JSON lines, as `journal.log` gives them), its kernel failures (each copied in full with its
  job, as `journal.failures` `seq` gives it: `skraft_control::json` is public for this), and a
  recording under way. Its two tabs are drawn as the ribbon's (`TabStrip`, the kit's), their band
  joining the window's title bar.

### Real input and named handles

`ui.click` (`double`), `ui.move`, `ui.drag` (`steps`), `ui.key` (egui's key names, `pressed`
for one edge), `ui.text`, `ui.scroll` — each at `where`: a window point (`pos`), a handle's
centre (`handle`), a world point's pixel in the viewport (`at`) or a point of the shown sheet's
paper, millimetres from its bottom left corner (`paper`), with `button` and `mods`
(`shift`, `ctrl`, `alt`, `command`). `ui.touch` puts `fingers` down (each its `from` and `to`,
`steps` in between, 0 a tap; `lift` false keeps them down, `press` false goes on with fingers
kept down) as a touch screen gives them ([Touch screens](ui/touch.md)). They are egui events queued one frame at a time
(`apps/skraft/src/system/driving.rs`, one pointer event per frame, as SolidCraft; `raw_input_hook`
feeds them, the modifiers as `ModifiersChanged` events, egui 0.37 having no modifiers in
`RawInput`) and answered at the frame after the last one, once the widgets took them in; the
window need not have the focus, but it must show: hidden (below), they and `ui.screenshot`
are refused at once (503), `ui.handles` and `ui.messages` answering from the last frame drawn. They test the real interface — ribbon, panels, the translation
of egui events into `ToolInput`s. Being egui points (`f32`), a box clicked this way measures
599.99993: `tool.input` stays the exact path, `ui.*` the real interface's.

**Named handles** (`apps/skraft/src/kit/handles.rs`, after SolidCraft's `ui-registry`): widgets
publish their rect per frame under a stable name, with whether they are enabled,
double-buffered, kept only while the channel is on (nothing made otherwise), so a script clicks
a name, not a pixel. A frame laying a box out where it is not yet (egui's sizing pass: a modal
box or a window shown for the first time, placed as if empty) is not answered, its handles
dropped for the last whole frame's, and `app.wait`'s `idle` waits for a whole frame after it:
a click by name right after a box opens lands on the box, not where its first frame put it.
The names: `ribbon:<command>`, `ribbon_tab:<tab>` (`ribbon_tab:compose`), `ribbon_group:<group>`, `ribbon_label:<group>`, `ribbon_workspace` (the workspace cell), `ribbon_workspace:<id>` (a row of its menu, open), `parts_list`, `parts_list_header:<column>`, `parts_list_row:<component>` (`…:mirrored`: its mirrored occurrences' row), `parts_list_row_axes:<component>` (its double arrow, or its orientation warning, whose menu is `parts_list_axes_turn:<k>`, `parts_list_axes_tool`, `parts_list_axes_keep`, `parts_list_axes_all`), `parts_list_summary` and its rows' titles `parts_list_summary:<k>`, `parts_list_go:<k>`, `parts_list_eye:<k>` (the summary's mini-tools), `parts_list_block:<k>`, `parts_list_group:<k>`, `parts_list_add:<k>`, `parts_list_hide:<k>` (a group's block, its title, its « Ajouter », its eye, in their order), `parts_list_diagram:<k>`, `parts_list_diagram:close`, `parts_list_diagram:again` (a group's cutting diagram), `parts_list:options` (the list's options), `parts_list:lay_out`, `parts_list_lay_out:<k>` (« Mettre en plan », the list's and a group's), its box's `lay_out:parts`, `lay_out:views`, `lay_out:dims`, `lay_out:marks`, `lay_out:table`, `lay_out:sheets`, `lay_out:title`, `lay_out:titled`, `lay_out:presentation`, `lay_out:paper`, `lay_out:orientation` (their values `:<k>`), `lay_out.ok`, `parts_list:search` (its search), its box's `parts_options:groups:grip:<k>`, `parts_options:groups:direction:<k>`, `parts_options:parts:…` alike (a strategy's keys), `parts_options:tab:<k>`, `parts_options:style`, `parts_options:sequence` (the numbering, their values `:<k>`) and `parts_options.ok`, its box's `cutting:*`, `parts_list_header:<k>:<column>` (the first block shown's also `parts_list_header:<column>`), `stage_split` ([Parts list](ui/parts-list.md)), `sheet`, `sheet_paper:<id>`, `sheet_view:<id>`, `sheet_element:<id>`, `sheet_turn:<id>` (the handle that turns the element picked), `library:<id>`, `navigator:add_sheet:<id>`, `navigator:menu:blank_sheet`, `navigator:menu:sheet_template:<n>`, `drawing_insert_field`, `drawing_field:<field>`, `drawing_direction`, `drawing_scale` (its list opened by `drawing_scale:list`), `drawing_view_explode` (`…:y`, `…:z`, `…:link`, `…:value` its figures, typed in: a view's fields in the entity info), `marks_text`, `marks_one_per_part`, `marks_coloured`, `marks_lay_out`, `drawing_groups`, `drawing_view_border`, `drawing_border`, `drawing_anchor:<k>`, `drawing_anchor_automatic`, `parts_table_by_group`, `parts_table_column:<column>`, `number_through` (its marks' and parts list's), `sheet_mark:<id>:<n>` (a bubble), `view_framer`, `view_framer.dir:<direction>`, `view_framer.perspective`, `view_framer.show_all`, `view_framer.fit_frame` (the view being adjusted, its bar), `drawing_dim_place`, `drawing_dim_arrows` (a linear dimension's), their values `:<k>` in their menu's order ([Drawing](ui/drawing.md)),
`titlebar:<command>`, `titlebar:file`, `titlebar:views`, `titlebar:remote` (the control channel's mark), `menu:<command>` (menu items),
`option:<key>` (a toggle or a length field), `option:<key>:<value>` (a choice's segment;
`part_scope`, `body_sign`, `machinings`, `profile`), `tab:<i>`, `tab_close:<i>`, `tab_new`,
`quick:<command>`, `quick:more`, `view_bar:<handle>`, `drop_up:<k>` (the tree drop-up's rows),
`naming.field`, `naming.ok`, `naming.cancel`, `save_prompt.ok`, `.cancel` (the closing document's
prompt), `toast.<i>`, `toast.<i>.action`,
`validation:cancel`, `validation:ok` (the steps bar's buttons), `vcb`,
`viewport`, `viewport:body_tag:<id>` and `viewport:body_tag_point:<id>` (a body's tag in the open part, what it points at), the screen's regions (`ribbon`, `card:<its command>` — `card:view.navigator` —,
`context_card`, `tool_card`, `status_bar`, `modal` — the modal box shown —, an action box's `<id>:presets`, `<id>:preset:<entry>`, `<id>:preset_name`, `<id>:help`, `<id>:tab:<k>`, `<id>:side`, `<id>.ok`, `<id>.cancel` ([Presets and action boxes](ui/presets.md)), `journal` — the journal window —, `preferences` — the Preferences window —, `palette` — the command palette —, `render_stats` — the render statistics' card —, `tip` — the tip shown —: the guide's images frame them, [User guide](guide.md#images)), the navigator's (either tree, [Drawing](ui/drawing.md) lists the drawing's):
`navigator:component_occurrence:<path>` and `navigator:body_occurrence:<path>` (its rows, those laid out),
`navigator:eye:<path>`, `navigator:fold:<path>` (a row's fold toggle, a body's too), `navigator:generated:<path>` (the mark of a part a generator made), `navigator:source:<path>` (the mark of a component bought or existing), `navigator:sign:<path>` (a body occurrence row's sign) — `<path>` a row's ids from the root joined by `/`, as `model.geometry`'s `path` gives them (its `occurrences`, then its `entity`: `5`, `5/12`), a body occurrence's after its part's, the compositions leading to it, then its `children` item's `id` (`5/6`, `5/21/18`): a module or a part placed twice shows its rows twice, an id alone would name two —, `navigator:search`, `navigator:menu:edit_generator`, `:remove_generator`, `:edit_source`, `:detach`, `:move_out`, `:unlink`, `:unlink_sources`, `:reseat`, `:bring`, `:separate` (a row's menu, open), `imprint.around`, `.deep`, `.ok`, `.cancel` (« Empreindre »'s confirmation), `info:imprint_around`, `_deep` (a linked body's entity info), `info:material_kind` and its values `info:material_kind:<k>`, `info:material:presets` and its menu's `info:material:preset:<entry>`, `info:rate_add:<price|density>`, `info:rate_unit:<price|density>:<row>` (a material's entity info), `prefs.tab:<tab>` (the Preferences' tabs: `general`, `model`, `navigation`, `interface`, `render`, `shortcuts`), `prefs.navigation:mouse` (the *Navigation* tab's mouse drawing, with the line under it), `prefs.shortcuts:search`, `prefs.shortcut:<command id>` (the Preferences' *Shortcuts* tab, its rows). `ui.handles` (`prefix`) lists them with `pixels_per_point`. `ui.screenshot`: the
whole window (egui's `request_screenshot`), PNG. `ui.messages` (`clear`): the status bar's
texts as they changed, the last 200, with their time.

The palette's rows are `palette:<command id>`, its search `palette:search` and `palette:search:clear`.
Not yet published as handles: entity info's fields, the preferences.

## Transports

### Desktop: HTTP on the loopback interface

The server of [Command registry and external driving](ui/commands.md), kept for `curl`:
`POST /call` with `{method, params}` as body, the methods' only route. The reply has a status:
400 bad parameters, 404 no such method, 422 refused, 503 unavailable; `app.ping` is answered by
the server, without the UI. `GET /` gives the [console](#console)'s page. Off by default.

- **Token**: at each start the server makes a random 256-bit token and writes it, as one line of
  hex, to `control/<port>.token` in the app's data folder (`dirs::data_dir()/Skraft`; folder
  `0700`, file `0600`; on Windows, the user alone), and the port to `control/current.port`; both
  removed when the server stops. Every request sends `Authorization: Bearer <token>`;
  `X-Skraft: 1` stays (CSRF guard: a page in a browser cannot send it without a preflight the
  server never answers). A client finds the running app by these two files.
  `SKRAFT_CONTROL_TOKEN` gives a token for a launch (tests, a sandbox).
- **Host**: a request naming another host than `127.0.0.1` or `localhost` (its port aside) is
  refused (403), the page as the calls; one without `Host` is no browser's, and goes on. **Why:**
  a site whose name an attacker points at 127.0.0.1 (DNS rebinding) would be the page's origin,
  free to read it and to call with its headers; the token already stops the calls, the check
  stops the rest before anything is read.
- **A hidden window still answers.** The calls are served in `App::logic`
  (`SkraftApp::serve_control`, after the kernel's results are taken in), which eframe runs
  before `App::ui` at each frame, and alone while the window is minimized or wholly covered:
  it then draws no frame, but ticks the logic every 250 ms. On macOS, a covered window of an
  app not frontmost gets App Nap, which puts those ticks off until the user brings it back;
  while the channel is on, the app holds an activity that keeps it from napping
  (`system/awake.rs`, `NSProcessInfo`; the Mac may still sleep when idle). Hidden, a call
  takes up to a tick; what needs a frame drawn is refused (the `ui.*` input, the window's
  image), `app.screenshot` with a `size` renders off screen as shown, and one without, or a
  document never shown yet, has nothing drawn to give.
- `scripts/control.sh <method> [params]` calls one from a shell (it finds the port and the
  token); `control.sh instances` lists the running apps.
- In the Air IDE, the project's app `.air/apps/skraft-instances` shows the running apps (port,
  worktree, commit, who launched them, their documents, modified or not) and acts on one by its
  pid: brings it to the front, saves its active document, stops it — refused while one of its
  documents is modified or while it does not answer — or launches a worktree's debug build with
  its channel on a free port of 7900–7949 (`SKRAFT_LAUNCHER` « Air · Instances »).

### Console

A page to try the methods by hand, served by the desktop's server at `GET /`
(`crates/control/src/console.rs`, the page `console.html`: its style and script inside, no
library, nothing loaded from elsewhere); the title bar's mark opens it while the channel runs
(« Ouvrir la console de pilotage », [External driving](ui/commands.md#external-driving)).

- **The token** comes in its address's fragment, `http://127.0.0.1:<port>/#<token>`
  (`console::url`), which a browser never sends: the page takes it, keeps it in the tab's
  `sessionStorage` and takes it out of the address bar. The page itself holds no secret and is
  served without the token. Its calls are the clients' (`POST /call`, `Authorization`,
  `X-Skraft`, `X-Skraft-Client: console`, which the journal shows), from its own origin: no
  preflight. A 401 (the app started again since, a new token) says to open it from the app
  again; opened again on the same tab, the new fragment is taken.
- **Served** with a policy allowing its inline script and style and calls to its origin only,
  no frame around it (`frame-ancestors 'none'`, `X-Frame-Options`), no referrer, no cache;
  neither counted nor flashed by the mark, being no call.
- **What it shows**: the methods of `app.methods` as a tree of their paths — a section per
  level (`model`, `.components`, `.bodies`…), indented, its methods by their verb under it, the
  roots in the registry's order and each path under its parent; a section's name stays at the
  top, under its parents', while its methods scroll — in a column widened by dragging its edge
  (kept by the browser); filtered on the whole name, a match keeping its sections; each method
  with its badges (`reads` or not, headless); a form made from the method's parameters' JSON Schema — `$ref`s,
  nullable types as optional, `enum`s and `oneOf`s of `const`s as a choice, `oneOf`s of objects
  of one key as a choice of variant (`tool.input`'s inputs), arrays of 2 to 4 numbers as a
  vector, other arrays as a list, the rest as JSON — or the parameters as JSON, either way
  kept when switching; the answer as a tree, an image for `app.screenshot`, its status and
  time; the calls made (the browser's `localStorage`, 50), to load again. The header: the
  document shown (`app.docs` `list`, again on the window's focus and after a call that changes).
- **Texts**: the catalog's `console.*`, in the app's language, put into the page at each load
  (`Control::start`'s `texts`, `system::control::console_texts`); their placeholders left for
  the page to fill. The methods' and parameters' descriptions are the schemas', in English.

**Why** a page served by the app, not a window of its own nor a tool beside it: every desktop
has a browser, the schemas make the forms, so a new method needs nothing; a window would be an
interface more to keep in the kit, shipped to every user, and a tool beside it (the Air app's)
would need it installed.

### Web: `window.skraft`

No listener (a page cannot open one). The same methods are exposed to the page as
`window.skraft.call(method, params)` (`apps/skraft/src/system/web.rs`, a `wasm_bindgen` export
`skraftCall`, set on `window` by `web/index.html`): a promise of the result (`Uint8Array` of PNG
for a screenshot), rejected with an `Error`; at most 256 calls waiting. Handled on the UI thread
between frames like the desktop's, by the same code (`driving::Asker`: a call and where its
answer goes, whatever carried it). No token: any script of the page already has the app's
power; it reaches nothing outside the tab.

- Per method: files are the browser's; `app.screenshot` is the window's (the canvas); no volume
  in `model.geometry` (the kernel is in the worker); the handles kept once the page has called;
  `wait` and the kernel's work behave as on desktop (the Web Worker answers like the threads).
- What drives it: an agent able to run JavaScript in the tab (Claude in Chrome), a Playwright
  test, the console.

### MCP: `skraft --mcp`

An MCP server over stdio (JSON-RPC 2.0, one message per line; revisions 2025-06-18,
2025-03-26, 2024-11-05: `initialize`, `ping`, `tools/list`, `tools/call`): the app's binary
started with `--mcp`, the installers' way
([0070](decisions/0070-mcp-server-in-the-app-binary.md)), or `skraft-mcp` in a checkout. Both
call `apps/skraft-mcp`'s library (`run`), the app before anything of its own.

- **Hand-written** (`src/mcp.rs`, ~200 lines, `serde_json` only), not `rmcp`. **Why:** the subset
  is small, and the SDK would bring tokio and its own `schemars`.
- **One tool per method** the backend serves, `.` written `_` (`model.geometry` →
  `model_geometry`; `app.ping` and `app.methods` left out, MCP has its own), its `inputSchema`
  the method's parameters' (schemars), `readOnlyHint` for the methods that only read (each method's
  `Effect`, where `methods()` lists it); a JSON
  result is a text block, compact (indented, a part's bounds and axes took a line per number:
  three times the tokens), a PNG an image block (base64), a method's refusal a result with
  `isError` and its message (for the model to correct), an unknown tool a JSON-RPC error.
  `initialize` gives instructions: the skill to read first, units, `tool_input` at exact world
  points (a cuboid as an example) waiting for the kernel between inputs, `tool_list` and
  `guide_read`, `app_wait` after a change, the reading tools, « Pilotage distant » to work in
  the user's window, several apps; then which backend serves and the folder of relative paths.
- **Its own tools**, which read no document ([Agent skills](#agent-skills)): `skill_read` and
  `guide_read`, strict as the methods are.
- **Paths** (`app.save`'s, a texture's, `ui.drop`'s) made absolute before the call: `~/…` in
  the home folder, a relative one in the folder the client started the server in when it is
  under the home folder (Claude Code's project), else in the user's Documents. **Why:** a
  desktop client (Claude Desktop) starts its servers in `/` or a system folder, where a
  « save as table.skraft » failed or wrote nowhere the user looks.
- **Backends** (`src/backend.rs`, a `Backend` trait): `Remote` — the running app, its port and
  token read again at every call (`skraft_control::server::discover` and `call`, a client of the
  loopback server), so an app started or started again later is found; `Headless` — an `Editor`
  of its own (the kernel inline, a viewport of 1280 × 800; its texts in English, the agent's
  language and its guide pages', no user being there), on an empty document or `--in FILE`,
  serving every headless method (`app.state` and `app.wait` answered at once: the kernel ran
  inline), the window's refused, said why; `app.save` writes its document. Without option the server takes the app if its
  channel answers, else headless; `--remote`, `--connect PORT`, `--headless`, `--in FILE`
  choose. The log goes to stderr.
- **Where it is**: the app's executable — `/Applications/Skraft.app/Contents/MacOS/skraft`,
  `C:\Program Files\Skraft\skraft.exe` (or the zip's), the AppImage itself — with `--mcp`. In
  Claude Code: `claude mcp add skraft -- <that executable> --mcp`; from a checkout,
  `claude mcp add skraft -- <repository>/target/debug/skraft-mcp`. Connecting an agent, for the
  user: the guide's [Connecter un assistant d'IA](../guide/fr/ai-assistant.md).

### Agent skills

What an agent needs to model through the server beyond the methods' schemas, served by it, of
its own version ([0091](decisions/0091-agents-learn-skraft-from-the-server.md)):

- **The way and the traps**: the skills of `skills/` (the [Agent Skills](https://agentskills.io)
  format: a `SKILL.md` with a name and a description, its references beside it), read with
  `skill_read` (`skill`, `file`; without `skill`, the list). `skraft-modeling`: plan in numbers,
  draw with the tools at exact points, check with `model_geometry`, the traps an agent met
  (directions from the cursor, picks where the camera sees, option keys and not labels).
- **A tool's whole gesture**: its page in the user guide, read with `guide_read` (`page`: a
  page's name or a tool's id, `guide/tools.txt` mapping them; `language`, English by default,
  the French reference when a translation lags), without its images nor its translation marks.
  The guide is the tools' description already kept up to date with them
  ([coverage](guide.md#coverage)): no second one written for agents.
- **Built in** (`apps/skraft-mcp/build.rs`: every page of every language, every skill's files),
  as `include_str!`: an installed app serves those of its version; ~0.5 MB in the desktop
  binary, none in the web's (the MCP server is the desktop's).
- **Kept true by tests**: the skill's worked example is played headless and its bounds checked
  (`the_modelling_skill_s_example_builds_as_written`); every tool and tool id a skill names
  exists (`the_skills_name_only_real_tools`); every tool's page is built in.
- `skills/README.md` says how to install them in Claude Code by hand, for an agent driving the
  control protocol without this server.

Measured with an agent knowing only the server, on a table, a stool, a fillet, a bookshelf
(2026-12-19): ~72 calls and 3 redone parts before, 33 calls and one pick corrected after.

## Several apps, and who did what

Agents' sessions each launch the app from their own worktree, beside the user's: which one is
which, and which one a client talks to, must be plain; and the journal must tell the user's
doing from the pilot's.

- **Identity of a dev build**: the app's build script (`apps/skraft/build.rs`, `dev` profile
  only) stamps the git worktree, branch, short commit, `dirty` (tracked changes not committed)
  and build time (`SKRAFT_GIT_*`, `SKRAFT_BUILT`; run again on HEAD, the index, the branch's ref
  or any source changed). `apps/skraft/src/system/identity.rs` reads them (none in a release). Shown
  only in dev builds: a **badge** after the app's name in the title bar — the worktree's short
  name (`skraft-prism-z` → `prism-z`; the branch for the main checkout) and the commit, `*` when
  dirty, on a hue hashed from the name (FNV-1a, the same at every launch) — or, launched by a
  Claude Code session named after a colour (red, orange, yellow, green, cyan, blue, purple,
  pink, or French rouge, jaune, vert, bleu, violet, rose; any case), that colour: the name is
  read from `~/.claude/sessions/<CLAUDE_PID>.json` (`sessionId`, `name`; else the file of that
  `sessionId`) every 2 s by a thread (`identity::Session`), so a `/rename` shows at once — its
  hover gives the worktree, branch, commit, build and launch times, pid, who launched it (the
  session's name too), the channel's port; the window's title is `Skraft [name] — document`.
- **Registry of running apps** (`skraft_control::instances`): every app (desktop) writes
  `control/instances/<pid>.json` — pid, start, version, executable, its channel's port while on
  (kept up to date), its build, `claude_session` (`CLAUDE_CODE_SESSION_ID`, inherited from the
  Claude Code session that launched it), `launcher` (`SKRAFT_LAUNCHER`, free text) — and holds
  a lock on `<pid>.lock` while it runs (`File::try_lock`); the OS frees the lock with a crashed
  process, so `instances::list` tells live apps from leftovers and removes those. Method
  `app.instances` lists them; `app.state` gives `instance`, the app answering.
- **Which app a client calls** (`instances::choose`): among the apps whose channel is on, the
  one its own Claude Code session launched, else one built from the worktree it runs in (path
  components), else the last started (`current.port`). `skraft-mcp` (`Remote`, no `--connect`)
  and `scripts/control.sh` both do.
- **Who did what**: a request may name its client, `X-Skraft-Client: <name>` (80 characters, one
  line; `Call::client`). `skraft-mcp` sends `mcp · session <8> · <worktree>`, `control.sh` the
  same with its name. Each journal entry has an **origin** (`journal::Origin`: `User`, or
  `Control { client }`): the app sets it on every document's editor for each call it serves,
  and for each frame from the events it feeds — a frame fed a client's `ui.*` events is that
  client's, a frame with the person's own input (pointer, keys, wheel, text) the user's, a frame
  with neither keeps the last one's (a tool following the pointer where the pilot left it); the
  native menu bar and files the system opens are the user's. An operation computed later is
  logged with its asker's origin (kept in the pending job), and hovers merge only within one
  origin. The headless MCP's editor is all pilot (`mcp · headless`).

## Crates

- `crates/control` — `skraft-control`: the requests and replies (types, schemas), the dispatch
  of a request to a handler, the token and discovery files, the registry of running apps, the
  loopback server and a client, the console's page, the recording written as a test. No UI
  toolkit. The handlers
  that need only an `Editor` (`model.*`, `tool.*`, `view.*`, `journal.*`) live there
  (`editor.rs`) so that both the app and the headless backend call them.
- `apps/skraft/src/system/control.rs`, `driving.rs`, `web.rs` and `apps/skraft/src/kit/handles.rs`:
  what the window adds — documents, registry commands, `ui.*`, screenshots, the title bar's
  mark — and the web's `window.skraft`.
- `apps/skraft-mcp`: the MCP server and its two backends, a library (`run`) the app's `--mcp`
  calls, and the `skraft-mcp` binary of a checkout.
