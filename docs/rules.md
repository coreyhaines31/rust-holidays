# Holiday rules

rust-holidays computes every holiday from a rule. It ships no copied holiday tables. This page lists each rule the library applies, by country, for the supported years 2000 to 2099.

## Rule types

| Rule | Meaning | Example |
|---|---|---|
| Fixed date | The same month and day every year | Christmas Day, 25 December |
| Nth weekday | The nth given weekday of a month | US Thanksgiving, 4th Thursday of November |
| Last weekday | The last given weekday of a month | US Memorial Day, last Monday of May |
| Weekday before | The last given weekday strictly before a date | Victoria Day, the Monday before 25 May |
| Easter offset | Days after Easter Sunday (negative is before) | Good Friday is Easter − 2 |
| Equinox | The day of the March or September equinox in Japan | Vernal Equinox Day |
| One-off | A holiday proclaimed for one year only | GB Coronation bank holiday, 2023-05-08 |

**Easter** uses the anonymous Gregorian computus (Meeus/Jones/Butcher algorithm). Ascension Day is Easter + 39 and Whit Monday is Easter + 50.

**Japanese equinoxes** use the formula the National Astronomical Observatory of Japan publishes for 1980 to 2099. Vernal: floor(20.8431 + 0.242194 × (y − 1980) − floor((y − 1980) / 4)) March. Autumnal: the same with 23.2488, in September. The government announces each year's official dates the February before, so the formula gives predictions.

## Weekend and observed-day rules

Every supported country uses a Saturday and Sunday weekend. `Country::is_weekend` holds the weekend per country, so a country with a different weekend needs only one new arm there.

| Country | When a holiday falls on a weekend |
|---|---|
| US | Saturday moves to the Friday before, Sunday to the Monday after (5 U.S.C. 6103(b)). New Year's Day on a Saturday is observed on 31 December of the year before. |
| GB | The next weekday that is not already a bank holiday, named "(substitute day)". Christmas on a Saturday and Boxing Day on a Sunday give Monday 27 and Tuesday 28 December. Applies to New Year's Day, Christmas Day and Boxing Day. |
| CA | The next weekday that is not already a holiday, named "(observed)". Applies to New Year's Day, Canada Day, the National Day for Truth and Reconciliation, Remembrance Day, Christmas Day and Boxing Day. |
| AU | The next weekday that is not already a holiday, named "(observed)". Applies to New Year's Day, Australia Day, Christmas Day and Boxing Day. Anzac Day does not move. |
| DE, FR | No observed days. A holiday on a weekend is simply lost. |
| JP | A holiday on a Sunday gives a substitute holiday (振替休日) on the next day that is not already a holiday. A day other than Sunday that falls between two national holidays is a citizens' holiday (国民の休日). |

In listings, an observed day is a separate entry with `observed: true`, and the holiday's own date stays listed too. Both count as holidays for business-day purposes.

## United States: federal holidays

| Holiday | Rule |
|---|---|
| New Year's Day | 1 January |
| Birthday of Martin Luther King, Jr. | 3rd Monday of January |
| Washington's Birthday | 3rd Monday of February |
| Memorial Day | Last Monday of May |
| Juneteenth National Independence Day | 19 June, from 2021 |
| Independence Day | 4 July |
| Labor Day | 1st Monday of September |
| Columbus Day | 2nd Monday of October |
| Veterans Day | 11 November |
| Thanksgiving Day | 4th Thursday of November |
| Christmas Day | 25 December |

## United Kingdom: England and Wales bank holidays

| Holiday | Rule |
|---|---|
| New Year's Day | 1 January |
| Good Friday | Easter − 2 |
| Easter Monday | Easter + 1 |
| Early May bank holiday | 1st Monday of May; Friday 8 May in 2020 (VE day) |
| Spring bank holiday | Last Monday of May; 4 June in 2002 and 2012, 2 June in 2022 |
| Summer bank holiday | Last Monday of August |
| Christmas Day | 25 December |
| Boxing Day | 26 December |
| One-offs | 2002-06-03 Golden Jubilee, 2011-04-29 Royal Wedding, 2012-06-05 Diamond Jubilee, 2022-06-03 Platinum Jubilee, 2022-09-19 State Funeral of Queen Elizabeth II, 2023-05-08 Coronation of King Charles III |

## Canada: federal general holidays (Canada Labour Code)

| Holiday | Rule |
|---|---|
| New Year's Day | 1 January |
| Good Friday | Easter − 2 |
| Victoria Day | Monday before 25 May |
| Canada Day | 1 July |
| Labour Day | 1st Monday of September |
| National Day for Truth and Reconciliation | 30 September, from 2021 |
| Thanksgiving | 2nd Monday of October |
| Remembrance Day | 11 November |
| Christmas Day | 25 December |
| Boxing Day | 26 December |

## Germany: nationwide holidays

| Holiday | Rule |
|---|---|
| Neujahr (New Year's Day) | 1 January |
| Karfreitag (Good Friday) | Easter − 2 |
| Ostermontag (Easter Monday) | Easter + 1 |
| Tag der Arbeit (Labour Day) | 1 May |
| Christi Himmelfahrt (Ascension Day) | Easter + 39 |
| Pfingstmontag (Whit Monday) | Easter + 50 |
| Tag der Deutschen Einheit (German Unity Day) | 3 October |
| Reformationstag | 31 October, nationwide in 2017 only |
| 1. and 2. Weihnachtsfeiertag | 25 and 26 December |

## Australia: national public holidays

| Holiday | Rule |
|---|---|
| New Year's Day | 1 January |
| Australia Day | 26 January |
| Good Friday | Easter − 2 |
| Easter Monday | Easter + 1 |
| Anzac Day | 25 April |
| National Day of Mourning for Queen Elizabeth II | 2022-09-22 only |
| Christmas Day | 25 December |
| Boxing Day | 26 December |

## France: nationwide holidays (Code du travail, article L3133-1)

| Holiday | Rule |
|---|---|
| Jour de l'an | 1 January |
| Lundi de Pâques | Easter + 1 |
| Fête du Travail | 1 May |
| Victoire 1945 | 8 May |
| Ascension | Easter + 39 |
| Lundi de Pentecôte | Easter + 50 |
| Fête nationale | 14 July |
| Assomption | 15 August |
| Toussaint | 1 November |
| Armistice 1918 | 11 November |
| Noël | 25 December |

## Japan: national holidays (Act on National Holidays)

| Holiday | Rule |
|---|---|
| 元日 New Year's Day | 1 January |
| 成人の日 Coming of Age Day | 2nd Monday of January |
| 建国記念の日 National Foundation Day | 11 February |
| 天皇誕生日 The Emperor's Birthday | 23 December until 2018; 23 February from 2020; none in 2019 |
| 春分の日 Vernal Equinox Day | Equinox formula, March |
| 昭和の日 Showa Day | 29 April from 2007 (みどりの日 Greenery Day on 29 April before 2007) |
| 憲法記念日 Constitution Memorial Day | 3 May |
| みどりの日 Greenery Day | 4 May, from 2007 |
| こどもの日 Children's Day | 5 May |
| 海の日 Marine Day | 20 July until 2002; 3rd Monday of July from 2003; 23 July 2020, 22 July 2021 |
| 山の日 Mountain Day | 11 August from 2016; 10 August 2020, 8 August 2021 |
| 敬老の日 Respect for the Aged Day | 15 September until 2002; 3rd Monday of September from 2003 |
| 秋分の日 Autumnal Equinox Day | Equinox formula, September |
| 体育の日 / スポーツの日 Sports Day | 2nd Monday of October ("Health and Sports Day" until 2019); 24 July 2020, 23 July 2021 |
| 文化の日 Culture Day | 3 November |
| 勤労感謝の日 Labour Thanksgiving Day | 23 November |
| 2019 one-offs | 1 May Enthronement Day, 22 October Enthronement Ceremony Day |
