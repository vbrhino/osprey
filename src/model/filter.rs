//! Filtering the rows of one result set locally: a row stays when any of its cells contains the text,
//! ignoring case.
//!
//! Like a sort, the answer is a list of row indices; the arena of cell text is never copied.

use crate::model::result::ResultSet;

/// Rows below which one thread scans faster than several can be started.
const PARALLEL_MIN_ROWS: usize = 32_768;
/// Threads a scan spreads over at most.
const MAX_THREADS: usize = 8;

/// The rows of `rs` with a cell that contains `needle`, ignoring case, in the order of `base`
/// (`None` = the order of the set). NULL cells match nothing; an empty `needle` keeps every row.
pub fn filter_rows(rs: &ResultSet, base: Option<&[u32]>, needle: &str) -> Vec<u32> {
    let rows = base.map_or(rs.row_count(), |base| base.len().min(rs.row_count()));
    let matcher = Matcher::new(needle);
    let threads = if rows < PARALLEL_MIN_ROWS {
        1
    } else {
        std::thread::available_parallelism().map_or(1, |count| count.get().min(MAX_THREADS))
    };
    let chunk = rows.div_ceil(threads).max(1);
    let scan = |range: std::ops::Range<usize>| -> Vec<u32> {
        range
            .map(|at| base.map_or(at as u32, |base| base[at]))
            .filter(|&row| (row as usize) < rs.row_count() && matcher.row_matches(rs, row as usize))
            .collect()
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
            .flat_map(|part| part.join().unwrap_or_default())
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

    // a filter that compares case-sensitively hides "Alice" from the user who typed "alice"; accents
    // fold too, so "É" is found by "é".
    #[test]
    fn matching_ignores_case_in_ascii_and_beyond() {
        let rs = set(
            1,
            &[Some("Alice"), Some("bob"), Some("ÉCOLE"), Some("ecole")],
        );
        assert_eq!(filter_rows(&rs, None, "ALICE"), vec![0]);
        assert_eq!(filter_rows(&rs, None, "école"), vec![2]);
        assert_eq!(filter_rows(&rs, None, "ECOLE"), vec![3]);
    }

    // a row matches on any of its columns, and a NULL cell is not the text "null".
    #[test]
    fn any_cell_matches_and_null_matches_nothing() {
        let rs = set(
            2,
            &[Some("a"), Some("needle"), None, Some("x"), Some("n"), None],
        );
        assert_eq!(filter_rows(&rs, None, "need"), vec![0]);
        assert_eq!(filter_rows(&rs, None, "null"), Vec::<u32>::new());
    }

    // the filter of a sorted set keeps the sort: rows come out in the order of the base, not by index.
    #[test]
    fn the_base_order_is_kept() {
        let rs = set(1, &[Some("b1"), Some("a"), Some("b2"), Some("b3")]);
        assert_eq!(filter_rows(&rs, Some(&[3, 2, 1, 0]), "b"), vec![3, 2, 0]);
    }

    // an emptied filter box shows every row again, in the base order.
    #[test]
    fn an_empty_needle_keeps_every_row() {
        let rs = set(1, &[Some("a"), None, Some("c")]);
        assert_eq!(filter_rows(&rs, Some(&[2, 0, 1]), ""), vec![2, 0, 1]);
    }

    // a scan split over threads must still return the rows in order, with none lost at a chunk edge.
    #[test]
    fn a_big_set_filters_like_a_small_one() {
        let cells: Vec<String> = (0..PARALLEL_MIN_ROWS * 3 + 5)
            .map(|n| n.to_string())
            .collect();
        let cells: Vec<Option<&str>> = cells.iter().map(|text| Some(text.as_str())).collect();
        let rs = set(1, &cells);
        let expected: Vec<u32> = (0..cells.len() as u32)
            .filter(|n| n.to_string().contains("77"))
            .collect();
        assert_eq!(filter_rows(&rs, None, "77"), expected);
    }
}
