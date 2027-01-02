//! The tests of the sheet, a file for each one of `sheet/` they check; here, what they share.

use skraft_model::kernel::{Job, JobId, JobResult, KernelService};
use skraft_model::{Border, Document, Place, drawing::Occurrence};

use super::*;

mod dimensions;
mod extent;
mod fields;
mod grips;
mod moving;
mod paint;
mod pictures;
mod repaper;
mod scale;
mod snap;
mod stage;
mod views;

/// No kernel: these sheets hold no solid.
struct NoKernel;

impl KernelService for NoKernel {
    fn submit(&mut self, _: JobId, _: Job) {}
    fn poll(&mut self) -> Vec<(JobId, JobResult)> {
        Vec::new()
    }
}

/// An A4 sheet holding a composition — a 40 × 20 rectangle left of its origin and a line — placed
/// at 10 mm from the paper's bottom right corner.
fn sheet_with_a_composition() -> (Editor, Id, Id) {
    let mut e = Editor::new(Document::new(), Box::new(NoKernel));
    let sheet = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A4 }).unwrap().unwrap().sheet.unwrap();
    let to = Container::Sheet(sheet);
    let mut add = |element| e.apply(Operation::AddElement { to, anchor: None, element }).unwrap().unwrap().element.unwrap();
    let rect = add(ElementKind::Rect { min: DVec2::new(-40.0, 0.0), max: DVec2::new(0.0, 20.0) });
    let line = add(ElementKind::Line { from: DVec2::new(-40.0, 10.0), to: DVec2::new(0.0, 10.0) });
    let group = Operation::GroupElements { elements: vec![rect, line], name: Some("Cartouche".into()) };
    let i = e.apply(group).unwrap().unwrap().element.unwrap();
    let composition = e.document().drawing().element(i).unwrap().kind.occurrence().unwrap().composition;
    let kind = ElementKind::Occurrence(Occurrence::new(composition, Place::at(DVec2::new(287.0, 10.0))));
    e.apply(Operation::SetElement { element: i, kind }).unwrap();
    e.apply(Operation::SetAnchor { element: i, anchor: Some(PaperAnchor::BottomRight) }).unwrap();
    (e, sheet, i)
}

/// Issue #34: a board 200 × 50 × 18, its top front edge rounded 3, its top back edge
/// chamfered 4, turned a quarter about z; on an A3 sheet, its views looking along `forwards`.
fn rounded_board_views(forwards: &[(DVec3, DVec3)]) -> (Editor, Vec<Id>) {
    use skraft_model::kernel::names::Blend;
    let mut h = skraft_model::History::new(Document::new());
    let root = h.document().root();
    let primitive = skraft_model::Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(200.0, 50.0, 18.0) };
    let b =
        h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap().created[0];
    let target = skraft_model::EntityPath::root(b);
    for (blend, size, pick) in [(Blend::Round, 3.0, DVec3::new(100.0, 0.0, 18.0)), (Blend::Chamfer, 4.0, DVec3::new(100.0, 50.0, 18.0))] {
        let bodies = h.document().resolve_part(&target).unwrap().1.children.iter().map(|b| b.id).collect();
        let op =
            Operation::Blend { target: target.clone(), occurrences: bodies, blend, size, picks: vec![pick], scope: Default::default() };
        h.apply(op).unwrap();
    }
    let turn = DAffine3::from_rotation_z(std::f64::consts::FRAC_PI_2);
    h.apply(Operation::Transform { context: root, entities: vec![b], transform: turn }).unwrap();
    let hold = skraft_kernel::Held::default();
    let mut e = Editor::new(h.document().clone(), Box::new(hold.clone()));
    hold.settle(|| e.poll());
    let sheet = e.apply(Operation::AddPresentation { name: None, paper: Some(Paper::A3) }).unwrap().unwrap().sheet.unwrap();
    let mut views = Vec::new();
    for (k, (forward, up)) in forwards.iter().enumerate() {
        let look = skraft_model::Look::Camera { forward: *forward, up: *up, perspective: None };
        let at = DVec2::new(100.0 + 150.0 * k as f64, 150.0);
        let kind = ViewKind::Base { subject: skraft_model::Subject::Model, look, scale: 1.0, at };
        let element = ElementKind::View(View {
            name: format!("V{k}"),
            kind,
            style: ViewStyle::Lines,
            crop: None,
            transparent: false,
            tangent_edges: Default::default(),
            centre_lines: false,
            explode: DVec3::ZERO,
            margin: 0.0,
            border: None,
            size: None,
        });
        views
            .push(e.apply(Operation::AddElement { to: Container::Sheet(sheet), anchor: None, element }).unwrap().unwrap().element.unwrap());
    }
    (e, views)
}
