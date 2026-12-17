//! The drawing's commands (docs/ui/drawing.md): whether they can run, their state in the
//! menus, running them on the shown document. The app's layer asks here before its own
//! (docs/ui/commands.md), knowing no workspace (docs/ui/interface.md#the-apps-code).

use skraft_i18n::t;

use super::sheet::{self, SheetTool};
use crate::docs::Doc;
use crate::window::toasts::Note;
use crate::workspaces::Stage;

/// What a drawing command run leaves to the app.
pub enum Ran {
    Done,
    /// The drawing as a PDF, saved or printed (`print`), at the next frame: the GPU draws the
    /// views' pictures.
    Pdf {
        print: bool,
    },
    /// A note to show (a template saved: none on the web).
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Told(Note),
}

/// Can `id` run now on `d`, if it is the drawing's (none: not its own)? `sheet_clip`: the app's
/// clipboard holds a piece of a sheet.
pub fn enabled(d: &Doc, id: &str, sheet_clip: bool) -> Option<bool> {
    let e = &d.editor;
    let on_sheet = d.workspace.stage == Stage::Sheet;
    // While a view is framed, nothing else changes the document or the sheet.
    if on_sheet && d.sheet.framer.is_some() && ["drawing.", "edit.", "tool."].iter().any(|p| id.starts_with(p)) {
        return Some(false);
    }
    let shown = || d.sheet.shown(e.document().drawing()).is_some();
    Some(match id {
        "drawing.frame_view" => sheet::selected_view(e, &d.sheet).is_some(),
        // On a sheet, the view picked (docs/ui/drawing.md).
        "edit.erase" if on_sheet => !sheet::selection(e, &d.sheet).is_empty(),
        id if SheetTool::of(id).is_some() => shown(),
        // On a sheet, what is picked there: the 3D selection is not what is seen.
        "edit.cut" | "edit.copy" if on_sheet => !sheet::selection(e, &d.sheet).is_empty(),
        "edit.paste" | "edit.paste_in_place" if on_sheet => shown() && sheet_clip,
        "edit.select_all" if on_sheet => shown(),
        "drawing.add_view" | "drawing.export_pdf" | "drawing.print" => shown(),
        "drawing.project_view" => sheet::can_project(e, &d.sheet),
        "drawing.group" => !sheet::selection(e, &d.sheet).is_empty(),
        "drawing.ungroup" | "drawing.make_unique" | "drawing.edit_composition" => !sheet::selected_occurrences(e, &d.sheet).is_empty(),
        id if sheet::style_of(id).is_some() => !sheet::selected_views(e, &d.sheet).is_empty(),
        _ => return None,
    })
}

/// The state of `id` in the menus on `d`, if it is the drawing's (none: not its own): a view
/// style's, every view picked drawn in it; a sheet's tool's, on.
pub fn checked(d: &Doc, id: &str) -> Option<bool> {
    match id {
        id if let Some(style) = sheet::style_of(id) => {
            let views = sheet::selected_views(&d.editor, &d.sheet);
            Some(!views.is_empty() && views.iter().all(|(_, v)| v.style == style))
        }
        // On the sheet, Select is the sheet's tool.
        "tool.select" if d.workspace.stage == Stage::Sheet => Some(d.sheet.tool == SheetTool::Select),
        "drawing.project_view" => Some(matches!(d.sheet.tool, SheetTool::Project { .. })),
        id if let Some(tool) = SheetTool::of(id) => Some(d.sheet.tool == tool),
        _ => None,
    }
}

/// Runs `id` on `doc` if it is the drawing's (none: not its own, the model's then); zoom
/// extents on a sheet frames the whole board.
pub fn run(doc: &mut Doc, id: &str) -> Option<Result<Ran, Note>> {
    let on_sheet = doc.workspace.stage == Stage::Sheet;
    let done = |r: Result<(), String>| Some(r.map(|_| Ran::Done).map_err(Note::info));
    match id {
        // On a sheet, Select (Space) is the sheet's tool (docs/ui/drawing.md#placing-views).
        "tool.select" if on_sheet => doc.sheet.set_tool(SheetTool::Select),
        "drawing.export_pdf" | "drawing.print" => {
            if doc.sheet.shown(doc.editor.document().drawing()).is_none() {
                return Some(Err(Note::info(t!("drawing.no_sheet"))));
            }
            return Some(Ok(Ran::Pdf { print: id == "drawing.print" }));
        }
        "drawing.save_template" => return Some(save_template(doc)),
        "drawing.new_sheet" => sheet::new_sheet(&mut doc.editor, &mut doc.sheet),
        "edit.select_all" if on_sheet => sheet::select_all(&doc.editor, &mut doc.sheet),
        "drawing.new_presentation" => sheet::new_presentation(&mut doc.editor, &mut doc.sheet),
        "drawing.add_view" => return done(sheet::add_view(&mut doc.editor, &mut doc.sheet)),
        "drawing.project_view" => return done(sheet::project_view(&doc.editor, &mut doc.sheet)),
        "drawing.frame_view" => return done(sheet::frame_view(&doc.editor, &mut doc.sheet)),
        "drawing.group" => return done(sheet::compose_selected(&mut doc.editor, &mut doc.sheet)),
        "drawing.ungroup" => return done(sheet::ungroup_selected(&mut doc.editor, &mut doc.sheet)),
        "drawing.make_unique" => return done(sheet::unique_selected(&mut doc.editor, &doc.sheet)),
        "drawing.edit_composition" => return done(sheet::edit_selected(&doc.editor, &mut doc.sheet)),
        "edit.erase" if on_sheet => return done(sheet::delete_selected(&mut doc.editor, &mut doc.sheet)),
        id if let Some(tool) = SheetTool::of(id) => doc.sheet.set_tool(tool),
        id if let Some(style) = sheet::style_of(id) => return done(sheet::set_style(&mut doc.editor, &doc.sheet, style)),
        "view.zoom_extents" if on_sheet => doc.sheet.refit(),
        _ => return None,
    }
    Some(Ok(Ran::Done))
}

/// The presentation shown saved as a template in the library (docs/ui/drawing.md#templates).
fn save_template(doc: &Doc) -> Result<Ran, Note> {
    let d = doc.editor.document();
    let Some(p) = doc.sheet.presentation(d.drawing()).filter(|p| !p.sheets.is_empty()) else {
        return Err(Note::info(t!("drawing.no_sheet")));
    };
    let name = p.name.clone();
    let bytes = d.template_file(p.id).map_err(|e| Note::error(t!("toast.template_failed"), e))?;
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = super::templates::install(&name, &bytes).map_err(|e| Note::error(t!("toast.template_failed"), e))?;
        Ok(Ran::Told(Note::success(t!("toast.template_saved", file = path.display().to_string()))))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (name, bytes);
        Err(Note::info(t!("toast.template_failed")))
    }
}
