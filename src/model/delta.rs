//! What changed between two runs of the same script: the cells that differ, and the numeric columns
//! as a difference per key and per second.

use std::collections::HashMap;

use crate::model::result::{ColumnMeta, ResultSet};

/// The type name the per-second columns of a comparison carry.
const RATE_TYPE: &str = "float";

/// The cells of `current` that differ from `previous`, as (row, column) of `current`. Rows are
/// matched by the cells of column `key` when it is named and both sets hold it, by position
/// otherwise; every cell of a row that has no match counts as changed. Sets with other columns
/// than each other have no cell in common and report none.
pub fn changed_cells(
    previous: &ResultSet,
    current: &ResultSet,
    key: Option<&str>,
) -> Vec<(usize, usize)> {
    if !same_columns(previous, current) {
        return Vec::new();
    }
    let by_key = key.and_then(|name| column_of(current, name));
    let index = by_key.map(|col| index_rows(previous, col));
    let mut changed = Vec::new();
    for row in 0..current.row_count() {
        let before = match (&index, by_key) {
            (Some(index), Some(col)) => current
                .cell(row, col)
                .and_then(|value| index.get(value))
                .copied(),
            _ => (row < previous.row_count()).then_some(row),
        };
        for col in 0..current.columns().len() {
            let same =
                before.is_some_and(|before| previous.cell(before, col) == current.cell(row, col));
            if !same {
                changed.push((row, col));
            }
        }
    }
    changed
}

/// `current` against `previous`, taken `seconds` apart, matched on the column `key`: the key and
/// the columns that are not numbers as in `current`, and each numeric column as two, its difference
/// and that difference per second. A value that fell below the earlier one (a counter the server
/// reset) counts from zero, so no difference is negative; a key `previous` lacks counts from zero
/// too. None when the key is not a column of both sets, the columns differ, `seconds` is not
/// positive, or no column is numeric.
pub fn compare(
    previous: &ResultSet,
    current: &ResultSet,
    key: &str,
    seconds: f64,
) -> Option<ResultSet> {
    if !same_columns(previous, current) || seconds <= 0.0 || !seconds.is_finite() {
        return None;
    }
    let key_col = column_of(current, key)?;
    let index = index_rows(previous, key_col);
    let numeric: Vec<bool> = (0..current.columns().len())
        .map(|col| col != key_col && is_numeric(previous, current, col))
        .collect();
    if !numeric.contains(&true) {
        return None;
    }

    let mut columns = Vec::new();
    for (col, meta) in current.columns().iter().enumerate() {
        if numeric[col] {
            columns.push(ColumnMeta {
                name: format!("{} delta", meta.name),
                type_name: meta.type_name.clone(),
            });
            columns.push(ColumnMeta {
                name: format!("{} per s", meta.name),
                type_name: RATE_TYPE.to_owned(),
            });
        } else {
            columns.push(meta.clone());
        }
    }
    let mut out = ResultSet::new(columns);
    for row in 0..current.row_count() {
        let before = current
            .cell(row, key_col)
            .and_then(|value| index.get(value))
            .copied();
        for (col, is_number) in numeric.iter().enumerate() {
            let now = current.cell(row, col);
            if !is_number {
                out.push_cell(|text| write_text(text, now)).ok()?;
                continue;
            }
            let earlier = before.and_then(|before| previous.cell(before, col));
            let delta = now.map(|now| difference(earlier, now));
            out.push_cell(|text| write_text(text, delta.as_ref().map(Delta::text).as_deref()))
                .ok()?;
            out.push_cell(|text| {
                write_text(
                    text,
                    delta.as_ref().map(|delta| delta.rate(seconds)).as_deref(),
                )
            })
            .ok()?;
        }
    }
    Some(out)
}

/// A difference between two readings of a column: exact while both are whole numbers.
enum Delta {
    /// Both readings are whole numbers.
    Whole(i64),
    /// At least one reading has a fraction.
    Fraction(f64),
}

impl Delta {
    /// The difference as the grid shows it.
    fn text(&self) -> String {
        match self {
            Delta::Whole(whole) => whole.to_string(),
            Delta::Fraction(fraction) => trimmed(*fraction, 3),
        }
    }

    /// The difference per second as the grid shows it.
    fn rate(&self, seconds: f64) -> String {
        let delta = match self {
            Delta::Whole(whole) => *whole as f64,
            Delta::Fraction(fraction) => *fraction,
        };
        trimmed(delta / seconds, 2)
    }
}

/// `now` minus `earlier`, from zero when there is no earlier reading or `now` is below it.
fn difference(earlier: Option<&str>, now: &str) -> Delta {
    let earlier = earlier.unwrap_or("0");
    if let (Ok(earlier), Ok(now)) = (earlier.parse::<i64>(), now.parse::<i64>()) {
        return Delta::Whole(now.checked_sub(earlier).filter(|d| *d >= 0).unwrap_or(now));
    }
    let now = now.parse::<f64>().unwrap_or(0.0);
    let earlier = earlier.parse::<f64>().unwrap_or(0.0);
    Delta::Fraction(if now >= earlier { now - earlier } else { now })
}

/// `value` with at most `places` decimals and no trailing zeros.
fn trimmed(value: f64, places: usize) -> String {
    let text = format!("{value:.places$}");
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        text
    }
}

/// Writes `value` into `text`; false (NULL) when there is none.
fn write_text(text: &mut String, value: Option<&str>) -> bool {
    match value {
        Some(value) => {
            text.push_str(value);
            true
        }
        None => false,
    }
}

/// Whether `previous` and `current` have the same columns by name.
fn same_columns(previous: &ResultSet, current: &ResultSet) -> bool {
    previous.columns().len() == current.columns().len()
        && previous
            .columns()
            .iter()
            .zip(current.columns())
            .all(|(a, b)| a.name.eq_ignore_ascii_case(&b.name))
}

/// The index of the column of `set` named `name`.
fn column_of(set: &ResultSet, name: &str) -> Option<usize> {
    set.columns()
        .iter()
        .position(|column| column.name.eq_ignore_ascii_case(name))
}

/// The first row of `set` per cell of column `col`.
fn index_rows(set: &ResultSet, col: usize) -> HashMap<&str, usize> {
    let mut index = HashMap::new();
    for row in 0..set.row_count() {
        if let Some(value) = set.cell(row, col) {
            index.entry(value).or_insert(row);
        }
    }
    index
}

/// Whether every cell of column `col` in both sets is a finite number or NULL, and `current` holds
/// at least one number.
fn is_numeric(previous: &ResultSet, current: &ResultSet, col: usize) -> bool {
    let number = |set: &ResultSet, row| {
        set.cell(row, col)
            .map(|text| text.parse::<f64>().is_ok_and(f64::is_finite))
    };
    for (set, rows) in [
        (previous, previous.row_count()),
        (current, current.row_count()),
    ] {
        for row in 0..rows {
            if number(set, row) == Some(false) {
                return false;
            }
        }
    }
    (0..current.row_count()).any(|row| number(current, row) == Some(true))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A set with the columns `names` and the `rows` of cells; "" is NULL.
    fn set(names: &[&str], rows: &[&[&str]]) -> ResultSet {
        let columns = names
            .iter()
            .map(|name| ColumnMeta {
                name: (*name).to_owned(),
                type_name: "bigint".to_owned(),
            })
            .collect();
        let mut set = ResultSet::new(columns);
        for row in rows {
            for cell in *row {
                set.push_cell(|text| {
                    text.push_str(cell);
                    !cell.is_empty()
                })
                .unwrap();
            }
        }
        set
    }

    /// The text of every cell of `set`, row by row.
    fn grid(set: &ResultSet) -> Vec<Vec<Option<String>>> {
        (0..set.row_count())
            .map(|row| {
                (0..set.columns().len())
                    .map(|col| set.cell(row, col).map(str::to_owned))
                    .collect()
            })
            .collect()
    }

    // two waits snapshots 30 s apart: a counter the server reset between them, a wait type that
    // only the later one has and a different row order must all come out non-negative and matched
    // by wait_type, not by position.
    #[test]
    fn waits_taken_30_seconds_apart_give_non_negative_deltas_per_key() {
        let columns = ["wait_type", "wait_ms", "tasks"];
        let before = set(
            &columns,
            &[&["CXPACKET", "1000", "10"], &["PAGEIOLATCH_SH", "900", "9"]],
        );
        let after = set(
            &columns,
            &[
                &["PAGEIOLATCH_SH", "1500", "12"],
                &["CXPACKET", "40", "1"],
                &["LCK_M_X", "300", "3"],
            ],
        );

        let delta = compare(&before, &after, "wait_type", 30.0).unwrap();

        let names: Vec<&str> = delta.columns().iter().map(|c| c.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "wait_type",
                "wait_ms delta",
                "wait_ms per s",
                "tasks delta",
                "tasks per s"
            ]
        );
        let text = |a: &str| Some(a.to_owned());
        assert_eq!(
            grid(&delta),
            [
                [
                    text("PAGEIOLATCH_SH"),
                    text("600"),
                    text("20"),
                    text("3"),
                    text("0.1")
                ],
                [
                    text("CXPACKET"),
                    text("40"),
                    text("1.33"),
                    text("1"),
                    text("0.03")
                ],
                [
                    text("LCK_M_X"),
                    text("300"),
                    text("10"),
                    text("3"),
                    text("0.1")
                ],
            ]
        );
    }

    // a NULL reading must stay NULL in both new columns, and a key the first run lacks counts from
    // zero.
    #[test]
    fn null_numbers_stay_null_and_new_keys_count_from_zero() {
        let columns = ["query_hash", "statement", "reads"];
        let before = set(&columns, &[&["0xA", "select 1", "5"]]);
        let after = set(&columns, &[&["0xA", "select 1", "9"], &["0xB", "", ""]]);

        let delta = compare(&before, &after, "query_hash", 10.0).unwrap();

        assert_eq!(grid(&delta)[1], [Some("0xB".to_owned()), None, None, None]);
        assert_eq!(grid(&delta)[0][2].as_deref(), Some("4"));
        let after = set(&columns, &[&["0xB", "x", "2"]]);
        let delta = compare(&before, &after, "query_hash", 10.0).unwrap();
        assert_eq!(grid(&delta)[0][2].as_deref(), Some("2"));
    }

    // a column with no number in the later run leaves nothing to diff.
    #[test]
    fn a_set_without_numbers_gives_no_delta() {
        let columns = ["k", "reads"];
        let before = set(&columns, &[&["a", "5"]]);
        let after = set(&columns, &[&["a", ""]]);

        assert!(compare(&before, &after, "k", 10.0).is_none());
    }

    // fractions must diff without being rounded to whole numbers, and a fraction that fell (a
    // reset) must not come out negative.
    #[test]
    fn fractional_columns_diff_exactly_and_never_go_negative() {
        let before = set(&["k", "cpu"], &[&["a", "1.5"], &["b", "7.25"]]);
        let after = set(&["k", "cpu"], &[&["a", "4.0"], &["b", "0.5"]]);

        let delta = compare(&before, &after, "k", 10.0).unwrap();

        assert_eq!(
            grid(&delta),
            [
                [
                    Some("a".to_owned()),
                    Some("2.5".to_owned()),
                    Some("0.25".to_owned())
                ],
                [
                    Some("b".to_owned()),
                    Some("0.5".to_owned()),
                    Some("0.05".to_owned())
                ],
            ]
        );
    }

    // a missing key column, other columns than the first run, or a clock that stood still must
    // not produce a table of nonsense or a division by zero.
    #[test]
    fn nothing_comparable_gives_no_delta() {
        let a = set(&["k", "n"], &[&["x", "1"]]);
        let b = set(&["k", "n"], &[&["x", "2"]]);
        let other = set(&["k", "m"], &[&["x", "2"]]);

        assert!(compare(&a, &b, "missing", 5.0).is_none());
        assert!(compare(&a, &other, "k", 5.0).is_none());
        assert!(compare(&a, &b, "k", 0.0).is_none());
    }

    // a changed cell is found by key even when the rows moved, and a new key is all changed.
    #[test]
    fn changed_cells_follow_the_key_not_the_position() {
        let before = set(&["k", "n"], &[&["a", "1"], &["b", "2"]]);
        let after = set(&["k", "n"], &[&["b", "2"], &["a", "5"], &["c", "7"]]);

        assert_eq!(
            changed_cells(&before, &after, Some("k")),
            [(1, 1), (2, 0), (2, 1)]
        );
        assert_eq!(
            changed_cells(&before, &after, None),
            [(0, 0), (0, 1), (1, 0), (1, 1), (2, 0), (2, 1)]
        );
    }

    // an unchanged run has nothing marked, and sets of other columns share no cell.
    #[test]
    fn identical_runs_mark_nothing_and_unlike_sets_are_not_compared() {
        let a = set(&["k", "n"], &[&["a", "1"]]);
        let same = set(&["k", "n"], &[&["a", "1"]]);
        let other = set(&["k", "m"], &[&["a", "1"]]);

        assert!(changed_cells(&a, &same, Some("k")).is_empty());
        assert!(changed_cells(&a, &other, Some("k")).is_empty());
        assert!(changed_cells(&a, &same, Some("nope")).is_empty());
    }
}
