//! Every scenario of the guide plays headless to its end, its checks met (docs/guide.md): a
//! page whose steps no longer work fails here.

use std::collections::HashSet;

use skraft_guide::{Headless, play, scenarios};

#[test]
fn every_scenario_plays() {
    let all = scenarios().unwrap();
    assert!(!all.is_empty(), "no scenario in guide/scenarios");
    let failures: Vec<String> = all.iter().filter_map(|s| play(s, &mut Headless::default()).err()).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn image_names_are_unique() {
    let all = scenarios().unwrap();
    let mut seen = HashSet::new();
    for s in &all {
        for shot in s.shots() {
            assert!(seen.insert(shot.to_string()), "image {shot:?} taken twice ({})", s.name);
        }
    }
}
