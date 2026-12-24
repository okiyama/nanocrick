// lane: wire
//! Days and calendar dates (`rules-design.md` §2.2). A day is an *epoch day*, days since 1970-01-01,
//! as a `u32`; dates are proleptic Gregorian; integer arithmetic only.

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
#[inline]
pub fn day_of(timestamp_ns: u64) -> u32 {
    let _ = timestamp_ns;
    todo!()
}

/// `dom(d)`: the day of the month of an epoch day, 1 to 31 (§2.2; WIRE-015). Total over `u32`.
#[inline]
pub fn dom(day: u32) -> u8 {
    let _ = day;
    todo!()
}

/// The calendar date of an epoch day (§2.2; WIRE-015). Total over `u32`.
pub fn civil(day: u32) -> Date {
    let _ = day;
    todo!()
}

/// The epoch day of a date, `None` when the date does not exist or lies before 1970-01-01
/// (§2.2; WIRE-015; `NC-GYM-CARD-WORLD-012`).
pub fn epoch_day(date: Date) -> Option<u32> {
    let _ = date;
    todo!()
}

/// Reads exactly `YYYY-MM-DD` (`world-design.md` §6.1; `NC-GYM-CARD-WORLD-012`, `NC-GYM-CARD-WORLD-095`).
/// `None` for any other text and for a date [`epoch_day`] refuses.
pub fn parse_date(text: &str) -> Option<u32> {
    let _ = text;
    todo!()
}

/// Writes an epoch day as `YYYY-MM-DD` (`world-design.md` §6.1; `NC-GYM-CARD-WORLD-095`).
pub fn format_date(day: u32) -> String {
    let _ = day;
    todo!()
}

/// `C`: the number of calendar months with at least one day in `start_day .. start_day + days`
/// (§2.1; WIRE-010; `NC-GYM-CARD-WORLD-099`).
pub fn months_touched(start_day: u32, days: u32) -> u32 {
    let _ = (start_day, days);
    todo!()
}
