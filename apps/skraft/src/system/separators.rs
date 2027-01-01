//! The separators of numbers, read from the system's regional settings (not from the texts'
//! language): its decimal separator, and its list separator where it has one (Windows); the
//! numbers shown and the lists typed in the measurements box follow them
//! (`skraft_i18n::set_separators`, `skraft_model::measure::list`). Its thousands' separator and
//! the side a currency's symbol goes, for the amounts of money (`skraft_i18n::set_money_format`).

use skraft_i18n::MoneyFormat;

/// What the system says.
struct Read {
    decimal: char,
    list: Option<char>,
    money: MoneyFormat,
}

/// Reads them and gives them to `skraft_i18n`; when the system does not say, the
/// defaults stay (`,` and `;`).
pub fn read() {
    if let Some(Read { decimal, list, money }) = system() {
        log::info!("system separators: decimal {decimal:?}, list {list:?}, {money:?}");
        skraft_i18n::set_separators(decimal, list);
        skraft_i18n::set_money_format(money);
    }
}

/// A money format with what the system says, the default's for what it does not. `group` may be
/// a space, which [`first`] would drop.
fn money(group: Option<&str>, symbol: Option<(bool, bool)>) -> MoneyFormat {
    let (before, space) = symbol.unwrap_or((MoneyFormat::DEFAULT.before, MoneyFormat::DEFAULT.space));
    MoneyFormat { group: group.and_then(|g| g.chars().next()).unwrap_or(MoneyFormat::DEFAULT.group), before, space }
}

/// Whether the symbol is before the amount, and apart from it, in a format such as `¤#,##0.00` or
/// `#,##0.00 ¤` (Unicode's number patterns).
#[cfg(any(target_os = "macos", test))]
fn symbol_in(pattern: &str) -> Option<(bool, bool)> {
    let at = pattern.find('¤')?;
    let digit = pattern.find(['#', '0'])?;
    let before = at < digit;
    let space = match before {
        true => pattern[at + '¤'.len_utf8()..digit].contains(char::is_whitespace),
        false => pattern[..at].ends_with(char::is_whitespace),
    };
    Some((before, space))
}

/// The first character of a separator the system gives.
fn first(text: &str) -> Option<char> {
    text.trim().chars().next()
}

/// macOS: the current locale, the user's own settings included (System Settings › Region); it
/// has no list separator.
#[cfg(target_os = "macos")]
fn system() -> Option<Read> {
    let locale = objc2_foundation::NSLocale::currentLocale();
    let format = objc2_foundation::NSNumberFormatter::new();
    format.setNumberStyle(objc2_foundation::NSNumberFormatterStyle::CurrencyStyle);
    Some(Read {
        decimal: first(&locale.decimalSeparator().to_string())?,
        list: None,
        money: money(Some(&locale.groupingSeparator().to_string()), symbol_in(&format.positiveFormat().to_string())),
    })
}

/// Windows: the user's locale (Region settings), its decimal, list and thousands' separators, and
/// its currency's place.
#[cfg(windows)]
fn system() -> Option<Read> {
    use windows_sys::Win32::Globalization::{GetLocaleInfoEx, LOCALE_ICURRENCY, LOCALE_SDECIMAL, LOCALE_SLIST, LOCALE_STHOUSAND};
    let info = |what: u32| -> Option<String> {
        let mut buffer = [0u16; 8];
        // A null locale name: the user's default locale.
        let n = unsafe { GetLocaleInfoEx(std::ptr::null(), what, buffer.as_mut_ptr(), buffer.len() as i32) };
        (n > 1).then(|| String::from_utf16_lossy(&buffer[..n as usize - 1]))
    };
    // 0: `$1`, 1: `1$`, 2: `$ 1`, 3: `1 $`.
    let symbol = match info(LOCALE_ICURRENCY).as_deref() {
        Some("0") => Some((true, false)),
        Some("1") => Some((false, false)),
        Some("2") => Some((true, true)),
        Some("3") => Some((false, true)),
        _ => None,
    };
    Some(Read {
        decimal: info(LOCALE_SDECIMAL).as_deref().and_then(first)?,
        list: info(LOCALE_SLIST).as_deref().and_then(first),
        money: money(info(LOCALE_STHOUSAND).as_deref(), symbol),
    })
}

/// Linux: the environment's numeric and monetary locales (`LC_ALL`, `LC_NUMERIC`, `LC_MONETARY`,
/// `LANG`), read on this thread only (`uselocale`): the process's C locale stays "C", which other
/// libraries' number formatting may count on. No list separator.
#[cfg(target_os = "linux")]
fn system() -> Option<Read> {
    unsafe {
        let locale = libc::newlocale(libc::LC_NUMERIC_MASK | libc::LC_MONETARY_MASK, c"".as_ptr(), std::ptr::null_mut());
        if locale.is_null() {
            return None;
        }
        let before = libc::uselocale(locale);
        let conv = libc::localeconv();
        let read = conv.as_ref().and_then(|conv| {
            let text = |p: *mut libc::c_char| (!p.is_null()).then(|| std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned());
            // `CHAR_MAX`: the locale does not say (« C »).
            let symbol = match conv.p_cs_precedes as i32 {
                n @ (0 | 1) => Some((n == 1, matches!(conv.p_sep_by_space as i32, 1 | 2))),
                _ => None,
            };
            let decimal = first(&text(conv.decimal_point)?)?;
            Some(Read { decimal, list: None, money: money(text(conv.thousands_sep).as_deref(), symbol) })
        });
        libc::uselocale(before);
        libc::freelocale(locale);
        read
    }
}

/// The browser: its language's number format (`Intl.NumberFormat`), no list separator.
#[cfg(target_arch = "wasm32")]
fn system() -> Option<Read> {
    let parts = |options: &js_sys::Object, x: f64| -> Vec<(String, String)> {
        let format = js_sys::Intl::NumberFormat::new(&js_sys::Array::new(), options);
        let text = |part: &wasm_bindgen::JsValue, key: &str| js_sys::Reflect::get(part, &key.into()).ok()?.as_string();
        format.format_to_parts(x).iter().filter_map(|part| Some((text(&part, "type")?, text(&part, "value")?))).collect()
    };
    let numbers = parts(&js_sys::Object::new(), 1_234_567.5);
    let value = |kind: &str| numbers.iter().find(|(k, _)| k == kind).map(|(_, v)| v.as_str());
    let options = js_sys::Object::new();
    for (key, value) in [("style", "currency"), ("currency", "EUR")] {
        js_sys::Reflect::set(&options, &key.into(), &value.into()).ok()?;
    }
    let amount = parts(&options, 1.5);
    let at = |kind: &str| amount.iter().position(|(k, _)| k == kind);
    let symbol = at("currency").zip(at("integer")).map(|(symbol, integer)| {
        let beside = if symbol < integer { symbol + 1 } else { symbol - 1 };
        (symbol < integer, amount.get(beside).is_some_and(|(k, v)| k == "literal" && v.contains(char::is_whitespace)))
    });
    Some(Read { decimal: first(value("decimal")?)?, list: None, money: money(value("group"), symbol) })
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows, target_arch = "wasm32")))]
fn system() -> Option<Read> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_symbol_s_place_in_a_pattern() {
        assert_eq!(symbol_in("¤#,##0.00"), Some((true, false)));
        assert_eq!(symbol_in("#,##0.00\u{A0}¤"), Some((false, true)));
        assert_eq!(symbol_in("¤\u{A0}#,##0.00"), Some((true, true)));
        assert_eq!(symbol_in("#,##0.00"), None);
    }

    #[test]
    fn the_system_says_or_the_default_stays() {
        assert_eq!(money(None, None), MoneyFormat::DEFAULT);
        assert_eq!(money(Some(""), None), MoneyFormat::DEFAULT);
        assert_eq!(money(Some("."), Some((true, false))), MoneyFormat { group: '.', before: true, space: false });
    }
}
