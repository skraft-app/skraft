//! The guide's pages hold to the app and to their scenarios (docs/guide.md#checks): every word
//! quoted between its quotes (« » in French, “ ” in the others) is a text of the app in that
//! language, every image shown is a scenario's shot, made for that language, and every shot made
//! is shown. In French; in every language under `SKRAFT_GUIDE_STRICT` (`checked_languages`),
//! the translations catching up at a version's tag (docs/guide.md#translations).

use std::collections::BTreeSet;

use skraft_guide::guide_dir;
use skraft_guide::pages::{checked_languages, images, is_text, is_worded, labels, languages, pages, quotes};

#[test]
fn quoted_words_are_the_apps() {
    let mut unknown = Vec::new();
    for language in checked_languages() {
        let texts: BTreeSet<String> = skraft_i18n::texts(&language).into_values().collect();
        let (opening, closing) = quotes(&language);
        for page in pages(&language).unwrap() {
            for (line, label) in labels(&page.text, &language) {
                // An inference on two things names both: « Guide × arête ».
                if is_worded(&label) && !label.split(" × ").all(|l| is_text(l, &texts)) {
                    unknown.push(format!(
                        "guide/{language}/{}:{line}: {opening}{label}{closing} is no text of locales/{language}.yml",
                        page.name
                    ));
                }
            }
        }
    }
    assert!(unknown.is_empty(), "{}\n(quotes hold the interface's words exactly; other quotes are \"…\")", unknown.join("\n"));
}

#[test]
fn images_are_the_scenarios_shots() {
    let shots: BTreeSet<String> =
        skraft_guide::scenarios().unwrap().iter().flat_map(|s| s.shots().map(str::to_string).collect::<Vec<_>>()).collect();
    let mut problems = Vec::new();
    for language in checked_languages() {
        let dir = guide_dir().join("images").join(&language);
        let mut shown = BTreeSet::new();
        for page in pages(&language).unwrap() {
            for (line, image) in images(&page.text, &language) {
                let at = format!("guide/{language}/{}:{line}", page.name);
                if !shots.contains(&image) {
                    problems.push(format!("{at}: image {image:?} is no scenario's shot"));
                } else if !dir.join(format!("{image}.png")).is_file() {
                    problems.push(format!("{at}: image {image:?} not made (scripts/guide-shots.sh --language {language})"));
                }
                shown.insert(image);
            }
        }
        for shot in shots.difference(&shown) {
            problems.push(format!("shot {shot:?} shown by no page of guide/{language}"));
        }
        let made: BTreeSet<String> = std::fs::read_dir(&dir)
            .map(|entries| entries.filter_map(|e| e.ok()?.file_name().to_str()?.strip_suffix(".png").map(str::to_string)).collect())
            .unwrap_or_default();
        for stale in made.difference(&shots) {
            problems.push(format!("guide/images/{language}/{stale}.png is no scenario's shot any more: delete it"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// An image right after a numbered list's last step belongs to it, indented as the others:
/// at the line's start it would stand out of the list, to its left.
#[test]
fn an_image_after_steps_is_in_the_last_one() {
    let mut problems = Vec::new();
    for language in languages() {
        for page in pages(&language).unwrap() {
            let lines: Vec<&str> = page.text.lines().collect();
            for (i, _) in lines.iter().enumerate().filter(|(_, l)| l.starts_with("![")) {
                // The block before it, marks and blank lines left out: its last line at the
                // line's start a step (`3. …`)?
                let before = lines[..i].iter().rev().skip_while(|l| l.trim().is_empty() || l.starts_with("<!-- src:"));
                let block: Vec<&&str> = before.take_while(|l| !l.trim().is_empty() && !l.starts_with("<!-- src:")).collect();
                let top = block.iter().find(|l| !l.starts_with(' '));
                let is_step = |l: &str| l.split_once(". ").is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
                if top.is_some_and(|l| is_step(l)) {
                    problems.push(format!("guide/{language}/{}:{}: indent this image (3 spaces): it ends the steps", page.name, i + 1));
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
