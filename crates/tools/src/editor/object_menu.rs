//! An object's menu (docs/tools/interaction.md#object-menu): a right click on an object in the
//! view, with no tool under way, opens the menu the navigator's row of that object opens. It
//! names what the click would select — an occurrence of the active context, a part at any depth
//! under « Parts », a body of the open part — and changes nothing: its commands act on the
//! selection when the object is in it, else on the object alone. While it is open, the object
//! is drawn hovered; a click elsewhere, Esc or a command closes it.

use glam::DVec2;
use skraft_model::{EntityPath, Id};

use super::Editor;

/// What a menu acts on: a component's occurrence (from the root), or a body occurrence of the
/// part or composition the path names.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuTarget {
    ComponentOccurrence(EntityPath),
    BodyOccurrence(EntityPath, Id),
}

/// The menu open in the view.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectMenu {
    /// Where it was opened (pixels in the view): its top left corner.
    pub at: DVec2,
    pub target: MenuTarget,
}

impl Editor {
    /// The object's menu, while it is open.
    pub fn object_menu(&self) -> Option<&ObjectMenu> {
        self.object_menu.as_ref()
    }

    /// A right click at `px`: the menu of the object a click of Select would take there, with
    /// no tool under way and nothing at work. Opened?
    pub fn open_object_menu(&mut self, px: DVec2) -> bool {
        self.object_menu = None;
        if self.busy() || self.tool_under_way() {
            return false;
        }
        let cx = self.cx();
        let target = if self.pick_parts() && self.open_part.is_none() {
            cx.part_at(px).map(MenuTarget::ComponentOccurrence)
        } else if cx.machinings_shown() {
            let body = cx.pick_body(px);
            body.zip(self.open_part_path()).map(|(b, path)| MenuTarget::BodyOccurrence(path, b))
        } else {
            let id = cx.pick(px).and_then(|h| cx.selectable(&h.path));
            id.map(|id| MenuTarget::ComponentOccurrence(EntityPath::new(self.context.clone(), id)))
        };
        self.object_menu = target.map(|target| ObjectMenu { at: px, target });
        self.object_menu.is_some()
    }

    /// A right click at `px` on what stands for the body `body` of the level open (its tag): its
    /// menu, as [`Editor::open_object_menu`] opens it.
    pub fn open_body_menu(&mut self, px: DVec2, body: Id) {
        let free = !self.busy() && !self.tool_under_way();
        let path = self.open_part_path().filter(|_| free);
        self.object_menu = path.map(|path| ObjectMenu { at: px, target: MenuTarget::BodyOccurrence(path, body) });
    }

    /// Closes the menu.
    pub fn close_object_menu(&mut self) {
        self.object_menu = None;
    }

    /// Is `target` in the selection: its commands then act on the whole selection?
    pub fn menu_in_selection(&self, target: &MenuTarget) -> bool {
        match target {
            MenuTarget::ComponentOccurrence(path) => {
                (self.open_part.is_none() && self.context == path.occurrences && self.selection.contains(&path.entity))
                    || self.deep.contains(path)
            }
            MenuTarget::BodyOccurrence(path, body) => self.open_part_path().as_ref() == Some(path) && self.selection.contains(body),
        }
    }

    /// The occurrences a menu on `target` hides or shows: the selection's when it is in it
    /// (none while a part is open: its bodies are not hidden), else the target's.
    pub fn menu_occurrences(&self, target: &MenuTarget) -> Vec<EntityPath> {
        let MenuTarget::ComponentOccurrence(path) = target else { return Vec::new() };
        if !self.menu_in_selection(target) {
            return vec![path.clone()];
        }
        let here = self.selection.iter().map(|id| EntityPath::new(self.context.clone(), *id));
        let here = here.filter(|p| self.document().resolve(p).is_ok());
        here.chain(self.deep.iter().cloned()).collect()
    }

    /// How many things a menu on `target` acts on: « Grouper » is offered from two.
    pub fn menu_count(&self, target: &MenuTarget) -> usize {
        match (target, self.menu_in_selection(target)) {
            (_, false) => 1,
            (MenuTarget::ComponentOccurrence(_), true) => self.menu_occurrences(target).len(),
            (MenuTarget::BodyOccurrence(..), true) => self.selected_bodies().map_or(0, |(_, b)| b.len()),
        }
    }
}
