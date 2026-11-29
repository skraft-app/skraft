//! A page cut into segments, for its translations (docs/guide.md#translations): a heading, a
//! paragraph, a list, an image, a block of code — the blocks between blank lines, a fenced
//! block whole. A translated page gives each of its segments the fingerprint of the French
//! one it comes from, on a line before it:
//!
//! ```text
//! <!-- src: 3f9a1c0b2d4e -->
//! A part is made of bodies: some add material, others take it away.
//! ```
//!
//! A French segment changed has another fingerprint: its translation is stale, and the tests
//! say which. The fingerprint reads the words only (spaces and line breaks collapsed): a
//! paragraph wrapped again keeps it.

/// A segment of a page: the line it starts on (from 1), its text, its fingerprint.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub line: usize,
    pub text: String,
    pub hash: String,
}

/// The fingerprint of a segment's text: 12 hex digits of its words' BLAKE3.
pub fn fingerprint(text: &str) -> String {
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    blake3::hash(words.as_bytes()).to_hex()[..12].to_string()
}

const MARK_OPEN: &str = "<!-- src: ";
const MARK_CLOSE: &str = " -->";

/// The mark naming a French segment's fingerprint, the line before its translation.
pub fn mark(hash: &str) -> String {
    format!("{MARK_OPEN}{hash}{MARK_CLOSE}")
}

fn read_mark(line: &str) -> Option<&str> {
    line.trim().strip_prefix(MARK_OPEN)?.strip_suffix(MARK_CLOSE)
}

/// The segments of a page (marks left out).
pub fn segments(text: &str) -> Vec<Segment> {
    let mut out = Vec::new();
    let mut block: Vec<&str> = Vec::new();
    let mut start = 0;
    let mut fenced = false;
    let flush = |block: &mut Vec<&str>, start: usize, out: &mut Vec<Segment>| {
        if !block.is_empty() {
            let text = block.join("\n");
            out.push(Segment { line: start, hash: fingerprint(&text), text });
            block.clear();
        }
    };
    for (i, line) in text.lines().enumerate() {
        if read_mark(line).is_some() {
            continue;
        }
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        if line.trim().is_empty() && !fenced {
            flush(&mut block, start, &mut out);
            continue;
        }
        if block.is_empty() {
            start = i + 1;
        }
        block.push(line);
    }
    flush(&mut block, start, &mut out);
    out
}

/// The segments of a translated page, each with the fingerprint its mark names (`None`: a
/// segment with no mark before it).
pub fn translated(text: &str) -> Vec<(Option<String>, Segment)> {
    let mut marks: Vec<(usize, String)> = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if let Some(h) = read_mark(line) {
            marks.push((i + 1, h.to_string()));
        }
    }
    segments(text)
        .into_iter()
        .map(|s| {
            // The mark right above it, blank lines between allowed, no other segment between.
            let src = marks.iter().rev().find(|(at, _)| *at < s.line).and_then(|(at, h)| {
                let between = text.lines().skip(*at).take(s.line - at - 1);
                between.clone().all(|l| l.trim().is_empty()).then(|| h.clone())
            });
            (src, s)
        })
        .collect()
}

/// What a translation of `french` lacks or has too many, in words for the tests and the
/// translator: French segments not translated, translated segments whose French changed or
/// went, segments without a mark, an order not the French one.
#[derive(Debug, Default, PartialEq)]
pub struct Status {
    /// French segments with no translation: to translate.
    pub missing: Vec<Segment>,
    /// Translated segments whose French changed or went (`hash`: the one their mark names).
    pub stale: Vec<(String, Segment)>,
    /// Translated segments with no mark.
    pub unmarked: Vec<Segment>,
    /// The marks are all there but in another order than the French segments.
    pub out_of_order: bool,
}

impl Status {
    pub fn is_clean(&self) -> bool {
        self.missing.is_empty() && self.stale.is_empty() && self.unmarked.is_empty() && !self.out_of_order
    }
}

pub fn status(french: &str, translation: &str) -> Status {
    let fr = segments(french);
    let tr = translated(translation);
    let mut st = Status::default();
    let marks: Vec<String> = tr.iter().filter_map(|(h, _)| h.clone()).collect();
    for s in &fr {
        if !marks.contains(&s.hash) {
            st.missing.push(s.clone());
        }
    }
    for (h, s) in tr {
        match h {
            None => st.unmarked.push(s),
            Some(h) if !fr.iter().any(|f| f.hash == h) => st.stale.push((h, s)),
            Some(_) => {}
        }
    }
    if st.missing.is_empty() && st.stale.is_empty() {
        st.out_of_order = !marks.iter().map(|h| h.as_str()).eq(fr.iter().map(|s| s.hash.as_str()));
    }
    st
}

#[cfg(test)]
mod tests {
    use super::*;

    const FR: &str = "# Titre\n\nUn paragraphe\nsur deux lignes.\n\n```\ncode\n\nencore\n```\n\n- un\n- deux\n";

    #[test]
    fn segments_are_the_blocks() {
        let s = segments(FR);
        let texts: Vec<&str> = s.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(texts, ["# Titre", "Un paragraphe\nsur deux lignes.", "```\ncode\n\nencore\n```", "- un\n- deux"]);
        assert_eq!(s.iter().map(|s| s.line).collect::<Vec<_>>(), [1, 3, 6, 12]);
        // Wrapped again: the same fingerprint.
        assert_eq!(fingerprint("Un paragraphe sur\ndeux lignes."), s[1].hash);
    }

    fn translate(fr: &str, texts: &[&str]) -> String {
        segments(fr).iter().zip(texts).map(|(s, t)| format!("{}\n{t}\n", mark(&s.hash))).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn a_full_translation_is_clean() {
        let en = translate(FR, &["# Title", "A paragraph\non two lines.", "```\ncode\n\nencore\n```", "- one\n- two"]);
        assert!(status(FR, &en).is_clean(), "{:?}", status(FR, &en));
    }

    #[test]
    fn what_changed_is_said() {
        let en = translate(FR, &["# Title", "A paragraph.", "```\ncode\n\nencore\n```", "- one\n- two"]);
        let changed = FR.replace("Un paragraphe", "Un autre paragraphe");
        let st = status(&changed, &en);
        assert_eq!(st.missing.len(), 1);
        assert_eq!(st.missing[0].line, 3);
        assert_eq!(st.stale.len(), 1);
        assert_eq!(st.stale[0].1.text, "A paragraph.");
        // A segment with no mark.
        let st = status(FR, &format!("{en}\nUnmarked.\n"));
        assert_eq!(st.unmarked.len(), 1);
        // Swapped.
        let swapped = translate(FR, &["# Title", "A paragraph.", "```\ncode\n\nencore\n```", "- one\n- two"]);
        let mut parts: Vec<&str> = swapped.split("\n\n<!--").collect();
        parts.swap(1, 3);
        let swapped = parts.join("\n\n<!--");
        assert!(status(FR, &swapped).out_of_order);
    }
}
