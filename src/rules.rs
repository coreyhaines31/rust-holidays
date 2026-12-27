//! Rule helpers that compute a holiday's date for a year: Easter, nth and last
//! weekdays of a month, and the Japanese equinox days.

use crate::date::days_in_month;
use crate::{Date, Weekday};

/// Easter Sunday in the Gregorian calendar (the anonymous Gregorian computus,
/// also known as the Meeus/Jones/Butcher algorithm).
pub fn easter_sunday(year: i64) -> Date {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = (h + l - 7 * m + 114) % 31 + 1;
    Date::raw(year, month, day)
}

/// The `n`th (1-based) `weekday` of `month`, such as the 4th Thursday of November.
/// `n` must name a week the month has.
pub fn nth_weekday(year: i64, month: i64, weekday: Weekday, n: i64) -> Date {
    let first = Date::raw(year, month, 1);
    let offset = (weekday.index() - first.weekday().index()).rem_euclid(7);
    Date::raw(year, month, 1 + offset + (n - 1) * 7)
}

/// The last `weekday` of `month`, such as the last Monday of May.
pub fn last_weekday(year: i64, month: i64, weekday: Weekday) -> Date {
    let last = Date::raw(year, month, days_in_month(year, month));
    let back = (last.weekday().index() - weekday.index()).rem_euclid(7);
    last.add_days(-back)
}

/// The last `weekday` strictly before `year-month-day`, such as the Monday
/// before May 25 (Victoria Day in Canada).
pub fn weekday_before(year: i64, month: i64, day: i64, weekday: Weekday) -> Date {
    let prev = Date::raw(year, month, day).add_days(-1);
    let back = (prev.weekday().index() - weekday.index()).rem_euclid(7);
    prev.add_days(-back)
}

/// The March day of the vernal equinox in Japan Standard Time, from the formula the
/// National Astronomical Observatory of Japan publishes for 1980 to 2099:
/// floor(20.8431 + 0.242194 * (y - 1980) - floor((y - 1980) / 4)).
pub fn japan_vernal_equinox(year: i64) -> Date {
    Date::raw(year, 3, equinox_day(year, 20_843_100))
}

/// The September day of the autumnal equinox in Japan Standard Time:
/// floor(23.2488 + 0.242194 * (y - 1980) - floor((y - 1980) / 4)).
pub fn japan_autumnal_equinox(year: i64) -> Date {
    Date::raw(year, 9, equinox_day(year, 23_248_800))
}

/// The equinox formula in millionths, so it needs no floating point.
fn equinox_day(year: i64, base_millionths: i64) -> i64 {
    let n = year - 1980;
    (base_millionths + 242_194 * n) / 1_000_000 - n / 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easter_sunday_from_the_gregorian_computus() {
        for (year, want) in [
            (2026, "2026-04-05"),
            (2025, "2025-04-20"),
            (2024, "2024-03-31"),
            (2019, "2019-04-21"),
            (2000, "2000-04-23"),
            (2038, "2038-04-25"),
            (2008, "2008-03-23"),
            (1818, "1818-03-22"),
        ] {
            assert_eq!(easter_sunday(year).to_iso(), want);
        }
    }

    #[test]
    fn nth_and_last_weekdays() {
        use Weekday::*;
        assert_eq!(nth_weekday(2026, 11, Thursday, 4).to_iso(), "2026-11-26");
        assert_eq!(nth_weekday(2026, 1, Monday, 3).to_iso(), "2026-01-19");
        assert_eq!(nth_weekday(2026, 9, Monday, 1).to_iso(), "2026-09-07");
        assert_eq!(nth_weekday(2026, 8, Saturday, 1).to_iso(), "2026-08-01");
        assert_eq!(last_weekday(2026, 5, Monday).to_iso(), "2026-05-25");
        assert_eq!(last_weekday(2027, 5, Monday).to_iso(), "2027-05-31");
        assert_eq!(last_weekday(2026, 2, Saturday).to_iso(), "2026-02-28");
        assert_eq!(weekday_before(2026, 5, 25, Monday).to_iso(), "2026-05-18");
        assert_eq!(weekday_before(2027, 5, 25, Monday).to_iso(), "2027-05-24");
    }

    #[test]
    fn japanese_equinox_days() {
        assert_eq!(japan_vernal_equinox(2026).to_iso(), "2026-03-20");
        assert_eq!(japan_autumnal_equinox(2026).to_iso(), "2026-09-23");
        assert_eq!(japan_vernal_equinox(2024).to_iso(), "2024-03-20");
        assert_eq!(japan_autumnal_equinox(2024).to_iso(), "2024-09-22");
        assert_eq!(japan_vernal_equinox(2023).to_iso(), "2023-03-21");
        assert_eq!(japan_autumnal_equinox(2012).to_iso(), "2012-09-22");
    }
}
