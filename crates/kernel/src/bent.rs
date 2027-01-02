//! A bent sheet laid flat: its thickness, and the size of the sheet it is bent from
//! (docs/ui/parts-list.md#bent-parts).

use std::collections::{HashMap, VecDeque};

use glam::{DMat3, DVec2, DVec3};
use serde::{Deserialize, Serialize};

use crate::Mesh;
use crate::skins::Skins;

/// A bent sheet, as its shape tells.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bent {
    /// The sheet's thickness (mm).
    pub thickness: f64,
    /// The sheet laid flat; none when it is not bent one way about parallel lines (a cone, a
    /// shell), or closes on itself (a tube).
    pub flat: Option<Flat>,
}

/// A bent sheet laid flat, in one sheet: what is in the middle of its thickness keeps its length.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Flat {
    /// The direction of the lines it is bent about (unit).
    pub axis: DVec3,
    /// Where its outer side faces on the whole, square to them (unit).
    pub normal: DVec3,
    /// Its size across them, developed (mm).
    pub developed: f64,
    /// Its size along them (mm).
    pub along: f64,
    /// By how much it turns from one end to the other (radians): none for an S.
    pub turn: f64,
}

/// Which of a part's axes (0 red, 1 green, 2 blue) its length, its width and its thickness lie
/// along, a bent one read laid flat: what the parts list, the cutting diagrams and « Réorienter »
/// tell of it (docs/ui/parts-list.md#bent-parts). Its front is the side turned to its
/// thickness's axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lie {
    pub length: usize,
    pub width: usize,
    pub thickness: usize,
}

impl Lie {
    /// A part that is not bent: its box, by its three axes.
    pub const STRAIGHT: Lie = Lie { length: 0, width: 1, thickness: 2 };

    /// The axes a swap of length and width gives: red goes along the width, clockwise seen from the
    /// front, or the other way `reversed`. About blue, unless it is a bent part's width.
    pub fn swapped(self, reversed: bool) -> DMat3 {
        let about = if self.width == 1 { 2 } else { 1 };
        let (x, k) = (DVec3::X, DVec3::AXES[about]);
        let red = if reversed { k.cross(x) } else { -k.cross(x) };
        let mut cols = [k; 3];
        cols[0] = red;
        // The third is where the turn takes the width's axis.
        cols[self.width] = if reversed { k.cross(DVec3::AXES[self.width]) } else { -k.cross(DVec3::AXES[self.width]) };
        DMat3::from_cols(cols[0], cols[1], cols[2])
    }
}

/// By how much more a bent sheet must face an axis to be taken as facing it rather than the one
/// before, blue first, then green: an even corner faces two alike.
const FACING: f64 = 1.01;

impl Flat {
    /// How the part lies, by its axes alone, whatever its sizes: bent about its red axis, its
    /// length is along the bend; else it is the developed size. The nearest axes tell for a bend
    /// askew to them.
    pub fn lie(&self) -> Lie {
        let bend = self.axis.abs().max_position();
        let faces = self.normal.abs();
        let [first, second] = [[2, 1], [2, 0], [1, 0]][bend];
        let thickness = if faces[second] > FACING * faces[first] { second } else { first };
        let other = 3 - bend - thickness;
        let [length, width] = if bend == 0 { [bend, other] } else { [other, bend] };
        Lie { length, width, thickness }
    }

    /// Does the part's length run along the bend's lines, its width then developed?
    pub fn length_along_bend(&self) -> bool {
        self.axis.abs().max_position() == 0
    }

    /// The same in other axes, `into` going from the part's to them.
    pub fn seen_in(&self, into: DMat3) -> Flat {
        let to = |v: DVec3| (into * v).normalize_or(v);
        Flat { axis: to(self.axis), normal: to(self.normal), ..*self }
    }
}

impl Bent {
    /// The length, width and thickness of the sheet laid flat, by the part's axes ([`Flat::lie`]).
    pub fn size(&self) -> Option<[f64; 3]> {
        self.layer_size(1)
    }

    /// The length, width and thickness of what each of `layers` glued up over one another is cut
    /// to, all as long as the longest, the farthest out: at the middle of the whole, those outside
    /// it would be short.
    pub fn layer_size(&self, layers: u32) -> Option<[f64; 3]> {
        let f = self.flat?;
        let thickness = self.thickness / f64::from(layers.max(1));
        let developed = f.developed + f.turn * (self.thickness - thickness) / 2.0;
        let [l, w] = if f.length_along_bend() { [f.along, developed] } else { [developed, f.along] };
        Some([l, w, thickness])
    }
}

/// A bent sheet's section across its bend, and where each point of it goes laid flat.
pub(crate) struct Section {
    pub axis: DVec3,
    x: DVec3,
    y: DVec3,
    points: Vec<Point>,
    /// Its two sides, each stretch once.
    arcs: Vec<Arc2>,
    /// The arcs near each square of the section as wide as the sheet is thick.
    near: HashMap<[i64; 2], Vec<usize>>,
    pub thickness: f64,
    /// Its ends, along the middle of the thickness and along the axis.
    pub across: [f64; 2],
    pub along: [f64; 2],
}

/// Where a point of a bent sheet goes.
pub(crate) struct Place {
    /// Along the middle of the thickness, developed.
    pub at: f64,
    /// Along the bend's axis.
    pub along: f64,
    /// Under the outer side ([`Skins::side`]).
    pub depth: f64,
    /// The sheet's outward normal there, on that side.
    pub normal: DVec3,
}

/// How far from square to the bend's lines a skin's normal may be.
const SQUARE: f64 = 1e-3;
/// How far apart (mm) two ways round a skin may give a point's place: past it, it closes on itself.
const SAME_PLACE: f64 = 0.05;
/// From how many points of each piece of a skin the other skin is looked for.
const SAMPLES: usize = 24;

/// The least a stretch the section is kept by measures, a share of the thickness.
const STRETCH: f64 = 0.02;

/// A stretch of a skin's section: its ends, with their normals.
struct Arc2 {
    ends: [usize; 2],
    turn: f64,
}

/// A point of a skin's section.
struct Point {
    p: DVec2,
    n: DVec2,
    /// On the side taken for the outer one.
    outer: bool,
    /// Its place along the middle of the thickness, from its piece's own start.
    at: f64,
    piece: usize,
}

impl Mesh {
    /// The bent sheet this mesh is; none when it is none ([`Mesh::bent_skins`]).
    ///
    /// Read on the mesh's vertices, which lie on the exact surfaces, joined by arcs through them
    /// and their normals: exact for flats and cylinders, to the third order for a free curve.
    pub fn bent(&self) -> Option<Bent> {
        let skins = self.skins()?;
        let rough = Bent { thickness: skins.thickness, flat: None };
        Some(self.laid_flat(&skins).unwrap_or(rough))
    }

    fn laid_flat(&self, skins: &Skins) -> Option<Bent> {
        let s = self.section(skins)?;
        let size = |[lo, hi]: [f64; 2]| hi - lo;
        let flat = Flat { axis: s.axis, normal: self.facing(skins), developed: size(s.across), along: size(s.along), turn: s.turn() };
        Some(Bent { thickness: s.thickness, flat: Some(flat) })
    }

    /// Where the outer side of these skins faces on the whole (unit; zero when all around).
    pub(crate) fn facing(&self, skins: &Skins) -> DVec3 {
        let outer = self.tri_face.iter().enumerate().filter(|(_, f)| skins.side.get(f) == Some(&true));
        let turned = outer.map(|(t, _)| {
            let [(a, _), (b, _), (c, _)] = self.corners(t);
            (b - a).cross(c - a)
        });
        turned.sum::<DVec3>().normalize_or_zero()
    }

    /// The section of the bent sheet of these skins, laid out along the middle of its thickness;
    /// none when it cannot be laid flat.
    pub(crate) fn section(&self, skins: &Skins) -> Option<Section> {
        let axis = self.bend_axis(skins)?;
        // The section's plane.
        let x = axis.any_orthonormal_vector();
        let y = axis.cross(x);
        let flat = |v: DVec3| DVec2::new(v.dot(x), v.dot(y));

        // The skins' points in the section, and the stretches joining them: one point per side
        // and place, whatever its height.
        let mut points: Vec<Point> = Vec::new();
        let mut known: HashMap<(bool, [i64; 2]), usize> = HashMap::new();
        let mut arcs: HashMap<[usize; 2], f64> = HashMap::new();
        for (t, f) in self.tri_face.iter().enumerate() {
            let Some(&outer) = skins.side.get(f) else { continue };
            let ids = self.corners(t).map(|(p, n)| {
                let (p, n) = (flat(p), flat(n).normalize_or_zero());
                *known.entry((outer, (p * 1e3).round().as_i64vec2().to_array())).or_insert_with(|| {
                    points.push(Point { p, n, outer, at: 0.0, piece: usize::MAX });
                    points.len() - 1
                })
            });
            for (a, b) in [(ids[0], ids[1]), (ids[1], ids[2]), (ids[2], ids[0])] {
                if a != b {
                    arcs.entry([a.min(b), a.max(b)]).or_insert_with(|| points[a.min(b)].n.angle_to(points[a.max(b)].n));
                }
            }
        }
        let arcs: Vec<Arc2> = arcs.into_iter().map(|(ends, turn)| Arc2 { ends, turn }).collect();
        let half = 0.5 * exact_thickness(&points, &arcs, skins.thickness)?;

        // Each piece laid out from one of its points.
        let mut next: Vec<Vec<(usize, f64)>> = vec![Vec::new(); points.len()];
        for arc in &arcs {
            let [a, b] = arc.ends;
            let d = step(&points[a], &points[b], arc.turn, half);
            next[a].push((b, d));
            next[b].push((a, -d));
        }
        let mut pieces = 0;
        for start in 0..points.len() {
            if points[start].piece != usize::MAX {
                continue;
            }
            points[start].piece = pieces;
            let mut queue = VecDeque::from([start]);
            while let Some(a) = queue.pop_front() {
                for &(b, d) in &next[a] {
                    let at = points[a].at + d;
                    if points[b].piece == usize::MAX {
                        (points[b].piece, points[b].at) = (pieces, at);
                        queue.push_back(b);
                    } else if (points[b].at - at).abs() > SAME_PLACE {
                        return None;
                    }
                }
            }
            pieces += 1;
        }

        // The pieces put in place by what they have across: a skin cut through by a groove goes
        // on past it.
        let mut links: Vec<Vec<(usize, f64)>> = vec![Vec::new(); pieces];
        for piece in 0..pieces {
            let of: Vec<&Point> = points.iter().filter(|p| p.piece == piece).collect();
            for p in of.iter().step_by(of.len().div_ceil(SAMPLES)) {
                if let Some((_, q)) = across(&points, &arcs, p, 2.0 * half) {
                    let at = points[q.a].at + step(&points[q.a], &points[q.b], q.turn, half) * q.share;
                    let other = points[q.a].piece;
                    links[piece].push((other, p.at - at));
                    links[other].push((piece, at - p.at));
                }
            }
        }
        let mut offset: Vec<Option<f64>> = vec![None; pieces];
        *offset.first_mut()? = Some(0.0);
        let mut queue = VecDeque::from([0]);
        while let Some(a) = queue.pop_front() {
            let from = offset[a]?;
            for &(b, d) in &links[a] {
                match offset[b] {
                    Some(known) if (known - from - d).abs() > SAME_PLACE => return None,
                    Some(_) => {}
                    None => {
                        offset[b] = Some(from + d);
                        queue.push_back(b);
                    }
                }
            }
        }
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for p in &mut points {
            p.at += offset[p.piece]?;
            (lo, hi) = (lo.min(p.at), hi.max(p.at));
        }
        let heights = self.positions.iter().map(|p| DVec3::from_array(p.map(f64::from)).dot(axis));
        let (down, up) = heights.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), h| (lo.min(h), hi.max(h)));
        let mut section = Section::new([axis, x, y], points, 2.0 * half, [lo, hi], [down, up]);
        // An end shaped past both skins (a tongue, a rounded edge) counts in the length.
        for (t, _) in self.tri_face.iter().enumerate().filter(|(_, f)| !skins.side.contains_key(f)) {
            for (p, _) in self.corners(t) {
                let Some(place) = section.place(p) else { continue };
                section.across = [section.across[0].min(place.at), section.across[1].max(place.at)];
            }
        }
        Some(section)
    }

    /// The direction every normal of the skins is square to; none when there is none.
    fn bend_axis(&self, skins: &Skins) -> Option<DVec3> {
        let normals = || {
            let of_skins = self.tri_face.iter().enumerate().filter(|(_, f)| skins.side.contains_key(f));
            of_skins.flat_map(|(t, _)| self.corners(t).map(|(_, n)| n))
        };
        let first = normals().next()?;
        let axis = normals().map(|n| first.cross(n)).max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))?.try_normalize()?;
        normals().all(|n| n.dot(axis).abs() < SQUARE).then(|| {
            // Along one of the part's axes, it is that axis: single precision's noise left out.
            DVec3::AXES.into_iter().find(|a| a.dot(axis).abs() > 1.0 - 1e-9).unwrap_or(axis)
        })
    }
}

impl Section {
    /// By how much the sheet turns from one end to the other (radians).
    fn turn(&self) -> f64 {
        let mut along: Vec<(f64, DVec2)> = self.points.iter().map(|p| (p.at, if p.outer { p.n } else { -p.n })).collect();
        along.sort_by(|a, b| a.0.total_cmp(&b.0));
        along.windows(2).map(|w| w[0].1.angle_to(w[1].1)).sum::<f64>().abs()
    }

    fn new([axis, x, y]: [DVec3; 3], points: Vec<Point>, thickness: f64, across: [f64; 2], along: [f64; 2]) -> Section {
        // The mesh joins a point to many others, by edges over one another in the section: from
        // each to the next is enough, a little farther than a hole's border puts them.
        let least = STRETCH * thickness;
        let mut order: Vec<usize> = (0..points.len()).collect();
        order.sort_by(|&a, &b| (points[a].piece.cmp(&points[b].piece)).then(points[a].at.total_cmp(&points[b].at)));
        let mut arcs: Vec<Arc2> = Vec::new();
        for piece in order.chunk_by(|&a, &b| points[a].piece == points[b].piece) {
            let mut from = piece[0];
            for (k, &to) in piece.iter().enumerate().skip(1) {
                let last = k + 1 == piece.len();
                let far = points[from].p.distance(points[to].p);
                if far > least || last && far > 1e-6 {
                    arcs.push(Arc2 { ends: [from, to], turn: points[from].n.angle_to(points[to].n) });
                    from = to;
                }
            }
        }
        let mut near: HashMap<[i64; 2], Vec<usize>> = HashMap::new();
        for (i, arc) in arcs.iter().enumerate() {
            let [a, b] = arc.ends.map(|k| points[k].p);
            // An arc stands off its chord by less than its length.
            let reach = DVec2::splat(thickness + 0.5 * arc.turn.abs() * a.distance(b));
            let (lo, hi) = (cell(a.min(b) - reach, thickness), cell(a.max(b) + reach, thickness));
            for u in lo[0]..=hi[0] {
                for v in lo[1]..=hi[1] {
                    near.entry([u, v]).or_default().push(i);
                }
            }
        }
        Section { axis, x, y, points, arcs, near, thickness, across, along }
    }

    /// The way the sheet develops at a place, as it stands bent.
    pub fn onward(&self, p: &Place) -> DVec3 {
        let ahead = self.points.iter().filter(|q| q.outer).min_by(|a, b| (a.at - p.at).abs().total_cmp(&(b.at - p.at).abs()));
        let Some(q) = ahead else { return self.x };
        // One way round the outer side: the way [`step`] counts from it.
        let on = q.n.perp();
        self.x * on.x + self.y * on.y
    }

    /// Where a line square to the bend's axis, or nearly, goes through the middle of the sheet; none when it does not.
    pub fn met(&self, from: DVec3, way: DVec3) -> Option<Place> {
        let flat = |v: DVec3| DVec2::new(v.dot(self.x), v.dot(self.y));
        let (o, d) = (flat(from), flat(way));
        if d.length() < 0.5 {
            return None;
        }
        // The skins it crosses, then the middle of them where it is square to one.
        let crossed = self.arcs.iter().filter_map(|arc| {
            let (a, b) = (&self.points[arc.ends[0]], &self.points[arc.ends[1]]);
            let (u, v) = (d.perp_dot(a.p - o), d.perp_dot(b.p - o));
            if !a.outer || u * v > 0.0 || u == v {
                return None;
            }
            let p = a.p.lerp(b.p, u / (u - v));
            let n = (a.n + b.n).normalize_or_zero();
            let t = (p - n * (0.5 * self.thickness) - o).dot(d) / d.length_squared();
            Some((n.perp_dot(d.normalize()).abs(), t))
        });
        let (_, t) = crossed.min_by(|a, b| a.0.total_cmp(&b.0))?;
        self.place(from + way * t)
    }

    /// Where the point `p` of the sheet goes; none off its two sides, nor farther than a thickness past
    /// the ends of both, where the sheet is taken to go on as it bends there.
    pub fn place(&self, p: DVec3) -> Option<Place> {
        let q = DVec2::new(p.dot(self.x), p.dot(self.y));
        let mut best: Option<(f64, Place)> = None;
        for arc in self.near.get(&cell(q, self.thickness)).into_iter().flatten().map(|&i| &self.arcs[i]) {
            let (a, b) = (&self.points[arc.ends[0]], &self.points[arc.ends[1]]);
            let chord = b.p - a.p;
            let facing = (a.n + b.n).normalize_or_zero();
            let h = 0.5 * arc.turn;
            // How far on the way from `a` to `b` it stands, and off the skin along its normal.
            let (share, off, normal) = if h.abs() < 1e-9 {
                ((q - a.p).dot(chord) / chord.length_squared(), (q - a.p).dot(facing), facing)
            } else {
                let r = 0.5 * chord.length() / h.sin().abs();
                let bulge = (b.n - a.n).dot(chord).signum();
                let from = q - (a.p + chord * 0.5 - facing * (bulge * r * h.cos()));
                ((a.p - q + from).angle_to(from) / arc.turn, bulge * (from.length() - r), from.normalize_or_zero() * bulge)
            };
            let depth = if a.outer { -off } else { self.thickness + off };
            let step = step(a, b, arc.turn, 0.5 * self.thickness);
            let past = (share - 1.0).max(-share).max(0.0) * step.abs();
            let aside = (depth - self.thickness).max(-depth).max(0.0);
            // The outer side's word, where both have one.
            let score = past + aside + if a.outer { 0.0 } else { 1e-3 };
            if aside < SAME_PLACE && past < self.thickness && best.as_ref().is_none_or(|b| score < b.0) {
                let normal = if a.outer { normal } else { -normal };
                let normal = self.x * normal.x + self.y * normal.y;
                best = Some((score, Place { at: a.at + step * share, along: p.dot(self.axis), depth, normal }));
            }
        }
        best.map(|b| b.1)
    }
}

fn cell(p: DVec2, size: f64) -> [i64; 2] {
    (p / size).floor().as_i64vec2().to_array()
}

/// How far along the middle of the thickness `b` is from `a`, `half` a thickness inside both:
/// along the arc through them, `turn` between their normals.
fn step(a: &Point, b: &Point, turn: f64, half: f64) -> f64 {
    // One way round for both sides, whose normals are opposite.
    let sign = if a.outer { 1.0 } else { -1.0 };
    let chord = b.p - a.p;
    let along = chord.dot((a.n + b.n).perp()).signum();
    let h = 0.5 * turn;
    let arc = if h.abs() < 1e-9 { chord.length() } else { chord.length() * h / h.sin() };
    // The normal turning as the point goes on: bulging outwards, shorter inside.
    sign * (along * arc - half * turn)
}

/// Where a point looks at the other skin: `share` of the way from `a` to `b`.
struct Across {
    a: usize,
    b: usize,
    turn: f64,
    share: f64,
}

/// The other skin straight behind `p`, at about `thickness`: how far, and where.
fn across(points: &[Point], arcs: &[Arc2], p: &Point, thickness: f64) -> Option<(f64, Across)> {
    let dir = -p.n;
    let near = 0.05 * thickness + 0.1;
    arcs.iter()
        .filter_map(|arc| {
            let [a, b] = arc.ends;
            let (pa, pb) = (&points[a], &points[b]);
            if pa.outer == p.outer || (pa.p - p.p).dot(dir) < 0.0 {
                return None;
            }
            // Which side of the ray its ends are on.
            let (u, v) = (dir.perp_dot(pa.p - p.p), dir.perp_dot(pb.p - p.p));
            if u * v > 0.0 || u == v {
                return None;
            }
            let share = u / (u - v);
            let chord = pb.p - pa.p;
            let on_chord = (pa.p + chord * share - p.p).dot(dir);
            let facing = (pa.n + pb.n).normalize_or_zero();
            let h = 0.5 * arc.turn;
            // The arc's circle, on the side its normals come together; a straight one, its chord.
            let (d, share) = if h.abs() < 1e-9 {
                (on_chord, share)
            } else {
                let r = 0.5 * chord.length() / h.sin().abs();
                let bulge = (pb.n - pa.n).dot(chord).signum();
                let centre = pa.p + chord * 0.5 - facing * (bulge * r * h.cos());
                let to = centre - p.p;
                let (mid, off) = (to.dot(dir), to.perp_dot(dir));
                let half = (r * r - off * off).max(0.0).sqrt();
                let d = if (mid - half - on_chord).abs() < (mid + half - on_chord).abs() { mid - half } else { mid + half };
                (d, (pa.p - centre).angle_to(p.p + dir * d - centre) / arc.turn)
            };
            (facing.dot(dir) > 0.9 && (d - thickness).abs() < near).then_some((d, Across { a, b, turn: arc.turn, share }))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

/// The thickness on the section's arcs, about `rough`: the median of what its points have behind.
fn exact_thickness(points: &[Point], arcs: &[Arc2], rough: f64) -> Option<f64> {
    let mut found: Vec<f64> =
        points.iter().step_by(points.len().div_ceil(4 * SAMPLES)).filter_map(|p| Some(across(points, arcs, p, rough)?.0)).collect();
    found.sort_by(f64::total_cmp);
    found.get(found.len() / 2).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::{Corner, bulge_of};
    use crate::skins::tests::bent;
    use crate::{BooleanOp, Solid};

    fn read(s: &Solid) -> Option<Bent> {
        s.mesh().unwrap().bent()
    }

    /// `s`'s thickness, developed length and height, to a thousandth.
    fn is(s: &Solid, thickness: f64, developed: f64, along: f64) {
        let b = read(s).expect("bent");
        let f = b.flat.unwrap_or_else(|| panic!("laid flat: {b:?}"));
        let near = |a: f64, b: f64| (a - b).abs() < 1e-3;
        assert!(
            near(b.thickness, thickness) && near(f.developed, developed) && near(f.along, along),
            "{b:?}: {thickness} {developed} {along}"
        );
        assert_eq!(f.axis.abs(), DVec3::Z);
    }

    #[test]
    fn a_bent_sheet_is_as_long_as_its_middle() {
        for (r, t, sweep, flat) in [
            (2000.0, 19.0, 0.3, 0.0),
            (400.0, 19.0, 1.7, 0.0),
            (300.0, 18.0, 1.57, 200.0),
            (30.0, 6.0, 1.57, 150.0),
            (400.0, 19.0, 4.0, 0.0),
        ] {
            is(&bent(r, t, sweep, flat), t, (r - t / 2.0) * sweep + 2.0 * flat, 500.0);
        }
    }

    /// Bent one way, then the other: outside on one half, inside on the next.
    #[test]
    fn an_s_adds_its_two_bends() {
        is(&s_bend(), 18.0, 2.0 * 209.0, 300.0);
    }

    fn s_bend() -> Solid {
        // About the origin from the angle 0 to 1, 200 to 218; then about a centre past it.
        let u = DVec2::from_angle(1.0);
        let c = u * 418.0;
        let end = |r: f64| c + DVec2::from_angle(1.0 + std::f64::consts::PI - 1.0) * r;
        let b = bulge_of(1.0);
        let p = [
            Corner::arc(DVec2::new(218.0, 0.0), b),
            Corner::arc(u * 218.0, -b),
            Corner::new(end(200.0)),
            Corner::arc(end(218.0), b),
            Corner::arc(u * 200.0, -b),
            Corner::new(DVec2::new(200.0, 0.0)),
        ];
        Solid::new_prism(DVec3::ZERO, &p, 300.0).unwrap()
    }

    /// A slot across the whole height cuts the outer skin in two: the sheet is as long as before.
    /// A hole and a notch change nothing either.
    #[test]
    fn what_is_cut_in_it_leaves_its_size() {
        let s = bent(400.0, 19.0, 1.7, 0.0);
        let groove = Solid::new_box(DVec3::new(390.0, 150.0, -10.0), DVec3::new(20.0, 20.0, 600.0)).unwrap();
        let groove =
            groove.boolean(&Solid::new_cylinder(DVec3::new(0.0, 0.0, -20.0), 392.0, 700.0).unwrap(), BooleanOp::Difference).unwrap();
        let turned = groove.transformed(&glam::DAffine3::from_rotation_z(0.3)).unwrap();
        let s = s.boolean(&turned, BooleanOp::Difference).unwrap();
        let hole = Solid::new_box(DVec3::new(300.0, 30.0, 200.0), DVec3::new(200.0, 60.0, 60.0)).unwrap();
        let s = s.boolean(&hole, BooleanOp::Difference).unwrap();
        is(&s, 19.0, 390.5 * 1.7, 500.0);
    }

    /// Laminated: every layer as long as the outermost one, along its own middle; all alike in an S.
    #[test]
    fn a_layer_is_as_long_as_the_outermost() {
        for (r, sweep, flat) in [(300.0, 1.57, 200.0), (400.0, 4.0, 0.0), (2000.0, 0.3, 0.0)] {
            let [l, w, t] = read(&bent(r, 18.0, sweep, flat)).unwrap().layer_size(6).unwrap();
            let is = |a: f64, b: f64| assert!((a - b).abs() < 1e-3, "{a}, not {b}");
            is(t, 3.0);
            is(l.max(w), ((r - 1.5) * sweep + 2.0 * flat).max(500.0));
            is(l.min(w), ((r - 1.5) * sweep + 2.0 * flat).min(500.0));
        }
        assert!(read(&s_bend()).unwrap().flat.unwrap().turn < 1e-3);
    }

    /// By the axes alone: every way a sheet can stand in them.
    #[test]
    fn a_bent_sheet_lies_by_its_axes() {
        let lie = |axis, normal| {
            let l = Flat { axis, normal, developed: 1.0, along: 2.0, turn: 0.0 }.lie();
            [l.length, l.width, l.thickness]
        };
        assert_eq!(lie(DVec3::X, DVec3::NEG_Z), [0, 1, 2], "bent across its length");
        assert_eq!(lie(DVec3::Y, DVec3::Z), [0, 1, 2], "bent along it");
        assert_eq!(lie(DVec3::NEG_Z, DVec3::Y), [0, 2, 1], "on its edge");
        assert_eq!(lie(DVec3::X, DVec3::Y), [0, 2, 1], "on its long edge");
        assert_eq!(lie(DVec3::Z, DVec3::X), [1, 2, 0], "red through it");
        assert_eq!(lie(DVec3::Y, DVec3::X), [2, 1, 0], "red through it, on its other edge");
        let even = DVec3::new(-1.0, 0.999, 0.0).normalize();
        assert_eq!(lie(DVec3::Z, even), [0, 2, 1], "an even corner: green before red");
    }

    #[test]
    fn a_tube_or_a_cone_is_bent_but_not_laid_flat() {
        let tube = Solid::new_cylinder(DVec3::ZERO, 200.0, 500.0).unwrap();
        let tube = tube.boolean(&Solid::new_cylinder(DVec3::new(0.0, 0.0, -5.0), 190.0, 600.0).unwrap(), BooleanOp::Difference).unwrap();
        let b = read(&tube).unwrap();
        assert!((b.thickness - 10.0).abs() < 0.1 && b.flat.is_none(), "{b:?}");
        let cone = Solid::new_cone(DVec3::ZERO, 200.0, 100.0, 300.0).unwrap();
        let cone = cone.boolean(&Solid::new_cone(DVec3::ZERO, 189.0, 89.0, 300.0).unwrap(), BooleanOp::Difference).unwrap();
        let b = read(&cone).unwrap();
        assert!(b.flat.is_none(), "{b:?}");
        assert_eq!(read(&Solid::new_box(DVec3::ZERO, DVec3::new(600.0, 400.0, 19.0)).unwrap()), None);
    }
}
