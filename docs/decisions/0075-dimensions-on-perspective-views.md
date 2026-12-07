# A perspective view is dimensioned along its subject's axes

- Status: accepted (2026-12-07; built)
- Design: [Drawing](../ui/drawing.md#dimensions)
- Amends [0051](0051-drawing-views-chosen-and-framed-on-the-sheet.md) (a perspective view took no
  dimensions)

## Context

0051 left perspective views without dimensions: a length on their paper is not the model's,
and changes along the view. Since issue #30 an oblique parallel view (iso) measures in the
model instead — along its subject's x, y or z, or aligned in true length — with extension lines
along another axis, as an axonometric drawing has them. A perspective is read the same way: its
values come from the model, not from the paper; only how they are drawn differs, a line along an
axis no longer keeping one direction across the sheet.

## Decision

- **A perspective view is oblique** (`dims::Sight::oblique`): its linear dimensions go along the
  subject's axes or aligned in true length, its angles are the model's, picked and placed by the
  rules of a parallel oblique view, read at the points' middle.
- **Drawn through its vanishing points**: a view maps its subject onto the sheet in homogeneous
  points (`dims::Sight`), a direction of the model having its point where its lines meet — at
  infinity in parallel. A linear dimension's line runs towards its axis's point, its extension
  lines towards their axis's, so that the dimension converges with the model. Parallel, the
  construction gives the drawing it had.
- **Text and arrows keep their paper size**, laid along the line as the sheet shows it there:
  readable at any depth.
- **The offset stays in paper millimetres**, measured at the points' middle along the extension
  lines there: the file format does not change, and a view switching between parallel and
  perspective keeps its dimensions nearly where they were.
- **A radius or a diameter of a circle seen neither face on nor edge on** (an ellipse: in
  perspective, in an oblique view, or slanted in any view) takes a leader to the circle, as a
  chamfer does.
- **A dimension whose point is behind the eye** is not drawn; its entity info says « hors
  champ ».

## Alternatives considered

- **Text and arrows laid in the model**, foreshortened with it: a true perspective, unreadable
  far off or seen at a slant.
- **An offset in model millimetres in perspective**: steady when the eye moves, but a field of
  its own and another look at each switch.
- **An angle's arc built in the model** (an ellipse on the sheet): kept as a circle on the paper,
  as an oblique view draws it; its value is the model's.
- **No dimensions in perspective** (0051): a presentation's perspective view could not carry
  its main sizes.

## Consequences

- The vertices and edges of a perspective view are snapped on, by the dimension tools and by
  drawing on the sheet.
- A dimension made Horizontal, Vertical or Aligned in a face view keeps measuring the same model
  directions in perspective; an aligned one between points at different depths reads its true
  length there.
