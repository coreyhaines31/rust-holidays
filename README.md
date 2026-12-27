# rust-holidays

Rust library and CLI for public holidays and business days by country, including adding N business days.

This is the Rust version of [blood-holidays](https://github.com/coreyhaines31/blood-holidays). There is also a Go version, [go-holidays](https://github.com/coreyhaines31/go-holidays).

Give it a country code and a date, and it tells you whether that date is a public holiday and what it is called, lists a country's holidays for a year, says whether a date is a business day, adds or subtracts business days, and counts business days between two dates. It computes every holiday from rules (fixed dates, nth weekdays, Easter offsets, equinoxes and observed-day rules), so it needs no data files and makes no network calls.

## Coverage

| Code | Country | Holidays covered |
|---|---|---|
| US | United States | Federal holidays (5 U.S.C. 6103) |
| GB | United Kingdom | Bank holidays in England and Wales |
| CA | Canada | Federal general holidays (Canada Labour Code) |
| DE | Germany | Nationwide holidays |
| AU | Australia | National holidays observed in every state and territory |
| FR | France | Nationwide holidays (Code du travail, article L3133-1) |
| JP | Japan | National holidays (Act on National Holidays), with substitute and citizens' holidays |

Supported years are **2000 to 2099**. Every country uses a **Saturday and Sunday weekend**; none of the supported countries differs. [docs/rules.md](docs/rules.md) lists every holiday, the rule that computes it, and each country's rule for holidays that fall on a weekend.

## Build

You need Rust 1.85 or newer.

```sh
cargo build --release      # the CLI is target/release/holidays
cargo test
sh tools/smoke.sh target/release/holidays
```

`cargo install --path .` puts `holidays` on your PATH.

The crate has a library (`src/lib.rs`) and the `holidays` command (`src/main.rs`).

## Dependencies

None. The library and the CLI use only the Rust standard library, including the small JSON writer the CLI uses for `--json`.

## CLI

```text
$ holidays list US 2026
2026-01-01  Thursday   New Year's Day
2026-01-19  Monday     Birthday of Martin Luther King, Jr.
2026-02-16  Monday     Washington's Birthday
2026-05-25  Monday     Memorial Day
2026-06-19  Friday     Juneteenth National Independence Day
2026-07-03  Friday     Independence Day (observed)
2026-07-04  Saturday   Independence Day
2026-09-07  Monday     Labor Day
2026-10-12  Monday     Columbus Day
2026-11-11  Wednesday  Veterans Day
2026-11-26  Thursday   Thanksgiving Day
2026-12-25  Friday     Christmas Day

$ holidays check GB 2026-12-25
2026-12-25 is a public holiday in GB: Christmas Day

$ holidays is-business-day US 2026-11-26
2026-11-26 is not a business day in US: Thanksgiving Day

$ holidays add-business-days US 2026-12-24 3
2026-12-30

$ holidays add-business-days US 2026-12-30 -3
2026-12-24

$ holidays business-days-between US 2026-12-21 2027-01-04
8

$ holidays --json check GB 2026-12-25
{"country":"GB","date":"2026-12-25","weekday":"Friday","holiday":true,"holidays":[{"date":"2026-12-25","weekday":"Friday","name":"Christmas Day","local_name":"Christmas Day","observed":false}]}
```

`holidays countries` lists the supported countries. Every command accepts `--json`, and `holidays --help` shows the usage. Country codes ignore case. `business-days-between` counts from the start date up to but not including the end date, and is negative when the end comes first.

The exit status is 0 on success, including when a date is not a holiday or not a business day. Bad input exits 2: an unsupported country, an invalid date such as `2026-02-30`, a year outside 2000 to 2099, a bad number, or an unknown command or option. With `--json`, the error is printed to stdout as `{"error":"invalid_date","message":"..."}`; without it, the message goes to stderr. The exit status is 1 when the output cannot be written.

## Library

Add the crate to another project as a Git dependency:

```toml
[dependencies]
holidays = { git = "https://github.com/coreyhaines31/rust-holidays", rev = "<commit SHA>" }
```

```rust
use std::error::Error;

use holidays::Country;

/// The due date for an invoice sent on `sent`: 10 US business days later.
fn due_date(sent: &str) -> Result<String, Box<dyn Error>> {
    let start = holidays::parse_date(sent)?;
    Ok(holidays::add_business_days(Country::US, start, 10)?.to_iso())
}

fn main() -> Result<(), Box<dyn Error>> {
    let gb = holidays::country("GB")?;
    for h in holidays::on_date(gb, holidays::parse_date("2026-04-06")?)? {
        println!("{} {}", h.date, h.name);
    }
    for h in holidays::in_year(Country::JP, 2026)? {
        println!("{} {}", h.date, h.local_name);
    }
    let open = holidays::is_business_day(Country::US, holidays::date(2026, 11, 26)?)?;
    let n = holidays::business_days_between(
        Country::DE,
        holidays::date(2026, 5, 1)?,
        holidays::date(2026, 6, 1)?,
    )?;
    println!("open={open} may={n} due={}", due_date("2026-12-18")?);
    Ok(())
}
```

This prints `2026-04-06 Easter Monday`, the 18 Japanese holidays of 2026 by their Japanese names, and `open=false may=18 due=2027-01-05`. Each failure has its own error type, so you can also match on them: `InvalidDate { input, reason }`, `UnsupportedCountry { code }` and `UnsupportedYear { year }`. All three implement `std::error::Error` and `Display`.

The main functions:

| Function | Returns |
|---|---|
| `holidays::country(code)` | The `Country` for an ISO 3166-1 alpha-2 code; fails `UnsupportedCountry` |
| `holidays::countries()` | Every supported `Country` (also `Country::ALL`) |
| `holidays::parse_date(text)`, `holidays::date(y, m, d)` | A validated `Date`; fails `InvalidDate` |
| `holidays::in_year(country, year)` | Every `Holiday` dated in that year, in date order |
| `holidays::on_date(country, date)` | The holidays on one date (empty on an ordinary day) |
| `holidays::is_holiday(country, date)` | Whether the date is a holiday or an observed day off |
| `holidays::is_weekend(country, date)` | Whether the date falls on that country's weekend |
| `holidays::is_business_day(country, date)` | Not a weekend day and not a holiday |
| `holidays::add_business_days(country, date, n)` | The date `n` business days later; negative `n` goes backward, `0` returns the date unchanged |
| `holidays::business_days_between(country, start, end)` | Business days in `[start, end)`, negative when `end < start` |
| `holidays::easter_sunday(year)`, `nth_weekday`, `last_weekday` | The rule helpers, for computing other dates |

A `Holiday` has `date`, `name` (English), `local_name` (French, German or Japanese for CA, DE, FR and JP), and `observed`, which is true for a day off that replaces a holiday on a weekend and for a Japanese citizens' holiday. Functions that take a year fail with `UnsupportedYear` outside 2000 to 2099, including when `add_business_days` would walk out of that range. `Date` also has `year`, `month`, `day`, `to_iso`, `weekday`, `add_days` and `to_days`, displays as `YYYY-MM-DD`, and parses with `str::parse`; `Country` parses the same way.

## Limits of v1

- **Years 2000 to 2099 only.** Rule changes before 2000 are not modelled, and later changes to holiday laws are not known. One-off holidays such as royal jubilees are included only up to 2023.
- **Subdivision holidays are not covered.** The library returns only holidays that apply across the whole country or region named above. In particular, it does not include:
  - **US:** state holidays, Inauguration Day (a holiday only for federal employees in the Washington, D.C. area), and days off granted by executive order, such as Christmas Eve.
  - **GB:** Scotland (2 January, St Andrew's Day, the August bank holiday on the first Monday, no Easter Monday) and Northern Ireland (St Patrick's Day, Battle of the Boyne).
  - **CA:** provincial and territorial holidays, such as Family Day, Saint-Jean-Baptiste Day, the Civic Holiday and Easter Monday. Easter Monday and the Civic Holiday are also off for the federal public service but are not general holidays under the Canada Labour Code. The Labour Code gives an employee whose holiday falls on a non-working day another day; v1 models it as the next weekday.
  - **DE:** state holidays: Epiphany, International Women's Day, Corpus Christi, Assumption, World Children's Day, Reformation Day (except nationwide in 2017), All Saints' Day, the Day of Repentance and Prayer, Easter Sunday and Whit Sunday in Brandenburg, and the Augsburg Peace Festival.
  - **AU:** state and territory holidays, such as Easter Saturday and Sunday, the King's Birthday, Labour Day, Canberra Day, Melbourne Cup Day, Western Australia Day and Picnic Day, and the extra Monday some states give when Anzac Day falls on a weekend. From 2011 the observed days match every state; before 2011 some states did not add every one of them.
  - **FR:** Good Friday and 26 December in Alsace-Moselle, and the abolition of slavery days in the overseas departments. Whit Monday is listed every year, although from 2005 to 2007 it was the default solidarity day and most employers worked it.
  - **JP:** the 31 December to 3 January bank closing days, which are business conventions, not national holidays.
- **Japanese equinox days are predictions.** The government fixes each year's dates the February before; the library uses the official astronomical formula.
- **Every supported country has a Saturday and Sunday weekend.** The weekend is defined per country in the code, ready for countries where it differs.
- **English and local names only.** There is no other localization.

## Data source and license

There is no bundled dataset. Every holiday is computed from rules written from official, factual holiday definitions: statutes and government holiday pages for each country, the anonymous Gregorian computus for Easter, and the National Astronomical Observatory of Japan's equinox formula. These are the same rules as blood-holidays. [NOTICE](NOTICE) lists the sources. ISO 3166-1 alpha-2 codes are used as identifiers only; no ISO text is reproduced.

During development of blood-holidays, every year from 2000 to 2099 was cross-checked against the MIT-licensed Python [holidays](https://github.com/vacanza/holidays) package. The US, GB, CA, DE and JP dates match it exactly, and FR differs only in the Whit Monday years noted above. None of its data is copied into this repository, and the tests use only dates from official calendars. This Rust version produces the same output as the blood-holidays CLI for every supported country and year.

The code is licensed under the [MIT License](LICENSE), Copyright (c) 2026 Corey Haines.

## Other Rust base libraries

- [rust-currency](https://github.com/coreyhaines31/rust-currency): looks up ISO 4217 currencies and their minor units, and rounds and formats an amount for a locale
- [rust-countries](https://github.com/coreyhaines31/rust-countries): normalizes country names and codes to ISO 3166 codes and lists states and provinces
- [rust-language-tags](https://github.com/coreyhaines31/rust-language-tags): parses and canonicalizes BCP 47 language tags and reports the language and script
- [rust-units](https://github.com/coreyhaines31/rust-units): converts and formats length, mass, volume, temperature, and data sizes
- [rust-recurrence](https://github.com/coreyhaines31/rust-recurrence): parses an iCalendar RRULE and lists the dates it produces
- [rust-file-types](https://github.com/coreyhaines31/rust-file-types): identifies a file from its leading bytes and extension and returns the MIME type
- [rust-slugs](https://github.com/coreyhaines31/rust-slugs): turns a title into a URL slug, including accents and non-Latin scripts
- [rust-cron](https://github.com/coreyhaines31/rust-cron): parses a cron expression and returns the next run times
- [rust-test-data](https://github.com/coreyhaines31/rust-test-data): generates fake names, emails, addresses, and dates from a seed
