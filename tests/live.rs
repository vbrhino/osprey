//! Live tests against a SQL Server as `sa` on `localhost:1433`, run with
//! `MSSQL_TEST_PASSWORD=<pw> cargo test --test live -- --ignored`.

use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use mssql_ui::conn::config::ConnConfig;
use mssql_ui::db::protocol::{Command, Event};
use mssql_ui::db::worker::{WorkerHandle, spawn};
use mssql_ui::model::result::{ColumnMeta, ResultSet};
use tiberius::ColumnType;

/// How long the server may take for one query, and how long it is given to stay silent.
const QUERY_WITHIN: Duration = Duration::from_secs(30);
const SILENCE: Duration = Duration::from_millis(500);
/// The chunk size the worker batches at, `CHUNK_ROWS` in `db::worker`.
const CHUNK_ROWS: usize = 2_000;

/// The server every test here runs against.
fn live_server() -> ConnConfig {
    ConnConfig {
        host: "localhost".to_owned(),
        port: 1433,
        user: "sa".to_owned(),
        password: std::env::var("MSSQL_TEST_PASSWORD")
            .expect("MSSQL_TEST_PASSWORD holds the sa password"),
        trust_cert: true,
        ..ConnConfig::default()
    }
}

/// A DB thread with a live connection.
fn connected_worker() -> WorkerHandle {
    let worker = spawn(|| ());
    worker
        .commands
        .send(Command::Connect(live_server()))
        .unwrap();

    let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();
    assert!(
        matches!(event, Event::Connected { server } if !server.is_empty()),
        "no SQL Server answered as sa on localhost:1433"
    );
    worker
}

/// Runs `sql` as one query and collects its events, up to and including its end.
fn run_query(worker: &WorkerHandle, sql: &str) -> Vec<Event> {
    worker
        .commands
        .send(Command::Execute {
            query_id: 1,
            sql: sql.to_owned(),
        })
        .unwrap();

    let deadline = Instant::now() + QUERY_WITHIN;
    let mut events = Vec::new();
    while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
        match worker.events.recv_timeout(remaining) {
            Ok(event) => {
                let ends_query =
                    matches!(event, Event::QueryDone { .. } | Event::QueryFailed { .. });
                events.push(event);
                if ends_query {
                    break;
                }
            }
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => break,
        }
    }
    events
}

/// The `set_index` of every `ResultStarted`, in the order the UI got them.
fn started(events: &[Event]) -> Vec<usize> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::ResultStarted { set_index, .. } => Some(*set_index),
            _ => None,
        })
        .collect()
}

/// The `set_index` and row count of every `Rows` chunk, in order.
fn chunks(events: &[Event]) -> Vec<(usize, usize)> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::Rows {
                set_index, rows, ..
            } => Some((*set_index, rows.row_count())),
            _ => None,
        })
        .collect()
}

/// The columns the UI was given for `set_index`.
fn columns_of(events: &[Event], set_index: usize) -> &[ColumnMeta] {
    events
        .iter()
        .find_map(|event| match event {
            Event::ResultStarted {
                set_index: index,
                columns,
                ..
            } if *index == set_index => Some(columns.as_slice()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no ResultStarted for set {set_index}"))
}

/// The chunk of `set_index`, which the tests below keep to one.
fn chunk_of(events: &[Event], set_index: usize) -> &ResultSet {
    events
        .iter()
        .find_map(|event| match event {
            Event::Rows {
                set_index: index,
                rows,
                ..
            } if *index == set_index => Some(rows),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no Rows chunk for set {set_index}"))
}

// One batch of two SELECTs has to reach the UI as two sets numbered 0 and 1: merged into one set,
// the second query's rows would be shown under the first query's columns.
#[test]
#[ignore = "needs MSSQL_TEST_PASSWORD"]
fn two_selects_in_one_batch_come_as_two_sets() {
    let worker = connected_worker();
    let events = run_query(&worker, "SELECT 1 AS one; SELECT 'x' AS label");

    assert_eq!(started(&events), [0, 1], "one set per SELECT");
    assert_eq!(chunks(&events), [(0, 1), (1, 1)]);
    assert_eq!(columns_of(&events, 0)[0].name, "one");
    assert_eq!(columns_of(&events, 1)[0].name, "label");
    assert_eq!(
        columns_of(&events, 0)[0].type_name,
        format!("{:?}", ColumnType::Int4),
        "the server type in the driver's own words"
    );
    assert_eq!(chunk_of(&events, 0).cell(0, 0), Some("1"));
    assert_eq!(chunk_of(&events, 1).cell(0, 0), Some("x"));
    assert!(matches!(
        events.last(),
        Some(Event::QueryDone { total_rows: 2, .. })
    ));
}

// 100 000 rows have to arrive in chunks of at most CHUNK_ROWS: a single Rows event for the whole
// query keeps the grid empty until the last row is read, and holds it all twice.
#[test]
#[ignore = "needs MSSQL_TEST_PASSWORD"]
fn a_hundred_thousand_rows_arrive_in_more_than_one_chunk() {
    let worker = connected_worker();
    let events = run_query(
        &worker,
        "SELECT TOP 100000 a.object_id FROM sys.all_objects a CROSS JOIN sys.all_objects b",
    );

    let chunks = chunks(&events);
    assert!(
        chunks.len() > 1,
        "100 000 rows arrived in {} chunk(s)",
        chunks.len()
    );
    assert!(
        chunks.iter().all(|(set, _)| *set == 0),
        "one set, numbered across every batch"
    );
    assert!(
        chunks.iter().all(|(_, rows)| *rows <= CHUNK_ROWS),
        "a chunk bigger than the batcher's limit"
    );
    assert_eq!(
        chunks.iter().map(|(_, rows)| rows).sum::<usize>(),
        100_000,
        "every row of the query"
    );
    assert!(matches!(
        events.last(),
        Some(Event::QueryDone {
            total_rows: 100_000,
            ..
        })
    ));
}

// A NULL has to reach the UI as no text at all: an empty string is a value the server never sent.
#[test]
#[ignore = "needs MSSQL_TEST_PASSWORD"]
fn a_null_arrives_as_no_text() {
    let worker = connected_worker();
    let events = run_query(&worker, "SELECT NULL AS missing, 7 AS present");

    let rows = chunk_of(&events, 0);
    assert_eq!(rows.row_count(), 1);
    assert_eq!(rows.cell(0, 0), None);
    assert_eq!(rows.cell(0, 1), Some("7"));
}

// An error in the middle has to stop the script: a batch that runs after the user was told the
// query failed puts rows on screen below an error that says there are none.
#[test]
#[ignore = "needs MSSQL_TEST_PASSWORD"]
fn an_error_in_the_second_batch_fails_the_query_and_stops_the_rest() {
    let worker = connected_worker();
    let events = run_query(
        &worker,
        "SELECT 1 AS one\nGO\nSELECT * FROM dbo.NoSuchTableHere\nGO\nSELECT 2 AS two",
    );

    assert_eq!(started(&events), [0], "batch 1 ran, batch 3 did not");
    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. }) if message.contains("NoSuchTableHere")),
        "the user sees the server's own words"
    );
    assert!(
        matches!(
            worker.events.recv_timeout(SILENCE),
            Err(RecvTimeoutError::Timeout)
        ),
        "nothing arrives after the failure"
    );
}
