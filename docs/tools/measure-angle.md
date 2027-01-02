---
status: built
code: [crates/tools/src/tools/measure_angle.rs, crates/tools/src/tools/kit/guides.rs, crates/tools/src/tools/kit/protractor.rs]
---

# Measure angle

`ToolKind::MeasureAngle` (« Mesurer un angle », no shortcut) reads the angle between two edges,
two faces, an edge and a face, or three points. It lays a guide line when an angle is typed.
A measure is never saved: it stays on screen until the next click or Esc.

**Why a tool of its own** and not a mode of the [tape measure](tape-measure.md): the tape's first
click already means something on an edge (a parallel guide), and an angle needs two elements where
a length needs two points. Each tool keeps one gesture. They share what they do alike, the guide
they lay (`kit/guides.rs`).

**Why a click leaves nothing and a typed value lays a guide**: reading an angle is a question
asked of the model, often several times in a row. Typing one states what is wanted, as it does
for the tape.

## What is clicked

The first click takes what is under the cursor (`Aim`):

- **a straight edge**, a guide line or an axis as drawn (`Cx::straight_at`). An edge's middle and
  thirds count as the edge (`is_vertex`);
- **a planar face**;
- **a vertex** (any other inferred place): the angle's own vertex. The next two clicks each give a
  side.

A curved face gives no angle. The tool says so as soon as it is hovered, with the refused cursor and
a tip, for both elements. A side's point may be on one: only its place counts.

Axes hidden behind a face are not taken (`Cx::hides`, shared with the guides).

The second element is read as soon as it is hovered. From an edge, it can also be a point off that
edge: the angle goes to it. Over the face that holds the edge, or over nothing, it follows the
cursor in the guide's plane. The inference is shown only when the angle goes to it.

## The angle read

`Reading` holds the vertex, the first side `u`, the axis it turns about and the angle.

| Clicked | Angle |
|---|---|
| Two lines | Between the sides clicked, at most 180° |
| A line and a face | Between the line and its projection on the face, at most 90° |
| Two faces that share a straight edge | The material's: under 180° at a ridge, over 180° in a hollow (`FaceAim::material`) |
| Two other faces that touch | Between the sides their normals look to, which are the ones seen (`FaceAim::touching`) |
| Two faces apart | Between their planes, on the sides clicked from where they meet |

The angle that completes it to 180° (to 360° past that) is drawn beside it, smaller and fainter,
with its own side. It is left out where it says nothing: two equal angles, an edge on a face.

**Why the material's angle** between two faces that touch: it is the angle one cuts, and it does not
depend on where the faces are clicked.

## Where it is drawn

- **Two lines that cross**: at their crossing.
- **Two lines that do not meet**: on the first, where it passes nearest the second. Fine dots join
  the two. *Why*: the lines alone give this place, wherever they are clicked, so a guide typed
  there is exact. The point clicked is not.
- **Two faces that touch**, even of two parts or along a piece of a side: on the line they share,
  where both really are. *Why*: placed by the clicks alone, the vertex
  could fall on the line's extension, in the air, and the angle seemed to lie on neither face.
- **Two faces**, touching or not: the angle is the same all along their line, so its vertex follows
  the cursor over the second face, and the click fixes it. *Why*: between two edges one place only is
  right, and the angle stays there. Halfway between the two clicks, as it was first, it followed the
  cursor at half its speed, which looked like a fault.
- **A point aimed at with Shift** (below): at that point.

`Reading::center` chooses the place at each drawing, in the view as it is then. When the vertex is
out of the part of the view that the panels leave free, the arc is drawn where the first element
was clicked (`near`), and fine dots go towards the vertex. It goes back to the vertex as soon as
that is visible. The guide typed always goes through the true vertex.

## Shift keeps an element

Hold Shift over an edge or a face to keep it while the cursor leaves it. Then click a point: the
angle and the guide are at that point (`pin`), and the angle itself does not change. Fine dots
join the point to the line kept. Shift works for both elements, and the last point aimed at counts.
Releasing Shift before the click gives up what it kept. Once the click is made, Shift keeps
nothing more until it is pressed again (`spent`).

**Why**: clicking where an edge crosses another takes the point, not the edge. One click cannot
say both which edge and which point. After a vertex, a side is given by a point, so Shift holds
the inferred line there as in every tool ([Locks](inferences.md#locks)).

## The guide

An angle typed lays a guide line at that angle from the first side, turning as the arc does, in
its plane and through its vertex (`Reading::guide`). A negative angle turns the other way.

With no second element, or with two sides along one line, there is no such plane. The guide is
then laid from the edge, through the point clicked or aimed at, in the plane of the face that holds
the edge, or else in the tape's (`offset_plane`), towards the cursor (`Base`). A face clicked first
gives no direction: the value is refused, and a message says so.

Another angle typed right after lays the guide again in its place
([The previous tool](interaction.md#the-previous-tool)).
