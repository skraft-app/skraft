use super::*;

#[test]
fn a_scale_is_the_one_written() {
    for (s, written) in [(1.0 / 3.738, "1:3,74"), (0.1, "1:10"), (0.0004321, "1:2310"), (2.3456, "2,35:1"), (0.5003, "1:2")] {
        let r = round_scale(s);
        assert_eq!(skraft_i18n::with_separators(',', None, || scale_label(r)), written);
        assert_eq!(parse_scale(written), Some(r), "read back the same");
    }
}

#[test]
fn scales_are_standard_and_fit() {
    // A 2 m table in 210 mm: 1:10.
    assert_eq!(scale_to_fit(DVec2::new(2000.0, 750.0), DVec2::new(210.0, 148.0)), 0.1);
    // A 40 mm part in 210 mm: 5:1.
    assert_eq!(scale_to_fit(DVec2::new(40.0, 10.0), DVec2::new(210.0, 148.0)), 5.0);
    assert_eq!(scale_label(0.1), "1:10");
    assert_eq!(scale_label(5.0), "5:1");
    assert_eq!(scale_label(1.0), "1:1");
}
