//! Commands sent to the DB thread and events sent back to the UI.

use std::time::{Duration, Instant};

use crate::conn::config::ConnConfig;
use crate::model::result::{ColumnMeta, ResultSet};

/// A request for the DB thread.
pub enum Command {
    /// Open a connection with these settings.
    Connect(ConnConfig),
    /// Run `sql` as one query, reporting its events under `query_id`.
    Execute {
        /// Identifies this query so the UI can ignore events of older ones.
        query_id: u64,
        /// The script to run, already split into batches.
        sql: String,
    },
    /// Close the current connection.
    Disconnect,
    /// End the DB thread.
    Shutdown,
}

/// Something that happened on the DB thread.
#[derive(Debug)]
pub enum Event {
    /// Connected to a server.
    Connected {
        /// Server version line.
        server: String,
    },
    /// Connecting failed.
    ConnectFailed {
        /// Message to show the user.
        message: String,
    },
    /// The connection was closed.
    Disconnected,
    /// A result set is starting; its columns are known before its first row.
    ResultStarted {
        /// Query this set belongs to.
        query_id: u64,
        /// Index of this set within the query, counting from 0.
        set_index: usize,
        /// Columns of the set.
        columns: Vec<ColumnMeta>,
    },
    /// A chunk of rows of one result set.
    Rows {
        /// Query these rows belong to.
        query_id: u64,
        /// Index of the result set they belong to.
        set_index: usize,
        /// The chunk.
        rows: ResultSet,
    },
    /// Every batch of the query ran.
    QueryDone {
        /// Query that finished.
        query_id: u64,
        /// Time it took.
        elapsed: Duration,
        /// Rows of all its result sets.
        total_rows: u64,
    },
    /// The query failed.
    QueryFailed {
        /// Query that failed.
        query_id: u64,
        /// Message to show the user.
        message: String,
    },
}

/// Collects rows into chunks; a chunk is ready at `max_rows` rows or `max_age` after its first row.
pub struct Batcher {
    columns: Vec<ColumnMeta>,
    current: ResultSet,
    max_rows: usize,
    max_age: Duration,
    first_row_at: Option<Instant>,
}

impl Batcher {
    /// Batcher over result sets with `columns`, shipping at most `max_rows` rows per chunk and
    /// an incomplete chunk once `max_age` has passed since its first row.
    pub fn new(columns: Vec<ColumnMeta>, max_rows: usize, max_age: Duration) -> Self {
        Self {
            current: ResultSet::new(columns.clone()),
            columns,
            max_rows,
            max_age,
            first_row_at: None,
        }
    }

    /// The chunk being filled; push its cells here, then call [`Batcher::row_done`].
    pub fn current(&mut self) -> &mut ResultSet {
        &mut self.current
    }

    /// Marks one row complete; returns the chunk once it is full or old enough, and starts a new one.
    pub fn row_done(&mut self, now: Instant) -> Option<ResultSet> {
        if self.first_row_at.is_none() {
            self.first_row_at = Some(now);
        }
        let old_enough = self
            .first_row_at
            .is_some_and(|first| now.saturating_duration_since(first) >= self.max_age);
        if self.current.row_count() < self.max_rows && !old_enough {
            return None;
        }
        self.first_row_at = None;
        Some(std::mem::replace(
            &mut self.current,
            ResultSet::new(self.columns.clone()),
        ))
    }

    /// Returns the rows of the current chunk, or `None` when it holds no complete row.
    pub fn flush(&mut self) -> Option<ResultSet> {
        if self.current.row_count() == 0 {
            return None;
        }
        self.first_row_at = None;
        Some(std::mem::replace(
            &mut self.current,
            ResultSet::new(self.columns.clone()),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn columns() -> Vec<ColumnMeta> {
        ["id", "naam"]
            .iter()
            .map(|name| ColumnMeta {
                name: (*name).to_owned(),
                type_name: "nvarchar".to_owned(),
            })
            .collect()
    }

    fn push_rows(batch: &mut Batcher, rows: usize, value: &str) {
        for _ in 0..rows {
            for _ in 0..batch.current().columns().len() {
                batch
                    .current()
                    .push_cell(|text| {
                        text.push_str(value);
                        true
                    })
                    .unwrap();
            }
        }
    }

    // a chunk must close after exactly max_rows rows, and the next chunk must start without them.
    #[test]
    fn row_done_ships_exactly_max_rows_and_starts_the_next_chunk_empty() {
        let mut batch = Batcher::new(columns(), 3, Duration::from_secs(60));
        let t0 = Instant::now();
        for row in 0..2 {
            push_rows(&mut batch, 1, "x");
            assert_eq!(batch.row_done(t0).map(|chunk| chunk.row_count()), None);
            assert_eq!(batch.current().row_count(), row + 1);
        }
        push_rows(&mut batch, 1, "x");
        let chunk = batch.row_done(t0).unwrap();
        assert_eq!(chunk.row_count(), 3);
        assert_eq!(chunk.cell(2, 0), Some("x"));
        assert_eq!(batch.current().row_count(), 0);
        push_rows(&mut batch, 1, "y");
        assert_eq!(batch.row_done(t0).map(|chunk| chunk.row_count()), None);
        assert_eq!(batch.current().cell(0, 0), Some("y"));
    }

    // an incomplete chunk must still ship once max_age passed since its first row, not before.
    #[test]
    fn row_done_ships_one_row_once_max_age_passed() {
        let mut batch = Batcher::new(columns(), 100, Duration::from_millis(50));
        let t0 = Instant::now();
        push_rows(&mut batch, 1, "x");
        assert_eq!(batch.row_done(t0).map(|chunk| chunk.row_count()), None);
        assert_eq!(
            batch
                .row_done(t0 + Duration::from_millis(49))
                .map(|c| c.row_count()),
            None
        );
        let chunk = batch.row_done(t0 + Duration::from_millis(50)).unwrap();
        assert_eq!(chunk.row_count(), 1);
        assert_eq!(chunk.cell(0, 1), Some("x"));
    }

    // max_age must be measured from the first row of the current chunk: a clock kept from the
    // previous flush would ship the very first row of every later chunk immediately.
    #[test]
    fn age_clock_starts_at_the_first_row_of_each_chunk() {
        let mut batch = Batcher::new(columns(), 100, Duration::from_millis(50));
        let t0 = Instant::now();
        push_rows(&mut batch, 1, "a");
        assert_eq!(batch.row_done(t0).map(|chunk| chunk.row_count()), None);
        assert_eq!(
            batch
                .row_done(t0 + Duration::from_millis(60))
                .unwrap()
                .row_count(),
            1
        );

        push_rows(&mut batch, 1, "b");
        assert_eq!(
            batch
                .row_done(t0 + Duration::from_millis(60))
                .map(|chunk| chunk.row_count()),
            None
        );
        assert_eq!(
            batch
                .row_done(t0 + Duration::from_millis(100))
                .map(|chunk| chunk.row_count()),
            None,
            "40 ms after row b, not 100 ms after row a"
        );
        assert_eq!(
            batch
                .row_done(t0 + Duration::from_millis(110))
                .unwrap()
                .row_count(),
            1
        );
    }

    // the tail of a query must not be lost, and an empty chunk must not be sent as an empty event.
    #[test]
    fn flush_returns_the_remainder_and_none_when_nothing_is_collected() {
        let mut batch = Batcher::new(columns(), 100, Duration::from_secs(60));
        assert!(batch.flush().is_none());
        push_rows(&mut batch, 2, "x");
        let chunk = batch.flush().unwrap();
        assert_eq!(chunk.row_count(), 2);
        assert_eq!(chunk.cell(1, 0), Some("x"));
        assert!(batch.flush().is_none());
        assert_eq!(batch.current().row_count(), 0);
    }

    // every chunk is a fresh result set: without the batcher's columns row_count stays 0 forever.
    #[test]
    fn every_chunk_carries_the_batcher_columns() {
        let mut batch = Batcher::new(columns(), 1, Duration::from_secs(60));
        let t0 = Instant::now();
        for value in ["a", "b"] {
            push_rows(&mut batch, 1, value);
            let chunk = batch.row_done(t0).unwrap();
            assert_eq!(chunk.row_count(), 1);
            assert_eq!(chunk.columns(), columns());
        }
        assert_eq!(batch.current().columns(), columns());
    }
}
