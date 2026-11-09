//! Live tests against a SQL Server as `sa`. The server is named entirely by the environment: run
//! with `MSSQL_TEST_HOST=<host> MSSQL_TEST_PORT=<port> MSSQL_TEST_PASSWORD=<pw>` in front of
//! `cargo test --test live -- --ignored`.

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

/// The server every test here runs against, named by the environment so that a test can never hand
/// its login to whatever happens to listen on a default port.
fn live_server() -> ConnConfig {
    let host = std::env::var("MSSQL_TEST_HOST").ok();
    let port = std::env::var("MSSQL_TEST_PORT")
        .ok()
        .and_then(|port| port.parse::<u16>().ok());
    let password = std::env::var("MSSQL_TEST_PASSWORD").ok();

    match (host, port, password) {
        (Some(host), Some(port), Some(password)) => ConnConfig {
            host,
            port,
            user: "sa".to_owned(),
            password,
            trust_cert: true,
            ..ConnConfig::default()
        },
        _ => panic!(
            "MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD together name the server \
             these tests run against"
        ),
    }
}

/// A DB thread with a live connection.
fn connected_worker() -> WorkerHandle {
    let config = live_server();
    let target = config.display_name();
    let worker = spawn(|| ());
    worker.commands.send(Command::Connect(config)).unwrap();

    let event = worker.events.recv_timeout(QUERY_WITHIN).unwrap();
    assert!(
        matches!(event, Event::Connected { server } if !server.is_empty()),
        "no SQL Server answered as {target}"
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
            Err(_) => break,
        }
    }
    events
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

/// The order the UI sees its sets in, consecutive chunks of one set collapsed, so the assertion is
/// about the order and not about how the server happened to time the chunks:
/// `started(0) rows(0) started(1) rows(1) done`.
fn sequence(events: &[Event]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for event in events {
        let entry = match event {
            Event::ResultStarted { set_index, .. } => format!("started({set_index})"),
            Event::Rows { set_index, .. } => format!("rows({set_index})"),
            Event::QueryDone { .. } => "done".to_owned(),
            Event::QueryFailed { .. } => "failed".to_owned(),
            other => format!("{other:?}"),
        };
        if seen.last().is_none_or(|last| *last != entry) {
            seen.push(entry);
        }
    }
    seen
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
// the second SELECT's rows would be shown under the first SELECT's columns.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn two_selects_in_one_batch_come_as_two_sets() {
    let worker = connected_worker();
    let events = run_query(
        &worker,
        "SELECT 1 AS one UNION ALL SELECT 2 UNION ALL SELECT 3; SELECT 'x' AS label",
    );

    assert_eq!(
        sequence(&events),
        ["started(0)", "rows(0)", "started(1)", "rows(1)", "done"],
        "the rows still held by set 0 go out before set 1 is announced"
    );
    assert_eq!(chunks(&events), [(0, 3), (1, 1)]);
    assert_eq!(columns_of(&events, 0)[0].name, "one");
    assert_eq!(columns_of(&events, 1)[0].name, "label");
    assert_eq!(
        columns_of(&events, 0)[0].type_name,
        format!("{:?}", ColumnType::Int4),
        "the server type in the driver's own words"
    );
    assert_eq!(chunk_of(&events, 0).cell(2, 0), Some("3"));
    assert_eq!(chunk_of(&events, 1).cell(0, 0), Some("x"));
    assert!(matches!(
        events.last(),
        Some(Event::QueryDone { total_rows: 4, .. })
    ));
}

// `set_index` counts the sets of the query, not of the batch: a counter restarted per batch gives
// two batches the same set 0 and the UI stacks the second batch's rows onto the first grid.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn set_index_counts_across_batches() {
    let worker = connected_worker();
    let events = run_query(&worker, "SELECT 1 AS a\nGO\nSELECT 2 AS b");

    assert_eq!(chunks(&events), [(0, 1), (1, 1)], "0 and 1, one per batch");
    assert!(matches!(
        events.last(),
        Some(Event::QueryDone { total_rows: 2, .. })
    ));
}

// 100 000 rows have to arrive in chunks of at most CHUNK_ROWS: a single Rows event for the whole
// query keeps the grid empty until the last row is read, and holds it all twice.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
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
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_null_arrives_as_no_text() {
    let worker = connected_worker();
    let events = run_query(&worker, "SELECT NULL AS missing, 7 AS present");

    let rows = chunk_of(&events, 0);
    assert_eq!(rows.row_count(), 1);
    assert_eq!(rows.cell(0, 0), None);
    assert_eq!(rows.cell(0, 1), Some("7"));
}

// An error in the middle has to stop the script, and the rows read before it have to be on screen
// when the failure lands: a batch running after the failure, or rows lost to it, both lie to the
// user about what the grid holds.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn an_error_in_the_second_batch_fails_the_query_and_stops_the_rest() {
    let worker = connected_worker();
    let events = run_query(
        &worker,
        "SELECT 1 AS one\nGO\nSELECT * FROM dbo.NoSuchTableHere\nGO\nSELECT 2 AS two",
    );

    assert_eq!(
        sequence(&events),
        ["started(0)", "rows(0)", "failed"],
        "batch 1 delivered its row, batch 3 never ran"
    );
    assert_eq!(chunks(&events), [(0, 1)]);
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

// A batch that fails after it began sending rows still owes the grid what it read: those rows are
// already off the server, and a chunk held back by the batcher would vanish with them.
#[test]
#[ignore = "needs MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD"]
fn a_batch_that_fails_after_its_rows_still_delivers_them() {
    let worker = connected_worker();
    let events = run_query(&worker, "SELECT 1 AS one; RAISERROR('boom', 16, 1)");

    assert_eq!(
        sequence(&events),
        ["started(0)", "rows(0)", "failed"],
        "the row the batcher still holds goes out before the failure"
    );
    assert_eq!(chunks(&events), [(0, 1)]);
    assert!(
        matches!(events.last(), Some(Event::QueryFailed { message, .. }) if message.contains("boom")),
        "the failure is the RAISERROR, not a parse error"
    );
}
