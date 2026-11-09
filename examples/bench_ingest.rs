//! Benchmark of the ingest hot path: `write_cell` → `Batcher` → `ResultSet::append`.

use std::borrow::Cow;
use std::error::Error;
use std::time::{Duration, Instant};

use mssql_ui::db::protocol::Batcher;
use mssql_ui::model::cell::write_cell;
use mssql_ui::model::result::{CapacityError, ColumnMeta, ResultSet};
use tiberius::ColumnData;

/// Rows the benchmark ingests.
const ROWS: usize = 1_000_000;
/// Columns per row: five `int` and five short `nvarchar` cells.
const COLUMNS: usize = 10;
/// Rows after which a chunk ships.
const MAX_ROWS: usize = 2_000;
/// Age of a chunk's first row after which an incomplete chunk ships.
const MAX_AGE: Duration = Duration::from_millis(50);
/// Words the string columns reuse, so the loop allocates nothing per cell.
const WORDS: [&str; 5] = ["alpha", "bravo", "charlie", "delta", "echo"];
/// Name and server type of each column, in the order of [`row`].
const SCHEMA: [(&str, &str); COLUMNS] = [
    ("id", "int"),
    ("aantal", "int"),
    ("prijs", "int"),
    ("code", "int"),
    ("positie", "int"),
    ("naam", "nvarchar"),
    ("stad", "nvarchar"),
    ("gemeente", "nvarchar"),
    ("land", "nvarchar"),
    ("status", "nvarchar"),
];

/// Ingests [`ROWS`] rows through the hot path and prints what it cost.
fn main() -> Result<(), Box<dyn Error>> {
    let (set, elapsed) = ingest(ROWS)?;
    assert_eq!(set.row_count(), ROWS);

    println!(
        "ingest {ROWS} rows x {COLUMNS} cols: {:.0} ms, {:.1} MB text, {:.0} rows/s",
        elapsed.as_secs_f64() * 1_000.0,
        set.text_bytes() as f64 / (1024.0 * 1024.0),
        ROWS as f64 / elapsed.as_secs_f64(),
    );
    Ok(())
}

/// Streams `rows` rows the way the worker does: cells into a [`Batcher`], chunks appended to one set.
fn ingest(rows: usize) -> Result<(ResultSet, Duration), CapacityError> {
    let row = row();
    let mut batch = Batcher::new(columns(), MAX_ROWS, MAX_AGE);
    let mut set = ResultSet::new(columns());

    let started = Instant::now();
    for _ in 0..rows {
        for data in &row {
            batch.current().push_cell(|text| write_cell(data, text))?;
        }
        if let Some(chunk) = batch.row_done(Instant::now()) {
            set.append(chunk)?;
        }
    }
    if let Some(chunk) = batch.flush() {
        set.append(chunk)?;
    }
    Ok((set, started.elapsed()))
}

/// The columns of the set, as the server describes them.
fn columns() -> Vec<ColumnMeta> {
    SCHEMA
        .iter()
        .map(|(name, type_name)| ColumnMeta {
            name: (*name).to_owned(),
            type_name: (*type_name).to_owned(),
        })
        .collect()
}

/// The value of each column, built once; every row only references them.
fn row() -> [ColumnData<'static>; COLUMNS] {
    [
        ColumnData::I32(Some(1)),
        ColumnData::I32(Some(2_026)),
        ColumnData::I32(Some(-123_456)),
        ColumnData::I32(Some(i32::MAX)),
        ColumnData::I32(Some(0)),
        ColumnData::String(Some(Cow::Borrowed(WORDS[0]))),
        ColumnData::String(Some(Cow::Borrowed(WORDS[1]))),
        ColumnData::String(Some(Cow::Borrowed(WORDS[2]))),
        ColumnData::String(Some(Cow::Borrowed(WORDS[3]))),
        ColumnData::String(Some(Cow::Borrowed(WORDS[4]))),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    // a row count that is not a multiple of MAX_ROWS only survives the closing flush: without it the
    // last rows of the stream are dropped.
    #[test]
    fn ingest_keeps_the_rows_of_the_last_partial_chunk() {
        let (set, _) = ingest(MAX_ROWS + 5).unwrap();
        assert_eq!(set.row_count(), MAX_ROWS + 5);
        assert_eq!(set.cell(MAX_ROWS + 4, 0), Some("1"));
    }

    // the ten values have to land in the ten columns SCHEMA describes: a row array out of step with
    // SCHEMA labels every column with another column's value.
    #[test]
    fn each_column_holds_its_own_value() {
        let (set, _) = ingest(1).unwrap();
        let cells: Vec<(&str, Option<&str>)> = set
            .columns()
            .iter()
            .enumerate()
            .map(|(col, column)| (column.name.as_str(), set.cell(0, col)))
            .collect();
        assert_eq!(
            cells,
            [
                ("id", Some("1")),
                ("aantal", Some("2026")),
                ("prijs", Some("-123456")),
                ("code", Some("2147483647")),
                ("positie", Some("0")),
                ("naam", Some("alpha")),
                ("stad", Some("bravo")),
                ("gemeente", Some("charlie")),
                ("land", Some("delta")),
                ("status", Some("echo")),
            ]
        );
    }
}
