# A generator keeps its frames, and reads its parts' axes from the parts

- Status: accepted (2026-12-14; built; amended 2026-12-20 by
  [0092](0092-an-operation-s-second-pass-checks-its-calls.md): the content turned in the panel's
  plane only, by the operation following)
- Design: [Generators](../model/generators.md#the-model)
- Amends [0078](0078-generators-parts-made-from-a-source.md): what an output keeps of where its
  part lies

## Context

A generator (« Trancher », « Panneauter ») kept, for each key, where its part's axes lay in its
source (`GeneratorOutput::placement`): the occurrences standing for the key moved by its change,
and its source was drawn through the part made by its inverse (« Modifier le panneautage »).

That fact is the part's, not the generator's: anything that gives the part other axes changes
it. « Réorienter » did, knowing nothing of generators: the placement was left behind, the source
drawn turned when its paneling was opened, and the part put back in the panel's axes at the next
change, its generated body, turned with the rest, then misplaced. Feedback of 2026-12-14; the
user asked that a tool need not know the others for this to hold.

## Decision

1. **An output keeps its frame** (`GeneratorOutput::frame`): where its generated body's own
   axes lie in the source — those the generator built its solid in (a panel's; a slab's, the
   source's or those of the part whose place it took). Only the generator changes it.
2. **Where the part's axes lie is read from the part** (`Document::placement_of`): the frame,
   the part's placement of its generated body undone — through a composition holding it, and,
   chained, in the source of the generator its part is now. Every use reads it there: the
   occurrences moved by a key's change (its placement before, in the part it was made in; after,
   in the part it is made in now), the source drawn or reached through a part made, a new key's
   part placed beside the first.
3. **What gives a part other axes knows nothing of generators**: « Réorienter » brings the
   generated body into the new axes as any body, so the placement read follows. A part's own
   orientation is kept relative to its key's frame: a panel thicker, its axes turned alike.
4. **A file at revision 7 or before** renames `placement` to `frame`, its value the same: the
   generated body was held in the part's axes but in a part « Réorienter » turned since, whose
   placement was left behind — the frame, always.

## Alternatives considered

- **« Réorienter » updates the placement** (it would call into the generators): the fix asked
  first, rejected by the user — every gesture changing a part's axes, today's and tomorrow's,
  would have to know the generators.
- **The generator watching its parts** (an event on each change of a part's axes, the generator
  reacting): the same decoupling with machinery — events from every operation, their order, both
  passes of an operation and undo kept in step — where reading the part is a function of the
  document, undone with it.
- **Keeping both** the frame and the placement: two facts to keep in step again.

## Consequences

- The part's axes for a key are computed on each read (a walk of its bodies, the compositions
  holding the generated body): a few calls per key and per operation, no kernel task.
- A part made reoriented keeps that orientation through its generator's changes; its key's frame
  turning (a panel's longest edge another) turns it alike, what it holds besides its generated
  body kept turned as on the panel (`turn_made`) — its turn in the panel's plane only, done by
  the operation following ([0092](0092-an-operation-s-second-pass-checks-its-calls.md)).
- Not covered: a module standing for a key chained (the module « Panneauter » made, its panels
  panelled again) given other axes — its axes are taken for those of the source of the generator
  its parts are.
