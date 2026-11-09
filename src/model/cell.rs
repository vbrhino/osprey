//! Formatting tiberius column data into the display text of one cell.

use std::fmt::Write as _;

use chrono::{DateTime, Datelike, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use tiberius::numeric::Numeric;
use tiberius::{ColumnData, FromSql, time};

/// A binary cell is rendered as at most this many bytes, then `…`.
const MAX_BINARY_BYTES: usize = 1024;
/// Hex digits, uppercase, the way SSMS prints `varbinary`.
const HEX_DIGITS: &[u8; 16] = b"0123456789ABCDEF";

/// Appends the display text of `data` to `out`; returns false for SQL NULL (writes nothing).
///
/// Every piece of a value is written into `out` directly — dates and times field by field, never
/// through chrono's `Display for DelayedFormat`, which formats into a temporary `String` and
/// re-parses its pattern per call — so a cell costs no heap beyond the growth of the arena.
pub fn write_cell(data: &ColumnData<'_>, out: &mut String) -> bool {
    match data {
        ColumnData::U8(value) => write_displayed(out, *value),
        ColumnData::I16(value) => write_displayed(out, *value),
        ColumnData::I32(value) => write_displayed(out, *value),
        ColumnData::I64(value) => write_displayed(out, *value),
        ColumnData::F32(value) => write_displayed(out, *value),
        ColumnData::F64(value) => write_displayed(out, *value),
        ColumnData::Bit(value) => write_displayed(out, value.map(u8::from)),
        ColumnData::String(value) => write_displayed(out, value.as_deref()),
        ColumnData::Guid(value) => write_guid(out, *value),
        ColumnData::Binary(value) => write_binary(out, value.as_deref()),
        ColumnData::Numeric(value) => write_numeric(out, *value),
        ColumnData::Xml(value) => write_displayed(out, value.as_deref()),
        ColumnData::DateTime(value) => write_datetime(out, *value),
        ColumnData::SmallDateTime(value) => write_small_datetime(out, *value),
        ColumnData::DateTime2(value) => write_datetime2(out, *value),
        ColumnData::Date(value) => write_date(out, *value),
        ColumnData::Time(value) => write_time(out, *value),
        ColumnData::DateTimeOffset(value) => write_datetime_offset(out, *value),
    }
}

/// Appends a value in its `Display` form; false for SQL NULL.
fn write_displayed<T: std::fmt::Display>(out: &mut String, value: Option<T>) -> bool {
    match value {
        Some(value) => {
            let _ = write!(out, "{value}");
            true
        }
        None => false,
    }
}

/// Appends a Guid uppercase and hyphenated, the way SSMS prints `uniqueidentifier`.
fn write_guid(out: &mut String, value: Option<tiberius::Uuid>) -> bool {
    match value {
        Some(id) => {
            let _ = write!(out, "{id:X}");
            true
        }
        None => false,
    }
}

/// Appends `0x` and uppercase hex, at most [`MAX_BINARY_BYTES`] bytes, then `…` when there are more.
fn write_binary(out: &mut String, value: Option<&[u8]>) -> bool {
    let Some(bytes) = value else { return false };
    out.push_str("0x");
    for byte in bytes.iter().take(MAX_BINARY_BYTES) {
        out.push(HEX_DIGITS[usize::from(byte >> 4)] as char);
        out.push(HEX_DIGITS[usize::from(byte & 0x0f)] as char);
    }
    if bytes.len() > MAX_BINARY_BYTES {
        out.push('…');
    }
    true
}

/// Appends `numeric`/`decimal` with its stored scale: 123.45 in a `numeric(9,4)` is `123.4500`,
/// and a scale of 0 has no decimal point, as in SSMS.
fn write_numeric(out: &mut String, value: Option<Numeric>) -> bool {
    let Some(value) = value else { return false };
    if value.scale() == 0 {
        let _ = write!(out, "{}", value.int_part());
    } else {
        let _ = write!(out, "{value}");
    }
    true
}

/// `datetime`: three fraction digits, the 1/300 s resolution the column stores.
fn write_datetime(out: &mut String, value: Option<time::DateTime>) -> bool {
    match NaiveDateTime::from_sql(&ColumnData::DateTime(value)) {
        Ok(Some(when)) => {
            write_day(out, when.date());
            out.push(' ');
            write_clock(out, when.time());
            let _ = write!(out, ".{:03}", when.nanosecond() / 1_000_000 % 1000);
        }
        Ok(None) => return false,
        Err(_) => out.push('?'),
    }
    true
}

/// `smalldatetime`: minutes only, the resolution the column stores.
fn write_small_datetime(out: &mut String, value: Option<time::SmallDateTime>) -> bool {
    match NaiveDateTime::from_sql(&ColumnData::SmallDateTime(value)) {
        Ok(Some(when)) => {
            write_day(out, when.date());
            let _ = write!(out, " {:02}:{:02}", when.hour(), when.minute());
        }
        Ok(None) => return false,
        Err(_) => out.push('?'),
    }
    true
}

/// `datetime2`: the fraction digits it holds, without the trailing zeros of its scale.
fn write_datetime2(out: &mut String, value: Option<time::DateTime2>) -> bool {
    match NaiveDateTime::from_sql(&ColumnData::DateTime2(value)) {
        Ok(Some(when)) => {
            write_day(out, when.date());
            out.push(' ');
            write_clock(out, when.time());
            write_fraction(out, when.nanosecond());
        }
        Ok(None) => return false,
        Err(_) => out.push('?'),
    }
    true
}

/// `date`: a day without a time of day.
fn write_date(out: &mut String, value: Option<time::Date>) -> bool {
    match NaiveDate::from_sql(&ColumnData::Date(value)) {
        Ok(Some(day)) => write_day(out, day),
        Ok(None) => return false,
        Err(_) => out.push('?'),
    }
    true
}

/// `time`: a time of day with its fraction digits.
fn write_time(out: &mut String, value: Option<time::Time>) -> bool {
    match NaiveTime::from_sql(&ColumnData::Time(value)) {
        Ok(Some(clock)) => {
            write_clock(out, clock);
            write_fraction(out, clock.nanosecond());
        }
        Ok(None) => return false,
        Err(_) => out.push('?'),
    }
    true
}

/// `datetimeoffset`: the time in its own zone, then that zone's offset from UTC.
fn write_datetime_offset(out: &mut String, value: Option<time::DateTimeOffset>) -> bool {
    match DateTime::<FixedOffset>::from_sql(&ColumnData::DateTimeOffset(value)) {
        Ok(Some(when)) => {
            write_day(out, when.date_naive());
            out.push(' ');
            write_clock(out, when.time());
            write_fraction(out, when.nanosecond());
            out.push(' ');
            write_offset(out, *when.offset());
        }
        Ok(None) => return false,
        Err(_) => out.push('?'),
    }
    true
}

/// `2026-11-09`
fn write_day(out: &mut String, day: NaiveDate) {
    let _ = write!(out, "{:04}-{:02}-{:02}", day.year(), day.month(), day.day());
}

/// `13:45:00`
fn write_clock(out: &mut String, clock: NaiveTime) {
    let _ = write!(
        out,
        "{:02}:{:02}:{:02}",
        clock.hour(),
        clock.minute(),
        clock.second()
    );
}

/// The fraction of a second, leading zeros kept, trailing zeros dropped, nothing for a whole second.
fn write_fraction(out: &mut String, nano: u32) {
    let nano = nano % 1_000_000_000;
    if nano == 0 {
        return;
    }
    let mark = out.len();
    let _ = write!(out, ".{nano:09}");
    let zeros = out[mark..]
        .bytes()
        .rev()
        .take_while(|byte| *byte == b'0')
        .count();
    out.truncate(out.len() - zeros);
}

/// `+01:00`
fn write_offset(out: &mut String, offset: FixedOffset) {
    let minutes = offset.local_minus_utc() / 60;
    let sign = if minutes < 0 { '-' } else { '+' };
    let _ = write!(
        out,
        "{sign}{:02}:{:02}",
        minutes.abs() / 60,
        minutes.abs() % 60
    );
}

#[cfg(test)]
mod tests {
    use super::{MAX_BINARY_BYTES, write_cell};
    use tiberius::ColumnData;
    use tiberius::numeric::Numeric;
    use tiberius::time::{Date, DateTime, DateTime2, DateTimeOffset, SmallDateTime, Time};

    /// 2026-11-09 in days since 0001-01-01 (`date`) and since 1900-01-01 (`datetime`).
    const DAYS_FROM_YEAR_1: u32 = 739_928;
    const DAYS_FROM_1900: i32 = 46_333;

    /// 13:45 at a 10^-7 scale, and the same second plus a fraction, for `time`/`datetime2`.
    fn seconds_at_scale_7(seconds: u64, fraction: u64) -> Time {
        Time::new(seconds * 10_000_000 + fraction, 7)
    }

    // A NULL is no text at all, in every variant, so the arena keeps the cell empty.
    #[test]
    fn null_of_every_variant_writes_nothing() {
        let nulls = [
            ColumnData::U8(None),
            ColumnData::I16(None),
            ColumnData::I32(None),
            ColumnData::I64(None),
            ColumnData::F32(None),
            ColumnData::F64(None),
            ColumnData::Bit(None),
            ColumnData::String(None),
            ColumnData::Guid(None),
            ColumnData::Binary(None),
            ColumnData::Numeric(None),
            ColumnData::Xml(None),
            ColumnData::DateTime(None),
            ColumnData::SmallDateTime(None),
            ColumnData::Time(None),
            ColumnData::Date(None),
            ColumnData::DateTime2(None),
            ColumnData::DateTimeOffset(None),
        ];
        for data in &nulls {
            let mut out = String::from("|");
            assert!(!write_cell(data, &mut out), "{data:?} is not NULL");
            assert_eq!(out, "|", "{data:?} wrote text");
        }
    }

    // A bit is 1/0 for the grid, not the Rust words true/false.
    #[test]
    fn bit_prints_one_and_zero() {
        let mut out = String::new();
        assert!(write_cell(&ColumnData::Bit(Some(true)), &mut out));
        assert!(write_cell(&ColumnData::Bit(Some(false)), &mut out));
        assert_eq!(out, "10");
    }

    // Numbers keep the driver's own rendering: no rounding, no grouping, no exponent added.
    #[test]
    fn numbers_print_their_display_form() {
        let cells = [
            (ColumnData::U8(Some(255)), "255"),
            (ColumnData::I16(Some(-32768)), "-32768"),
            (ColumnData::I32(Some(-2147483648)), "-2147483648"),
            (
                ColumnData::I64(Some(9223372036854775807)),
                "9223372036854775807",
            ),
            (ColumnData::F32(Some(1.5)), "1.5"),
            (ColumnData::F64(Some(-0.25)), "-0.25"),
        ];
        for (data, expected) in &cells {
            let mut out = String::new();
            assert!(write_cell(data, &mut out));
            assert_eq!(out, *expected, "{data:?}");
        }
    }

    // A numeric carries its scale: 123.45 in a numeric(9,4) is 123.4500, and scale 0 has no point.
    #[test]
    fn numeric_keeps_the_stored_scale() {
        let cells = [
            (Numeric::new_with_scale(1_234_500, 4), "123.4500"),
            (Numeric::new_with_scale(-7, 2), "-0.07"),
            (Numeric::new_with_scale(123, 0), "123"),
        ];
        for (value, expected) in &cells {
            let mut out = String::new();
            assert!(write_cell(&ColumnData::Numeric(Some(*value)), &mut out));
            assert_eq!(out, *expected, "{value}");
        }
    }

    // SSMS prints a uniqueidentifier uppercase with hyphens; uuid's own Display is lowercase.
    #[test]
    fn guid_prints_uppercase_hyphenated() {
        let id = tiberius::Uuid::parse_str("6f9619ff-8b86-d011-b42d-00c04fc964ff").unwrap();
        let mut out = String::new();
        assert!(write_cell(&ColumnData::Guid(Some(id)), &mut out));
        assert_eq!(out, "6F9619FF-8B86-D011-B42D-00C04FC964FF");
    }

    // Text reaches the arena as it is: no quoting, no escaping.
    #[test]
    fn text_is_written_verbatim() {
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::String(Some("it's a \"test\" ✓".into())),
            &mut out
        ));
        assert_eq!(out, "it's a \"test\" ✓");
    }

    // varbinary is uppercase hex, and only a value longer than 1024 bytes is cut and marked.
    #[test]
    fn binary_prints_uppercase_hex_cut_at_1024_bytes() {
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::Binary(Some((&[0x0A, 0xBC][..]).into())),
            &mut out
        ));
        assert_eq!(out, "0x0ABC");

        let bytes: Vec<u8> = (0..=255).cycle().take(MAX_BINARY_BYTES).collect();
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::Binary(Some((&bytes[..]).into())),
            &mut out
        ));
        assert_eq!(out.len(), 2 + 2 * MAX_BINARY_BYTES);
        assert!(out.starts_with("0x00010203"));
        assert!(out.ends_with("FF"));

        let longer: Vec<u8> = (0..=255).cycle().take(MAX_BINARY_BYTES + 1).collect();
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::Binary(Some((&longer[..]).into())),
            &mut out
        ));
        assert_eq!(out.len(), 2 + 2 * MAX_BINARY_BYTES + '…'.len_utf8());
        assert!(out.ends_with("FF…"));
    }

    // `datetime` stores 1/300 seconds and is shown with exactly three fraction digits.
    #[test]
    fn datetime_prints_three_fraction_digits() {
        // 46333 days after 1900-01-01, 14850037/300 s after midnight = 13:45:00.123
        let when = DateTime::new(DAYS_FROM_1900, 14_850_037);
        let mut out = String::new();
        assert!(write_cell(&ColumnData::DateTime(Some(when)), &mut out));
        assert_eq!(out, "2026-11-09 13:45:00.123");
    }

    // `datetime2` shows the digits it holds: seven here, trailing zeros dropped, no point at all
    // for a whole second.
    #[test]
    fn datetime2_prints_the_stored_fraction_digits() {
        let day = Date::new(DAYS_FROM_YEAR_1);
        let cases = [
            (seconds_at_scale_7(49_500, 1_234_567), "13:45:00.1234567"),
            (seconds_at_scale_7(49_500, 1_234_500), "13:45:00.12345"),
            (seconds_at_scale_7(49_500, 0), "13:45:00"),
        ];
        for (clock, expected) in &cases {
            let mut out = String::new();
            assert!(write_cell(
                &ColumnData::DateTime2(Some(DateTime2::new(day, *clock))),
                &mut out
            ));
            assert_eq!(out, format!("2026-11-09 {expected}"));
        }
    }

    // `smalldatetime` has no seconds: showing them would invent precision the column does not have.
    #[test]
    fn smalldatetime_prints_whole_minutes() {
        let when = SmallDateTime::new(DAYS_FROM_1900 as u16, 13 * 60 + 45);
        let mut out = String::new();
        assert!(write_cell(&ColumnData::SmallDateTime(Some(when)), &mut out));
        assert_eq!(out, "2026-11-09 13:45");
    }

    // `date` is a day without a time of day.
    #[test]
    fn date_prints_the_day_only() {
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::Date(Some(Date::new(DAYS_FROM_YEAR_1))),
            &mut out
        ));
        assert_eq!(out, "2026-11-09");
    }

    // `time` keeps the leading zeros of its fraction (.05 is not .5, 100 ns is not .1) and pads
    // single-digit hours and minutes.
    #[test]
    fn time_prints_its_fraction_without_trailing_zeros() {
        let cases = [
            (seconds_at_scale_7(49_500, 5_000_000), "13:45:00.5"),
            (seconds_at_scale_7(49_500, 500_000), "13:45:00.05"),
            (seconds_at_scale_7(49_500, 1), "13:45:00.0000001"),
            (seconds_at_scale_7(32_700, 5_000_000), "09:05:00.5"),
        ];
        for (clock, expected) in &cases {
            let mut out = String::new();
            assert!(write_cell(&ColumnData::Time(Some(*clock)), &mut out));
            assert_eq!(out, *expected);
        }
    }

    // A `datetimeoffset` prints its offset after the time; tiberius reads the stored wall time as
    // UTC, so the time shown is that time moved into the offset's zone.
    #[test]
    fn datetimeoffset_prints_its_offset() {
        let when = DateTime2::new(
            Date::new(DAYS_FROM_YEAR_1),
            seconds_at_scale_7(49_500, 5_000_000),
        );
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::DateTimeOffset(Some(DateTimeOffset::new(when, 60))),
            &mut out
        ));
        assert_eq!(out, "2026-11-09 14:45:00.5 +01:00");
    }

    // A value the driver cannot turn into a date or an offset is a `?`, not a panic and not empty.
    #[test]
    fn unrepresentable_value_prints_a_question_mark() {
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::DateTime(Some(DateTime::new(i32::MIN, 0))),
            &mut out
        ));
        assert!(write_cell(
            &ColumnData::DateTimeOffset(Some(DateTimeOffset::new(
                DateTime2::new(Date::new(DAYS_FROM_YEAR_1), Time::new(0, 7)),
                900,
            ))),
            &mut out
        ));
        assert_eq!(out, "??");
    }

    // Every kind of value is appended to the arena: the text of earlier cells survives, also for
    // the paths that write a value in several pieces.
    #[test]
    fn every_value_is_appended_to_the_text_already_there() {
        let id = tiberius::Uuid::parse_str("6f9619ff-8b86-d011-b42d-00c04fc964ff").unwrap();
        let day = Date::new(DAYS_FROM_YEAR_1);
        let cells = [
            (ColumnData::I32(Some(7)), "7"),
            (
                ColumnData::Binary(Some((&[0x0A, 0xBC][..]).into())),
                "0x0ABC",
            ),
            (
                ColumnData::Guid(Some(id)),
                "6F9619FF-8B86-D011-B42D-00C04FC964FF",
            ),
            (
                ColumnData::DateTime2(Some(DateTime2::new(
                    day,
                    seconds_at_scale_7(49_500, 1_234_567),
                ))),
                "2026-11-09 13:45:00.1234567",
            ),
            (
                ColumnData::DateTimeOffset(Some(DateTimeOffset::new(
                    DateTime2::new(day, seconds_at_scale_7(49_500, 5_000_000)),
                    -120,
                ))),
                "2026-11-09 11:45:00.5 -02:00",
            ),
        ];
        let mut out = String::from("first|");
        let mut expected = String::from("first|");
        for (data, text) in &cells {
            assert!(write_cell(data, &mut out), "{data:?}");
            expected.push_str(text);
        }
        assert_eq!(out, expected);
    }
}
