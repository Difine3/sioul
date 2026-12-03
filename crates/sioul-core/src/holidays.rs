// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! A country's national public holidays, for the days a deadline counts
//! (the books' due days: decision 34 of 26 November 2026, "Monday to Friday
//! plus your country's national holidays"). National only: a regional day
//! (Good Friday and 26 December, kept in three départements alone) or a day off of your own
//! never moves a national deadline. Countries without a list here: none,
//! so that a day said comes at worst a day before the law's, never after.
//!
//! France (Code du travail, article L3133-1): 1 January, Easter Monday,
//! 1 May, 8 May, Ascension Day, Whit Monday, 14 July, 15 August,
//! 1 November, 11 November, 25 December.

use jiff::civil::{Date, date};

/// The countries whose national holidays are known, by their ISO 3166 code.
pub const KNOWN: [&str; 1] = ["FR"];

/// Easter Sunday of `year` (the Gregorian computus, Meeus/Jones/Butcher).
pub fn easter(year: i16) -> Date {
    let y = i32::from(year);
    let a = y % 19;
    let b = y / 100;
    let c = y % 100;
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
    date(year, month as i8, day as i8)
}

/// The national public holidays of `country` (ISO 3166, any case) in `year`,
/// in order; none for a country not in `KNOWN`.
pub fn national(country: &str, year: i16) -> Vec<Date> {
    let shifted = |d: Date, n: i64| d.checked_add(jiff::Span::new().days(n)).unwrap_or(d);
    let mut days = match country.trim().to_ascii_uppercase().as_str() {
        "FR" => {
            let easter = easter(year);
            vec![
                date(year, 1, 1),
                shifted(easter, 1),
                date(year, 5, 1),
                date(year, 5, 8),
                shifted(easter, 39),
                shifted(easter, 50),
                date(year, 7, 14),
                date(year, 8, 15),
                date(year, 11, 1),
                date(year, 11, 11),
                date(year, 12, 25),
            ]
        }
        _ => Vec::new(),
    };
    days.sort();
    days.dedup();
    days
}

/// Whether `day` is a national public holiday of `country`.
pub fn is_national(country: &str, day: Date) -> bool {
    national(country, day.year()).contains(&day)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Easter as the calendars print it, and France's eleven days of 2026
    /// and 2027 (service-public.fr's lists); a country not known has none.
    #[test]
    fn france_s_national_holidays() {
        assert_eq!(easter(2024), date(2024, 3, 31));
        assert_eq!(easter(2025), date(2025, 4, 20));
        assert_eq!(easter(2026), date(2026, 4, 5));
        assert_eq!(easter(2027), date(2027, 3, 28));
        let y2026 = national("fr", 2026);
        assert_eq!(y2026.len(), 11);
        for day in [date(2026, 4, 6), date(2026, 5, 14), date(2026, 5, 25), date(2026, 7, 14), date(2026, 11, 11)] {
            assert!(y2026.contains(&day), "{day}");
        }
        assert!(is_national("FR", date(2027, 5, 6)), "Ascension 2027");
        assert!(is_national("FR", date(2027, 5, 17)), "Whit Monday 2027");
        assert!(!is_national("FR", date(2026, 4, 3)), "Good Friday: regional alone");
        assert!(!is_national("FR", date(2026, 12, 26)), "26 December: regional alone");
        assert!(national("XX", 2026).is_empty());
    }
}
