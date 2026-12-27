//! Supported countries, their weekends, and how each moves a holiday that falls
//! on a weekend.

use std::fmt;
use std::str::FromStr;

use crate::Weekday;

/// A country with holiday rules, named by its ISO 3166-1 alpha-2 code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Country {
    US,
    GB,
    CA,
    DE,
    AU,
    FR,
    JP,
}

/// The code is not a supported ISO 3166-1 alpha-2 country.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnsupportedCountry {
    /// The code as given.
    pub code: String,
}

impl fmt::Display for UnsupportedCountry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unsupported country `{}`", self.code)
    }
}

impl std::error::Error for UnsupportedCountry {}

/// How a country treats a holiday that falls on a weekend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObservedRule {
    /// No extra day off.
    None,
    /// Saturday moves to the Friday before, Sunday to the Monday after (US federal).
    NearestWeekday,
    /// The next weekday that is not already a holiday (GB, CA, AU).
    NextFreeWeekday,
    /// Sunday moves to the next day that is not a holiday, and a day between two
    /// holidays is a holiday too (Japan).
    Japan,
}

/// Every supported country, in a stable order.
pub fn countries() -> Vec<Country> {
    Country::ALL.to_vec()
}

/// The country for an ISO 3166-1 alpha-2 code, ignoring ASCII case and
/// surrounding ASCII whitespace.
pub fn country(code: &str) -> Result<Country, UnsupportedCountry> {
    let wanted = code.trim_ascii();
    Country::ALL
        .into_iter()
        .find(|c| c.code().eq_ignore_ascii_case(wanted))
        .ok_or_else(|| UnsupportedCountry {
            code: code.to_string(),
        })
}

impl Country {
    /// Every supported country, in a stable order.
    pub const ALL: [Country; 7] = [
        Country::US,
        Country::GB,
        Country::CA,
        Country::DE,
        Country::AU,
        Country::FR,
        Country::JP,
    ];

    /// The ISO 3166-1 alpha-2 code, such as `"US"`.
    pub fn code(self) -> &'static str {
        match self {
            Country::US => "US",
            Country::GB => "GB",
            Country::CA => "CA",
            Country::DE => "DE",
            Country::AU => "AU",
            Country::FR => "FR",
            Country::JP => "JP",
        }
    }

    /// The country's English name.
    pub fn name(self) -> &'static str {
        match self {
            Country::US => "United States",
            Country::GB => "United Kingdom",
            Country::CA => "Canada",
            Country::DE => "Germany",
            Country::AU => "Australia",
            Country::FR => "France",
            Country::JP => "Japan",
        }
    }

    /// Which holidays the country's rules cover.
    pub fn scope(self) -> &'static str {
        match self {
            Country::US => "Federal holidays (5 U.S.C. 6103)",
            Country::GB => "Bank holidays in England and Wales",
            Country::CA => "Federal general holidays (Canada Labour Code)",
            Country::DE => "Nationwide public holidays",
            Country::AU => "National public holidays observed in every state and territory",
            Country::FR => "Nationwide public holidays (Code du travail L3133-1)",
            Country::JP => "National holidays (Act on National Holidays)",
        }
    }

    /// Whether `w` is a weekend day. Every supported country rests on Saturday and
    /// Sunday; a country with another weekend gets its own arm here.
    pub fn is_weekend(self, w: Weekday) -> bool {
        matches!(w, Weekday::Saturday | Weekday::Sunday)
    }

    /// How the country moves a holiday that falls on a weekend.
    pub fn observed_rule(self) -> ObservedRule {
        match self {
            Country::US => ObservedRule::NearestWeekday,
            Country::GB | Country::CA | Country::AU => ObservedRule::NextFreeWeekday,
            Country::DE | Country::FR => ObservedRule::None,
            Country::JP => ObservedRule::Japan,
        }
    }

    /// The suffix added to a moved holiday's English name.
    pub(crate) fn observed_suffix(self) -> &'static str {
        match self {
            Country::GB => " (substitute day)",
            _ => " (observed)",
        }
    }

    /// The suffix added to a moved holiday's local name.
    pub(crate) fn observed_local_suffix(self) -> &'static str {
        match self {
            Country::GB => " (substitute day)",
            Country::CA => " (jour férié reporté)",
            _ => " (observed)",
        }
    }
}

impl fmt::Display for Country {
    /// Writes the ISO 3166-1 alpha-2 code.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl FromStr for Country {
    type Err = UnsupportedCountry;

    fn from_str(s: &str) -> Result<Country, UnsupportedCountry> {
        country(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn country_codes() {
        assert_eq!(country("US").unwrap(), Country::US);
        assert_eq!(country("jp").unwrap(), Country::JP);
        assert_eq!(country(" gb ").unwrap(), Country::GB);
        assert_eq!(country("\tgb\n").unwrap(), Country::GB);
        for bad in ["XX", "UK", "USA", "", "\u{a0}gb", "\u{b}gb", "ｇｂ"] {
            assert!(country(bad).is_err(), "{bad:?} should be rejected");
        }
        assert_eq!(country(" xx").unwrap_err().code, " xx");
        assert_eq!(countries().len(), 7);
        assert_eq!(Country::FR.name(), "France");
        assert_eq!("ca".parse::<Country>().unwrap(), Country::CA);
    }
}
