use super::*;

/// Marks turned with their view cover their bubbles, not the turned box around them: the
/// composition that holds them is framed on what it shows.
#[test]
fn what_is_turned_covers_no_more_than_it_shows() {
    let (a, b) = (DVec2::new(10.0, 10.0), DVec2::new(110.0, 110.0));
    let bubbles = Extent([Extent::disc(a, 3.0).0, Extent::disc(b, 3.0).0].concat());
    let t = DAffine2::from_angle(std::f64::consts::FRAC_PI_4);
    let (lo, hi) = bubbles.through(t).unwrap();
    let far = b.length();
    assert!(lo.distance(DVec2::new(-3.0, a.length() - 3.0)) < 1e-9 && hi.distance(DVec2::new(3.0, far + 3.0)) < 1e-9, "{lo} {hi}");
    let (lo, hi) = Extent::points([a, b]).through(t).unwrap();
    assert!((hi.x - lo.x).abs() < 1e-9, "a line upright");
}
