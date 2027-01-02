//! The rows that change place as their part is turned from the list
//! (docs/ui/parts-list.md#orientation): the list, sorted by dimensions, is sorted again at once
//! (its order is the one to cut in), goes to the row turned and lights it a moment.

use skraft_model::cutlist::{Group, Row, RowKey};
use skraft_model::{Id, Operation};

use super::group_key;
use crate::commands::Action;

#[derive(Default)]
pub(super) struct Moved {
    asked: Option<Asked>,
    found: Option<Found>,
}

/// Parts being turned, from the list.
struct Asked {
    components: Vec<Id>,
    /// The history's revision before, and the places of the rows.
    revision: u64,
    places: Vec<Place>,
}

/// A row, its group and its place in it.
type Place = (RowKey, egui::Id, usize);

/// The rows that changed place, lit `since` (`egui`'s time).
pub(super) struct Found {
    pub rows: Vec<RowKey>,
    pub since: f64,
    /// The row to scroll to.
    pub reveal: Option<RowKey>,
}

impl Moved {
    /// The `actions` the list, showing `groups` at the history's `revision`, just asked for: the
    /// parts they turn.
    pub fn ask(&mut self, groups: &[Group], actions: &[Action], revision: u64) {
        let mut components = Vec::new();
        for a in actions {
            if let Action::Apply(op) = a {
                turned_by(op, &mut components);
            }
        }
        if !components.is_empty() {
            self.asked = Some(Asked { components, revision, places: places(groups) });
        }
    }

    /// The list shows `groups` at `revision`, an operation under way or not (`busy`): the rows
    /// asked for, once turned.
    pub fn look(&mut self, groups: &[Group], revision: u64, busy: bool, now: f64) {
        let Some(a) = &self.asked else { return };
        let turned = |r: &Row| a.components.contains(&r.component);
        // Its box may be known a little later than its axes.
        let known = rows(groups).filter(|r| turned(r)).all(|r| r.dims.is_some() && !r.pending);
        let done = revision != a.revision;
        if if done { !known } else { busy } {
            return;
        }
        let Some(a) = self.asked.take().filter(|_| done) else { return };
        let moved = places(groups).into_iter().filter(|p| a.components.contains(&p.0.component) && !a.places.contains(p));
        let rows: Vec<RowKey> = moved.map(|p| p.0).collect();
        if let Some(first) = rows.first().copied() {
            self.found = Some(Found { rows, since: now, reveal: Some(first) });
        }
    }

    /// The rows to light.
    pub fn found(&self) -> Option<&Found> {
        self.found.as_ref()
    }

    /// The list was drawn at `now`: scrolled once, its rows lit for `time` seconds.
    pub fn drawn(&mut self, now: f64, time: f64) {
        if let Some(f) = &mut self.found {
            f.reveal = None;
            if now - f.since >= time {
                self.found = None;
            }
        }
    }
}

fn rows(groups: &[Group]) -> impl Iterator<Item = &Row> {
    groups.iter().flat_map(|g| &g.rows)
}

/// The parts `op` gives other axes.
fn turned_by(op: &Operation, out: &mut Vec<Id>) {
    match op {
        Operation::ChangeAxes { component, .. } => out.push(*component),
        Operation::Batch(ops) => ops.iter().for_each(|op| turned_by(op, out)),
        _ => {}
    }
}

fn places(groups: &[Group]) -> Vec<Place> {
    groups.iter().flat_map(|g| g.rows.iter().enumerate().map(|(k, r)| (r.key(), group_key(g), k))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use skraft_model::cutlist::{PartsOptions, rows as rows_of, whole};
    use skraft_model::{Document, History, Primitive};

    /// Boards of these sizes.
    fn boards(sizes: &[[f64; 3]]) -> History {
        let mut h = History::new(Document::new());
        for size in sizes {
            let primitive = Primitive::Box { origin: glam::DVec3::ZERO, size: (*size).into() };
            let context = h.document().root();
            h.apply(Operation::AddPrimitive { context, primitive, placement: Default::default(), material: None }).unwrap();
        }
        h
    }

    fn list(h: &History) -> Vec<Group> {
        let doc = h.document();
        whole(doc, rows_of(doc, |s| s.bounds().ok()), &PartsOptions::default())
    }

    /// The first row of the list turned, as a click on its arrow.
    fn turn(h: &mut History, m: &mut Moved) -> RowKey {
        let shown = list(h);
        let r = &shown[0].rows[0];
        let op = super::super::turned(r.component, &r.turns[0]);
        m.ask(&shown, &[Action::apply(op.clone())], h.revision());
        h.apply(op).unwrap();
        r.key()
    }

    #[test]
    fn a_row_turned_that_changes_place_is_gone_to_and_lit_a_moment() {
        let mut h = boards(&[[600.0, 300.0, 18.0], [500.0, 200.0, 18.0]]);
        let mut m = Moved::default();
        let key = turn(&mut h, &mut m);
        m.look(&list(&h), h.revision(), false, 5.0);
        let f = m.found().unwrap();
        assert!(f.rows == [key] && f.reveal == Some(key), "the other row, moved by it, is not lit");
        m.drawn(5.0, 1.5);
        assert!(m.found().unwrap().reveal.is_none(), "scrolled once");
        m.drawn(6.5, 1.5);
        assert!(m.found().is_none());
    }

    #[test]
    fn a_row_turned_in_place_is_not_lit() {
        let mut h = boards(&[[600.0, 300.0, 18.0], [200.0, 100.0, 18.0]]);
        let mut m = Moved::default();
        turn(&mut h, &mut m);
        m.look(&list(&h), h.revision(), false, 0.0);
        assert!(m.found().is_none() && m.asked.is_none());
    }

    #[test]
    fn a_turn_under_way_is_waited_for_a_refused_one_forgotten() {
        let h = boards(&[[600.0, 300.0, 18.0], [500.0, 200.0, 18.0]]);
        let (shown, mut m) = (list(&h), Moved::default());
        let r = &shown[0].rows[0];
        m.ask(&shown, &[Action::apply(super::super::turned(r.component, &r.turns[0]))], h.revision());
        m.look(&shown, h.revision(), true, 0.0);
        assert!(m.asked.is_some());
        m.look(&shown, h.revision(), false, 0.0);
        assert!(m.asked.is_none() && m.found().is_none());
    }

    /// The arrow of the first row clicked in the list drawn, longer than its view: the row goes to
    /// the end, where the list follows it.
    #[test]
    fn the_list_goes_to_a_row_gone_out_of_sight() {
        use crate::kit::handles;
        let mut e = skraft_tools::Editor::new(Document::new(), Box::new(skraft_kernel::Inline::default()));
        let context = e.document().root();
        for k in 0..40 {
            let size = glam::DVec3::new(900.0 - 10.0 * f64::from(k), 200.0, 18.0);
            let primitive = Primitive::Box { origin: glam::DVec3::ZERO, size };
            e.apply(Operation::AddPrimitive { context, primitive, placement: Default::default(), material: None }).unwrap();
        }
        e.select(vec![]);
        let first = list(e.history())[0].rows[0].component;
        let ctx = egui::Context::default();
        crate::kit::style::install_fonts(&ctx);
        handles::set_enabled(true);
        let view = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 500.0));
        let mut state = super::super::PartsListState::default();
        let mut time = 0.0;
        let mut frame = |e: &mut skraft_tools::Editor, events: Vec<egui::Event>| {
            time += 0.05;
            let mut actions = Vec::new();
            handles::frame_start();
            let input = egui::RawInput { screen_rect: Some(view), time: Some(time), events, ..Default::default() };
            ctx.run_ui(input, |ui| super::super::list(ui, e, &mut state, false, &mut actions)).textures_delta.clear();
            for a in actions {
                if let Action::Apply(op) = a {
                    e.apply(*op).unwrap();
                }
            }
            state.moved.found().is_some()
        };
        let row = |what: &str| {
            handles::frame_start();
            handles::find(&format!("parts_list_row{what}:{}", first.0)).map(|h| h.rect)
        };
        for _ in 0..4 {
            frame(&mut e, vec![]);
        }
        let pos = row("_axes").unwrap().center();
        let button =
            |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        frame(&mut e, vec![egui::Event::PointerMoved(pos)]);
        frame(&mut e, vec![button(true)]);
        frame(&mut e, vec![button(false)]);
        assert_eq!(list(e.history())[0].rows[39].component, first, "turned, the last one");
        assert!(frame(&mut e, vec![]), "lit");
        for _ in 0..15 {
            frame(&mut e, vec![]);
        }
        let shown = row("").expect("drawn");
        handles::set_enabled(false);
        assert!(view.contains_rect(shown), "{shown:?}");
    }
}
