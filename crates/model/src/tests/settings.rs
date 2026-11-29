//! The document's settings and units (docs/decisions/0003-document-settings-and-user-preferences.md).

use glam::DVec3;

use crate::*;

use super::support::*;

#[test]
fn settings_are_saved_undone_and_merged() {
    let mut h = History::new(Document::new());
    let mut s = h.document().settings().clone();
    s.display.grid = true;
    h.apply(Operation::SetSettings(s.clone())).unwrap();
    s.units.length = LengthUnit::Centimeter;
    h.apply(Operation::SetSettings(s.clone())).unwrap();
    // Two changes in a row: one step.
    assert_eq!(h.journal().count(), 1);
    let back = Document::from_json(&h.document().to_json().unwrap()).unwrap();
    assert_eq!(back.settings(), &s);
    assert!(h.undo());
    assert_eq!(h.document().settings(), &Settings::default());
}

#[test]
fn units_format() {
    let mut u = Units { decimals: 2, symbol: true, ..Default::default() };
    assert_eq!(u.format(12.5), "12,5 mm");
    assert_eq!(u.format(300.0), "300 mm");
    u.length = LengthUnit::Centimeter;
    u.decimals = 1;
    assert_eq!(u.format(1234.0), "123,4 cm");
    assert_eq!(u.format(-0.01), "~ 0 cm");
    u.symbol = false;
    assert_eq!(u.format(1234.0), "123,4");
}

#[test]
fn units_mark_rounded_values() {
    let mut u = Units::default();
    assert_eq!(u.format(600.0), "600");
    assert_eq!(u.format(600.4), "~ 600");
    assert_eq!(u.format(-12.6), "~ -13");
    // Float noise is not a rounding.
    assert_eq!(u.format(0.1 + 0.2 + 299.7), "300");
    u.length = LengthUnit::Inch;
    assert_eq!(u.format(25.4 * 3.0), "3");
    assert_eq!(u.format(25.4 * 3.0 + 0.01), "~ 3");
    // The exact number, for editing: to the model's precision, never marked.
    u.length = LengthUnit::Millimeter;
    assert_eq!(u.exact_number(12.3456), "12,346");
    assert_eq!(u.exact_number(199.999998), "200");
    assert_eq!(u.format(199.999998), "200");
    u.length = LengthUnit::Meter;
    assert_eq!(u.exact_number(1234.5678), "1,234568");
}

#[test]
fn units_exact_number_reads_back_to_the_value() {
    // What a focused length field shows, typed back: within half the precision (a micron) of
    // the value, shown the same again, and never marked rounded when the value shows exactly.
    let values = [0.0, 1.5875, 19.0, 199.999998, 360.555128, 1234.5678, 2438.4, -12.34567, 25.4 * 3.0 + 0.01];
    for length in LengthUnit::ALL {
        for decimals in 0..=6 {
            let u = Units { length, decimals, symbol: false };
            let back = |mm: f64| {
                let text = u.exact_number(mm);
                let typed = measure::coordinate(&text, &u, 0.0).unwrap_or_else(|e| panic!("{text}: {e}"));
                (text, typed)
            };
            for v in values {
                let (text, typed) = back(v);
                assert!((typed - v).abs() <= 0.5e-3 + 1e-9, "{length:?} {decimals}: {v} → {text} → {typed}");
                assert_eq!(u.exact_number(typed), text, "{length:?} {decimals}: {v}");
            }
            // Values shown exactly at these decimals: 1, 37 and 1234 steps of the display.
            let step = length.mm() / 10f64.powi(decimals as i32);
            for n in [1.0, 37.0, 1234.0] {
                let (text, typed) = back(n * step);
                assert!(!u.is_rounded(typed), "{length:?} {decimals}: {} → {text} → {}", u.format(n * step), u.format(typed));
            }
        }
    }
}

#[test]
fn revision_tells_the_saved_state() {
    let mut h = History::new(Document::new());
    assert_eq!(h.revision(), 0);
    add(&mut h, cube(DVec3::ZERO, 10.0));
    add(&mut h, cube(DVec3::splat(20.0), 5.0));
    let saved = h.revision();
    // Undo then another step: same journal length, but not the saved document.
    assert!(h.undo());
    assert_ne!(h.revision(), saved);
    add(&mut h, cube(DVec3::splat(40.0), 5.0));
    assert_eq!(h.journal().count(), 2);
    assert_ne!(h.revision(), saved);
    // Back to the saved state by undo / redo: unmodified again.
    assert!(h.undo());
    let before = h.revision();
    add(&mut h, cube(DVec3::splat(20.0), 5.0));
    assert_ne!(h.revision(), saved, "an equal step redone by hand is still a new state");
    assert!(h.undo());
    assert_eq!(h.revision(), before);
    assert!(h.redo());
    assert_ne!(h.revision(), before);
}

#[test]
fn merged_settings_make_a_new_revision() {
    let mut h = History::new(Document::new());
    let mut s = Settings::default();
    s.display.grid = !s.display.grid;
    h.apply(Operation::SetSettings(s.clone())).unwrap();
    let saved = h.revision();
    s.display.axes = !s.display.axes;
    h.apply(Operation::SetSettings(s)).unwrap();
    assert_eq!(h.journal().count(), 1, "the two settings steps merge");
    assert_ne!(h.revision(), saved);
    // Undoing the merged step goes back before both, redoing returns to the merged state.
    let merged = h.revision();
    assert!(h.undo());
    assert_eq!(h.revision(), 0);
    assert!(h.redo());
    assert_eq!(h.revision(), merged);
}

#[test]
fn the_section_is_a_setting() {
    let mut h = History::new(Document::new());
    let mut s = h.document().settings().clone();
    assert!(s.display.silhouettes && s.display.active_section().is_none());
    s.display.section = Some(Section { origin: DVec3::new(0.0, 0.0, 5.0), normal: DVec3::Z });
    s.display.section_active = true;
    h.apply(Operation::SetSettings(s)).unwrap();
    let sec = h.document().settings().display.active_section().unwrap();
    assert!(sec.cuts(DVec3::new(0.0, 0.0, 6.0)) && !sec.cuts(DVec3::new(0.0, 0.0, 4.0)));
    let back = Document::from_json(&h.document().to_json().unwrap()).unwrap();
    assert_eq!(back.settings(), h.document().settings());
}
