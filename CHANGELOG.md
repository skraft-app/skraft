# Changelog

What changes in Skraft from one release to the next, for its users. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow
[Semantic Versioning](https://semver.org/).

An entry is written when a version is tagged (`/sk-changelog` in Claude Code, from
`scripts/changelog.sh`). The release workflow publishes it as the text of the GitHub Release.

## [0.0.24] - 2026-12-31

### Added
- **Lay Out**, in the parts list: create a drawing sheet from the whole model, a group, or the parts you checked. The sheet comes with its views, dimensions, part marks, parts list and title. You can also get one sheet per part. Skraft remembers your last settings, and you can save them as presets.
- Drawings: **Part Marks** labels each part of a view with its number from the parts list, and **Parts List** places a table of these parts on the sheet.
- Drawings: **exploded views**. Move the parts of a view away from each other with a slider, along all three axes together or each one separately.
- Drawings: the holes, grooves, rabbets, pockets and notches of a part can be dimensioned automatically when you lay it out. Two new tools do it by hand: **Running Dimensions** measures several points from one origin, and **Note** describes a machining and stays up to date with the model.
- Drawings: a view can show the center lines of its holes, and can have a border.
- Materials: sheets and solid wood can show what is inside where they are cut. Choose particleboard, MDF, plywood, growth rings, or your own color or image.
- Parts list: a part **bent** from a sheet is now listed with the dimensions of the flat sheet to cut. Cutting diagrams and **Reorient** show it laid flat too, with its cutouts.
- Parts list: a part can have its own cutting allowances, added to those of its material. It can also be glued up from several layers, and the list then counts the pieces to cut.
- Parts list: in the options, **Numbering** lets you mark parts with letters or numbers, by group or in one continuous sequence. These options are saved in the document.
- **Shadows**: light the model from the sun, with the shadows it casts. This view option is off by default.
- **Round** and **Chamfer**: one click now selects all the edges that smoothly continue the one you click. Hold Shift to select only one edge (reported by mobilarte, #81).
- **Stretch**: you can now pull the end of a part from any point, such as a shoulder or a hole, and not only from its end face. Hold Shift to choose the point (suggested by mobilarte, #76).
- **Export as DXF** and **Export as SVG**: **Outline shape** lets you choose between the part before machining, with each machining that cuts into the edge on its own line, and the finished part, as for laser cutting.
- SketchUp import: parts keep the cutting allowances, layers and symmetric setting made in OpenCutList.
- User guide: a new page presents the preferences.

### Changed
- Drawings: you now adjust a view directly on the sheet instead of on a separate screen. Double-click it, or click **Orient**, then turn, zoom and pan as in the 3D view, with the gestures of your navigation style. You can type any scale (suggested by mobilarte, #77).
- Drawings: to choose what a view shows, you now combine two lists: the model's tree and the groups of the parts list.
- Drawings: projected views can only be made from a straight view, not from an isometric or turned one. The focal length setting is gone: perspective views look the same as in the 3D view.
- Files saved with this version may not open in older test versions. Older files still open.
- To make several copies, type the sign first: `x5`, `*5` or `/5`. `5x` no longer works for this, because it is an offset in the shape tools.
- When you edit a round, chamfer, taper, slicing, trimming or paneling, every tool now ends the same way: click outside the part or press Enter to confirm, or press Esc to cancel (reported by mobilarte, #56).
- SketchUp import: parts take the length, width and thickness that OpenCutList gives them.
- The ribbon is reorganized. Drawings have three tabs, **Export as DXF** and **Export as SVG** are in a new **Export** tab, and **Imprint** is in a new **Joints** group.
- The command palette also lists the commands that are not available right now, and tells you why.
- Cutting diagrams: hatching marks what a straight cut from above cannot make, such as slopes. A mark tells you when a drawing is incomplete. In the exported files, these areas have a layer of their own.
- **Stretch**: pause on a handle to change the axis. Passing over it is no longer enough.
- **Imprint**: when a part is let in flush with an edge, the depth clearance is no longer added to the length of the housing.
- In an open part, blanks are shown in neutral gray, so that a red or green material is no longer mistaken for a machining or an intersection.
- **Scope** is grayed out instead of hidden when a part is placed only once.
- **Show All** and **Select All** are now in the menus of the view bar and the ribbon.
- Tooltips appear immediately and take up less space.

### Fixed
- **Round** and **Chamfer** no longer pick edges where the faces already meet smoothly, which could not be rounded and hid the sharp edge next to them. Seen from above, they pick the nearest edge, not the one below it (reported by mobilarte, #80).
- Black lines no longer appear at a corner where three rounds meet (reported by mobilarte, #75).
- **Panel**: a panel between two chamfers that meet no longer fails.
- Drawings: a view no longer becomes empty when you group its parts into a module, ungroup them or move them to another module. Views that are already empty are not repaired.
- Drawings: parts with free-form surfaces are drawn correctly. Some faces were missing, and visible edges were dashed.
- Cutting diagrams and flat exports: rounds along a free-form curve are no longer missing from the outline.
- Drawings: text you were typing in the entity info is no longer lost when you click the sheet.
- Drawings: when you dimension a small hole, the tool no longer picks a point on its circle instead of its center.
- Part thumbnails are no longer black when a file opens on a drawing sheet.
- Making a part unique, or giving one of its instances another material, no longer loses its symmetric setting.
- The dashed edges of linked bodies no longer slide when you turn the view.

## [0.0.23] - 2026-12-26

### Added
- **Round**, **Chamfer** and **Taper** now have a **Scope** option when you use them on a closed part that is placed several times. By default, every instance changes, and the other instances are marked in the view. You can also choose to change only the one you clicked.

### Changed
- **Stretch**: in an open part, the tool now works on the bodies you select or click, as **Move** and **Rotate** do, and Esc lets you choose another body. It no longer stretches the whole part from inside. To do that, close the part first.
- In an open part, the hints of the tools that work on bodies now say “body” instead of “part or module”. Those of **Reorient** make it clear that it changes the open part.
- The English interface, user guide and changelog have been rewritten in simpler, more natural American English. Some labels and messages have changed (reported by mobilarte, #67).
- User guide: a few inaccurate statements have been corrected, about **Slice**, **Trim**, **Stretch**, fillets and resetting a field.
- Materials: you can paste a whole size, such as “2440 x 1220”, into a size field. Each dimension goes into its own field.

### Fixed
- Some files could no longer be opened after they were saved, after certain changes to sliced or paneled parts. This no longer happens. Files that were refused because the source part of a paneling or a slicing was empty open again.
- **Detach** and **Stretch** no longer fail on a panel when panels of the same shape have linked machinings.
- When several copies of a sliced or paneled part exist and you change the source part for only one of them, the result is now correct. The whole source part could take the place of a slab, a slab or panel you had moved kept its old shape, and a panel could get a hole drilled in another one.
- **Round** and **Make Unique** now work on a single slab or panel that shares its part with others, without losing the round.
- You can now remove a round, chamfer or taper from a body inside the source part of a paneling or a slicing, and move bodies into or out of a composition there.
- **Flip**, **Distribute**, **Slice** and **Trim**: while you select several items with Shift, the hint no longer says that releasing Shift copies the selection.
- Materials: when one dimension of a size is missing, the field is now marked as wrong. Previously, the changes to the material type were silently lost.

## [0.0.22] - 2026-12-24

### Added
- The user guide is now available in German. It opens from the help when the interface is in German.
- **Export as SVG**: when **Origin** is set to **Part**, the file marks the origin of the part with a small red triangle, which a Shaper Origin uses as its own origin. The preview shows it too.
- When you lock a line with Shift or an arrow key, you can now see what it is aligned with: a marker, a dashed line to the point, and the name of the point in the tooltip (reported by jorismulliez, #71).
- **Navigation** preferences: on a trackpad, you can reverse the direction of the zoom made with two fingers and Ctrl or Cmd, independently of the mouse wheel (suggested by EstOuest, #68).

### Changed
- A line locked with Shift or an arrow key now snaps to guides and axes, like a free line (reported by jorismulliez, #71).
- **Stretch**, **Taper**, **Rotate**, **Profile** and locked lines snap to every crossing of guides, axes, edges or faces.
- **Cuboid**: when you place the second corner on a crossing above the ground, the base stays flat, as it already did on a vertex.
- Cutting diagram: the part under the cursor is outlined instead of filled, so that you can still see its color.
- The mouse wheel with Ctrl or Cmd now follows the zoom direction of the navigation style. So does zooming by dragging in the preview of a component.
- Dates follow the format of the interface language: month/day/year in English.

### Fixed
- When you draw a short side, its length no longer covers the point you are aiming at (reported by jorismulliez, #72).
- Drawings: the preview was blank while you framed a perspective view (reported by mobilarte, #70).
- In a parallel view, the preview of a part moved or copied far from the model was cut off. So was the preview of a body that extended past the open part.
- Windows: the text cursor could be missing from fields after launch, until you switched to another app and back (reported by mobilarte, #69).
- User guide: links to a section of another page work again.

## [0.0.21] - 2026-12-23

### Added
- **Export as DXF** and **Export as SVG** (**Inspect** tab): click a flat face of a part to save the view from that side, for a CNC machine, CAM software or a laser cutter. The file contains the outline and the machinings, sorted by depth. A preview on the part shows what will be saved before you click.
- **Layers…**, for these files: choose what to export, the name of each layer (which can include the diameter and depth of the machining), the colors and the unit. You can also choose fills for SVG files, and depths in Z for DXF files. You can save these settings as presets for each format.
- Cutting diagram: you can also export the sheets as DXF or SVG, with one file per sheet and the parts in position. The export icon now opens a menu: PDF, DXF, SVG.
- Cutting diagram: parts are drawn with their true shape, including holes and grooves, on the screen, in print and in PDFs. In the settings, **Part shapes** lets you choose the face, the back face or only the rectangle.
- **Remove the Paneling**, **Remove the Slicing** and **Remove the Trimming**: right-click to undo one of these operations at any time, even long afterward. The source part comes back.
- **Remove the Round**, **Remove the Chamfer** and **Remove the Taper**: right-click a body to restore its previous shape.
- **Break the Links**: right-click a source part to unlink all the bodies that take its shape at once.
- The interface is now available in German. The user guide is still only in English and French.

### Changed
- In the navigator, bodies that follow another part now have their own icon and color: violet for bodies made by paneling or slicing, green for bodies shaped by another part. In an open part, a tag in the view shows which of the two they are.
- In the navigator, **Erase the Branch** replaces **Erase** for a body that contains others, because they are erased with it.
- If you open a paneling or its source part from a panel that was moved, it now appears where the other panels are. It used to be shifted by the same distance as the panel.
- Drawings: two fingers on a trackpad now pan the sheet instead of zooming. To zoom, pinch, or scroll with Cmd or Ctrl held (suggested by dugoups, #64).
- Drawings: the mouse wheel zooms the same way as in the 3D view and follows the navigation style.
- Command palette: clicking outside it closes it, without affecting the view behind (suggested by dugoups, #65).
- The window no longer freezes on the first launch while the 3D view is being prepared.
- If there is no usable graphics card, Skraft tells you at launch and offers the light quality.
- The news on the start page and the list of supporters are updated more often.

### Fixed
- Drawings: zooming in on a view could use up all the memory of the graphics card. It now takes much less. If the memory still runs out, Skraft switches to the light quality instead of crashing.
- If the graphics card stops responding, Skraft saves the modified documents and tells you what happened. In the browser, it offers to restart in light mode.
- Windows: icons had black squares on some Intel graphics cards (Iris Xe).
- The app could freeze at random while drawing the title bar.
- **Panel**: when you edit a paneling, pressing Esc no longer loses your changes.
- Drawings: when you frame a view, shifting the image right after zooming is no longer undone.
- Remote control: shapes drawn from exact points now use those points, instead of snapping to others nearby (reported by olliwa-ifi, #66).
- Exported files: characters that Windows does not allow in file names are replaced with a dash.

## [0.0.20] - 2026-12-22

### Added
- **Grid**: when the grid is visible, a point placed in empty space snaps to the nearest grid crossing (“On grid”). The grid spacing under the pointer is displayed at the bottom right of the view.
- **Tangent edges**: the edges between a round and the faces next to it are now softened, so that they no longer look like sharp edges. A setting of the document (**Preferences** › **Model**) makes them visible, softened or hidden.
- Drawings: tangent edges are drawn in thin gray lines. Each view has the same setting in its entity info.
- Drawings: a new view style, **Visible edges**, leaves out the hidden edges. The “Lines” style is now called **Visible and hidden edges**.
- Navigator: when you drag a row near the top or bottom of the list, the list scrolls. If you pause over a collapsed row, it expands (suggested by dugoups, #62).
- **Support Skraft**: a button in the title bar shows how to support the development of Skraft with a donation.
- The start page shows the latest news about Skraft, which it checks at most once a day. You can turn this off with **Show the news** in the preferences.

### Changed
- The grid fades out toward its edges and gradually gets finer as you zoom in, instead of jumping from one spacing to the next. In inches and feet, the spacing goes from fractions of an inch to feet.
- **Panel**: if the part or another panel does not leave enough room for the thickness of a panel, that panel is now refused instead of overlapping them. Its dot turns red and tells you why.
- The tool options bar is more compact. In a narrow window, the options that do not fit move to a “»” menu.
- The value that you are about to type is outlined before you start typing.
- Drawings: lines in PDFs have the same grays as on the screen.
- A drawing that contains a view in the **Visible edges** style does not open in older test versions. Older files still open.

### Fixed
- **Panel**: panels no longer stick out of the part past a small chamfer or overlap another panel behind a tight round. Outward panels no longer run into a wall facing them.
- Drawings: at the edge of the frame of a view, the outline is no longer cut to half its width, on the screen and in PDFs.

## [0.0.19] - 2026-12-21

### Added
- **Regular prism**: you can now draw it from one of its sides (**Base** › **Side**): click the two ends of the side, then the side of that line where you want the prism. You can also enter the length of a side (**Measure** › **Side**) (suggested by EstOuest, #60).
- **Profile**: hold Shift over a side to offset the whole outline. The fillets keep their centers. The outline is highlighted as soon as you hold Shift.
- **Taper**: you can define the slope by its inset (the default) or by its angle. If you use the inset, it stays the same when you stretch the part. The steepest possible taper is shown next to the field (“36.8° max”). You can also drag a grip at the far end of the face to set the slope, and it stops at that limit.
- Drawings: **Dimension** can measure from the outline of a cylinder, and **Diameter** works on a cylinder seen from the side (“Ø”). Dimensions also snap to the centers of circles and regular polygons, for example to measure the distance between the axes of two holes (reported by jorismulliez, #59).
- In 3D, tools can snap to the center of a regular prism.
- In an open part, a selection rectangle selects bodies. Drag from left to right to select the bodies that are entirely inside, or from right to left to select all those it touches.
- Web user guide: a search field finds the sections of the guide, and the words you searched for are highlighted on the page you open.
- Remote control: **Open the Control Console** opens a page in the browser where you can try each method by hand. An AI assistant connected to Skraft can read the user guide and learn how to model from the app itself. It can also rename parts, bodies and instances.

### Changed
- **Delete Guides** also deletes the guides of the modules and parts inside the open context. These guides are now drawn at full strength, as in SketchUp (reported by mobilarte, #57).
- Drawings: the dashes of hidden lines now depend on the line width (ISO 128), instead of getting longer as you zoom in. This applies on the screen and in PDFs.
- Drawings: the frame of a view is only visible when you hover over it (dashed) or select it (solid, with its scale), so it no longer hides the drawing. An empty view keeps a pale frame.
- **Taper**: the inset is displayed along the path of the grip, and its values have a sign: positive to narrow, negative to widen.
- Each drawing tool has a pencil cursor with its own icon.
- In an open part, the shape next to the cursor before the first click has the color of what it will do (add or remove).
- **Stretch** snaps back to the start within 15 px instead of 40.
- Tool options that do not apply in the current mode stay in place but are grayed out, and Tab skips them.
- Files saved with this version no longer open in older test versions. Older files still open.

### Fixed
- If the taper of the source tilts a panel made by **Panel**, the holes of that panel stay perpendicular to it. Its contents are now in the right place immediately, not only after the next change.
- In an open part, clicking no longer selects a body that is hidden while you edit a profile.
- A damaged file with absurd numbers is now refused immediately, instead of freezing the app for several seconds.

## [0.0.18] - 2026-12-19

### Added
- If you type a value right after using a tool, it changes what the tool has just done, as a single undo step. You can type another distance or angle for **Move** and **Rotate** (or a number of copies after a copy, to make an array), another size for a shape you have just drawn, another length for **Stretch**, another value for a change made with **Profile**, another offset for a **Measure** guide, another spacing for **Slice** and **Trim**, or another number or spacing for **Copy Along Line**, **Copy on Grid** and **Distribute**. This is no longer possible once you press Esc, undo, change tools or change the selection.
- **Regular prism**: draws a part with equal sides, such as a hexagon or an octagon. Click the center of its base, then a corner or the middle of a side, then set its height.
- Preferences › **Navigation**: press a mouse button over the picture of the mouse to select that button. Skraft shows what it received, either a button or a key that the driver sends instead. This helps you set up a mouse whose driver remaps its buttons.
- **Panel**: if you type a thickness before selecting a part, it is used for the next paneling, as with **Round**, **Chamfer** and **Taper**.
- The user guide shows the main actions as animated clips, with the keys displayed next to the pointer.

### Changed
- **Stretch** works on parts made by slicing, trimming or paneling. If these parts were placed away from their source, they are moved or copied with it. Some parts are detached before they are stretched, with a warning at the grip: a part that you select on its own among the parts from the same source, and a part that you pull along an axis set by the operation that made it (such as the thickness of a panel).
- **Rotate**: when you type an angle, the part rotates in the direction in which you moved the cursor. The angle displayed follows the cursor beyond a half turn (200°, not −160°).
- **Panel**: a face that cannot be told apart from another (for example a face cut in two by a groove) has a red dot that tells you why, and you cannot panel it. The face of a detached panel has a crossed-out hollow dot, and **Slice** marks detached slabs the same way.
- **Prism**: an L appears next to the cursor before the first point. When the cursor is over a grip, the side that follows the cursor is hidden. While you hold a grip, Shift no longer adds a guide.
- Esc closes the window in front (Preferences, About…), and the Preferences open on the last tab you viewed.
- Long tooltips wrap onto several lines.

### Fixed
- If the source of a paneled part had a taper or a round, changing it from one of its panels made all the panels empty. This no longer happens.
- Rounds and chamfers pasted into another document keep their edges.
- The cutting diagram shows its offcuts and cuts in the units of the document, including imperial units.
- The cutting diagram settings of a group in the parts list are no longer lost when a dimension of its first part changes by less than the displayed precision.
- **Profile** and **Prism**: when you zoom in on a corner, the grip of its fillet stays next to it.
- When Remote Control is on, the app keeps responding while its window is hidden or minimized.

## [0.0.17] - 2026-12-16

### Added
- You no longer lose unsaved work. Modified documents are saved automatically a few seconds after each change. After a crash, a forced quit or a closed page, Skraft offers to **Recover** them the next time it starts. It also shows the cause of the crash and lets you report it.
- Free orbit: the camera turns about its own axes and the view can tilt sideways. The next normal orbit levels it again. Use Option (macOS) or Ctrl with the middle button in the SketchUp navigation style, the right button in the Onshape style, or Option (Alt) with two fingers on a trackpad. The normal orbit no longer stops at the top and bottom: it continues upside down (suggested by mobilarte, #54).
- **Show Combined Result**: in an open part or composition, shows the bodies combined, as the solid they produce together. You can still select and edit each body.
- Preferences › **Rendering**: a **Light** quality for less powerful graphics cards. It uses much less graphics memory, but edges are not smoothed and textures are coarser.
- Web: if the app stops because of an error or the graphics card runs out of memory, the page tells you instead of freezing. You can copy the report, send an issue and reload the page (in **Light** quality if memory was the problem).
- **Profile**: when you move a corner, it snaps to the point where a guide crosses a side and to guide points, even if the guides are above the plane of the profile. The grip of a fillet also snaps where the fillet reaches the next corner and where it meets a guide (suggested by mobilarte, #45 and #53).
- **Profile**: when you move a corner or a side, it snaps to the other corners and sides of the profile, even if the rest of the part is hidden.

### Changed
- Curved surfaces are divided into facets the same way on every solid, and a finer mesh is used when you look at a part closely, so lines stay on the faces. Large models are drawn faster when you zoom in.
- When a command is grayed out, you can now see why: in its tooltip, next to it in menus and in the right-click menu. **Ungroup** is grayed out on a machining that contains another machining, which leaves material in place. Before, it failed when you clicked it.
- The solid tools and **Imprint** are grayed out in an open part. If one of them is active when you open a part, Skraft switches to Select.
- Around an open composition, the bodies of the levels above are drawn as pale ghosts instead of the shape of the part, and you can snap to them.
- View bar: **Hide Rest of Model**, **Hide Rest of Part** and **Show Combined Result** are in a group that only appears where they work.
- Ribbon and view bar menus: when you hover over a row, the note at the bottom tells you what the command does.
- **Reshape** menu: **Round**, **Chamfer** and **Taper** now come right after **Reorient** and **Stretch**, before **Slice**, **Trim** and **Panel**.
- The profile of an extrusion is displayed on the plane where you drew it, instead of on the bottom of the extrusion. It follows this plane when you stretch the thickness.
- The profile of a selected body is drawn in the selection blue.
- The gray box around an open part stays at the same distance from it at any zoom level, and its dashes are evenly spaced on the screen.
- Saving, including automatic saving, is much faster on large models.

### Fixed
- **Report the Error** opened an error page for most users. The issue is now short enough for GitHub, and the full report is in the clipboard, without your folder, account or document names. Skraft also tells you that you need a GitHub account.
- Web, Chrome in full screen on macOS: the buttons in the title bar work again.
- **Profile**, with the rest of the part hidden: moving a grip no longer draws the ends and sides of the extrusion.
- The axes no longer cover the highlighted lines of a tool that run along them.
- The list of levels that opens at the cursor with Select now closes when the view starts moving.

## [0.0.16] - 2026-12-14

### Added
- Parts list: you can check parts in a group, independently of the selection in the view. The **Cutting diagram** of the group then only includes the checked parts. Click one of them to edit them all in a single dialog, which shows **Several values** where they differ.
- Parts list: a search field only shows the parts whose name or material contains the words you type. The summary, the totals, the printout and the cutting diagrams follow the search.
- Parts list: you can choose how groups and parts are sorted in **Options** (**Sort** tab), and save your choices as presets. A part keeps its letter when the list is limited to a selection or a search. Clicking the column headers no longer sorts the list.
- **Hide Rest of Part** (Shift+W): around an open composition, it hides the shape of the part. Around an open profile, it hides all the bodies, so that you only see the outline (suggested by mobilarte, #43).
- **Measure**: after clicking a point, click again to place a guide point, or type a distance to place it that far in the direction of the cursor. All the tools snap to guide points. You can select, move and erase them like other guides.
- **Reorient** is in the ribbon of the parts list, so that you can correct the axes of a part without going back to modeling.
- **Profile** and **Prism**: the grip of a fillet snaps to the radius at which it meets the next fillet (suggested by mobilarte, #45).
- **Profile** and **Prism**: when there is not enough room for the radius you asked for, the grip of the fillet becomes a half-moon. Both radii are displayed, such as “300 · asked 400”, with a dashed arc for the one you asked for.

### Changed
- Files saved with this version no longer open in 0.0.15. Older files still open.
- **Stretch** keeps the arcs and fillets of a profile circular, so you can still edit the body with **Profile**. If the profile would be lost, a warning appears when you hover over the grip, and the stretch stops just before that length. The preview is drawn as a wireframe.
- The printed parts list and cutting diagrams are now designed for the workshop, with less ink, framed tables and layouts, and 5 mm margins. The parts list prints its letters without colors and no longer has a **Colors** option.
- Parts list: each group shows the icon of its material type, which also has its own column in the summary. The rows of the summary have the color band of their group, and clicking a row highlights that group. The summary can be shown or hidden with its own eye icon, and the dimensions of the groups are in bold. Groups without a material are called **Without material**, and those for bought items **Items to buy**.
- Parts list: the **Cutting diagram** button has a frame and an icon. The warning about a non-standard thickness is next to its + button.
- The icons of the material types have been redrawn as variations of a cube, and also appear in the lists of types.
- **Profile**: the outline you are editing is drawn in the selection blue, and a grip is filled with its own color when you hover over it.
- When a body is open, the standard views face its profile: **Top** looks straight at the outline.
- Around an open composition, **Hide Rest of Model** no longer hides the rest of the part.
- The machinings inside a composition are no longer drawn over it at the level above. Open the composition to see them.
- **Measure**: a **Line** guide that starts from a vertex now follows the cursor freely. Use the modifier key to make it parallel to the edges instead. The **None** option is gone: to measure without a guide, use **Auto** and press Esc (suggested by mobilarte, #13).
- Hints use the list separator of your system, like the measurements box (reported by mobilarte, #41).

### Fixed
- Windows: **Print** opens the print dialog with a preview, instead of printing immediately on the default printer (reported by mobilarte, #49).
- Parts made by **Panel**, **Slice** or **Trim** keep the axes you gave them with **Reorient** when the panel or its source changes.
- **Panel**: when the axes of a panel turn because of a new thickness or a stretch, the other bodies of the part stay in place. A panel that becomes empty keeps its position until it comes back.
- **Panel**: **Edit the Paneling** works on a panel that has itself been paneled, and changing its source no longer makes the parts jump.
- You can once again make a shared panel with a hole or a block thicker, and stretch the cabinet it belongs to.
- **Slice** with **Reuse Parts**: when you change a slicing, slabs with the same shape become instances of a single part again (reported by jorismulliez, #51).
- **Stretch**: you can choose the scope for a module that is placed twice. Stretching one copy with **This One** no longer stretches the panels and slabs of the others.
- **Profile** and **Prism**: when you move a corner over a face seen at an angle, it stays under the cursor (reported by mobilarte, #47).
- Cutting diagram: when no offcut is kept, the value is 0 instead of -0.

## [0.0.15] - 2026-12-12

### Added
- **Slice**: cuts parts into slabs with parallel planes. You can set a distance, a number of pieces or a list of spacings. The slabs follow the part when it changes. With **Reuse Parts**, which is on by default, slabs with the same shape are instances of a single part.
- **Trim**: cuts parts with a plane and keeps the side you choose. The result follows the part when it changes, as with Slice.
- **Panel**: covers the faces of a part with panels of a given thickness, with flat or miter joints between them. Panels also work on curved faces and rounds, and follow the part when it changes. The tool is offered among the quick tools after you create a part.
- To edit a part made by Slice, Trim or Panel, double-click it or use its right-click menu: the tool opens again. **Edit the source part** opens the part it was made from and hides the resulting parts in the meantime. If you make such a part unique with **This One**, it stays linked to its source.
- **Print** for drawings, the cutting diagram and the parts list, using the print dialog of the system. You can also save the cutting diagram and the parts list as PDF files.
- You can search for a command by its shortcut. Each workspace is now a command, so you can give it a shortcut, which is displayed in the menu for switching workspaces (suggested by mobilarte, #42).
- When a part is closed, hover over one of its bodies in the navigator to see that body in the view. It is see-through, with solid lines for visible edges and dashed lines for hidden ones.
- In an open part, the body you are drawing already has its final look: red for a machining, or the material of the part for a blank.
- **Prism**: if you drop a corner on the next one, they merge. Press Delete over the diamond of a bent side to make it straight.

### Changed
- **Draft** is now called **Taper**. Older files still open, but files saved with this version no longer open in 0.0.14. Shortcuts and pins you had set for Draft are kept.
- **Taper**: the fixed face and the direction of the taper are shown in magenta. If you deselect all the faces of a taper, it is removed (reported by mobilarte, #39).
- In the navigator, a bar on the left marks the path to the module or part you are in. Leaving a level no longer selects anything. Esc exits the open level, at any depth.
- Drawing navigator: clicking an item opens the levels that contain it. The + on the document row adds a presentation, and inactive presentations are dimmed.
- If the active tool is not visible in the ribbon, its tab or group label is highlighted.
- Messages stay on top of an open dialog.
- Fewer tools are pinned by default in the **Reshape** group, and **Reorient** comes before **Stretch**. The other tools are in the menu of the group.
- **Prism**: a corner that folds back on itself now has its own message, different from the one for sides that cross.

### Fixed
- When you set a shortcut with a modifier key, such as Shift+D or Cmd+D, Skraft no longer saves only the modifier.
- Drawings: lines drawn in the x-ray style no longer appear dashed in places along the edges they cover.

## [0.0.14] - 2026-12-09

### Added
- **Draft**: tilts the faces you select by an angle, starting from a fixed face whose outline does not change. A positive angle narrows the part and a negative angle widens it. An angle that is too steep is refused immediately, and Skraft tells you the steepest one you can use.
- Right-click an object in the view to open the same menu as in the navigator: **Hide** / **Show**, **Group**, **Ungroup**, **Erase**… On a touch screen, use a long press.
- Double-click a round, chamfer or draft node to open a menu, where you can edit the operation or the body under it.
- When **Show Hidden Items** is on, use **Erase** with Shift held to show a hidden part again.
- **Prism**: double-click the diamond of a side to give it the last bend you used in the model.
- Material dialog: an arrow below the texture shows the **Grain direction** on the parts.

### Changed
- Hidden parts displayed by **Show Hidden Items** are faded and see-through, so that you do not confuse them with visible parts.
- The group menus of the ribbon are divided into sections.
- Drawings: in **Rendered** and **Hybrid** views, dimensions only snap to the edges and points you can see.
- Drawings: when you zoom in on a sheet, the lines of a view stay thin and sharp on the screen. PDFs keep the line widths set for paper.
- Round, chamfer and draft: if a value cannot be used, its field turns red and its tooltip tells you why. You can no longer confirm the preview.
- When you open a round or chamfer node, its edges are no longer highlighted.
- The **Reorient** icon is easier to recognize.

### Fixed
- Drawings: small edges behind a face are no longer drawn as dots, which made dark smudges on detailed models.
- Round, chamfer and draft no longer refuse the curved faces and edges of large bodies.
- After you change the radius of a cylinder, you can still apply a draft to its side.
- If you confirm a round or chamfer that is refused, the selected edges are no longer lost.

## [0.0.13] - 2026-12-08

### Added
- **Flip**, in the **Manipulate** group: flips instances, parts or the bodies of the open part in place, about the center of their bounding box, in the direction you choose.
- Drawings: dimensions on perspective and oblique views follow the axes of the model and show true lengths. A 20 mm cube in an isometric view now measures 20, not 16.3 (reported by mobilarte, #35).
- Drawings: **Radius** works on rounds and turned edges seen from the side. A new **Chamfer** dimension describes a chamfer as “10 × 45°” (suggested by mobilarte, #34).
- Drawings: a linear dimension can go from a vertex to a straight edge, or between two parallel edges.
- Drawings: you can choose the position of the **Text** and **Arrows** of a linear dimension. If there is not enough room, they are placed outside (suggested by mobilarte, #36).
- Drawings: you can snap to the corners, midpoints and center of the paper, to those of its border, and to the midpoints of lines and boxes (suggested by jorismulliez, #23).
- **Prism**: click the corners as straight lines, then use the grips on the part to set the radius of each corner and the bend of each side. You can also type the values (40r gives a side a radius of 40). Fillets that are too large for their sides are reduced to fit, and you can round a corner next to a bent side.
- **Parts list**: mirrored instances have their own row, marked with a mirror icon, like flipped parts in OpenCutList. If you check **Symmetric** for a component, it keeps a single row.
- SketchUp import: instances that are hidden in SketchUp, or are on a hidden tag, are hidden after the import and are not in the **Parts list** (suggested by jorismulliez, #31).

### Changed
- **Group** (G) and **Ungroup** are now the only two commands for grouping: parts become a module, and bodies or sheet items become a composition. Shortcuts you had set for the previous commands are lost.
- Assemblies are now called **Modules**, and the **Assemble** tab is now **Compose**. Older files still open.
- Drawings: the **X** and **Y** of an item on a sheet set the position of the corner of its box, and the item rotates about the center of its box.
- Drawings: when several points are in the same place, the one nearest to you is selected, so dimensions in an isometric view no longer snap to a hidden corner.
- Drawing tools: an edge under the cursor now takes priority over the guide lines of a tracked point.
- The “×” of a field is always visible. In a number field, it restores the default value. A value you type in the options bar is kept when you click elsewhere.
- When you save an untitled model, Skraft suggests the name of its tab.
- Windows 10 or later is required. The installer refuses older systems.
- A new version of the SolidCore kernel can import more SketchUp and STEP solids, but importing STEP files is slower. Files saved with this version do not open correctly in 0.0.12 or earlier.

### Fixed
- The dimensions of a part on a drawing are no longer lost when you round or chamfer the part afterward.
- Editing a round or a chamfer inside another one no longer removes the outer one.
- SketchUp import: solids with a hidden face are no longer left out.
- On Linux, Skraft no longer crashes if the graphics driver does not support what it needs. The view tells you which driver to install.
- **Draw In** and **Eyedropper** work in the **Lathe** tool.
- In the entity info, fields with long labels no longer extend past their card (reported by mobilarte, #33).

## [0.0.12] - 2026-12-04

### Added
- **Cutting diagram**: when there is not enough stock for all the parts, the diagram places as many as it can. The summary lists the **Parts not placed** with the **Reason**: **Larger than every format** or **Stock used up**.
- **Cutting diagram**: as in OpenCutList, **Stage sorting** arranges the strips of each stage **By decreasing size** (the default) or **By decreasing density**.
- User Guide: a new **Connect an AI Assistant** page, with a link on the home page.

### Changed
- The **Cutting diagram** shows its sheets and bars as thumbnails. Next to them, the one you select is drawn large, with its parts listed below, and all of them use the same scale. The **Summary** comes first, with the stock used, the stock left and the other figures. Sheets and bars appear in the order of the computation: first the offcuts, then each format in the order of the settings, with the fullest first.
- The Remote Control icon is always in the title bar, and is gray while remote control is off. Click it to open its menu, where you can turn it on, copy the MCP configuration or read how to connect an AI assistant. Its settings are now in the **General** tab of the **Preferences**, and the **Debug** tab is gone.
- In the web version, computing a large cutting diagram no longer freezes the page.

### Fixed
- In forms and dialogs, Tab moves between fields in reading order, with **Cancel** before the main button. Lists and colors are outlined when you reach them. Tab no longer stops on the frame or the buttons of a field without showing it, and the active tool no longer intercepts it.
- On a tablet, you can once again scroll the **Parts list** up and down with a finger, and scroll the whole list sideways. All panels, dialogs and lists now follow your finger from the first touch. With a mouse, they only scroll with the wheel or the scroll bar.
- An AI assistant connected to Skraft now tells you to turn on remote control from its icon in the title bar, instead of from a menu that no longer exists.

## [0.0.11] - 2026-12-03

### Added
- You can connect an AI assistant, such as Claude Desktop, directly to Skraft. In the Remote Control menu of the title bar, **Copy the MCP Configuration** copies what the assistant needs. The assistant can now also manage materials and their textures, and it saves files in your project folder or in your Documents.
- Drop a PNG or JPEG image on the window to use it as the texture of a material. It is added to the material whose dialog is open or, if there is none, to the material shown in the entity info.
- User Guide: a new **Install Skraft** page, and a footer on every page with links to skraft.app and to the source code (suggested by sciunto, #26).

### Changed
- The cutting plan is now called the **Cutting diagram** and is drawn as in OpenCutList. Each part has the color of its letter, the dimensions run along the edges next to the origin, and saw cuts are drawn at the width of the kerf. Cuts are highlighted when you hover over them, and hovering over a part highlights its instance in the view. You can also highlight the origin and the first cuts.
- The **Cutting diagram** button in the **Parts list** shows the icon of the type of diagram.

### Fixed
- **First cuts** are now called **Horizontal** or **Vertical**, as they are drawn in the diagram, instead of the ambiguous “across the width”. If you choose a direction, the first cuts of a sheet always follow it (reported by mobilarte, #25).

## [0.0.10] - 2026-12-02

### Added
- **Cutting plan**: you can open a cutting plan for each group of sheets or profiles in the **Parts list**, as in OpenCutList. First choose the settings in a dialog (type of problem, cuts, stock, kerf, trim margin). The plan then slides over the list, with the stock used, the efficiency, the cuts, the offcuts kept and the cost. Identical sheets or bars are drawn once, with their number. You can also arrange parts freely on sheets with **Rectangle**, without guillotine cuts.
- The **Parts list** groups parts by material and standard size (sheet thickness, profile section, solid wood thickness). It shows the mass and cost of each group, and the total.
- Materials have standard dimensions (thicknesses, sheet sizes, sections, lengths), allowances, prices and densities. Skraft also reads them from SketchUp files made with OpenCutList. You can save the values of a material type as **Presets**.
- You can edit a material, a part or an assembly in its own dialog, and **OK** applies all your changes in one step. The dialog of a material contains its standard dimensions and prices. The dialog of a part contains a 3D view you can rotate, its material, finish, source, description and link. Open these dialogs from the entity info, the library, the card of the item, or the pencil in the **Parts list**.
- **Zoom Selection** (View menu and right-click menu of the navigator) fits the selection in the view, while **Zoom Extents** still fits everything (suggested by mobilarte, #22).
- A new pivot for orbiting, **The center of the selection, else the point aimed at** (suggested by mobilarte, #19).
- Drawings: a view can have a **Transparent background**, so that you can see what is under it on the sheet and in the PDF.
- Drawings: you can set the text height of dimensions in ISO sizes, with a default for the drawing and a value for each dimension.
- Dialogs that ask for settings before an action, such as **Export**, remember your last choices and let you save them as **Presets**.

### Changed
- Files saved with 0.0.9 still open. From now on, when the file format changes in a test version, older files are converted instead of becoming unreadable.
- When parts are selected in the 3D view, the **Parts list** only shows those parts, as in OpenCutList. Click a row to open the dialog of its part, or hover over it to highlight its parts in the view. A part marked as bought is now counted with the bought items.
- All tools use the arrow pointer with their icon next to it, so the point you are aiming at is no longer hidden. The crosshair is gone.
- When nothing is selected, the view orbits about the body, part or assembly you are editing, instead of the whole model (reported by mobilarte, #19).
- Drawings: the line of a linear dimension snaps to the dimensions next to it and to the grid. The first point stays visible while you choose the second. The radius of an arc is drawn as a leader line from its text, and the arrows of an angle follow the chord of its arc.
- All settings dialogs have the same look, with their fields arranged in columns.

## [0.0.9] - 2026-11-30

### Added
- **User Guide** (File menu): a guide to all the tools and commands, in French and English. It opens in the browser and is hosted with the web version.
- **Export** can save STL and 3MF files for 3D printing. In a 3MF file, each part is a separate object with its own color.
- **Prism**: drag from the last corner to draw an arc tangent to the last side, then release to place its end.
- **Prism** draws an infinite guide from the last corner toward the cursor, in the color of the axis it follows. It also snaps to the corners you have already placed.
- **Reorient**: in **Origin** and **Adapt** modes, hold Shift over a part or a face to keep it, then place the origin or choose an edge anywhere.
- **Rotate** marks the reference point you chose, and its new position as the part rotates (suggested by mobilarte, #5).

### Changed
- The **Box** tool is now called **Cuboid**. If you had set a shortcut for it or saved its options, you need to set them again once.
- Inference markers have a new look: a disk on points, a square on curves and an × where two of them cross, all with a white outline. The origin is a plain orange disk. The drawing workspace uses the same markers.
- In the preview of the drawing tools, the lines hidden behind faces are dashed, so that you can see where a shape goes into or behind a part.
- Windows such as the preferences always open in the center of the screen.
- On the start page, recent files that no longer exist are grayed out, with an × to remove them from the list (reported by mobilarte, #11).
- When you use copies of one part as tools in a boolean operation, they share a single body in the result. They change together until you make them unique.

### Fixed
- Dimensions on a part made of several bodies stay attached to its corners when you resize it. This does not apply to dimensions created before this version (reported by 21ch182, #15).
- In first-angle projection, top and bottom views are no longer rotated by 180° (reported by 21ch182, #14).
- When you start a guide on an axis, a face or an edge, its crossing at the starting point is now detected (reported by mobilarte, #12).

## [0.0.8] - 2026-11-28

### Added
- **Export** (File menu, ⌘E): save the whole model or the selection as an exact STEP file or as a SketchUp file (version 2017 or 2026). SketchUp files include the materials, textures and units, and curved faces are smoothed.
- **Capture**: frame the view and save it as a PNG or JPEG image, with the proportions, size and background you choose. The image is rendered at its full size, not copied from the screen.
- Tools find the points where the edges and faces of solids cross, and mark them with an ×. You can track these points like a vertex.
- The navigator lists assemblies before parts and groups before bodies. A button next to its search sorts each kind by name, in natural order (2 before 10). The parts list sorts names the same way.
- On a touch screen, you can scroll the lists in the panels with a finger. To drag a row, press and hold it, then move your finger.

### Changed
- Parts, free bodies, profiles, assemblies and groups each have their own icon, so they are easier to tell apart in the navigator.
- The update message is now a dialog, like the one for saving, and its release notes are formatted.
- Blank sheets are in A4 landscape format, and so is the template included with Skraft. A new sheet uses the same paper as the last one you created.
- In the preferences, modifier keys for gestures look like keys on a keyboard. The preferences icon is a gear.
- The view bar moves to the edge of the view when the cards in its column end above it.

### Fixed
- **Measure** can draw a guide parallel to the edges of a chamfer (reported by mobilarte, #10).
- The thumbnails of the library are updated when the color palette changes.
- When a file cannot be saved, such as the PDF of a drawing, the message no longer says that the materials could not be exported.
- In the web version on iPhone and iPad, STEP files are no longer grayed out in **Import**.
- If Chrome has turned off WebGPU for your graphics card, the web version tells you how to turn it back on.

## [0.0.7] - 2026-11-27

### Added
- **Stretch** works across arcs, rounds, holes and slanted faces. Whatever the cutting plane crosses is scaled along the axis, so a circle becomes an ellipse and a round hole becomes oval. The default cutting plane avoids holes, so a hole only becomes oval if you place the plane there yourself.
- The navigator shows the material and the finish of a part side by side. Another mark indicates faces painted with their own covering or finish, which are named in its tooltip.
- You can change the finish of a part from the library in the entity info, even if the part is not placed in the model.
- Double-click or hold Shift to give a fillet the last radius you typed, even on another part.
- Selecting in the navigator works like the lists of your system. Click to select a single row, ⌘-click (Ctrl-click on Windows and Linux) to add or remove a row, and Shift-click to select all the rows in between. The arrow keys move the selection (Shift extends it) and expand or collapse rows. In the 3D view, Shift still adds or removes items.

### Changed
- Colorations are now called **Finishes**, and schemes are called **Sequences**.
- When a tool refuses an action, the error message appears near where you are working instead of in the status bar. Warnings and errors disappear after 10 seconds, unless you have to make a choice.
- A tall box keeps the rectangle you drew as its profile, like a tall prism or cylinder.
- In the navigator, clicking the sign of a body switches it from − to + to ∩, in the same order as the options of the drawing tools.
- Files made with an earlier version lose the finishes of their parts and faces. If they contain a sequence, they no longer open.

### Fixed
- **Stretch** no longer refuses a cutting plane next to a concave arc, a round whose surface comes from a boolean operation, or certain edges that get longer along their curve.
- **Stretch** no longer cuts a board to half its size when you stretch it back across an arc that was already scaled. It also works across a chamfer.
- **Stretch** now refuses a handle between two cutting planes when there is nothing to move, instead of silently doing nothing.
- **Stretch** refuses to compress a part so much that its material would overlap, for example when a hole near one end would go past that end. Before, the result was a broken part.
- A value with too many nested parentheses is refused instead of closing the app.
- If the browser does not give WebGPU access to a graphics card (as on some Android phones), the web version clearly says so. It also stops the loading bar and the download of the kernel.

## [0.0.6] - 2026-11-26

### Added
- There are now three families of materials, each with its own tab in the **Materials** panel. **Materials** define what a part is made of (Generic, Solid Wood, Sheet, Profile). **Coverings** define what a face is covered with (Generic, Veneer, Edge Banding). **Colorations** add color to a part or a face on top of the others. A coloration is either a **Coat**, which covers or tints with a given intensity, or a **Scheme**, which applies several coats in order.
- You can mark a component as **Made**, **Bought** or **Existing** (**Source** in the entity info). A bought component, such as a drawer slide, has a single row in the parts list. An existing one, such as a wall or a fridge, has no row.
- SketchUp import: the paint of an instance becomes the material of its part, and the paint of a face becomes a coloration. If OpenCutList defines a family and a type for the material, they are used. STEP import reads which products are marked as bought and the names of their materials.
- Skraft has its own color dialog. It has a field for hex codes and favorite colors that are kept between sessions. You can copy and paste a color with a right-click, or with ⌘C / ⌘V while you hover over it.
- To rotate a texture by a quarter turn, click the ↻ button on its image. The image is displayed the way it appears on the parts.
- You can change the material of a part from the library in the entity info, even if the part is not placed in the model.
- If the window is too small for the app, a message is displayed instead. On a touch screen, it asks you to rotate the device.
- If the browser does not support WebGPU, the loading screen of the web version explains why Skraft cannot run.

### Changed
- A material now belongs to the part, not to one of its copies. Painting an assembly paints every part in it. Painting only one copy makes it a separate part (reported by mobilarte, #4).
- A material has either a color or a texture, not both. If you choose an image, the material gets the average color of the image, and you can only change this color after removing the image. Colorations only have a color.
- The **Shortcuts** tab of the preferences has a new design. It has a search field, and the commands are listed under their menu. Click a row to type a new shortcut, or ↺ to restore the default. A warning appears when a shortcut is used twice.
- The entity info first lists the properties of the part or assembly, then those of the selected instance. It no longer shows how many times a part or a material is used.
- The preferences and the other windows of the app adapt to the size of their content.
- In Safari on iPhone and iPad, the bars of the browser take the colors of the app, and less height is lost. In other browsers, no height is lost.
- Files made with an earlier version no longer open if they have painted faces, a drawing that contains a composition, or a view that only shows specific instances. When older files open, materials painted on instances and textures of colorations are lost.

## [0.0.5] - 2026-11-25

### Added
- The web version of Skraft works better on touch screens. On a phone, you can look at a model: the layout is compact, and you can scroll and pinch the parts list and the drawing board. On a tablet, you can model. Use one finger to orbit, and two fingers to pan and zoom. A long press works as a right-click or starts a selection rectangle. You type values on a keypad built into the app, and a button lets you go back one step in an operation.
- The start page shows recent files as cards with a picture of the model, which is saved in the file. It also has a large **New** button.
- On macOS, Quick Look shows a picture of `.skraft` files, and Skraft documents have their own icons.
- **Interface zoom**, in the **Interface** tab of the preferences. When you change it, the zoom level appears in the center of the window.
- You can add the web version to the home screen of a phone, with its own icon. It shows its version while it loads.

### Changed
- The Windows installer and the macOS disk image have their own design.
- The **Journal** has two lists to filter its events: what happened, and who did it.
- The interface zoom you had set before this version is not kept. Skraft starts again at 100%.

### Fixed
- With **Select**, a part no longer stays highlighted when the cursor leaves the 3D view.

## [0.0.4] - 2026-11-24

### Added
- **Imprint** now works by clicking, like **Subtract**: select the parts to cut into, then the parts that imprint them. You can select several at once. Copies of a part in the same position are included, so you can link a frame made of one rail placed four times in two clicks. A part can also be imprinted in its own copies.
- The solid tools and **Imprint** mark the role of each part you select with an A or B badge where you clicked. The part that will change is drawn as selected. The part that changes it is see-through, like the body it will become.
- The midpoint between two tracked points is displayed as a violet dot that you can snap to.

### Changed
- **Imprint** is much faster on dowels and on straight or filleted tenons: it takes milliseconds instead of seconds.
- **Imprint**: the two clearances are now called opening and depth, and there is no extra depth by default. The confirmation dialog includes a diagram.
- Linked bodies have dashed edges and a mark in the navigator. You cannot move, rotate, copy or round them, and a tooltip gives the name of their source. Double-click a linked body to select its source.
- **Move** and **Rotate** keep the selection when they are done, so you can move or rotate a part in several steps. Press Esc to clear the selection.
- Hovering only tints the faces. While you draw a selection rectangle, you can already see what will be selected, including with Shift held.
- **Check for updates** is no longer in the **File** menu. It is now a button in the About window.

### Fixed
- **Put Back** works on copies that fit into each other in a chain. For example, it closes a frame around a rail that was moved in its plane.
- When you stretch mirrored parts, taller parts or a single copy of a part, their mortises and grooves still follow their sources.
- The navigator shows for each copy whether it is imprinted in another part. Hiding a part removes it from the selection.
- Right after a copy, you can type x5 in the measurements box to set the number of copies.

## [0.0.3] - 2026-11-24

### Added
- **Imprint**: a part that goes into other parts cuts its whole shape into them, with a clearance all around and an extra depth. The machining follows the part when it moves or changes. If a part is moved away from its machining, it is flagged, and you can choose **Put Back** or **Separate**. Skraft also tells you when two parts overlap inside the same part.
- **Reorient**: change the axes of a part without moving it. You can swap length and width, swap front and back, align the axes with a face and an edge, or move the origin. The parts list measures length, width and thickness along these axes, and the grain of a texture follows the length.
- Drawing: a view can be in perspective. With **Frame View**, you can also frame a detail, by turning, zooming and shifting the view directly on the sheet.
- Drawing: a dialog lets you choose what a view shows, when you add it or later.
- When a new version is available, Skraft tells you in the title bar and can open the download page.
- When you open a file again, you find the view as you saved it: the 3D camera and the active sheet of the drawing.

### Changed
- Files made with an earlier version no longer open if they contain a perspective view in a drawing.
- New boxes and prisms have the right axes from the start: the length is along their longest side, and the thickness is between their largest faces.
- **Library**: a single card shows the components and the compositions, and lists the ones used in the current workspace.
- **Materials**: the card shows the materials as tiles or rows. You can edit a material in the entity info and purge unused materials. Choosing a material no longer changes the active tool.
- Drawing: on the board, the presentation of the active sheet is outlined.
- **Move** no longer has grips for rotating. Use **Rotate** to rotate a part.
- **Rotate**: when you aim at a point outside the plane, a dotted line connects it to the radius. Only the last tracked point stays visible.
- Opening a file with textures no longer freezes the window. Each material shows its color until its texture is loaded.

### Fixed
- **Make Unique** and **Explode** now work on parts and assemblies selected with the Parts scope (reported by mobilarte, #2).
- Rounds and chamfers: deselecting the last edge removes the round or chamfer. If you type a size before the edges are loaded, it is used (reported by mobilarte, #3).
- Drawing: a view is updated when the model, a material or a texture it shows changes. PDFs are only saved once the textures are loaded.
- In the desktop version, links in the app (About Skraft, updates) now open in the browser (reported by mobilarte, #1).
- When you zoom in very close, faces behind the camera no longer sweep across the view. Edges no longer get thinner where they meet a face, and the axes are always visible on top of the edges they follow.

## [0.0.2] - 2026-11-22

### Added
- **About Skraft**: a window with the version, the credits, the licenses and a link to the source code. Open it from the **File** menu, the command palette or the app menu on macOS.
- Drop a file on the window to open it (Skraft files, materials, templates) or import it (STEP, SketchUp).
- Browser version: a loading screen shows the progress, and the browser tab shows the name of the document.

### Changed
- **Parts list**: the column headers show the unit, and the columns get wider to fit the decimals.
- **Navigator**: the commands of the right-click menu are in a new order, and a row stays highlighted while its menu is open.
- Light themes: items you hover over no longer look selected.

### Fixed
- Deleting the only solid inside a round or chamfer no longer crashes the app. The empty round or chamfer stays and shows an error.
- **Show the unit** now applies to the dimensions of drawings.
- Browser version: importing a SketchUp file no longer crashes the app.
- Safari: the mouse wheel zooms instead of orbiting.
- Preferences: the example for the units shows 5 or 6 decimals when you choose them.

## [0.0.1] - 2026-11-22

This is the first test version of Skraft, a simple and intuitive 3D modeler based on real solids,
thanks to the SolidCore kernel. Everything you draw is a part with its own material. You can group
parts into assemblies, and all the copies of a part change together. Skraft runs on macOS (Apple
silicon and Intel), Windows and Linux.

The file format is not final yet. Files saved with this version may not open in a later test
version, so do not keep important work only in Skraft.
