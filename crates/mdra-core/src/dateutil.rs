// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

//! Calendar dates as the dashboard's `Date` uses them.
//!
//! A `YYYY-MM-DD` value is UTC midnight, which is what `new Date("YYYY-MM-DD")`
//! returns. Overdue compares that instant with local midnight passed in by the
//! page (`setHours(0, 0, 0, 0)`).

pub fn parse_ymd(text: &str) -> Option<(i32, u32, u32)> {
    let bytes = text.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let year: i32 = std::str::from_utf8(&bytes[0..4]).ok()?.parse().ok()?;
    let month: u32 = std::str::from_utf8(&bytes[5..7]).ok()?.parse().ok()?;
    let day: u32 = std::str::from_utf8(&bytes[8..10]).ok()?.parse().ok()?;
    if !(1..=12).contains(&month) {
        return None;
    }
    if day == 0 || day > days_in_month(year, month) {
        return None;
    }
    Some((year, month, day))
}

pub fn utc_midnight_ms(year: i32, month: u32, day: u32) -> i64 {
    days_from_civil(year, month as i32, day as i32) * 86_400_000
}

pub fn ymd_to_utc_ms(text: &str) -> Option<i64> {
    let (year, month, day) = parse_ymd(text)?;
    Some(utc_midnight_ms(year, month, day))
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn is_leap(year: i32) -> bool {
    let year = year as i64;
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Days since the Unix epoch. Howard Hinnant's civil-from-days inverse.
fn days_from_civil(mut year: i32, month: i32, day: i32) -> i64 {
    year -= i32::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = (year - era * 400) as i64;
    let month_prime = if month > 2 { month - 3 } else { month + 9 } as i64;
    let day_of_year = (153 * month_prime + 2) / 5 + day as i64 - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era as i64 * 146_097 + day_of_era - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unix_epoch_and_frozen_clock() {
        assert_eq!(utc_midnight_ms(1970, 1, 1), 0);
        assert_eq!(
            ymd_to_utc_ms("2026-06-01"),
            Some(utc_midnight_ms(2026, 6, 1))
        );
        assert_eq!(ymd_to_utc_ms("not-a-date"), None);
        assert_eq!(ymd_to_utc_ms("2026-02-31"), None);
        assert!(parse_ymd("2024-02-29").is_some());
        assert_eq!(parse_ymd("2026-02-29"), None);
    }
}
