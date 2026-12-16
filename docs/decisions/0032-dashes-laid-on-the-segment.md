# Dashes laid on the segment, in model units, the guides' on screen

- Status: accepted (2026-11-18)
- Design: [Display](../render/display.md), [Drawing helpers](../render/drawer.md)

## Context

Lines are quads widened by the vertex shader, and dashes are made by the fragment shader
(earlier, dashes were cut on the CPU, up to a thousand pieces a segment). From 2026-11-17 every
dashed line had its dashes spread evenly on screen: a line running away saw its dashes slide
along it as the view orbited (the "swimming" dashes), which the CPU dashes, cut on the segment,
did not have.

## Decision

Since 2026-11-18, dashes are laid on the segment itself: the vertex shader passes a distance
along it with perspective-correct interpolation. Three ways (`render::Lay`):

- **anchored** (a tool's dashed lines, a box's half edges): a dash at both ends, the number of
  periods set by the length on screen, the pattern stretched to fit; a box's half edges have
  theirs spread evenly on screen rather than on the edge (since 2026-12-16, see below);
- **in model units** (curves, hidden parts, every other dashed line): one period for the whole
  picture, the power of two (model units) nearest to the pattern's length at the view's focus;
  dashes fade into a line where they would be a few pixels long;
- **on screen** (the guides): as long on screen everywhere, held still as the view pans,
  sliding along the guide as it orbits.

### Boxes' dashes even on screen (2026-12-16)

A box's dashes laid on its edges shrank to dots along an edge running away from the eye — a
selection or context box seen close up, its far end small, its near end in long dashes. A box
frames what it marks, it is not geometry: its half edges keep their anchoring (a dash at every
corner, one across the middle) but spread their dashes evenly on screen, as long all along
(`LAY_ANCHORED_SCREEN`). They slide a little along the edge as the view orbits, held at the
corners. Tried before (the user's choice): every box's dashes in model units, held still on the
edges — refused, less regular than the anchored ones.

## Alternatives considered

- Dashes spread evenly on screen for every line (the state from 2026-11-17): swimming as the
  view orbits.
- A period chosen pixel by pixel (tried on 2026-11-18, the nearest power of two to the
  pattern's length there): it kept the dashes about their length on screen, but a receding
  guide then had dashes of every size, shrinking then doubling all along it. Refused.
- The guides laid in model units: held still, but their dashes shrank as they ran away. The user
  preferred them swimming, as long on screen (2026-11-18).

## Consequences

- The distance is laid from the segment's nearer end, the phase passed in two parts (high, low;
  computed in `f64`) and taken modulo the period exactly, so a line far from its phase's origin
  keeps its dashes.
- Anchored dashes jump when the count of periods changes; model-unit dashes double or halve as
  the view zooms by a factor two.
