//! Business days: weekdays that are not public holidays.

use std::collections::HashSet;

use crate::{
    check_year, in_year, is_holiday, Country, Date, UnsupportedYear, FIRST_YEAR, LAST_YEAR,
};

/// Whether `d` falls on the weekend of `c`.
pub fn is_weekend(c: Country, d: Date) -> bool {
    c.is_weekend(d.weekday())
}

/// Whether `d` is a business day in `c`: not a weekend day and not a public
/// holiday or observed day off.
pub fn is_business_day(c: Country, d: Date) -> Result<bool, UnsupportedYear> {
    Ok(!is_weekend(c, d) && !is_holiday(c, d)?)
}

/// The business days of one country, loading each year's holidays as a walk
/// reaches it.
struct Walker {
    country: Country,
    year: i64,
    holidays: HashSet<i64>,
}

impl Walker {
    fn new(country: Country, year: i64) -> Result<Walker, UnsupportedYear> {
        Ok(Walker {
            country,
            year,
            holidays: holiday_days(country, year)?,
        })
    }

    fn is_business_day(&mut self, d: Date) -> Result<bool, UnsupportedYear> {
        if d.year() != self.year {
            self.year = d.year();
            self.holidays = holiday_days(self.country, self.year)?;
        }
        Ok(!is_weekend(self.country, d) && !self.holidays.contains(&d.to_days()))
    }
}

/// The day numbers (see [`Date::to_days`]) of every holiday of `c` in `year`.
fn holiday_days(c: Country, year: i64) -> Result<HashSet<i64>, UnsupportedYear> {
    Ok(in_year(c, year)?.iter().map(|h| h.date.to_days()).collect())
}

/// The most business days any offset inside the supported years can need.
const MAX_OFFSET: i64 = 40_000;

/// The date `n` business days after `start` in `c`, skipping weekends and public
/// holidays; a negative `n` counts backward. `n = 0` returns `start` unchanged,
/// even when it is not a business day. Fails when the walk leaves the supported
/// years.
pub fn add_business_days(c: Country, start: Date, n: i64) -> Result<Date, UnsupportedYear> {
    check_year(start.year())?;
    if n > MAX_OFFSET {
        return Err(UnsupportedYear {
            year: LAST_YEAR + 1,
        });
    }
    if n < -MAX_OFFSET {
        return Err(UnsupportedYear {
            year: FIRST_YEAR - 1,
        });
    }
    let step = n.signum();
    let mut left = n.abs();
    let mut d = start;
    let mut walker = Walker::new(c, start.year())?;
    while left > 0 {
        d = d.add_days(step);
        if walker.is_business_day(d)? {
            left -= 1;
        }
    }
    Ok(d)
}

/// The number of business days in `c` from `start` up to but not including
/// `end`. Negative when `end` is before `start`, so that
/// `business_days_between(c, a, b) == -business_days_between(c, b, a)`.
pub fn business_days_between(c: Country, start: Date, end: Date) -> Result<i64, UnsupportedYear> {
    check_year(start.year())?;
    check_year(end.year())?;
    if end < start {
        return Ok(-business_days_between(c, end, start)?);
    }
    let mut walker = Walker::new(c, start.year())?;
    let mut count = 0;
    for k in 0..end.to_days() - start.to_days() {
        if walker.is_business_day(start.add_days(k))? {
            count += 1;
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_date;
    use Country::*;

    fn add_iso(c: Country, text: &str, n: i64) -> Result<String, UnsupportedYear> {
        Ok(add_business_days(c, parse_date(text).unwrap(), n)?.to_iso())
    }

    fn between(c: Country, a: &str, b: &str) -> Result<i64, UnsupportedYear> {
        business_days_between(c, parse_date(a).unwrap(), parse_date(b).unwrap())
    }

    fn business(c: Country, text: &str) -> bool {
        is_business_day(c, parse_date(text).unwrap()).unwrap()
    }

    #[test]
    fn business_days_skip_weekends_and_holidays() {
        assert!(!business(US, "2026-11-26"));
        assert!(business(US, "2026-11-27"));
        assert!(!business(US, "2026-11-28"));
        assert!(!business(US, "2027-07-05"));
        assert!(business(GB, "2026-11-26"));
        assert!(!business(GB, "2026-04-06"));
        assert!(!business(JP, "2026-09-22"));
        assert!(is_weekend(FR, parse_date("2026-12-27").unwrap()));
    }

    #[test]
    fn adding_business_days_across_weekends_and_holidays() {
        assert_eq!(add_iso(US, "2026-12-24", 3).unwrap(), "2026-12-30");
        assert_eq!(add_iso(US, "2026-12-31", 1).unwrap(), "2027-01-04");
        assert_eq!(add_iso(GB, "2026-04-02", 1).unwrap(), "2026-04-07");
        assert_eq!(add_iso(GB, "2026-12-24", 1).unwrap(), "2026-12-29");
        assert_eq!(add_iso(JP, "2026-04-30", 1).unwrap(), "2026-05-01");
        assert_eq!(add_iso(JP, "2026-05-01", 1).unwrap(), "2026-05-07");
        assert_eq!(add_iso(DE, "2026-05-13", 1).unwrap(), "2026-05-15");
        // Starting on a weekend: the first business day after it counts as one.
        assert_eq!(add_iso(US, "2026-12-26", 1).unwrap(), "2026-12-28");
        assert_eq!(add_iso(US, "2026-12-26", 0).unwrap(), "2026-12-26");
    }

    #[test]
    fn negative_offsets_go_backward() {
        assert_eq!(add_iso(US, "2026-11-30", -2).unwrap(), "2026-11-25");
        assert_eq!(add_iso(US, "2027-01-04", -1).unwrap(), "2026-12-31");
        assert_eq!(add_iso(GB, "2026-04-07", -1).unwrap(), "2026-04-02");
        assert_eq!(add_iso(US, "2026-12-30", -3).unwrap(), "2026-12-24");
    }

    #[test]
    fn leap_days_count_as_business_days() {
        assert_eq!(add_iso(US, "2028-02-28", 1).unwrap(), "2028-02-29");
        assert_eq!(add_iso(US, "2028-02-29", 1).unwrap(), "2028-03-01");
        assert_eq!(add_iso(FR, "2024-02-28", 2).unwrap(), "2024-03-01");
        assert_eq!(between(US, "2028-02-01", "2028-03-01").unwrap(), 20);
        assert_eq!(between(US, "2026-02-01", "2026-03-01").unwrap(), 19);
    }

    #[test]
    fn counting_business_days_between_two_dates() {
        assert_eq!(between(US, "2026-12-21", "2027-01-04").unwrap(), 8);
        assert_eq!(between(US, "2027-01-04", "2026-12-21").unwrap(), -8);
        assert_eq!(between(US, "2026-11-26", "2026-11-26").unwrap(), 0);
        assert_eq!(between(US, "2026-11-27", "2026-11-30").unwrap(), 1);
        assert_eq!(between(US, "2026-01-01", "2027-01-01").unwrap(), 250);
        let start = parse_date("2026-03-02").unwrap();
        let end = add_business_days(JP, start, 45).unwrap();
        assert_eq!(business_days_between(JP, start, end).unwrap(), 45);
    }

    #[test]
    fn offsets_outside_the_supported_years_fail() {
        assert_eq!(
            add_iso(US, "2099-12-30", 5),
            Err(UnsupportedYear { year: 2100 })
        );
        assert_eq!(
            add_iso(US, "2000-01-04", -5),
            Err(UnsupportedYear { year: 1999 })
        );
        assert!(add_iso(US, "2026-01-01", 1_000_000).is_err());
        assert!(add_iso(US, "2026-01-01", i64::MIN).is_err());
        assert!(add_iso(US, "2026-01-01", i64::MAX).is_err());
        assert!(add_iso(US, "1999-12-31", 0).is_err());
        assert_eq!(
            between(US, "1999-12-01", "2026-01-01"),
            Err(UnsupportedYear { year: 1999 })
        );
    }
}
