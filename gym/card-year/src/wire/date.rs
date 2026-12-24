// lane: wire
//! Days and calendar dates (`rules-design.md` §2.2). A day is an *epoch day*, days since 1970-01-01,
//! as a `u32`; dates are proleptic Gregorian; integer arithmetic only.

use super::consts::DAY_NS;

/// A calendar date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    /// The year, from 1970.
    pub year: u32,
    /// The month, 1 to 12.
    pub month: u8,
    /// The day of the month, 1 to 31.
    pub day: u8,
}

/// The epoch day of a timestamp, `ts / DAY_NS`; every `u64` has one that fits (§2.2; WIRE-014).
// @spec NC-GYM-CARD-RULES-WIRE-014, NC-GYM-CARD-RULES-WIRE-022
#[inline]
pub fn day_of(timestamp_ns: u64) -> u32 {
    // At most 213,503, so the cast loses nothing.
    (timestamp_ns / DAY_NS) as u32
}

/// `dom(d)`: the day of the month of an epoch day, 1 to 31 (§2.2; WIRE-015). Total over `u32`.
// @spec NC-GYM-CARD-RULES-WIRE-015
#[inline]
pub fn dom(day: u32) -> u8 {
    civil(day).day
}

/// The calendar date of an epoch day (§2.2; WIRE-015). Total over `u32`.
// @spec NC-GYM-CARD-RULES-WIRE-015
pub fn civil(day: u32) -> Date {
    // Counted in years that begin on 1 March, so that a leap day ends its year. Day 719,468 of such a count
    // from 0000-03-01 is 1970-01-01. `yoe` is the year of the 400-year era, `doy` the day of the year.
    let z = u64::from(day) + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    Date {
        year: (era * 400 + yoe + u64::from(month <= 2)) as u32,
        month: month as u8,
        day: (doy - (153 * mp + 2) / 5 + 1) as u8,
    }
}

/// The epoch day of a date, `None` when the date does not exist or lies before 1970-01-01
/// (§2.2; WIRE-015; `NC-GYM-CARD-WORLD-012`).
// @spec NC-GYM-CARD-RULES-WIRE-015
pub fn epoch_day(date: Date) -> Option<u32> {
    let Date { year, month, day } = date;
    if year < 1970 || day < 1 || day > days_in_month(year, month)? {
        return None;
    }
    let (m, d) = (u64::from(month), u64::from(day));
    let y = u64::from(year) - u64::from(m <= 2);
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let (era, yoe) = (y / 400, y % 400);
    let doe = 365 * yoe + yoe / 4 - yoe / 100 + (153 * mp + 2) / 5 + d - 1;
    u32::try_from(era * 146_097 + doe - 719_468).ok()
}

/// The number of days of a month, `None` when there is no such month.
fn days_in_month(year: u32, month: u8) -> Option<u8> {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => Some(29),
        2 => Some(28),
        4 | 6 | 9 | 11 => Some(30),
        1..=12 => Some(31),
        _ => None,
    }
}

/// Reads exactly `YYYY-MM-DD` (`world-design.md` §6.1; `NC-GYM-CARD-WORLD-012`, `NC-GYM-CARD-WORLD-095`).
/// `None` for any other text and for a date [`epoch_day`] refuses.
// @spec NC-GYM-CARD-WORLD-012
pub fn parse_date(text: &str) -> Option<u32> {
    let &[y0, y1, y2, y3, b'-', m0, m1, b'-', d0, d1] = text.as_bytes() else { return None };
    let number = |digits: &[u8]| {
        digits.iter().try_fold(0u32, |n, c| c.is_ascii_digit().then(|| n * 10 + u32::from(c - b'0')))
    };
    epoch_day(Date { year: number(&[y0, y1, y2, y3])?, month: number(&[m0, m1])? as u8, day: number(&[d0, d1])? as u8 })
}

/// Writes an epoch day as `YYYY-MM-DD` (`world-design.md` §6.1; `NC-GYM-CARD-WORLD-095`).
// @spec NC-GYM-CARD-WORLD-095
pub fn format_date(day: u32) -> String {
    let Date { year, month, day } = civil(day);
    format!("{year:04}-{month:02}-{day:02}")
}

/// `C`: the number of calendar months with at least one day in `start_day .. start_day + days`
/// (§2.1; WIRE-010; `NC-GYM-CARD-WORLD-099`). A range that would end past the last `u32` day ends there.
// @spec NC-GYM-CARD-RULES-WIRE-010
pub fn months_touched(start_day: u32, days: u32) -> u32 {
    if days == 0 {
        return 0;
    }
    let month_number = |day: u32| {
        let d = civil(day);
        d.year * 12 + u32::from(d.month)
    };
    month_number(start_day.saturating_add(days - 1)) - month_number(start_day) + 1
}
