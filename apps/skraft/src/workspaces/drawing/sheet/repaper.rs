//! A sheet given another paper, what it holds put back on it (docs/ui/drawing.md#changing-the-paper).

use super::*;

/// How near two elements touch (paper millimetres): a table drawn line by line holds together.
const TOUCH_MM: f64 = 0.01;

/// A stretch of the paper along one axis: its low and high ends.
type Span = (f64, f64);

/// A box on the sheet: its bottom left and top right corners.
type Bounds = (DVec2, DVec2);

/// Elements that move together, and the box that places them on the sheet.
struct Block {
    ids: Vec<Id>,
    bounds: Bounds,
}

/// An element with what it carries, before those that hold together are joined.
struct Piece {
    block: Block,
    /// The point of the paper it is held to: the model moves it.
    anchor: Option<PaperAnchor>,
    /// Drawn freely (a line, a box, a text, an image), not a view, a parts list or a composition.
    drawn: bool,
    /// A rectangle: it holds what is inside it.
    holds: bool,
}

impl Piece {
    /// Do they move together: two drawings that touch, a table drawn line by line; or a rectangle and
    /// what it holds. Views that only overlap do not: a smaller paper makes some overlap, and they
    /// must come apart again on a larger one.
    fn tied(&self, other: &Piece) -> bool {
        let (a, b) = (self.block.bounds, other.block.bounds);
        let touch = (a.0 - TOUCH_MM).cmple(b.1).all() && (b.0 - TOUCH_MM).cmple(a.1).all();
        (self.drawn && other.drawn && touch) || (self.holds && inside(b, a)) || (other.holds && inside(a, b))
    }
}

/// Is box `b` in box `of`?
fn inside(b: Bounds, of: Bounds) -> bool {
    (of.0 - TOUCH_MM).cmple(b.0).all() && b.1.cmple(of.1 + TOUCH_MM).all()
}

/// Where the low end of `block` goes when the room it lies in becomes `to`, on a paper `papers.0`
/// long that becomes `papers.1`: it keeps its share of what the room leaves free around it — flush
/// with a side or centred, it stays so. Past a side of the room, it keeps its distance to that side.
/// On the paper before, it stays on it if it can.
fn along(block: Span, from: Span, to: Span, papers: (f64, f64)) -> f64 {
    let size = block.1 - block.0;
    let free = |r: Span| r.1 - r.0 - size;
    // Larger than the room, both are negative: the share holds as well, and comes back.
    let share = if free(from).abs() < 1e-6 { 0.5 } else { (block.0 - from.0) / free(from) };
    let at = if share < -1e-9 {
        block.0 - from.0 + to.0
    } else if share > 1.0 + 1e-9 {
        block.0 - from.1 + to.1
    } else {
        to.0 + share * free(to)
    };
    let was_on = block.0 >= -1e-9 && block.1 <= papers.0 + 1e-9;
    if was_on && size <= papers.1 { at.clamp(0.0, papers.1 - size) } else { at }
}

/// What moves together right on sheet `sheet`. A view goes with those projected from it, placed by
/// their frames alone: its marks and its dimensions follow without a say, so that a view in the
/// middle stays there. A parts list has a place of its own. What is anchored is left out, but a
/// rectangle's anchor is given with what it holds. What shows nothing is left out.
fn blocks(ctx: &egui::Context, e: &Editor, sheet: Id) -> Vec<(Block, Option<PaperAnchor>)> {
    let d = e.document().drawing();
    let mut views = ViewsCache::default();
    let mut pieces: HashMap<Id, Piece> = HashMap::new();
    for shown in d.placed(sheet) {
        let id = shown.top();
        let Some(skraft_model::Element { kind, anchor, .. }) = d.element(id) else { continue };
        if matches!(kind, ElementKind::Dimension(_) | ElementKind::Marks(_)) {
            continue;
        }
        let Some(bounds) = shown_box(ctx, e, &mut views, &shown) else { continue };
        let root = std::iter::successors(Some(id), |id| d.element(*id)?.kind.carried_by()).last().unwrap_or(id);
        let piece = pieces.entry(root).or_insert_with(|| Piece {
            block: Block { ids: Vec::new(), bounds },
            anchor: None,
            drawn: !matches!(kind, ElementKind::View(_) | ElementKind::PartsTable(_) | ElementKind::Occurrence(_)),
            holds: matches!(kind, ElementKind::Rect { .. }),
        });
        piece.block.ids.push(id);
        piece.anchor = piece.anchor.or(*anchor);
        piece.block.bounds = around(piece.block.bounds, bounds);
    }
    // Those tied, directly or through others.
    let (held, mut left): (Vec<Piece>, Vec<Piece>) = pieces.into_values().partition(|p| p.anchor.is_some());
    let mut out = Vec::new();
    while let Some(first) = left.pop() {
        let mut group = vec![first];
        let mut k = 0;
        while k < group.len() {
            let (tied, apart): (Vec<_>, Vec<_>) = left.into_iter().partition(|p| p.tied(&group[k]));
            left = apart;
            group.extend(tied);
            k += 1;
        }
        // The smallest anchored rectangle around one of them.
        let holders = held.iter().filter(|h| h.holds && group.iter().any(|p| inside(p.block.bounds, h.block.bounds)));
        let area = |h: &&Piece| (h.block.bounds.1 - h.block.bounds.0).element_product();
        let by = holders.min_by(|a, b| area(a).total_cmp(&area(b))).and_then(|h| h.anchor);
        let block = group.into_iter().map(|p| p.block).reduce(|mut a, b| {
            a.ids.extend(b.ids);
            Block { ids: a.ids, bounds: around(a.bounds, b.bounds) }
        });
        out.extend(block.map(|b| (b, by)));
    }
    out
}

/// Sheet `sheet` on `paper`, in one step: what it holds keeps its place on it, its sizes and its
/// scales unchanged. What is anchored follows by itself ([`Operation::SetSheet`]).
pub fn set_paper(ctx: &egui::Context, e: &Editor, sheet: &Sheet, paper: Paper) -> Operation {
    let d = e.document().drawing();
    let mut ops = vec![Operation::SetSheet { sheet: sheet.id, name: sheet.name.clone(), paper, grid: sheet.grid, border: sheet.border }];
    // Inside the border, when there is one.
    let margin = DVec2::splat(sheet.border.map_or(0.0, |b| b.margin));
    let (was, is) = (sheet.paper.size(), paper.size());
    for (Block { ids, bounds: (lo, hi) }, by) in blocks(ctx, e, sheet.id) {
        let to = |k: usize| along((lo[k], hi[k]), (margin[k], was[k] - margin[k]), (margin[k], is[k] - margin[k]), (was[k], is[k]));
        let offset = by.map_or_else(|| DVec2::new(to(0), to(1)) - lo, |a| a.on(paper) - a.on(sheet.paper));
        ops.extend(moves(d, &ids, offset, &HashMap::new()).into_iter().map(|(element, kind)| Operation::SetElement { element, kind }));
    }
    Operation::Batch(ops)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_keeps_its_share_of_the_free_room() {
        let (a4, a3) = ((0.0, 297.0), (0.0, 420.0));
        let to_a3 = |block| along(block, a4, a3, (297.0, 420.0));
        assert_eq!(to_a3((0.0, 97.0)), 0.0, "flush with the low side");
        assert!((to_a3((200.0, 297.0)) - 323.0).abs() < 1e-9, "with the high one");
        assert!((to_a3((100.0, 197.0)) - 161.5).abs() < 1e-9, "centred");
        assert_eq!(to_a3((-20.0, -10.0)), -20.0, "off the paper: as far from it");
        assert!((to_a3((300.0, 310.0)) - 423.0).abs() < 1e-9);
        // Too large for the smaller paper, it comes back where it was.
        let small = along((20.0, 400.0), a3, a4, (420.0, 297.0));
        assert!((along((small, small + 380.0), a4, a3, (297.0, 420.0)) - 20.0).abs() < 1e-9);
        // In the margin outside the border: as far from the border.
        let (room, smaller) = ((10.0, 410.0), (10.0, 287.0));
        assert!((along((412.0, 418.0), room, smaller, (420.0, 297.0)) - 289.0).abs() < 1e-9);
        // A long one past the low side stays on the paper.
        assert!(along((5.0, 300.0), room, smaller, (420.0, 297.0)) <= 2.0);
    }
}
