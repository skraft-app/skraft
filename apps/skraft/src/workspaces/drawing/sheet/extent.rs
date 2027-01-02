//! What the elements of a sheet cover (docs/ui/drawing.md#turning-an-element).

use super::*;

/// What something drawn covers, measured alike in any axes: discs, a point's without a radius. A
/// box would grow as it turns, and a composition's with it.
#[derive(Clone, Debug, Default)]
pub(super) struct Extent(pub(super) Vec<(DVec2, f64)>);

impl Extent {
    pub(super) fn boxed((lo, hi): (DVec2, DVec2)) -> Self {
        Self::points(skraft_model::corners_through(DAffine2::IDENTITY, (lo, hi)))
    }

    pub(super) fn points(points: impl IntoIterator<Item = DVec2>) -> Self {
        Extent(points.into_iter().map(|q| (q, 0.0)).collect())
    }

    pub(super) fn disc(center: DVec2, radius: f64) -> Self {
        Extent(vec![(center, radius)])
    }

    /// A line's, a circle's, the box `bounds` of any other figure.
    pub(super) fn of_figure(kind: &ElementKind, bounds: (DVec2, DVec2)) -> Self {
        match kind {
            ElementKind::Line { from, to } => Self::points([*from, *to]),
            ElementKind::Circle { center, radius } => Self::disc(*center, *radius),
            _ => Self::boxed(bounds),
        }
    }

    /// The upright box around it taken by `t`, which keeps the lengths.
    pub(super) fn through(&self, t: DAffine2) -> Option<(DVec2, DVec2)> {
        let of = |(q, r): &(DVec2, f64)| {
            let q = t.transform_point2(*q);
            (q - DVec2::splat(*r), q + DVec2::splat(*r))
        };
        self.0.iter().map(of).reduce(around)
    }
}

/// What the bubble of `mark` covers, its view's marks counted from `origin`.
pub(super) fn mark_extent(origin: DVec2, mark: &skraft_model::PartMark) -> Extent {
    let (at, half) = (origin + mark.at, mark.size / 2.0);
    if mark.round { Extent::disc(at, half.x) } else { Extent::boxed((at - half, at + half)) }
}

/// What `el` covers, in its own axes; an occurrence nothing of its own.
pub(super) fn extent_of(
    ctx: &egui::Context,
    e: &Editor,
    views: &mut ViewsCache,
    el: &skraft_model::Element,
    projection: Projection,
) -> Option<Extent> {
    Some(Extent::boxed(match &el.kind {
        ElementKind::Rect { min, max } | ElementKind::Image { min, max, .. } => (*min, *max),
        kind @ (ElementKind::Line { .. } | ElementKind::Circle { .. }) => return Some(Extent::of_figure(kind, Default::default())),
        ElementKind::Text { at, text, size, by } => {
            let longest = text.lines().max_by_key(|l| l.chars().count()).unwrap_or("x");
            let width = text_width(longest, *size);
            let rows = text.lines().count().max(1) as f64;
            let size = DVec2::new(width, rows * size * LINE_STEP_EM);
            let lo = *at - by.of_box(DVec2::ZERO, size);
            (lo, lo + size)
        }
        ElementKind::View(_) => view_frame(e, &e.document().drawing().resolve_as(el.id, projection)?),
        ElementKind::Dimension(dim) => return Some(Extent::points(dim_shape(e, dim, projection)?.points())),
        ElementKind::PartsTable(t) => views.table(ctx, e, e.document().drawing(), t).bounds(t),
        ElementKind::Marks(m) => {
            let marks = views.marks(e, e.document().drawing(), m, projection)?;
            return Some(Extent(marks.marks.iter().flat_map(|x| mark_extent(marks.origin, x).0).collect()));
        }
        ElementKind::Occurrence(_) => return None,
    }))
}

/// The box around both.
pub(super) fn around(a: (DVec2, DVec2), b: (DVec2, DVec2)) -> (DVec2, DVec2) {
    (a.0.min(b.0), a.1.max(b.1))
}

/// The box on its sheet of what `shown` shows.
pub(super) fn shown_box(
    ctx: &egui::Context,
    e: &Editor,
    views: &mut ViewsCache,
    shown: &skraft_model::drawing::Placed,
) -> Option<(DVec2, DVec2)> {
    extent_of(ctx, e, views, shown.element, shown.projection)?.through(shown.transform)
}

/// Is `p` in the convex `quad`, drawn clockwise on screen?
pub(super) fn encloses(quad: &[egui::Pos2; 4], p: egui::Pos2) -> bool {
    (0..4).all(|k| {
        let (a, b) = (quad[k], quad[(k + 1) % 4]);
        (b - a).rot90().dot(p - a) <= 0.0
    })
}
