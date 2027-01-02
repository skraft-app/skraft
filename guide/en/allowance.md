<!-- src: 6998c4867e00 -->
# Adding an allowance to a part

<!-- src: c0ef42521c3c -->
You do not always cut a part to its finished dimensions. You may cut it slightly larger and trim it
to size later, or [glue it up from several pieces](glued-layers.md). Draw the finished part, then enter this
information in its dialog, on the “Cutting options” page. The model does not change: only the list
and the cutting diagram take it into account.

<!-- src: b781ba0b0f91 -->
![The cutting options of a 36 mm top: two layers, and 20 mm added to the length](../images/en/parts-21-cutting-options.png)

<!-- src: 395964a43715 -->
“Length allowance”, “Width allowance” and, for solid wood, “Thickness allowance” each have two
values that are added together:

<!-- src: a8f53737e29b -->
- **“Material”**: the allowance of all the parts made of this material. Click its pencil to open the
  [dialog of the material](materials.md#cutting-options) and change it.
- **“Part”**: what you add to this part only.

<!-- src: ff7c2a6ce736 -->
In the list, a blue icon in front of the cutting dimension means that the part has an allowance of
its own. Hover over the icon to see the details. A solid square in the center of the icon means that
the material adds an allowance too.

<!-- src: 61f79e30dd2d -->
Only the dimensions that you cut appear here. The thickness of a sheet and the cross section of a
bar have no allowance.
