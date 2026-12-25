<!-- src: d2be6f8e907d -->
# How Skraft models

<!-- src: a55f8318c3fd -->
Skraft works with **solids**: real, closed volumes rather than surfaces joined together. A round
hole stays perfectly round, and a part always knows its volume and its exact dimensions. This page
introduces the few ideas that everything else is based on. Along the way, you will build a small
shelf unit with two uprights, three shelves and a notch at the foot of each upright.

<!-- src: c34b36f7bdca -->
For a tour of the window, see [The Skraft window](screen.md).

<!-- src: e12c426d544f -->
Lengths are in millimeters. To enter a value, just type it while you are using a tool, then press
Enter. There is no field to click first.

<!-- src: 849c897829dd -->
## 1. Everything you draw is a part

<!-- src: 2593c17c72db -->
In the “Build” tab, choose “Cuboid” from the “Draw” group.

<!-- src: 1f9cafa6187c -->
![“Cuboid” in the “Draw” group of the ribbon](../images/en/shelf-01-cuboid-tool.png)

<!-- src: 077963b4249c -->
Click on the ground to place the first corner. Type `18;300` and press Enter for the base, then type
`800` and press Enter for the height.

<!-- src: cc17c6d447f4 -->
![The first upright: 18 × 300 × 800 mm](../images/en/shelf-02-upright.png)

<!-- src: 2173934059e2 -->
This block is already a **part**: an object in its own right, with a length, a width and a
thickness, which the “Parts list” will count. Skraft has no loose geometry, so there are no stray
lines or faces to group together afterward. Every shape you draw becomes a part, and a part never
merges with its neighbors, even if they touch.

<!-- src: 0e80474147ab -->
## 2. Copies of a part stay linked

<!-- src: a79a765d9ab2 -->
Choose “Move” from the “Manipulate” group.

<!-- src: 525e7d9c4692 -->
![“Move” in the “Manipulate” group of the ribbon](../images/en/shelf-03-move-tool.png)

<!-- src: fff5465cdd21 -->
Click the upright, then click its corner on the ground to use it as the start point. Tap the copy
key once (Option on a Mac, Ctrl on other systems): you are now moving a copy. Type `<582;0;0>` and
press Enter to place the copy 582 mm away along the red axis.

<!-- src: 9e0758bd39eb -->
![Two uprights, two instances of the same part](../images/en/shelf-04-two-uprights.png)

<!-- src: d8df4ed93fb0 -->
These are not two different parts, but **two instances of the same part**. Any change you make to
one also applies to the other, as you will see in step 5. The “Parts list” counts them as one part
with a quantity of 2.

<!-- src: 73c94bbd499b -->
Type `<dx;dy;dz>` to move something by those distances along the red, green and blue axes. If you
type a single length, such as `582`, it moves that far in the direction of the pointer.

<!-- src: e04b577c4c40 -->
## 3. Placing the shelves

<!-- src: edd45e5ca236 -->
Draw another “Cuboid” on the ground, off to the side: type `564;280`, then `18`. With “Move”, pick
it up by its front left corner, then click the inner corner of the first upright, at ground level,
to place it there. The shelf stays selected. Click the same corner again and type `<0;0;80>` to
raise the shelf by 80 mm.

<!-- src: 797dd5f7e417 -->
For the other two shelves, click the same corner of the shelf again, tap the copy key and type
`<0;0;351>`. A copy appears 351 mm higher. Then type `2x` to get two copies with the same spacing.

<!-- src: 7dfedf85add7 -->
![Three shelves between the uprights](../images/en/shelf-05-shelves.png)

<!-- src: 8e3747bb7176 -->
The three shelves are also three instances of a single part.

<!-- src: e58abf4eda9a -->
## 4. A part is made of solids that add or remove material

<!-- src: 91a39e5c2904 -->
The next step is to cut a notch at the foot of each upright, at the front, to make room for a toe
kick. Double-click the left upright to **open** the part. The rest of the model fades, the upright
becomes see-through, and the axes of the model are replaced by the upright's own axes.

<!-- src: a058c9f3a136 -->
While a part is open, drawing a shape does not create a new part. Instead, the shape becomes a
**solid of the part**. Choose “Cuboid” and click the front corner of the upright, at ground level.
Then click the point 18 mm across and 80 mm up on its front face. The height now follows the
pointer: push the shape into the upright, then type `60`. The height you type is applied in the
direction of the pointer, so `-60` would go the opposite way.

<!-- src: 99e7a4a8387f -->
As soon as you start drawing the base, the shape takes the color of what it will do. Here it is red,
the color of machinings, because it will remove material.

<!-- src: 71cbb1b1901f -->
![The cuboid pushed into the upright. It is red because it will remove material](../images/en/shelf-08-pushing.png)

<!-- src: 2938a18d3c50 -->
![The open upright: the new cuboid is a machining](../images/en/shelf-08-machining.png)

<!-- src: 8fe9d911b7f7 -->
This cuboid is a “Machining”, which means that it **removes** material. A part can contain three
kinds of solids:

<!-- src: 92653c03d9d7 -->
- A “Blank” adds material. The first solid of every part is a blank.
- A “Machining” removes material, to make a notch, a hole or a groove.
- An “Intersection” only keeps the material inside it.

<!-- src: 69004a4d6be0 -->
While a part is open, use “Solid” in the tool's options to choose what the shape you draw will do:
“Remove” (the initial setting), “Add” or “Intersect”. Your choice applies to all the drawing tools,
and Skraft remembers it the next time you open a part. The shape you are drawing takes the matching
color: red for “Remove”, the color of the part for “Add”, and the blue-green of intersections for
“Intersect”. The small shape that follows the pointer before your first click has the same color, so
you can see what the tool will do before you start.

<!-- src: a5440a15e4fd -->
![“Solid” in the options of “Cuboid”, with “Remove” selected](../images/en/shelf-06-solid.png)

<!-- src: 8b2adec2fabd -->
Each solid remains in the part, with its own shape and position. You can move, change or delete a
machining at any time. Deleting it fills the notch back in. The order in which you draw the solids
does not matter: each machining removes material from all the blanks in the part.

<!-- src: d3f340274d7f -->
To close the part, click outside it, or press Esc with the “Select” tool. If something is selected,
the first Esc clears the selection and the next one closes the part. Esc works the same way at every
level, whether you are in a module, a composition or a profile.

<!-- src: e1a2d5c58d5b -->
## 5. Every copy gets the change

<!-- src: da9cc2033b41 -->
![Both uprights have the notch](../images/en/shelf-09-copies.png)

<!-- src: 172415e88d98 -->
You only drew the notch in one upright, but both have it, because they are two instances of the same
part. This way, you only need to draw repeated details once.

<!-- src: f444d4a18860 -->
To change only one instance, use the “Scope” in the card below the ribbon while the part is open.
“All Instances” is selected each time you open a part. Choose “This One” to turn the instance into a
separate part.

<!-- src: 420dbf0cb7bf -->
![“Scope”: choose “This One” to change only this instance](../images/en/shelf-07-scope.png)

<!-- src: e56cfcf31945 -->
You can also separate the selected instance at any time with “Make Unique” (“Compose” tab,
“Components” group).

<!-- src: 686663b592ca -->
## Grouping the parts into modules

<!-- src: f9a34377e574 -->
To keep the shelf unit together, select its five parts and choose “Group” (“Compose” tab,
“Components” group, shortcut G). A **module** groups instances of parts, or other modules. You can
move and copy it like a part, and its copies stay linked in the same way. Double-click a module to
enter it and work on its parts. Use “Ungroup” to break it up again.

<!-- src: 39e1e4623754 -->
## Snapping and alignment

<!-- src: 3bda99ff30fa -->
When a tool needs a point, the pointer snaps to whatever is under it, and a tooltip tells you what
that is: “Endpoint” on a vertex, “Midpoint” or “Third” on an edge, “Center” for a circle or a
regular polygon (but not a square), “On edge” or “On face”. If there is nothing under the pointer
and the [grid](view.md#what-the-view-shows) is visible, the tooltip says “On grid”. Points take
priority over edges, and edges over faces.

<!-- src: 908d4b9b2f92 -->
From the start point of a tool, the pointer also snaps to the red, green and blue axes. A dotted
line in the color of the axis appears, with a tooltip such as “On red axis”.

<!-- src: 9ce4732d5ad2 -->
**Tracked points.** Rest the pointer on a vertex, a midpoint or a center for half a second, without
clicking. The point is now **tracked**, and a purple ring appears around it. As you move away, the
pointer aligns with that point along the axes, and the tooltip says, for example, “From point, on
green axis”. This is handy for placing a corner directly above another one without touching it.
Skraft tracks the two most recent points, and a small purple dot marks the “Middle of tracked
points” between them. Points are no longer tracked once you press Esc, switch tools or complete an
operation.

<!-- src: ef853fb303bc -->
**Edges take priority over axes.** When you slide the pointer along an edge that starts at the start
point or at a tracked point, it stays “On edge” and does not jump to an axis that passes close by.
Where the axis of a tracked point crosses another edge, the pointer snaps to the crossing, which is
both on the edge and aligned with the point.

<!-- src: 63aff46f9c56 -->
**Locking a direction.** When Skraft suggests a line, hold Shift to lock it. The pointer then stays
on that line, even when you move over something else. You can also lock an axis with the arrow keys:
→ for red, ← for green and ↑ for blue. Press ↓ to unlock it.

<!-- src: 83fa723adab2 -->
While a line is locked, you can **align** the point with something away from the line: hover over a
vertex, a midpoint, a crossing, an edge or a guide. A marker appears on this target, a purple dashed
line connects it to the point, and the tooltip names both the line and the target: “On red axis,
aligned with endpoint”. You cannot align with an edge or a guide that is at an angle. Where a guide
crosses the locked line, the pointer snaps to the crossing.

<!-- src: 8a209589b5be -->
## No history, but nothing is set in stone

<!-- src: c5b364092a78 -->
Every operation is applied immediately. Unlike some CAD software, Skraft has no construction tree to
replay. What you can always edit is the part itself: its solids, their shape and their position.
“Undo” takes you back one step at a time.

<!-- src: c8b532a9de54 -->
## In short

<!-- src: 402c994eed48 -->
- Everything you draw is a **part**, with its own dimensions.
- Copies of a part are **instances**: they all change together.
- A part is made of **solids**: blanks add material, and machinings remove it. Double-click a part
  to open it and edit its solids.
- **Modules** group parts together, and you can copy them like parts.
- The pointer snaps to points and edges. It also aligns with **tracked points**, which are points
  you have hovered over for half a second.
