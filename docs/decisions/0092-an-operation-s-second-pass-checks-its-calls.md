# An operation's second pass checks it makes the first's calls; what it cannot, the next one does

- Status: accepted (2026-12-20; built)
- Design: [The kernel](../model/kernel.md#pure-kernel-tasks), [Generators](../model/generators.md#recomputing)
- Amends [0085](0085-generators-keep-their-frames.md): a part made turns its content in its
  panel's plane only, by the operation following the one that turned its axes

## Context

An operation applies in two passes ([0001](0001-asynchronous-kernel.md)): the first records the
kernel's calls with stand-in solids, the second replays the operation and hands out the outputs
in order, taking for granted it makes the same calls. Nothing checked it.

A part made by « Panneauter » whose panel's axes turn has its content turned alike
(`turn_made`). The turn is computed from the panel's frame, which only the kernel gives: the
first pass, its panel a stand-in, turned nothing and recorded the part's shape with its content
as it was; the second turned it, and took that shape. The part's recipe and its shape no longer
agreed, in silence, until some later change computed the shape again. And the turn was the
frame's whole change, its tilt too: a taper's slope changed tilted the panel, and its content
was turned back to keep its orientation in the world.

Reported 2026-12-20 on a hexagonal lampshade: its holes, square to the panels, stayed so on
screen after a taper's slope was changed; they were turned in the file, 24.4° off the panels,
and showed so as half moons once a change that should have changed nothing computed the parts
again. A guard put on the second pass found a third case besides the two known: a shared panel
turned a half turn.

## Decision

1. **The turn is the frame's in its panel's plane** (`turn_about`, about the frame's blue
   axis): the face tilting carries the part's bodies with it; a longest edge another turns them
   to keep their orientation on the panel, as before.
2. **What an operation's second pass would do that the first could not know, it leaves to the
   operation following it** (`Outcome::then`): the turns found (`MadeTurn`) make an
   `Operation::TurnMade` (now `FollowMade`), applied right after, in the same undo step (`History::amend`; the
   editor queues it first, `After::InStep`). Its turns are data: both its passes make the same
   calls. The first operation turns nothing in either pass.
3. **The second pass checks each call against the first's** (`Replayer`): it makes the task
   again, the same code as the recorder (`recipe_task`, `panel_task`…), its solids numbered as
   the job names them, and refuses the operation (`Refusal::OutOfStep`) when it is not the task
   recorded at its place — the same solids, placed alike, the same parameters, a node's bodies
   down to its leaves (`same_call`, `same_tree`). Left out: how faces are named, and a level of
   a node's tree computed already on either side (an earlier task's, a cache), which stands for
   what is under it — the first pass decides them from what it knows before the kernel answers
   (`Solver::named_later`, a face map given since), the shapes the same.

## Alternatives considered

- **The kernel turning the content** (a recipe's placement given relative to a panel task's
  frame): one round trip, but the kernel would learn what generators mean, which stays the
  model's (0001).
- **The turn left in the operation, the shape computed again by a second job of its own**:
  the same two round trips as an operation following, with a step of the editor's made for it.
- **The guard alone, refusing**: the operations turning a panel in its plane refused, where
  they are right.
- **The tasks compared whole**: forty operations refused for names or a node's tree started
  from an earlier result, their shapes the same.

## Consequences

- A panel turned in its plane costs a second job, the parts it turned computed again; a slope
  changed, none.
- A divergence between the passes is refused at once, said as an operation out of step, where
  it left a part's shape out of step with its recipe.
- `Previewed` became `FirstPass`: what the first pass hands the second — the slabs and panels
  it took from those previewed, the tasks it recorded.
- Files saved before: a content turned by a slope change stays turned, a shape kept from before
  computed again at its next change; put back by hand (no conversion: it cannot tell a turn
  meant from one made by this).
- Since 2026-12-25 the machinings linked to a part a generator made again are left to that
  operation too: « Détacher » or a stretch beside equal panels holding some was refused, the
  first pass splitting the part they share.
- Abandoned (Esc) between the two, or the second failing, the whole step is taken back
  (`History::mark`, `take_back`): kept without what follows it, its machinings would be off
  their links, which no later change puts back.
