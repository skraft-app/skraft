<!-- src: 8874b508f69a -->
# Unite

<!-- src: b689366e0cbf -->
“Unite” makes one part of several: two boards joined in an L, a leg and its foot. The part **A**
is the one kept, the part **B** the one added to it. The result erases nothing: B becomes a blank
of A, found again by opening the part, and which can still be moved or deleted.

<!-- src: d79a81e510f3 -->
Where: the “Build” tab, “Reshape” group. No shortcut by default.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 9fb1452f9dfa -->
Here, two boards crossing in an L.

<!-- src: ba8f3d48d4c5 -->
![Two boards crossing](../images/en/union-01-boards.png)

<!-- src: b98d1c214a80 -->
1. Choose “Unite”.

<!-- src: 3643a00a6c47 -->
   ![“Unite” in the ribbon's “Reshape” group](../images/en/union-02-tool.png)

<!-- src: 0be40f37433b -->
2. Click the part A, then the part B: the two are now one.

<!-- src: 3d15bf3184d6 -->
   ![A single L-shaped part](../images/en/union-03-joined.png)

<!-- src: dfc9f65f0be3 -->
The part made is made of two blanks: you can still move them one by one by opening it.

<!-- src: 465dbf7c8fda -->
For several parts A, or several parts B, click them with Shift, then Enter. The steps bar, at the
bottom of the view, says where you are: “Choose the part A to change”, then “Choose the tool
parts B”.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 9cf81b81429f -->
“Unite” takes no typed value: everything is done with clicks.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 60948aeedbe1 -->
They show in the tool's card, under the ribbon, and are kept from one time to the next.

<!-- src: a2f757acd918 -->
![The options of “Unite”, numbered as below](../images/en/union-04-options.png)

<!-- src: 147662d4ccc3 -->
1. **“Scope”: “All Instances”**: the part A itself changes, and all its instances with it.
2. **“Scope”: “This One”**: only the instance clicked changes; it becomes a part of its own.
3. **“Keep A”**: keeps the part A as it is, and puts the result in a new part.
4. **“Keep B”**: keeps the parts B after the operation.
5. **“Delete Unused”**: deletes the parts B left with no instance after the operation, even
   named ones.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: 66b82b7eee6d -->
| Step | Key | Effect |
|---|---|---|
| Part A, parts B | Shift + click | Add or remove a part |
| Part A, parts B | Enter | Confirm the parts chosen with Shift |
| Any | Tab | Switch to the other “Scope” |
| Any | Escape | Go back one step |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: e341408346b1 -->
- “Confirm (Enter) to proceed to the selection of B”: several parts A are chosen; Enter goes on
  to the parts B.
- “Confirm (Enter) to apply the operation”: several parts B are chosen; Enter makes the union.
- The current selection does not count: the tool always has you choose A, then B.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: a6fbe4460e28 -->
- [Subtract](difference.md), [Intersect](intersection.md): the other operations between parts.
- [How Skraft models](modelling.md): blanks, machinings, intersections.
