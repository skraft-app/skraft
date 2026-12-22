//! The grid (docs/render/look.md#grid): where it is drawn and its levels as the zoom goes —
//! the renderer draws what this places —, the node a point of its plane snaps to, and the
//! step shown for it.

use glam::{DAffine3, DVec2, DVec3};
use skraft_model::{Settings, Units};

use crate::camera::Camera;

/// A level's cells on screen (points) where its lines have faded out: the finest level drawn
/// is the one snapped to, its nodes never closer than this.
pub const FADE: f64 = 6.0;
/// How far out in the disc its nodes are snapped to, in radii: its lines half faded there.
const SNAP_REACH: f64 = 0.75;
/// The disc's radius, in half diagonals of the view at its centre.
const RADIUS: f64 = 1.5;
/// How far the disc's centre may be from the eye, in heights of the eye over the plane: a
/// line of sight grazing the plane, or missing it, stops there (about 3° above the plane).
const REACH: f64 = 20.0;

/// How many levels are drawn at once (the renderer's `GRID_LEVELS`).
pub const LEVELS: usize = 5;
/// A float's slack in comparing a level to a bound.
const SLACK: f64 = 1e-9;
/// An inch, in mm.
const INCH: f64 = 25.4;

/// The spacings of the grid's levels, by the document's units: each divides the next, so
/// their lines fall on each other's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ladder {
    /// The powers of ten of the millimetre.
    #[default]
    Metric,
    /// A quarter of the inch above, …, 1/64", 1/16", 1/4", 1" then 1', 10', 100'…: the
    /// fractions of the workshop, then the foot.
    Imperial,
}

impl Ladder {
    pub fn of(units: &Units) -> Self {
        if units.is_imperial() { Ladder::Imperial } else { Ladder::Metric }
    }

    /// The finest level of at least `mm`.
    pub fn at_least(self, mm: f64) -> f64 {
        let up = |x: f64, base: f64| base.powf((x.log(base) - SLACK).ceil());
        match self {
            Ladder::Metric => up(mm, 10.0),
            Ladder::Imperial => {
                let inches = mm / INCH;
                INCH * if inches <= 1.0 + SLACK {
                    up(inches, 4.0)
                } else if inches <= 12.0 + SLACK {
                    12.0
                } else {
                    12.0 * up(inches / 12.0, 10.0)
                }
            }
        }
    }

    /// The level after `level`, coarser.
    pub fn coarser(self, level: f64) -> f64 {
        match self {
            Ladder::Metric => level * 10.0,
            Ladder::Imperial => match level / INCH {
                i if i < 1.0 - SLACK => level * 4.0,
                i if i < 12.0 - SLACK => 12.0 * INCH,
                _ => level * 10.0,
            },
        }
    }

    /// The level before `level`, finer.
    pub fn finer(self, level: f64) -> f64 {
        match self {
            Ladder::Metric => level / 10.0,
            Ladder::Imperial => match level / INCH {
                i if i <= 1.0 + SLACK => level / 4.0,
                i if i <= 12.0 + SLACK => INCH,
                _ => level / 10.0,
            },
        }
    }
}

/// A step of the grid as it is shown, always with its unit: in metric in the document's unit
/// (`0,1 mm`, `1 cm`), in imperial as the workshop writes it, inches under a foot (`1/16"`,
/// `1"`), then feet (`10'`).
pub fn label(step: f64, units: &Units) -> String {
    if !units.is_imperial() {
        return Units { symbol: true, ..*units }.exact(step);
    }
    let inches = step / INCH;
    if inches >= 12.0 - SLACK {
        format!("{}'", skraft_i18n::number(&(inches / 12.0).round().to_string()))
    } else if inches >= 1.0 - SLACK {
        format!("{}\"", inches.round())
    } else {
        format!("1/{}\"", (1.0 / inches).round())
    }
}

/// The grid shown: on the XY plane of `frame` (the context's, to world), its levels from
/// `ladder`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub frame: DAffine3,
    pub ladder: Ladder,
}

impl Grid {
    /// The grid `settings` show (none when hidden), on the XY plane of `frame`.
    pub fn shown(settings: &Settings, frame: DAffine3) -> Option<Grid> {
        settings.display.grid.then(|| Grid { frame, ladder: Ladder::of(&settings.units) })
    }
}

/// Where the grid is drawn and which levels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// The disc's centre, in the XY plane of the context's frame: where the line of sight
    /// meets the plane — the ground seen in the middle of the view, the model in front or not.
    pub centre: DVec2,
    pub radius: f64,
    /// The levels drawn, finest first: from one finer than the finest seen at the centre, for
    /// what is nearer.
    pub levels: [f64; LEVELS],
}

/// The grid drawn for `camera` in a view of `size` points.
pub fn placement(camera: &Camera, size: DVec2, grid: &Grid) -> Placement {
    let frame = &grid.frame;
    let to_plane = frame.inverse();
    let ray = camera.ray(size / 2.0, size);
    let (o, d) = (to_plane.transform_point3(ray.origin), to_plane.transform_vector3(ray.dir).normalize());
    let centre = if camera.is_parallel() {
        // Seen edge on, the plane under the focus.
        if d.z.abs() > 1e-9 {
            (o + d * (-o.z / d.z)).truncate()
        } else {
            to_plane.transform_point3(camera.eye + camera.forward() * camera.focus).truncate()
        }
    } else {
        let reach = REACH * o.z.abs();
        let t = if o.z * d.z < 0.0 { -o.z / d.z } else { f64::INFINITY };
        if t <= reach { (o + d * t).truncate() } else { o.truncate() + d.truncate().normalize_or_zero() * reach }
    };
    let per_point = camera.world_per_pixel(size, frame.transform_point3(centre.extend(0.0)));
    let mut levels = [grid.ladder.finer(grid.ladder.at_least(FADE * per_point)); LEVELS];
    for k in 1..LEVELS {
        levels[k] = grid.ladder.coarser(levels[k - 1]);
    }
    Placement { centre, radius: RADIUS * size.length() / 2.0 * per_point, levels }
}

/// The node of the grid that `p`, a point of its plane under the cursor at `px`, snaps to —
/// whatever its distance, as a grid does: the nearest of the finest level drawn there (its
/// cells past [`FADE`] points); none where the grid fades out.
pub fn node(camera: &Camera, size: DVec2, grid: &Grid, p: DVec3, px: DVec2) -> Option<DVec3> {
    let spacing = snapped(camera, size, grid, p, px)?;
    let local = grid.frame.inverse().transform_point3(p).truncate();
    Some(grid.frame.transform_point3(((local / spacing).round() * spacing).extend(0.0)))
}

/// The step shown for the grid: the one snapped to under the cursor at `px` when it is over the
/// grid, else at the middle of the view (docs/render/look.md#grid); none when neither is.
pub fn step(camera: &Camera, size: DVec2, grid: &Grid, px: Option<DVec2>) -> Option<f64> {
    let at = |px: DVec2| {
        let p = camera.ray(px, size).hit_plane(grid.frame.translation, grid.frame.matrix3.z_axis)?;
        snapped(camera, size, grid, p, px)
    };
    px.and_then(at).or_else(|| at(size / 2.0))
}

/// The spacing snapped to at `p`, a point of the plane seen at `px`: the finest level drawn
/// there; none past the reach of the snap, where the lines fade out.
fn snapped(camera: &Camera, size: DVec2, grid: &Grid, p: DVec3, px: DVec2) -> Option<f64> {
    let disc = placement(camera, size, grid);
    let frame = &grid.frame;
    if frame.inverse().transform_point3(p).truncate().distance(disc.centre) > SNAP_REACH * disc.radius {
        return None;
    }
    // Seen at a slant, the cells are narrower across the line of sight: sized by that side,
    // as they are drawn (docs/render/look.md#grid).
    let slant = camera.ray(px, size).dir.dot(frame.matrix3.z_axis.normalize()).abs().max(1e-3);
    Some(grid.ladder.at_least(FADE * camera.world_per_pixel(size, p) / slant))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::Projection;
    use skraft_model::LengthUnit;

    const METRIC: Grid = Grid { frame: DAffine3::IDENTITY, ladder: Ladder::Metric };

    fn camera(eye: DVec3, target: DVec3) -> Camera {
        let mut c = Camera { projection: Projection::Perspective { fov_y: 0.8 }, ..Default::default() };
        c.look_at(eye, target);
        c
    }

    #[test]
    fn the_disc_is_centred_where_the_line_of_sight_meets_the_plane() {
        // Looking at a point 150 above the ground: the centre is behind it, on the ground.
        let c = camera(DVec3::new(-1000.0, 0.0, 1000.0), DVec3::new(0.0, 0.0, 150.0));
        let p = placement(&c, DVec2::new(1600.0, 900.0), &METRIC);
        let behind = 1000.0 * 150.0 / 850.0;
        assert!((p.centre - DVec2::new(behind, 0.0)).length() < 1e-6, "{p:?}");
    }

    #[test]
    fn a_line_of_sight_missing_the_plane_stops_at_the_reach() {
        let c = camera(DVec3::new(0.0, 0.0, 100.0), DVec3::new(1000.0, 0.0, 200.0));
        let p = placement(&c, DVec2::new(1600.0, 900.0), &METRIC);
        assert!((p.centre - DVec2::new(REACH * 100.0, 0.0)).length() < 1e-6, "{p:?}");
    }

    #[test]
    fn zooming_in_scales_the_disc_with_the_view() {
        let size = DVec2::new(1600.0, 900.0);
        let target = DVec3::new(0.0, 0.0, 150.0);
        let far = placement(&camera(DVec3::new(-2000.0, 0.0, 2000.0), target), size, &METRIC);
        let near = placement(&camera(DVec3::new(-200.0, 0.0, 200.0) + target, target), size, &METRIC);
        // Still past the target: the ground seen behind it.
        assert!(near.centre.x > 0.0 && near.radius > near.centre.x * 0.5, "{near:?}");
        assert!(far.radius > near.radius);
    }

    #[test]
    fn the_ladders_climb_by_their_units() {
        let walk = |ladder: Ladder, from: f64| {
            let mut l = vec![ladder.at_least(from)];
            for _ in 0..7 {
                l.push(ladder.coarser(*l.last().unwrap()));
            }
            l
        };
        let near = |a: &[f64], b: &[f64]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9 * b);
        assert!(near(&walk(Ladder::Metric, 0.07), &[0.1, 1.0, 10.0, 100.0, 1e3, 1e4, 1e5, 1e6]));
        let inches: Vec<f64> = walk(Ladder::Imperial, 0.3).iter().map(|l| l / INCH).collect();
        assert!(near(&inches, &[1.0 / 64.0, 1.0 / 16.0, 0.25, 1.0, 12.0, 120.0, 1200.0, 12000.0]), "{inches:?}");
        // A level is its own least, and finer undoes coarser.
        for l in walk(Ladder::Imperial, 0.01) {
            assert!((Ladder::Imperial.at_least(l) - l).abs() < 1e-9 * l);
            assert!((Ladder::Imperial.finer(Ladder::Imperial.coarser(l)) - l).abs() < 1e-9 * l);
        }
        // Between 1" and 1': the foot.
        assert!((Ladder::Imperial.at_least(3.0 * INCH) - 12.0 * INCH).abs() < 1e-9);
    }

    #[test]
    fn a_step_is_labelled_in_the_document_units() {
        let mm = Units::default();
        assert_eq!(label(0.1, &mm), skraft_i18n::number("0.1 mm"));
        assert_eq!(label(10.0, &Units { length: LengthUnit::Centimeter, ..mm }), "1 cm");
        let inch = Units { length: LengthUnit::Inch, ..mm };
        let foot = Units { length: LengthUnit::Foot, ..mm };
        for units in [inch, foot] {
            assert_eq!(label(INCH / 16.0, &units), "1/16\"");
            assert_eq!(label(INCH, &units), "1\"");
            assert_eq!(label(120.0 * INCH, &units), "10'");
        }
    }

    #[test]
    fn the_step_shown_is_the_one_snapped_to_under_the_cursor() {
        let size = DVec2::new(1600.0, 900.0);
        let c = camera(DVec3::new(-1000.0, 0.0, 300.0), DVec3::new(0.0, 0.0, 0.0));
        let grid = METRIC;
        // Nearer the eye, at the bottom of the view, finer than at its middle.
        let middle = step(&c, size, &grid, None).unwrap();
        let near = step(&c, size, &grid, Some(DVec2::new(800.0, 880.0))).unwrap();
        assert!(near < middle, "{near} {middle}");
        let p = c.ray(DVec2::new(800.0, 880.0), size).hit_plane(DVec3::ZERO, DVec3::Z).unwrap();
        let n = node(&c, size, &grid, p, DVec2::new(800.0, 880.0)).unwrap();
        assert!((n.x / near - (n.x / near).round()).abs() < 1e-9);
        // The cursor above the horizon: the middle's.
        assert_eq!(step(&c, size, &grid, Some(DVec2::new(800.0, 5.0))), Some(middle));
    }
}
