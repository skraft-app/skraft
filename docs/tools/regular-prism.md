---
status: built
code: [crates/tools/src/tools/shapes/round.rs, crates/tools/src/tools/shapes.rs, crates/tools/src/tools/mod.rs, apps/skraft/src/workspaces/common/viewport/options.rs]
---

# Regular prism

« Prisme régulier » (`tool.regular_prism`, no shortcut; the ribbon's « Dessiner » group, between
« Cylindre » and « Prisme ») draws a part on a regular polygon: a hexagonal leg, an octagonal
post, a triangular block. After OpenCutList's `SmartDrawCircleActionHandler`, which makes these
by lowering its circle's segment count (`segment_count`, typed `6s`): the centre, a point on
the rim, then the height. What it makes is a `Primitive::Prism`, its outline the polygon
([Prism tool and profiled blanks](prism.md)): the Profile tool edits it afterwards, Stretch
stretches it, as any prism — a corner moved, it is regular no longer (no constraint is kept).

## A tool of its own, sharing the cylinder's steps

In SketchUp a circle is a polygon already: OCL's segment count only says how fine. In Skraft
the cylinder is exact, and a polygon is another shape — flat sides, a corner each, a profile of
lines where the disc has one radius grip. So the regular polygon is not a cylinder's option but
a tool of its own, named by what it makes, as the drawing tools are.

**The round base** (`shapes/round.rs`, `RoundTool<S: Round>`) is what Cylinder and Regular prism
share, as Slice and Trim share the cut plane ([Slice](slice.md)): the centre (`First`, as every
drawing tool's), the rim point snapped to the red, green or blue axis through the centre
([Inferences](inferences.md#drawing-plane)), « Mesure » (`Measure`: Radius, Diameter, and Side
for the polygon's only, Tab going to the next), the
height (`pull_at`, « Hauteur centrée »), a value typed after the shape made
([The previous tool](interaction.md#the-previous-tool)), the preview — the outline drawn, dashed
when the one made differs, the one made solid, the body's ghost in an open part. Each shape
(`Round`: `Circle`, `Polygon`) keeps its outline, its options (the offset placed among them), its texts and
what it makes, with no test of a mode.

**Why** not « Côtés » on the cylinder: its options (the point clicked, a fillet) mean nothing
for a disc, and a tool called « Cylindre » making a hexagon says the wrong thing. **Why** not a
mode of « Prisme »: its gesture places the corners one by one; centre then rim is another
interaction.

## The steps

1. **The centre**: as the cylinder's — a click on the ground or a face, the copy modifier
   held for a face's centre, then Shift for a disc (its circle the rim, the polygon inscribed
   in it or around it as « Point » says), the other modifier from a corner.
2. **The rim**: the point clicked is a corner or a side's middle (« Point »); the polygon turns
   with it. Its length is shown and typed as « Mesure » and « Point » say together:

   | « Point » \ « Mesure » | « Rayon » | « Diamètre » | « Côté » |
   |---|---|---|---|
   | « Sommet » | centre to a corner (« Rayon ») | corner to corner (« Diamètre ») | a side (« Côté ») |
   | « Milieu » | centre to a flat (« Au plat ») | across flats (« Sur plats ») | a side (« Côté ») |

   What is measured is drawn with its length (`Round::measured`): the radius dashed from the
   centre, the diameter dashed through it; a side, lying on the outline where a dashed line would
   not be seen, bold over it (lifted, `Pen::x_ray`) — the corner's side going on
   counter-clockwise, or the side whose middle the point is —, it and its length in the plane's
   colour, as the prism's sides. A side's length is 2R sin(π/n), R the centre's distance to a corner
   (issue #60: a polygon of sides of 500). Typed: `r` or `r;h`, the length the box names, the way
   the cursor gave.
3. **The height**: as every drawing tool's.

## From a side

« Base » : « Côté » (`BASE`, saved; « Centre » the steps above) draws the polygon on one of its
sides — on a part's edge, its two corners clicked — (issue #60), in steps of their own
(`RoundState::SideEnd`, `SideWhich`); a shape says whether it can (`Round::by_side`: the
polygon, not the circle):

1. **The side's first end**: the first click, as the centre's (`First`); the plane an arrow
   locked kept, the arrows then free (`Command::ClearLocks`), as the prism's first corner. The
   gauge before it has a corner on the cursor, its first side along the plane's first axis.
2. **Its second end**: as the prism's first side, the same code (`shapes::segment_end`,
   `segment_plane`, `segment_preview`, [Prism](prism.md)): inferred from the first end (its
   axes followed, an arrow locking the direction), its plane the box's second corner's; drawn
   with the guide in the colour of the axis it runs along, the side and its length in the
   plane's. Typed: `l` its length the way the cursor gave, or `l;h` at once.
3. **Which side of it**: the polygon follows the cursor across the side, a click setting it.
   Typed at once (`l;h`), the one where it lies over the face the side is on (a part's top:
   inside it), else its left about the normal (`RoundTool::first_side`). Typed here, `h`.
4. **The height**, as every drawing tool's. A base typed after it (`l;h`) keeps the first end
   and the direction.

The polygon from its side is the polygon's own (`Polygon::on_side`): the side's middle, the
centre R cos(π/n) across it, a corner at the first end; it then goes through the same
`primitive`. « Mesure » and « Point » mean nothing there — the length is the side's, its ends
corners —: they stay in the bar greyed (`Round::option_enabled`, [Tool option
bar](../ui/interface.md#tool-option-bar)). « Base » comes after them: Tab cycles the first
choice that applies, « Mesure » in the centre's steps, « Base » in these.

## What it makes

The polygon's corners, counter-clockwise about the centre, its first side the one running
nearest the drawing frame's red side, else its green one: the part's red axis goes by the first
of its longest edges ([Data model](../model/data-model.md)), all of the same length here, so a
part's axes follow the drawing's as a cylinder's do — a hexagon clicked on a corner along red
is 2R long along red. `Primitive::Prism { origin: the centre, profile, height }`, the profile
the polygon, its fillets on every corner; `BodyProfile::drawn` keeps it, its plane the one drawn
on ([Prism tool and profiled blanks](prism.md#the-profile-in-the-part)).

## Options

In the bar's order — the shape first (its sides, offset, fillet), then how the rim is read;
each `Round` gives its whole list, the offset where it reads best (the cylinder's first):

- **« Côtés »** (saved, 6 at first, 3 to 999 as OCL's): an `OptionValue::Count`, typed in its
  field or `6s` in the measurements box at any step (OCL's `_read_segment_count`).
- **« Décalage »** (shared with Cuboid, Cylinder, Prism, `3x`): the polygon's sides moved out
  (in, negative) by this length — the apothem grows by it, the corners staying on their rays.
- **« Congé »** (saved, `5r`, the tool's own as the cuboid's and the prism's): every corner
  rounded by this radius, after the offset; one reaching the apothem would leave no side (a
  circle: the cylinder's), refused (« Congé trop grand : moins que la distance du centre au
  plat »), the step kept.
- **« Mesure »** (« Rayon » / « Diamètre » / « Côté », saved, Tab), **« Point »** (« Sommet » /
  « Milieu », saved): the table above. Two choices and not one of six: the radius of the
  cylinder's measure stays the same option, and the distance from the centre to a flat is had
  with no other word. With « Côté », « Point » only turns the polygon. The cylinder offers no
  « Côté »; a side asked of it reads as its radius (`Circle::set_measure`).
- **« Base »** (« Centre » / « Côté », saved): what the first click is, [From a side](#from-a-side).
- **« Hauteur centrée »**, **« Depuis un coin »**, then the part options ([Draw options](draw-options.md)).

## Refused

- « Prisme vide : une dimension est nulle »: no rim or no height.
- « Rayon nul »: a length typed of zero.
- « Le décalage ne laisse rien de la forme »: an offset in past the apothem.
- « Congé trop grand : moins que la distance du centre au plat ».
