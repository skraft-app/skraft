//! The guide's pages read for their checks (docs/guide.md#checks): the interface's words they
//! quote between « », the images they show.

use std::path::Path;

use crate::segments::{Status, status};

/// A page of `guide/<language>/`: its file's name and its text.
pub struct Page {
    pub name: String,
    pub text: String,
}

/// The pages of `guide/<language>/`, by name.
pub fn pages(language: &str) -> Result<Vec<Page>, String> {
    skraft_guide_files::files(&crate::guide_dir().join(language), "md")?.iter().map(|p| read(p)).collect()
}

fn read(path: &Path) -> Result<Page, String> {
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or_default().to_string();
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Page { name, text })
}

/// A page of a translation against its French page (docs/guide.md#translations).
pub struct TranslatedPage {
    pub name: String,
    /// Its segments against the French ones: all missing when it is not translated yet.
    pub status: Status,
    /// Not translated yet: no page of that name in the language.
    pub untranslated: bool,
    /// No French page of that name any more.
    pub orphan: bool,
}

impl TranslatedPage {
    pub fn is_clean(&self) -> bool {
        !self.untranslated && !self.orphan && self.status.is_clean()
    }
}

/// The pages of the translation into `language` against the French: each French page, then the
/// translation's pages whose French is gone. A language not started yet (no folder) has every
/// page to translate.
pub fn translation(language: &str) -> Result<Vec<TranslatedPage>, String> {
    let french = pages("fr")?;
    let translated = if crate::guide_dir().join(language).is_dir() { pages(language)? } else { Vec::new() };
    let mut found: Vec<TranslatedPage> = french
        .iter()
        .map(|fr| {
            let tr = translated.iter().find(|t| t.name == fr.name);
            TranslatedPage {
                name: fr.name.clone(),
                status: status(&fr.text, tr.map_or("", |t| t.text.as_str())),
                untranslated: tr.is_none(),
                orphan: false,
            }
        })
        .collect();
    found.extend(translated.iter().filter(|t| !french.iter().any(|f| f.name == t.name)).map(|t| TranslatedPage {
        name: t.name.clone(),
        status: Status::default(),
        untranslated: false,
        orphan: true,
    }));
    Ok(found)
}

/// The quotes a page of `language` puts the interface's words between: « » in French,
/// “ ” in the others.
pub fn quotes(language: &str) -> (char, char) {
    if language == "fr" { ('«', '»') } else { ('“', '”') }
}

/// The languages of the guide: French, then those translated, sorted; French alone when its
/// folder cannot be read.
pub fn languages() -> Vec<String> {
    skraft_guide_files::languages(&crate::guide_dir()).unwrap_or_else(|_| vec!["fr".into()])
}

/// The languages whose pages the checks hold to the app and to the French: every one when
/// [`skraft_i18n::translations_held`], else French only.
pub fn checked_languages() -> Vec<String> {
    if skraft_i18n::translations_held() { languages() } else { vec!["fr".into()] }
}

/// What a page of `language` quotes between its [`quotes`], with the lines they start on
/// (from 1): a quote wrapped over lines read as one, its spaces collapsed and trimmed — the
/// narrow no-break ones French puts inside too. A quote never closed in its paragraph is given
/// whole, its opening quote first, so that no label matches it. Fenced code left out.
pub fn labels(text: &str, language: &str) -> Vec<(usize, String)> {
    let (opening, closing) = quotes(language);
    let mut found = Vec::new();
    // The quote open: its line and what it holds so far.
    let mut open: Option<(usize, String)> = None;
    let mut last = 0;
    for (n, line) in prose(text) {
        // A blank line ends a paragraph: a quote still open there is never closed.
        if (line.trim().is_empty() || n != last + 1)
            && let Some((at, held)) = open.take()
        {
            found.push((at, format!("{opening} {}", tidy(&held))));
        }
        last = n;
        let mut rest = line;
        loop {
            match open.take() {
                Some((at, mut held)) => match rest.find(closing) {
                    Some(j) => {
                        held.push(' ');
                        held.push_str(&rest[..j]);
                        found.push((at, tidy(&held)));
                        rest = &rest[j + closing.len_utf8()..];
                    }
                    None => {
                        held.push(' ');
                        held.push_str(rest);
                        open = Some((at, held));
                        break;
                    }
                },
                None => match rest.find(opening) {
                    Some(i) => {
                        open = Some((n, String::new()));
                        rest = &rest[i + opening.len_utf8()..];
                    }
                    None => break,
                },
            }
        }
    }
    if let Some((at, held)) = open {
        found.push((at, format!("{opening} {}", tidy(&held))));
    }
    found
}

/// A quote's words: its spaces (the narrow no-break ones too) collapsed to one and trimmed.
fn tidy(text: &str) -> String {
    text.split(|c: char| c.is_whitespace() || c == '\u{202f}').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// The images `text` shows from `images/<language>/`, by their names without `.png`, with
/// their lines. Fenced code left out.
pub fn images(text: &str, language: &str) -> Vec<(usize, String)> {
    let prefix = format!("](../images/{language}/");
    let mut found = Vec::new();
    for (n, line) in prose(text) {
        let mut rest = line;
        while let Some(i) = rest.find(&prefix) {
            let after = &rest[i + prefix.len()..];
            let Some(j) = after.find(')') else { break };
            let target = &after[..j];
            found.push((n, target.strip_suffix(".png").unwrap_or(target).to_string()));
            rest = &after[j..];
        }
    }
    found
}

/// Whether `label` is one of `texts`, as the app shows it: a text's `%{…}` (the app's name, a
/// count) standing for any words (« À propos de Skraft » is `À propos de %{app}`).
/// The last one may stand for none (« Éditer le corps » is `Éditer le corps %{name}`), and the
/// ellipsis the code adds is let go. A text of placeholders only (`%{title} : %{detail}`) is no
/// label's: it would fit any.
pub fn is_text<'a>(label: &str, texts: impl IntoIterator<Item = &'a String>) -> bool {
    let label = label.strip_suffix('…').unwrap_or(label);
    texts.into_iter().any(|t| label == t || (has_words(t) && (fits(label, t) || without_last(t) == Some(label))))
}

/// Whether `label` has words the catalog can hold: not « + », « 16:9 » nor « Ø 24 », nor the
/// acronyms no language translates (« PNG »).
pub fn is_worded(label: &str) -> bool {
    label.split(|c: char| !c.is_alphabetic()).any(|w| w.chars().count() > 1 && w.chars().any(char::is_lowercase))
}

/// `text` without the placeholder that ends it, its only one.
fn without_last(text: &str) -> Option<&str> {
    let (fixed, placeholder) = text.split_once("%{")?;
    (placeholder.find('}') == Some(placeholder.len() - 1)).then(|| fixed.trim_end())
}

/// Whether `text` has words of its own, outside its placeholders.
fn has_words(text: &str) -> bool {
    text.split("%{").enumerate().any(|(i, p)| {
        let fixed = if i == 0 { p } else { p.split_once('}').map_or(p, |(_, rest)| rest) };
        fixed.chars().any(char::is_alphabetic)
    })
}

/// Does `label` fit the template `text`: its fixed parts in order, each `%{…}` any words.
fn fits(label: &str, text: &str) -> bool {
    let parts: Vec<&str> =
        text.split("%{").enumerate().map(|(i, p)| if i == 0 { p } else { p.split_once('}').map_or(p, |(_, rest)| rest) }).collect();
    if parts.len() == 1 {
        return label == text;
    }
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if !label.starts_with(first) || !label.ends_with(last) || label.len() < first.len() + last.len() {
        return false;
    }
    let mut rest = &label[first.len()..label.len() - last.len()];
    for part in &parts[1..parts.len() - 1] {
        match rest.find(part) {
            Some(i) => rest = &rest[i + part.len()..],
            None => return false,
        }
    }
    true
}

/// The lines of `text` outside fenced code, numbered from 1.
fn prose(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut fenced = false;
    text.lines().enumerate().filter_map(move |(i, line)| {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            return None;
        }
        (!fenced).then_some((i + 1, line))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_read_between_guillemets() {
        let text = "Choisir « Cuboïde », puis «\u{202f}Construire\u{202f}».\n```\n« code »\n```\nEt « Liste des pièces ».";
        assert_eq!(labels(text, "fr"), [(1, "Cuboïde".into()), (1, "Construire".into()), (5, "Liste des pièces".into())]);
    }

    #[test]
    fn a_placeholder_stands_for_any_words() {
        assert!(fits("À propos de Skraft", "À propos de %{app}"));
        assert!(fits("3 pièces", "%{count} pièces"));
        assert!(!fits("À propos", "À propos de %{app}"));
        assert!(fits("Cuboïde", "Cuboïde") && !fits("Cuboïde", "Cuboïdes"));
        let texts = ["%{title} : %{detail}", "%{size}", "%{count} pièces", "+"].map(String::from);
        assert!(is_text("3 pièces", &texts) && is_text("+", &texts));
        assert!(!is_text("No such : label", &texts));
        let texts = ["Modifier", "Éditer le corps %{name}"].map(String::from);
        assert!(is_text("Modifier…", &texts) && is_text("Éditer le corps", &texts) && !is_text("Éditer", &texts));
        assert!(is_worded("Cuboïde") && !is_worded("16:9") && !is_worded("Ø 24") && !is_worded("+") && !is_worded("PNG"));
    }

    #[test]
    fn a_label_wrapped_over_lines_is_one() {
        assert_eq!(labels("choisir « Créer un\nassemblage » ici", "fr"), [(1, "Créer un assemblage".into())]);
        // Never closed in its paragraph: given whole, matching no label.
        assert_eq!(labels("« Cuboïde\n\nsuite « A »", "fr"), [(1, "« Cuboïde".into()), (3, "A".into())]);
        assert_eq!(labels("Choose “Cuboid”, not « Cuboïde ».", "en"), [(1, "Cuboid".into())]);
    }

    #[test]
    fn images_are_read_by_name() {
        let text = "![Une boîte](../images/fr/box-01-made.png)\n![x](../images/en/other.png) ![y](../images/fr/b.png)";
        assert_eq!(images(text, "fr"), [(1, "box-01-made".into()), (2, "b".into())]);
    }
}
