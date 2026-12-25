<!-- src: 8874b508f69a -->
# Unite

<!-- src: b689366e0cbf -->
“Unite” joins several parts into one, such as two boards that form an L, or a leg and its foot. Part
**A** is the part you keep, and part **B** is the part you add to it. Nothing is lost: B becomes a
blank of A. Open the part to find it again, and to move or delete it.

<!-- src: d79a81e510f3 -->
Where: “Build” tab, “Reshape” group. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 9fb1452f9dfa -->
In this example, two boards cross to form an L.

<!-- src: ba8f3d48d4c5 -->
![Two boards crossing](../images/en/union-01-boards.png)

<!-- src: b98d1c214a80 -->
1. Choose “Unite”.

<!-- src: 3643a00a6c47 -->
   ![“Unite” in the ribbon's “Reshape” group](../images/en/union-02-tool.png)

<!-- src: 0be40f37433b -->
2. Click part A, then part B. The two boards are now a single part.

<!-- src: 3d15bf3184d6 -->
   ![A single L-shaped part](../images/en/union-03-joined.png)

<!-- src: dfc9f65f0be3 -->
The new part is made of two blanks. Open the part to move them separately.

<!-- src: 169df4855f1a -->
You can only choose one part A. To choose several parts B, hold Shift and click each of them, then
press Enter. The steps bar, at the bottom of the view, tells you what to do next: “Choose the part A
to change”, then “Choose the tool parts B”.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 9cf81b81429f -->
You cannot type values in “Unite”. Everything is done by clicking.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 60948aeedbe1 -->
The options are in the tool's card, below the ribbon. Skraft remembers them for the next time you use
the tool.

<!-- src: a2f757acd918 -->
![The options of “Unite”, numbered as below](../images/en/union-04-options.png)

<!-- src: 147662d4ccc3 -->
1. **“Scope”: “All Instances”**: part A itself changes, along with all its instances.
2. **“Scope”: “This One”**: only the instance you click changes. It becomes a separate part.
3. **“Keep A”**: leaves part A as it is and creates a new part for the result.
4. **“Keep B”**: keeps the parts B after the operation.
5. **“Delete Unused”**: deletes any part B that has no instances left after the operation, even if
   you have named it.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: 5e4c2161a10e -->
| Step | Key | Effect |
|---|---|---|
| Parts B | Shift + click | Add or remove a part |
| Parts B | Enter | Confirm the parts chosen with Shift |
| Any | Tab | Switch to the other “Scope” |
| Any | Esc | Go back one step |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: d6ef5b849e26 -->
- “Confirm (Enter) to apply the operation”: you have chosen several parts B. Press Enter to unite
  them with A.
- The current selection is ignored. The tool always asks you to choose A, then B.
- The tool works on whole parts. It is not available inside a part you have opened, where you can
  only pick bodies.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: a6fbe4460e28 -->
- [Subtract](difference.md) and [Intersect](intersection.md): the other operations between parts.
- [How Skraft models](modelling.md): blanks, machinings and intersections.
