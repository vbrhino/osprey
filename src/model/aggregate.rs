//! Count, distinct, sum, average, minimum and maximum of a block of cells in a result set.

use std::collections::HashSet;
use std::ops::Range;

use crate::model::result::ResultSet;

/// What a block of cells adds up to: NULL cells are left out of everything but `nulls`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Aggregate {
    /// Cells that hold a value.
    pub count: usize,
    /// NULL cells.
    pub nulls: usize,
    /// Different values among the non-NULL cells, compared as text.
    pub distinct: usize,
    /// Sum, average, minimum and maximum; `None` unless every value is a number.
    pub numbers: Option<Numbers>,
}

/// The arithmetic over a block whose values are all numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Numbers {
    /// Sum of the values.
    pub sum: f64,
    /// Sum divided by the count.
    pub avg: f64,
    /// Smallest value.
    pub min: f64,
    /// Largest value.
    pub max: f64,
}

/// A cell's text as a number; `NaN` and infinities are not numbers a column holds.
fn number(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|n| n.is_finite())
}

/// The aggregate of the cells of `rs` in display rows `rows` and columns `cols`; `order` maps a
/// display row to its row of the set as in [`crate::model::export::export`]. Rows and columns past
/// the set are skipped.
pub fn aggregate(
    rs: &ResultSet,
    order: Option<&[u32]>,
    rows: Range<usize>,
    cols: Range<usize>,
) -> Aggregate {
    let mut out = Aggregate::default();
    let mut seen: HashSet<&str> = HashSet::new();
    let (mut sum, mut min, mut max) = (0.0_f64, f64::INFINITY, f64::NEG_INFINITY);
    let mut numeric = true;
    for display in rows {
        let source = match order {
            Some(order) => match order.get(display) {
                Some(&source) => source as usize,
                None => break,
            },
            None => display,
        };
        if source >= rs.row_count() {
            break;
        }
        for col in cols.clone().take_while(|col| *col < rs.columns().len()) {
            let Some(text) = rs.cell(source, col) else {
                out.nulls += 1;
                continue;
            };
            out.count += 1;
            seen.insert(text);
            match number(text) {
                Some(n) if numeric => {
                    sum += n;
                    min = min.min(n);
                    max = max.max(n);
                }
                _ => numeric = false,
            }
        }
    }
    out.distinct = seen.len();
    if numeric && out.count > 0 {
        out.numbers = Some(Numbers {
            sum,
            avg: sum / out.count as f64,
            min,
            max,
        });
    }
    out
}

/// The status line's text for `aggregate`: the count always, and the arithmetic when it exists.
pub fn describe(aggregate: &Aggregate) -> String {
    let mut out = format!(
        "count {} · distinct {}",
        aggregate.count, aggregate.distinct
    );
    if let Some(n) = aggregate.numbers {
        out.push_str(&format!(
            " · sum {} · avg {} · min {} · max {}",
            n.sum, n.avg, n.min, n.max
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::result::ColumnMeta;

    fn table(cells: &[Option<&str>]) -> ResultSet {
        let mut rs = ResultSet::new(vec![ColumnMeta {
            name: "v".to_owned(),
            type_name: "nvarchar".to_owned(),
        }]);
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

    // numbers give sum and avg, and a NULL neither counts nor drags the average down.
    #[test]
    fn numeric_cells_give_sum_and_average_without_nulls() {
        let rs = table(&[Some("1"), None, Some("2.5"), Some("1")]);
        let got = aggregate(&rs, None, 0..4, 0..1);
        assert_eq!((got.count, got.nulls, got.distinct), (3, 1, 2));
        let n = got.numbers.unwrap();
        assert_eq!((n.sum, n.avg, n.min, n.max), (4.5, 1.5, 1.0, 2.5));
    }

    // one text cell among numbers must not produce a sum of the numbers that happen to parse.
    #[test]
    fn mixed_cells_give_count_only() {
        let rs = table(&[Some("1"), Some("abc"), Some("3")]);
        let got = aggregate(&rs, None, 0..3, 0..1);
        assert_eq!(got.count, 3);
        assert_eq!(got.numbers, None);
        assert!(!describe(&got).contains("sum"));
    }

    // "NaN" and "inf" parse as floats but are text in a column; a sum over them is meaningless.
    #[test]
    fn nan_and_infinity_are_text() {
        let rs = table(&[Some("1"), Some("NaN"), Some("inf")]);
        assert_eq!(aggregate(&rs, None, 0..3, 0..1).numbers, None);
    }

    // an all-NULL block has no average: dividing by a zero count gives NaN.
    #[test]
    fn only_nulls_give_no_numbers() {
        let rs = table(&[None, None]);
        let got = aggregate(&rs, None, 0..2, 0..1);
        assert_eq!((got.count, got.nulls, got.numbers), (0, 2, None));
    }

    // a sorted grid selects display rows: reading source rows would sum the wrong cells.
    #[test]
    fn display_rows_follow_the_order() {
        let rs = table(&[Some("1"), Some("10"), Some("100")]);
        let got = aggregate(&rs, Some(&[2, 1, 0]), 0..2, 0..1);
        assert_eq!(got.numbers.unwrap().sum, 110.0);
    }

    // a range reaching past the set (rows still streaming, a smaller result) must not panic.
    #[test]
    fn range_past_the_set_is_clipped() {
        let rs = table(&[Some("1"), Some("2")]);
        let got = aggregate(&rs, None, 0..50, 0..9);
        assert_eq!(got.count, 2);
    }
}
