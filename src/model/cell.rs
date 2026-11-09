//! Formatting tiberius column data into the display text of one cell.

use std::fmt::Write as _;

use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use tiberius::{ColumnData, FromSql};

/// A binary cell is rendered as at most this many bytes, then `…`.
const MAX_BINARY_BYTES: usize = 1024;
/// Hex digits, uppercase, the way SSMS prints `varbinary`.
const HEX_DIGITS: &[u8; 16] = b"0123456789ABCDEF";

/// Appends the display text of `data` to `out`; returns false for SQL NULL (writes nothing).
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
        ColumnData::Binary(value) => match value.as_deref() {
            Some(bytes) => {
                write_binary(out, bytes);
                true
            }
            None => false,
        },
        ColumnData::Numeric(value) => write_displayed(out, value.as_ref()),
        ColumnData::Xml(value) => write_displayed(out, value.as_deref()),
        ColumnData::DateTime(value) => write_chrono(
            out,
            ColumnData::DateTime(*value),
            |when: NaiveDateTime, out| {
                let _ = write!(out, "{}", when.format("%Y-%m-%d %H:%M:%S%.3f"));
            },
        ),
        ColumnData::SmallDateTime(value) => write_chrono(
            out,
            ColumnData::SmallDateTime(*value),
            |when: NaiveDateTime, out| {
                let _ = write!(out, "{}", when.format("%Y-%m-%d %H:%M"));
            },
        ),
        ColumnData::DateTime2(value) => write_chrono(
            out,
            ColumnData::DateTime2(*value),
            |when: NaiveDateTime, out| {
                let _ = write!(out, "{}", when.format("%Y-%m-%d %H:%M:%S"));
                write_fraction(out, when.nanosecond());
            },
        ),
        ColumnData::Date(value) => {
            write_chrono(out, ColumnData::Date(*value), |day: NaiveDate, out| {
                let _ = write!(out, "{}", day.format("%Y-%m-%d"));
            })
        }
        ColumnData::Time(value) => {
            write_chrono(out, ColumnData::Time(*value), |clock: NaiveTime, out| {
                let _ = write!(out, "{}", clock.format("%H:%M:%S"));
                write_fraction(out, clock.nanosecond());
            })
        }
        ColumnData::DateTimeOffset(value) => write_chrono(
            out,
            ColumnData::DateTimeOffset(*value),
            |when: DateTime<FixedOffset>, out| {
                let _ = write!(out, "{}", when.format("%Y-%m-%d %H:%M:%S"));
                write_fraction(out, when.nanosecond());
                let _ = write!(out, " {}", when.format("%:z"));
            },
        ),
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
fn write_binary(out: &mut String, bytes: &[u8]) {
    out.push_str("0x");
    for byte in bytes.iter().take(MAX_BINARY_BYTES) {
        out.push(HEX_DIGITS[usize::from(byte >> 4)] as char);
        out.push(HEX_DIGITS[usize::from(byte & 0x0f)] as char);
    }
    if bytes.len() > MAX_BINARY_BYTES {
        out.push('…');
    }
}

/// Converts the value of `data` to a chrono type and renders it; `?` when it is not representable.
fn write_chrono<T>(
    out: &mut String,
    data: ColumnData<'static>,
    render: impl FnOnce(T, &mut String),
) -> bool
where
    T: for<'a> FromSql<'a>,
{
    match T::from_sql(&data) {
        Err(_) => out.push('?'),
        Ok(None) => return false,
        Ok(Some(value)) => render(value, out),
    }
    true
}

/// Appends the fraction of a second without trailing zeros, nothing when the second is whole.
fn write_fraction(out: &mut String, nano: u32) {
    let nano = nano % 1_000_000_000;
    if nano == 0 {
        return;
    }
    let mark = out.len();
    out.push('.');
    let _ = write!(out, "{nano:09}");
    let zeros = out[mark..]
        .bytes()
        .rev()
        .take_while(|byte| *byte == b'0')
        .count();
    out.truncate(out.len() - zeros);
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

    // A numeric carries its scale: 123.45 in a numeric(9,4) is shown as 123.4500.
    #[test]
    fn numeric_keeps_the_stored_scale() {
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::Numeric(Some(Numeric::new_with_scale(1_234_500, 4))),
            &mut out
        ));
        assert!(write_cell(
            &ColumnData::Numeric(Some(Numeric::new_with_scale(-7, 2))),
            &mut out
        ));
        assert_eq!(out, "123.4500-0.07");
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

    // varbinary is uppercase hex, and a long value is cut at 1024 bytes so one cell stays cheap.
    #[test]
    fn binary_prints_uppercase_hex_cut_at_1024_bytes() {
        let bytes: Vec<u8> = (0..=255).cycle().take(MAX_BINARY_BYTES + 1).collect();
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::Binary(Some((&bytes[..]).into())),
            &mut out
        ));
        assert_eq!(out.len(), 2 + 2 * MAX_BINARY_BYTES + '…'.len_utf8());
        assert!(out.starts_with("0x00010203"));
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

    // `datetime2` shows the digits it stores: seven here, and no point at all for a whole second.
    #[test]
    fn datetime2_prints_the_stored_fraction_digits() {
        let day = Date::new(DAYS_FROM_YEAR_1);
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::DateTime2(Some(DateTime2::new(day, Time::new(495_001_234_567, 7)))),
            &mut out
        ));
        assert_eq!(out, "2026-11-09 13:45:00.1234567");
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::DateTime2(Some(DateTime2::new(day, Time::new(495_000_000_000, 7)))),
            &mut out
        ));
        assert_eq!(out, "2026-11-09 13:45:00");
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

    // `time` keeps its stored fraction digits and drops the trailing zeros of a 10^-7 scale.
    #[test]
    fn time_prints_its_fraction_without_trailing_zeros() {
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::Time(Some(Time::new(495_005_000_000, 7))),
            &mut out
        ));
        assert_eq!(out, "13:45:00.5");
    }

    // A `datetimeoffset` prints its offset after the time; tiberius reads the stored wall time as
    // UTC, so the time shown is the stored one moved into the offset's zone.
    #[test]
    fn datetimeoffset_prints_its_offset() {
        let when = DateTime2::new(Date::new(DAYS_FROM_YEAR_1), Time::new(495_005_000_000, 7));
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::DateTimeOffset(Some(DateTimeOffset::new(when, 60))),
            &mut out
        ));
        assert_eq!(out, "2026-11-09 14:45:00.5 +01:00");
    }

    // A day the driver cannot turn into a date is a `?`, not a panic and not an empty cell.
    #[test]
    fn unrepresentable_date_prints_a_question_mark() {
        let mut out = String::new();
        assert!(write_cell(
            &ColumnData::DateTime(Some(DateTime::new(i32::MIN, 0))),
            &mut out
        ));
        assert_eq!(out, "?");
    }

    // The cell is appended to the arena, so the text of earlier cells survives.
    #[test]
    fn text_is_appended_to_what_is_already_there() {
        let mut out = String::from("first|");
        assert!(write_cell(&ColumnData::I32(Some(7)), &mut out));
        assert_eq!(out, "first|7");
    }
}
