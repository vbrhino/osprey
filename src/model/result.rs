//! A result set: column metadata plus one arena holding every cell's text.

/// A column of a result set, as the server describes it.
#[derive(Clone, Debug, PartialEq)]
pub struct ColumnMeta {
    /// Column name.
    pub name: String,
    /// Server type name, e.g. `nvarchar`.
    pub type_name: String,
}

/// Cell text no longer fits the `u32` byte offsets that index the arena.
#[derive(Debug, thiserror::Error, PartialEq)]
#[error("result set exceeds 4 GiB of cell text")]
pub struct CapacityError;

/// One result set: every cell's text in a single arena, the byte end of each cell, and a NULL bit per cell.
#[derive(Clone, Debug, Default)]
pub struct ResultSet {
    columns: Vec<ColumnMeta>,
    text: String,
    ends: Vec<u32>,
    nulls: Vec<u64>,
}

impl ResultSet {
    /// Result set with these columns and no cells yet.
    pub fn new(columns: Vec<ColumnMeta>) -> Self {
        Self {
            columns,
            ..Self::default()
        }
    }

    /// The columns of this result set.
    pub fn columns(&self) -> &[ColumnMeta] {
        &self.columns
    }

    /// Number of complete rows; cells of a trailing partial row do not count.
    pub fn row_count(&self) -> usize {
        if self.columns.is_empty() {
            0
        } else {
            self.ends.len() / self.columns.len()
        }
    }

    /// Appends one cell: `write` appends its text to the arena and returns true, or returns false for NULL.
    pub fn push_cell(
        &mut self,
        write: impl FnOnce(&mut String) -> bool,
    ) -> Result<(), CapacityError> {
        let start = self.text.len();
        let null = !write(&mut self.text);
        if null {
            self.text.truncate(start);
        }
        let Ok(end) = u32::try_from(self.text.len()) else {
            self.text.truncate(start);
            return Err(CapacityError);
        };
        let index = self.ends.len();
        if null {
            self.set_null(index);
        }
        self.ends.push(end);
        Ok(())
    }

    /// Text of the cell at `row`, `col`, or `None` when it is NULL; panics when out of range.
    pub fn cell(&self, row: usize, col: usize) -> Option<&str> {
        assert!(
            col < self.columns.len(),
            "column {col} of a result set with {} columns being read at row {row}",
            self.columns.len()
        );
        let index = row * self.columns.len() + col;
        let end = self.ends[index] as usize;
        let start = if index == 0 {
            0
        } else {
            self.ends[index - 1] as usize
        };
        (!null_bit(&self.nulls, index)).then(|| &self.text[start..end])
    }

    /// Moves every cell of `other` (same column count) to the end of `self`.
    pub fn append(&mut self, other: ResultSet) -> Result<(), CapacityError> {
        debug_assert_eq!(
            self.columns.len(),
            other.columns.len(),
            "appending a result set with another column count shifts every later cell into the wrong row"
        );
        let ResultSet {
            text, ends, nulls, ..
        } = other;
        let base = self.text.len();
        if u32::try_from(base + text.len()).is_err() {
            return Err(CapacityError);
        }
        // the total fits u32, so the length it is measured from does too.
        let shift = base as u32;
        let first = self.ends.len();
        self.text.push_str(&text);
        self.ends.extend(ends.iter().map(|end| end + shift));
        for index in 0..ends.len() {
            if null_bit(&nulls, index) {
                self.set_null(first + index);
            }
        }
        Ok(())
    }

    /// Bytes of cell text in the arena.
    pub fn text_bytes(&self) -> usize {
        self.text.len()
    }

    /// Grows the bitset to cover `index` and sets its bit; only NULL cells grow it.
    fn set_null(&mut self, index: usize) {
        let word = index / 64;
        if word >= self.nulls.len() {
            self.nulls.resize(word + 1, 0);
        }
        self.nulls[word] |= 1 << (index % 64);
    }
}

/// Bit `index` of the NULL bitset; cells past the last stored word are never NULL.
fn null_bit(nulls: &[u64], index: usize) -> bool {
    nulls
        .get(index / 64)
        .is_some_and(|word| (word >> (index % 64)) & 1 == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn columns(count: usize) -> Vec<ColumnMeta> {
        (0..count)
            .map(|i| ColumnMeta {
                name: format!("c{i}"),
                type_name: "int".to_owned(),
            })
            .collect()
    }

    fn push(rs: &mut ResultSet, value: Option<&str>) {
        rs.push_cell(|text| match value {
            Some(value) => {
                text.push_str(value);
                true
            }
            None => false,
        })
        .unwrap();
    }

    // cells are stored row-major with byte ends: a column-major index or a char-based offset breaks read-back.
    #[test]
    fn cells_read_back_in_row_major_order() {
        let mut rs = ResultSet::new(columns(2));
        for (id, naam) in [("1", "Rhino"), ("2", "日本語"), ("3", "héllo ✓")] {
            push(&mut rs, Some(id));
            push(&mut rs, Some(naam));
        }
        assert_eq!(rs.columns(), columns(2));
        assert_eq!(rs.row_count(), 3);
        assert_eq!(rs.cell(0, 0), Some("1"));
        assert_eq!(rs.cell(0, 1), Some("Rhino"));
        assert_eq!(rs.cell(1, 0), Some("2"));
        assert_eq!(rs.cell(1, 1), Some("日本語"));
        assert_eq!(rs.cell(2, 0), Some("3"));
        assert_eq!(rs.cell(2, 1), Some("héllo ✓"));
        assert_eq!(rs.text_bytes(), "1Rhino2日本語3héllo ✓".len());
    }

    // a NULL and an empty string are both zero-length cells: only the null bit tells them apart,
    // and a write that ends in false must leave no text behind.
    #[test]
    fn null_reads_none_and_empty_string_reads_some_empty() {
        let mut rs = ResultSet::new(columns(2));
        rs.push_cell(|_| false).unwrap();
        rs.push_cell(|_| true).unwrap();
        rs.push_cell(|text| {
            text.push_str("written then rejected");
            false
        })
        .unwrap();
        rs.push_cell(|text| {
            text.push('x');
            true
        })
        .unwrap();
        assert_eq!(rs.cell(0, 0), None);
        assert_eq!(rs.cell(0, 1), Some(""));
        assert_eq!(rs.cell(1, 0), None);
        assert_eq!(rs.cell(1, 1), Some("x"));
        assert_eq!(rs.text_bytes(), 1);
    }

    // row_count floors a trailing partial row, and must not divide by zero when there are no columns.
    #[test]
    fn row_count_counts_complete_rows_only() {
        let mut rs = ResultSet::new(columns(2));
        for _ in 0..5 {
            push(&mut rs, Some("7"));
        }
        assert_eq!(rs.row_count(), 2);
        assert_eq!(ResultSet::default().row_count(), 0);
    }

    // append shifts other's null bits by a cell count that is not a multiple of 64: the carry must reach
    // the next bitset word, and cells past the last stored word must stay readable as non-NULL.
    #[test]
    fn append_keeps_every_cell_and_null_of_both_sides() {
        let mut expected: Vec<Option<String>> = Vec::new();
        let mut fill = |rs: &mut ResultSet, prefix: &str, cells: usize, null: fn(usize) -> bool| {
            for i in 0..cells {
                if null(i) {
                    push(rs, None);
                    expected.push(None);
                } else {
                    let value = format!("{prefix}{i}");
                    push(rs, Some(&value));
                    expected.push(Some(value));
                }
            }
        };
        let mut rs = ResultSet::new(columns(2));
        fill(&mut rs, "a", 70, |i| i % 7 == 0 || i == 69);
        let mut other = ResultSet::new(columns(2));
        fill(&mut other, "b", 130, |i| {
            matches!(i, 0 | 57 | 58 | 60 | 120)
        });
        rs.append(other).unwrap();
        assert_eq!(rs.row_count(), expected.len() / 2);
        for (index, want) in expected.iter().enumerate() {
            assert_eq!(
                rs.cell(index / 2, index % 2),
                want.as_deref(),
                "cell {index}"
            );
        }
        assert_eq!(rs.cell(63, 1), None, "last bit of bitset word 1");
        assert_eq!(
            rs.cell(64, 0),
            None,
            "first bit of word 2: carried from other's last word"
        );
        assert_eq!(rs.cell(95, 0), None, "last NULL of other");
        assert_eq!(rs.cell(99, 1), Some("b129"), "past the last stored word");
    }

    // a column index past the last column must fail, not silently read the next row's first cell.
    #[test]
    #[should_panic]
    fn cell_with_a_column_out_of_range_panics() {
        let mut rs = ResultSet::new(columns(2));
        for value in ["a", "b", "c", "d"] {
            push(&mut rs, Some(value));
        }
        rs.cell(0, 2);
    }

    // appending an empty result set must not re-base offsets, clear the arena or touch the bitset.
    #[test]
    fn append_of_empty_result_set_changes_nothing() {
        let mut rs = ResultSet::new(columns(2));
        push(&mut rs, Some("a"));
        push(&mut rs, None);
        push(&mut rs, Some("bb"));
        let before = rs.clone();
        rs.append(ResultSet::new(columns(2))).unwrap();
        assert_eq!(rs.text, before.text);
        assert_eq!(rs.ends, before.ends);
        assert_eq!(rs.nulls, before.nulls);
        assert_eq!(rs.cell(0, 0), Some("a"));
        assert_eq!(rs.cell(0, 1), None);
        assert_eq!(rs.cell(1, 0), Some("bb"));
    }

    // offsets are u32: past 4 GiB of text push_cell and append must report CapacityError, not wrap.
    // Fills a 4 GiB arena, which the card keeps out of the unit suite: run with `cargo test -- --ignored`.
    #[test]
    #[ignore = "fills a 4 GiB arena"]
    fn capacity_error_instead_of_wrapping_offsets() {
        let limit = u32::MAX as usize;
        let chunk = "x".repeat(1 << 26);
        let mut rs = ResultSet::new(columns(1));
        rs.push_cell(|text| {
            text.reserve(limit);
            while text.len() < limit {
                let rest = limit - text.len();
                text.push_str(&chunk[..chunk.len().min(rest)]);
            }
            true
        })
        .unwrap();
        assert_eq!(rs.text_bytes(), limit);
        assert_eq!(rs.row_count(), 1);

        assert_eq!(
            rs.push_cell(|text| {
                text.push('y');
                true
            }),
            Err(CapacityError)
        );
        assert_eq!(rs.text_bytes(), limit);
        assert_eq!(rs.row_count(), 1);

        let mut other = ResultSet::new(columns(1));
        push(&mut other, Some("y"));
        assert_eq!(rs.append(other), Err(CapacityError));
        assert_eq!(rs.text_bytes(), limit);
        assert_eq!(rs.row_count(), 1);
    }
}
