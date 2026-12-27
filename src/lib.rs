//! Public holidays and business days by country, including adding N business days.
//!
//! Every holiday is computed from rules (fixed dates, nth weekdays, Easter
//! offsets, equinoxes and observed-day rules) for the years 2000 to 2099, so the
//! library needs no data files and makes no network calls. Supported countries:
//! US, GB (England and Wales), CA, DE, AU, FR and JP.
//!
//! ```
//! use holidays::{Country, InvalidDate, UnsupportedYear};
//!
//! /// The due date for an invoice sent on `sent`: 10 US business days later.
//! fn due_date(sent: &str) -> Result<String, Box<dyn std::error::Error>> {
//!     let start = holidays::parse_date(sent)?;
//!     Ok(holidays::add_business_days(Country::US, start, 10)?.to_iso())
//! }
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let gb = holidays::country("GB")?;
//! let easter_monday = holidays::on_date(gb, holidays::parse_date("2026-04-06")?)?;
//! assert_eq!(easter_monday[0].name, "Easter Monday");
//!
//! let jp = holidays::in_year(Country::JP, 2026)?;
//! assert_eq!(jp.len(), 18);
//! assert_eq!(jp[0].local_name, "元日");
//!
//! let open = holidays::is_business_day(Country::US, holidays::date(2026, 11, 26)?)?;
//! let may = holidays::business_days_between(
//!     Country::DE,
//!     holidays::date(2026, 5, 1)?,
//!     holidays::date(2026, 6, 1)?,
//! )?;
//! assert_eq!((open, may), (false, 18));
//! assert_eq!(due_date("2026-12-18")?, "2027-01-05");
//!
//! assert!(matches!(holidays::parse_date("2026-02-30"), Err(InvalidDate { .. })));
//! assert_eq!(
//!     holidays::in_year(Country::US, 1999),
//!     Err(UnsupportedYear { year: 1999 })
//! );
//! # Ok(())
//! # }
//! ```

mod business;
mod calendar;
mod country;
mod date;
mod rules;

pub use business::{add_business_days, business_days_between, is_business_day, is_weekend};
pub use calendar::{
    check_year, in_year, is_holiday, on_date, Holiday, UnsupportedYear, FIRST_YEAR, LAST_YEAR,
};
pub use country::{countries, country, Country, ObservedRule, UnsupportedCountry};
pub use date::{
    date, days_in_month, is_leap_year, parse_date, Date, InvalidDate, Weekday, MAX_YEAR, MIN_YEAR,
};
pub use rules::{
    easter_sunday, japan_autumnal_equinox, japan_vernal_equinox, last_weekday, nth_weekday,
    weekday_before,
};
