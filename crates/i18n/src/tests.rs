//! The code and the catalogs agree: every key the code asks for is in the reference catalog
//! with the placeholders the code fills, every key there is used (by the code or by a
//! `$t(…)` reference), every reference leads somewhere without a cycle, and every other locale
//! has the same keys and placeholders — those that may lag (`may_lag`) under
//! `SKRAFT_GUIDE_STRICT` only, before a version's tag.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::*;

/// Keys read without [`t!`]: the locale's own name ([`locale_name`]).
const READ_DIRECTLY: &[&str] = &["locale.name"];

/// A `t!` or `tp!` call found in the sources.
#[derive(Debug)]
struct Call {
    at: String,
    key: String,
    plural: bool,
    args: BTreeSet<String>,
}

fn catalog(locale: &str) -> BTreeMap<String, String> {
    _rust_i18n_backend()
        .messages_for_locale(locale)
        .unwrap_or_default()
        .into_iter()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .filter(|(k, _)| !k.starts_with('_')) // the file's own fields (`_version`)
        .collect()
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let p = entry.path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

/// The `t!(…)` and `tp!(…)` calls of a source, comments left out (whole comment lines: a
/// call is never written after code on the same line as a comment).
fn calls_in(path: &Path, text: &str) -> Vec<Call> {
    let code: String = text.lines().map(|l| if l.trim_start().starts_with("//") { "" } else { l }).collect::<Vec<_>>().join("\n");
    let b = code.as_bytes();
    let mut calls = Vec::new();
    let mut i = 0;
    while let Some(off) = code[i..].find("!(") {
        let bang = i + off;
        i = bang + 2;
        // The macro's name: `t` or `tp`, not `assert`, `format`…
        let head = code[..bang].trim_end_matches(|c: char| c.is_ascii_alphanumeric() || c == '_').len();
        let plural = match &code[head..bang] {
            "t" => false,
            "tp" => true,
            _ => continue,
        };
        if head > 0 && b[head - 1] == b':' && !code[..head].ends_with("skraft_i18n::") {
            continue; // another crate's `t!`
        }
        let line = code[..bang].lines().count();
        let at = format!("{}:{line}", path.display());
        // The arguments, up to the closing parenthesis (strings skipped).
        let (mut depth, mut j, mut in_str) = (1, i, false);
        while j < b.len() && depth > 0 {
            match b[j] {
                b'\\' if in_str => j += 1,
                b'"' => in_str = !in_str,
                b'(' | b'[' | b'{' if !in_str => depth += 1,
                b')' | b']' | b'}' if !in_str => depth -= 1,
                _ => {}
            }
            j += 1;
        }
        let inner = code[i..j - 1].trim();
        let Some(rest) = inner.strip_prefix('"') else {
            panic!("{at}: a key must be a literal");
        };
        let end = rest.find('"').unwrap();
        let key = rest[..end].to_owned();
        let mut args = BTreeSet::new();
        // Named values: `name = value` at the top level of the call.
        let tail = &rest[end + 1..];
        let (mut depth, mut in_str) = (0, false);
        let t = tail.as_bytes();
        let mut k = 0;
        while k < t.len() {
            match t[k] {
                b'\\' if in_str => k += 1,
                b'"' => in_str = !in_str,
                b'(' | b'[' | b'{' if !in_str => depth += 1,
                b')' | b']' | b'}' if !in_str => depth -= 1,
                b',' if !in_str && depth == 0 => {
                    let item = tail[k + 1..].trim_start();
                    let name: String = item.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                    let after = item[name.len()..].trim_start();
                    if !name.is_empty() && after.starts_with('=') && !after.starts_with("==") {
                        args.insert(name);
                    }
                }
                _ => {}
            }
            k += 1;
        }
        calls.push(Call { at, key, plural, args });
    }
    calls
}

fn all_calls() -> Vec<Call> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    sources(&root.join("apps"), &mut files);
    sources(&root.join("crates"), &mut files);
    let mut calls = Vec::new();
    // This file's own examples are not calls.
    files.retain(|f| !f.ends_with("i18n/src/tests.rs"));
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        calls.extend(calls_in(&f, &text));
    }
    calls
}

#[test]
fn the_scanner_reads_calls() {
    let src = "let a = t!(\"a.b\");\n// t!(\"commented\")\nlet b = tp!(\"c.d\", n, name = f(x, y), other = \"=\");\nassert!(x);";
    let calls = calls_in(Path::new("x.rs"), src);
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert_eq!((calls[0].key.as_str(), calls[0].plural, calls[0].args.len()), ("a.b", false, 0));
    assert_eq!((calls[1].key.as_str(), calls[1].plural), ("c.d", true));
    assert_eq!(calls[1].args, ["name", "other"].map(String::from).into());
}

#[test]
fn the_code_and_the_reference_catalog_agree() {
    let fr = texts(DEFAULT_LOCALE);
    assert!(!fr.is_empty());
    let calls = all_calls();
    assert!(calls.len() > 100, "the sources were not found ({} calls)", calls.len());
    let mut problems = Vec::new();
    let mut used: BTreeSet<String> = READ_DIRECTLY.iter().map(|k| k.to_string()).collect();
    for c in &calls {
        let forms = if c.plural { vec![c.key.clone(), format!("{}_plural", c.key)] } else { vec![c.key.clone()] };
        let mut wanted = BTreeSet::new();
        for form in &forms {
            used.insert(form.clone());
            match fr.get(form) {
                None => problems.push(format!("{}: `{form}` is not in {DEFAULT_LOCALE}.yml", c.at)),
                Some(text) => {
                    let given: BTreeSet<String> = c.args.iter().cloned().chain(c.plural.then(|| "count".to_owned())).collect();
                    for p in placeholders(text).into_iter().filter(|p| !given.contains(*p)) {
                        problems.push(format!("{}: `{form}` wants %{{{p}}}, not given", c.at));
                    }
                    wanted.extend(placeholders(text).into_iter().map(str::to_owned));
                }
            }
        }
        if forms.iter().all(|f| fr.contains_key(f)) {
            for a in c.args.difference(&wanted) {
                problems.push(format!("{}: `{}` has no %{{{a}}}", c.at, c.key));
            }
        }
    }
    // The user guide's parts take their words from the keys their headings name
    // (guide/README.md, docs/guide.md#on-the-web).
    let guide = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../guide/README.md")).expect("guide/README.md");
    for heading in guide.lines().filter(|l| l.starts_with("### ") || l.starts_with("#### ")) {
        used.extend(heading.split('`').skip(1).step_by(2).map(str::to_owned));
    }
    // A text taken in by another one is used.
    used.extend(catalog(DEFAULT_LOCALE).values().flat_map(|t| references(t).into_iter().map(str::to_owned).collect::<Vec<_>>()));
    for k in fr.keys().filter(|k| !used.contains(*k)) {
        problems.push(format!("`{k}` in {DEFAULT_LOCALE}.yml is not used"));
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// The locales held to the reference: all when [`translations_held`], else those that may not lag.
fn held_locales() -> Vec<String> {
    available_locales().into_iter().filter(|l| translations_held() || !may_lag(l)).collect()
}

#[test]
fn every_locale_held_has_the_reference_keys_and_placeholders() {
    let problems: Vec<String> = held_locales().iter().filter(|l| *l != DEFAULT_LOCALE).flat_map(|l| lag(l)).collect();
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

#[test]
fn a_text_a_locale_lacks_shows_in_english() {
    assert!(held_locales().contains(&"en".to_owned()) && may_lag("de"));
    // No catalog at all: every text is lacking.
    assert_eq!(translate_in("xx", "key.shift", None, &[]), "Shift");
    assert!(lag("xx").contains(&"xx: `key.shift` missing".to_owned()));
}

/// Every `$t(key)` leads to a text of the same locale, and no text takes itself in, even
/// through others.
#[test]
fn references_lead_somewhere_without_a_cycle() {
    let held = held_locales();
    let mut problems = Vec::new();
    for locale in available_locales() {
        let texts = catalog(&locale);
        for (key, text) in &texts {
            for r in references(text) {
                if !texts.contains_key(r) && held.contains(&locale) {
                    problems.push(format!("{locale}: `{key}` refers to `{r}`, which is not there"));
                }
            }
            // Depth first from `key`: a path that comes back to a key on it is a cycle.
            let mut stack = vec![(key.as_str(), vec![key.as_str()])];
            while let Some((at, path)) = stack.pop() {
                for r in texts.get(at).map(|t| references(t)).unwrap_or_default() {
                    if path.contains(&r) {
                        problems.push(format!("{locale}: cycle {} → {r}", path.join(" → ")));
                    } else if texts.contains_key(r) {
                        stack.push((r, [path.clone(), vec![r]].concat()));
                    }
                }
            }
        }
    }
    problems.dedup();
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

#[test]
fn references_are_resolved() {
    let fr = catalog(DEFAULT_LOCALE);
    let (key, text) = fr.iter().find(|(_, t)| !references(t).is_empty()).expect("a text with a reference");
    let shown = translate(key, &[]);
    assert!(!shown.contains("$t("), "{key}: {text} → {shown}");
    assert_eq!(references("$t(a.b) et $t(c)"), ["a.b", "c"]);
    assert_eq!(resolve(DEFAULT_LOCALE, "$t(no.such.key) !"), "$t(no.such.key) !");
}

#[test]
fn no_catalog_holds_an_ellipsis() {
    let found: Vec<String> = available_locales()
        .iter()
        .flat_map(|l| catalog(l).into_iter().filter(|(_, t)| t.contains(ELLIPSIS)).map(move |(k, _)| format!("{l}: `{k}`")))
        .collect();
    assert!(found.is_empty(), "the code adds the ellipsis (`ellipsis`), not the catalog:\n{}", found.join("\n"));
}

/// Parts of words that only British English writes so: the spellings that came back most, not a
/// dictionary.
const BRITISH: &[&str] = &[
    "aluminium",
    "analyse",
    "behaviour",
    "cancelled",
    "cancelling",
    "catalogue",
    "centre",
    "centring",
    "colour",
    "customis",
    "favourite",
    "grey",
    "initialis",
    "labelled",
    "labelling",
    "licence",
    "metre",
    "modelled",
    "modeller",
    "modelling",
    "neighbour",
    "normalis",
    "optimis",
    "organis",
    "panelled",
    "panelling",
    "recognis",
];

/// The British spelling a text holds, its placeholders left out: their names are the code's.
fn british(text: &str) -> Option<&'static str> {
    let mut words = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("%{") {
        words.push_str(before);
        rest = after.split_once('}').map_or("", |(_, r)| r);
    }
    words.push_str(rest);
    let words = words.to_lowercase();
    BRITISH.iter().copied().find(|b| words.contains(b))
}

#[test]
fn the_english_catalog_is_american() {
    assert_eq!(british("Remove the Colour"), Some("colour"));
    assert_eq!(british("%{colour} at the center"), None, "a placeholder is no text");
    let found: Vec<String> = catalog("en").into_iter().filter_map(|(k, t)| british(&t).map(|b| format!("`{k}`: {b}… in {t:?}"))).collect();
    assert!(found.is_empty(), "locales/en.yml is in American English only (docs/english.md):\n{}", found.join("\n"));
}

#[test]
fn list_separators() {
    assert_eq!(list_separator_for(',', None), ';');
    assert_eq!(list_separator_for('.', None), ',');
    assert_eq!(list_separator_for('.', Some(';')), ';');
    assert_eq!(list_separator_for(',', Some(',')), ';', "never the decimal separator");
    assert_eq!(list_separator_for('.', Some('|')), ',', "only `;` or `,`");
    assert_eq!(list_separator_for('٫', None), ',');
    let english = with_separators('.', None, || (number("-12.5"), list_separator()));
    assert_eq!(english, ("-12.5".to_owned(), ','));
    assert_eq!((decimal_separator(), list_separator()), (',', ';'), "for the closure only");
}

#[test]
fn money_as_the_system_writes_it() {
    assert_eq!(money(1240.0, "€", Some(2)), "1\u{202F}240,00\u{A0}€");
    assert_eq!(money(1_234_567.5, "€", Some(0)), "1\u{202F}234\u{202F}568\u{A0}€");
    // As it is: no needless decimals, but never a single one.
    assert_eq!([12.0, 12.5, 0.125, 0.0].map(|x| amount(x, None)), ["12", "12,50", "0,125", "0"]);
    assert_eq!([-0.001, -12.0].map(|x| amount(x, Some(2))), ["0,00", "-12,00"], "no -0");
    let english = MoneyFormat { group: ',', before: true, space: false };
    with_separators('.', None, || {
        with_money_format(english, || {
            assert_eq!(money(1240.0, "€", Some(2)), "€1,240.00");
            assert_eq!(money(-5.0, "$", None), "-$5");
            assert_eq!(money(12.0, "CHF", None), "CHF\u{A0}12", "a word apart from the amount");
            assert_eq!(money(12.0, "", None), "12");
        });
    });
    with_money_format(english, || assert_eq!(amount(1240.5, None), "1\u{202F}240,50", "never the decimal separator"));
}

#[test]
fn plurals() {
    assert!(!is_plural("fr", 0) && !is_plural("fr", 1) && is_plural("fr", 2));
    assert!(is_plural("en", 0) && !is_plural("en-GB", 1) && is_plural("en", 2));
}

#[test]
fn texts_numbers_and_the_locale() {
    assert_eq!(locale(), DEFAULT_LOCALE);
    assert_eq!(fill("%{a} et %{b}".into(), [("a", "1"), ("b", "2")].into_iter()), "1 et 2");
    assert_eq!(translate("no.such.key", &[]), "no.such.key");
    assert_eq!(locale_name("fr"), "Français");
    assert_eq!(number("-12.5"), "-12,5");
    assert_eq!(integer(999), "999");
    assert_eq!(integer(2_542), "2\u{202F}542");
    assert_eq!(integer(1_234_567), "1\u{202F}234\u{202F}567");
    assert_eq!((decimal_separator(), list_separator()), (',', ';'));
    assert_eq!(ellipsis("Ouvrir"), "Ouvrir…");
    assert!(available_locales().contains(&DEFAULT_LOCALE.to_owned()));
    assert!(available_locales().contains(&SYSTEM_FALLBACK.to_owned()));
}

#[test]
fn a_text_in_another_locale_then_back() {
    assert_eq!(in_locale("en", || translate("key.shift", &[])), "Shift");
    assert_eq!(locale(), DEFAULT_LOCALE);
}

#[test]
fn the_systems_languages_pick_the_locale() {
    assert_eq!(system_locale(&["fr-CA", "en-US"]), "fr");
    assert_eq!(system_locale(&["ja-JP", "en-GB", "fr"]), "en");
    assert_eq!(system_locale(&["ja-JP", "FR_be.UTF-8"]), "fr");
    assert_eq!(system_locale(&["ko-KR", "ja"]), SYSTEM_FALLBACK);
    assert_eq!(system_locale(&["de-AT", "en"]), "de");
    assert_eq!(system_locale::<&str>(&[]), SYSTEM_FALLBACK);
}

/// Allocations counted, for [`bench_texts`].
mod counting {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering};

    pub static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

    struct Counting;

    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
            unsafe { System.alloc(layout) }
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            unsafe { System.dealloc(ptr, layout) }
        }
    }

    #[global_allocator]
    static COUNTING: Counting = Counting;
}

/// What a text costs, as egui asks for it every frame: its time and its allocations, plain,
/// filled, taking another in, counted (ignored; run with
/// `cargo nextest run --workspace --run-ignored only bench_texts --no-capture`).
#[test]
#[ignore]
fn bench_texts() {
    use std::sync::atomic::Ordering;
    let n = 200_000;
    let run = |what: &str, f: &dyn Fn() -> String| {
        let before = counting::ALLOCATIONS.load(Ordering::Relaxed);
        let t = std::time::Instant::now();
        let mut length = 0;
        for _ in 0..n {
            length += std::hint::black_box(f()).len();
        }
        let ns = t.elapsed().as_secs_f64() * 1e9 / n as f64;
        let allocations = (counting::ALLOCATIONS.load(Ordering::Relaxed) - before) as f64 / n as f64;
        eprintln!("{what:<28} {ns:>7.1} ns {allocations:>5.2} allocations ({length})");
    };
    run("plain", &|| t!("parts_list.diagram.close"));
    run("filled", &|| t!("parts_list.diagram.failed", error = "x"));
    run("taking another in, filled", &|| t!("menu.edit.undo_op", op = "Déplacer"));
    run("counted", &|| tp!("parts_list.diagram.sheets", 3));
}
