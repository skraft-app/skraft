<!-- src: d2be6f8e907d -->
# How Skraft models

<!-- src: a55f8318c3fd -->
Skraft draws **solids**: real closed volumes, not surfaces stuck together. A hole stays round,
a part always knows its volume and its exact dimensions. This page goes through the few ideas
everything rests on, while building a small shelf: two uprights, three shelves and a notch at
the foot of the uprights.

<!-- src: c34b36f7bdca -->
To find your way around the window: [The Skraft window](screen.md).

<!-- src: e12c426d544f -->
Lengths are in millimetres. A value is typed on the keyboard while a tool is at work, then
Enter: there is no box to click first.

<!-- src: 849c897829dd -->
## 1. Everything you draw is a part

<!-- src: 2593c17c72db -->
In the “Build” tab, “Draw” group, choose “Cuboid”.

<!-- src: 1f9cafa6187c -->
![“Cuboid” in the ribbon's “Draw” group](../images/en/shelf-01-cuboid-tool.png)

<!-- src: 077963b4249c -->
Click a first corner on the ground, type `18;300` then Enter for the base, then `800` and
Enter for the height.

<!-- src: cc17c6d447f4 -->
![The first upright: 18 × 300 × 800](../images/en/shelf-02-upright.png)

<!-- src: 2173934059e2 -->
This block is already a **part**: an object of its own, with its length, its width and its
thickness, which the “Parts list” will count. There is no loose geometry in Skraft: no stray
lines or faces to gather afterwards. Every shape drawn becomes a part, and a part never merges
with its neighbour, even when they touch.

<!-- src: 0e80474147ab -->
## 2. The copies of a part stay linked

<!-- src: a79a765d9ab2 -->
Choose “Move”, in the “Manipulate” group.

<!-- src: 525e7d9c4692 -->
![“Move” in the ribbon's “Manipulate” group](../images/en/shelf-03-move-tool.png)

<!-- src: fff5465cdd21 -->
Click the upright, then its corner on the ground as the start point. Tap the copy key once
(Option on Mac, Ctrl elsewhere): you are now moving a copy. Type `<582;0;0>` and Enter: the
copy lands 582 further along the red axis.

<!-- src: 9e0758bd39eb -->
![Two uprights, two instances of the same part](../images/en/shelf-04-two-uprights.png)

<!-- src: d8df4ed93fb0 -->
These two uprights are not two parts but **two instances of the same part**. Whatever you change
in one shows in the other, and the “Parts list” counts one part, quantity 2. Step 5 shows it.

<!-- src: 73c94bbd499b -->
Typing `<dx;dy;dz>` moves by these distances along the red, green and blue axes. A single
length, such as `582`, moves in the direction the mouse was taken.

<!-- src: e04b577c4c40 -->
## 3. Placing the shelves

<!-- src: edd45e5ca236 -->
Draw a “Cuboid” aside, on the ground: `564;280`, then `18`. With “Move”, take it by its front left
corner and put it down by clicking the inner corner of the first upright, on the ground. It stays
selected: click that corner again, type `<0;0;80>`, and it goes up by 80.

<!-- src: 797dd5f7e417 -->
For the two other shelves, click its corner again, tap the copy key, then type `<0;0;351>`: a
copy appears 351 higher. Then type `2x`: there are now two copies at the same interval.

<!-- src: 7dfedf85add7 -->
![Three shelves between the uprights](../images/en/shelf-05-shelves.png)

<!-- src: 8e3747bb7176 -->
The three shelves, too, are three instances of one part.

<!-- src: e58abf4eda9a -->
## 4. A part is made of solids that add and take away

<!-- src: 91a39e5c2904 -->
We want a notch at the foot of each upright, at the front, to fit a plinth. Double-click the
left upright: the part **opens**. The rest of the model fades, the upright shows see-through and
its own axes replace the model's.

<!-- src: a058c9f3a136 -->
In an open part, what you draw does not make a new part: the shape becomes a **solid of the
part**. Choose “Cuboid”, click the front corner of the upright on the ground, then the point 18
wide and 80 high on its front face. The height then follows the cursor: push it into the
upright, then type `60`. A typed height keeps the cursor's way; `-60` would go the other side.

<!-- src: 99e7a4a8387f -->
While you draw, the shape already shows in the colour of what it will do, from its base on: in
red, the colour of machinings, since it will take material away.

<!-- src: 71cbb1b1901f -->
![The cuboid pushed into the upright, in red: it will take material away](../images/en/shelf-08-pushing.png)

<!-- src: 2938a18d3c50 -->
![The open upright: the cuboid drawn is a machining](../images/en/shelf-08-machining.png)

<!-- src: 8fe9d911b7f7 -->
This cuboid is a “Machining”: it **takes away** material. A part is thus made of three kinds of
solids:

<!-- src: 92653c03d9d7 -->
- a “Blank” adds material: it is the first solid of every part;
- a “Machining” takes some away: a notch, a hole, a groove;
- an “Intersection” keeps only what is inside it.

<!-- src: 69004a4d6be0 -->
In an open part, the “Solid” choice, in the tool's options, says what the shape drawn will do:
“Remove” (the default at first), “Add” or “Intersect”. The choice holds for all the drawing
tools and stays the same from one opening of a part to the next. The shape being drawn takes its
colour: red for “Remove”, the part's for “Add”, the blue-green of intersections for “Intersect”.
So does the small shape following the pointer before the first click: you see what the tool will
do before starting.

<!-- src: a5440a15e4fd -->
![“Solid” in the “Cuboid” options: “Remove” is chosen](../images/en/shelf-06-solid.png)

<!-- src: 8b2adec2fabd -->
These solids stay, each with its shape and its place. A machining can be moved, changed or
deleted afterwards; deleting it fills the notch again. The order they were drawn in does not
matter: every machining takes material away from all the blanks of the part.

<!-- src: d3f340274d7f -->
To close the part, click beside it, or press Esc with “Select”: a first Esc lets the selection
go if there is one, the next one closes the part. Esc does the same at every level: a module you
entered, a composition, a profile.

<!-- src: e1a2d5c58d5b -->
## 5. The copies follow

<!-- src: da9cc2033b41 -->
![Both uprights have the notch](../images/en/shelf-09-copies.png)

<!-- src: 172415e88d98 -->
The notch was drawn in one upright only, yet both have it: they are two instances of the same
part. This is what lets you draw once what repeats.

<!-- src: f444d4a18860 -->
When only one instance should change, the “Scope”, in the card under the ribbon, decides it
while the part is open: “All Instances” (the default at each opening) or “This One”, which makes
it a part of its own.

<!-- src: 420dbf0cb7bf -->
![“Scope”: “This One” to change this instance only](../images/en/shelf-07-scope.png)

<!-- src: e56cfcf31945 -->
“Make Unique” (“Compose” tab, “Components” group) separates the selected instance at any time.

<!-- src: 686663b592ca -->
## Grouping the parts into modules

<!-- src: f9a34377e574 -->
To keep the shelf in one piece, select its five parts and choose “Group” (“Compose” tab,
“Components” group, shortcut G). A **module** gathers instances of parts, or other modules; it
moves and copies like a part, and its copies stay linked the same way. Double-clicking a module
enters it, to work on its parts; “Ungroup” takes it apart.

<!-- src: 39e1e4623754 -->
## Points and alignments

<!-- src: 3bda99ff30fa -->
When a tool waits for a point, the pointer catches what it hovers, and a tooltip says what:
“Endpoint” on a vertex, “Midpoint” or “Third” on an edge, “Center” of a circle or a regular
polygon (not of a square), “On edge”, “On face”, and “On grid” when nothing is hovered and the
[grid](view.md#what-the-view-shows) is shown. A point comes before an edge, an edge before a face.

<!-- src: 908d4b9b2f92 -->
From a tool's start point, the pointer also follows the red, green and blue axes: a dotted line
in the axis's colour shows it, with “On red axis”.

<!-- src: 9ce4732d5ad2 -->
**Tracked points.** Leave the pointer half a second on a vertex, a midpoint or a centre, without
clicking: the point is **tracked**, circled with a purple ring. Moving away, the pointer lines
up with it along the axes, “From point, on green axis”: handy to put a corner straight above
another without touching it. Two points stay tracked at once, the latest; between them, a small
purple dot marks the “Middle of tracked points”. They go with Esc, on a change of tool and at
each operation done.

<!-- src: ef853fb303bc -->
**The edge hovered comes before the axes.** Sliding along an edge that leaves the start point
or a tracked point, the pointer stays “On edge”: it does not jump onto an axis passing close by.
Where a tracked point's axis crosses another edge, the pointer stops on the crossing: on the
edge, and lined up with the point.

<!-- src: 63aff46f9c56 -->
**Locking a direction.** While a line is offered, holding Shift keeps it: the pointer no longer
leaves it, even over something else. The arrows lock an axis: → the red one, ← the green one, ↑
the blue one; ↓ frees it.

<!-- src: 83fa723adab2 -->
Hovering a vertex, a midpoint, a crossing, an edge or a guide away from the line then **aligns**
the point with it. What is aimed at has its marker, a purple dashed line links it to the point,
and the tooltip names both: “On red axis, aligned with endpoint”. An edge or a guide at a slant
aligns nothing. Where a guide crosses the line, the pointer stops on the crossing.

<!-- src: 8a209589b5be -->
## No history, yet nothing is set in stone

<!-- src: c5b364092a78 -->
Every operation applies at once: there is no construction tree to replay, as in some CAD
software. What stays editable is the part itself: its solids, their shape and their place.
“Undo” goes back step by step.

<!-- src: c8b532a9de54 -->
## In short

<!-- src: 402c994eed48 -->
- Everything you draw is a **part**, with its dimensions.
- The copies of a part are **instances**: they change together.
- A part is made of **solids**: blanks that add, machinings that take away; double-click it to
  open it and change them.
- **Modules** gather parts, and copy like them.
- The pointer catches points and edges, and lines up with **tracked points**: those hovered for
  half a second.
