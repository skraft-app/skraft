---
status: built
code: [apps/skraft/src/kit/cursors.rs, apps/skraft/src/workspaces/common/viewport.rs, apps/skraft/src/workspaces/common/viewport/marks.rs, apps/skraft/src/workspaces/drawing/sheet/stage.rs, apps/skraft/assets/cursors, apps/skraft/assets/icons, crates/tools/src/tools/mod.rs, crates/tools/src/tools/kit/pick.rs, crates/tools/src/editor/mod.rs, crates/control/src/editor.rs, Cargo.toml]
---

# Mouse cursors

Over the view and the drawing board, the cursor is the active tool's at its step: it tells which
tool is at work and what the next click does (the target or the tool part of a boolean, the
height of a box), without reading the status bar.

Over the rest of the window (title bar, ribbon, panels, menus, toasts), `select` stands for the
system's arrow: one pointer over the whole window. The system's other icons stay where a widget
asks for them: the text cursor in a field, the resize arrows on a panel's or window's edge or
on « Capturer »'s handles, the hand on a link-like button or a grip, the hand while orbiting or
panning, the magnifier while zooming, progress while the kernel is at work.

Decision record: [Custom cursors through a winit fork](../decisions/0035-custom-cursors-winit-fork.md).

## The rule

1. **The hotspot is at a corner of the drawing, never its centre**: nothing covers what is
   aimed at.
2. **A step that designates** (a part, a face, an edge, a point, an inference) shows the
   pointer, the hotspot at its tip, and **a badge** in the bottom-right quarter (about 18..30
   of the 32 points), black over a white outline. The badge is **the tool's ribbon icon**,
   composed by the app (`kit/cursors.rs`, `compose`: `assets/icons`, lines a little bolder,
   dashes drawn whole in the outline), so a new tool needs no cursor drawing. The booleans keep
   OpenCutList's badges for now, the same size and place.
3. **An instrument's tip** only where the tool is an instrument touching the model: the
   pencils (shape tools, the sheet's shapes), the brush, the pipette. The instrument goes up and
   right from its tip, away from the target. **The pencil carries its tool's ribbon icon**, top
   left, clear of its tip, the badge's size, black over a white outline (`compose`,
   `assets/cursors/pencil.svg`): one pencil per drawing tool, none drawn by hand.
4. **One badge per tool, at the pick step and the act step alike**; the cursor changes only
   where what the click does changes (A then B of a boolean, the shapes' height).
5. **Modifiers are marks in a fixed place**: « ± » instead of the badge with Shift or while
   gathering, « + » over the badge's top right with the copy toggle, the refused sign over what
   the tool does not take.
6. **No system crosshair** over the view or the board.

**Why:** OCL's centred cursors (moving's four arrows, the pull) hid the point aimed at, and the
crosshair said nothing of the tool; one form, the system's pointer with a mark, reads at once.

## The tool's cursor

- `Tool::cursor(&Cx) -> Option<Cursor>` (`crates/tools`, no GPU, names only): none leaves the
  system's icon. `Editor::tool_cursor`; `tool.state` answers it (`cursor`, the variant's name).
- **Picking** ([Select first](../tools/selection.md)): `Picker::cursor(cx, pick)`, OCL's
  `SmartSelectActionHandler` — the selection rectangle's while one is dragged
  (`STATE_SELECT_RECT`), « ± » while Shift is held or the selection gathered
  (`STATE_SELECT_MULTIPLE`), `select-refused` over what it does not take (a linked body,
  [Links](../model/bodies.md#links)), else the tool's own.
- The drawing board's tools ask theirs while the pointer is over the board
  (`sheet/stage.rs`, `tool_cursor`).

| Tool | Cursor |
|---|---|
| Select | `select`; « ± » with Shift; `select-rect` while dragging a rectangle |
| Move, Rotate | `move`, `rotate` (badge) picking and placing; `move-copy`, `rotate-copy` with the copy toggle |
| Copy along a line / a grid, Distribute | `copy-line` / `copy-grid` / `distribute` (badge), picking and placing |
| Stretch | `stretch` (badge) at every step |
| Booleans | `select-unite-a` / `subtract-a` / `intersect-a` for the target, then `…-b` for the tool part |
| Cuboid, Cylinder, Regular prism, Prism | `pencil-cuboid`, `pencil-cylinder`, `pencil-regular-prism`, `pencil-prism`; `pull` (badge) for the height |
| Turn | `pencil-turn` |
| Paint | `paint-part` (occurrences), `paint-face-1` (faces), `picker` (« Prélever ») |
| Erase, Measure, Measure angle, Measure length, Measure area, Measure volume (« ± » while Shift is held, except over parts, as the picking's), Section, Profile, Round, Chamfer, Taper, Reorient, Imprint, Capture, Export Flat | the tool's badge (Imprint « ± » while gathering; Round and Chamfer refused over a linked body, Taper over a face it refuses, Measure angle over a curved face) |
| Sheet: Rectangle, Circle, Line | `pencil-sheet-rect`, `pencil-sheet-circle`, `pencil-sheet-line` |
| Sheet: a view being oriented | `orbit` (badge); the system's hand for a view that cannot be turned |
| Sheet: dimensions, new view, projected view, parts list, text | the tool's badge (`dim-linear`, `dim-radius`, `dim-diameter`, `dim-rise`, `dim-angle`, `dim-chamfer`, `dim-run`, `dim-note`, `place-view`, `project-view`, `parts-table`, `text`) |

**What is written by the pointer keeps off the cursor's drawing**: each cursor's footprint
(`cursors::footprint`, the bounds of its visible pixels about its hotspot, worked out once from
its rasterised image) places the view's tooltip — the inference's, « Prélever »'s material —
under it (above it near the view's bottom, moved left at its right edge, `viewport::marks::tip_place`)
and is what the lengths keep clear of. A hotspot is anywhere in the 32 × 32 image (a pencil's
tip at its bottom left, the pipette's at its top left), so a fixed offset from the pointer
would put the tooltip under some cursors. The system's cursors count as a 24-point square.

## Handing it to the system

- **One decision per frame**, at the end of `SkraftApp::ui` (`cursors::apply`), once every
  widget has said its `CursorIcon` (egui resets it to `Default` each frame): the view's cursor,
  which it asks for while hovered (`cursors::ask`), else `select` where the icon is still
  `Default`, else the system's icon.

- **Native**: egui's `Context::set_cursor_image` (`CustomCursorImage`, straight RGBA), which
  eframe gives winit (`CustomCursor::from_rgba`). The SVG is rasterised by resvg once per cursor
  and scale, cached: the same `Arc` every frame, which egui-winit dedupes by pointer (no upload
  each frame). The image is sticky between frames: `apply` sets it, or clears it, every frame.
  Windows and Linux take it in physical pixels, at the window's scale.
- **macOS**: winit 0.30.13 sizes the cursor's image in points as many as its pixels (blurry
  on Retina) and puts straight RGBA into a premultiplied bitmap (antialiased edges nearly
  opaque, as long as the cursor moves). Skraft's fork,
  [skraft-app/winit](https://github.com/skraft-app/winit) branch `skraft` (one commit on
  v0.30.13), takes the bitmap at @2x and premultiplies it; the app renders at 2× on macOS
  whatever the screen (AppKit downsamples on a 1x screen). `[patch.crates-io]` in `Cargo.toml`,
  by `rev`: a winit upgrade carries the commit over.
- **Web**: eframe drops `cursor_image` and sets the canvas' inline `cursor` style each frame. A
  style sheet added on the first custom cursor has one `!important` rule per cursor, which wins
  over the inline style, chosen by the canvas' `data-cursor` attribute (the SVG's name, set
  when it changes): PNGs at 1x and 2x in `image-set`, the hotspot in CSS pixels, `default` as
  fallback.
