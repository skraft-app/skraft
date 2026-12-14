# Stretch keeps a profile's arcs circular, and never loses a profile in silence

- Status: accepted (2026-12-14; built)
- Design: [Stretch](../tools/stretch.md#where-the-stretch-applies), [Prism tool and profiled blanks](../tools/prism.md)
- Amends [0058](0058-stretch-scales-curves-across-a-cutter.md): what has a profile is stretched
  on its profile, B′ scaling only what has none

## Context

A body drawn in Skraft keeps the profile it is built from (an outline of corners with radii and
bent sides, [0076](0076-profiles-as-corners-with-radii.md)), which the Profile tool edits. A
stretch kept it only while every arc stayed whole in one section: a cutter across a bent side or
a fillet stretched the solid by B′ — the arc scaled into an ellipse, which a profile cannot hold
— and the body silently became a free shape, its Profile tool gone. 0058 had put off « stretching
the recipe » to later.

Feedback of 2026-12-14: a rail with an arched top, stretched through its arch, lost its profile
without a word.

## Decision

1. **An arc across a cutter stays an arc of a circle**, the body rebuilt from its stretched
   profile (`BodyProfile::stretched`, then its primitive), not rewritten by B′:
   - a fillet (a corner's radius): its corner moves with its section, its radius is kept;
   - a bent side: its ends and its middle each move with their section, the arc made again
     through them (`bulge_through`) — along its chord its sagitta is kept (as the Profile tool
     keeps it when a side moves), along its sagitta it grows by the move;
   - a half circle or more across a cutter cannot (its sagitta kept, it would no longer be
     tangent to its neighbours): the profile is lost, as is a stretch askew.
2. **A profile is never lost in silence**:
   - lost whatever the length — lost both ways for the least move (a cutter across a half
     circle, a stretch askew) — it is **warned of when the grip is hovered**, before the
     stretch (`Document::profiles_lost`), in an amber tooltip: the cursor's tooltip has a kind,
     note, warning or error (`TipKind`, a toast's colours);
   - lost past some length — an arc's chord shorter than twice its sagitta, a sagitta flattened
     or grown to a half circle, an outline folding — **the pull stops there**
     (`Document::profile_range`: a bisection on the profiles alone, the sections' moves being
     proportional to the pull), the tooltip saying why; a length typed past it is refused,
     saying the same. A profile lost one way only bounds that way from no move at all: an arc
     left at its limit by the last stretch stops the next one at once.
   - A turned body is refused instead ([Turned bodies](../tools/turned-bodies.md)): bounded the
     same way, never counted as lost.
3. **The preview is drawn in wireframe**, everything the stretch reaches — stretched, moved, or
   left in place — so that its look does not change with the rule at work: no faces; the edges
   of a body rebuilt from its profile drawn from the stretched profile (`BodyProfile::wire`),
   the others stretched as the B-rep is (`scene::stretched_wire`, `wire_definition`). What is
   left in place is still inferred on.

## Alternatives considered

- **Ellipses in profiles**: SolidCore extrudes conic arcs (`Seg2::Conic`, a rational quadratic
  Bézier; an affine map moves its control points and keeps its weight), so the profile would
  match B′ exactly. Rejected: the Profile tool, the fillets, the tangency recognition
  (`recognized`), the snaps and the drawings all assume circles; an arc of a circle is what is
  drawn with a compass, measured by its sagitta and edited with today's grips.
- **A bent side keeps its radius** along its chord (its sagitta growing): a stretched arch would
  rise; the Profile tool already keeps the sagitta.
- **Letting the compression go on and the profile go**, warned during the pull: the warning
  then mixes with the inferences' tooltip, and an ordinary gesture loses the profile.
- **The shaded mesh projected onto the new arcs** (each point of an old arc moved to the same
  fraction of the new one): exact for the arcs, but blind to the profile's rules — a fillet
  shrunk or used up in a compression, coming back as the part lengthens — so wrong there; tried
  and dropped. **A preview computed by the kernel**: exact, but late while dragging. **Wireframe
  only for the bodies rebuilt**: the look switched in the middle of a gesture when a rule gave
  way to another.

## Consequences

- A stretched profile's arc is a circle, where the same part imported (no profile) gets B′'s
  ellipse: what has a recipe follows it.
- The B-rep stretch is no longer asked for these bodies: a stretch B′ refused (two groups
  touching at a vertex) may now pass.
- The pull stops short of a half circle by a bisection's step: the limit shown is « ~ 60 », the
  half circle itself not being a profile.
- While stretching, the parts reached lose their shading; the dotted box and the other parts
  keep the bearings.
