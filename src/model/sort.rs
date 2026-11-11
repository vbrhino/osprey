//! Sorting a result set locally: what a column's values are, and the row order they induce.
//!
//! The order is a permutation of row indices; the arena of cell text is never reordered or copied,
//! so a million rows cost one key per row and a `Vec<u32>`.

use std::borrow::Cow;
use std::cmp::Ordering;

use crate::model::result::ResultSet;

/// The kind of values a column holds, which decides how its cells are compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueKind {
    /// Text, compared ignoring case.
    Text,
    /// A number, compared by value.
    Number,
    /// A date or time, compared by its text, which is already chronological.
    Date,
    /// A 0/1 flag, compared by its text.
    Bit,
    /// Anything else, compared by its text.
    Other,
}

/// The kind of values a column of this server type holds; case and a `(n)` suffix are ignored.
pub fn value_kind(type_name: &str) -> ValueKind {
    let name = type_name
        .split('(')
        .next()
        .unwrap_or(type_name)
        .to_ascii_lowercase();
    match name.as_str() {
        "int" | "bigint" | "smallint" | "tinyint" | "decimal" | "numeric" | "float" | "real"
        | "money" | "smallmoney" | "long" | "integer" | "short" | "byte" | "double"
        | "half_float" | "scaled_float" | "unsigned_long" => ValueKind::Number,
        "char" | "varchar" | "nchar" | "nvarchar" | "text" | "ntext" | "xml" | "sysname"
        | "keyword" | "wildcard" | "constant_keyword" | "match_only_text" => ValueKind::Text,
        "date" | "datetime" | "datetime2" | "smalldatetime" | "time" | "datetimeoffset"
        | "date_nanos" => ValueKind::Date,
        "bit" | "boolean" => ValueKind::Bit,
        _ => ValueKind::Other,
    }
}

/// The row indices of `rs` in the order of `col`: descending mirrors ascending, NULL first ascending
/// and last descending, values that compare equal keeping their original order in both directions.
pub fn sort_order(rs: &ResultSet, col: usize, kind: ValueKind, descending: bool) -> Vec<u32> {
    let keys = keys_of(rs, col, kind);
    let mut order: Vec<u32> = (0..keys.len() as u32).collect();
    order.sort_by(|a, b| {
        let ordering = compare(&keys[*a as usize], &keys[*b as usize], kind);
        if descending {
            ordering.reverse()
        } else {
            ordering
        }
    });
    order
}

/// The sort key of one cell.
enum Key<'a> {
    /// A NULL cell.
    Null,
    /// A cell of a Number column that read as a number.
    Number(f64),
    /// Cell text: case-folded in a Text column, by its bytes in any other, including the cells of a
    /// Number column that did not parse.
    Text(Cow<'a, str>),
}

/// The key of every complete row of `col`: a Number column is parsed and a Text column is case-folded
/// once per row, not per comparison.
fn keys_of(rs: &ResultSet, col: usize, kind: ValueKind) -> Vec<Key<'_>> {
    (0..rs.row_count())
        .map(|row| match rs.cell(row, col) {
            None => Key::Null,
            Some(text) => match kind {
                ValueKind::Number => text
                    .parse::<f64>()
                    .map_or(Key::Text(Cow::Borrowed(text)), Key::Number),
                ValueKind::Text => Key::Text(folded(text)),
                _ => Key::Text(Cow::Borrowed(text)),
            },
        })
        .collect()
}

/// Cell text of a Text column lowercased once: an ASCII row stays borrowed, its case folded by the
/// comparison, a row with non-ASCII letters is lowercased into an owned `String`.
fn folded(text: &str) -> Cow<'_, str> {
    if text.is_ascii() {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(text.to_lowercase())
    }
}

/// Order of two keys of a `kind` column: NULL first, then numbers in total order — so `NaN` and
/// infinity have one place in it — then text that did not read as a number.
fn compare(a: &Key<'_>, b: &Key<'_>, kind: ValueKind) -> Ordering {
    match (a, b) {
        (Key::Null, Key::Null) => Ordering::Equal,
        (Key::Null, _) => Ordering::Less,
        (_, Key::Null) => Ordering::Greater,
        (Key::Number(x), Key::Number(y)) => x.total_cmp(y),
        (Key::Number(_), _) => Ordering::Less,
        (_, Key::Number(_)) => Ordering::Greater,
        (Key::Text(x), Key::Text(y)) => match kind {
            ValueKind::Text => compare_folded(x, y),
            _ => x.cmp(y),
        },
    }
}

/// Order of two case-folded keys: their bytes with ASCII case folded, which is the whole Unicode fold
/// of an ASCII row and a no-op on a row already lowercased when its key was made.
fn compare_folded(a: &str, b: &str) -> Ordering {
    a.bytes()
        .map(|byte| byte.to_ascii_lowercase())
        .cmp(b.bytes().map(|byte| byte.to_ascii_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::result::ColumnMeta;
    use std::time::{Duration, Instant};

    /// Result set of `columns` (name, server type) holding `cells` row-major; `None` is NULL.
    fn set(columns: &[(&str, &str)], cells: &[Option<&str>]) -> ResultSet {
        let mut rs = ResultSet::new(
            columns
                .iter()
                .map(|(name, type_name)| ColumnMeta {
                    name: (*name).to_owned(),
                    type_name: (*type_name).to_owned(),
                })
                .collect(),
        );
        for cell in cells {
            rs.push_cell(|text| match cell {
                Some(value) => {
                    text.push_str(value);
                    true
                }
                None => false,
            })
            .unwrap();
        }
        rs
    }

    /// The text of `col` in the row order `order`, NULL as `-`.
    fn sorted(rs: &ResultSet, order: &[u32], col: usize) -> Vec<String> {
        order
            .iter()
            .map(|&row| rs.cell(row as usize, col).unwrap_or("-").to_owned())
            .collect()
    }

    // a column sorted by the wrong kind of comparison: every server type has to reach its kind,
    // whatever case or precision the server wrote it in.
    #[test]
    fn every_server_type_maps_to_its_kind() {
        for type_name in [
            "int",
            "BIGINT",
            "smallint",
            "tinyint",
            "decimal(10,2)",
            "NUMERIC",
            "float",
            "real",
            "money",
            "smallmoney",
        ] {
            assert_eq!(value_kind(type_name), ValueKind::Number, "{type_name}");
        }
        for type_name in [
            "char(10)",
            "VARCHAR(max)",
            "nvarchar",
            "NCHAR",
            "text",
            "ntext",
            "xml",
            "sysname",
        ] {
            assert_eq!(value_kind(type_name), ValueKind::Text, "{type_name}");
        }
        for type_name in [
            "date",
            "datetime",
            "datetime2(7)",
            "smalldatetime",
            "time",
            "datetimeoffset",
        ] {
            assert_eq!(value_kind(type_name), ValueKind::Date, "{type_name}");
        }
        for type_name in ["bit", "boolean"] {
            assert_eq!(value_kind(type_name), ValueKind::Bit, "{type_name}");
        }
        // Elasticsearch answers sort by the type name its own columns carry.
        for type_name in [
            "long",
            "integer",
            "short",
            "byte",
            "double",
            "half_float",
            "scaled_float",
            "unsigned_long",
        ] {
            assert_eq!(value_kind(type_name), ValueKind::Number, "{type_name}");
        }
        for type_name in ["keyword", "wildcard", "constant_keyword", "match_only_text"] {
            assert_eq!(value_kind(type_name), ValueKind::Text, "{type_name}");
        }
        assert_eq!(value_kind("date_nanos"), ValueKind::Date);
        for type_name in ["uniqueidentifier", "varbinary", "VARBINARY(50)", "image"] {
            assert_eq!(value_kind(type_name), ValueKind::Other, "{type_name}");
        }
    }

    // a Number column sorted by its digits puts 10 before 9 and loses the sign, and its text has to
    // trail every number rather than land among them.
    #[test]
    fn number_column_sorts_by_value_with_unparseable_text_last() {
        let rs = set(
            &[("aantal", "int")],
            &["10", "9", "-2", "1.5", "geen", "7"].map(Some),
        );
        let ascending = sort_order(&rs, 0, ValueKind::Number, false);
        assert_eq!(
            sorted(&rs, &ascending, 0),
            ["-2", "1.5", "7", "9", "10", "geen"]
        );
        let descending = sort_order(&rs, 0, ValueKind::Number, true);
        assert_eq!(
            sorted(&rs, &descending, 0),
            ["geen", "10", "9", "7", "1.5", "-2"]
        );
    }

    // text compared by its bytes puts Banana before apple: a Text column folds case, and descending
    // is the mirror of that, not the byte order.
    #[test]
    fn text_column_sorts_ignoring_case() {
        let rs = set(
            &[("naam", "nvarchar")],
            &["Banana", "apple", "Cherry", "appel"].map(Some),
        );
        let ascending = sort_order(&rs, 0, ValueKind::Text, false);
        assert_eq!(
            sorted(&rs, &ascending, 0),
            ["appel", "apple", "Banana", "Cherry"]
        );
        let descending = sort_order(&rs, 0, ValueKind::Text, true);
        assert_eq!(
            sorted(&rs, &descending, 0),
            ["Cherry", "Banana", "apple", "appel"]
        );
    }

    // a row folded once has to land where folding every comparison put it: an ASCII row compared by its
    // raw bytes against a lowercased one puts `Bob` before `año` instead of after it.
    #[test]
    fn non_ascii_case_pairs_sort_like_folding_every_comparison() {
        let rs = set(
            &[("naam", "nvarchar")],
            &["Zebra", "Élan", "élan", "Bob", "año"].map(Some),
        );
        let ascending = sort_order(&rs, 0, ValueKind::Text, false);
        assert_eq!(
            sorted(&rs, &ascending, 0),
            ["año", "Bob", "Zebra", "Élan", "élan"]
        );
        let descending = sort_order(&rs, 0, ValueKind::Text, true);
        assert_eq!(
            sorted(&rs, &descending, 0),
            ["Élan", "élan", "Zebra", "Bob", "año"]
        );
    }

    // NULL is not the empty string, in any kind: it leads ascending and trails descending instead of
    // sorting as the zero-length text it leaves in the arena.
    #[test]
    fn null_sorts_first_ascending_and_last_descending() {
        let rs = set(
            &[("aantal", "int"), ("opmerking", "varchar")],
            &[
                Some("5"),
                Some("b"),
                None,
                None,
                Some("1"),
                Some("a"),
                None,
                None,
            ],
        );
        let ascending = sort_order(&rs, 0, ValueKind::Number, false);
        assert_eq!(sorted(&rs, &ascending, 0), ["-", "-", "1", "5"]);
        let descending = sort_order(&rs, 0, ValueKind::Number, true);
        assert_eq!(sorted(&rs, &descending, 0), ["5", "1", "-", "-"]);
        let ascending = sort_order(&rs, 1, ValueKind::Text, false);
        assert_eq!(sorted(&rs, &ascending, 1), ["-", "-", "a", "b"]);
        let descending = sort_order(&rs, 1, ValueKind::Text, true);
        assert_eq!(sorted(&rs, &descending, 1), ["b", "a", "-", "-"]);
    }

    // descending built by reversing an ascending sort, or a tie broken by the value behind it, flips
    // rows that compare equal: every kind of tie keeps the original row order, in both directions.
    #[test]
    fn equal_rows_keep_their_original_order_in_both_directions() {
        let rs = set(
            &[("status", "varchar"), ("waarde", "int"), ("rij", "int")],
            &[
                Some("Geluk"),
                None,
                Some("1"),
                Some("geluk"),
                Some("1"),
                Some("2"),
                Some("GELUK"),
                Some("1.0"),
                Some("3"),
                Some("geluk"),
                None,
                Some("4"),
                Some("Geluk"),
                Some("geen"),
                Some("5"),
                Some("geluk"),
                Some("geen"),
                Some("6"),
            ],
        );
        let text_ascending = sort_order(&rs, 0, ValueKind::Text, false);
        assert_eq!(
            sorted(&rs, &text_ascending, 2),
            ["1", "2", "3", "4", "5", "6"]
        );
        let text_descending = sort_order(&rs, 0, ValueKind::Text, true);
        assert_eq!(
            sorted(&rs, &text_descending, 2),
            ["1", "2", "3", "4", "5", "6"]
        );
        let number_ascending = sort_order(&rs, 1, ValueKind::Number, false);
        assert_eq!(
            sorted(&rs, &number_ascending, 2),
            ["1", "4", "2", "3", "5", "6"]
        );
        let number_descending = sort_order(&rs, 1, ValueKind::Number, true);
        assert_eq!(
            sorted(&rs, &number_descending, 2),
            ["5", "6", "2", "3", "1", "4"]
        );
    }

    // a Number cell reading NaN compared Equal to everything breaks the total order `sort_by` requires,
    // which can panic: NaN and infinity need one place in the order, before the text that never parsed.
    #[test]
    fn non_finite_numbers_have_one_place_in_the_order() {
        let rs = set(
            &[("getal", "float")],
            &["10", "NaN", "-inf", "9", "geen"].map(Some),
        );
        let ascending = sort_order(&rs, 0, ValueKind::Number, false);
        assert_eq!(
            sorted(&rs, &ascending, 0),
            ["-inf", "9", "10", "NaN", "geen"]
        );
        let descending = sort_order(&rs, 0, ValueKind::Number, true);
        assert_eq!(
            sorted(&rs, &descending, 0),
            ["geen", "NaN", "10", "9", "-inf"]
        );
    }

    // cells are stored row-major: sorting the second column steps a whole row at a time, not one cell.
    #[test]
    fn sorting_a_column_reads_that_column_of_every_row() {
        let rs = set(
            &[("id", "int"), ("naam", "nvarchar")],
            &[
                Some("1"),
                Some("twee"),
                Some("2"),
                Some("een"),
                Some("3"),
                Some("drie"),
            ],
        );
        let ascending = sort_order(&rs, 1, ValueKind::Text, false);
        assert_eq!(sorted(&rs, &ascending, 1), ["drie", "een", "twee"]);
        assert_eq!(sorted(&rs, &ascending, 0), ["3", "2", "1"]);
    }

    // a set whose last row is still streaming holds cells past its last complete row: the order covers
    // `row_count` rows, not every cell that is there.
    #[test]
    fn a_trailing_partial_row_is_left_out_of_the_order() {
        let rs = set(
            &[("a", "int"), ("b", "int")],
            &[Some("2"), Some("9"), Some("1"), Some("5"), Some("3")],
        );
        let ascending = sort_order(&rs, 0, ValueKind::Number, false);
        assert_eq!(sorted(&rs, &ascending, 0), ["1", "2"]);
    }

    // only a Number column parses and only a Text column folds case: folding or parsing every kind
    // sorts a GUID or hex column by lowercase letters or by value.
    #[test]
    fn other_kinds_compare_their_text_as_it_is() {
        let rs = set(
            &[("id", "uniqueidentifier")],
            &["9", "10", "a", "B"].map(Some),
        );
        let ascending = sort_order(&rs, 0, ValueKind::Other, false);
        assert_eq!(sorted(&rs, &ascending, 0), ["10", "9", "B", "a"]);
    }

    // keys parsed per comparison, or the arena reordered instead of a permutation, blow the budget the
    // grid needs: run this with `cargo test --release -- --ignored`.
    #[test]
    #[ignore = "sorts a million rows"]
    fn a_million_number_rows_sort_in_under_a_second() {
        let rows = 1_000_000usize;
        let mut rs = ResultSet::new(vec![ColumnMeta {
            name: "id".to_owned(),
            type_name: "int".to_owned(),
        }]);
        let mut seed = 0x2545_F491_4F6C_DD1D_u64;
        for _ in 0..rows {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let value = (seed % rows as u64).to_string();
            rs.push_cell(|text| {
                text.push_str(&value);
                true
            })
            .unwrap();
        }

        let started = Instant::now();
        let order = sort_order(&rs, 0, ValueKind::Number, false);
        let elapsed = started.elapsed();

        assert_eq!(order.len(), rows);
        assert!(
            elapsed < Duration::from_secs(1),
            "sorting {rows} number rows took {:.0} ms",
            elapsed.as_secs_f64() * 1_000.0
        );
    }
}
