//! Calendar dates without a date library, native and web.

use web_time::{SystemTime, UNIX_EPOCH};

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

/// The days from 1970-01-01 to `t` (UTC).
pub fn days(t: SystemTime) -> i64 {
    t.duration_since(UNIX_EPOCH).map_or(0, |d| (d.as_secs() / 86_400) as i64)
}

/// The day `days` from 1970-01-01, day/month/year (« 17/12/2026 »).
pub fn format(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    format!("{d:02}/{m:02}/{y}")
}

/// Today's date, day/month/year (UTC): a drawing's `{date}`, a printed page's.
pub fn today() -> String {
    format(days(SystemTime::now()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        assert_eq!(civil_from_days(20_774), (2026, 11, 17));
        assert_eq!(format(20_774), "17/11/2026");
        assert_eq!(days(UNIX_EPOCH + std::time::Duration::from_secs(20_774 * 86_400 + 3_600)), 20_774);
    }
}
