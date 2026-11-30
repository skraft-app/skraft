<!-- src: 1c8f5ee4b543 -->
# Union, subtraction, imprint

<!-- src: 15cd0afd7f7d -->
These tools combine parts with one another. The **A** parts are the ones changed, the **B**
parts those that change them. The result erases nothing: what B brings becomes a solid of A,
found again by opening the part, which can still be moved or deleted.

<!-- src: 43f11a4a2be9 -->
## Subtract

<!-- src: 885f616069bb -->
“Subtract” takes a part away from another: a hole, a notch, a mortise. Here, a cylinder going
through a board.

<!-- src: 0d3f8ddb8024 -->
![A board and a cylinder going through it](../images/en/subtract-01-parts.png)

<!-- src: 680b0c814ecd -->
1. In the “Build” tab, “Reshape” group, choose “Subtract”.

<!-- src: ee6f0a074d24 -->
   ![“Subtract” in the ribbon's “Reshape” group](../images/en/subtract-02-tool.png)

<!-- src: 93e73469bfde -->
2. Click the A part to change: the board.
3. Hover the B part: it shows as the machining it will become.

<!-- src: 8ef4e77eb035 -->
   ![The cylinder, as B, shown as the machining it will become](../images/en/subtract-03-picking.png)

<!-- src: a6ec5008cb61 -->
4. Click it: the board is drilled.

<!-- src: 1b690cba02a1 -->
   ![The board drilled](../images/en/subtract-04-drilled.png)

<!-- src: 1266d935ed16 -->
The cylinder is no longer a part of the model: it has become a “Machining” of the board. To
keep the B parts, tick “Keep B” in the options; “Keep A” puts the result in a new part and
keeps the original.

<!-- src: 4b31354b37d2 -->
## Unite

<!-- src: c0648dd90960 -->
“Unite” makes one part of several. Here, two boards crossing in an L.

<!-- src: ba8f3d48d4c5 -->
![Two boards crossing](../images/en/union-01-boards.png)

<!-- src: e71d6ff8b3ae -->
1. In the “Reshape” group, choose “Unite”.

<!-- src: 3643a00a6c47 -->
   ![“Unite” in the ribbon's “Reshape” group](../images/en/union-02-tool.png)

<!-- src: 7c17bc7af211 -->
2. Click the A part, then the B part.

<!-- src: 3d15bf3184d6 -->
   ![One L-shaped part](../images/en/union-03-joined.png)

<!-- src: dfc9f65f0be3 -->
The part made is two blanks: they can still be moved one by one by opening it.

<!-- src: fbc8ae805699 -->
For several A or B parts, click them with Shift, then Enter. “Intersect” works the same way:
the A part keeps only what is also in the B parts.

<!-- src: 865457fe7fa0 -->
## Imprint

<!-- src: 3a32ca0377a2 -->
“Imprint” hollows out in a part the shape of another going through it, and keeps the link: if
the imprinting part moves or changes, the imprint follows. This is how to make a housing, a
groove or a mortise that stays right. Here, a shelf entering an upright by 10.

<!-- src: 6e53a6cbaf16 -->
1. In the “Assemble” tab, “Components” group, choose “Imprint”.

<!-- src: 15ce62d9399e -->
   ![“Imprint” in the ribbon's “Components” group](../images/en/imprint-01-tool.png)

<!-- src: 1a2887450a1d -->
2. Click the A part gone through: the upright.
3. Click the B part that imprints its shape: the shelf.
4. A window says what will be done, and lets you leave clearance around (“Opening clearance”)
   and at the bottom (“Depth clearance”). Click “Imprint”.

<!-- src: 5e85d062e395 -->
   ![The “Imprint” window](../images/en/imprint-02-dialog.png)

<!-- src: ab0b7ad573fc -->
The upright now has a housing, seen here with the shelf hidden:

<!-- src: 8af81cd44d59 -->
![The shelf's housing in the upright](../images/en/imprint-03-housing.png)

<!-- src: 76149fcfa004 -->
If the shelf is raised by 100, its housing rises with it:

<!-- src: 0bacb719838c -->
![The housing followed the shelf](../images/en/imprint-04-moved.png)

<!-- src: 6d87faf26b76 -->
The housing is a linked machining: it is not edited directly, it follows the shelf. To make it
independent, break its link with a right click.
