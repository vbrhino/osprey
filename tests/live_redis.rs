//! Live tests against a Redis server named entirely by the environment: run with
//! `REDIS_TEST_HOST=<host> REDIS_TEST_PORT=<port> REDIS_TEST_PASSWORD=<pw>` in front of
//! `cargo test --test live_redis -- --ignored`. These tests write and delete keys, so the port has
//! to name a scratch server, never the default one.

use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use mssql_ui::conn::config::DbKey;
use mssql_ui::db::catalog::Item;
use mssql_ui::db::protocol::Event;
use mssql_ui::kv::protocol::{KvCommand, KvConfig};
use mssql_ui::kv::worker::{KvHandle, spawn};
use mssql_ui::model::result::ResultSet;

/// How long the server may take for one command.
const QUERY_WITHIN: Duration = Duration::from_secs(10);
/// How long the worker may stay silent after a query ended, which is how long its context event is
/// given to arrive.
const SILENCE: Duration = Duration::from_millis(300);
/// The port Redis listens on by default: these tests write, so they never run against it.
const DEFAULT_PORT: u16 = 6379;

/// The server these tests run against, named by the environment; None when they were not told which.
fn live_server() -> Option<KvConfig> {
    let port = std::env::var("REDIS_TEST_PORT").ok()?.parse::<u16>().ok()?;
    if port == DEFAULT_PORT {
        eprintln!("REDIS_TEST_PORT names the default Redis port, which is not a scratch server");
        return None;
    }
    Some(KvConfig {
        host: std::env::var("REDIS_TEST_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned()),
        port,
        password: std::env::var("REDIS_TEST_PASSWORD").unwrap_or_default(),
        ..KvConfig::default()
    })
}

/// A Redis thread with a live connection, read-only as asked; None when no server was named.
fn connected(read_only: bool) -> Option<KvHandle> {
    let mut cfg = live_server()?;
    cfg.read_only = read_only;
    let worker = spawn(|| {});
    worker.commands.send(KvCommand::Connect(cfg)).unwrap();

    let mut connected = false;
    while let Ok(event) = worker.events.recv_timeout(QUERY_WITHIN) {
        match event {
            Event::Connected { .. } => connected = true,
            Event::ContextChanged(_) if connected => break,
            Event::ConnectFailed { message } => panic!("connecting failed: {message}"),
            _ => {}
        }
    }
    assert!(connected, "the connect never reached the server");
    Some(worker)
}

/// Runs `script` and returns its events, which end in `QueryDone` or `QueryFailed`.
fn run(worker: &KvHandle, query_id: u64, script: &str, allow_write: bool) -> Vec<Event> {
    worker
        .commands
        .send(KvCommand::Execute {
            query_id,
            script: script.to_owned(),
            allow_write,
        })
        .unwrap();

    let mut events = Vec::new();
    loop {
        let event = match worker.events.recv_timeout(QUERY_WITHIN) {
            Ok(event) => event,
            Err(RecvTimeoutError::Timeout) => panic!("no answer for {script}"),
            Err(RecvTimeoutError::Disconnected) => panic!("the Redis thread went away"),
        };
        let ended = matches!(event, Event::QueryDone { .. } | Event::QueryFailed { .. });
        events.push(event);
        if ended {
            break;
        }
    }
    events
}

/// Runs `script` and keeps reading after it ended: a query that moved the session reports that
/// behind its end event.
fn run_moved(worker: &KvHandle, query_id: u64, script: &str, allow_write: bool) -> Vec<Event> {
    let mut events = run(worker, query_id, script, allow_write);
    while let Ok(event) = worker.events.recv_timeout(SILENCE) {
        events.push(event);
    }
    events
}

/// The message of the failure a query ended with; a query that ended any other way fails the test.
fn failure(events: &[Event]) -> String {
    match events.last() {
        Some(Event::QueryFailed { message, .. }) => message.clone(),
        other => panic!("the query did not fail, it ended in {other:?}"),
    }
}

/// The result sets a query produced, in the order it produced them.
fn sets(events: Vec<Event>) -> Vec<ResultSet> {
    events
        .into_iter()
        .filter_map(|event| match event {
            Event::Rows { rows, .. } => Some(rows),
            _ => None,
        })
        .collect()
}

/// Every cell of `set`, row by row; `None` is a NULL cell.
fn rows(set: &ResultSet) -> Vec<Vec<Option<&str>>> {
    (0..set.row_count())
        .map(|row| {
            (0..set.columns().len())
                .map(|col| set.cell(row, col))
                .collect()
        })
        .collect()
}

/// Column names of `set`.
fn names(set: &ResultSet) -> Vec<&str> {
    set.columns().iter().map(|c| c.name.as_str()).collect()
}

/// Deletes the keys a test made, so the next run starts on an empty prefix.
fn clear(worker: &KvHandle, keys: &[&str]) {
    let script = format!("DEL {}", keys.join(" "));
    let events = run(worker, u64::MAX, &script, true);
    assert!(
        matches!(events.last(), Some(Event::QueryDone { .. })),
        "{script}: {}",
        failure(&events)
    );
}

/// The answer of one scan of `prefix`.
fn scan(worker: &KvHandle, request_id: u64, prefix: &str) -> (Vec<Item>, bool) {
    worker
        .commands
        .send(KvCommand::Scan {
            request_id,
            prefix: prefix.to_owned(),
        })
        .unwrap();

    match worker.events.recv_timeout(QUERY_WITHIN) {
        Ok(Event::KeysScanned {
            request_id: id,
            prefix: scanned,
            keys,
            complete,
        }) => {
            assert_eq!(
                id, request_id,
                "the answer belongs to the folder that asked"
            );
            assert_eq!(scanned, prefix);
            (keys, complete)
        }
        Ok(other) => panic!("the scan answered {other:?}"),
        Err(error) => panic!("the scan never answered: {error}"),
    }
}

// The status bar and the history key come from these two events: a version read from the wrong INFO
// line, or a database named something other than `redis://host:port`, files every query elsewhere.
#[test]
#[ignore]
fn connect_names_the_server_and_the_database_it_opened() {
    let Some(cfg) = live_server() else { return };
    let worker = spawn(|| {});
    worker
        .commands
        .send(KvCommand::Connect(cfg.clone()))
        .unwrap();

    let mut server = None;
    let mut context = None;
    while let Ok(event) = worker.events.recv_timeout(QUERY_WITHIN) {
        match event {
            Event::Connected { server: name } => server = Some(name),
            Event::ContextChanged(key) => context = Some(key),
            Event::ConnectFailed { message } => panic!("connecting failed: {message}"),
            _ => {}
        }
        if server.is_some() && context.is_some() {
            break;
        }
    }

    let server = server.expect("the connect brought no Connected event");
    assert!(server.starts_with("Redis "), "{server}");
    assert_eq!(
        context,
        Some(DbKey {
            server_name: format!("redis://{}:{}", cfg.host, cfg.port),
            database: cfg.db.to_string(),
        })
    );
}

// A GET and an HGETALL in one script are two sets: one cell for the string, field/value rows for the
// hash, each announced before its rows arrive.
#[test]
#[ignore]
fn get_and_hgetall_come_back_as_their_own_tables() {
    let Some(worker) = connected(false) else {
        return;
    };
    let key = "mssql-ui-test:get-and-hgetall:name";
    let hash = "mssql-ui-test:get-and-hgetall:row";

    run(
        &worker,
        1,
        &format!("SET {key} ada\nHSET {hash} name ada\nHSET {hash} city gent"),
        true,
    );
    let tables = sets(run(
        &worker,
        2,
        &format!("GET {key}\nHGETALL {hash}"),
        false,
    ));
    assert_eq!(tables.len(), 2, "one set per line of the script");

    assert_eq!(names(&tables[0]), ["value"]);
    assert_eq!(rows(&tables[0]), [vec![Some("ada")]]);

    assert_eq!(names(&tables[1]), ["field", "value"]);
    let mut hash_rows = rows(&tables[1]);
    hash_rows.sort();
    assert_eq!(
        hash_rows,
        [
            vec![Some("city"), Some("gent")],
            vec![Some("name"), Some("ada")],
        ]
    );

    clear(&worker, &[key, hash]);
}

// The gate is the only line Redis has: a refused SET has to say so, and the key it was aimed at has
// to hold what it held before.
#[test]
#[ignore]
fn a_read_only_connection_refuses_set_and_leaves_the_key_as_it_was() {
    let Some(worker) = connected(false) else {
        return;
    };
    let key = "mssql-ui-test:read-only-refuses:key";
    run(&worker, 1, &format!("SET {key} before"), true);

    let Some(guarded) = connected(true) else {
        return;
    };
    let message = failure(&run(&guarded, 2, &format!("SET {key} after"), false));
    assert!(message.contains("read-only"), "{message}");

    let tables = sets(run(&guarded, 3, &format!("GET {key}"), false));
    assert_eq!(rows(&tables[0]), [vec![Some("before")]]);

    clear(&worker, &[key]);
}

// The override is for one Execute only: it lets that SET through, and the very next run of the same
// line is refused again.
#[test]
#[ignore]
fn the_write_override_lets_one_set_through() {
    let Some(worker) = connected(true) else {
        return;
    };
    let key = "mssql-ui-test:write-override:key";

    run(&worker, 1, &format!("SET {key} written"), true);
    let tables = sets(run(&worker, 2, &format!("GET {key}"), false));
    assert_eq!(rows(&tables[0]), [vec![Some("written")]]);

    let message = failure(&run(&worker, 3, &format!("SET {key} again"), false));
    assert!(message.contains("read-only"), "{message}");

    clear(&worker, &[key]);
}

// A command the gate lets through, answered by the server with an error, has to carry the server's
// own words to the UI rather than the driver's name for the kind of error.
#[test]
#[ignore]
fn a_server_error_reaches_the_ui_as_the_server_worded_it() {
    let Some(worker) = connected(false) else {
        return;
    };
    let message = failure(&run(&worker, 1, "GET", false));
    assert!(message.contains("wrong number of arguments"), "{message}");
}

// A SELECT moves the session: the database the tab shows, and the database its next command runs
// in, have to follow it, and the database left behind keeps its own keys.
#[test]
#[ignore]
fn select_moves_the_session_and_the_context_the_ui_shows() {
    let Some(worker) = connected(false) else {
        return;
    };
    let key = "mssql-ui-test:select:key";

    let events = run_moved(
        &worker,
        1,
        &format!("SET {key} zero\nSELECT 3\nSET {key} three"),
        true,
    );
    assert!(
        events.iter().any(|event| matches!(
            event,
            Event::ContextChanged(DbKey { server_name, database })
                if server_name.starts_with("redis://") && database == "3"
        )),
        "the UI is never told where the session went: {events:?}"
    );

    let tables = sets(run(
        &worker,
        2,
        &format!("GET {key}\nSELECT 0\nGET {key}"),
        false,
    ));
    assert_eq!(
        rows(&tables[0]),
        [vec![Some("three")]],
        "db 3 holds its own value"
    );
    assert_eq!(rows(&tables[2]), [vec![Some("zero")]], "db 0 kept its own");

    clear(&worker, &[key]);
    run(&worker, u64::MAX - 1, &format!("SELECT 3\nDEL {key}"), true);
}

// A scan of a folder has to list exactly its keys, sorted, each with the type the tree opens it with;
// an unescaped prefix or a `TYPE` that went missing shows a key that cannot be opened.
#[test]
#[ignore]
fn scan_lists_a_prefix_with_the_type_of_every_key() {
    let Some(worker) = connected(false) else {
        return;
    };
    let prefix = "mssql-ui-test:scan-of-a-prefix:";
    let hash = format!("{prefix}b-hash");
    let string = format!("{prefix}a-string");
    let list = format!("{prefix}c-list");

    run(
        &worker,
        1,
        &format!("SET {string} one\nHSET {hash} f v\nLPUSH {list} x"),
        true,
    );
    let (keys, complete) = scan(&worker, 9, prefix);
    assert!(complete, "the cursor came back to 0");
    assert_eq!(
        keys,
        [
            Item {
                name: string.clone(),
                detail: "string".to_owned(),
            },
            Item {
                name: hash.clone(),
                detail: "hash".to_owned(),
            },
            Item {
                name: list.clone(),
                detail: "list".to_owned(),
            },
        ]
    );

    clear(&worker, &[string.as_str(), hash.as_str(), list.as_str()]);
}
