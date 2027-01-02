<!-- src: fd40bc977126 -->
# New View

<!-- src: 9921f4c90775 -->
“New View” places a view on the sheet. The view shows the whole model, or only the parts you choose.

<!-- src: 1fb71f5dc63d -->
Where: “Sheet” tab, “View” group, in the “Drawing” workspace. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 98c881061080 -->
1. Choose “New View”. A dialog asks you what the view should show.

<!-- src: 77d37941c506 -->
   ![“New View” in the ribbon's “View” group](../images/en/drawing-tools-02-add-view.png)

<!-- src: 1e0568b945e1 -->
2. If you do not check anything, the view shows the whole model. Use [the two lists](#options) to keep
   only some of the parts. Whatever is selected in the 3D view is already checked.

<!-- src: 27cce4a2cbd1 -->
   ![Choosing what the new view shows](../images/en/drawing-03-picker.png)

<!-- src: 0cf997804b9d -->
3. Click “Place”. The frame of the view follows the pointer on the sheet. Skraft picks the largest
   standard scale that fits in half of the paper.

<!-- src: c3f376a78c4e -->
   ![The view follows the pointer](../images/en/drawing-04-place.png)

<!-- src: fe010ae6da9c -->
4. Click to place the view. It is a front view. You can change its direction in
   [its bar](view-settings.md), and its scale and name in the entity info.

<!-- src: 7e3b1d68599a -->
On the sheet, a view normally shows only its drawing. When you hover over it with the “Select” tool,
a dashed frame appears with the name of the view. When the view is selected, the frame is solid and
shows the name and scale. An empty view always has a pale dashed frame, so that you can find it.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: eb2c2ded8962 -->
The dialog has two lists, and the view shows the parts that both lists include:

<!-- src: 45f7c9870e0f -->
- “In the model”: the modules and parts, as in the navigator.
- “Part groups”: the groups of the parts list, by material and dimension. Expand a group to include
  only some of its parts.

<!-- src: 340f5fe0feab -->
For example, check the left cabinet in one list and the 18 mm plywood in the other to show the 18 mm
plywood parts of the left cabinet. A list where nothing is checked does not leave anything out. At
the end of a row, “5 of 11” counts the parts that the other list lets through.

<!-- src: 7f4a38795b7c -->
To show a module without its back panel, check the module, expand it, then uncheck the back panel.

<!-- src: 559d0e6385df -->
The sentence below the lists tells you what the view will show. If you check a module or a group,
the view follows the model: any part you add to it later appears in the view. If you check parts one
by one, the view only ever shows those parts.

<!-- src: a970831f8a94 -->
When you check a single module or a single part, “Along its own axes” shows it straight, while “As
placed” leaves it turned as it is in the model.

<!-- src: 716357785271 -->
To change what a view shows, click “Contents” in its entity info. The dialog opens again.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: 55b394d28752 -->
| Step | Key | Effect |
|---|---|---|
| Placing | Esc | Cancel the view |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: e8a1ea5f0668 -->
- A view shows the model as it is, and is updated when the model changes.
- You need a sheet first. Without one, the button is grayed out. “New Presentation” creates one.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 3daf235456d7 -->
- [Projected View](project-view.md): top and side views, aligned with this one.
- [Adjusting a view](view-settings.md): its direction, frame and scale.
- [The style of a view](view-style.md): edges, rendering or both.
- [Laying out](lay-out.md): a sheet with its views and dimensions, all at once.
