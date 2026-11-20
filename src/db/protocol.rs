//! Commands sent to the DB thread and events sent back to the UI.

use std::time::{Duration, Instant};

use crate::conn::config::ConnConfig;
use crate::db::catalog::Node;
pub use crate::engine::event::Event;
use crate::model::result::{ColumnMeta, ResultSet};

/// A request for the DB thread. Not `Debug`: a derived `Debug` would print the password of `ConnConfig`.
pub enum Command {
    /// Open a connection with these settings.
    Connect(ConnConfig),
    /// Run `sql` as one query, reporting its events under `query_id`.
    Execute {
        /// Identifies this query so the UI can ignore events of older ones.
        query_id: u64,
        /// The script to run; the DB thread splits it into batches on `GO`.
        sql: String,
        /// Single-use read-only override: this one command skips the gate and the backstop.
        allow_write: bool,
        /// Turn `STATISTICS IO, TIME` on for the script and off again after it.
        statistics: bool,
    },
    /// Ask for the execution plan of `sql`, reported under `query_id`.
    Explain {
        /// Identifies this query so the UI can ignore plans of older ones.
        query_id: u64,
        /// The script to plan; nothing runs for an estimated plan.
        sql: String,
        /// false: the estimated plan, true: the plan of a run that really happens.
        actual: bool,
    },
    /// Ask for the children of one catalog node, answered under `request_id`.
    Explore {
        /// Identifies this request so the UI can match its answer to the node it asked for.
        request_id: u64,
        /// The node to list the children of.
        node: Node,
    },
    /// Run `USE` so the connection queries another database.
    UseDatabase(String),
    /// Ask for the source of one object, answered under `request_id`.
    Definition {
        /// Identifies this request so the UI can match its answer to the object it asked for.
        request_id: u64,
        /// The database the object lives in, named the way the server names it.
        database: String,
        /// The schema of the object.
        schema: String,
        /// The object itself.
        object: String,
    },
    /// Ask for the columns, indexes, keys, triggers and size of one table, answered under
    /// `request_id`.
    TableDetails {
        /// Identifies this request so the UI can match its answer to the tab that asked.
        request_id: u64,
        /// The database the table lives in, named the way the server names it.
        database: String,
        /// The schema of the table.
        schema: String,
        /// The table itself.
        table: String,
    },
    /// Ask how many rows one table holds and which of its columns lead an index, answered under
    /// `request_id`: what the slow query guard asks once per table tab.
    SlowFacts {
        /// Identifies this request so the UI can match its answer to the tab that asked.
        request_id: u64,
        /// The database the table lives in, named the way the server names it.
        database: String,
        /// The schema of the table.
        schema: String,
        /// The table itself.
        table: String,
        /// Rows as the tree already lists them; the worker counts them only when this is None.
        rows: Option<u64>,
    },
    /// Ask for what a script of one object is generated from, answered under `request_id`.
    ScriptSubject {
        /// Identifies this request so the UI can match its answer to the script it asked for.
        request_id: u64,
        /// The database the object lives in, named the way the server names it.
        database: String,
        /// The schema of the object.
        schema: String,
        /// The object itself.
        object: String,
    },
    /// Ask for every place a term occurs in the names, columns and definitions of one database,
    /// answered under `request_id`.
    Search {
        /// Identifies this search so the UI can ignore the answers of a cancelled one.
        request_id: u64,
        /// The database to search, named the way the server names it.
        database: String,
        /// The text to look for, matched anywhere and without regard to case.
        term: String,
    },
    /// Ask for every object and column of a database, for completion and quick search.
    LoadCatalog {
        /// The database to read, named the way the server names it.
        database: String,
    },
    /// Ask for every object of a database with the text schema compare sets side by side, answered
    /// under `request_id`.
    ReadSchema {
        /// Identifies this request so the UI can match its answer to the side that asked.
        request_id: u64,
        /// The database to read, named the way the server names it.
        database: String,
    },
    /// Ask for the health of the server, answered with `Health` or `HealthFailed`.
    Health,
    /// Close the current connection.
    Disconnect,
    /// End the DB thread.
    Shutdown,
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

    /// Marks one row complete; returns the chunk once it holds `max_rows` rows or `max_age` has passed
    /// since its first row, and starts a new one. A chunk smaller than `max_rows` only ages out on a
    /// later call: the DB thread has to reach another row, or end the set with [`Batcher::flush`].
    pub fn row_done(&mut self, now: Instant) -> Option<ResultSet> {
        let first = *self.first_row_at.get_or_insert(now);
        let ready = self.current.row_count() >= self.max_rows
            || now.saturating_duration_since(first) >= self.max_age;
        ready.then(|| self.take_chunk())
    }

    /// Returns the rows of the current chunk, or `None` when it holds no complete row.
    pub fn flush(&mut self) -> Option<ResultSet> {
        (self.current.row_count() > 0).then(|| self.take_chunk())
    }

    /// Hands over the current chunk and starts an empty one with a fresh age clock.
    fn take_chunk(&mut self) -> ResultSet {
        self.first_row_at = None;
        std::mem::replace(&mut self.current, ResultSet::new(self.columns.clone()))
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

    // an incomplete chunk must ship once max_age passed since its first row, and not one ms earlier.
    #[test]
    fn row_done_ships_an_incomplete_chunk_once_max_age_passed() {
        let mut batch = Batcher::new(columns(), 100, Duration::from_millis(50));
        let t0 = Instant::now();
        push_rows(&mut batch, 1, "a");
        assert_eq!(batch.row_done(t0).map(|chunk| chunk.row_count()), None);
        push_rows(&mut batch, 1, "b");
        assert_eq!(
            batch
                .row_done(t0 + Duration::from_millis(49))
                .map(|chunk| chunk.row_count()),
            None,
            "49 ms after row a"
        );
        let chunk = batch.row_done(t0 + Duration::from_millis(50)).unwrap();
        assert_eq!(chunk.row_count(), 2);
        assert_eq!(chunk.cell(0, 0), Some("a"));
        assert_eq!(chunk.cell(1, 0), Some("b"));
    }

    // max_age must be measured from the first row of the current chunk: a clock kept from the
    // previous ship would ship the first row of every later chunk at once.
    #[test]
    fn age_clock_starts_at_the_first_row_of_each_chunk() {
        let mut batch = Batcher::new(columns(), 100, Duration::from_millis(50));
        let t0 = Instant::now();
        push_rows(&mut batch, 1, "a");
        assert_eq!(batch.row_done(t0).map(|chunk| chunk.row_count()), None);
        push_rows(&mut batch, 1, "b");
        assert_eq!(
            batch
                .row_done(t0 + Duration::from_millis(60))
                .unwrap()
                .row_count(),
            2,
            "shipped by age"
        );

        push_rows(&mut batch, 1, "c");
        assert_eq!(
            batch
                .row_done(t0 + Duration::from_millis(80))
                .map(|chunk| chunk.row_count()),
            None,
            "first row of the new chunk, its clock starts here"
        );
        push_rows(&mut batch, 1, "d");
        assert_eq!(
            batch
                .row_done(t0 + Duration::from_millis(120))
                .map(|chunk| chunk.row_count()),
            None,
            "40 ms after row c, not 60 ms after the previous ship"
        );
        push_rows(&mut batch, 1, "e");
        let chunk = batch.row_done(t0 + Duration::from_millis(130)).unwrap();
        assert_eq!(chunk.row_count(), 3);
        assert_eq!(chunk.cell(0, 0), Some("c"));
    }

    // the tail of a query must not be lost, an empty chunk must not be sent, and a flushed chunk
    // must not hand its age clock to the next one.
    #[test]
    fn flush_returns_the_remainder_and_starts_a_fresh_age_clock() {
        let mut batch = Batcher::new(columns(), 100, Duration::from_millis(50));
        let t0 = Instant::now();
        assert!(batch.flush().is_none());

        push_rows(&mut batch, 1, "x");
        assert_eq!(batch.row_done(t0).map(|chunk| chunk.row_count()), None);
        let chunk = batch.flush().unwrap();
        assert_eq!(chunk.row_count(), 1);
        assert_eq!(chunk.cell(0, 0), Some("x"));
        assert!(batch.flush().is_none());
        assert_eq!(batch.current().row_count(), 0);

        push_rows(&mut batch, 1, "y");
        assert_eq!(
            batch
                .row_done(t0 + Duration::from_millis(60))
                .map(|chunk| chunk.row_count()),
            None,
            "60 ms after the flush, 0 ms after row y"
        );
        let chunk = batch.flush().unwrap();
        assert_eq!(chunk.row_count(), 1);
        assert_eq!(chunk.cell(0, 0), Some("y"));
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
