//! A view's scale: the standard ones, how one is rounded and written (docs/ui/drawing.md).

use super::*;

/// Standard scales, paper over model, largest first.
pub const SCALES: &[f64] = &[
    10.0,
    5.0,
    2.0,
    1.0,
    1.0 / 2.0,
    1.0 / 5.0,
    1.0 / 10.0,
    1.0 / 20.0,
    1.0 / 25.0,
    1.0 / 50.0,
    1.0 / 100.0,
    1.0 / 200.0,
    1.0 / 500.0,
    1.0 / 1000.0,
    1.0 / 2000.0,
    1.0 / 5000.0,
];

/// The scales a gesture stays within (paper over model).
pub(super) const SCALE_RANGE: (f64, f64) = (1e-5, 100.0);

/// The largest standard scale showing a subject of `size` (model units) within `room` (paper
/// millimetres); the smallest when even that is too large.
pub(super) fn scale_to_fit(size: DVec2, room: DVec2) -> f64 {
    let fit = (room.x / size.x.max(1e-9)).min(room.y / size.y.max(1e-9));
    SCALES.iter().copied().find(|s| *s <= fit).unwrap_or(*SCALES.last().unwrap())
}

/// `s` with three significant digits as it is written (« 1:3.74 », « 2.35:1 »): what is measured on
/// the paper with the scale written is exact.
pub fn round_scale(s: f64) -> f64 {
    let three = |v: f64| {
        let step = 10f64.powi(v.log10().floor() as i32 - 2);
        // Multiplied by a whole number, or divided by one: no digit of its own added.
        if step < 1.0 { (v / step).round() / (1.0 / step).round() } else { (v / step).round() * step }
    };
    let s = s.clamp(SCALE_RANGE.0, SCALE_RANGE.1);
    if s >= 1.0 { three(s) } else { 1.0 / three(1.0 / s) }
}

/// The largest scale of three significant digits not above `s`.
pub(super) fn round_scale_down(s: f64) -> f64 {
    let r = round_scale(s);
    if r <= s * (1.0 + 1e-12) { r } else { round_scale(s * (1.0 - 0.006)) }
}

/// « 1:10 », « 2:1 », « 1:3,74 ».
pub fn scale_label(scale: f64) -> String {
    let n = |v: f64| skraft_i18n::number(format!("{v:.3}").trim_end_matches('0').trim_end_matches('.'));
    if scale >= 1.0 { format!("{}:1", n(scale)) } else { format!("1:{}", n(1.0 / scale)) }
}
