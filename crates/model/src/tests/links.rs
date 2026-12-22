//! Links (docs/decisions/0055-linked-bodies-through-imprints.md): a part imprints its final solid
//! in another, as a linked body that follows it.

use glam::{DAffine3, DVec3};
use skraft_kernel::Clearance;

use crate::*;

const LEG_VOLUME: f64 = 40.0 * 40.0 * 100.0;
const IMPRINT_VOLUME: f64 = 1000.0;

fn at(x: f64, y: f64, z: f64) -> DVec3 {
    DVec3::new(x, y, z)
}

fn moved(v: DVec3) -> DAffine3 {
    DAffine3::from_translation(v)
}

fn cuboid(origin: DVec3, size: DVec3) -> Primitive {
    Primitive::Box { origin, size }
}

fn add_part(h: &mut History, size: DVec3, placement: DAffine3) -> Id {
    let root = h.document().root();
    h.apply(Operation::AddPrimitive { context: root, primitive: cuboid(DVec3::ZERO, size), placement, material: None }).unwrap().created[0]
}

fn part_of(h: &History, occurrence: Id) -> Id {
    h.document().resolve(&EntityPath::root(occurrence)).unwrap().component
}

fn add_body(h: &mut History, target: Id, origin: DVec3, size: DVec3, sign: Sign) -> (Id, Outcome) {
    let target = EntityPath::root(target);
    let o = h
        .apply(Operation::AddBody { target, primitive: cuboid(origin, size), placement: DAffine3::IDENTITY, sign, scope: Scope::All })
        .unwrap();
    (o.body_occurrences[0], o)
}

fn volume(h: &History, part: Id) -> f64 {
    h.document().part(part).unwrap().shape().volume().unwrap()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3
}

fn refused(r: Result<Outcome>, why: Refusal) {
    match r {
        Err(Error::Invalid(w)) => assert_eq!(w, why),
        other => panic!("expected {why:?}, got {other:?}"),
    }
}

/// A rail 100 × 20 × 20 whose tenon, 10 × 10 × 10, runs past its end into a leg 40 × 40 × 100:
/// `(rail, leg)`, occurrences.
pub(super) fn rail_and_leg(h: &mut History) -> (Id, Id) {
    let rail = add_part(h, at(100.0, 20.0, 20.0), DAffine3::IDENTITY);
    let leg = add_part(h, at(40.0, 40.0, 100.0), moved(at(100.0, -10.0, -40.0)));
    add_body(h, rail, at(100.0, 5.0, 5.0), DVec3::splat(10.0), Sign::Positive);
    (rail, leg)
}

fn pair(source: Id, receiver: Id) -> ImprintPair {
    ImprintPair { source: vec![source], receiver: vec![receiver] }
}

/// `source` imprinted in `receiver`, from the model, no clearance: the linked body.
pub(super) fn link(h: &mut History, source: Id, receiver: Id) -> Id {
    let context = h.document().root();
    h.apply(Operation::Imprint { context, pairs: vec![pair(source, receiver)], around: 0.0, deep: 0.0 }).unwrap();
    root_links(h).last().unwrap().body
}

fn root_links(h: &History) -> Vec<Link> {
    h.document().root_module().links().to_vec()
}

fn states(h: &History) -> Vec<LinkState> {
    let root = h.document().root();
    root_links(h).iter().map(|l| h.document().link_state(root, l)).collect()
}

// ---- a link makes a linked body ------------------------------------------------------------

#[test]
fn a_link_cuts_the_source_in_the_receiver() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    let (rail_part, leg_part) = (part_of(&h, rail), part_of(&h, leg));
    let rail_volume = volume(&h, rail_part);

    let body = link(&mut h, rail, leg);
    assert!(close(volume(&h, leg_part), LEG_VOLUME - IMPRINT_VOLUME));
    assert!(close(volume(&h, rail_part), rail_volume), "the source is left as it is");
    assert_eq!(h.document().part(rail_part).unwrap().children.len(), 2, "nothing added to it");

    let q = h.document().part(leg_part).unwrap();
    let b = q.child(body).unwrap();
    assert_eq!((b.sign, q.body_of(b).source), (Sign::Negative, BodySource::Linked));
    let links = root_links(&h);
    assert_eq!(links.len(), 1);
    assert_eq!((links[0].body, links[0].seat), (body, b.placement));
    assert_eq!(states(&h), vec![LinkState::Seated]);

    // One step of undo takes the body and its link.
    assert!(h.undo());
    assert!(root_links(&h).is_empty());
    assert!(close(volume(&h, leg_part), LEG_VOLUME));
    assert!(h.redo());
    assert_eq!(states(&h), vec![LinkState::Seated]);
}

#[test]
fn two_links_share_a_body_through_a_mirrored_receiver() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    let (rail_part, leg_part) = (part_of(&h, rail), part_of(&h, leg));

    // The other leg, mirrored; the other rail seen through that mirror, turned a half about its
    // tenon's axis: its pose differs, its shape lies in the same place.
    let root = h.document().root();
    let mirror = DAffine3::from_scale(at(-1.0, 1.0, 1.0));
    let leg_t = h.document().resolve(&EntityPath::root(leg)).unwrap().transform;
    let place = |h: &mut History, component, transform| {
        h.apply(Operation::PlaceOccurrence { context: root, component, transform }).unwrap().created[0]
    };
    let leg2 = place(&mut h, leg_part, mirror * leg_t);
    let centre = at(105.0, 10.0, 10.0);
    let half = moved(centre) * DAffine3::from_rotation_x(std::f64::consts::PI) * moved(-centre);
    let rail2 = place(&mut h, rail_part, mirror * half);

    h.apply(Operation::Imprint { context: root, pairs: vec![pair(rail, leg), pair(rail2, leg2)], around: 0.0, deep: 0.0 }).unwrap();
    let links = root_links(&h);
    assert_eq!(links.len(), 2);
    assert_ne!(links[0].seat, links[1].seat, "each link keeps its own pose");
    assert_eq!(links[0].body, links[1].body);
    assert_eq!(states(&h), vec![LinkState::Seated, LinkState::Seated]);
    let q = h.document().part(leg_part).unwrap();
    assert_eq!(q.negatives().count(), 1);
    assert!(close(volume(&h, leg_part), LEG_VOLUME - IMPRINT_VOLUME));
}

#[test]
fn a_link_is_refused_without_a_path_or_a_clearance() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    let context = h.document().root();
    let op = |pairs, around| Operation::Imprint { context, pairs, around, deep: 0.0 };
    refused(h.apply(op(vec![ImprintPair { source: vec![], receiver: vec![leg] }], 0.0)), Refusal::BadLink);
    refused(h.apply(op(vec![pair(rail, leg)], f64::NAN)), Refusal::BadClearance);
    refused(h.apply(op(Vec::new(), 0.0)), Refusal::NothingToImprint);
}

#[test]
fn a_link_is_seated_off_or_broken() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    link(&mut h, rail, leg);
    let root = h.document().root();
    let shift = |id, v| Operation::Transform { context: root, entities: vec![id], transform: moved(v) };

    // The receiver moved: off, seated again once the source lands there.
    h.apply(shift(leg, DVec3::X)).unwrap();
    assert_eq!(states(&h), vec![LinkState::Off]);
    h.apply(shift(rail, DVec3::X)).unwrap();
    assert_eq!(states(&h), vec![LinkState::Seated], "both moved alike");

    // Its source gone: broken, and its body told frozen.
    let source_gone = |h: &mut History, op| {
        h.apply(op).unwrap();
        assert_eq!(states(h), vec![LinkState::Broken]);
        assert_eq!(h.document().link_status().broken.len(), 1);
        assert!(h.undo());
    };
    source_gone(&mut h, Operation::Delete { context: root, entities: vec![rail] });

    // Its body or its receiver gone: nothing left to show, the link goes.
    let body = root_links(&h)[0].body;
    let receiver_gone = |h: &mut History, op| {
        h.apply(op).unwrap();
        assert!(root_links(h).is_empty());
        assert!(h.undo());
    };
    receiver_gone(&mut h, Operation::DeleteBodies { target: EntityPath::root(leg), occurrences: vec![body], scope: Scope::All });
    receiver_gone(&mut h, Operation::Delete { context: root, entities: vec![leg] });
    assert_eq!(states(&h), vec![LinkState::Seated]);
}

// ---- the file, copies ----------------------------------------------------------------------

#[test]
fn links_are_saved() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    let body = link(&mut h, rail, leg);
    let read = Document::from_file(&h.document().to_file().unwrap()).unwrap();
    assert_eq!(read.root_module().links(), h.document().root_module().links());
    assert_eq!(read.link_state(read.root(), &read.root_module().links()[0]), LinkState::Seated);
    let q = read.part(part_of(&h, leg)).unwrap();
    assert_eq!(q.body_of(q.child(body).unwrap()).source, BodySource::Linked);
    assert!(close(q.shape().volume().unwrap(), LEG_VOLUME - IMPRINT_VOLUME));
}

#[test]
fn a_file_with_a_malformed_link_is_refused() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    let body = link(&mut h, rail, leg);
    let root = h.document().root();

    // A linked body is a machining: any other sign is a bad file.
    let mut doc = h.document().clone();
    let q = doc.part_mut(part_of(&h, leg)).unwrap();
    q.children.iter_mut().find(|b| b.id == body).unwrap().sign = Sign::Positive;
    assert!(matches!(Document::from_file(&doc.to_file().unwrap()), Err(Error::File(FileError::BadBodyId(i))) if i == body));

    let mut doc = h.document().clone();
    doc.module_mut(root).unwrap().links_mut()[0].seat = DAffine3::from_scale(DVec3::splat(2.0));
    let id = doc.root_module().links()[0].id;
    assert!(matches!(Document::from_file(&doc.to_file().unwrap()), Err(Error::File(FileError::BadLink(i))) if i == id));

    let mut doc = h.document().clone();
    doc.module_mut(root).unwrap().links_mut()[0].source.clear();
    assert!(matches!(Document::from_file(&doc.to_file().unwrap()), Err(Error::File(FileError::BadLink(_)))));

    // A path leading nowhere is a broken link, not a bad file.
    let mut doc = h.document().clone();
    doc.module_mut(root).unwrap().links_mut()[0].source = vec![Id(0)];
    let read = Document::from_file(&doc.to_file().unwrap()).unwrap();
    assert_eq!(read.link_state(root, &read.root_module().links()[0]), LinkState::Broken);
}

#[test]
fn a_linked_body_leads_to_its_source() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    let body = link(&mut h, rail, leg);
    let doc = h.document();
    assert_eq!(doc.link_source_path(&[leg], body), Some(EntityPath::root(rail)));
    assert_eq!(doc.link_source_path(&[rail], body), None);

    // Held by a module below the model: the path from the model, through it.
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    let root = h.document().root();
    let cabinet = h.apply(Operation::Group { context: root, entities: vec![rail, leg], name: None }).unwrap().created[0];
    let module = h.document().root_module().child(cabinet).unwrap().component;
    h.apply(Operation::Imprint { context: module, pairs: vec![pair(rail, leg)], around: 0.0, deep: 0.0 }).unwrap();
    let body = h.document().module(module).unwrap().links()[0].body;
    assert_eq!(h.document().link_source_path(&[cabinet, leg], body), Some(EntityPath::new(vec![cabinet], rail)));
}

#[test]
fn a_copied_module_keeps_its_links() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    let root = h.document().root();
    let cabinet = h.apply(Operation::Group { context: root, entities: vec![rail, leg], name: None }).unwrap().created[0];
    let module = h.document().root_module().child(cabinet).unwrap().component;
    h.apply(Operation::Imprint { context: module, pairs: vec![pair(rail, leg)], around: 0.0, deep: 0.0 }).unwrap();

    // Placed again: the same definition, its links with it.
    h.apply(Operation::Duplicate { context: root, entities: vec![cabinet], transform: moved(at(500.0, 0.0, 0.0)) }).unwrap();
    let a = h.document().module(module).unwrap();
    assert_eq!(h.document().link_state(module, &a.links()[0]), LinkState::Seated);

    // Copied into another document: every id drawn afresh, the link following them.
    let mut other = Document::new();
    other.fresh_id();
    other.graft(h.document(), false).unwrap();
    let copy = other.components().find(|c| c.as_module().is_some_and(|a| !a.links().is_empty())).unwrap();
    let links = copy.as_module().unwrap().links();
    assert_eq!(links.len(), 1);
    assert_ne!(links[0].source, vec![rail]);
    assert_eq!(other.link_state(copy.id, &links[0]), LinkState::Seated);
}

#[test]
fn a_linked_body_copied_to_another_part_is_a_shape_of_its_own() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    let body = link(&mut h, rail, leg);
    let o = h
        .apply(Operation::MoveBodies {
            from: EntityPath::root(leg),
            occurrences: vec![body],
            to: BodiesTo::NewPart(Vec::new()),
            copy: true,
            scope: Scope::All,
        })
        .unwrap();
    let made = o.created[0];
    let p = h.document().part(part_of(&h, made)).unwrap();
    assert!(p.children.iter().all(|b| p.body_of(b).source == BodySource::Local));
    assert_eq!(states(&h), vec![LinkState::Seated], "the link stays with the body it was");
}

// ---- following: a table of four legs of one definition, four rails with two tenons --------

const LEG: f64 = 60.0;
const RAIL_W: f64 = 22.0;
const RAIL_H: f64 = 100.0;
const RAIL_Z: f64 = 590.0;
/// How far a tenon enters the leg.
const DEPTH: f64 = 24.0;
const SECTION: (f64, f64) = (10.2, 70.2);

fn full_leg() -> f64 {
    LEG * LEG * 700.0 - 2.0 * DEPTH * SECTION.0 * SECTION.1
}

pub(super) struct Table {
    pub(super) h: History,
    legs: Vec<Id>,
    rails: Vec<Id>,
    leg_part: Id,
}

/// One link per `(rail, leg)`, all made at once: one body per place in the legs' definition.
fn table(legs: Vec<DAffine3>, kinds: &[f64], rails: &[(usize, DAffine3)], seats: &[(usize, usize)]) -> Table {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let leg_ids: Vec<Id> = {
        let first = add_part(&mut h, at(LEG, LEG, 700.0), legs[0]);
        let part = part_of(&h, first);
        let mut ids = vec![first];
        for t in &legs[1..] {
            ids.push(h.apply(Operation::PlaceOccurrence { context: root, component: part, transform: *t }).unwrap().created[0]);
        }
        ids
    };
    let leg_part = part_of(&h, leg_ids[0]);
    let mut made: Vec<Option<Id>> = vec![None; kinds.len()];
    let mut rail_ids = Vec::new();
    for &(kind, t) in rails {
        let length = kinds[kind];
        let id = match made[kind] {
            Some(part) => h.apply(Operation::PlaceOccurrence { context: root, component: part, transform: t }).unwrap().created[0],
            None => {
                let occ = add_part(&mut h, at(length, RAIL_W, RAIL_H), t);
                let (y, z) = ((RAIL_W - SECTION.0) / 2.0, (RAIL_H - SECTION.1) / 2.0);
                let size = at(DEPTH, SECTION.0, SECTION.1);
                add_body(&mut h, occ, at(-DEPTH, y, z), size, Sign::Positive);
                add_body(&mut h, occ, at(length, y, z), size, Sign::Positive);
                made[kind] = Some(part_of(&h, occ));
                occ
            }
        };
        rail_ids.push(id);
    }
    let pairs = seats.iter().map(|&(r, l)| pair(rail_ids[r], leg_ids[l])).collect();
    h.apply(Operation::Imprint { context: root, pairs, around: 0.0, deep: 0.0 }).unwrap();
    Table { h, legs: leg_ids, rails: rail_ids, leg_part }
}

/// Four legs, each the last one turned a quarter about the table's centre.
pub(super) fn turned_table() -> Table {
    let turn = |k: usize| DAffine3::from_rotation_z(std::f64::consts::FRAC_PI_2 * k as f64);
    let legs = (0..4).map(|k| turn(k) * moved(at(-360.0, -360.0, 0.0))).collect();
    let rails: Vec<_> = (0..4).map(|k| (0, turn(k) * moved(at(-300.0, -341.0, RAIL_Z)))).collect();
    let seats: Vec<_> = (0..4).flat_map(|k| [(k, k), (k, (k + 1) % 4)]).collect();
    table(legs, &[600.0], &rails, &seats)
}

/// A rectangular table, its legs mirrored across its axes, two long and two short rails.
fn mirrored_table() -> Table {
    let (a, b) = (460.0, 310.0);
    let (mx, my) = (DAffine3::from_scale(at(-1.0, 1.0, 1.0)), DAffine3::from_scale(at(1.0, -1.0, 1.0)));
    let leg = moved(at(-a, -b, 0.0));
    let half = DAffine3::from_rotation_z(std::f64::consts::PI);
    let front = moved(at(-a + LEG, -b + (LEG - RAIL_W) / 2.0, RAIL_Z));
    let left = moved(at(-a + (LEG + RAIL_W) / 2.0, -b + LEG, RAIL_Z)) * DAffine3::from_rotation_z(std::f64::consts::FRAC_PI_2);
    let rails = [(0, front), (1, half * left), (0, half * front), (1, left)];
    let seats = [(0, 0), (0, 1), (2, 2), (2, 3), (3, 0), (3, 3), (1, 2), (1, 1)];
    table(vec![leg, mx * leg, mx * my * leg, my * leg], &[800.0, 500.0], &rails, &seats)
}

impl Table {
    pub(super) fn shift(&mut self, rails: &[usize], v: DVec3) -> Followed {
        let context = self.h.document().root();
        let entities = rails.iter().map(|k| self.rails[*k]).collect();
        self.h.apply(Operation::Transform { context, entities, transform: moved(v) }).unwrap().links
    }

    /// The rails with a link off.
    fn off(&self) -> Vec<usize> {
        let doc = self.h.document();
        let links = doc.root_module().links();
        (0..self.rails.len())
            .filter(|k| links.iter().any(|l| l.source == [self.rails[*k]] && doc.link_state(doc.root(), l) != LinkState::Seated))
            .collect()
    }

    fn mortises(&self) -> Vec<DAffine3> {
        self.h.document().part(self.leg_part).unwrap().negatives().map(|b| b.placement).collect()
    }

    fn leg_volume(&self) -> f64 {
        volume(&self.h, self.leg_part)
    }
}

#[test]
fn a_table_of_shared_legs_is_seated() {
    for t in [turned_table(), mirrored_table()] {
        assert!(t.off().is_empty());
        assert_eq!(t.h.document().root_module().links().len(), 8);
        assert_eq!(t.mortises().len(), 2, "one body per mortise, in the one definition");
        assert!(close(t.leg_volume(), full_leg()), "{}", t.leg_volume());
    }
}

#[test]
fn a_rail_moved_carries_its_mortises_in_every_leg() {
    let mut t = turned_table();
    let before = t.mortises();
    let steps = t.h.journal().count();
    let followed = t.shift(&[0], DVec3::Z * 10.0);
    assert_eq!((followed.moved.len(), followed.conflicts.len()), (2, 0));
    assert_eq!(t.h.journal().count(), steps + 1, "one step");
    assert_eq!(t.off(), vec![1, 2, 3], "the other rails are told, not moved");
    let after = t.mortises();
    assert!(before.iter().zip(&after).all(|(a, b)| (b.translation - a.translation - DVec3::Z * 10.0).length() < 1e-9));
    assert!(close(t.leg_volume(), full_leg()));
    let parts: std::collections::BTreeSet<Id> = t.legs.iter().map(|l| part_of(&t.h, *l)).collect();
    assert_eq!(parts.len(), 1, "the legs stay one definition");

    // By hand, each lands on its seat; the last one back, all are seated.
    for k in 1..4 {
        assert!(t.shift(&[k], DVec3::Z * 10.0).moved.is_empty(), "a rail off drives nothing");
    }
    assert!(t.off().is_empty());

    // One undo takes one step: the last rail, then back to the move that carried the mortises.
    for _ in 0..4 {
        assert!(t.h.undo());
    }
    assert_eq!(t.mortises(), before);
    assert!(t.off().is_empty());
}

#[test]
fn a_rail_off_placed_roughly_leaves_the_mortise_under_the_others() {
    let mut t = turned_table();
    t.shift(&[0], DVec3::Z * 10.0);
    let mortises = t.mortises();
    assert!(t.shift(&[1], DVec3::Z * 3.0).moved.is_empty());
    assert_eq!(t.mortises(), mortises);
    assert!(!t.off().contains(&0));
    assert!(t.off().contains(&1));
    t.shift(&[1], DVec3::Z * 7.0);
    assert!(!t.off().contains(&1));
}

#[test]
fn every_rail_moved_alike_stays_seated() {
    let mut t = turned_table();
    let followed = t.shift(&[0, 1, 2, 3], DVec3::Z * -25.0);
    assert_eq!((followed.moved.len(), followed.conflicts.len()), (2, 0));
    assert!(t.off().is_empty());
    assert!(close(t.leg_volume(), full_leg()));
}

#[test]
fn one_vector_across_turned_legs_asks_a_mortise_two_moves() {
    let mut t = turned_table();
    let before = t.mortises();
    let followed = t.shift(&[0, 1, 2, 3], DVec3::X * 5.0);
    assert_eq!((followed.moved.len(), followed.conflicts.len()), (0, 2));
    assert_eq!(t.mortises(), before);
    assert_eq!(t.off(), vec![0, 1, 2, 3]);
}

#[test]
fn mirrored_legs_a_rail_raised_moves_its_own_mortise() {
    let mut t = mirrored_table();
    let followed = t.shift(&[0], DVec3::Z * 10.0);
    assert_eq!((followed.moved.len(), followed.conflicts.len()), (1, 0));
    assert_eq!(t.off(), vec![2], "the other long rail; the short ones keep their mortise");
    assert!(close(t.leg_volume(), full_leg()));
}

#[test]
fn mirrored_legs_a_rail_slid_along_itself_is_a_conflict() {
    let mut t = mirrored_table();
    let before = t.mortises();
    let followed = t.shift(&[0], DVec3::X * 5.0);
    assert_eq!((followed.moved.len(), followed.conflicts.len()), (0, 1));
    assert_eq!(t.mortises(), before);
    assert_eq!(t.off(), vec![0]);

    // One leg made a part of its own: each end has its mortise.
    let mut t = mirrored_table();
    let root = t.h.document().root();
    t.h.apply(Operation::MakeUnique { context: root, occurrence: t.legs[1] }).unwrap();
    let followed = t.shift(&[0], DVec3::X * 5.0);
    assert_eq!((followed.moved.len(), followed.conflicts.len()), (2, 0));
    assert!(!t.off().contains(&0));
    assert_ne!(part_of(&t.h, t.legs[0]), part_of(&t.h, t.legs[1]));
}

#[test]
fn a_rail_pulled_out_leaves_the_mortises() {
    let mut t = turned_table();
    let before = t.mortises();
    let followed = t.shift(&[0], DVec3::Y * -200.0);
    assert!(followed.moved.is_empty() && followed.conflicts.is_empty());
    assert_eq!(t.mortises(), before);
    assert_eq!(t.off(), vec![0]);
    t.shift(&[0], DVec3::Y * 200.0);
    assert!(t.off().is_empty());
}

#[test]
fn a_leg_moved_keeps_its_mortises_and_drives_nothing() {
    let mut t = turned_table();
    let before = t.mortises();
    let root = t.h.document().root();
    let op = Operation::Transform { context: root, entities: vec![t.legs[0]], transform: moved(DVec3::Z * 10.0) };
    assert!(matches!(t.h.document().prepare(&op).unwrap(), Prepared::Done(_)), "no kernel");
    let followed = t.h.apply(op).unwrap().links;
    assert!(followed.moved.is_empty());
    assert_eq!(t.mortises(), before);
    assert_eq!(t.off(), vec![0, 3], "the two rails entering it");
}

#[test]
fn changing_axes_leaves_the_links_seated() {
    for moved_part in [false, true] {
        let mut t = turned_table();
        let component = if moved_part { part_of(&t.h, t.rails[0]) } else { t.leg_part };
        let axes = moved(at(5.0, -3.0, 7.0)) * DAffine3::from_rotation_z(std::f64::consts::FRAC_PI_2);
        let o = t.h.apply(Operation::ChangeAxes { component, axes }).unwrap();
        assert!(o.links.moved.is_empty());
        assert!(t.off().is_empty(), "axes of the {}", if moved_part { "source" } else { "receiver" });
        assert!(close(t.leg_volume(), full_leg()));
    }
}

#[test]
fn a_linked_body_takes_no_edit() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    let body = link(&mut h, rail, leg);
    let leg_part = part_of(&h, leg);
    let q = h.document().part(leg_part).unwrap();
    let (blank, def) = (q.positives().next().unwrap().id, q.child(body).unwrap().body);
    let target = EntityPath::root(leg);
    let scope = Scope::All;
    let shift =
        |bodies: Vec<Id>| Operation::TransformBodies { target: target.clone(), occurrences: bodies, transform: moved(DVec3::Z), scope };
    let one = vec![body];
    for op in [
        shift(one.clone()),
        Operation::SetSign { target: target.clone(), occurrences: one.clone(), sign: Sign::Positive, scope },
        Operation::GroupBodies { target: target.clone(), occurrences: one.clone(), scope },
        Operation::DuplicateBodies { target: target.clone(), occurrences: one.clone(), transform: moved(DVec3::Z), scope },
        Operation::StretchBodies {
            target: target.clone(),
            occurrences: one.clone(),
            frame: DAffine3::IDENTITY,
            axis: DVec3::X,
            cuts: vec![30.0],
            moves: vec![0.0, 5.0],
            scope,
        },
        Operation::MoveBodies { from: target.clone(), occurrences: one.clone(), to: BodiesTo::NewPart(Vec::new()), copy: false, scope },
        Operation::RenameBody { part: leg_part, body: def, name: "Autre".into() },
    ] {
        refused(h.apply(op), Refusal::LinkedBody);
    }

    // Among other bodies, it stays under its source.
    let placed = h.document().part(leg_part).unwrap().child(body).unwrap().placement;
    h.apply(shift(vec![blank, body])).unwrap();
    let q = h.document().part(leg_part).unwrap();
    assert_eq!(q.child(body).unwrap().placement, placed);
    assert_eq!(q.child(blank).unwrap().placement, moved(DVec3::Z));
    assert_eq!(states(&h), vec![LinkState::Seated]);

    // It can still be taken away.
    h.apply(Operation::DeleteBodies { target, occurrences: one, scope }).unwrap();
    assert!(root_links(&h).is_empty());
}

#[test]
fn a_linked_body_is_named_after_its_source() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    let body = link(&mut h, rail, leg);
    let (rail_part, leg_part) = (part_of(&h, rail), part_of(&h, leg));
    let name = |h: &History| {
        let q = h.document().part(leg_part).unwrap();
        q.body_of(q.child(body).unwrap()).name.clone()
    };
    assert_eq!(name(&h), h.document().component(rail_part).unwrap().name);

    h.apply(Operation::RenameComponent { component: rail_part, name: "Traverse".into() }).unwrap();
    assert_eq!(name(&h), "Traverse");
    let read = Document::from_file(&h.document().to_file().unwrap()).unwrap();
    let q = read.part(leg_part).unwrap();
    assert_eq!(q.body_of(q.child(body).unwrap()).name, "Traverse");

    let root = h.document().root();
    h.apply(Operation::Delete { context: root, entities: vec![rail] }).unwrap();
    assert_eq!(name(&h), "Traverse", "its source gone, it keeps the last name");
}

#[test]
fn the_link_map_says_who_shapes_whom() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    let body = link(&mut h, rail, leg);
    let (rail_part, leg_part) = (part_of(&h, rail), part_of(&h, leg));
    let map = h.document().link_map();
    let root = h.document().root();
    let occurrence = |o| LinkSource { module: root, occurrence: o };
    assert_eq!(map.source_of(leg_part, body), Some(rail_part));
    assert_eq!(map.receivers_of(occurrence(rail)).unwrap().iter().map(|(p, n)| (*p, *n)).collect::<Vec<_>>(), vec![(leg_part, 1)]);
    assert!(map.receivers_of(occurrence(leg)).is_none());

    // A copy of the leg takes the mortise too: one link, two legs shaped.
    let transform = DAffine3::from_translation(DVec3::new(0.0, 1000.0, 0.0));
    h.apply(Operation::PlaceOccurrence { context: root, component: leg_part, transform }).unwrap();
    assert_eq!(h.document().link_map().receivers_of(occurrence(rail)).unwrap()[&leg_part], 2);

    h.apply(Operation::Delete { context: root, entities: vec![rail] }).unwrap();
    assert_eq!(h.document().link_map(), LinkMap::default());
}

// ---- links through changes of structure -----------------------------------------------------

#[test]
fn gathering_the_two_ends_lowers_the_link_and_a_copy_follows() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    link(&mut h, rail, leg);
    let root = h.document().root();
    let cabinet = h.apply(Operation::Group { context: root, entities: vec![rail, leg], name: None }).unwrap().created[0];
    let module = h.document().root_module().child(cabinet).unwrap().component;
    assert!(h.document().root_module().links().is_empty());
    let a = h.document().module(module).unwrap();
    assert_eq!((a.links().len(), a.links()[0].source.clone(), a.links()[0].receiver.clone()), (1, vec![rail], vec![leg]));
    assert_eq!(h.document().link_state(module, &a.links()[0]), LinkState::Seated);

    // Moved inside it, the body follows, in both copies of the module.
    h.apply(Operation::Duplicate { context: root, entities: vec![cabinet], transform: moved(at(500.0, 0.0, 0.0)) }).unwrap();
    let o = h.apply(Operation::Transform { context: module, entities: vec![rail], transform: moved(DVec3::Z * 3.0) }).unwrap();
    assert_eq!(o.links.moved.len(), 1);
    let a = h.document().module(module).unwrap();
    assert_eq!(h.document().link_state(module, &a.links()[0]), LinkState::Seated);
}

#[test]
fn gathering_one_end_keeps_the_link_where_it_is() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    link(&mut h, rail, leg);
    let root = h.document().root();
    let made = h.apply(Operation::Group { context: root, entities: vec![rail], name: None }).unwrap().created[0];
    let links = root_links(&h);
    assert_eq!((links[0].source.clone(), links[0].receiver.clone()), (vec![made, rail], vec![leg]));
    assert_eq!(states(&h), vec![LinkState::Seated]);

    // The module moved carries the rail, and so the mortise.
    let o = h.apply(Operation::Transform { context: root, entities: vec![made], transform: moved(DVec3::Z * 2.0) }).unwrap();
    assert_eq!(o.links.moved.len(), 1);
    assert_eq!(states(&h), vec![LinkState::Seated]);
}

#[test]
fn ungrouping_a_module_brings_its_links_up() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    link(&mut h, rail, leg);
    let root = h.document().root();
    let cabinet = h.apply(Operation::Group { context: root, entities: vec![rail, leg], name: None }).unwrap().created[0];
    let made = h.apply(Operation::Ungroup { context: root, occurrence: cabinet }).unwrap().created;
    let links = root_links(&h);
    assert_eq!(links.len(), 1);
    assert!(made.contains(&links[0].source[0]) && made.contains(&links[0].receiver[0]));
    assert_eq!(states(&h), vec![LinkState::Seated]);

    // Ungrouping the module holding one end only.
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    link(&mut h, rail, leg);
    let root = h.document().root();
    let group = h.apply(Operation::Group { context: root, entities: vec![leg], name: None }).unwrap().created[0];
    assert_eq!(root_links(&h)[0].receiver, vec![group, leg]);
    let made = h.apply(Operation::Ungroup { context: root, occurrence: group }).unwrap().created;
    assert_eq!(root_links(&h)[0].receiver, made);
    assert_eq!(states(&h), vec![LinkState::Seated]);
}

#[test]
fn an_occurrence_moved_between_modules_keeps_its_links() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    let spare = add_part(&mut h, DVec3::splat(10.0), moved(at(500.0, 0.0, 0.0)));
    link(&mut h, rail, leg);
    let root = h.document().root();
    let group = h.apply(Operation::Group { context: root, entities: vec![spare], name: None }).unwrap().created[0];

    // Into the module: the path goes through it.
    h.apply(Operation::MoveOccurrences { from: vec![], occurrences: vec![rail], to: vec![group], copy: false }).unwrap();
    assert_eq!(root_links(&h)[0].source, vec![group, rail]);
    assert_eq!(states(&h), vec![LinkState::Seated]);

    // The other end too: the link goes down with them.
    h.apply(Operation::MoveOccurrences { from: vec![], occurrences: vec![leg], to: vec![group], copy: false }).unwrap();
    assert!(root_links(&h).is_empty());
    let module = h.document().root_module().child(group).unwrap().component;
    let a = h.document().module(module).unwrap();
    assert_eq!((a.links()[0].source.clone(), a.links()[0].receiver.clone()), (vec![rail], vec![leg]));
    assert_eq!(h.document().link_state(module, &a.links()[0]), LinkState::Seated);

    // One back out: the link comes up to the module above both.
    h.apply(Operation::MoveOccurrences { from: vec![group], occurrences: vec![rail], to: vec![], copy: false }).unwrap();
    assert!(h.document().module(module).unwrap().links().is_empty());
    let links = root_links(&h);
    assert_eq!((links[0].source.clone(), links[0].receiver.clone()), (vec![rail], vec![group, leg]));
    assert_eq!(states(&h), vec![LinkState::Seated]);
}

#[test]
fn the_linked_table_is_saved_after_following() {
    let mut t = turned_table();
    t.shift(&[0], DVec3::Z * 10.0);
    let read = Document::from_file(&t.h.document().to_file().unwrap()).unwrap();
    let root = read.root();
    let states: Vec<LinkState> = read.root_module().links().iter().map(|l| read.link_state(root, l)).collect();
    assert_eq!(states.iter().filter(|s| **s == LinkState::Seated).count(), 2);
    assert_eq!(states.iter().filter(|s| **s == LinkState::Off).count(), 6);
}

// ---- what is done about links off and broken ------------------------------------------------

impl Table {
    pub(super) fn source(&self, rail: usize) -> LinkSource {
        LinkSource { module: self.h.document().root(), occurrence: self.rails[rail] }
    }

    pub(super) fn sources(&self, rails: &[usize]) -> Vec<LinkSource> {
        rails.iter().map(|k| self.source(*k)).collect()
    }

    fn legs_parts(&self) -> usize {
        self.legs.iter().map(|l| part_of(&self.h, *l)).collect::<std::collections::BTreeSet<_>>().len()
    }

    fn clear_of_every_leg(&self) -> bool {
        let doc = self.h.document();
        self.rails.iter().all(|r| {
            let (_, rail, tr) = doc.resolve_part(&EntityPath::root(*r)).unwrap();
            self.legs.iter().all(|l| {
                let (_, leg, tl) = doc.resolve_part(&EntityPath::root(*l)).unwrap();
                let placed = rail.shape().transformed(&(tl.inverse() * tr)).unwrap();
                match leg.shape().boolean(&placed, skraft_kernel::BooleanOp::Intersection) {
                    Ok(common) => common.volume().unwrap() < 1e-6,
                    Err(skraft_kernel::Error::Empty(_)) => true,
                    Err(e) => panic!("{e}"),
                }
            })
        })
    }
}

#[test]
fn the_status_tells_the_sources_off_up_the_tree() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    link(&mut h, rail, leg);
    let root = h.document().root();
    assert_eq!(h.document().link_status(), LinkStatus::default());
    let group = h.apply(Operation::Group { context: root, entities: vec![leg], name: None }).unwrap().created[0];
    let outer = h.apply(Operation::Group { context: root, entities: vec![group], name: None }).unwrap().created[0];
    let outer_part = part_of(&h, outer);
    let inner = h.document().module(outer_part).unwrap().child(group).unwrap().component;

    // The leg moved in its module: the rail, at the root, is off.
    h.apply(Operation::Transform { context: inner, entities: vec![leg], transform: moved(DVec3::Z) }).unwrap();
    let status = h.document().link_status();
    assert!(status.is_off(root, rail));
    assert!(!status.is_off(inner, leg));
    assert!(status.holds(root));
    assert!(!status.holds(inner), "nothing off in the leg's module");
}

#[test]
fn a_broken_link_is_told_only_when_no_other_holds_the_body() {
    let mut t = turned_table();
    let root = t.h.document().root();
    t.h.apply(Operation::Delete { context: root, entities: vec![t.rails[0]] }).unwrap();
    assert!(t.h.document().link_status().broken.is_empty(), "the other rails still hold both mortises");

    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    let body = link(&mut h, rail, leg);
    let root = h.document().root();
    h.apply(Operation::Delete { context: root, entities: vec![rail] }).unwrap();
    let status = h.document().link_status();
    let leg_part = part_of(&h, leg);
    assert_eq!(status.broken.iter().copied().collect::<Vec<_>>(), vec![(leg_part, body)]);
    assert!(status.holds(leg_part) && status.holds(root));
    assert!(close(volume(&h, leg_part), LEG_VOLUME - IMPRINT_VOLUME), "the machining stays");

    // « Rompre le lien »: a plain body, nothing more to say.
    h.apply(Operation::Unlink { part: leg_part, occurrences: vec![body] }).unwrap();
    assert!(root_links(&h).is_empty());
    assert_eq!(h.document().link_status(), LinkStatus::default());
    let q = h.document().part(leg_part).unwrap();
    assert_eq!(q.body_of(q.child(body).unwrap()).source, BodySource::Local);
    assert!(close(volume(&h, leg_part), LEG_VOLUME - IMPRINT_VOLUME));
    assert!(h.undo());
    assert_eq!(h.document().link_status().broken.len(), 1);
}

/// « Rompre les liens » on a source: its links alone go; the mortises stay linked while another
/// rail holds them, then plain bodies, as they were.
#[test]
fn a_source_unlinked_leaves_its_mortises_to_the_others() {
    let mut t = turned_table();
    let linked = |t: &Table| {
        let q = t.h.document().part(t.leg_part).unwrap();
        q.negatives().filter(|b| q.body_of(b).source == BodySource::Linked).count()
    };
    let count = |t: &Table| t.h.document().root_module().links().len();
    let (volume, mortises) = (t.leg_volume(), t.mortises().len());
    let all = linked(&t);
    t.h.apply(Operation::UnlinkSources { sources: t.sources(&[0]) }).unwrap();
    assert_eq!((count(&t), linked(&t)), (6, all));
    t.h.apply(Operation::UnlinkSources { sources: t.sources(&[1, 2, 3]) }).unwrap();
    assert_eq!((count(&t), linked(&t), t.mortises().len()), (0, 0, mortises));
    assert!(close(t.leg_volume(), volume));
    assert_eq!(t.h.document().link_status(), LinkStatus::default());
    assert!(t.h.undo());
    assert_eq!((count(&t), linked(&t)), (6, all));
}

#[test]
fn replacing_puts_the_other_rails_on_their_seats() {
    let mut t = turned_table();
    t.shift(&[0], DVec3::Z * 10.0);
    assert_eq!(t.off(), vec![1, 2, 3]);
    let sources = t.sources(&[1, 2, 3]);
    let o = t.h.apply(Operation::ReseatSources { sources }).unwrap();
    assert!(o.warning.is_none());
    assert!(t.off().is_empty());
    assert_eq!(t.legs_parts(), 1);
    assert!(t.clear_of_every_leg());
    assert!(close(t.leg_volume(), full_leg()));
    assert!(t.h.undo());
    assert_eq!(t.off(), vec![1, 2, 3]);
}

#[test]
fn replacing_a_rail_whose_ends_disagree_leaves_it_and_says_by_how_much() {
    let mut t = turned_table();
    let root = t.h.document().root();
    t.h.apply(Operation::MakeUnique { context: root, occurrence: t.legs[0] }).unwrap();
    t.shift(&[0], DVec3::Z * 10.0);
    assert_eq!(t.off(), vec![1, 2]);
    let before: Vec<DAffine3> = t.rails.iter().map(|r| t.h.document().resolve(&EntityPath::root(*r)).unwrap().transform).collect();
    let o = t.h.apply(Operation::ReseatSources { sources: t.sources(&[1, 2]) }).unwrap();
    let Some(Warning::NotReseated { names, gap }) = o.warning else { panic!("{:?}", o.warning) };
    assert_eq!(names.len(), 2);
    assert!(gap.starts_with("10"), "{gap}");
    let after: Vec<DAffine3> = t.rails.iter().map(|r| t.h.document().resolve(&EntityPath::root(*r)).unwrap().transform).collect();
    assert_eq!(before, after);
}

#[test]
fn separating_gives_the_moved_rail_its_legs_and_the_others_their_mortises_back() {
    let mut t = turned_table();
    let before = t.mortises();
    t.shift(&[0], DVec3::Z * 10.0);
    assert_eq!(t.off(), vec![1, 2, 3]);
    let steps = t.h.journal().count();
    t.h.apply(Operation::SeparateReceivers { sources: t.sources(&[0]) }).unwrap();
    assert_eq!(t.h.journal().count(), steps + 1);
    assert!(t.off().is_empty(), "every rail seated: {:?}", t.off());
    assert_eq!(t.legs_parts(), 3, "its two legs apart, the other two still one");
    assert_eq!(t.mortises().len(), 2);
    let shared = part_of(&t.h, t.legs[2]);
    assert_eq!(part_of(&t.h, t.legs[3]), shared);
    let left: Vec<DAffine3> = t.h.document().part(shared).unwrap().negatives().map(|b| b.placement).collect();
    assert!(left.iter().zip(&before).all(|(a, b)| a.abs_diff_eq(*b, 1e-9)), "the others keep their mortises as they were");
    assert!(t.clear_of_every_leg());
}

#[test]
fn separating_resolves_a_conflict_between_mirrored_legs() {
    let mut t = mirrored_table();
    assert_eq!(t.shift(&[0], DVec3::X * 5.0).conflicts.len(), 1);
    assert_eq!(t.off(), vec![0]);
    t.h.apply(Operation::SeparateReceivers { sources: t.sources(&[0]) }).unwrap();
    assert!(t.off().is_empty(), "{:?}", t.off());
    assert_eq!(t.legs_parts(), 3);
}

#[test]
fn bringing_the_mortise_to_a_rail_leaves_the_others_off() {
    let mut t = turned_table();
    let before = t.mortises();
    t.shift(&[0], DVec3::Y * -200.0);
    assert_eq!(t.off(), vec![0]);
    t.shift(&[0], at(0.0, 200.0, 7.0));
    assert_eq!(t.off(), vec![0], "back in the leg, not on its seat");
    t.h.apply(Operation::BringLinkedBody { source: t.source(0) }).unwrap();
    assert_eq!(t.off(), vec![1, 2, 3]);
    let after = t.mortises();
    assert!(before.iter().zip(&after).all(|(a, b)| (b.translation - a.translation - DVec3::Z * 7.0).length() < 1e-9));
    assert!(close(t.leg_volume(), full_leg()));
}

#[test]
fn the_followed_outcome_names_the_sources_moved() {
    let mut t = turned_table();
    let followed = t.shift(&[0], DVec3::Y * -200.0);
    assert_eq!(followed.sources, t.sources(&[0]), "pulled out: moved, nothing followed");
    assert!(t.shift(&[1], DVec3::Z).sources.len() == 1);
}

// ---- « Empreindre »: a tenon makes its mortise ------------------------------------------------

const TENON: (f64, f64, f64) = (22.0, 10.0, 70.0);

/// The table turned, its rails carrying real tenons and no imprint yet: `(h, rails, legs)`.
fn tenoned_table() -> (History, Vec<Id>, Vec<Id>) {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let turn = |k: usize| DAffine3::from_rotation_z(std::f64::consts::FRAC_PI_2 * k as f64);
    let first_leg = add_part(&mut h, at(LEG, LEG, 700.0), turn(0) * moved(at(-360.0, -360.0, 0.0)));
    let first_rail = add_part(&mut h, at(600.0, RAIL_W, RAIL_H), turn(0) * moved(at(-300.0, -341.0, RAIL_Z)));
    let (y, z) = ((RAIL_W - TENON.1) / 2.0, (RAIL_H - TENON.2) / 2.0);
    for x in [-TENON.0, 600.0] {
        add_body(&mut h, first_rail, at(x, y, z), at(TENON.0, TENON.1, TENON.2), Sign::Positive);
    }
    let (leg_part, rail_part) = (part_of(&h, first_leg), part_of(&h, first_rail));
    let (mut rails, mut legs) = (vec![first_rail], vec![first_leg]);
    for k in 1..4 {
        let place = |h: &mut History, component, transform| {
            h.apply(Operation::PlaceOccurrence { context: root, component, transform }).unwrap().created[0]
        };
        legs.push(place(&mut h, leg_part, turn(k) * moved(at(-360.0, -360.0, 0.0))));
        rails.push(place(&mut h, rail_part, turn(k) * moved(at(-300.0, -341.0, RAIL_Z))));
    }
    (h, rails, legs)
}

fn clashes(h: &History, rails: &[Id], legs: &[Id]) -> f64 {
    let doc = h.document();
    let mut most: f64 = 0.0;
    for r in rails {
        let (_, rail, tr) = doc.resolve_part(&EntityPath::root(*r)).unwrap();
        for l in legs {
            let (_, leg, tl) = doc.resolve_part(&EntityPath::root(*l)).unwrap();
            let placed = rail.shape().transformed(&(tl.inverse() * tr)).unwrap();
            let v = match leg.shape().boolean(&placed, skraft_kernel::BooleanOp::Intersection) {
                Ok(common) => common.volume().unwrap(),
                Err(skraft_kernel::Error::Empty(_)) => 0.0,
                Err(e) => panic!("{e}"),
            };
            most = most.max(v);
        }
    }
    most
}

fn mortise_volume(around: f64, deep: f64) -> f64 {
    (TENON.0 + deep) * (TENON.1 + 2.0 * around) * (TENON.2 + 2.0 * around)
}

fn all_seated(h: &History) -> bool {
    let root = h.document().root();
    root_links(h).iter().all(|l| h.document().link_state(root, l) == LinkState::Seated)
}

/// The overlaps between the parts seated in one part, the kernel asked.
fn overlaps(h: &History) -> LinkOverlaps {
    let doc = h.document();
    let probe = doc.overlap_probe(&OverlapMemo::default());
    let outputs = if probe.job.tasks.is_empty() { Vec::new() } else { skraft_kernel::run(&probe.job).unwrap() };
    doc.overlaps_of(&probe, &outputs).0
}

/// A leg 40 wide at x = 100, and two rails 20 × 20 entering it from each side, the second
/// starting at `second_at`: `(first, second, leg)`, occurrences, both linked to the leg.
fn two_rails(h: &mut History, second_at: f64) -> (Id, Id, Id) {
    let first = add_part(h, at(120.0, 20.0, 20.0), DAffine3::IDENTITY);
    let second = add_part(h, at(120.0, 20.0, 20.0), moved(at(second_at, 0.0, 0.0)));
    let leg = add_part(h, at(40.0, 40.0, 100.0), moved(at(100.0, -10.0, -40.0)));
    link(h, first, leg);
    link(h, second, leg);
    (first, second, leg)
}

#[test]
fn two_parts_overlapping_in_one_part_are_told() {
    let mut h = History::new(Document::new());
    let (first, second, leg) = two_rails(&mut h, 110.0);
    let root = h.document().root();
    let found = overlaps(&h);
    let pair = *found.pairs().iter().next().unwrap();
    assert_eq!(found.pairs().len(), 1);
    assert_eq!(pair.receiver, part_of(&h, leg));
    let (a, b) = (LinkSource { module: root, occurrence: first }, LinkSource { module: root, occurrence: second });
    assert_eq!(found.of(a).collect::<Vec<_>>(), [(b, pair.receiver)]);
    assert_eq!(found.of(b).collect::<Vec<_>>(), [(a, pair.receiver)]);
    assert!(found.holds(root));

    // Pulled back, still seated: its mortise follows, the overlap is gone.
    h.apply(Operation::Transform { context: root, entities: vec![second], transform: moved(at(10.0, 0.0, 0.0)) }).unwrap();
    assert_eq!(states(&h), vec![LinkState::Seated, LinkState::Seated]);
    assert!(overlaps(&h).pairs().is_empty());
}

#[test]
fn parts_touching_in_one_part_do_not_overlap() {
    let mut h = History::new(Document::new());
    two_rails(&mut h, 120.0);
    assert!(overlaps(&h).pairs().is_empty());
}

#[test]
fn a_joint_each_part_has_cut_in_the_other_is_no_overlap() {
    let mut h = History::new(Document::new());
    let (first, second, _) = two_rails(&mut h, 110.0);
    assert_eq!(overlaps(&h).pairs().len(), 1);
    link(&mut h, first, second);
    assert!(overlaps(&h).pairs().is_empty(), "the second is cut by the first");
}

#[test]
fn what_the_kernel_answered_is_not_asked_again() {
    let mut h = History::new(Document::new());
    let (_, second, _) = two_rails(&mut h, 110.0);
    let doc = h.document().clone();
    let probe = doc.overlap_probe(&OverlapMemo::default());
    assert_eq!(probe.job.tasks.len(), 1);
    let outputs = skraft_kernel::run(&probe.job).unwrap();
    let (found, memo) = doc.overlaps_of(&probe, &outputs);
    let again = doc.overlap_probe(&memo);
    assert!(again.job.tasks.is_empty());
    assert_eq!(doc.overlaps_of(&again, &[]).0, found);

    let root = doc.root();
    h.apply(Operation::Transform { context: root, entities: vec![second], transform: moved(at(1.0, 0.0, 0.0)) }).unwrap();
    assert_eq!(h.document().overlap_probe(&memo).job.tasks.len(), 1, "moved: asked again");
}

/// What « Empreindre » would do for `source` pointed, then `receivers` (occurrences of the
/// model), the kernel asked.
fn imprint_plan(h: &History, source: Id, receivers: &[Id]) -> ImprintPlan {
    let doc = h.document();
    let receivers: Vec<Vec<Id>> = receivers.iter().map(|r| vec![*r]).collect();
    let probe = doc.imprint_probe(&[vec![source]], &receivers).unwrap();
    let outputs = if probe.job.tasks.is_empty() { Vec::new() } else { skraft_kernel::run(&probe.job).unwrap() };
    doc.imprint_plan(&probe, &outputs).unwrap()
}

fn imprint(h: &mut History, source: Id, receivers: &[Id], around: f64, deep: f64) -> Outcome {
    let op = imprint_plan(h, source, receivers).operation(around, deep);
    h.apply(op).unwrap()
}

/// The linked bodies of `part` made by « Empreindre », with their clearance.
fn machinings_of(h: &History, part: Id) -> Vec<(Id, Clearance)> {
    let p = h.document().part(part).unwrap();
    p.children.iter().filter_map(|b| p.body_of(b).imprint.as_ref().map(|r| (b.id, r.clearance))).collect()
}

#[test]
fn imprinting_one_rail_cuts_every_mortise_of_the_shared_legs() {
    let (mut h, rails, legs) = tenoned_table();
    let root = h.document().root();
    let leg_part = part_of(&h, legs[0]);
    let rail_part = part_of(&h, rails[0]);
    let rail_volume = volume(&h, rail_part);
    assert!(clashes(&h, &rails, &legs) > 1000.0, "the tenons run into the legs");

    // The rails' boxes overlap at the corners, their solids do not: only the legs are entered.
    let plan = imprint_plan(&h, rails[0], &[legs[0], legs[1]]);
    assert_eq!((plan.link_count(), plan.machining_count()), (8, 2), "every rail, each end");
    assert_eq!(plan.receivers(), [leg_part]);
    assert!(plan.partial.is_empty());

    let steps = h.journal().count();
    let o = h.apply(plan.operation(0.1, 2.0)).unwrap();
    assert_eq!(o.imprinted, (2, 8));
    assert_eq!(h.journal().count(), steps + 1);
    assert!(all_seated(&h));
    assert_eq!(h.document().part(leg_part).unwrap().negatives().count(), 2);
    let expected = LEG * LEG * 700.0 - 2.0 * mortise_volume(0.1, 2.0);
    assert!(close(volume(&h, leg_part), expected), "{} against {expected}", volume(&h, leg_part));
    assert!(close(volume(&h, rail_part), rail_volume), "the rail keeps its tenons");
    assert!(clashes(&h, &rails, &legs) < 1e-6, "every tenon in its mortise");
    assert!(legs.iter().all(|l| part_of(&h, *l) == leg_part), "the legs stay one part");

    // Done: nothing more to imprint.
    assert_eq!(imprint_plan(&h, rails[0], &[legs[0], legs[1]]).link_count(), 0);
    refused(h.apply(Operation::Imprint { context: root, pairs: Vec::new(), around: 0.1, deep: 2.0 }), Refusal::NothingToImprint);
    assert!(h.undo());
    assert!(root_links(&h).is_empty());
    assert!(close(volume(&h, leg_part), LEG * LEG * 700.0));
}

#[test]
fn a_tenon_made_by_a_machining_cuts_its_final_shape() {
    // An upright notched by a machining, astride a plank: the blank is twice as wide as what
    // actually enters the plank.
    let mut h = History::new(Document::new());
    let plank = add_part(&mut h, at(900.0, 275.0, 176.0), DAffine3::IDENTITY);
    let upright = add_part(&mut h, at(248.0, 275.0, 500.0), moved(at(300.0, 0.0, 70.0)));
    add_body(&mut h, upright, at(124.0, -1.0, -1.0), at(130.0, 277.0, 107.0), Sign::Negative);
    let (plank_part, upright_part) = (part_of(&h, plank), part_of(&h, upright));
    let (whole, own) = (volume(&h, plank_part), volume(&h, upright_part));

    let o = imprint(&mut h, upright, &[plank], 0.1, 2.0);
    assert_eq!(o.imprinted, (1, 1));
    let cut = 124.2 * 275.0 * 108.0;
    assert!(close(whole - volume(&h, plank_part), cut), "{} against {cut}", whole - volume(&h, plank_part));
    assert!(close(volume(&h, upright_part), own), "the upright stays as it is");
    assert!(clashes(&h, &[upright], &[plank]) < 1e-6);
    assert!(all_seated(&h));
}

#[test]
fn the_tool_is_the_whole_source() {
    let (mut h, rails, legs) = tenoned_table();
    imprint(&mut h, rails[0], &[legs[0], legs[1]], 0.0, 2.0);
    let p = h.document().part(part_of(&h, legs[0])).unwrap();
    for b in p.negatives() {
        let (lo, hi) = p.solid_of(b).vertex_bounds().unwrap();
        assert!((hi.x - lo.x - (600.0 + 2.0 * TENON.0 + 2.0)).abs() < 1e-6, "the rail, one tenon 2 deeper: {lo} {hi}");
    }
}

#[test]
fn a_source_pushed_further_bites_further() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    link(&mut h, rail, leg);
    let root = h.document().root();
    h.apply(Operation::Transform { context: root, entities: vec![rail], transform: moved(DVec3::X * 5.0) }).unwrap();
    assert_eq!(states(&h), vec![LinkState::Seated]);
    let bitten = 20.0 * 20.0 * 5.0 + IMPRINT_VOLUME;
    assert!(close(volume(&h, part_of(&h, leg)), LEG_VOLUME - bitten), "{}", volume(&h, part_of(&h, leg)));
}

#[test]
fn a_stretch_reshapes_the_mortise_and_never_stretches_it() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    let body = link(&mut h, rail, leg);
    let (rail_part, leg_part) = (part_of(&h, rail), part_of(&h, leg));

    // The rail longer, the leg carried whole with its end: the mortise stays around the tenon.
    let stretch = Operation::Stretch {
        context: Vec::new(),
        occurrences: vec![rail, leg],
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![50.0],
        moves: vec![0.0, 30.0],
        scope: Scope::All,
        cutters: None,
    };
    h.apply(stretch).unwrap();
    assert_eq!(states(&h), vec![LinkState::Seated]);
    assert!(close(volume(&h, rail_part), 130.0 * 20.0 * 20.0 + IMPRINT_VOLUME));
    assert!(close(volume(&h, leg_part), LEG_VOLUME - IMPRINT_VOLUME));

    // The leg alone, across the mortise's height: it stays the source's shape, where it is.
    let before = h.document().part(leg_part).unwrap().child(body).unwrap().placement;
    let tall = Operation::Stretch {
        context: Vec::new(),
        occurrences: vec![leg],
        frame: DAffine3::IDENTITY,
        axis: DVec3::Z,
        cuts: vec![10.0],
        moves: vec![0.0, 40.0],
        scope: Scope::All,
        cutters: None,
    };
    h.apply(tall).unwrap();
    assert_eq!(states(&h), vec![LinkState::Seated]);
    let q = h.document().part(leg_part).unwrap();
    assert_eq!(q.child(body).unwrap().placement, before);
    assert!(close(q.shape().volume().unwrap(), 40.0 * 40.0 * 140.0 - IMPRINT_VOLUME), "{}", q.shape().volume().unwrap());
}

#[test]
fn a_rail_moved_carries_its_clearance_cut_mortises() {
    let (mut h, rails, legs) = tenoned_table();
    let root = h.document().root();
    imprint(&mut h, rails[0], &[legs[0], legs[1]], 0.1, 2.0);
    let o = h.apply(Operation::Transform { context: root, entities: vec![rails[0]], transform: moved(DVec3::Z * 10.0) }).unwrap();
    assert_eq!(o.links.moved.len(), 2);
    let off = h.document().link_status().off;
    assert_eq!(off.len(), 3);
    h.apply(Operation::ReseatSources { sources: off.into_iter().collect() }).unwrap();
    assert!(all_seated(&h));
    assert!(clashes(&h, &rails, &legs) < 1e-6);
}

#[test]
fn changing_the_clearance_reshapes_the_mortises() {
    let (mut h, rails, legs) = tenoned_table();
    let leg_part = part_of(&h, legs[0]);
    imprint(&mut h, rails[0], &[legs[0], legs[1]], 0.1, 2.0);
    for (body, _) in machinings_of(&h, leg_part) {
        h.apply(Operation::SetClearance { part: leg_part, occurrence: body, around: 0.2, deep: 2.5 }).unwrap();
    }
    assert!(all_seated(&h), "still in their mortises");
    // Not so deep that the two mortises of a leg meet.
    let expected = LEG * LEG * 700.0 - 2.0 * mortise_volume(0.2, 2.5);
    assert!(close(volume(&h, leg_part), expected), "{} against {expected}", volume(&h, leg_part));
    assert!(clashes(&h, &rails, &legs) < 1e-6);

    let body = machinings_of(&h, leg_part)[0].0;
    refused(h.apply(Operation::SetClearance { part: leg_part, occurrence: body, around: f64::NAN, deep: 0.0 }), Refusal::BadClearance);
}

#[test]
fn a_tenon_moved_in_its_part_reshapes_its_mortise() {
    let (mut h, rails, legs) = tenoned_table();
    let (rail_part, leg_part) = (part_of(&h, rails[0]), part_of(&h, legs[0]));
    imprint(&mut h, rails[0], &[legs[0], legs[1]], 0.1, 2.0);
    let tenon = h.document().part(rail_part).unwrap().positives().nth(1).unwrap().id;
    h.apply(Operation::TransformBodies {
        target: EntityPath::root(rails[0]),
        occurrences: vec![tenon],
        transform: moved(DVec3::Z * 4.0),
        scope: Scope::All,
    })
    .unwrap();
    assert!(all_seated(&h));
    assert!(close(volume(&h, leg_part), LEG * LEG * 700.0 - 2.0 * mortise_volume(0.1, 2.0)));
    assert!(clashes(&h, &rails, &legs) < 1e-6, "the mortise went with its tenon");
}

#[test]
fn a_tenon_changing_shape_reshapes_its_mortises() {
    let (mut h, rails, legs) = tenoned_table();
    let (rail_part, leg_part) = (part_of(&h, rails[0]), part_of(&h, legs[0]));
    imprint(&mut h, rails[0], &[legs[0], legs[1]], 0.0, 2.0);
    // One tenon made 4 mm thicker, by its definition: every rail shows it.
    let tenon = h.document().part(rail_part).unwrap().positives().nth(1).unwrap().id;
    let middle = (RAIL_W - TENON.1) / 2.0 + TENON.1 / 2.0;
    h.apply(Operation::StretchBodies {
        target: EntityPath::root(rails[0]),
        occurrences: vec![tenon],
        frame: DAffine3::IDENTITY,
        axis: DVec3::Y,
        cuts: vec![middle],
        moves: vec![0.0, 4.0],
        scope: Scope::All,
    })
    .unwrap();
    assert!(all_seated(&h), "the mortise took the new shape");
    let one = (TENON.0 + 2.0) * TENON.1 * TENON.2;
    let wider = (TENON.0 + 2.0) * (TENON.1 + 4.0) * TENON.2;
    let expected = LEG * LEG * 700.0 - one - wider;
    assert!(close(volume(&h, leg_part), expected), "{} against {expected}", volume(&h, leg_part));
    assert!(clashes(&h, &rails, &legs) < 1e-6, "the wider tenon fits");
}

#[test]
fn a_tenon_deleted_leaves_its_mortise_as_it_was() {
    let (mut h, rails, legs) = tenoned_table();
    let (rail_part, leg_part) = (part_of(&h, rails[0]), part_of(&h, legs[0]));
    imprint(&mut h, rails[0], &[legs[0], legs[1]], 0.1, 2.0);
    let before = volume(&h, leg_part);
    let tenon = h.document().part(rail_part).unwrap().positives().nth(1).unwrap().id;
    h.apply(Operation::DeleteBodies { target: EntityPath::root(rails[0]), occurrences: vec![tenon], scope: Scope::All }).unwrap();
    assert!(all_seated(&h), "the mortise keeps its place and shape");
    assert!(close(volume(&h, leg_part), before));
}

#[test]
fn a_dowel_has_a_bottom_and_a_round_cheek() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let dowel = {
        let primitive = Primitive::Cylinder { origin: DVec3::ZERO, radius: 4.0, height: 30.0 };
        h.apply(Operation::AddPrimitive { context: root, primitive, placement: moved(at(20.0, 20.0, 80.0)), material: None })
            .unwrap()
            .created[0]
    };
    let block = add_part(&mut h, at(40.0, 40.0, 100.0), DAffine3::IDENTITY);
    imprint(&mut h, dowel, &[block], 0.1, 2.0);
    let hole = std::f64::consts::PI * 4.1 * 4.1 * 22.0;
    let v = volume(&h, part_of(&h, block));
    assert!((v - (LEG_VOLUME - hole)).abs() < 1e-2, "{v} against {}", LEG_VOLUME - hole);
}

#[test]
fn several_sources_go_into_the_parts_pointed() {
    // Two dowels of one part, in a shelf and an upright: one gesture, four links, the copies
    // placed elsewhere a machining each.
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let shelf = add_part(&mut h, at(200.0, 100.0, 20.0), DAffine3::IDENTITY);
    let upright = add_part(&mut h, at(20.0, 100.0, 300.0), moved(at(200.0, 0.0, -100.0)));
    let turned = DAffine3::from_rotation_y(std::f64::consts::FRAC_PI_2);
    let dowel = {
        let primitive = Primitive::Cylinder { origin: DVec3::ZERO, radius: 4.0, height: 30.0 };
        let placement = moved(at(185.0, 30.0, 10.0)) * turned;
        h.apply(Operation::AddPrimitive { context: root, primitive, placement, material: None }).unwrap().created[0]
    };
    let other = {
        let component = part_of(&h, dowel);
        let transform = moved(at(185.0, 70.0, 10.0)) * turned;
        h.apply(Operation::PlaceOccurrence { context: root, component, transform }).unwrap().created[0]
    };
    let doc = h.document();
    let probe = doc.imprint_probe(&[vec![dowel], vec![other]], &[vec![shelf], vec![upright]]).unwrap();
    let plan = doc.imprint_plan(&probe, &skraft_kernel::run(&probe.job).unwrap()).unwrap();
    assert_eq!((plan.link_count(), plan.machining_count(), plan.by_copies()), (4, 4, 0));
    h.apply(plan.operation(0.0, 0.0)).unwrap();
    assert!(all_seated(&h));
    let hole = std::f64::consts::PI * 16.0;
    let (shelf_hole, upright_hole) = (15.0 * hole, 15.0 * hole);
    assert!((volume(&h, part_of(&h, shelf)) - (200.0 * 100.0 * 20.0 - 2.0 * shelf_hole)).abs() < 1e-2);
    assert!((volume(&h, part_of(&h, upright)) - (20.0 * 100.0 * 300.0 - 2.0 * upright_hole)).abs() < 1e-2);
}

#[test]
fn two_parts_imprint_each_other_from_their_own_solids() {
    let mut h = History::new(Document::new());
    let a = add_part(&mut h, at(100.0, 20.0, 20.0), moved(at(0.0, 40.0, 0.0)));
    let b = add_part(&mut h, at(20.0, 100.0, 20.0), moved(at(40.0, 0.0, 10.0)));
    let (pa, pb) = (part_of(&h, a), part_of(&h, b));
    let (va, vb) = (volume(&h, pa), volume(&h, pb));
    let common = 20.0 * 20.0 * 10.0;
    imprint(&mut h, a, &[b], 0.0, 0.0);
    assert!(close(vb - volume(&h, pb), common));
    // B's mortise is no part of what it imprints: it still has that volume to cut in A.
    imprint(&mut h, b, &[a], 0.0, 0.0);
    assert!(close(va - volume(&h, pa), common));
    assert!(all_seated(&h));
    let (body, c) = machinings_of(&h, pb)[0];
    h.apply(Operation::SetClearance { part: pb, occurrence: body, around: 1.0, deep: c.deep }).unwrap();
    assert!(all_seated(&h), "changed on one side, the other is seated still");
    assert!(close(va - volume(&h, pa), common));
}

#[test]
fn a_machining_reaching_only_some_copies_is_told() {
    let mut h = History::new(Document::new());
    let rail = add_part(&mut h, at(100.0, 20.0, 20.0), DAffine3::IDENTITY);
    add_body(&mut h, rail, at(100.0, 5.0, 5.0), DVec3::splat(10.0), Sign::Positive);
    let leg = add_part(&mut h, at(40.0, 40.0, 100.0), moved(at(100.0, -10.0, -40.0)));
    let root = h.document().root();
    let leg_part = part_of(&h, leg);
    h.apply(Operation::PlaceOccurrence { context: root, component: leg_part, transform: moved(at(500.0, 0.0, 0.0)) }).unwrap();
    let plan = imprint_plan(&h, rail, &[leg]);
    assert_eq!(plan.link_count(), 1);
    assert_eq!(plan.partial, vec![leg_part], "its other copy would show a mortise with no tenon");
}

#[test]
fn an_imprint_is_saved_with_how_it_is_made() {
    let (mut h, rails, legs) = tenoned_table();
    let root = h.document().root();
    imprint(&mut h, rails[0], &[legs[0], legs[1]], 0.1, 2.0);
    let read = Document::from_file(&h.document().to_file().unwrap()).unwrap();
    let p = read.part(part_of(&h, legs[0])).unwrap();
    assert_eq!(p.bodies.iter().filter(|d| d.imprint.is_some()).count(), 2);
    assert!(read.root_module().links().iter().all(|l| read.link_state(root, l) == LinkState::Seated));
    assert!(close(read.part(part_of(&h, legs[0])).unwrap().shape().volume().unwrap(), LEG * LEG * 700.0 - 2.0 * mortise_volume(0.1, 2.0)));
}

#[test]
fn the_machinings_left_by_their_last_source_can_be_taken_away() {
    let mut h = History::new(Document::new());
    let (rail, leg) = rail_and_leg(&mut h);
    let body = link(&mut h, rail, leg);
    let root = h.document().root();
    let leg_part = part_of(&h, leg);
    h.apply(Operation::Delete { context: root, entities: vec![rail] }).unwrap();
    assert!(close(volume(&h, leg_part), LEG_VOLUME - IMPRINT_VOLUME));

    // A body that is not linked is left alone, whatever it is asked.
    let (plain, _) = add_body(&mut h, leg, at(5.0, 5.0, 5.0), DVec3::splat(5.0), Sign::Negative);
    h.apply(Operation::RemoveLinked { occurrences: vec![(leg_part, body), (leg_part, plain)] }).unwrap();
    let q = h.document().part(leg_part).unwrap();
    assert!(q.child(body).is_none() && q.child(plain).is_some());
    assert!(root_links(&h).is_empty(), "its link went with it");
    assert_eq!(h.document().link_status(), LinkStatus::default());
    assert!(close(volume(&h, leg_part), LEG_VOLUME - 125.0));
    assert!(h.undo());
    assert_eq!(h.document().link_status().broken.len(), 1);
}

// ---- a part imprinted in its own copies -----------------------------------------------------

const FRAME_RAIL: f64 = 450.0 * 40.0 * 20.0 + 50.0 * 40.0 * 10.0;
const FRAME_LAP: f64 = 40.0 * 40.0 * 10.0;

/// The `ZeCadre` frame: one rail 450 × 40 × 20 with a lap 50 × 40 × 10 past its start, placed
/// four times, each turned a quarter, each lap in the next rail's end: `(h, rails)`.
fn frame() -> (History, Vec<Id>) {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let turn = |k: usize| DAffine3::from_rotation_z(std::f64::consts::FRAC_PI_2 * k as f64);
    let place = |k: usize| turn(k) * moved(at(-200.0, 200.0, 0.0));
    let first = add_part(&mut h, at(450.0, 40.0, 20.0), place(0));
    add_body(&mut h, first, at(-50.0, 0.0, 0.0), at(50.0, 40.0, 10.0), Sign::Positive);
    let part = part_of(&h, first);
    let mut rails = vec![first];
    for k in 1..4 {
        rails.push(h.apply(Operation::PlaceOccurrence { context: root, component: part, transform: place(k) }).unwrap().created[0]);
    }
    (h, rails)
}

#[test]
fn a_part_imprints_its_copies_the_way_pointed() {
    let (mut h, rails) = frame();
    let part = part_of(&h, rails[0]);
    assert!(close(volume(&h, part), FRAME_RAIL));
    assert!(copy_clash(&h, &rails) > 1000.0, "each lap runs into the next rail");

    // A rail, then the one it enters: every copy placed alike follows, the other way left out.
    let plan = imprint_plan(&h, rails[0], &[rails[1]]);
    assert_eq!((plan.link_count(), plan.machining_count()), (4, 1));
    assert_eq!(plan.by_copies(), 3);
    assert_eq!(plan.receivers(), [part]);
    assert!(plan.partial.is_empty());
    let o = h.apply(plan.operation(0.0, 0.0)).unwrap();
    assert_eq!(o.imprinted, (1, 4));
    assert!(all_seated(&h));
    assert!(rails.iter().all(|r| part_of(&h, *r) == part), "still one part");
    assert!(close(volume(&h, part), FRAME_RAIL - FRAME_LAP), "{}", volume(&h, part));
    assert!(copy_clash(&h, &rails) < 1e-6, "every lap in its housing");
    let housing = h.document().part(part).unwrap().negatives().next().unwrap().placement;
    assert!((housing.translation - at(400.0, 0.0, 0.0)).length() < 1e-9, "at the far end: {housing:?}");

    // Done, both ways.
    assert_eq!(imprint_plan(&h, rails[0], &[rails[1]]).link_count(), 0);
    assert_eq!(imprint_plan(&h, rails[1], &[rails[0]]).link_count(), 0);

    // The other order is the other way: the next rail cuts the lap.
    assert!(h.undo());
    let plan = imprint_plan(&h, rails[1], &[rails[0]]);
    assert_eq!((plan.link_count(), plan.machining_count()), (4, 1));
    h.apply(plan.operation(0.0, 0.0)).unwrap();
    let cut = h.document().part(part).unwrap().negatives().next().unwrap().placement;
    assert!(!cut.abs_diff_eq(housing, 1e-6));
}

#[test]
fn one_copy_of_a_self_imprinted_frame_moved_cannot_be_replaced() {
    let (mut h, rails) = frame();
    let root = h.document().root();
    imprint(&mut h, rails[0], &[rails[1]], 0.0, 0.0);

    // Every rail moved alike: nothing follows, nothing off.
    let o = h.apply(Operation::Transform { context: root, entities: rails.clone(), transform: moved(DVec3::Z * 5.0) }).unwrap();
    assert!(o.links.moved.is_empty());
    assert!(h.document().link_status().off.is_empty());
    assert!(copy_clash(&h, &rails) < 1e-6);

    // One alone: the housing follows in every copy, its own too, so the three others are off.
    // No place seats them all (the cycle never closes): « Replacer » moves those it seats and
    // tells the others, left where they were.
    let o = h.apply(Operation::Transform { context: root, entities: vec![rails[0]], transform: moved(DVec3::Z * 5.0) }).unwrap();
    assert_eq!(o.links.moved.len(), 1);
    let off = h.document().link_status().off;
    assert_eq!(off.len(), 3);
    let before: Vec<DAffine3> = rails.iter().map(|r| h.document().resolve(&EntityPath::root(*r)).unwrap().transform).collect();
    let o = h.apply(Operation::ReseatSources { sources: off.into_iter().collect() }).unwrap();
    let Some(Warning::NotReseated { names, .. }) = o.warning else { panic!("{:?}", o.warning) };
    let off = h.document().link_status().off;
    assert_eq!(names.len(), off.len(), "each source still off is told");
    for (k, r) in rails.iter().enumerate() {
        let t = h.document().resolve(&EntityPath::root(*r)).unwrap().transform;
        let told = off.iter().any(|s| s.occurrence == *r);
        assert!(!told || t == before[k], "a source told stays where it was");
    }
}

#[test]
fn one_copy_of_a_self_imprinted_frame_moved_in_its_plane_brings_the_others_round() {
    let (mut h, rails) = frame();
    let root = h.document().root();
    imprint(&mut h, rails[0], &[rails[1]], 0.0, 0.0);
    let o = h.apply(Operation::Transform { context: root, entities: vec![rails[0]], transform: moved(at(0.0, -30.0, 0.0)) }).unwrap();
    assert_eq!(o.links.moved.len(), 1);
    let off = h.document().link_status().off;
    assert_eq!(off.len(), 3);

    // Each placed once the rail it enters is where it stays: the frame closes, smaller.
    let o = h.apply(Operation::ReseatSources { sources: off.into_iter().collect() }).unwrap();
    assert!(o.warning.is_none(), "{:?}", o.warning);
    assert!(all_seated(&h));
    assert!(copy_clash(&h, &rails) < 1e-6);
    let first = h.document().resolve(&EntityPath::root(rails[0])).unwrap().transform;
    assert_eq!(first.translation, at(-200.0, 170.0, 0.0), "the rail moved stays");
    assert!(h.undo());
    assert_eq!(h.document().link_status().off.len(), 3);
}

/// The most material two different rails share.
fn copy_clash(h: &History, rails: &[Id]) -> f64 {
    let mut most: f64 = 0.0;
    for (i, a) in rails.iter().enumerate() {
        for b in &rails[i + 1..] {
            most = most.max(clashes(h, &[*a], &[*b]));
        }
    }
    most
}

/// A shelf between two legs of one part, the second mirrored, imprinted in both: one body in the
/// legs' definition, a link per leg.
fn shelf_between_mirrored_legs(h: &mut History) -> (Id, Id, Id) {
    let root = h.document().root();
    let leg = add_part(h, at(20.0, 100.0, 100.0), DAffine3::IDENTITY);
    let mirror = moved(at(140.0, 0.0, 0.0)) * DAffine3::from_scale(at(-1.0, 1.0, 1.0));
    let leg2 = h.apply(Operation::PlaceOccurrence { context: root, component: part_of(h, leg), transform: mirror }).unwrap().created[0];
    let shelf = add_part(h, at(120.0, 80.0, 10.0), moved(at(10.0, 10.0, 40.0)));
    h.apply(Operation::Imprint { context: root, pairs: vec![pair(shelf, leg), pair(shelf, leg2)], around: 0.0, deep: 0.0 }).unwrap();
    (leg, leg2, shelf)
}

#[test]
fn a_stretch_across_mirrored_legs_keeps_each_link_seated() {
    let mut h = History::new(Document::new());
    let (leg, leg2, shelf) = shelf_between_mirrored_legs(&mut h);
    assert_eq!(states(&h), vec![LinkState::Seated, LinkState::Seated]);
    let leg_part = part_of(&h, leg);
    assert_eq!(h.document().part(leg_part).unwrap().negatives().count(), 1, "one body for both legs");

    // The legs brought 30 closer, the shelf shortened with them.
    h.apply(Operation::Stretch {
        context: vec![],
        occurrences: vec![leg, leg2, shelf],
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![70.0],
        moves: vec![0.0, -30.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    assert_eq!(states(&h), vec![LinkState::Seated, LinkState::Seated]);
    assert!(close(volume(&h, leg_part), 20.0 * 100.0 * 100.0 - 10.0 * 80.0 * 10.0), "{}", volume(&h, leg_part));
}

#[test]
fn a_stretch_making_the_legs_taller_carries_the_mortise_past_their_old_top() {
    let mut h = History::new(Document::new());
    let (leg, leg2, shelf) = shelf_between_mirrored_legs(&mut h);
    let leg_part = part_of(&h, leg);

    // Cut under the shelf, the top raised by 100: the shelf ends above the legs' old top.
    h.apply(Operation::Stretch {
        context: vec![],
        occurrences: vec![leg, leg2, shelf],
        frame: DAffine3::IDENTITY,
        axis: DVec3::Z,
        cuts: vec![30.0],
        moves: vec![0.0, 100.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    assert_eq!(states(&h), vec![LinkState::Seated, LinkState::Seated]);
    let mortise = h.document().part(leg_part).unwrap().negatives().next().unwrap().placement;
    assert!((mortise.translation - at(10.0, 10.0, 140.0)).length() < 1e-9, "where the shelf now is: {mortise:?}");
    assert!(close(volume(&h, leg_part), 20.0 * 100.0 * 200.0 - 10.0 * 80.0 * 10.0), "{}", volume(&h, leg_part));
}

#[test]
fn a_shelf_made_unique_by_a_stretch_reshapes_its_mortise() {
    let mut h = History::new(Document::new());
    let (leg, leg2, shelf) = shelf_between_mirrored_legs(&mut h);
    let root = h.document().root();
    let shelf_part = part_of(&h, shelf);
    let other = h
        .apply(Operation::PlaceOccurrence { context: root, component: shelf_part, transform: moved(at(10.0, 10.0, 70.0)) })
        .unwrap()
        .created[0];
    h.apply(Operation::Imprint { context: root, pairs: vec![pair(other, leg), pair(other, leg2)], around: 0.0, deep: 0.0 }).unwrap();
    let leg_part = part_of(&h, leg);
    let full = 20.0 * 100.0 * 100.0;
    assert!(close(volume(&h, leg_part), full - 2.0 * 10.0 * 80.0 * 10.0));

    // The lower shelf alone made narrower, as a part of its own: 80 deep down to 50.
    h.apply(Operation::Stretch {
        context: vec![],
        occurrences: vec![shelf],
        frame: DAffine3::IDENTITY,
        axis: DVec3::Y,
        cuts: vec![50.0],
        moves: vec![0.0, -30.0],
        scope: Scope::This,
        cutters: None,
    })
    .unwrap();
    assert_ne!(part_of(&h, shelf), shelf_part, "made unique");
    assert_eq!(states(&h), vec![LinkState::Seated; 4]);
    assert!(close(volume(&h, leg_part), full - 10.0 * 50.0 * 10.0 - 10.0 * 80.0 * 10.0), "{}", volume(&h, leg_part));
}

#[test]
fn a_stretch_moving_the_shelf_across_mirrored_legs_records_what_it_applies() {
    let mut h = History::new(Document::new());
    let (leg, leg2, shelf) = shelf_between_mirrored_legs(&mut h);
    let leg_part = part_of(&h, leg);

    // The left side brought 30 closer: the shelf shortened and moved, the legs one each way.
    h.apply(Operation::Stretch {
        context: vec![],
        occurrences: vec![leg, leg2, shelf],
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![70.0],
        moves: vec![30.0, 0.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    assert_eq!(states(&h), vec![LinkState::Seated, LinkState::Seated]);
    assert!(close(volume(&h, leg_part), 20.0 * 100.0 * 100.0 - 10.0 * 80.0 * 10.0), "{}", volume(&h, leg_part));
}
