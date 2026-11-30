<!-- src: 3e87a150e6ab -->
# Stretching

<!-- src: 972994c9bf51 -->
“Stretch” lengthens or shortens a part along one of its axes, without deforming what should
keep its size: holes near the ends stay as far from the ends, a tenon keeps its length.

<!-- src: 26ba708ea9fe -->
Here, a rail 600 long with a hole near each end.

<!-- src: 0f12d989fbb4 -->
![The rail and its two holes](../images/en/stretch-01-rail.png)

<!-- src: 9064a04d2df5 -->
1. In the “Build” tab, “Reshape” group, choose “Stretch”.

<!-- src: 6ad85ca62eee -->
   ![“Stretch” in the ribbon's “Reshape” group](../images/en/stretch-02-tool.png)

<!-- src: cb8bd3882a3d -->
2. Click the part. A grip shows at the end of each of its axes, in the axis's colour, and a
   cutting plane crosses its middle: that is where the material lengthens.

<!-- src: 9a363465e470 -->
   ![The red grip of the right end, under the pointer, and the cutting plane](../images/en/stretch-03-grips.png)

<!-- src: 69b8c5df99ef -->
3. Click the red grip of the end to pull, here the right one: the length follows the red
   axis.
4. Type the new length: `800`, then Enter. With the “Measure” “Overall”, it is the whole
   length; with “Offset”, how much the part lengthens.

<!-- src: 3d0b8301ca28 -->
   ![The rail stretched to 800: each hole stayed 50 from its end](../images/en/stretch-04-stretched.png)

<!-- src: 0736b16cb81c -->
The cutting plane can be moved by dragging it, more added (the copy key held) or taken off:
each piece between two planes moves as much, and only the material crossing a plane
lengthens. “Centered”, in the options, moves both ends apart as much.
