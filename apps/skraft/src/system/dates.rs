//! The clock and calendar dates without a date library, native and web.

use skraft_i18n::t;
use web_time::{SystemTime, UNIX_EPOCH};

/// Now, in seconds since 1970.
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// What is done again every `period` seconds, done at `last`, is due at `now` (or the clock went
/// back): the reads of the network the app makes by itself.
pub fn due(last: u64, now: u64, period: u64) -> bool {
    now < last || now - last >= period
}

/// The date (year, month, day) of a day counted from 1970-01-01 (Howard Hinnant's
/// `civil_from_days`).
pub fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// The day counted from 1970-01-01 of a date (year, month, day): [`civil_from_days`]'s
/// inverse (Howard Hinnant's `days_from_civil`).
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = i64::from(if m > 2 { m - 3 } else { m + 9 });
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The day counted from 1970-01-01 of an ISO date, `2026-12-18` (what follows the day, a time,
/// is let be).
pub fn parse_iso(date: &str) -> Option<i64> {
    let mut parts = date.get(..10)?.split('-');
    let y = parts.next()?.parse().ok()?;
    let m = parts.next()?.parse().ok().filter(|m| (1..=12).contains(m))?;
    let d = parts.next()?.parse().ok().filter(|d| (1..=31).contains(d))?;
    Some(days_from_civil(y, m, d))
}

/// The days from 1970-01-01 to `t` (UTC).
pub fn days(t: SystemTime) -> i64 {
    t.duration_since(UNIX_EPOCH).map_or(0, |d| (d.as_secs() / 86_400) as i64)
}

/// The day `days` from 1970-01-01 in figures, as the texts' language writes it: « 17/12/2026 »,
/// « 12/17/2026 » in American English, « 17.12.2026 » in German.
pub fn format(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    t!("date", day = format!("{d:02}"), month = format!("{m:02}"), year = y)
}

/// Today's date ([`format`], UTC): a drawing's `{date}`, a printed page's.
pub fn today() -> String {
    format(days(SystemTime::now()))
}

/// A duration in the largest unit that fits it, rounded down: what « il y a 5 min » or « 3 h »
/// says, each screen with its own words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span {
    Seconds(u64),
    Minutes(u64),
    Hours(u64),
    Days(u64),
}

/// `seconds` as a [`Span`]: under a minute in seconds, under an hour in minutes, under a day in
/// hours, else in days.
pub fn span(seconds: u64) -> Span {
    match seconds {
        s if s < 60 => Span::Seconds(s),
        s if s < 3600 => Span::Minutes(s / 60),
        s if s < 86_400 => Span::Hours(s / 3600),
        s => Span::Days(s / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans() {
        assert_eq!(span(59), Span::Seconds(59));
        assert_eq!(span(60), Span::Minutes(1));
        assert_eq!(span(3599), Span::Minutes(59));
        assert_eq!(span(7200), Span::Hours(2));
        assert_eq!(span(86_400 * 3 + 5), Span::Days(3));
    }

    #[test]
    fn due_after_its_period() {
        assert!(due(0, 60, 60));
        assert!(!due(100, 159, 60));
        assert!(due(100, 160, 60));
        assert!(due(100, 50, 60), "the clock went back");
    }

    #[test]
    fn dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        assert_eq!(civil_from_days(20_774), (2026, 11, 17));
        for (locale, text) in [("fr", "17/11/2026"), ("en", "11/17/2026"), ("de", "17.11.2026")] {
            assert_eq!(skraft_i18n::in_locale(locale, || format(20_774)), text);
        }
        assert_eq!(days(UNIX_EPOCH + std::time::Duration::from_secs(20_774 * 86_400 + 3_600)), 20_774);
    }

    #[test]
    fn iso_dates_read_back() {
        for day in [0, 11_016, 20_774, -1, 50_000] {
            let (y, m, d) = civil_from_days(day);
            assert_eq!(days_from_civil(y, m, d), day);
        }
        assert_eq!(parse_iso("2026-11-17"), Some(20_774));
        assert_eq!(parse_iso("2026-11-17T10:00:00Z"), Some(20_774));
        assert_eq!(parse_iso("2026-13-01"), None);
        assert_eq!(parse_iso("hier"), None);
    }
}
