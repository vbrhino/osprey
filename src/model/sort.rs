//! Sorting a result set locally: what a column's values are, and the row order they induce.
//!
//! The order is a permutation of row indices; the arena of cell text is never reordered or copied,
//! so a million rows cost one key per row and a `Vec<u32>`.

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
        | "money" | "smallmoney" => ValueKind::Number,
        "char" | "varchar" | "nchar" | "nvarchar" | "text" | "ntext" | "xml" | "sysname" => {
            ValueKind::Text
        }
        "date" | "datetime" | "datetime2" | "smalldatetime" | "time" | "datetimeoffset" => {
            ValueKind::Date
        }
        "bit" => ValueKind::Bit,
        _ => ValueKind::Other,
    }
}

/// The row indices of `rs` in the order of `col`: descending mirrors ascending, NULL first ascending
/// and last descending, values that compare equal keeping their original order in both directions.
pub fn sort_order(rs: &ResultSet, col: usize, kind: ValueKind, descending: bool) -> Vec<u32> {
    let keys = keys_of(rs, col, kind);
    let mut order: Vec<u32> = (0..keys.len() as u32).collect();
    order.sort_by(|a, b| {
        let ordering = compare(&keys[(*a) as usize], &keys[(*b) as usize], kind);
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
    /// Cell text: compared ignoring case in a Text column, as it is in any other.
    Text(&'a str),
}

/// The key of every complete row of `col`: a Number column is parsed once per row, not per comparison.
fn keys_of(rs: &ResultSet, col: usize, kind: ValueKind) -> Vec<Key<'_>> {
    (0..rs.row_count())
        .map(|row| match rs.cell(row, col) {
            None => Key::Null,
            Some(text) => match kind {
                ValueKind::Number => text.parse::<f64>().map_or(Key::Text(text), Key::Number),
                _ => Key::Text(text),
            },
        })
        .collect()
}

/// Order of two keys of a `kind` column: NULL first, then numbers, then text that is not a number.
fn compare(a: &Key<'_>, b: &Key<'_>, kind: ValueKind) -> Ordering {
    match (a, b) {
        (Key::Null, Key::Null) => Ordering::Equal,
        (Key::Null, _) => Ordering::Less,
        (_, Key::Null) => Ordering::Greater,
        (Key::Number(x), Key::Number(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
        (Key::Number(_), _) => Ordering::Less,
        (_, Key::Number(_)) => Ordering::Greater,
        (Key::Text(x), Key::Text(y)) => {
            if kind == ValueKind::Text {
                x.chars()
                    .flat_map(char::to_lowercase)
                    .cmp(y.chars().flat_map(char::to_lowercase))
            } else {
                x.cmp(y)
            }
        }
    }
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
        assert_eq!(value_kind("bit"), ValueKind::Bit);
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

    // NULL is not the empty string: it leads ascending and trails descending instead of sorting as
    // the zero-length text it leaves in the arena.
    #[test]
    fn null_sorts_first_ascending_and_last_descending() {
        let rs = set(&[("x", "int")], &[Some("5"), None, Some("1"), None]);
        let ascending = sort_order(&rs, 0, ValueKind::Number, false);
        assert_eq!(sorted(&rs, &ascending, 0), ["-", "-", "1", "5"]);
        let descending = sort_order(&rs, 0, ValueKind::Number, true);
        assert_eq!(sorted(&rs, &descending, 0), ["5", "1", "-", "-"]);
    }

    // descending built by reversing an ascending sort flips rows that compare equal: equal keys keep
    // the original row order, in both directions.
    #[test]
    fn equal_rows_keep_their_original_order_in_both_directions() {
        let rs = set(
            &[("status", "varchar"), ("rij", "int")],
            &[
                Some("Geluk"),
                Some("1"),
                Some("geluk"),
                Some("2"),
                Some("GELUK"),
                Some("3"),
            ],
        );
        let ascending = sort_order(&rs, 0, ValueKind::Text, false);
        assert_eq!(sorted(&rs, &ascending, 1), ["1", "2", "3"]);
        let descending = sort_order(&rs, 0, ValueKind::Text, true);
        assert_eq!(sorted(&rs, &descending, 1), ["1", "2", "3"]);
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
        for row in 0..rows {
            let value = (rows - row).to_string();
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
