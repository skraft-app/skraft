//! The grid (docs/render/look.md#grid): where it is drawn and its levels as the zoom goes —
//! the renderer draws what this places —, and the node a point of its plane snaps to.

use glam::{DAffine3, DVec2, DVec3};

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

/// Where the grid is drawn and from which level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// The disc's centre, in the XY plane of the context's frame: where the line of sight
    /// meets the plane — the ground seen in the middle of the view, the model in front or not.
    pub centre: DVec2,
    pub radius: f64,
    /// The finest level drawn: one finer than the finest seen at the centre, for what is
    /// nearer.
    pub spacing: f64,
}

/// The grid drawn on the XY plane of `frame` (the context's, to world) for `camera` in a view
/// of `size` points.
pub fn placement(camera: &Camera, size: DVec2, frame: &DAffine3) -> Placement {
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
    Placement { centre, radius: RADIUS * size.length() / 2.0 * per_point, spacing: finest_drawn(per_point) / 10.0 }
}

/// The finest level drawn where a point spans `per_point` (mm): its cells past [`FADE`]
/// points.
fn finest_drawn(per_point: f64) -> f64 {
    10f64.powf((FADE * per_point).log10().ceil())
}

/// The node of the grid on the XY plane of `frame` that `p`, a point of that plane under the
/// cursor at `px`, snaps to — whatever its distance, as a grid does: the nearest of the finest
/// level drawn there (its cells past [`FADE`] points); none where the grid fades out.
pub fn node(camera: &Camera, size: DVec2, frame: &DAffine3, p: DVec3, px: DVec2) -> Option<DVec3> {
    let disc = placement(camera, size, frame);
    let local = frame.inverse().transform_point3(p).truncate();
    if local.distance(disc.centre) > SNAP_REACH * disc.radius {
        return None;
    }
    let spacing = snap_spacing(camera, size, frame, p, px);
    Some(frame.transform_point3(((local / spacing).round() * spacing).extend(0.0)))
}

/// The spacing snapped to at `p`, a point of the plane seen at `px`: the finest level drawn
/// there.
fn snap_spacing(camera: &Camera, size: DVec2, frame: &DAffine3, p: DVec3, px: DVec2) -> f64 {
    // Seen at a slant, the cells are narrower across the line of sight: sized by that side,
    // as they are drawn (docs/render/look.md#grid).
    let slant = camera.ray(px, size).dir.dot(frame.matrix3.z_axis.normalize()).abs().max(1e-3);
    finest_drawn(camera.world_per_pixel(size, p) / slant)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::Projection;

    fn camera(eye: DVec3, target: DVec3) -> Camera {
        let mut c = Camera { projection: Projection::Perspective { fov_y: 0.8 }, ..Default::default() };
        c.look_at(eye, target);
        c
    }

    #[test]
    fn the_disc_is_centred_where_the_line_of_sight_meets_the_plane() {
        // Looking at a point 150 above the ground: the centre is behind it, on the ground.
        let c = camera(DVec3::new(-1000.0, 0.0, 1000.0), DVec3::new(0.0, 0.0, 150.0));
        let p = placement(&c, DVec2::new(1600.0, 900.0), &DAffine3::IDENTITY);
        let behind = 1000.0 * 150.0 / 850.0;
        assert!((p.centre - DVec2::new(behind, 0.0)).length() < 1e-6, "{p:?}");
    }

    #[test]
    fn a_line_of_sight_missing_the_plane_stops_at_the_reach() {
        let c = camera(DVec3::new(0.0, 0.0, 100.0), DVec3::new(1000.0, 0.0, 200.0));
        let p = placement(&c, DVec2::new(1600.0, 900.0), &DAffine3::IDENTITY);
        assert!((p.centre - DVec2::new(REACH * 100.0, 0.0)).length() < 1e-6, "{p:?}");
    }

    #[test]
    fn zooming_in_scales_the_disc_with_the_view() {
        let size = DVec2::new(1600.0, 900.0);
        let target = DVec3::new(0.0, 0.0, 150.0);
        let far = placement(&camera(DVec3::new(-2000.0, 0.0, 2000.0), target), size, &DAffine3::IDENTITY);
        let near = placement(&camera(DVec3::new(-200.0, 0.0, 200.0) + target, target), size, &DAffine3::IDENTITY);
        // Still past the target: the ground seen behind it.
        assert!(near.centre.x > 0.0 && near.radius > near.centre.x * 0.5, "{near:?}");
        assert!(far.radius > near.radius);
    }
}
