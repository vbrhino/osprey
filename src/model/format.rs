//! How a cell is shown: the form of a number, a date and a NULL in the grid and in the plain copy.
//!
//! The arena keeps the canonical text the DB thread wrote; this module only dresses it up for the
//! cells on screen. Anything that leaves the app — Copy as INSERT, JSON, the exports — reads the
//! canonical text and never comes here.

use std::borrow::Cow;

/// How a number groups its thousands and spells its decimal point.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberFormat {
    /// `1234.56`: the text the server sent, as it is.
    #[default]
    Plain,
    /// `1,234.56`: thousands with `,`, decimal point `.`.
    Comma,
    /// `1.234,56`: thousands with `.`, decimal point `,`.
    Dot,
}

impl NumberFormat {
    /// Every choice, in the order the Preferences menu lists them.
    pub const ALL: [NumberFormat; 3] =
        [NumberFormat::Plain, NumberFormat::Comma, NumberFormat::Dot];

    /// The stored text: "plain" | "comma" | "dot".
    pub fn label(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Comma => "comma",
            Self::Dot => "dot",
        }
    }

    /// The choice stored as `label`; None for any other text.
    pub fn parse(label: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|format| format.label() == label)
    }

    /// The menu entry: a number in this format, so the choice shows what it does.
    pub fn entry(self) -> &'static str {
        match self {
            Self::Plain => "1234.56",
            Self::Comma => "1,234.56",
            Self::Dot => "1.234,56",
        }
    }
}

/// How the day part of a date is spelled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateFormat {
    /// `2026-11-16`: the ISO day the server sends.
    #[default]
    Iso,
    /// `16/11/2026`: day and month before the year.
    DayMonthYear,
}

impl DateFormat {
    /// Every choice, in the order the Preferences menu lists them.
    pub const ALL: [DateFormat; 2] = [DateFormat::Iso, DateFormat::DayMonthYear];

    /// The stored text: "iso" | "dmy".
    pub fn label(self) -> &'static str {
        match self {
            Self::Iso => "iso",
            Self::DayMonthYear => "dmy",
        }
    }

    /// The choice stored as `label`; None for any other text.
    pub fn parse(label: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|format| format.label() == label)
    }

    /// The menu entry: a day in this format, so the choice shows what it does.
    pub fn entry(self) -> &'static str {
        match self {
            Self::Iso => "2026-11-16",
            Self::DayMonthYear => "16/11/2026",
        }
    }
}

/// What a grid draws for a cell that is NULL.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NullDisplay {
    /// The word `NULL`.
    #[default]
    Null,
    /// Nothing at all.
    Empty,
    /// `∅`.
    Symbol,
}

impl NullDisplay {
    /// Every choice, in the order the Preferences menu lists them.
    pub const ALL: [NullDisplay; 3] = [NullDisplay::Null, NullDisplay::Symbol, NullDisplay::Empty];

    /// The stored text: "null" | "symbol" | "empty".
    pub fn label(self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Symbol => "symbol",
            Self::Empty => "empty",
        }
    }

    /// The choice stored as `label`; None for any other text.
    pub fn parse(label: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|shown| shown.label() == label)
    }

    /// The menu entry that picks this way of drawing NULL.
    pub fn entry(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            _ => self.text(),
        }
    }

    /// The text a NULL cell shows; empty for [`NullDisplay::Empty`].
    pub fn text(self) -> &'static str {
        match self {
            Self::Null => "NULL",
            Self::Symbol => "∅",
            Self::Empty => "",
        }
    }
}

/// The part of a column's server type that its display form depends on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnType {
    /// A whole number: `tinyint`, `smallint`, `int`, `bigint`, and the integer types of the other
    /// engines.
    Integer,
    /// A fixed-point number with a decimal point: `decimal`, `numeric`, `money`, `smallmoney`.
    Decimal,
    /// An approximate number, written in its shortest round-trip form: `float`, `real`, `double`.
    Float,
    /// A day without a time of day: `date`.
    Date,
    /// A day and a time of day: `datetime`, `datetime2`, `smalldatetime`.
    DateTime,
    /// A day, a time of day and an offset: `datetimeoffset`.
    DateTimeOffset,
    /// A time of day without a day: `time`.
    Time,
    /// Anything the formats never touch.
    Other,
}

impl ColumnType {
    /// The kind of column this server type is; case, a `(n)` suffix and a precision are ignored.
    pub fn parse(type_name: &str) -> Self {
        let name = type_name.split('(').next().unwrap_or(type_name);
        if named(name, &INTEGER_TYPES) {
            Self::Integer
        } else if named(name, &DECIMAL_TYPES) {
            Self::Decimal
        } else if named(name, &FLOAT_TYPES) {
            Self::Float
        } else if named(name, &DATE_TYPES) {
            Self::Date
        } else if named(name, &DATE_TIME_TYPES) {
            Self::DateTime
        } else if named(name, &OFFSET_TYPES) {
            Self::DateTimeOffset
        } else if named(name, &TIME_TYPES) {
            Self::Time
        } else {
            Self::Other
        }
    }
}

/// Server types drawn as whole numbers, SQL Server's and Elasticsearch's names alike.
const INTEGER_TYPES: [&str; 9] = [
    "tinyint",
    "smallint",
    "int",
    "integer",
    "bigint",
    "long",
    "short",
    "byte",
    "unsigned_long",
];

/// Server types drawn as a fixed-point number with a decimal point.
const DECIMAL_TYPES: [&str; 4] = ["decimal", "numeric", "money", "smallmoney"];

/// Server types drawn as an approximate number.
const FLOAT_TYPES: [&str; 5] = ["float", "real", "double", "half_float", "scaled_float"];

/// Server types holding a day without a time of day.
const DATE_TYPES: [&str; 2] = ["date", "date_nanos"];

/// Server types holding a day and a time of day.
const DATE_TIME_TYPES: [&str; 3] = ["datetime", "datetime2", "smalldatetime"];

/// Server types holding a day, a time of day and an offset.
const OFFSET_TYPES: [&str; 1] = ["datetimeoffset"];

/// Server types holding a time of day without a day.
const TIME_TYPES: [&str; 1] = ["time"];

/// Whether `name` is one of `names`, ignoring case and without building a lowercased copy.
fn named(name: &str, names: &[&str]) -> bool {
    names
        .iter()
        .any(|candidate| name.eq_ignore_ascii_case(candidate))
}

/// How the grid and the plain copy show a cell: the form of its numbers and dates, and what stands
/// for NULL.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CellFormat {
    /// How a number groups its thousands and spells its decimal point.
    pub numbers: NumberFormat,
    /// How the day part of a date is spelled.
    pub dates: DateFormat,
    /// What a NULL cell shows.
    pub null: NullDisplay,
}

impl CellFormat {
    /// Whether every cell is drawn as the server sent it: no number and no date is rebuilt.
    pub fn is_canonical(&self) -> bool {
        self.numbers == NumberFormat::Plain && self.dates == DateFormat::Iso
    }

    /// `text` of a column of `ty` as this format shows it; the text itself when nothing was chosen,
    /// so the grid keeps the arena's own bytes.
    pub fn display<'a>(&self, text: &'a str, ty: ColumnType) -> Cow<'a, str> {
        if self.is_canonical() {
            return Cow::Borrowed(text);
        }
        match ty {
            ColumnType::Integer | ColumnType::Decimal | ColumnType::Float => self.number(text),
            ColumnType::Date | ColumnType::DateTime | ColumnType::DateTimeOffset => self.day(text),
            ColumnType::Time | ColumnType::Other => Cow::Borrowed(text),
        }
    }

    /// The number `text` in `self.numbers`: grouped thousands, the chosen decimal point, the sign
    /// outside the grouping. Text that is not a plain decimal — an exponent, `NaN`, a lone sign —
    /// stays as the server sent it.
    fn number<'a>(&self, text: &'a str) -> Cow<'a, str> {
        let (group, point) = match self.numbers {
            NumberFormat::Plain => return Cow::Borrowed(text),
            NumberFormat::Comma => (',', '.'),
            NumberFormat::Dot => ('.', ','),
        };
        let (sign, digits) = text
            .strip_prefix('-')
            .map_or(("", text), |rest| ("-", rest));
        let (whole, fraction) = match digits.split_once('.') {
            Some((whole, fraction)) if !fraction.is_empty() && is_digits(fraction) => {
                (whole, Some(fraction))
            }
            None => (digits, None),
            Some(_) => return Cow::Borrowed(text),
        };
        if whole.is_empty() || !is_digits(whole) {
            return Cow::Borrowed(text);
        }
        let mut out = String::with_capacity(text.len() + text.len() / 3 + 1);
        out.push_str(sign);
        let head = whole.len() % 3;
        out.push_str(&whole[..head]);
        for group_start in (head..whole.len()).step_by(3) {
            if group_start > 0 {
                out.push(group);
            }
            out.push_str(&whole[group_start..group_start + 3]);
        }
        if let Some(fraction) = fraction {
            out.push(point);
            out.push_str(fraction);
        }
        Cow::Owned(out)
    }

    /// The date `text` in `self.dates`: `DD/MM/YYYY` where the canonical text has `YYYY-MM-DD`, the
    /// time of day, fraction and offset behind it untouched.
    fn day<'a>(&self, text: &'a str) -> Cow<'a, str> {
        if self.dates == DateFormat::Iso {
            return Cow::Borrowed(text);
        }
        // the ten bytes are read as bytes: a cell that is not ten ASCII day characters would cut a
        // multi-byte character at byte 9 and is drawn as it came
        let bytes = text.as_bytes();
        if bytes.len() < 10
            || !all_digits(&bytes[..4])
            || bytes[4] != b'-'
            || !all_digits(&bytes[5..7])
            || bytes[7] != b'-'
            || !all_digits(&bytes[8..10])
        {
            return Cow::Borrowed(text);
        }
        Cow::Owned(format!(
            "{}/{}/{}{}",
            &text[8..10],
            &text[5..7],
            &text[..4],
            &text[10..]
        ))
    }
}

/// Whether every character of `digits` is an ASCII digit.
fn is_digits(digits: &str) -> bool {
    all_digits(digits.as_bytes())
}

/// Whether every byte of `bytes` is an ASCII digit.
fn all_digits(bytes: &[u8]) -> bool {
    bytes.iter().all(u8::is_ascii_digit)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The format a Belgian user picks: `1.234,56` and `16/11/2026`.
    fn european() -> CellFormat {
        CellFormat {
            numbers: NumberFormat::Dot,
            dates: DateFormat::DayMonthYear,
            null: NullDisplay::Null,
        }
    }

    // grouping every number column and leaving every other column alone: a decimal gets its point
    // and its grouping, an int column holding a year is grouped like any other integer, and text
    // that looks like a number is not touched.
    #[test]
    fn every_number_column_groups_and_a_text_column_stays_as_it_is() {
        let format = european();
        assert_eq!(
            format.display("1234.5", ColumnType::Decimal),
            "1.234,5",
            "a `decimal` of scale 1"
        );
        assert_eq!(
            format.display("1234567", ColumnType::Integer),
            "1.234.567",
            "a `bigint`"
        );
        assert_eq!(
            format.display("2026", ColumnType::Integer),
            "2.026",
            "an `int` holding a year groups like every other integer"
        );
        assert_eq!(
            format.display("1234.5", ColumnType::Other),
            "1234.5",
            "a `varchar` that looks like a number"
        );
    }

    // the day moves and nothing else does: the time of day, its fraction and the offset of a
    // `datetimeoffset` stay exactly as the DB thread wrote them, and a `time` column has no day to
    // move. The texts are the ones `model::cell` writes for these columns.
    #[test]
    fn the_day_comes_first_and_the_time_of_day_stays_behind_it() {
        let format = european();
        assert_eq!(format.display("2026-11-09", ColumnType::Date), "09/11/2026");
        assert_eq!(
            format.display("2026-11-09 13:45:00.123", ColumnType::DateTime),
            "09/11/2026 13:45:00.123",
            "a `datetime` keeps its three fraction digits"
        );
        assert_eq!(
            format.display("2026-11-09 13:45", ColumnType::DateTime),
            "09/11/2026 13:45",
            "a `smalldatetime` has no seconds"
        );
        assert_eq!(
            format.display(
                "2026-11-09 14:45:00.5000000 +01:00",
                ColumnType::DateTimeOffset
            ),
            "09/11/2026 14:45:00.5000000 +01:00",
            "a `datetimeoffset` keeps its offset"
        );
        assert_eq!(
            format.display("13:45:00.1234567", ColumnType::Time),
            "13:45:00.1234567",
            "a `time` has no day"
        );
        assert_eq!(
            format.display("2026-11-16T14:03:00Z", ColumnType::Date),
            "16/11/2026T14:03:00Z",
            "an Elasticsearch `date` written with a T and a Z keeps both"
        );
    }

    // an Elasticsearch `date` field holds whatever the source sent: text that is not ten day
    // characters is drawn as it is, and a multi-byte character where the day would end must not cut
    // the cell's text in the middle of a character.
    #[test]
    fn a_date_column_holding_anything_else_is_drawn_as_it_came() {
        let format = european();
        for text in ["", "2026", "2026-11", "abc", "2026-11-1é", "0001-01-01"] {
            let shown = format.display(text, ColumnType::Date);
            if text == "0001-01-01" {
                assert_eq!(shown, "01/01/0001", "a year of four digits is still a day");
            } else {
                assert_eq!(shown, text, "`{text}` is not a day");
            }
        }
    }

    // a float is written in its shortest round-trip form: an exponent, `NaN` or a lone sign is not
    // a plain decimal and grouping it would invent digits or move the exponent.
    #[test]
    fn a_number_that_is_not_a_plain_decimal_stays_as_the_server_sent_it() {
        let format = european();
        for text in ["1e300", "1.5e-8", "NaN", "-", ".5", "12a34"] {
            assert_eq!(
                format.display(text, ColumnType::Float),
                text,
                "`{text}` is not a plain decimal"
            );
        }
        assert_eq!(format.display("1234.5", ColumnType::Float), "1.234,5");
    }

    // the sign of a negative money value belongs outside the grouping, a number of three digits or
    // fewer is written without a separator, and a whole part that divides by three gets no leading
    // separator.
    #[test]
    fn the_sign_stays_outside_the_grouping_and_short_numbers_are_not_grouped() {
        let format = european();
        assert_eq!(format.display("-1234.56", ColumnType::Decimal), "-1.234,56");
        assert_eq!(format.display("-1234", ColumnType::Integer), "-1.234");
        assert_eq!(format.display("-0.5", ColumnType::Decimal), "-0,5");
        assert_eq!(format.display("0.5", ColumnType::Decimal), "0,5");
        assert_eq!(format.display("12", ColumnType::Integer), "12");
        assert_eq!(format.display("123", ColumnType::Integer), "123");
        assert_eq!(format.display("1234", ColumnType::Integer), "1.234");
        assert_eq!(format.display("123456", ColumnType::Integer), "123.456");
        assert_eq!(format.display("100000", ColumnType::Integer), "100.000");
        assert_eq!(
            format.display("1234.", ColumnType::Decimal),
            "1234.",
            "a point without digits behind it gets no separator of its own"
        );
        let comma = CellFormat {
            numbers: NumberFormat::Comma,
            ..CellFormat::default()
        };
        assert_eq!(
            comma.display("1234567.5", ColumnType::Decimal),
            "1,234,567.5"
        );
        assert_eq!(comma.display("-1234", ColumnType::Integer), "-1,234");
    }

    // the default format hands back the arena's own text: a grid of a million rows may not copy
    // every cell it draws.
    #[test]
    fn the_default_format_returns_the_text_it_was_given_without_rebuilding_it() {
        let format = CellFormat::default();
        for ty in [
            ColumnType::Integer,
            ColumnType::Decimal,
            ColumnType::Float,
            ColumnType::Date,
            ColumnType::DateTime,
            ColumnType::DateTimeOffset,
            ColumnType::Time,
            ColumnType::Other,
        ] {
            assert!(
                matches!(format.display("1234.5", ty), Cow::Borrowed(t) if t == "1234.5"),
                "the default format copies the text of a {ty:?} column"
            );
        }
    }

    // the two formats are independent: a picked number format leaves a date, a `time` and a text
    // column as they are, and a picked date format leaves numbers as they are.
    #[test]
    fn a_number_format_leaves_dates_alone_and_a_date_format_leaves_numbers_alone() {
        let numbers_only = CellFormat {
            numbers: NumberFormat::Dot,
            ..CellFormat::default()
        };
        assert_eq!(
            numbers_only.display("2026-11-16", ColumnType::Date),
            "2026-11-16",
            "an ISO date with a European number format"
        );
        assert_eq!(
            numbers_only.display("13:45:00", ColumnType::Time),
            "13:45:00"
        );
        assert_eq!(numbers_only.display("1234.5", ColumnType::Other), "1234.5");
        assert_eq!(
            numbers_only.display("1234.5", ColumnType::Decimal),
            "1.234,5"
        );
        let dates_only = CellFormat {
            dates: DateFormat::DayMonthYear,
            ..CellFormat::default()
        };
        assert!(
            matches!(
                dates_only.display("1234567", ColumnType::Integer),
                Cow::Borrowed(_)
            ),
            "a date format does not rebuild a number"
        );
    }

    // the server names a type with its precision, not always in lower case, and an Elasticsearch
    // index names the same kind of column differently: a type that maps to the wrong kind never gets
    // its format, or a text column gets one.
    #[test]
    fn every_server_type_maps_to_the_kind_of_column_it_is() {
        for (type_name, expected) in [
            ("int", ColumnType::Integer),
            ("Int", ColumnType::Integer),
            ("tinyint", ColumnType::Integer),
            ("smallint", ColumnType::Integer),
            ("bigint", ColumnType::Integer),
            ("numeric(10,2)", ColumnType::Decimal),
            ("DECIMAL(18,4)", ColumnType::Decimal),
            ("money", ColumnType::Decimal),
            ("smallmoney", ColumnType::Decimal),
            ("float", ColumnType::Float),
            ("real", ColumnType::Float),
            ("date", ColumnType::Date),
            ("datetime", ColumnType::DateTime),
            ("datetime2(7)", ColumnType::DateTime),
            ("smalldatetime", ColumnType::DateTime),
            ("datetimeoffset", ColumnType::DateTimeOffset),
            ("time", ColumnType::Time),
            ("long", ColumnType::Integer),
            ("unsigned_long", ColumnType::Integer),
            ("double", ColumnType::Float),
            ("half_float", ColumnType::Float),
            ("scaled_float(10)", ColumnType::Float),
            ("date_nanos", ColumnType::Date),
            ("bit", ColumnType::Other),
            ("NVarChar", ColumnType::Other),
            ("uniqueidentifier", ColumnType::Other),
            ("", ColumnType::Other),
        ] {
            assert_eq!(ColumnType::parse(type_name), expected, "`{type_name}`");
        }
    }
}
