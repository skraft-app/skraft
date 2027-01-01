//! The user-visible texts of Skraft: one YAML catalog per locale in `/locales` (`fr.yml`
//! is the reference), compiled in by rust-i18n. See docs/ui/texts.md.
//!
//! A key is a dotted path that follows where the text shows in the app: `menu.file.open`,
//! `tool.move.hint.start`, `error.expr.zero_division`. A text takes named values (`%{name}`);
//! a count picks a key or its `_plural` form ([`tp!`]). A text can take another one in,
//! `$t(common.undo)`: generic terms are written once, in `common` ([`resolve`]). Keys are
//! always literals, so the tests check both ways that the code and the catalogs agree,
//! placeholders and references included.
//!
//! Nothing is cached: egui draws every frame, so [`set_locale`] changes the app at once.

mod fold;
mod name_key;

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::RwLock;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

pub use fold::fold;
pub use name_key::NameKey;

// A text a locale lacks is taken in English, then in French.
rust_i18n::i18n!("../../locales", fallback = ["en", "fr"]);

/// The reference locale: every other one has the same keys.
pub const DEFAULT_LOCALE: &str = "fr";

/// The text of `key` in the current locale, its `%{name}` placeholders filled:
/// `t!("menu.edit.undo_op", op = label)`.
#[macro_export]
macro_rules! t {
    ($key:literal) => {
        $crate::translate($key, &[])
    };
    ($key:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::translate($key, &[$((stringify!($name), ::std::string::ToString::to_string(&$value))),+])
    };
}

/// The text of `key`, or of `key_plural`, as `count` asks in the current locale; `%{count}`
/// is filled with it, and the other placeholders as with [`t!`].
#[macro_export]
macro_rules! tp {
    ($key:literal, $count:expr) => {
        $crate::translate_count($key, concat!($key, "_plural"), $count, &[])
    };
    ($key:literal, $count:expr, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::translate_count(
            $key,
            concat!($key, "_plural"),
            $count,
            &[$((stringify!($name), ::std::string::ToString::to_string(&$value))),+],
        )
    };
}

mod keys;
pub use keys::Key;

/// Behind [`t!`]. A missing key shows as itself (the tests make sure none is).
#[doc(hidden)]
pub fn translate(key: &str, args: &[(&str, String)]) -> String {
    with_locale(|locale| translate_in(locale, key, None, args))
}

/// The text of `key` in `locale`, its references resolved and its placeholders filled by
/// `first` then `args`: borrowed from the catalog until the one `String` returned, built once.
fn translate_in(locale: &str, key: &str, first: Option<(&str, &str)>, args: &[(&str, String)]) -> String {
    let text = _rust_i18n_try_translate(locale, key).unwrap_or(Cow::Borrowed(key));
    let text = resolve_at(locale, &text, 0);
    fill(text, first.into_iter().chain(args.iter().map(|(n, v)| (*n, v.as_str()))))
}

/// Opens a reference to another text.
const REFERENCE: &str = "$t(";
/// References inside references, at most (beyond, a cycle: the tests forbid them).
const MAX_DEPTH: usize = 8;

/// Every text of `locale` by key, its references resolved, as the app shows them (the
/// placeholders left): what the user guide's pages quote (docs/guide.md#checks), what the tests
/// compare.
pub fn texts(locale: &str) -> std::collections::BTreeMap<String, String> {
    _rust_i18n_backend()
        .messages_for_locale(locale)
        .unwrap_or_default()
        .into_iter()
        .filter(|(k, _)| !k.starts_with('_')) // the file's own fields (`_version`)
        .map(|(k, v)| (k.into_owned(), resolve(locale, &v)))
        .collect()
}

/// `text` with each `$t(key)` replaced by the text of `key` in `locale`, itself resolved:
/// `"$t(common.undo) %{op}"` → `"Annuler %{op}"`. The placeholders are left for the caller to
/// fill, those of the texts taken in included. An unknown key is left as written.
pub fn resolve(locale: &str, text: &str) -> String {
    resolve_at(locale, text, 0).into_owned()
}

/// [`resolve`], `text` itself when it refers to nothing (or too deep).
fn resolve_at<'a>(locale: &str, text: &'a str, depth: usize) -> Cow<'a, str> {
    let mut found = reference_spans(text).peekable();
    if depth >= MAX_DEPTH || found.peek().is_none() {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut done = 0;
    for (span, key) in found {
        out.push_str(&text[done..span.start]);
        match _rust_i18n_try_translate(locale, key) {
            Some(t) => out.push_str(&resolve_at(locale, &t, depth + 1)),
            None => out.push_str(&text[span.clone()]),
        }
        done = span.end;
    }
    out.push_str(&text[done..]);
    Cow::Owned(out)
}

/// The keys `text` refers to (`$t(key)`), in order.
pub fn references(text: &str) -> Vec<&str> {
    reference_spans(text).map(|(_, key)| key).collect()
}

/// Each `$t(key)` of `text`, in order: where it is written, its key. A `$t(` never closed ends
/// them.
fn reference_spans(text: &str) -> impl Iterator<Item = (Range<usize>, &str)> {
    let mut from = 0;
    std::iter::from_fn(move || {
        let start = from + text.get(from..)?.find(REFERENCE)?;
        let key = start + REFERENCE.len();
        let end = key + text[key..].find(')')?;
        from = end + 1;
        Some((start..end + 1, &text[key..end]))
    })
}

/// A whole number, its thousands apart by a narrow no-break space (« 2 542 »): read alike in
/// every language, whatever the system's separators (a count of [`tp!`], an amount).
pub fn integer(n: u64) -> String {
    grouped(&n.to_string(), NARROW_SPACE)
}

/// What sets thousands apart when the system says nothing, or a space.
const NARROW_SPACE: char = '\u{202F}';

/// `digits` by threes from the right, `group` between them.
fn grouped(digits: &str, group: char) -> String {
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 * 3);
    for (k, c) in digits.chars().enumerate() {
        if k > 0 && (digits.len() - k).is_multiple_of(3) {
            out.push(group);
        }
        out.push(c);
    }
    out
}

/// Behind [`tp!`].
#[doc(hidden)]
pub fn translate_count(one: &str, many: &str, count: usize, args: &[(&str, String)]) -> String {
    let n = integer(count as u64);
    with_locale(|locale| translate_in(locale, if is_plural(locale, count) { many } else { one }, Some(("count", &n)), args))
}

/// `text` with its `%{name}` placeholders filled by `args`.
fn fill<'a>(text: Cow<str>, args: impl Iterator<Item = (&'a str, &'a str)>) -> String {
    let (names, values): (Vec<&str>, Vec<Cow<str>>) = args.map(|(n, v)| (n, Cow::Borrowed(v))).unzip();
    if names.is_empty() {
        return text.into_owned();
    }
    // rust-i18n's filling for borrowed values (what its own macro calls): no copy of each.
    rust_i18n::replace_patterns_cow(&text, &names, &values)
}

/// Does `count` take the plural in `locale`? French: from 2 on (0 and 1 are singular);
/// otherwise, the English rule (all but 1). Languages with more forms need more than
/// `_plural`.
pub fn is_plural(locale: &str, count: usize) -> bool {
    match language(locale) {
        "fr" => count > 1,
        _ => count != 1,
    }
}

fn language(locale: &str) -> &str {
    locale.split(['-', '_']).next().unwrap_or(locale)
}

/// The locales there is a catalog for, sorted.
pub fn available_locales() -> Vec<String> {
    _rust_i18n_available_locales().into_iter().map(|l| l.into_owned()).collect()
}

/// May `locale` lag behind the reference between two versions? All but French and English, the
/// ones written with the code: what the others lack shows in English, and they are caught up at
/// a version's tag (docs/ui/texts.md#catching-up).
pub fn may_lag(locale: &str) -> bool {
    ![DEFAULT_LOCALE, SYSTEM_FALLBACK].contains(&locale)
}

/// Whether the checks hold the translations too, the interface's and the guide's:
/// `SKRAFT_GUIDE_STRICT` set, as before a version's tag (`scripts/check.sh --release`).
/// Otherwise they may lag behind the French between two versions, and are brought up to date
/// at the tag (docs/ui/texts.md#catching-up, docs/guide.md#translations).
pub fn translations_held() -> bool {
    std::env::var_os("SKRAFT_GUIDE_STRICT").is_some_and(|v| !v.is_empty() && v != "0")
}

/// The names of the placeholders `%{name}` of `text`.
fn placeholders(text: &str) -> BTreeSet<&str> {
    text.split("%{").skip(1).filter_map(|t| t.split_once('}')).map(|(name, _)| name).collect()
}

/// Where the catalog of `locale` differs from the reference: the keys it lacks, those it has
/// too many, the texts with other placeholders, the references to a key it lacks. Empty: it is
/// whole.
pub fn lag(locale: &str) -> Vec<String> {
    let (reference, other) = (texts(DEFAULT_LOCALE), texts(locale));
    let mut found = Vec::new();
    for (key, text) in &reference {
        match other.get(key) {
            None => found.push(format!("{locale}: `{key}` missing")),
            // A reference left as written leads to no key of any locale read.
            Some(t) if !references(t).is_empty() => found.push(format!("{locale}: `{key}`: a reference leads nowhere")),
            Some(t) if placeholders(t) != placeholders(text) => found.push(format!("{locale}: `{key}`: other placeholders")),
            _ => {}
        }
    }
    found.extend(other.keys().filter(|k| !reference.contains_key(*k)).map(|k| format!("{locale}: `{k}` is not in {DEFAULT_LOCALE}.yml")));
    found
}

/// The current locale; empty: [`DEFAULT_LOCALE`]. Ours, not rust-i18n's, which starts in
/// English.
static LOCALE: RwLock<String> = RwLock::new(String::new());

/// The current locale, among the available ones ([`DEFAULT_LOCALE`] until one is set).
pub fn locale() -> String {
    with_locale(str::to_owned)
}

/// `f` given the current locale, read in place: no copy of it for each text.
fn with_locale<R>(f: impl FnOnce(&str) -> R) -> R {
    let current = LOCALE.read().unwrap_or_else(|e| e.into_inner());
    f(if current.is_empty() { DEFAULT_LOCALE } else { &current })
}

/// Changes the language of every text from now on. An unknown locale falls back to
/// [`DEFAULT_LOCALE`].
pub fn set_locale(locale: &str) {
    let known = _rust_i18n_backend().translate(locale, "locale.name").is_some();
    *LOCALE.write().unwrap_or_else(|e| e.into_inner()) = if known { locale.to_owned() } else { String::new() };
}

/// Runs `f` with the texts in `locale`, then puts the locale back: for a program writing every
/// language in turn (the user guide's site), doing nothing else meanwhile.
pub fn in_locale<R>(locale: &str, f: impl FnOnce() -> R) -> R {
    let before = self::locale();
    set_locale(locale);
    let r = f();
    set_locale(&before);
    r
}

/// The locale of a system none of whose languages has a catalog.
pub const SYSTEM_FALLBACK: &str = "en";

/// The locale for a system preferring `languages`, best first (BCP 47 tags, `fr-CA`, or POSIX
/// ones, `fr_CA.UTF-8`): the first one with a catalog, matched by its language (`fr-CA` takes
/// `fr`), else [`SYSTEM_FALLBACK`].
pub fn system_locale<S: AsRef<str>>(languages: &[S]) -> String {
    let available = available_locales();
    languages
        .iter()
        .find_map(|l| available.iter().find(|a| language(a).eq_ignore_ascii_case(language(l.as_ref()))))
        .cloned()
        .unwrap_or_else(|| SYSTEM_FALLBACK.to_owned())
}

/// A locale's name in itself (`Français`), for the language menu.
pub fn locale_name(locale: &str) -> String {
    _rust_i18n_try_translate(locale, "locale.name").map(|t| t.into_owned()).unwrap_or_else(|| locale.to_owned())
}

/// The ellipsis that ends a menu item opening a dialog or a text still going on. Never in a
/// catalog: added by the code, the same for every language.
pub const ELLIPSIS: &str = "…";

/// `text` followed by [`ELLIPSIS`]: `Ouvrir…`.
pub fn ellipsis(text: impl Into<String>) -> String {
    let mut text = text.into();
    text.push_str(ELLIPSIS);
    text
}

/// A number as the system writes it: `12,5` with a decimal comma. `text` is Rust's own
/// formatting of it (`12.5`).
pub fn number(text: &str) -> String {
    text.replace('.', decimal_separator().encode_utf8(&mut [0; 4]))
}

/// The separators of numbers are the system's regional settings, not the texts' language
/// (French texts on a system writing `12.5`): the app reads them at start
/// ([`set_separators`]); until then, and headless, `,` and `;`.
static DECIMAL: AtomicU32 = AtomicU32::new(',' as u32);
static LIST: AtomicU32 = AtomicU32::new(';' as u32);

/// Sets the system's decimal separator, and its list separator when it has one (Windows);
/// otherwise the list separator follows from the decimal one ([`list_separator_for`]).
pub fn set_separators(decimal: char, list: Option<char>) {
    let decimal = if decimal.is_alphanumeric() || decimal.is_whitespace() { ',' } else { decimal };
    DECIMAL.store(decimal as u32, Ordering::Relaxed);
    LIST.store(list_separator_for(decimal, list) as u32, Ordering::Relaxed);
}

thread_local! {
    /// Separators for this thread only ([`with_separators`]).
    static SEPARATORS: std::cell::Cell<Option<(char, char)>> = const { std::cell::Cell::new(None) };
}

/// Runs `f` with these separators on this thread only, as [`set_separators`] would set them:
/// for tests, which run side by side.
pub fn with_separators<R>(decimal: char, list: Option<char>, f: impl FnOnce() -> R) -> R {
    let before = SEPARATORS.replace(Some((decimal, list_separator_for(decimal, list))));
    let r = f();
    SEPARATORS.set(before);
    r
}

/// The decimal separator numbers are written with (`,` or `.`, as the system says).
pub fn decimal_separator() -> char {
    match SEPARATORS.get() {
        Some((d, _)) => d,
        None => char::from_u32(DECIMAL.load(Ordering::Relaxed)).unwrap_or(','),
    }
}

/// The separator of typed lists besides `;` (always one), and the one lists are written
/// with: `;`, or `,` on a system writing `12.5` — `,` is then no decimal point in what is
/// typed.
pub fn list_separator() -> char {
    match SEPARATORS.get() {
        Some((_, l)) => l,
        None => char::from_u32(LIST.load(Ordering::Relaxed)).unwrap_or(';'),
    }
}

/// The list separator of a system with `decimal` and, if it has one, `list`: only `;` or
/// `,` (a typed list takes nothing else), never the decimal separator; without one, `,`
/// when the decimal separator is not (as spreadsheets do).
pub fn list_separator_for(decimal: char, list: Option<char>) -> char {
    match list {
        Some(l @ (';' | ',')) if l != decimal => l,
        _ if decimal == ',' => ';',
        _ => ',',
    }
}

/// How the system writes an amount of money, its regional settings again, whatever the
/// currency: `1 240,00 €`, `€1,240.00`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoneyFormat {
    /// Between the thousands.
    pub group: char,
    /// The symbol before the amount, else after it.
    pub before: bool,
    /// A space between the symbol and the amount.
    pub space: bool,
}

impl MoneyFormat {
    /// Until the app reads the system's, and headless.
    pub const DEFAULT: MoneyFormat = MoneyFormat { group: NARROW_SPACE, before: false, space: true };
}

static MONEY: RwLock<MoneyFormat> = RwLock::new(MoneyFormat::DEFAULT);

thread_local! {
    /// A money format for this thread only ([`with_money_format`]).
    static THREAD_MONEY: std::cell::Cell<Option<MoneyFormat>> = const { std::cell::Cell::new(None) };
}

/// Sets how the system writes money. Any space between the thousands is the narrow no-break one.
pub fn set_money_format(format: MoneyFormat) {
    *MONEY.write().unwrap_or_else(|e| e.into_inner()) = format;
}

/// Runs `f` with this money format on this thread only: for tests, which run side by side.
pub fn with_money_format<R>(format: MoneyFormat, f: impl FnOnce() -> R) -> R {
    let before = THREAD_MONEY.replace(Some(format));
    let r = f();
    THREAD_MONEY.set(before);
    r
}

fn money_format() -> MoneyFormat {
    THREAD_MONEY.get().unwrap_or_else(|| *MONEY.read().unwrap_or_else(|e| e.into_inner()))
}

/// `x` as an amount, its thousands apart, as the system writes them: to `decimals`, or, `None`,
/// as it is — none when it is whole, two at least otherwise (`12`, `12,50`, `0,125`).
pub fn amount(x: f64, decimals: Option<usize>) -> String {
    let text = match decimals {
        Some(n) => format!("{:.n$}", x.abs()),
        None => format!("{:.6}", x.abs()).trim_end_matches('0').to_owned(),
    };
    let (whole, part) = text.split_once('.').unwrap_or((&text, ""));
    let decimal = decimal_separator();
    let group = match money_format().group {
        g if g == decimal || g.is_whitespace() => NARROW_SPACE,
        g => g,
    };
    let mut out = String::new();
    if x < 0.0 && text.contains(|c: char| c.is_ascii_digit() && c != '0') {
        out.push('-');
    }
    out.push_str(&grouped(whole, group));
    if !part.is_empty() {
        out.push(decimal);
        out.push_str(part);
        if decimals.is_none() && part.len() == 1 {
            out.push('0');
        }
    }
    out
}

/// An amount of money ([`amount`]) with its currency's `symbol`, on the side the system writes
/// it (`1 240,00 €`, `€1,240.00`). A symbol ending in a letter on the amount's side is always
/// apart (`CHF 12`).
pub fn money(x: f64, symbol: &str, decimals: Option<usize>) -> String {
    let amount = amount(x, decimals);
    if symbol.is_empty() {
        return amount;
    }
    let format = money_format();
    let beside = if format.before { symbol.chars().next_back() } else { symbol.chars().next() };
    let space = if format.space || beside.is_some_and(char::is_alphabetic) { "\u{A0}" } else { "" };
    if !format.before {
        return format!("{amount}{space}{symbol}");
    }
    match amount.strip_prefix('-') {
        Some(positive) => format!("-{symbol}{space}{positive}"),
        None => format!("{symbol}{space}{amount}"),
    }
}

static MAC: AtomicBool = AtomicBool::new(cfg!(target_os = "macos"));

/// Texts that name keys differ on macOS (Option, ⌘) and elsewhere (Ctrl). The app says which
/// it runs on — in the browser too, which `cfg!` cannot tell.
pub fn set_mac(mac: bool) {
    MAC.store(mac, Ordering::Relaxed);
}

pub fn mac() -> bool {
    MAC.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests;
