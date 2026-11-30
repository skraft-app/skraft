<!-- src: 68b87d83a209 -->
# Copying in line, in a grid, distributing

<!-- src: d793ded92622 -->
Three tools put down several copies at once, at regular intervals. They are in the “Build” tab,
“Manipulate” group. As with “Move”, the copies of a part are instances of the same part: they
change together.

<!-- src: e5fb313b0b2b -->
## Copying in line

<!-- src: 161cd672d507 -->
“Copy Along Line” lines copies up along a direction.

<!-- src: 407aebaadf8f -->
![“Copy Along Line” in the ribbon's “Manipulate” group](../images/en/copy-line-01-tool.png)

<!-- src: 1f9dda619797 -->
1. In the options, choose the “Measure”: what the distance typed measures. “Center to Center”
   gives the step between two copies; “Edge to Edge” goes from the original's start to the last
   copy's end.

<!-- src: 73d0c666a241 -->
   ![“Measure”: “Center to Center”](../images/en/copy-line-02-measure.png)

<!-- src: 6a85f3ddb810 -->
2. Click the part to copy.
3. Take the mouse the way you want (→ locks the red axis): the copy follows, its distance
   written.

<!-- src: c8620da2e402 -->
   ![The copy follows the mouse along the red axis](../images/en/copy-line-03-preview.png)

<!-- src: ee11c722f73d -->
   Type the distance: `100`, then Enter. A copy is put down.
4. Type the number of copies you want: `4x`, then Enter. There are now four, at the same step.
   `/4` would put four over the distance typed.

<!-- src: d6df3adebeee -->
   ![Five slats, a step of 100](../images/en/copy-line-04-slats.png)

<!-- src: 201fb66a8d29 -->
## Copying in a grid

<!-- src: 922b54a46a2a -->
“Copy on Grid” puts the copies in rows and columns, in a plane.

<!-- src: 1983bbc86740 -->
![“Copy on Grid” in the ribbon's “Manipulate” group](../images/en/copy-grid-01-tool.png)

<!-- src: e2da7affac28 -->
1. Click the part to copy.
2. Take the mouse along the diagonal where the grid will go: the diagonal copy follows, and the
   arrows show both ways.

<!-- src: f87523c8002e -->
   ![The diagonal copy follows the mouse](../images/en/copy-grid-02-preview.png)

<!-- src: 6ff25a7667fb -->
   Type the two steps, separated by a semicolon: `120;120`, then Enter.
3. Type the number of copies per side: `3x;2x`, then Enter. Three more along the first side,
   two along the second.

<!-- src: e18e6620165c -->
   ![Twelve tiles: four by three, a step of 120](../images/en/copy-grid-03-tiles.png)

<!-- src: 376d83392cd9 -->
## Distributing

<!-- src: a7655c25a42e -->
“Distribute” spaces copies evenly between two points: slats between two posts, shelves
between a bottom and a top.

<!-- src: 6c208cf27932 -->
![“Distribute” in the ribbon's “Manipulate” group](../images/en/distribute-01-tool.png)

<!-- src: e0ab40829078 -->
1. Click the part to distribute.
2. Click the first measure point: here a post's inner face.
3. Type the number of parts: `5x`.
4. Take the mouse to the other post's inner face: the five slats show between the two points,
   with the distance measured. Click to put them down.

<!-- src: e8af598238f5 -->
   ![The five slats previewed, 920 between the posts](../images/en/distribute-02-preview.png)

<!-- src: 33403824684d -->
![Five slats spread between two posts](../images/en/distribute-03-slats.png)

<!-- src: c70673bef9ad -->
With the default “Measure”, “Between Parts”, the gaps are equal between the parts and the two
points. Spacings can be typed too, `30;50`, or a number of gaps, `/5`.
