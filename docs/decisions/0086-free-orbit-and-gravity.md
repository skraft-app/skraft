# The orbit has no bound at the poles; a free orbit rolls the view, the orbit levels it again

- Status: accepted (2026-12-14; built)
- Design: [Interaction](../tools/interaction.md#navigation), [Navigation styles](../ui/navigation-styles.md)
- Amends [0026](0026-navigation-styles-presets.md): a preset's key may depend on the OS

## Context

The orbit was a turntable about the Z of the last standard view's frame, its pitch clamped
0.01° short of the zenith and of the nadir: no view past a pole, no roll. Issue #54 asked for a
free orbit, as SketchUp's (Ctrl held, ⌥ on macOS: its « gravity » suspended, the camera rolls;
released, the orbit levels the view again as it turns) or Onshape's (free by default, Alt for
the constrained one). SketchUp's own orbit has no bound at the poles: past one, the view is
upside down; Shapr3D's turntable behaves alike.

## Decision

1. **The orbit has no bound**: past the zenith (or the nadir) the view is upside down. Upside
   down, a horizontal drag turns the frame the other way, so the model keeps following the
   hand; the way is **fixed when the gesture begins** (`Editor::upside_down`), so the view
   never jumps as it crosses the pole — till the next gesture, the turn then looks reversed, as
   in Shapr3D.
2. **A free orbit** (`NavAction::FreeOrbit`) turns the camera about its own up (horizontal drag)
   and right (vertical drag), about the same pivot and at the same speed as the orbit: the view
   rolls. It is a gesture of the navigation styles: SketchUp's, the middle button with **⌥ on
   macOS, Ctrl elsewhere**, as SketchUp has it; Onshape's, the right button alone (the orbit
   then with Alt), as Onshape has it; on the trackpad, ⌥ (Alt) with two fingers (Ctrl + scroll
   is the zoom). The modifiers being read at every event, the key pressed or released during an
   orbit switches it, as in SketchUp.
3. **The camera keeps a roll**: yaw, pitch (now in (-π, π]) and roll in the frame of the last
   standard view, which stays the frame of « up ». A free orbit writes the orientation it
   reaches as the yaw, pitch and roll giving it, of the two ways (past the pole or not) the one
   with the smaller roll (`Camera::set_orientation`).
4. **The orbit levels the view (SketchUp's gravity)**: it brings the roll back to 0 by as much as
   it turns (a radian of roll per radian of orbit), a standard view at once.
5. **The roll is kept in `view.json`** (`SeenCamera::roll`), only when not 0: a file without it
   reads with none, an older version ignores it. Not the document: no file format change.

## Alternatives considered

- **Tilting the frame itself** (`frame = R · frame`, no new angle): no field to add, but the
  frame of « up » is lost after a free orbit, so the orbit could not level the view again; the
  turntable would turn about a tilted axis until the next standard view.
- **The roll kept after a free orbit** (the orbit turning about the tilted axis): a view once
  tilted stays so; SketchUp's habit, and what its users expect, is the levelling.
- **Levelling at once** when the key is released: rolls the view in one jump, what the turntable's
  *Why* already refused (levelling on world Z at the first orbit).
- **The turntable alone, over the poles**: answers « past the poles » but leaves no way to look
  at an oblique face square on without a frame of its own (an imported part askew).
- **One key on every OS** for SketchUp's free orbit (presets used physical keys only): ⌥ on
  Windows is not SketchUp's, Ctrl on macOS neither.
- **Another key than the copy modifier**: the copy modifier pressed over a part of a module
  under « Parts » opens the tree drop-up; a navigation now closes it as it begins (its release
  is no tap either), so SketchUp's key is kept.

## Consequences

- `Preset::style` reads the OS (`skraft_i18n::mac`), set before the preferences are read.
- A gesture beginning closes the tree drop-up ([Selection](../tools/selection.md#the-tree-drop-up)).
- The control protocol's `view.camera` gives `roll_deg`; setting `eye` and `target` levels the
  camera (roll 0).
- The component box's preview turns as with the orbit for a free orbit gesture: it has no roll.
