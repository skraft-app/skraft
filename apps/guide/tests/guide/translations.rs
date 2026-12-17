//! Every translation of the guide is whole and up to date (docs/guide.md#translations): each
//! French page has its page in every language of `guide/`, each French segment its translation
//! under its fingerprint, in the French order, and none whose French changed or went. Held
//! under `SKRAFT_GUIDE_STRICT` only, before a version's tag (`scripts/check.sh --release`):
//! between two versions a translation may lag behind the French.
//! `cargo run --bin skraft-guide -- status <language>` says the same, with the texts to translate.

use skraft_guide::pages::{checked_languages, translation};

#[test]
fn translations_are_whole_and_up_to_date() {
    let mut problems = Vec::new();
    for language in checked_languages().into_iter().filter(|l| l != "fr") {
        for page in translation(&language).unwrap() {
            let name = &page.name;
            if page.orphan {
                problems.push(format!("guide/{language}/{name}: no French page of that name any more"));
                continue;
            }
            if page.untranslated {
                problems.push(format!("guide/{language}/{name}: not translated"));
                continue;
            }
            let st = &page.status;
            let at = |line: usize| format!("guide/{language}/{name}:{line}");
            for s in &st.missing {
                problems.push(format!("guide/fr/{name}:{}: segment not translated into {language}", s.line));
            }
            for (_, s) in &st.stale {
                problems.push(format!("{}: its French changed or went: translate again", at(s.line)));
            }
            for s in &st.unmarked {
                problems.push(format!("{}: a segment with no <!-- src: … --> mark", at(s.line)));
            }
            if st.out_of_order {
                problems.push(format!("guide/{language}/{name}: segments not in the French order"));
            }
        }
    }
    assert!(problems.is_empty(), "{}\n(cargo run --bin skraft-guide -- status <language>)", problems.join("\n"));
}
