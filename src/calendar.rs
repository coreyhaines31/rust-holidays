//! The holiday rules of each country, and the year listings built from them.

use std::collections::HashSet;
use std::fmt;

use crate::rules::{
    easter_sunday, japan_autumnal_equinox, japan_vernal_equinox, last_weekday, nth_weekday,
    weekday_before,
};
use crate::{Country, Date, ObservedRule, Weekday};

/// One public holiday on one date.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holiday {
    pub date: Date,
    /// The English name, such as `"Thanksgiving Day"`.
    pub name: String,
    /// The name in the country's language (the English name for US, GB and AU).
    pub local_name: String,
    /// True for a day off that replaces a holiday falling on a weekend, or for a
    /// Japanese citizens' holiday between two holidays.
    pub observed: bool,
}

/// The year is outside the supported range, [`FIRST_YEAR`] to [`LAST_YEAR`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnsupportedYear {
    pub year: i64,
}

impl fmt::Display for UnsupportedYear {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "year {} is outside the supported range {FIRST_YEAR} to {LAST_YEAR}",
            self.year
        )
    }
}

impl std::error::Error for UnsupportedYear {}

/// The first year the rules cover.
pub const FIRST_YEAR: i64 = 2000;

/// The last year the rules cover (the Japanese equinox formula ends in 2099).
pub const LAST_YEAR: i64 = 2099;

/// Fails unless `year` is between [`FIRST_YEAR`] and [`LAST_YEAR`].
pub fn check_year(year: i64) -> Result<(), UnsupportedYear> {
    if (FIRST_YEAR..=LAST_YEAR).contains(&year) {
        Ok(())
    } else {
        Err(UnsupportedYear { year })
    }
}

/// A holiday as a rule defines it, before weekend observance.
struct Rule {
    date: Date,
    name: &'static str,
    local_name: &'static str,
    /// Whether the country's observed rule may move it off a weekend.
    moves: bool,
}

/// Collects one year's rules for one country.
struct Rules {
    year: i64,
    list: Vec<Rule>,
}

impl Rules {
    fn on(&self, month: i64, day: i64) -> Date {
        Date::raw(self.year, month, day)
    }

    fn add(&mut self, date: Date, name: &'static str, local_name: &'static str, moves: bool) {
        self.list.push(Rule {
            date,
            name,
            local_name,
            moves,
        });
    }

    /// Adds a holiday whose local name is its English name.
    fn same(&mut self, date: Date, name: &'static str, moves: bool) {
        self.add(date, name, name, moves);
    }
}

fn us_rules(r: &mut Rules) {
    let y = r.year;
    r.same(r.on(1, 1), "New Year's Day", true);
    r.same(
        nth_weekday(y, 1, Weekday::Monday, 3),
        "Birthday of Martin Luther King, Jr.",
        true,
    );
    r.same(
        nth_weekday(y, 2, Weekday::Monday, 3),
        "Washington's Birthday",
        true,
    );
    r.same(last_weekday(y, 5, Weekday::Monday), "Memorial Day", true);
    if y >= 2021 {
        r.same(r.on(6, 19), "Juneteenth National Independence Day", true);
    }
    r.same(r.on(7, 4), "Independence Day", true);
    r.same(nth_weekday(y, 9, Weekday::Monday, 1), "Labor Day", true);
    r.same(nth_weekday(y, 10, Weekday::Monday, 2), "Columbus Day", true);
    r.same(r.on(11, 11), "Veterans Day", true);
    r.same(
        nth_weekday(y, 11, Weekday::Thursday, 4),
        "Thanksgiving Day",
        true,
    );
    r.same(r.on(12, 25), "Christmas Day", true);
}

fn gb_rules(r: &mut Rules) {
    let y = r.year;
    let easter = easter_sunday(y);
    r.same(r.on(1, 1), "New Year's Day", true);
    r.same(easter.add_days(-2), "Good Friday", false);
    r.same(easter.add_days(1), "Easter Monday", false);
    if y == 2020 {
        r.same(r.on(5, 8), "Early May bank holiday (VE day)", false);
    } else {
        r.same(
            nth_weekday(y, 5, Weekday::Monday, 1),
            "Early May bank holiday",
            false,
        );
    }
    let spring = match y {
        2002 | 2012 => r.on(6, 4),
        2022 => r.on(6, 2),
        _ => last_weekday(y, 5, Weekday::Monday),
    };
    r.same(spring, "Spring bank holiday", false);
    r.same(
        last_weekday(y, 8, Weekday::Monday),
        "Summer bank holiday",
        false,
    );
    r.same(r.on(12, 25), "Christmas Day", true);
    r.same(r.on(12, 26), "Boxing Day", true);
    match y {
        2002 => r.same(r.on(6, 3), "Golden Jubilee of Queen Elizabeth II", false),
        2011 => r.same(
            r.on(4, 29),
            "Wedding of Prince William and Catherine Middleton",
            false,
        ),
        2012 => r.same(r.on(6, 5), "Diamond Jubilee of Queen Elizabeth II", false),
        2022 => {
            r.same(r.on(6, 3), "Platinum Jubilee of Queen Elizabeth II", false);
            r.same(r.on(9, 19), "State Funeral of Queen Elizabeth II", false);
        }
        2023 => r.same(r.on(5, 8), "Coronation of King Charles III", false),
        _ => {}
    }
}

fn ca_rules(r: &mut Rules) {
    let y = r.year;
    r.add(r.on(1, 1), "New Year's Day", "Jour de l'An", true);
    r.add(
        easter_sunday(y).add_days(-2),
        "Good Friday",
        "Vendredi saint",
        false,
    );
    r.add(
        weekday_before(y, 5, 25, Weekday::Monday),
        "Victoria Day",
        "Fête de la Reine",
        false,
    );
    r.add(r.on(7, 1), "Canada Day", "Fête du Canada", true);
    r.add(
        nth_weekday(y, 9, Weekday::Monday, 1),
        "Labour Day",
        "Fête du Travail",
        false,
    );
    if y >= 2021 {
        r.add(
            r.on(9, 30),
            "National Day for Truth and Reconciliation",
            "Journée nationale de la vérité et de la réconciliation",
            true,
        );
    }
    r.add(
        nth_weekday(y, 10, Weekday::Monday, 2),
        "Thanksgiving",
        "Action de grâce",
        false,
    );
    r.add(r.on(11, 11), "Remembrance Day", "Jour du Souvenir", true);
    r.add(r.on(12, 25), "Christmas Day", "Noël", true);
    r.add(r.on(12, 26), "Boxing Day", "Lendemain de Noël", true);
}

fn de_rules(r: &mut Rules) {
    let easter = easter_sunday(r.year);
    r.add(r.on(1, 1), "New Year's Day", "Neujahr", false);
    r.add(easter.add_days(-2), "Good Friday", "Karfreitag", false);
    r.add(easter.add_days(1), "Easter Monday", "Ostermontag", false);
    r.add(r.on(5, 1), "Labour Day", "Tag der Arbeit", false);
    r.add(
        easter.add_days(39),
        "Ascension Day",
        "Christi Himmelfahrt",
        false,
    );
    r.add(easter.add_days(50), "Whit Monday", "Pfingstmontag", false);
    r.add(
        r.on(10, 3),
        "German Unity Day",
        "Tag der Deutschen Einheit",
        false,
    );
    if r.year == 2017 {
        r.add(
            r.on(10, 31),
            "Reformation Day (500th anniversary)",
            "Reformationstag",
            false,
        );
    }
    r.add(
        r.on(12, 25),
        "Christmas Day",
        "1. Weihnachtsfeiertag",
        false,
    );
    r.add(
        r.on(12, 26),
        "Second Day of Christmas",
        "2. Weihnachtsfeiertag",
        false,
    );
}

fn au_rules(r: &mut Rules) {
    let easter = easter_sunday(r.year);
    r.same(r.on(1, 1), "New Year's Day", true);
    r.same(r.on(1, 26), "Australia Day", true);
    r.same(easter.add_days(-2), "Good Friday", false);
    r.same(easter.add_days(1), "Easter Monday", false);
    r.same(r.on(4, 25), "Anzac Day", false);
    if r.year == 2022 {
        r.same(
            r.on(9, 22),
            "National Day of Mourning for Queen Elizabeth II",
            false,
        );
    }
    r.same(r.on(12, 25), "Christmas Day", true);
    r.same(r.on(12, 26), "Boxing Day", true);
}

fn fr_rules(r: &mut Rules) {
    let easter = easter_sunday(r.year);
    r.add(r.on(1, 1), "New Year's Day", "Jour de l'an", false);
    r.add(
        easter.add_days(1),
        "Easter Monday",
        "Lundi de Pâques",
        false,
    );
    r.add(r.on(5, 1), "Labour Day", "Fête du Travail", false);
    r.add(r.on(5, 8), "Victory in Europe Day", "Victoire 1945", false);
    r.add(easter.add_days(39), "Ascension Day", "Ascension", false);
    r.add(
        easter.add_days(50),
        "Whit Monday",
        "Lundi de Pentecôte",
        false,
    );
    r.add(r.on(7, 14), "Bastille Day", "Fête nationale", false);
    r.add(r.on(8, 15), "Assumption Day", "Assomption", false);
    r.add(r.on(11, 1), "All Saints' Day", "Toussaint", false);
    r.add(r.on(11, 11), "Armistice Day", "Armistice 1918", false);
    r.add(r.on(12, 25), "Christmas Day", "Noël", false);
}

fn jp_rules(r: &mut Rules) {
    let y = r.year;
    r.add(r.on(1, 1), "New Year's Day", "元日", true);
    r.add(
        nth_weekday(y, 1, Weekday::Monday, 2),
        "Coming of Age Day",
        "成人の日",
        true,
    );
    r.add(r.on(2, 11), "National Foundation Day", "建国記念の日", true);
    if y >= 2020 {
        r.add(r.on(2, 23), "The Emperor's Birthday", "天皇誕生日", true);
    }
    r.add(
        japan_vernal_equinox(y),
        "Vernal Equinox Day",
        "春分の日",
        true,
    );
    if y >= 2007 {
        r.add(r.on(4, 29), "Showa Day", "昭和の日", true);
    } else {
        r.add(r.on(4, 29), "Greenery Day", "みどりの日", true);
    }
    if y == 2019 {
        r.add(r.on(5, 1), "Enthronement Day", "天皇の即位の日", true);
    }
    r.add(r.on(5, 3), "Constitution Memorial Day", "憲法記念日", true);
    if y >= 2007 {
        r.add(r.on(5, 4), "Greenery Day", "みどりの日", true);
    }
    r.add(r.on(5, 5), "Children's Day", "こどもの日", true);
    let marine = match y {
        2020 => r.on(7, 23),
        2021 => r.on(7, 22),
        _ if y <= 2002 => r.on(7, 20),
        _ => nth_weekday(y, 7, Weekday::Monday, 3),
    };
    r.add(marine, "Marine Day", "海の日", true);
    if y >= 2016 {
        let mountain = match y {
            2020 => r.on(8, 10),
            2021 => r.on(8, 8),
            _ => r.on(8, 11),
        };
        r.add(mountain, "Mountain Day", "山の日", true);
    }
    let aged = if y <= 2002 {
        r.on(9, 15)
    } else {
        nth_weekday(y, 9, Weekday::Monday, 3)
    };
    r.add(aged, "Respect for the Aged Day", "敬老の日", true);
    r.add(
        japan_autumnal_equinox(y),
        "Autumnal Equinox Day",
        "秋分の日",
        true,
    );
    if y <= 2019 {
        r.add(
            nth_weekday(y, 10, Weekday::Monday, 2),
            "Health and Sports Day",
            "体育の日",
            true,
        );
    } else {
        let sports = match y {
            2020 => r.on(7, 24),
            2021 => r.on(7, 23),
            _ => nth_weekday(y, 10, Weekday::Monday, 2),
        };
        r.add(sports, "Sports Day", "スポーツの日", true);
    }
    if y == 2019 {
        r.add(
            r.on(10, 22),
            "Enthronement Ceremony Day",
            "即位礼正殿の儀の行われる日",
            true,
        );
    }
    r.add(r.on(11, 3), "Culture Day", "文化の日", true);
    r.add(
        r.on(11, 23),
        "Labour Thanksgiving Day",
        "勤労感謝の日",
        true,
    );
    if y <= 2018 {
        r.add(r.on(12, 23), "The Emperor's Birthday", "天皇誕生日", true);
    }
}

/// One year's rules for `c`, in date order (rules on the same date keep the
/// order they are written in).
fn rules_for(c: Country, year: i64) -> Vec<Rule> {
    let mut rules = Rules {
        year,
        list: Vec::new(),
    };
    match c {
        Country::US => us_rules(&mut rules),
        Country::GB => gb_rules(&mut rules),
        Country::CA => ca_rules(&mut rules),
        Country::DE => de_rules(&mut rules),
        Country::AU => au_rules(&mut rules),
        Country::FR => fr_rules(&mut rules),
        Country::JP => jp_rules(&mut rules),
    }
    rules.list.sort_by_key(|r| r.date.to_days());
    rules.list
}

fn holiday(
    date: Date,
    name: impl Into<String>,
    local_name: impl Into<String>,
    observed: bool,
) -> Holiday {
    Holiday {
        date,
        name: name.into(),
        local_name: local_name.into(),
        observed,
    }
}

/// The holidays one year's rules produce, with observed days added. An observed
/// day can fall in a neighbouring year (US New Year's Day on a Saturday is
/// observed on December 31).
fn rule_year(c: Country, year: i64) -> Vec<Holiday> {
    let rules = rules_for(c, year);
    let mut taken: HashSet<i64> = rules.iter().map(|r| r.date.to_days()).collect();
    let mut out: Vec<Holiday> = rules
        .iter()
        .map(|r| holiday(r.date, r.name, r.local_name, false))
        .collect();
    let moved = |r: &Rule, d: Date| {
        holiday(
            d,
            format!("{}{}", r.name, c.observed_suffix()),
            format!("{}{}", r.local_name, c.observed_local_suffix()),
            true,
        )
    };
    match c.observed_rule() {
        ObservedRule::None => {}
        ObservedRule::NearestWeekday => {
            for r in rules.iter().filter(|r| r.moves) {
                match r.date.weekday() {
                    Weekday::Saturday => out.push(moved(r, r.date.add_days(-1))),
                    Weekday::Sunday => out.push(moved(r, r.date.add_days(1))),
                    _ => {}
                }
            }
        }
        ObservedRule::NextFreeWeekday => {
            for r in rules
                .iter()
                .filter(|r| r.moves && c.is_weekend(r.date.weekday()))
            {
                let mut d = r.date.add_days(1);
                while c.is_weekend(d.weekday()) || taken.contains(&d.to_days()) {
                    d = d.add_days(1);
                }
                taken.insert(d.to_days());
                out.push(moved(r, d));
            }
        }
        ObservedRule::Japan => {
            let actual = taken.clone();
            for r in rules.iter().filter(|r| r.date.weekday() == Weekday::Sunday) {
                let mut d = r.date.add_days(1);
                while taken.contains(&d.to_days()) {
                    d = d.add_days(1);
                }
                taken.insert(d.to_days());
                out.push(holiday(
                    d,
                    format!("Substitute Holiday ({})", r.name),
                    "振替休日",
                    true,
                ));
            }
            for r in &rules {
                let mid = r.date.add_days(1);
                let between = actual.contains(&mid.add_days(1).to_days());
                if between && !taken.contains(&mid.to_days()) && mid.weekday() != Weekday::Sunday {
                    taken.insert(mid.to_days());
                    out.push(holiday(mid, "Citizens' Holiday", "国民の休日", true));
                }
            }
        }
    }
    out
}

/// Every public holiday of `c` dated in `year`, in date order, including observed
/// days that the weekend rules add. On one date, the holiday itself comes before
/// an observed day.
pub fn in_year(c: Country, year: i64) -> Result<Vec<Holiday>, UnsupportedYear> {
    check_year(year)?;
    let mut out: Vec<Holiday> = (year - 1..=year + 1)
        .flat_map(|y| rule_year(c, y))
        .filter(|h| h.date.year() == year)
        .collect();
    out.sort_by_key(|h| (h.date.to_days(), h.observed));
    Ok(out)
}

/// The holidays of `c` on `d`: empty on an ordinary day, usually one entry on a
/// holiday.
pub fn on_date(c: Country, d: Date) -> Result<Vec<Holiday>, UnsupportedYear> {
    let mut list = in_year(c, d.year())?;
    list.retain(|h| h.date == d);
    Ok(list)
}

/// Whether `d` is a public holiday (or an observed day off for one) in `c`.
pub fn is_holiday(c: Country, d: Date) -> Result<bool, UnsupportedYear> {
    Ok(!on_date(c, d)?.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_date;

    /// The holidays of `c` in `year` as `"YYYY-MM-DD name"` lines.
    fn listing(c: Country, year: i64) -> Vec<String> {
        in_year(c, year)
            .unwrap()
            .iter()
            .map(|h| format!("{} {}", h.date, h.name))
            .collect()
    }

    fn day(text: &str) -> Date {
        parse_date(text).unwrap()
    }

    /// The first holiday name on `text` in `c`, or `""` on an ordinary day.
    fn name_on(c: Country, text: &str) -> String {
        on_date(c, day(text))
            .unwrap()
            .first()
            .map(|h| h.name.clone())
            .unwrap_or_default()
    }

    #[test]
    fn us_federal_holidays_2026() {
        assert_eq!(
            listing(Country::US, 2026),
            [
                "2026-01-01 New Year's Day",
                "2026-01-19 Birthday of Martin Luther King, Jr.",
                "2026-02-16 Washington's Birthday",
                "2026-05-25 Memorial Day",
                "2026-06-19 Juneteenth National Independence Day",
                "2026-07-03 Independence Day (observed)",
                "2026-07-04 Independence Day",
                "2026-09-07 Labor Day",
                "2026-10-12 Columbus Day",
                "2026-11-11 Veterans Day",
                "2026-11-26 Thanksgiving Day",
                "2026-12-25 Christmas Day",
            ]
        );
    }

    #[test]
    fn us_observed_days_around_weekends() {
        let us = Country::US;
        assert_eq!(name_on(us, "2027-07-05"), "Independence Day (observed)");
        assert_eq!(name_on(us, "2027-07-04"), "Independence Day");
        assert_eq!(
            name_on(us, "2027-06-18"),
            "Juneteenth National Independence Day (observed)"
        );
        assert_eq!(name_on(us, "2027-12-24"), "Christmas Day (observed)");
        // New Year's Day 2028 is a Saturday, observed on Friday 2027-12-31.
        assert_eq!(name_on(us, "2027-12-31"), "New Year's Day (observed)");
        assert_eq!(name_on(us, "2021-12-31"), "New Year's Day (observed)");
        assert_eq!(name_on(us, "2020-06-19"), "");
        assert_eq!(in_year(us, 2027).unwrap().len(), 15);
    }

    #[test]
    fn gb_bank_holidays_in_england_and_wales_2026() {
        assert_eq!(
            listing(Country::GB, 2026),
            [
                "2026-01-01 New Year's Day",
                "2026-04-03 Good Friday",
                "2026-04-06 Easter Monday",
                "2026-05-04 Early May bank holiday",
                "2026-05-25 Spring bank holiday",
                "2026-08-31 Summer bank holiday",
                "2026-12-25 Christmas Day",
                "2026-12-26 Boxing Day",
                "2026-12-28 Boxing Day (substitute day)",
            ]
        );
    }

    #[test]
    fn gb_substitute_days_and_one_off_bank_holidays() {
        let gb = Country::GB;
        assert_eq!(name_on(gb, "2022-01-03"), "New Year's Day (substitute day)");
        assert_eq!(name_on(gb, "2022-12-26"), "Boxing Day");
        assert_eq!(name_on(gb, "2022-12-27"), "Christmas Day (substitute day)");
        assert_eq!(name_on(gb, "2021-12-27"), "Christmas Day (substitute day)");
        assert_eq!(name_on(gb, "2021-12-28"), "Boxing Day (substitute day)");
        assert_eq!(name_on(gb, "2022-06-02"), "Spring bank holiday");
        assert_eq!(
            name_on(gb, "2022-06-03"),
            "Platinum Jubilee of Queen Elizabeth II"
        );
        assert_eq!(name_on(gb, "2022-05-30"), "");
        assert_eq!(name_on(gb, "2023-05-08"), "Coronation of King Charles III");
        assert_eq!(name_on(gb, "2020-05-08"), "Early May bank holiday (VE day)");
        assert_eq!(name_on(gb, "2020-05-04"), "");
    }

    #[test]
    fn japanese_national_holidays_2026() {
        assert_eq!(
            listing(Country::JP, 2026),
            [
                "2026-01-01 New Year's Day",
                "2026-01-12 Coming of Age Day",
                "2026-02-11 National Foundation Day",
                "2026-02-23 The Emperor's Birthday",
                "2026-03-20 Vernal Equinox Day",
                "2026-04-29 Showa Day",
                "2026-05-03 Constitution Memorial Day",
                "2026-05-04 Greenery Day",
                "2026-05-05 Children's Day",
                "2026-05-06 Substitute Holiday (Constitution Memorial Day)",
                "2026-07-20 Marine Day",
                "2026-08-11 Mountain Day",
                "2026-09-21 Respect for the Aged Day",
                "2026-09-22 Citizens' Holiday",
                "2026-09-23 Autumnal Equinox Day",
                "2026-10-12 Sports Day",
                "2026-11-03 Culture Day",
                "2026-11-23 Labour Thanksgiving Day",
            ]
        );
        let local = on_date(Country::JP, day("2026-05-06")).unwrap();
        assert_eq!(local[0].local_name, "振替休日");
        assert!(local[0].observed);
    }

    #[test]
    fn japanese_holidays_in_2019_and_the_olympic_years() {
        let jp = Country::JP;
        assert_eq!(name_on(jp, "2019-04-30"), "Citizens' Holiday");
        assert_eq!(name_on(jp, "2019-05-01"), "Enthronement Day");
        assert_eq!(name_on(jp, "2019-05-02"), "Citizens' Holiday");
        assert_eq!(
            name_on(jp, "2019-05-06"),
            "Substitute Holiday (Children's Day)"
        );
        assert_eq!(
            name_on(jp, "2019-08-12"),
            "Substitute Holiday (Mountain Day)"
        );
        assert_eq!(name_on(jp, "2019-10-22"), "Enthronement Ceremony Day");
        assert_eq!(name_on(jp, "2019-12-23"), "");
        assert_eq!(name_on(jp, "2018-12-23"), "The Emperor's Birthday");
        assert_eq!(
            name_on(jp, "2018-12-24"),
            "Substitute Holiday (The Emperor's Birthday)"
        );
        assert_eq!(name_on(jp, "2020-07-24"), "Sports Day");
        assert_eq!(
            name_on(jp, "2021-08-09"),
            "Substitute Holiday (Mountain Day)"
        );
        assert_eq!(name_on(jp, "2021-07-19"), "");
        assert_eq!(name_on(jp, "2005-04-29"), "Greenery Day");
        assert_eq!(in_year(jp, 2019).unwrap().len(), 22);
    }

    #[test]
    fn canada_germany_australia_and_france_2026() {
        use Country::*;
        assert_eq!(name_on(CA, "2026-05-18"), "Victoria Day");
        assert_eq!(
            name_on(CA, "2026-09-30"),
            "National Day for Truth and Reconciliation"
        );
        assert_eq!(name_on(CA, "2026-10-12"), "Thanksgiving");
        assert_eq!(name_on(CA, "2026-12-28"), "Boxing Day (observed)");
        assert_eq!(name_on(CA, "2026-04-06"), "");
        assert_eq!(in_year(CA, 2026).unwrap().len(), 11);
        assert_eq!(name_on(DE, "2026-05-14"), "Ascension Day");
        assert_eq!(name_on(DE, "2026-05-25"), "Whit Monday");
        assert_eq!(
            name_on(DE, "2017-10-31"),
            "Reformation Day (500th anniversary)"
        );
        assert_eq!(name_on(DE, "2026-10-31"), "");
        assert_eq!(in_year(DE, 2026).unwrap().len(), 9);
        assert_eq!(name_on(AU, "2026-01-26"), "Australia Day");
        assert_eq!(name_on(AU, "2026-04-25"), "Anzac Day");
        assert_eq!(name_on(AU, "2026-04-27"), "");
        assert_eq!(name_on(AU, "2026-12-28"), "Boxing Day (observed)");
        assert_eq!(name_on(FR, "2026-07-14"), "Bastille Day");
        assert_eq!(
            on_date(FR, day("2026-05-25")).unwrap()[0].local_name,
            "Lundi de Pentecôte"
        );
        assert_eq!(in_year(FR, 2026).unwrap().len(), 11);
    }

    #[test]
    fn holidays_on_the_same_date_keep_rule_order() {
        // In 2008 Ascension Day (Easter + 39) falls on Labour Day, 1 May.
        let names: Vec<String> = on_date(Country::DE, day("2008-05-01"))
            .unwrap()
            .into_iter()
            .map(|h| h.name)
            .collect();
        assert_eq!(names, ["Labour Day", "Ascension Day"]);
    }

    #[test]
    fn unsupported_years() {
        assert_eq!(
            in_year(Country::US, 1999).unwrap_err(),
            UnsupportedYear { year: 1999 }
        );
        assert!(in_year(Country::US, 2100).is_err());
        assert!(!in_year(Country::US, 2000).unwrap().is_empty());
        assert!(!in_year(Country::JP, 2099).unwrap().is_empty());
    }
}
