//! Display tiers chosen by the view (docs/decisions/0088-display-meshes-refined-by-the-view.md):
//! a part seen closely is drawn from a finer mesh than its reference one.
//!
//! Each frame the editor's [`View`](crate::View) tells what is drawn; [`DisplayLod::observe`]
//! works out each definition's screen-space error — the reference mesh's chord in physical
//! pixels, where its occurrences come nearest the eye — and [`refinement_for`] the tier it
//! should be drawn at, with hysteresis. Once the camera has stood still a moment,
//! [`DisplayLod::refine`] draws the tiers the scene has and names those to ask the kernel for
//! (the parts that need it most first, within a triangle budget). Nothing changes while the view
//! moves: a swap uploads the part's mesh again.
//!
//! Adapted from SolidCraft's `crates/ui-egui/src/display_lod.rs` and
//! `crates/doc/src/display_quality.rs` (issue #1320), MIT OR Apache-2.0: Copyright (c) 2026
//! SolidCraft contributors (licenses/solidcraft-MIT.txt).

use std::sync::Arc;

use glam::{DAffine3, DVec2, DVec3};
use skraft_kernel::{DISPLAY_CHORD, DISPLAY_TIERS, Solid};
use skraft_model::Id;
use web_time::{Duration, Instant};

use crate::camera::{Camera, Projection};
use crate::scene::{DisplayScene, TierState};

/// Screen-space error (physical pixels) above which a part is refined: a facet's sag shows.
pub const REFINE_PX: f64 = 1.0;
/// The error a refinement aims for (under [`REFINE_PX`], so a part just refined is not refined
/// again at the next small zoom step).
pub const TARGET_PX: f64 = 0.75;
/// The error under which a refined part steps back. A refinement lands between half
/// [`TARGET_PX`] and [`TARGET_PX`], a step back between this and twice this: zooming out or in
/// by up to 2× from either never flips the tier back.
pub const COARSEN_PX: f64 = 0.175;
/// A part smaller than this on screen (physical pixels, its box's larger side) is not refined.
pub const MIN_PX: f64 = 32.0;
/// The most triangles the tiers may add to a frame, every occurrence of a refined part in view
/// counted: a part is drawn from one mesh at all its occurrences (docs/decisions/0004), so a
/// screw refined for the one seen closely is refined at each of the others in view too (the
/// renderer leaves those off it out, docs/render/display.md#in-view). Lower on the web.
#[cfg(not(target_arch = "wasm32"))]
pub const TRIANGLE_BUDGET: usize = 4_000_000;
#[cfg(target_arch = "wasm32")]
pub const TRIANGLE_BUDGET: usize = 1_500_000;
/// The most tiers asked of the kernel at a time: on the web, whose worker runs its jobs one at
/// a time, one.
#[cfg(not(target_arch = "wasm32"))]
pub const MAX_JOBS: usize = 2;
#[cfg(target_arch = "wasm32")]
pub const MAX_JOBS: usize = 1;
/// How long the camera stands still before tiers change.
pub const STILL: Duration = Duration::from_millis(200);

/// The tier a part should be drawn at (0: the reference) from `err_px`, the reference's error
/// on screen (0 for a part off screen or too small), `current` the tier drawn now; each tier
/// halves the error. Refined once the error passes [`REFINE_PX`], to the first tier under
/// [`TARGET_PX`]; stepped back only once it falls under [`COARSEN_PX`], to the coarsest tier
/// that stays under twice that. Never past `max` (at most [`DISPLAY_TIERS`]).
pub fn refinement_for(err_px: f64, current: u8, max: u8) -> u8 {
    let max = max.min(DISPLAY_TIERS);
    let current = current.min(max);
    if !(err_px.is_finite() && err_px > 0.0) {
        return 0;
    }
    let err = |k: u8| err_px / f64::from(1u32 << k);
    if err(current) > REFINE_PX {
        (current..=max).find(|&k| err(k) <= TARGET_PX).unwrap_or(max)
    } else if err(current) < COARSEN_PX {
        (0..=current).find(|&k| err(k) <= 2.0 * COARSEN_PX).unwrap_or(current)
    } else {
        current
    }
}

/// The view's choice of display tiers, between frames.
pub struct DisplayLod {
    /// The definitions drawn at the last [`DisplayLod::observe`], with their error (physical
    /// pixels) and how many times they are drawn.
    seen: Vec<(Id, f64, usize)>,
    /// The camera then, and since when it has not moved.
    camera: Option<Camera>,
    moved_at: Instant,
    /// Does a definition drawn want another tier than it has?
    wanting: bool,
    /// How long the camera stands still before tiers change ([`STILL`]).
    pub still: Duration,
    /// Off: every part drawn from its reference mesh.
    pub enabled: bool,
}

impl Default for DisplayLod {
    fn default() -> Self {
        DisplayLod { seen: Vec::new(), camera: None, moved_at: Instant::now(), wanting: false, still: STILL, enabled: true }
    }
}

impl DisplayLod {
    /// Takes in what is drawn this frame: each batch's definition and the transforms (part to
    /// world) of its occurrences, seen by `camera` in a viewport of `size` points at `ppp`
    /// physical pixels a point.
    pub fn observe<'a>(
        &mut self,
        batches: impl Iterator<Item = (Id, &'a [DAffine3])>,
        scene: &DisplayScene,
        camera: &Camera,
        size: DVec2,
        ppp: f64,
    ) {
        if self.camera.as_ref() != Some(camera) {
            self.camera = Some(camera.clone());
            self.moved_at = Instant::now();
        }
        self.seen.clear();
        self.wanting = false;
        if !self.enabled {
            return;
        }
        for (key, transforms) in batches {
            let Some(c) = scene.tier_candidate(key) else { continue };
            let Some(bounds) = c.bounds else { continue };
            // The occurrences in view: those drawn (the renderer leaves the others out), what a
            // tier costs.
            let errors: Vec<f64> = transforms.iter().filter_map(|t| error_px(camera, size, ppp, bounds, t)).collect();
            let err = errors.iter().copied().fold(0.0, f64::max);
            if refinement_for(err, c.shown, DISPLAY_TIERS) != c.shown {
                self.wanting = true;
            }
            self.seen.push((key, err, errors.len()));
        }
    }

    /// Once the camera has stood still [`DisplayLod::still`]: draws the tiers the scene has for
    /// the parts seen, and names those to ask the kernel for (marked asked), at most
    /// [`MAX_JOBS`] with the `in_flight` ones. Whether a part changed tier.
    pub fn refine(&mut self, scene: &mut DisplayScene, in_flight: usize, asks: &mut Vec<(Arc<Solid>, u8)>) -> bool {
        if !self.wanting || self.moved_at.elapsed() < self.still {
            return false;
        }
        let mut order: Vec<(Id, f64, usize)> = self.seen.clone();
        // The parts that need it most first, within the budget.
        order.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut remaining = TRIANGLE_BUDGET;
        let mut changed = false;
        let mut wanting = false;
        for (key, err, count) in order {
            let Some(c) = scene.tier_candidate(key) else { continue };
            let mut k = refinement_for(err, c.shown, DISPLAY_TIERS);
            while k > 0 && scene.tier_state(&c.solid, k) == TierState::Failed {
                k -= 1;
            }
            // What tier `k` adds to a frame: about twice the triangles a tier, at every
            // occurrence in view.
            let cost = |k: u8| c.triangles.saturating_mul((1 << k) - 1).saturating_mul(count);
            while k > 0 && cost(k) > remaining {
                k -= 1;
            }
            if k > 0 {
                remaining -= cost(k);
            }
            if k == c.shown {
                continue;
            }
            match scene.tier_state(&c.solid, k) {
                _ if k == 0 => changed |= scene.show_tier(key, 0),
                TierState::Ready => changed |= scene.show_tier(key, k),
                TierState::Missing if in_flight + asks.len() < MAX_JOBS => {
                    scene.tier_asked(&c.solid, k);
                    asks.push((c.solid.clone(), k));
                    wanting = true;
                }
                _ => wanting = true,
            }
        }
        self.wanting = wanting;
        changed
    }

    /// How long until the camera has stood still long enough for a tier wanted to change: the
    /// frame to draw then (none: nothing wanted, or a mesh still to come wakes it).
    pub fn wake_in(&self) -> Option<Duration> {
        let elapsed = self.moved_at.elapsed();
        (self.wanting && elapsed < self.still).then(|| self.still - elapsed)
    }
}

/// The screen-space error (physical pixels) of the reference mesh of a part of box `bounds` (in
/// its axes) placed by `t`: its chord in pixels where the box comes nearest the eye; 0 when the
/// box is smaller than [`MIN_PX`] on screen; none when it is off it.
fn error_px(camera: &Camera, size: DVec2, ppp: f64, (lo, hi): (DVec3, DVec3), t: &DAffine3) -> Option<f64> {
    let corners: Vec<DVec3> = (0..8)
        .map(|i| {
            t.transform_point3(DVec3::new(
                if i & 1 == 0 { lo.x } else { hi.x },
                if i & 2 == 0 { lo.y } else { hi.y },
                if i & 4 == 0 { lo.z } else { hi.z },
            ))
        })
        .collect();
    let forward = camera.forward();
    let depths: Vec<f64> = corners.iter().map(|p| (*p - camera.eye).dot(forward)).collect();
    let perspective = matches!(camera.projection, Projection::Perspective { .. });
    if perspective && depths.iter().all(|d| *d <= 0.0) {
        return None;
    }
    // Its extent on screen: from the corners in front; one behind the eye, the box wraps it.
    let shown: Vec<DVec2> = corners.iter().filter_map(|p| camera.project(*p, size)).collect();
    let behind = shown.len() < corners.len();
    if !behind {
        let (a, b) = shown.iter().fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(a, b), p| (a.min(*p), b.max(*p)));
        let (a, b) = (a.max(DVec2::ZERO), b.min(size));
        if a.x >= b.x || a.y >= b.y {
            return None;
        }
        let across = (b - a).max_element().max((b - a).min_element());
        if across * ppp < MIN_PX {
            return Some(0.0);
        }
    }
    // The model units a point covers where the box comes nearest; its scale by `t` too.
    let nearest = depths.iter().copied().fold(f64::INFINITY, f64::min).max(1e-3);
    let per_point = camera.world_per_pixel(size, camera.eye + forward * nearest);
    let scale = t.matrix3.x_axis.length().max(t.matrix3.y_axis.length()).max(t.matrix3.z_axis.length());
    Some(DISPLAY_CHORD * scale / per_point.max(1e-12) * ppp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_refined_past_a_pixel_and_steps_back_well_under_it() {
        // Under a pixel: the reference.
        assert_eq!(refinement_for(0.9, 0, 4), 0);
        // Past it: the first tier under 0.75 px.
        assert_eq!(refinement_for(1.2, 0, 4), 1);
        assert_eq!(refinement_for(5.0, 0, 4), 3);
        // Never past the last tier.
        assert_eq!(refinement_for(1000.0, 0, 4), 4);
        // Refined, it stays while the error moves by up to 2×.
        assert_eq!(refinement_for(1.2, 1, 4), 1);
        assert_eq!(refinement_for(0.4, 1, 4), 1);
        // Well under: back to the coarsest tier under twice the step-back error.
        assert_eq!(refinement_for(0.3, 1, 4), 0);
        assert_eq!(refinement_for(1.0, 3, 4), 2);
        // Off screen: the reference.
        assert_eq!(refinement_for(0.0, 3, 4), 0);
    }

    #[test]
    fn the_error_grows_as_the_part_comes_near_and_is_none_off_screen() {
        let camera = Camera { eye: DVec3::new(0.0, -1000.0, 0.0), yaw: std::f64::consts::FRAC_PI_2, pitch: 0.0, ..Default::default() };
        let size = DVec2::new(1000.0, 800.0);
        let part = (DVec3::splat(-50.0), DVec3::splat(50.0));
        let far = error_px(&camera, size, 2.0, part, &DAffine3::IDENTITY).unwrap();
        let near = error_px(&camera, size, 2.0, part, &DAffine3::from_translation(DVec3::new(0.0, -800.0, 0.0))).unwrap();
        assert!(far > 0.0 && near > 4.0 * far, "{far} {near}");
        // Behind the eye, or beside the view: not drawn.
        assert_eq!(error_px(&camera, size, 2.0, part, &DAffine3::from_translation(DVec3::new(0.0, -2000.0, 0.0))), None);
        assert_eq!(error_px(&camera, size, 2.0, part, &DAffine3::from_translation(DVec3::new(5000.0, 0.0, 0.0))), None);
        // Too small on screen: drawn, never refined.
        let tiny = (DVec3::splat(-0.5), DVec3::splat(0.5));
        assert_eq!(error_px(&camera, size, 2.0, tiny, &DAffine3::IDENTITY), Some(0.0));
    }
}
