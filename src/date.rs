//! Proleptic Gregorian calendar dates: validation, ISO 8601 parsing and
//! formatting, day arithmetic and weekdays.

use std::fmt;
use std::str::FromStr;

/// The earliest year a [`Date`] may have.
pub const MIN_YEAR: i64 = 1;

/// The latest year a [`Date`] may have.
pub const MAX_YEAR: i64 = 9999;

/// A calendar date in the proleptic Gregorian calendar. Build one with
/// [`date`] or [`parse_date`] so it is always valid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i64,
    month: i64,
    day: i64,
}

/// A day of the week.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

/// The input is not a valid `YYYY-MM-DD` date.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidDate {
    /// The text that was rejected, or the date written as `YYYY-MM-DD`.
    pub input: String,
    /// Why it was rejected, such as `"day does not exist in that month"`.
    pub reason: &'static str,
}

impl fmt::Display for InvalidDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid date `{}`: {}", self.input, self.reason)
    }
}

impl std::error::Error for InvalidDate {}

/// Whether `year` is a Gregorian leap year.
pub fn is_leap_year(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// The number of days in `month` (1 to 12) of `year`, or 0 for a month out of range.
pub fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// A validated date. Fails when the month or day does not exist, or the year is
/// outside 1 to 9999.
pub fn date(year: i64, month: i64, day: i64) -> Result<Date, InvalidDate> {
    let reason = if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
        "year must be between 1 and 9999"
    } else if !(1..=12).contains(&month) {
        "month must be between 01 and 12"
    } else if day < 1 || day > days_in_month(year, month) {
        "day does not exist in that month"
    } else {
        return Ok(Date { year, month, day });
    };
    Err(InvalidDate {
        input: format_ymd(year, month, day),
        reason,
    })
}

/// Parses an ISO 8601 calendar date written exactly as `YYYY-MM-DD`.
pub fn parse_date(text: &str) -> Result<Date, InvalidDate> {
    let fail = |reason| InvalidDate {
        input: text.to_string(),
        reason,
    };
    let b = text.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return Err(fail("expected YYYY-MM-DD"));
    }
    match (digits(&b[0..4]), digits(&b[5..7]), digits(&b[8..10])) {
        (Some(year), Some(month), Some(day)) => date(year, month, day).map_err(|e| fail(e.reason)),
        _ => Err(fail("expected YYYY-MM-DD")),
    }
}

/// The decimal value of `bytes`, or `None` when any byte is not an ASCII digit.
fn digits(bytes: &[u8]) -> Option<i64> {
    bytes.iter().try_fold(0i64, |value, &b| {
        b.is_ascii_digit().then(|| value * 10 + i64::from(b - b'0'))
    })
}

/// Writes `n` in decimal, left-padded with zeros to `width` digits after any sign.
fn push_padded(out: &mut String, n: i64, width: usize) {
    if n < 0 {
        out.push('-');
    }
    let text = n.unsigned_abs().to_string();
    out.extend(std::iter::repeat_n('0', width.saturating_sub(text.len())));
    out.push_str(&text);
}

fn format_ymd(year: i64, month: i64, day: i64) -> String {
    let mut out = String::with_capacity(10);
    push_padded(&mut out, year, 4);
    out.push('-');
    push_padded(&mut out, month, 2);
    out.push('-');
    push_padded(&mut out, day, 2);
    out
}

impl Date {
    /// A date the caller knows is valid, or that a rule helper computes.
    pub(crate) const fn raw(year: i64, month: i64, day: i64) -> Date {
        Date { year, month, day }
    }

    /// The year, 1 to 9999.
    pub fn year(self) -> i64 {
        self.year
    }

    /// The month, 1 to 12.
    pub fn month(self) -> i64 {
        self.month
    }

    /// The day of the month, starting at 1.
    pub fn day(self) -> i64 {
        self.day
    }

    /// The date as ISO 8601 text, `YYYY-MM-DD`.
    pub fn to_iso(self) -> String {
        format_ymd(self.year, self.month, self.day)
    }

    /// Days since 1970-01-01 (negative before it).
    pub fn to_days(self) -> i64 {
        let y = if self.month <= 2 {
            self.year - 1
        } else {
            self.year
        };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let mp = (self.month + 9) % 12;
        let doy = (153 * mp + 2) / 5 + self.day - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// The date `days` days after 1970-01-01. Valid for dates in years 1 to 9999.
    pub fn from_days(days: i64) -> Date {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i64::from(month <= 2);
        Date { year, month, day }
    }

    /// The date `n` days later (earlier when `n` is negative).
    pub fn add_days(self, n: i64) -> Date {
        Date::from_days(self.to_days() + n)
    }

    /// The day of the week.
    pub fn weekday(self) -> Weekday {
        // 1970-01-01 was a Thursday, index 3 when Monday is 0.
        Weekday::from_index(self.to_days() + 3)
    }
}

impl fmt::Display for Date {
    /// Writes the date as `YYYY-MM-DD`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_iso())
    }
}

impl FromStr for Date {
    type Err = InvalidDate;

    fn from_str(s: &str) -> Result<Date, InvalidDate> {
        parse_date(s)
    }
}

impl Weekday {
    /// Every weekday, Monday first.
    pub const ALL: [Weekday; 7] = [
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
        Weekday::Sunday,
    ];

    /// 0 for Monday through 6 for Sunday.
    pub fn index(self) -> i64 {
        self as i64
    }

    /// The weekday for an index from 0 (Monday) to 6 (Sunday); other values wrap.
    pub fn from_index(i: i64) -> Weekday {
        Weekday::ALL[i.rem_euclid(7) as usize]
    }

    /// The English name, such as `"Monday"`.
    pub fn name(self) -> &'static str {
        match self {
            Weekday::Monday => "Monday",
            Weekday::Tuesday => "Tuesday",
            Weekday::Wednesday => "Wednesday",
            Weekday::Thursday => "Thursday",
            Weekday::Friday => "Friday",
            Weekday::Saturday => "Saturday",
            Weekday::Sunday => "Sunday",
        }
    }
}

impl fmt::Display for Weekday {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_years_follow_the_gregorian_rule() {
        assert!(is_leap_year(2024));
        assert!(is_leap_year(2000));
        assert!(!is_leap_year(1900));
        assert!(!is_leap_year(2026));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(2026, 4), 30);
        assert_eq!(days_in_month(2026, 13), 0);
    }

    #[test]
    fn parses_and_formats_iso_dates() {
        let d = parse_date("2026-11-26").unwrap();
        assert_eq!((d.year(), d.month(), d.day()), (2026, 11, 26));
        assert_eq!(d.to_iso(), "2026-11-26");
        assert_eq!(parse_date("2024-02-29").unwrap().to_iso(), "2024-02-29");
        assert_eq!(date(5, 1, 9).unwrap().to_iso(), "0005-01-09");
        assert_eq!("2026-11-26".parse::<Date>().unwrap(), d);
        assert_eq!(d.to_string(), "2026-11-26");
    }

    #[test]
    fn rejects_invalid_dates() {
        for text in [
            "2026-02-29",
            "2026-13-01",
            "2026-04-31",
            "2026-00-10",
            "2026-1-01",
            "20261201",
            "2026-12-3x",
            "0000-01-01",
            "",
            "+026-01-01",
            "２０２６-01-01",
        ] {
            assert!(parse_date(text).is_err(), "{text:?} should be rejected");
        }
        let e = parse_date("2026-02-30").unwrap_err();
        assert_eq!(e.input, "2026-02-30");
        assert_eq!(e.reason, "day does not exist in that month");
        assert_eq!(
            parse_date("2026-13-01").unwrap_err().reason,
            "month must be between 01 and 12"
        );
        assert_eq!(
            parse_date("0000-01-01").unwrap_err().reason,
            "year must be between 1 and 9999"
        );
        assert_eq!(
            parse_date("2026/01/01").unwrap_err().reason,
            "expected YYYY-MM-DD"
        );
        assert_eq!(date(-5, 1, 2).unwrap_err().input, "-0005-01-02");
    }

    #[test]
    fn day_numbers_round_trip() {
        assert_eq!(date(1970, 1, 1).unwrap().to_days(), 0);
        assert_eq!(date(2000, 3, 1).unwrap().to_days(), 11017);
        assert_eq!(date(1969, 12, 31).unwrap().to_days(), -1);
        assert_eq!(Date::from_days(20449).to_iso(), "2025-12-27");
        let d = date(2024, 2, 28).unwrap();
        assert_eq!(d.add_days(1).to_iso(), "2024-02-29");
        assert_eq!(d.add_days(2).to_iso(), "2024-03-01");
        assert_eq!(
            date(2026, 3, 1).unwrap().add_days(-1).to_iso(),
            "2026-02-28"
        );
        assert_eq!(date(1, 1, 1).unwrap().add_days(0).to_iso(), "0001-01-01");
        let last = date(9999, 12, 31).unwrap();
        assert_eq!(Date::from_days(last.to_days()).to_iso(), "9999-12-31");
    }

    #[test]
    fn weekdays() {
        let wd = |y, m, d| date(y, m, d).unwrap().weekday();
        assert_eq!(wd(1970, 1, 1), Weekday::Thursday);
        assert_eq!(wd(2026, 11, 26), Weekday::Thursday);
        assert_eq!(wd(2027, 7, 4), Weekday::Sunday);
        assert_eq!(wd(2026, 12, 27), Weekday::Sunday);
        assert_eq!(wd(1969, 12, 28), Weekday::Sunday);
        assert_eq!(wd(1, 1, 1), Weekday::Monday);
        assert_eq!(Weekday::Saturday.name(), "Saturday");
        assert_eq!(Weekday::from_index(-1), Weekday::Sunday);
    }
}
