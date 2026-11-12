//! Formatting tiberius column data into the display text of one cell.

use std::fmt::Write as _;

use chrono::{DateTime, Datelike, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use tiberius::numeric::Numeric;
use tiberius::{ColumnData, FromSql, time};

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
        ColumnData::F32(value) => write_float(out, *value),
        ColumnData::F64(value) => write_float(out, *value),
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

/// Appends a float in its shortest round-trip form: an exponent from 1e16 up or below 1e-4
/// (`1e300`, not 301 digits), no `.0` on a whole number; false for SQL NULL.
fn write_float<T: std::fmt::Debug>(out: &mut String, value: Option<T>) -> bool {
    let Some(value) = value else { return false };
    let start = out.len();
    let _ = write!(out, "{value:?}");
    if out[start..].ends_with(".0") {
        out.truncate(out.len() - 2);
    }
    true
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

/// Appends `0x` and every byte as uppercase hex.
fn write_binary(out: &mut String, value: Option<&[u8]>) -> bool {
    let Some(bytes) = value else { return false };
    out.push_str("0x");
    for byte in bytes {
        out.push(HEX_DIGITS[usize::from(byte >> 4)] as char);
        out.push(HEX_DIGITS[usize::from(byte & 0x0f)] as char);
    }
    true
}

/// Appends `numeric`/`decimal` with exactly its stored scale: 123.45 in a `numeric(9,4)` is
/// `123.4500`, a scale of 0 has no decimal point. The sign is taken from the value, because the
/// integer and fractional parts are truncated towards zero (`-0.50`, not `0.50`).
fn write_numeric(out: &mut String, value: Option<Numeric>) -> bool {
    let Some(value) = value else { return false };
    let sign = if value.value() < 0 { "-" } else { "" };
    let whole = value.int_part().unsigned_abs();
    if value.scale() == 0 {
        let _ = write!(out, "{sign}{whole}");
    } else {
        let _ = write!(
            out,
            "{sign}{whole}.{:0width$}",
            value.dec_part().unsigned_abs(),
            width = value.scale() as usize
        );
    }
    true
}

/// `datetime`: three fraction digits, the 1/300 s resolution the column stores. The nanoseconds
/// tiberius derives from 1/300 s ticks are rounded, so 2 ticks print `.007` as SSMS does.
fn write_datetime(out: &mut String, value: Option<time::DateTime>) -> bool {
    let Some(value) = value else { return false };
    match NaiveDateTime::from_sql(&ColumnData::DateTime(Some(value))) {
        Ok(Some(when)) => {
            write_day(out, when.date());
            out.push(' ');
            write_clock(out, when.time());
            let millis = (when.nanosecond() % 1_000_000_000 + 500_000) / 1_000_000;
            let _ = write!(out, ".{millis:03}");
        }
        Ok(None) => return false,
        Err(_) => out.push('?'),
    }
    true
}

/// `smalldatetime`: minutes only, the resolution the column stores.
fn write_small_datetime(out: &mut String, value: Option<time::SmallDateTime>) -> bool {
    let Some(value) = value else { return false };
    match NaiveDateTime::from_sql(&ColumnData::SmallDateTime(Some(value))) {
        Ok(Some(when)) => {
            write_day(out, when.date());
            let _ = write!(out, " {:02}:{:02}", when.hour(), when.minute());
        }
        Ok(None) => return false,
        Err(_) => out.push('?'),
    }
    true
}

/// `datetime2`: its date and time of day, then exactly `scale` fraction digits.
fn write_datetime2(out: &mut String, value: Option<time::DateTime2>) -> bool {
    let Some(value) = value else { return false };
    match NaiveDateTime::from_sql(&ColumnData::DateTime2(Some(value))) {
        Ok(Some(when)) => {
            write_day(out, when.date());
            out.push(' ');
            write_clock(out, when.time());
            write_scale_digits(out, value.time());
        }
        Ok(None) => return false,
        Err(_) => out.push('?'),
    }
    true
}

/// `date`: a day without a time of day.
fn write_date(out: &mut String, value: Option<time::Date>) -> bool {
    let Some(value) = value else { return false };
    match NaiveDate::from_sql(&ColumnData::Date(Some(value))) {
        Ok(Some(day)) => write_day(out, day),
        Ok(None) => return false,
        Err(_) => out.push('?'),
    }
    true
}

/// `time`: its time of day, then exactly `scale` fraction digits.
fn write_time(out: &mut String, value: Option<time::Time>) -> bool {
    let Some(value) = value else { return false };
    match NaiveTime::from_sql(&ColumnData::Time(Some(value))) {
        Ok(Some(clock)) => {
            write_clock(out, clock);
            write_scale_digits(out, value);
        }
        Ok(None) => return false,
        Err(_) => out.push('?'),
    }
    true
}

/// `datetimeoffset`: the time in its own zone with exactly `scale` fraction digits, then that
/// zone's offset from UTC.
fn write_datetime_offset(out: &mut String, value: Option<time::DateTimeOffset>) -> bool {
    let Some(value) = value else { return false };
    match DateTime::<FixedOffset>::from_sql(&ColumnData::DateTimeOffset(Some(value))) {
        Ok(Some(when)) => {
            write_day(out, when.date_naive());
            out.push(' ');
            write_clock(out, when.time());
            write_scale_digits(out, value.datetime2().time());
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

/// The fraction of a second in exactly the digits the column's scale holds, taken from the wire
/// increments below the whole second, so a `datetime2(7)` of `.1234500` keeps its zeros. No point
/// at scale 0, and none for a scale the wire cannot mean.
fn write_scale_digits(out: &mut String, clock: time::Time) {
    let scale = clock.scale() as u32;
    let Some(unit) = 10u64.checked_pow(scale) else {
        return;
    };
    if unit == 1 {
        return;
    }
    let _ = write!(
        out,
        ".{:0width$}",
        clock.increments() % unit,
        width = scale as usize
    );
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
    use super::write_cell;
    use tiberius::ColumnData;
    use tiberius::numeric::Numeric;
    use tiberius::time::{Date, DateTime, DateTime2, DateTimeOffset, SmallDateTime, Time};

    /// 2026-11-09 in days since 0001-01-01 (`date`) and since 1900-01-01 (`datetime`).
    const DAYS_FROM_YEAR_1: u32 = 739_928;
    const DAYS_FROM_1900: i32 = 46_333;

    /// A `time`/`datetime2` clock value: `seconds` since midnight plus `fraction` at `scale` digits.
    fn clock(seconds: u64, fraction: u64, scale: u8) -> Time {
        Time::new(seconds * 10u64.pow(scale as u32) + fraction, scale)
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

    // A numeric carries its scale: 123.45 in a numeric(9,4) is 123.4500, scale 0 has no point, and
    // a negative value keeps its sign whether its whole part is -123 or 0.
    #[test]
    fn numeric_keeps_the_stored_scale() {
        let cells = [
            (Numeric::new_with_scale(1_234_500, 4), "123.4500"),
            (Numeric::new_with_scale(-50, 2), "-0.50"),
            (Numeric::new_with_scale(-7, 2), "-0.07"),
            (Numeric::new_with_scale(-1_234, 2), "-12.34"),
            (Numeric::new_with_scale(123, 0), "123"),
            (Numeric::new_with_scale(-123, 0), "-123"),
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

    // varbinary is uppercase hex and is never cut: an export of 3 000 bytes holds all 3 000.
    #[test]
    fn binary_prints_uppercase_hex_in_full() {
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::Binary(Some((&[0x0A, 0xBC][..]).into())),
            &mut out
        ));
        assert_eq!(out, "0x0ABC");

        let bytes: Vec<u8> = (0..=255).cycle().take(3000).collect();
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::Binary(Some((&bytes[..]).into())),
            &mut out
        ));
        let expected: String = bytes.iter().map(|byte| format!("{byte:02X}")).collect();
        assert_eq!(out, format!("0x{expected}"));
    }

    // An f64 with a huge or tiny exponent is shown with an exponent, not as 301 digits; whole
    // floats lose the `.0` Rust's Debug adds.
    #[test]
    fn floats_use_an_exponent_when_extreme() {
        let cells = [
            (ColumnData::F64(Some(1e300)), "1e300"),
            (ColumnData::F64(Some(1e-300)), "1e-300"),
            (ColumnData::F64(Some(100.0)), "100"),
            (ColumnData::F64(Some(0.1)), "0.1"),
            (ColumnData::F32(Some(3.0)), "3"),
            (ColumnData::F64(Some(1e15)), "1000000000000000"),
            (ColumnData::F64(Some(1e16)), "1e16"),
            (ColumnData::F64(Some(0.0001)), "0.0001"),
            (ColumnData::F64(Some(0.00001)), "1e-5"),
            (ColumnData::F64(Some(-1e300)), "-1e300"),
            (ColumnData::F32(Some(0.1)), "0.1"),
        ];
        for (data, expected) in &cells {
            let mut out = String::new();
            assert!(write_cell(data, &mut out));
            assert_eq!(out, *expected, "{data:?}");
        }
    }

    // A whole float written after text ending in `.0` loses only its own `.0`.
    #[test]
    fn whole_float_keeps_the_text_before_it() {
        let mut out = String::from("1.0|");
        assert!(write_cell(&ColumnData::F64(Some(2.0)), &mut out));
        assert!(write_cell(&ColumnData::F64(Some(3.0)), &mut out));
        assert_eq!(out, "1.0|23");
    }

    // tiberius hands money over as f64 (wire integer / 10^4): its shortest form must keep all four
    // decimals, not a 17-digit float tail.
    #[test]
    fn money_from_the_driver_prints_its_four_decimals() {
        let cells = [
            (123456789.1234, "123456789.1234"),
            (0.0001, "0.0001"),
            (-19.9999, "-19.9999"),
        ];
        for (money, expected) in cells {
            let mut out = String::new();
            assert!(write_cell(&ColumnData::F64(Some(money)), &mut out));
            assert_eq!(out, expected);
        }
    }

    // `datetime` stores 1/300 seconds and is shown with exactly three fraction digits, rounded the
    // way SSMS rounds them: 2 ticks are .007, not .006.
    #[test]
    fn datetime_prints_three_fraction_digits() {
        // 46333 days after 1900-01-01; 14850037/300 s and 14850002/300 s after midnight
        let cases = [
            (DateTime::new(DAYS_FROM_1900, 14_850_037), "13:45:00.123"),
            (DateTime::new(DAYS_FROM_1900, 14_850_002), "13:45:00.007"),
            (DateTime::new(DAYS_FROM_1900, 14_850_000), "13:45:00.000"),
        ];
        for (when, expected) in &cases {
            let mut out = String::new();
            assert!(write_cell(&ColumnData::DateTime(Some(*when)), &mut out));
            assert_eq!(out, format!("2026-11-09 {expected}"));
        }
    }

    // `datetime2` prints exactly `scale` fraction digits, zeros and all, and no point at scale 0.
    #[test]
    fn datetime2_prints_the_stored_fraction_digits() {
        let day = Date::new(DAYS_FROM_YEAR_1);
        let cases = [
            (clock(49_500, 1_234_567, 7), "13:45:00.1234567"),
            (clock(49_500, 1_234_500, 7), "13:45:00.1234500"),
            (clock(49_500, 120, 3), "13:45:00.120"),
            (clock(49_500, 0, 0), "13:45:00"),
        ];
        for (when, expected) in &cases {
            let mut out = String::new();
            assert!(write_cell(
                &ColumnData::DateTime2(Some(DateTime2::new(day, *when))),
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

    // `time` prints exactly `scale` digits (.5 is a scale of 1, .0500000 is a scale of 7) and pads
    // single-digit hours and minutes.
    #[test]
    fn time_prints_exactly_its_scale_digits() {
        let cases = [
            (clock(49_500, 5, 1), "13:45:00.5"),
            (clock(49_500, 500_000, 7), "13:45:00.0500000"),
            (clock(49_500, 1, 7), "13:45:00.0000001"),
            (clock(49_500, 0, 7), "13:45:00.0000000"),
            (clock(32_700, 0, 0), "09:05:00"),
        ];
        for (when, expected) in &cases {
            let mut out = String::new();
            assert!(write_cell(&ColumnData::Time(Some(*when)), &mut out));
            assert_eq!(out, *expected);
        }
    }

    // A `datetimeoffset` prints its offset after the time; tiberius reads the stored wall time as
    // UTC, so the time shown is that time moved into the offset's zone.
    #[test]
    fn datetimeoffset_prints_its_offset() {
        let when = DateTime2::new(Date::new(DAYS_FROM_YEAR_1), clock(49_500, 5_000_000, 7));
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::DateTimeOffset(Some(DateTimeOffset::new(when, 60))),
            &mut out
        ));
        assert_eq!(out, "2026-11-09 14:45:00.5000000 +01:00");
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
                ColumnData::DateTime2(Some(DateTime2::new(day, clock(49_500, 1_234_567, 7)))),
                "2026-11-09 13:45:00.1234567",
            ),
            (
                ColumnData::DateTimeOffset(Some(DateTimeOffset::new(
                    DateTime2::new(day, clock(49_500, 5_000_000, 7)),
                    -120,
                ))),
                "2026-11-09 11:45:00.5000000 -02:00",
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
