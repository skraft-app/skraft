<!-- src: bc46ffc68199 -->
# Grouping and ungrouping

<!-- src: ea387e500d39 -->
When you open a part, you see its bodies: its blanks and its machinings. The “Navigator” lists them
under the part. The rail shown here has two holes drilled in it, so it has one blank and two
machinings.

<!-- src: a9c88d263b9d -->
![The bodies of the rail in the “Navigator”](../images/en/bodies-01-navigator.png)

<!-- src: beeee0a5dc6c -->
You can group bodies into a **composition**. They then move together and are copied together. A
machining inside a composition only removes material from the blanks of that composition.

<!-- src: 50c92dc781cd -->
1. Inside the part you have opened, select the bodies to group. Here, drag a rectangle to the right
   around the two holes. It only selects what is entirely inside it, so it selects the holes but not
   the blank ([Select](select.md)).

<!-- src: a465d0ce02e6 -->
   ![The rectangle has selected the two holes, but not the blank](../images/en/bodies-07-window.png)

<!-- src: fa29bb0e01b0 -->
2. In the “Compose” tab, “Components” group, choose “Group” (shortcut G).

<!-- src: 82523e7b378d -->
   ![“Group” in the ribbon's “Components” group](../images/en/bodies-02-tool.png)

<!-- src: 1b449ab036b0 -->
The two holes are now a composition.

<!-- src: 533fb05c8be1 -->
![The composition in the “Navigator”](../images/en/bodies-03-grouped.png)

<!-- src: 977ec691447d -->
“Group” is the same command everywhere. Outside a part, it groups the selected parts into a
[module](modelling.md#grouping-the-parts-into-modules). On a sheet, it groups the elements into a
[composition](annotate.md#compositions). “Ungroup”, next to it, reverses “Group”: the bodies of the
selected composition go back to the part, and the parts of a module become separate again. You can
also right-click the selection in the view to use both commands ([A part's
menu](view.md#a-parts-menu)).

<!-- src: 9a6bd73f3c01 -->
To take a single body out of a composition, double-click the composition to open it. Then
right-click the body in the “Navigator” and choose “Move Out of Composition”. The body goes back to
the level of the part.

<!-- src: 29b98740359c -->
![One hole has been moved out of the composition](../images/en/bodies-04-moved-out.png)

<!-- src: 5773854c29a6 -->
You cannot ungroup a composition that is a machining and itself contains a machining, such as a
pocket milled around an island. The inner machining keeps some of the part's material in place. Once
ungrouped, it would remove material like the pocket does, and the shape would change. In this case,
“Ungroup” is grayed out and its tooltip tells you why.

<!-- src: ba0c47ee2863 -->
![“Ungroup” is grayed out for a pocket with an island](../images/en/bodies-06-ungroup-refused.png)

<!-- src: cb68888b1235 -->
A round, a chamfer or a taper also contains bodies: those it modifies. To remove it and keep those
bodies, right-click it and choose “Remove the Round” (or “Remove the Chamfer”, “Remove the Taper”).
To erase the body along with everything it contains, choose “Erase the Branch” in the “Navigator”.
This command is also available for a composition.

<!-- src: 67afc8caedac -->
## Seeing a body from the “Navigator”

<!-- src: f7514eef818e -->
When a part is closed, expand its row in the “Navigator” to list its bodies. Hover over a body to
see it through the part in the view. It is filled with a color that shows what it is: red for a
machining, the material of the part for a blank. Its edges are solid where they are visible, and
dashed where material hides them. For a composition, you see the resulting shape. For a “Profile”,
you only see its outline.

<!-- src: 8043c51757fb -->
![Hovering over a hole in the “Navigator” shows it through the rail](../images/en/bodies-05-hover.png)

<!-- src: 4e642cca463c -->
When the part is open, its bodies are already visible. Hover over a row to highlight its body in the
view.

<!-- src: ecb470ebcee0 -->
## Recognizing a body that follows

<!-- src: 898ed18ade6f -->
You cannot edit some bodies directly, because they follow something else. When the part is open,
their edges are dashed. In the “Navigator”, there is a padlock on the symbol at the end of their
row. Their color and icon tell you what they follow:

<!-- src: 5adb5acb4b9b -->
- **Purple is a generated body**. [Panel](paneling.md), [Slice](slice.md) or [Trim](trim.md) made it
  from a source part. Expand its row to see the source, on a purple background. When you change the
  source, all the parts made from it are updated. It has the icon of the tool, with a single piece
  filled in. Hover over the row to see how many parts come from the source.
- **Green is an imprint**. [Imprint](imprint.md) hollowed it out in the shape of another part of the
  model. To change it, edit that other part.

<!-- src: ce7b4652cbe9 -->
![A panel in the “Navigator”, with its source expanded](../images/en/paneling-07-navigator.png)

<!-- src: 007f1f4708b0 -->
In the view, each of these bodies has a tag of the same color, connected to it by a line:

<!-- src: 5e35979e1a6d -->
![An opened panel with its purple tag](../images/en/paneling-08-tag.png)

<!-- src: abbdc0c2e75a -->
- Hover over the tag to highlight the body and see what it follows.
- Click the tag to select the body. Hold Shift to add it to the selection or remove it.
- Right-click the tag to open its menu, which has “Break the Link” for an imprint and “Detach” for a
  generated body.

<!-- src: e7109f4f832d -->
The tags disappear as soon as you choose a tool other than “Select”.
