---
name: skraft-modeling
description: Use when modelling, changing or checking parts in Skraft through its MCP server (tools such as tool_input, tool_state, model_geometry, app_wait) — furniture, boxes, any solid — or when a Skraft session spends many calls on refused or wrong inputs.
---

# Modelling in Skraft

Skraft is a direct modeller: there are no commands with parameters, only the app's tools,
driven as a user drives them — a tool chosen, points clicked, values typed — through
`tool_input`. Work the object out as numbers first, then draw each part with its tool at the
world points you computed, and check every stage against those numbers with `model_geometry`.

## Before the first change

1. `app_state`: which app answers (`instance`; `headless` without a window), the document
   open, its `revision`. In the user's window, ask before changing a document that has work in
   it.
2. `tool_list`: every tool's `id` (what `tool_input` takes) and its guide `page`.
3. Before using a tool for the first time, `guide_read` its page (by its id): the gesture step
   by step, the keys, the options, what it refuses. Skip it for `cuboid`, `cylinder` and `move`
   once you know them.
4. Write the plan: each part, the tool that makes it, the world points of its clicks, the
   values typed, and the bounds you expect it to have.

## Driving a tool

- **One call per gesture or more**: `tool_input` takes a list of inputs, given in order; each
  waits until the kernel is done with the one before, so a call can draw several parts. The
  first input refused stops the call and names its index.
- **Points are exact**: a pointer at `at` (world, mm) is taken as given, even next to an axis
  or a vertex, even in empty space. Add `"snap": true` only to have it snap as a user's cursor
  would (to the endpoint, middle or face near it) — then read where it went. The zoom does not
  change what the drawing tools make of exact points; it does with a pixel (`px`) or `snap`.
- **Closing a prism's outline**: click its first corner again, at the same point, or Enter.
- **A point on a face's plane is on that face**: a cuboid whose first corner is on a top face
  is drawn on it, its height going out of the face. A point in empty space draws on the
  ground's orientation at its own height.
- **Read the status**: every reply carries `status`, the next step and what can be typed
  (in the app's language). `vcb` is the measurements box: its `label` says what a value typed
  now sets.
- **Typing (`vcb`)**: values separated by `;` (`"600;400;18"`: length; width; height of a
  cuboid; `"175;30"`: a cylinder's radius; height). A value with no unit is in mm.
- **Directions come from the cursor**: a typed distance goes where the cursor points. Before
  typing a move, a copy's step or a height, `hover` a point on the side it must go to; a
  negative value goes the other way.
- **Arrow keys lock an axis or a plane**: `right` red (X), `left` green (Y), `up` blue (Z),
  `down` frees it (the face's plane in the shape tools). Lock, then hover, then type.
- **Copies**: the copy tools and Move with its `copy` option take `"5x"` (5 copies at the step
  typed) or `"/5"` (5 copies over the distance) after the distance.
- **Options**: `tool_state`'s `options` lists them with their `key` and `choices`; set one
  with `{"option": {"key": "...", "value": {"toggle": true}}}` (or `choice`, `length`,
  `angle`, `count`).
- **Edges and faces are picked where the camera sees them**: points are exact, picks are not —
  a click on an edge hidden from the camera picks what is in front of it. Turn the camera first
  (`view_camera` with `eye` and `target`); a selection survives the camera's change. Before
  validating a pick (Enter), check what was taken: `tool_state {"preview": true}` draws the
  edges or faces chosen.
- **Option values are keys, not labels**: the guide names an option as the interface shows it
  (“Center to Center”); `tool_state`'s `options` gives the `key` and `choices` to send.
- **Selecting and deleting**: `model_context_select` with the ids `model_geometry` gives (`path`'s
  `entity`), then `{"tool": "select"}` and `{"key": {"name": "delete"}}`.
- **Esc** goes back one step in a tool; `{"tool": "select"}` leaves it.

## Checking

- After a change in the app's window, `app_wait {"idle": true}` before reading.
- `model_geometry {"volume": false}`: per part its `bounds.world` (`min`, `max`), its `dims`
  (the cut list's length, width, thickness, along the part's own axes, which the drawing tools
  set with the length the largest: a 30 mm thick seat Ø 350 is `[350, 350, 30]`, a leg Ø 30
  420 high `[420, 30, 30]`), its `children`, the occurrences of its bodies —
  a round or a chamfer is one whose `nature` is `round` or `chamfer`, its `node` giving its
  `size` and how many `edges`. Copies of one part share its name: tell them by `path`. Compare the bounds with the ones
  you wrote down; a part that is not where it should be is fixed now, not after the next one.
- A part made where you did not expect it: undo it (`app_run` `edit.undo` in the window, or
  select and delete it), then read the status and the guide page before trying again.
- `journal_failures` lists what the kernel refused.

## Naming

Name what you make once it stands, for the cut list and the navigator; nothing needs opening:
`model_components_edit` (`component` from `model_components_list`) names a part or a module, every
copy with it — never empty, unique in the document — and sets its description, URL, source and
symmetry. `model_components_occurrences_edit` names one occurrence by itself (« Gauche »), by its
`path` (`model_geometry`'s `path`: its `occurrences`, then its `entity`).
`model_components_bodies_edit` names a body of a part, every occurrence of it (`component` and
`body`: the `part` and a child's `body` from `model_geometry`); `model_components_bodies_occurrences_edit`
one occurrence (a child's `id` as `occurrence`), its name or its sign. A material is named by
`model_materials_edit`.

## Saving

`app_save {"path": "name.skraft"}` writes the document (a relative path goes to the folder the
client runs in). Without it, a headless session's work ends with the session.

## Worked example: a table

A top 1200 × 800 × 30 whose upper face is at z = 750, four legs 60 × 60 under it, 50 from its
edges. One call: the top drawn at its height, then each leg on the ground, up to the top's
underside.

```json
{"inputs": [
  {"tool": "cuboid"},
  {"click": {"at": [0, 0, 720]}}, {"click": {"at": [1200, 800, 720]}}, {"vcb": "30"},
  {"click": {"at": [50, 50, 0]}}, {"click": {"at": [110, 110, 0]}}, {"vcb": "720"},
  {"click": {"at": [1090, 50, 0]}}, {"click": {"at": [1150, 110, 0]}}, {"vcb": "720"},
  {"click": {"at": [50, 690, 0]}}, {"click": {"at": [110, 750, 0]}}, {"vcb": "720"},
  {"click": {"at": [1090, 690, 0]}}, {"click": {"at": [1150, 750, 0]}}, {"vcb": "720"},
  {"tool": "select"}
]}
```

Then `model_geometry {"volume": false}`: five parts, the top's world bounds
`[0, 0, 720]`–`[1200, 800, 750]`, the first leg's `[50, 50, 0]`–`[110, 110, 720]`, the others
as their corners say.
