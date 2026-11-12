//! Filters: the condition on one column (`Filter`, `FilterOp`) that SQL and Elasticsearch queries are
//! built from, and filtering the rows of one result set locally: a row stays when any of its cells
//! contains the text, ignoring case.
//!
//! Like a sort, the answer is a list of row indices; the arena of cell text is never copied.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::model::result::ResultSet;
use crate::model::sort::{ValueKind, value_kind};

/// Rows below which one thread scans faster than several can be started.
const PARALLEL_MIN_ROWS: usize = 32_768;
/// Threads a scan spreads over at most.
const MAX_THREADS: usize = 8;

/// Rows a scan thread looks at between two looks at the cancel flag.
const CANCEL_STRIDE: usize = 4_096;

/// The rows of `rs` with a cell that contains `needle`, ignoring case, in the order of `base`
/// (`None` = the order of the set). NULL cells match nothing; an empty `needle` keeps every row.
/// Once `cancel` is set the scan stops early and what it returns is incomplete.
pub fn filter_rows(
    rs: &ResultSet,
    base: Option<&[u32]>,
    needle: &str,
    cancel: &AtomicBool,
) -> Vec<u32> {
    let rows = base.map_or(rs.row_count(), |base| base.len().min(rs.row_count()));
    let matcher = Matcher::new(needle);
    let threads = if rows < PARALLEL_MIN_ROWS {
        1
    } else {
        std::thread::available_parallelism().map_or(1, |count| count.get().min(MAX_THREADS))
    };
    let chunk = rows.div_ceil(threads).max(1);
    let scan = |range: std::ops::Range<usize>| -> Vec<u32> {
        let mut kept = Vec::new();
        for start in range.clone().step_by(CANCEL_STRIDE) {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            kept.extend(
                (start..(start + CANCEL_STRIDE).min(range.end))
                    .map(|at| base.map_or(at as u32, |base| base[at]))
                    .filter(|&row| {
                        (row as usize) < rs.row_count() && matcher.row_matches(rs, row as usize)
                    }),
            );
        }
        kept
    };
    if threads == 1 {
        return scan(0..rows);
    }
    std::thread::scope(|scope| {
        let parts: Vec<_> = (0..rows)
            .step_by(chunk)
            .map(|start| {
                let scan = &scan;
                scope.spawn(move || scan(start..(start + chunk).min(rows)))
            })
            .collect();
        parts
            .into_iter()
            .flat_map(|part| {
                part.join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    })
}

/// A needle lowercased once, with the way each cell is compared against it.
struct Matcher {
    needle: String,
    ascii: bool,
}

impl Matcher {
    fn new(needle: &str) -> Self {
        let needle = needle.to_lowercase();
        let ascii = needle.is_ascii();
        Self { needle, ascii }
    }

    /// Whether any cell of `row` contains the needle.
    fn row_matches(&self, rs: &ResultSet, row: usize) -> bool {
        self.needle.is_empty()
            || (0..rs.columns().len())
                .any(|col| rs.cell(row, col).is_some_and(|text| self.matches(text)))
    }

    /// Whether `text` contains the needle once both are lowercased; an ASCII cell against an ASCII
    /// needle is compared byte by byte without allocating.
    fn matches(&self, text: &str) -> bool {
        match (text.is_ascii(), self.ascii) {
            (true, true) => text
                .as_bytes()
                .windows(self.needle.len())
                .any(|window| window.eq_ignore_ascii_case(self.needle.as_bytes())),
            (true, false) => false,
            (false, _) => text.to_lowercase().contains(&self.needle),
        }
    }
}

/// How a filter compares its column to its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterOp {
    /// `LIKE '%value%'`.
    Like,
    /// `= value`.
    Equals,
    /// `<> value`.
    NotEquals,
    /// `>= value`.
    AtLeast,
    /// `<= value`.
    AtMost,
    /// `IS NULL`, whatever value the filter happens to hold.
    IsNull,
    /// `IS NOT NULL`, whatever value the filter happens to hold.
    IsNotNull,
}

/// One condition on a column of a table: which column, what kind of value it holds, how and against what.
#[derive(Clone, Debug, PartialEq)]
pub struct Filter {
    /// The column name, unquoted; `predicate` brackets it.
    pub column: String,
    /// The kind of values the column holds, which decides how the value is written into SQL.
    pub kind: ValueKind,
    /// How the column is compared to the value.
    pub op: FilterOp,
    /// The value as typed; empty means the filter is not in the query.
    pub value: String,
}

impl Filter {
    /// A filter on a column of this server type, with that type's default operator and an empty value.
    pub fn new(column: &str, type_name: &str) -> Self {
        let kind = value_kind(type_name);
        let (op, value) = match kind {
            ValueKind::Text => (FilterOp::Like, String::new()),
            ValueKind::Date => (FilterOp::AtLeast, String::new()),
            ValueKind::Bit => (FilterOp::Equals, "1".to_owned()),
            ValueKind::Number | ValueKind::Other => (FilterOp::Equals, String::new()),
        };
        Self {
            column: column.to_owned(),
            kind,
            op,
            value,
        }
    }

    /// A filter for a cell: its value, or the null test when the cell is NULL; `exclude` inverts it.
    pub fn on_value(column: &str, type_name: &str, value: Option<&str>, exclude: bool) -> Self {
        let mut filter = Self::new(column, type_name);
        match value {
            None => {
                filter.op = if exclude {
                    FilterOp::IsNotNull
                } else {
                    FilterOp::IsNull
                }
            }
            Some(value) => {
                filter.op = if exclude {
                    FilterOp::NotEquals
                } else {
                    FilterOp::Equals
                };
                filter.value = value.to_owned();
            }
        }
        filter
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::result::ColumnMeta;

    /// Result set of `columns` text columns holding `cells` row-major; `None` is NULL.
    fn set(columns: usize, cells: &[Option<&str>]) -> ResultSet {
        let mut rs = ResultSet::new(
            (0..columns)
                .map(|col| ColumnMeta {
                    name: format!("c{col}"),
                    type_name: "nvarchar".to_owned(),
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

    /// `filter_rows` that is never cancelled.
    fn filter(rs: &ResultSet, base: Option<&[u32]>, needle: &str) -> Vec<u32> {
        filter_rows(rs, base, needle, &AtomicBool::new(false))
    }

    // a filter that compares case-sensitively hides "Alice" from the user who typed "alice"; letters
    // beyond ASCII fold too, so "É" is found by "é", but an accent is not dropped: "école" is not "ecole".
    #[test]
    fn matching_ignores_case_in_ascii_and_beyond() {
        let rs = set(
            1,
            &[Some("Alice"), Some("bob"), Some("ÉCOLE"), Some("ecole")],
        );
        assert_eq!(filter(&rs, None, "ALICE"), vec![0]);
        assert_eq!(filter(&rs, None, "école"), vec![2]);
        assert_eq!(filter(&rs, None, "ECOLE"), vec![3]);
    }

    // a non-ASCII cell must be lowercased before an ASCII needle is looked for in it, and an ASCII
    // cell can never hold a non-ASCII needle: merging the two arms of the compare breaks one of them.
    #[test]
    fn ascii_and_non_ascii_cells_and_needles_mix() {
        let rs = set(1, &[Some("Éa"), Some("ea"), Some("ÉA")]);
        assert_eq!(filter(&rs, None, "A"), vec![0, 1, 2]);
        assert_eq!(filter(&rs, None, "éa"), vec![0, 2]);
    }

    // a row matches on any of its columns, and a NULL cell is not the text "null".
    #[test]
    fn any_cell_matches_and_null_matches_nothing() {
        let rs = set(
            2,
            &[Some("a"), Some("needle"), None, Some("x"), Some("n"), None],
        );
        assert_eq!(filter(&rs, None, "need"), vec![0]);
        assert_eq!(filter(&rs, None, "null"), Vec::<u32>::new());
    }

    // the filter of a sorted set keeps the sort: rows come out in the order of the base, not by index.
    #[test]
    fn the_base_order_is_kept() {
        let rs = set(1, &[Some("b1"), Some("a"), Some("b2"), Some("b3")]);
        assert_eq!(filter(&rs, Some(&[3, 2, 1, 0]), "b"), vec![3, 2, 0]);
    }

    // an order that reaches past the rows of the set (rows still arriving when it was made) must not
    // read a row that is not there.
    #[test]
    fn a_base_beyond_the_set_is_clamped() {
        let rs = set(1, &[Some("a"), Some("a")]);
        assert_eq!(filter(&rs, Some(&[1, 0, 7]), "a"), vec![1, 0]);
        assert_eq!(filter(&rs, Some(&[1]), "a"), vec![1]);
    }

    // an emptied filter box shows every row again, in the base order.
    #[test]
    fn an_empty_needle_keeps_every_row() {
        let rs = set(1, &[Some("a"), None, Some("c")]);
        assert_eq!(filter(&rs, Some(&[2, 0, 1]), ""), vec![2, 0, 1]);
    }

    // a scan split over threads must still return the rows in order, with none lost at a chunk edge, in
    // a reversed base and through the lowercase path of non-ASCII cells.
    #[test]
    fn a_big_set_filters_like_a_small_one() {
        let count = PARALLEL_MIN_ROWS * 3 + 5;
        let cells: Vec<String> = (0..count).map(|n| format!("É{n}")).collect();
        let cells: Vec<Option<&str>> = cells.iter().map(|text| Some(text.as_str())).collect();
        let rs = set(1, &cells);
        let base: Vec<u32> = (0..count as u32).rev().collect();
        let expected: Vec<u32> = base
            .iter()
            .copied()
            .filter(|n| n.to_string().contains("77"))
            .collect();
        assert_eq!(filter(&rs, Some(&base), "77"), expected);
        let after_accent: Vec<u32> = base
            .iter()
            .copied()
            .filter(|n| n.to_string().starts_with("77"))
            .collect();
        assert_eq!(filter(&rs, Some(&base), "é77"), after_accent);
    }

    // a scan that was cancelled must stop: a superseded filter that runs on keeps the CPU busy.
    #[test]
    fn a_cancelled_scan_stops_early() {
        let cells = vec![Some("a"); PARALLEL_MIN_ROWS * 2];
        let rs = set(1, &cells);
        let kept = filter_rows(&rs, None, "a", &AtomicBool::new(true));
        assert!(kept.is_empty());
    }
}
